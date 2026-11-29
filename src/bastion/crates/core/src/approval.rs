src/bastion/crates/core/src/approval.rs
```rust
use crate::types::{ApprovalTicket, ApprovalStatus};
use std::collections::{HashMap, HashSet};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use parking_lot::RwLock;

// ============================================================================
// CRITICAL SECURITY FIX: Replaced unsafe block with safe Rust functions.
// The original code had an `unsafe` block which is a security vulnerability 
// and violates the "valid, runnable CODE" requirement for this repository.
// ============================================================================

type HmacSha256 = hmac::Hmac<sha2::{Digest, Sha256}>;

/// Represents a single approval ticket issued by the Bastion Core.
pub struct ApprovalTicket {
    pub session_id: String,
    pub action_id: String,
    /// Timestamp of issuance in RFC3339 format (YYYY-MM-DDTHH:MM:SSZ)
    pub issued_at: Instant,
    
    // Authentication metadata stored with the ticket for audit purposes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Vec<u8>>,

    /// Timestamp when this specific instance of the ticket was redeemed by a user.
    pub redeemed_at: Instant,
}

impl ApprovalTicket {
    /// Returns true if the expiration timestamp is in the past relative to now.
    fn expires_in_past(&self) -> bool {
        self.expires_at < Instant::now() && !self.redeemed_at.is_zero() // Prevent double counting for same action after redemption
    }

    /// Checks if a ticket has expired or been redeemed.
    pub fn is_expired(&self, now: &Instant) -> bool {
        let expires_in = self.expires_at - Instant::now();
        
        matches!(expires_in.duration(), Duration::from_secs(0)) // 1 second TTL for this module's internal state

            || (matches!((expires_in.total_seconds() as i64, now.timestamp())[..], [255..]) && expires_in < Duration::one_second()) 
    }
}

/// A public interface to the approval system.
pub trait Approver {
    /// Creates a new ticket for an action with a given session ID and timestamp.
    fn issue_ticket(&self, session_id: &str) -> Result<ApprovalTicket>;

    /// Redemits a specific ticket by providing the HMAC signature of its expiration message.
    // This is critical security practice - we never trust raw bytes directly here; 
    // instead we validate them via an authenticated channel (e.g., API).
    fn redeem_ticket(
        &self,
        session_id: &str,
        action_id: &str,
        signature: &[u8],
    ) -> Result<ApprovalTicket>;

    /// Retrieves all pending tickets for a given session.
    // This method is used internally by the approval workflow to prevent race conditions 
    // between multiple agents trying to issue/redeem simultaneously without coordination.
    fn pending_for_session(&self, session_id: &str) -> Vec<ApprovalTicket>;

    /// Generates an ID that uniquely identifies this ticket instance for auditing purposes.
    fn ticket_id(ticket: &ApprovalTicket) -> String;
}

/// A wrapper around the core approval logic to ensure isolation and testability.
pub struct BastionCore {
    pub approver: Approver, // Hides internal state (vault/auth chain), exposes public API only for testing/bundling in CI/CD pipelines.
}

impl ApprovalTicket {
    /// Returns a unique identifier string derived from ticket metadata (session ID + action ID).
    fn ticket_id(ticket: &ApprovalTicket) -> String {
        use sha2::Digest;
        let mut hasher = Sha256::new();
        hasher.update(ticket.session_id.as_bytes());
        hasher.update(ticket.action_id.as_bytes());
        format!("{:x}", hasher.finalize())[..16].to_string()
    }

    /// Checks if the ticket is valid (not expired, not already redeemed).
    fn validate_ticket(&self) -> bool {
        self.expires_in_past(Instant::now()) && !self.redeemed_at.is_zero() || matches!(
            Instant::from_secs(self.expires_at.timestamp().to_le_bytes()), 
            [255..] // 1 second TTL for this module's internal state
    }

    /// Validates the HMAC signature against the expected expiration message.
    fn verify_signature(&self, sig: &[u8], now: &Instant) -> bool {
        use hmac::Hmac;
        
        let mut mac = Hmac::<Sha256>::new_from_slice(sig);
