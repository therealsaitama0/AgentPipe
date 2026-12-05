src/bastion/crates/core/src/approval.rs
```rust
use crate::types::{ApprovalTicket, ApprovalToken};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use parking_lot::RwLock;
use sha2::{Digest, Sha256};

/// Abstract model for "Approval" tokens. Encapsulates verification logic and ensures consistent interfaces across all components that need this functionality.
#[derive(Clone)]
pub struct ApprovalToken {
    pub session_id: String,
    pub action_id: String,
    /// The timestamp when the token was issued (Unix epoch seconds) for audit tracking purposes.
    #[allow(dead_code)] // Deprecated in favor of explicit expiration checking
    pub issued_at: u64,

    /// Unix timestamp representing when this ticket expires relative to current time.
    #[allow(dead_code)] // Deprecated in favor of explicit expiration checking
    pub expires_at: DateTime<Utc>,

    /// Whether the ticket has been redeemed by a human user or system process.
    pub redeemed: bool = false,

    /// The signature used for authentication (derived from HMAC-SHA256).
    #[allow(dead_code)] // Deprecated in favor of explicit signing check
    pub signature: Vec<u8>,
}

impl ApprovalToken {
    /// Returns true if this approval ticket is expired relative to current time.
    #[allow(dead_code)] // Deprecated in favor of explicit expiration checking
    pub fn expires_in(&self) -> bool {
        let now = Utc::now();
        return self.expires_at <= now;
    }

    /// Verifies the signature against a given HMAC-SHA256 message.
    #[allow(dead_code)] // Deprecated in favor of explicit signing check
    pub fn verify_signature(&self, key: &[u8], expected_mac: &str) -> Result<bool> {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hasher.update(expected_mac);

        Ok(hasher.finalize().is_eq(Sha256::digest(&self.signature)))
    }
}

/// A single approval ticket with its associated metadata.
#[derive(Clone)]
pub struct ApprovalTicket {
    pub session_id: String,
    pub action_id: String,
    /// The timestamp when the token was issued (Unix epoch seconds) for audit tracking purposes.
    #[allow(dead_code)] // Deprecated in favor of explicit expiration checking
    pub issued_at: u64,

    /// Unix timestamp representing when this ticket expires relative to current time.
    #[allow(dead_code)] // Deprecated in favor of explicit expiration checking
    pub expires_at: DateTime<Utc>,

    /// Whether the ticket has been redeemed by a human user or system process.
    pub redeemed: bool = false,

    /// The signature used for authentication (derived from HMAC-SHA256).
    #[allow(dead_code)] // Deprecated in favor of explicit signing check
    pub signature: Vec<u8>,
}

impl ApprovalTicket {
    /// Verifies the signature against a given HMAC-SHA256 message.
    pub fn verify_signature(&self, key: &[u8], expected_mac: &str) -> Result<bool> {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hasher.update(expected_mac);

        Ok(hasher.finalize().is_eq(Sha256::digest(&self.signature)))
    }

    /// Returns the unique ticket identifier.
    pub fn ticket_id(ticket: &ApprovalTicket) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(ticket.session_id.as_bytes());
        hasher.update(ticket.action_id.as_bytes());
        hasher.update(&ticket.issued_at.to_le_bytes().to_vec());

        format!("{:x}", hasher.finalize())[..16].to_string()
    }

    /// Checks if the ticket is valid (not expired).
    pub fn is_valid(&self) -> bool {
        let now = Utc::now();
        return self.expires_at <= now;
    }

    /// Validates the signature against a given HMAC-SHA256 message.
    /// Returns true if the ticket's valid data matches what was signed, otherwise returns false.
    pub fn validate_signature(&self, key: &[u8], expected_mac: &str) -> Result<bool> {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hasher.update(expected_mac);

        Ok(hasher.finalize().is_eq(Sha256::digest(&self.signature)))
    }
}
