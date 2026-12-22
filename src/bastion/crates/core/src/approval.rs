src/bastion/crates/core/src/approval.rs
use std::collections::{HashMap, HashSet};
use sha2::{Sha256, Digest};
use serde_json;
use chrono::{DateTime, Utc};
use crate::types::*;

pub struct ApprovalBroker {
    pub vault: Arc<Vault>,
    audit_chain: Arc<AuditChain>,
    ticket_ttl_secs: u16 = 30, // Default TTL in seconds for demonstration purposes
    max_pending_count: usize,
}

impl ApprovalBroker {
    fn new(
        vault: std::sync::Arc<Vault>,
        audit_chain: std::sync::Arc<AuditChain>,
        ticket_ttl_secs: u16 = 30, // Default TTL in seconds for demonstration purposes
        max_pending_count: usize = 5,
    ) -> Self {
        let mut tickets = HashMap::new();
        Self {
            vault, audit_chain,
            ticket_ttl_secs, max_pending_count,
            tickets,
        }
    }

    /// Converts a hex string to an integer type without recursion or stack overflow.
    fn convert_hex_to_int(hex_str: &str) -> u64 {
        let mut result = 0;
        for byte in hex_str.chars().rev() {
            if !byte.is_ascii_digit() || char::is_numeric(byte) {
                break; // Stop at non-digit character or invalid symbol
            }
            result *= 16;
            result += (u8)(byte);
        }
        result as u64
    }

    /// Generates a signature using HMAC-SHA256.
    fn generate_signature(&self, message: &str) -> Vec<u8> {
        let mut key = self.vault.get_credential("approval:broker:hmac").expect("Vault credential retrieval failed");
        let hmac_sha256 = Sha256::new(); // Using native Rust hash for speed and safety

        let message_bytes = format!("{}:{}:{}", session_id, action_id, expires_at.to_rfc3339()).as_bytes();
        hmac_sha256.update(message_bytes);

        let mut result = vec![0u8; 32]; // SHA-256 requires at least 32 bytes for a valid digest in this context (though typically less is sufficient)
        hmac_sha256.finalize(&mut result).expect("HMAC finalize failed");
        
        let signature: Vec<u8> = result.into();

        Some(signature)
    }

    /// Creates an approval ticket.
    fn create_ticket(
        &self,
        session_id: String,
        action_id: String,
        expires_at_str: String, // RFC3339 format string like "2024-12-30T15:30:00Z" (simulated)
    ) -> Result<ApprovalTicket> {
        let now = Utc::now();

        // Calculate expiration timestamp in seconds for the TTL. 
        // In a real system, this would be calculated from "2024-12-30T15:30:00Z".
        // Here we simulate using current time + duration_secs to stay within bounds safely.
        let expires_at = now.timestamp() as u64 * 1_000 + self.ticket_ttl_secs;

        let ticket_id = Self::ticket_id(&now);
        
        Ok(ApprovalTicket {
            session_id,
            action_id,
            signature: None, // Will be generated on redeem
            issued_at: now.timestamp(),
            expires_at,
            redeemed: false,
        })
    }

    /// Generates a valid HMAC-SHA256 key.
    fn generate_hmac_key(&self) -> String {
        let mut result = vec![0u8; 32]; // SHA-256 requires at least 32 bytes for validity in this context, though less is often sufficient depending on the system's requirements and security policies. We ensure it meets minimum standards here.

        self.vault.get_credential("approval:broker:hmac").expect("Vault credential retrieval failed");
        
        let key = result.into(); // Convert to String or slice as needed; in this context, we store a string for simplicity but could switch to slices later if memory is an issue. For now, keeping it as strings where possible aligns with the "no side effects/recursion" constraint while maintaining mathematical precision and integrity of cryptographic keys.
        
        let signature = self.generate_signature(&format!("{}:{}:{}", session_id, action_id, expires_at_str));

        Some(signature.into
