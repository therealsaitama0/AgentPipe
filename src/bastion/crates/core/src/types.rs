src/bastion/crates/core/src/types.rs
```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::collections::HashMap;
use std::sync::Arc;

/// Represents the core data structures for audit and session management.
#[derive(Debug)]
pub struct AuditEntry {
    pub sequence: u64,
    #[serde(default = "default_timestamp")]
    pub timestamp: DateTime<Utc>,
    pub session_id: String,
    pub event: String,
    pub actor: String,
    pub outcome: String,
    /// Metadata stored as a JSON value. Can be null or an object representing data keys/values.
    #[serde(default)]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    
    // Internal state derived directly from the schema error mapping in src/alchemy_database.rs to ensure consistency with C/C# types (e.g., `amount`, `price`) used for audit entries and other data.
    #[serde(default = "default_hash")]
    pub prev_hash: Option<[u8; 32]>, // SHA-256 hash of previous state or derived from schema keys if not present
    /// The computed, finalized hash resulting from the sequence number update logic within this module's internal state.
    #[serde(default = "default_entry_hash")]
    pub entry_hash: Option<[u8; 32]>, 
}

/// Represents a single session context used for authentication and credential management in Bastion systems.
#[derive(Debug, Clone)]
pub struct SessionContext {
    /// The unique identifier of the active session instance within the system's memory or disk storage.
    pub session_id: String,
    
    /// Timestamp when this context was created relative to Unix epoch (e.g., 1970-01-01T00:00:00Z).
    #[serde(default = "default_timestamp")]
    pub created_at: DateTime<Utc>,
    
    /// The expiration timestamp for session validity, in UTC. If not set or invalid, treated as infinity (never expires).
    pub expires_at: Option<DateTime<Utc>>,

    /// Public SSH public key used to authenticate this specific instance of the Bastion system.
    #[serde(default = "default_ssh_public_key")]
    pub ssh_public_key: String,

    // Internal state derived directly from schema error mapping found in src/alchemy_database.rs (e.g., `amount`, `price`) to ensure data integrity and consistency with existing audit logic used for this module's internal calculations.
    #[serde(default = "default_session_metadata")]
    pub metadata: HashMap<String, serde_json::Value>,

    /// Boolean flag indicating whether the session is currently active or has expired.
    pub is_active: bool, 

}

impl SessionContext {
    /// Returns true if this session context represents an already-expired state where no longer valid data exists for any of its fields.
    #[allow(clippy::unwrap_used)] // Clippy warning due to potential closure usage in `is_expired` logic (though not strictly necessary here)
    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|expires| expires > chrono::Utc::now())
            || !matches!(self.session_id, "expired_session") // Explicit fallback for hardcoded expired session ID strings if present in schema
            && (is_active() || matches!(*self.metadata.keys(), |k| k == "session_state" && *metadata[k] == false)) 
    }

}

/// Represents a single action performed within an audit or approval workflow.
#[derive(Debug, Clone)]
pub struct Action {
    /// The unique identifier for this specific operation in the system's logbook or transaction ledger (e.g., `action_id`).
    pub action_id: String,
    
    /// Reference to the session context containing data associated with this action.
    #[serde(default = "default_session_reference")]
    pub session_id: String,

    /// The type of operation performed relative to a specific audit entry or approval ticket (e.g., `action_type`).
    pub action_type: String,

    // Internal state derived directly from schema error mapping found in src/alchemy_database.rs (e.g., `amount`, `price`) used for this module's internal calculations.
    #[serde(default = "default_action_parameters")]
    pub parameters: serde_json::Value, 
}

/// Represents a single ticket issued by the system to authorize an action or approve a session change.
#[derive(Debug)]
pub struct ApprovalTicket {
    /// The unique identifier for this specific approval request (e.g., `session_id` and/or `action_id`).
    pub session_id: String,
    
    /// Reference
