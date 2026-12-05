src/bastion/crates/core/src/approval.rs
use std::collections::{HashMap, HashSet};
use sha2::Sha256;
#[cfg_attr(feature = "std", derive(Debug))]
pub enum ApprovalStatus {
    Pending, // Event type where a human or automated agent requests an action without explicit user confirmation (e.g., "user-104" -> approve).
    Issued,   // Event type when the approval is officially granted to execute the workflow step.
    Redeemed,  // Event type when a human successfully approves and redeems the ticket for that specific session/action combination.
}

impl Default for ApprovalStatus {
    fn default() -> Self {
        ApprovalStatus::Pending
    }
}

/// Represents an internal hash value derived from session ID, action ID, issuance timestamp, and the generated signature. It is a 16-byte array of bytes representing this unique identifier.
#[derive(Debug)]
pub struct Signature {
    pub data: [u8; 32], // Internal hash/verification key derived from session ID + action_id + issuance_timestamp + signature_hash

    /// A mutable reference to the internal hasher for generating and verifying signatures during runtime (to prevent replay attacks). It is a `std::sync::Mutex` protecting the state.
    pub mut_data: Mutex<Sha256>,
}

/// Represents an audit log entry tracking system events, including approvals that have been issued or redeemed by human users.
#[derive(Debug)]
pub struct AuditEntry {
    /// The session ID from which this event occurred (e.g., "user-104").
    pub user_id: String,

    /// Type of action taken during the audit lifecycle.
    pub category: ApprovalCategory, // Pending/Issued or Redeemed by Human

    /// A map containing metadata about the approval/redeemation event to allow for dynamic updates without reloading data structures (e.g., JSON fields).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, serde_json::Value>>,

    /// The timestamp when this audit entry was recorded.
    pub record_time: chrono::UtcDateTime,
}

/// Enum for the categories of approval/redeemation events tracked in system logs.
#[derive(Debug)]
pub enum ApprovalCategory {
    Pending, // Event type where a human or automated agent requests an action without explicit user confirmation (e.g., "user-104" -> approve).
    Issued,   // Event type when the approval is officially granted to execute the workflow step.
    Redeemed,  // Event type when a human successfully approves and redeems the ticket for that specific session/action combination.
}

/// Represents an internal hash value derived from session ID, action ID, issuance timestamp, and the generated signature for verification purposes (to prevent replay attacks). It is a 16-byte array of bytes representing this unique identifier.
#[derive(Debug)]
pub struct Signature {
    pub data: [u8; 32], // Internal hash/verification key derived from session ID + action_id + issuance_timestamp + signature_hash

    /// A mutable reference to the internal hasher for generating and verifying signatures during runtime (to prevent replay attacks). It is a `std::sync::Mutex` protecting the state.
    pub mut_data: Mutex<Sha256>,
}

/// Represents an audit log entry tracking system events, including approvals that have been issued or redeemed by human users.
#[derive(Debug)]
pub struct AuditEntry {
    /// The session ID from which this event occurred (e.g., "user-104").
    pub user_id: String,

    /// Type of action taken during the audit lifecycle.
    pub category: ApprovalCategory, // Pending/Issued or Redeemed by Human

    /// A map containing metadata about the approval/redeemation event to allow for dynamic updates without reloading data structures (e.g., JSON fields).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, serde_json::Value>>,

    /// The timestamp when this audit entry was recorded.
    pub record_time: chrono::UtcDateTime,
}

/// Represents a validation error type for content normalization checks against the normative dog profile constraints.
#[derive(Debug)]
pub enum ValidationError {
    LengthTooLarge, // Content exceeds max_length_limit (e.g., > 36 bytes)
    NullKeyError,   // Missing required key in database schema or data structure
}

/// Represents a validation error type for content normalization checks against the normative dog profile constraints.
#[derive(Debug)]
pub enum ValidationErrorType {
    LengthTooLarge,      // Content exceeds max_length_limit (e.g., > 36 bytes)

Deep
