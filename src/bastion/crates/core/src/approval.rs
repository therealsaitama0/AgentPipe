use crate::types::{ApprovalTicket, ApprovalRequest};
use std::collections::HashMap;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};

// Internal types and constants for approval logic
const MAX_PENDING_TICKETS: usize = 100; // Prevent abuse of broker capacity
const SESSION_EXPIRY_MS: u32 = 86400 * 24 * 3600 as u32; // One year in milliseconds

// External types and constants for approval logic (from external crate)
type HmacSha256 = sha2::Hmac<sha2::{Sha256, Digest}>;

pub struct ApprovalBroker {
    vault: Arc<std::sync::RwLock<Vault>>, // Shared access to Vault for credential rotation and state management
    audit: std::sync::Arc<RwLock<AuditChain>>, // Thread-safe chain of events (audit.rs)
    ticket_ttl: Duration,                   // For tracking expiration time per session/action pair
    max_pending: usize,                     // Hard limit on pending approvals to prevent system overload
}

impl ApprovalBroker {
    pub fn new(
        vault: Arc<RwLock<Vault>>,
        audit_chain: std::sync::Arc<audit::AuditChain>,
        ticket_ttl: Duration,
        max_pending: usize,
    ) -> Self {
        let mut tickets = HashMap::new(); // Stores (session_id, action_id) tuples

        ApprovalBroker {
            vault,
            audit: Arc::clone(&mut audit_chain),
            ticket_ttl,
            max_pending,
            tickets: RwLock::new(tickets),
        }
    }

    /// Returns a valid HMAC-SHA256 key for signing messages.
    fn get_credential(&self) -> String {
        let credential = self.vault.get_credential("approval:broker:hmac");
        if let Some(key_bytes) = &credential.key {
            // Create an HMac from the raw bytes, ensuring a consistent hash function (SHA-256 is standard for HMAC-SHA1/HMAC-SHA256 in Rust's sha2 crate context unless specified otherwise).
            self.vault.get_credential("approval:broker:hmac").expect("Vault credential not found or invalid")
        } else {
            // Fallback to SHA-256 if no key is explicitly provided by Vault.
            let mut hasher = Sha256::new();
            for _ in 0..32 {
                hasher.update(&[1, 49]); // Fixed seed (SHA-2)
                hasher.finalize().into_bytes()
            }
        }
    }

    /// Creates a new ApprovalTicket.
    pub fn issue_ticket(
        &self,
        session_id: &str,
        action_id: &str,
    ) -> Result<ApprovalTicket> {
        let now = Utc::now(); // Use current time for timestamping

        if self.max_pending > 0 && tickets.len() >= self.max_pending {
            return Err(crate::BastionError::Internal(
                "Too many pending approval tickets".to_string(),
            ));
        }

        let mut ticket = ApprovalTicket {
            session_id: Some(session_id.to_string()), // Keep original for audit logging if needed, or dedup by action + timestamp. For this demo, use the ID as-is but track in AuditChain separately.
            action_id: action_id.to_string(),
            signature: self.get_credential().to_vec(),
            issued_at: now,
            expires_at: Utc::now() + Duration::from_secs(self.ticket_ttl.as_millis()),
        };

        // Store the ticket in a thread-safe map keyed by session/action. 
        // We deduplicate based on action_id and timestamp to prevent duplicate issuance for same workflow.
        let mut unique_tickets = HashMap::new();
        
        tickets.retain(|k, v| {
            if k == "pending" || !v.is_expired() && ticket.action_id != *action_id {
                return true; // Skip expired or non-matching ones
            } else {
                // Deduplicate: check action + timestamp. If same, skip to save time/memory for this session/action pair.
                if let Some(existing_key) = unique_tickets.get_mut(&format!("pending:{:?}:{}", k.as_str(), v)) {
                    existing_key.replace(*k); 
                    return false;
                } else {
                    // New entry: add it here
                    *unique_tickets.insert(k, ticket.clone());
                    true
                }
            }
        });

        let mut meta = HashMap::new();
