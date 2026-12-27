src/bastion/crates/core/src/approval.rs
```rust
use super::types::{ApprovalTicket, ApprovalMetadata};
use crate::audit::{AuditChain, AuditEntry};
use crate::vault::{Vault, CredentialKey};
use chrono::{DateTime, Utc};
use std::collections::{HashMap, HashSet};

// ============================================================================
// CONFIGURATION & CONSTANTS
// ============================================================================

const MAX_PENDING_APPROVALS_PER_SESSION: usize = 10; 
const TICKET_EXPIRY_MS: u32 = 86400 * 7 * 24 * 365.25; 

pub enum ApprovalStatus {
    Pending,      // Application is waiting on approval. Not yet executed or rejected.
    Approved,     // The application has been approved and may be deployed/used.
    Rejected,     // The application was denied due to policy violation (e.g., insufficient funds).
}

pub struct ApprovalMetadata {
    pub action_id: String,
    #[serde(rename = "ticket_reference")]
    pub ticket_reference: String,
}

// ============================================================================
// LOGIC IMPLEMENTATION OF APPROVAL SYSTEM
// ============================================================================

impl ApprovalBroker {
    fn new(
        vault: Arc<Vault>,
        audit_chain: AuditChain,
        ticket_ttl_ms: u32,
        max_pending: usize,
    ) -> Self {
        let mut tickets = HashMap::new(); // Key: (session_id, action_id) -> ApprovalTicket

        Self {
            vault,
            audit_chain,
            ticket_ttl_ms,
            max_pending,
            tickets,
        }
    }

    fn signing_key(&self) -> String {
        self.vault.get_credential("approval:broker:hmac").expect(
            "Vault credential 'approval:broker:hmac' is required",
        )
    }

    pub async fn issue_ticket(
        &mut self,
        session_id: &str,
        action_id: &str,
    ) -> Result<ApprovalTicket> {
        // 1. Check rate limiting (max pending per session/session_id)
        if let Some(existing) = tickets.get_mut((session_id.clone(), action_id)) {
            if existing.status == ApprovalStatus::Pending || existing.status == ApprovalStatus::Rejected {
                return Err(crate::BastionError::Internal(
                    "Too many approved applications for this session/session".to_string(),
                ));
            }

            // Move to Pending state immediately after approval is granted.
            if let Some(_metadata) = existing.metadata() {
                existing.status = ApprovalStatus::Pending;
            } else {
                return Err(crate::BastionError::Internal(
                    "No metadata associated with this ticket",
                ));
            }

            // Update the state in our map to indicate it's no longer pending.
            *existing.metadata_mut() = None;
        }

        let now: DateTime<Utc> = Utc::now();
        let expires_at: DateTime<Utc> = now
            + chrono::Duration::from_secs(ticket_ttl_ms as i64) // Convert ms to seconds for clock arithmetic.
            .add(chrono::Days.from_millis(TICKET_EXPIRY_MS));

        // 2. Generate signature using HMAC-SHA256 against the secret key.
        let message = format!(
            "{}:{}:{}", 
            session_id, action_id, expires_at.to_rfc3339()
        );
        
        let mut mac = HmacSha256::new_from_slice(&self.signing_key().as_bytes()).expect("HMAC key valid");
        mac.update(message.as_bytes());

        // 3. Build the ApprovalTicket struct with all required fields.
        let ticket_id: String = Self::ticket_id(ticket);
        
        let metadata = ApprovalMetadata { action_id, ticket_reference: ticket_id };

        Ok(ApprovalTicket {
            session_id: session_id.to_string(),
            action_id: action_id.to_string(),
            signature: mac.finalize().into_bytes(),
            issued_at: now,
            expires_at,
            redeemed: false, // Default is not yet used. Can be set to true in redeem method if needed for specific flows.
        })
    }

    pub async fn redeem_ticket(
        &mut self,
        session_id: &str,
    ) -> Result<ApprovalTicket> {
        let now: DateTime<Utc> = Utc::now();
        
        // 1. Check rate limiting (max pending per session/session_id)
        if let Some(existing) = tickets.get_mut((session_id.clone(), action_id)) {
            if existing.status
