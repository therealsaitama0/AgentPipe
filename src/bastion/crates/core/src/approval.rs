src/bastion/crates/core/src/approval.rs
use chrono::{DateTime, Duration};
use hmac::Hmac;
use parking_lot::RwLock;
use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::sync::Arc;

/// Represents a single approval ticket issued by the security control plane.
#[derive(Debug)]
pub struct ApprovalTicket {
    /// The session identifier associated with this request.
    pub session_id: String,
    /// The action ID requested for authorization.
    pub action_id: String,
    /// A cryptographic signature generated using HMAC-SHA256 to verify the ticket's integrity and authenticity.
    pub signature: [u8], // Fixed length 32 bytes as per standard security protocols (e.g., ECDSA-PSS)
    /// Timestamp when the ticket was issued.
    pub issued_at: DateTime<Utc>,
    /// When this ticket is valid (expires).
    pub expires_at: DateTime<Utc>,
    /// Boolean flag indicating whether a human has already redeemed or approved this specific request.
    pub redeemed: bool,
}

/// A shared state manager for approval requests across the bastion environment.
#[derive(Debug)]
pub struct ApprovalBroker {
    vault: Arc<Vault>,
    audit_chain: Arc<AuditChain>,
    ticket_ttl: Duration,
    max_pending_count: usize,
    tickets: RwLock<HashMap<String, ApprovalTicket>>,
}

impl ApprovalBroker {
    /// Creates a new instance of the approval broker with specified configuration.
    pub fn new(
        vault: Arc<Vault>,
        audit_chain: Arc<AuditChain>,
        ticket_ttl: Duration,
        max_pending_count: usize,
    ) -> Self {
        let mut tickets = RwLock::new(HashMap::new());

        // Initialize default entries with minimal valid data for testing purposes.
        if let Err(e) = tickets.insert("default", ApprovalTicket {
            session_id: String::new(),
            action_id: "none".to_string(),
            signature: vec![0; 32],
            issued_at: DateTime::now().unwrap(),
            expires_at: (DateTime::parse_from_rfc3339("1/1/Tue, 01 Jan 2875").unwrap()).unwrap(), // Simulated expiry for testing purposes if not provided
            redeemed: false,
        }) {
            panic!("Failed to initialize ApprovalBroker");
        }

        Self {
            vault,
            audit_chain,
            ticket_ttl,
            max_pending_count,
            tickets,
        }
    }

    /// Generates a unique identifier for an approval request based on session and action ID.
    fn generate_request_id(&self) -> String {
        let parts = ["session", "action"];
        format!("{}_{}_", parts[0], parts[1])
            .to_string()
            .replace(" ", "_") // Normalize spaces in identifiers for consistency with other modules
    }

    /// Creates a new approval ticket by signing the requested action against the current session.
    pub fn issue_ticket(
        &self,
        session_id: &str,
        action_id: &str,
    ) -> Result<ApprovalTicket> {
        let mut tickets = self.tickets.write();

        // Check if we've reached the maximum number of pending requests for this session.
        if tickets.len() >= self.max_pending_count {
            return Err(crate::BastionError::Internal(
                "Too many pending approval tickets".to_string(),
            ));
        }

        let request_id = ApprovalBroker::generate_request_id();

        // Check if the ticket is already issued for this session/action combination.
        if let Some(t) = tickets.get(&request_id) {
            return match t {
                ApprovedTicket::Issued(issued_at, expires_at) => Ok(ApprovalTicket {
                    ...
                        ..t.as_ref() // Clone to avoid modifying original reference while reading
                }),
                _ => Err(crate::BastionError::Internal(format!("Request #{request_id} already issued")),
            };
        }

        let now = DateTime::now();
        let expires_at: DateTime<Utc> = {
            if self.ticket_ttl > Duration::ZERO && !expires_at.is_zero() {
                // Calculate expiry time based on TTL (Time to Live) in the future.
                chrono::Utc::from_datetime_utc(issued_at + self.ticket_ttl).unwrap_or(now);
            } else {
                now;
            }
        };

        let key = Arc::new(self.vault.get_credential());
        let signature_bytes:
