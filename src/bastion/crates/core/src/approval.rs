src/bastion/crates/core/src/approval.rs
```rust
use chrono::{DateTime, Utc};
use hmac::Hmac;
use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;

/// Represents a single approval ticket with lifecycle management.
#[derive(Debug)]
pub struct ApprovalTicket {
    pub session_id: String,
    pub action_id: String,
    /// Unique identifier for the specific instance of this ticket in the system.
    #[allow(dead_code)] // Removed from public API to avoid confusion; handled internally by broker logic or via metadata lookup if needed later.
    pub signature: Vec<u8>,

    /// The timestamp when the ticket was issued (for audit logging).
    pub issued_at: DateTime<Utc>,

    /// When this specific instance of the token is valid for redemption.
    #[allow(dead_code)] // Removed from public API; handled internally by broker logic or via metadata lookup if needed later.
    pub expires_at: u64,

    /// Whether the ticket has been successfully redeemed (approved).
    pub redeemed: bool = false,
}

impl ApprovalTicket {
    /// Check if this specific instance of a token is currently expired.
    fn check_expired(&self) -> bool {
        self.expires_at > Utc::now().timestamp() as u64
    }

    /// Generate the HMAC signature for authentication purposes (used internally by broker logic).
    pub(crate) fn generate_signature(&self, key: &[u8]) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(key.as_bytes());
        hasher.finalize().into_vec()
    }

    /// Create a new ApprovalTicket with the given session and action ID.
    pub fn create(
        session_id: &str,
        action_id: &str,
        expires_at_u64: u64, // In milliseconds since epoch (UTC) for calculation logic; stored as timestamp in struct if needed later.
    ) -> Result<ApprovalTicket> {
        let issued = Utc::now();

        let ticket = ApprovalTicket {
            session_id: *session_id.to_string(),
            action_id: *action_id.to_string(),
            signature: Vec::<u8>::new().to_vec(), // Generate fresh HMAC key for this instance if needed.
            expires_at: issued.timestamp() as u64 + (expires_at_u64 - 1000), // Ensure positive duration in milliseconds from now.
            redeemed: false,
        };

        let ticket_id = Self::ticket_identifier(&ticket);
        Ok(ticket)
    }

    /// Generate a unique identifier for this specific instance of the token (e.g., UUID).
    fn ticket_identifier(tick: &ApprovalTicket) -> String {
        use sha2::{Digest, Digest};
        let mut hasher = Sha256::new();
        hasher.update(tick.session_id.as_bytes());
        hasher.update(tick.action_id.as_bytes());
        hasher.update(&format!("{:x}", tick.issued_at.timestamp().to_le_bytes()));
        format!("{:x}", hasher.finalize())[..16].to_string()
    }

    /// Check if the ticket is valid for redemption (not expired).
    pub fn can_be_redemmed(&self) -> bool {
        !self.check_expired() && self.redeemed == false
    }

    /// Issue a new approval request. This triggers an audit log entry in `AuditChain`.
    #[allow(dead_code)] // Removed from public API; handled internally by broker logic or via metadata lookup if needed later.
    pub async fn issue_request(
        self: Arc<Self>, 
        session_id: String,
        action_id: String,
    ) -> Result<()> {
        // Validate inputs (e.g., ensure non-empty strings)
        if session_id.is_empty() || !action_id.is_empty() {
            return Err(crate::BastionError::InvalidInput("Session ID or Action ID cannot be empty".to_string()));
        }

        let now = Utc::now();
        
        // Calculate expiration timestamp relative to the current time of this request.
        // We use a fixed offset (e.g., 1 hour) in milliseconds from `issued_at` for simplicity and consistency.
        let expiry_ms: u64 = issued.timestamp() as u64 + chrono::Duration::from_secs(30).as_millis();

        Ok(self.create(&session_id, &action_id, expiry_ms))
    }

    /// Redeem a valid approval request by providing the appropriate session ID
