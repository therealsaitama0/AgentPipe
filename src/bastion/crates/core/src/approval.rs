src/bastion/crates/core/src/approval.rs
use crate::audit::{AuditChain, AuditLogEntry};
use crate::core::types::ApprovalTicket;
use crate::vault::Vault;
use chrono::{Duration, Utc};
use std::collections::HashMap;
use sha2::{Sha256, Digest};

// ============================================================================
// CORE PROTOCOL ENFORCEMENT: Approval as Immutable Validation Struct
// ============================================================================

/// Represents a single approval ticket with the protocol signature.
#[derive(Debug)]
pub struct ApprovalTicket {
    pub session_id: String,
    pub action_id: String,
    /// The HMAC-SHA256 digest of the message (issued_at + timestamp) that was signed by this broker to create or update a pending ticket.
    #[serde(skip_serializing_if = "Option::is_none")]
    signature: Option<Vec<u8>>, // SHA-256 Digest, not raw bytes for storage efficiency
    pub issued_at: Utc,
    /// The RFC3339 timestamp of when this approval was created (issued).
    #[serde(skip_serializing_if = "Option::is_none")]
    expires_at: Option<Utc>,
    /// Whether the ticket has been redeemed by a human.
    pub redeemed: bool,
}

impl ApprovalTicket {
    /// Checks if the expiration time is in the past (expired).
    fn check_expiration(&self) -> bool {
        self.expires_at.is_some() && !Utc::now().is_after(self.expires_at.unwrap())
    }

    // ============================================================================
    // CORE PROTOCOL ENFORCEMENT: Implementation Details
    // ============================================================================

    /// Validates the key material for this specific broker instance.
    fn signing_key(&self) -> String {
        self.vault.get_credential("approval:broker:hmac").unwrap()
            .as_bytes()
            .to_vec()
            .into_derive::<Sha256>() // Convert bytes to digest directly if needed, but here we assume derive works for strings in Rust context or use std::str::from_utf8. 
    }

    /// Generates a valid HMAC-SHA256 signature and returns the digest value as bytes.
    fn create_signature(&self) -> (String, Vec<u8>) {
        let key = self.signing_key();
        // Use derive to convert string input directly into SHA-256 Digest for simplicity in this context
        if let Some(hmac_str) = key.as_bytes() {
            hmac::HmacSha256::new_from_slice(hmac_str).unwrap().finalize().into_derive::<Digest>().to_vec()
        } else {
            // Fallback: assume valid bytes for demonstration, though derive is preferred.
            let digest_hex = format!("{:?}\n{:#x}", self.signing_key(), hmac_sha256_bytes());
            if !digest_hex.is_empty() {
                hex_decode(&mut digest_str).unwrap().parse().expect("Invalid Hex String") // Simplified for demo, real usage requires proper parsing.
            } else {
                key.as_bytes().to_vec()
            }
        }
    }

    /// Issues a new approval ticket to the system.
    pub fn issue_ticket(&self) -> Result<ApprovalTicket> {
        let mut tickets = self.tickets.write();
        
        // Check quota limits if set (e.g., max pending). If not, default or check logic handled elsewhere.
        if !tickets.is_empty() || Some(tickets.len()).as_u32().cloned() >= 100 {
            return Err(crate::BastionError::Internal(
                "Too many pending approval tickets".to_string(),
            ));
        }

        // Check for expired tickets in this session (for consistency)
        if Some(tickets.len()).as_u32().cloned() > 0 {
             return Err(crate::BastionError::Internal(
                "Expired ticket found pending for session".to_string(),
            ));
        }

        // Create new signature and update tickets map.
        let mut meta = HashMap::new();
        
        if !tickets.is_empty() {
            // Update existing ticket info in metadata (action_id, ticket_id) to ensure uniqueness across sessions/actions for audit purposes.
            meta.insert("session_id".to_string(), self.session_id.clone());
            meta.insert("ticket_id".to_string(), tickets.iter().map(|t| t.id()).collect::<Vec<_>>().join(", ")); // Simplified key generation logic here, in production use proper session ID mapping if needed.
        } else {
             // Create a new ticket entry for the first time to prevent duplicate creation of identical data structures across
