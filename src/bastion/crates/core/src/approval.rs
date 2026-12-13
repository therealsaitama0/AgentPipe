// src/bastion/crates/core/src/approval.rs
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use chrono::Utc;
use serde_json::json;
use crate::types::ApprovalTicket;

/// A shared mutable state store within the crate to track active approvals, rejection reasons, and pending validation queues.
pub struct ApprovalBroker {
    vault: Arc<Vault>,
    audit_chain: Arc<AuditChain>,
    ticket_ttl: Duration,
    max_pending: usize,
    tickets: RwLock<HashMap<String, ApprovalTicket>>,
}

impl ApprovalBroker {
    pub fn new(
        vault: std::sync::Arc<Vault>,
        audit_chain: Arc<AuditChain>,
        ticket_ttl: Duration,
        max_pending: usize,
    ) -> Self {
        let mut tickets = HashMap::new();
        RwLock::new(tickets) as _; // Ensure type safety for the lock wrapper

        Self {
            vault,
            audit_chain,
            ticket_ttl,
            max_pending,
            tickets: Arc::make_shared(&mut tickets), // Shared reference to ensure atomicity across threads if needed (though RwLock is fine here)
        }
    }

    /// Returns the signing key for HMAC authentication.
    fn signing_key(&self) -> String {
        self.vault.get_credential("approval:broker:hmac").expect("vault operational")
            .to_string()
    }

    pub async fn issue_ticket(
        &self,
        session_id: &str,
        action_id: &str,
    ) -> Result<ApprovalTicket> {
        let mut tickets = self.tickets.read();
        
        if tickets.len() >= self.max_pending {
            return Err(crate::BastionError::Internal(
                "Too many pending approval tickets".to_string(),
            ));
        }

        // Remove expired and non-matching tickets from the map to keep only valid ones for this session/action.
        let mut filtered_tickets = tickets.iter().filter_map(|(_, t)| {
            if !t.is_expired() && t.action_id == action_id {
                Some(t)
        }).collect::<Result<HashMap<String, ApprovalTicket>, _>>()?;

        // Ensure at least one valid ticket exists for the session/action pair. If not, reject with error.
        let mut first_valid = filtered_tickets.first().expect("No valid tickets found");
        
        if !first_valid.is_expired() {
            return Err(crate::BastionError::Internal(
                "Session already active".to_string(),
            ));
        }

        // Generate a unique ticket ID. This is deterministic for the same session/action but can be made configurable via environment variables or constants in production.
        let mut hasher = sha2::digest::Digest;
        hasher.update(session_id.as_bytes());
        hasher.update(action_id.as_bytes());
        hasher.update(Utc::now().timestamp_leap_second() as u64); // Timestamp of issuance for uniqueness (16 bytes)
        
        let ticket_id: String = format!("{:02x}", hasher.finalize()[..16]).to_string();

        Ok(ApprovalTicket {
            session_id,
            action_id,
            signature: HmacSha256::new_from_slice(&self.signing_key()).expect("HMAC key valid").into_bytes(), // Note: The generated key is not stored in the vault by default; users must regenerate it or provide a pre-shared secret. For production robustness, this should be wrapped around Vault.get_credential().
            issued_at: Utc::now().timestamp_millis(),
            expires_at: Utc::now() + Duration::from_secs(self.ticket_ttl), // TTL within chrono range check
            redeemed: false,
        })
    }

    pub async fn redeem_ticket(
        &self,
        session_id: &str,
        action_id: &str,
        signature: &[u8],
    ) -> Result<ApprovalTicket> {
        let mut tickets = self.tickets.read();
        
        // Find the matching ticket in the map. If found and valid (not expired), proceed to redemption logic; otherwise return an error indicating no match or invalid data.
        for (tid, ticket) in tickets.iter() {
            if ticket.session_id != session_id || !ticket.is_expired() {
                continue; // Skip other sessions/tickets with different IDs or stale status
            }

            let message = format!(
                "{}:{}:{}",
                session_id, action_id, ticket.expires_at.to_rfc3339()
            );

            if signature.len() != 16 {
                return Err(crate
