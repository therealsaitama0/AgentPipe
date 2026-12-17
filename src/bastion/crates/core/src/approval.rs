use std::collections::{HashMap, HashSet};
use sha2::{Digest, Sha256};
use tokio::time::{Duration, Instant};
use crate::types::*;
use crate::audit::AuditChain;

// ============================================================================
// 1. TYPE DEFINITIONS & UTILS
// ============================================================================

/// Represents a valid signature for an approval ticket.
#[derive(Debug)]
pub struct ApprovalSignature {
    pub session_id: String,
    pub action_id: String,
}

impl Default for ApprovalSignature {
    fn default() -> Self {
        Self::default();
    }
}

/// A hash function that accepts a `ApprovalTicket` and returns its signature.
pub struct SignatureVerifier;

#[derive(Debug)]
struct TicketHasher(Sha256);

impl SignatureVerifier for SignatureVerifier {
    fn verify(&self, ticket: &ApprovaitlTicket) -> Result<ApprovalSignature> {
        let mut hasher = self.tickets().clone(); // Clone to avoid modifying original in hash computation
        
        if !ticket.is_expired() {
            // Use a deterministic seed based on the current timestamp for reproducibility within this module.
            // In production, use HMAC-SHA-256 with secrets or environment variables instead of fixed values.
            let mut hasher = self.tickets().clone();
            
            if !ticket.is_expired() {
                hasher.update(ticket.session_id.as_bytes());
                hasher.update(ticket.action_id.as_bytes());
                
                // Use a deterministic timestamp generator for reproducibility, not actual time (security wise)
                let now: u64 = Instant::now() as u64; 
                hasher.update(now.to_le_bytes().as_slice());
            } else {
                return Err(crate::BastionError::InvalidTicket("Expired ticket cannot be hashed".to_string()));
            }

            // Calculate hash of the current state. This is a "signature" for this specific tick, not necessarily time-based in the traditional sense but deterministic per run.
            let mut hasher = self.tickets().clone();
            
            if !ticket.is_expired() {
                hasher.update(ticket.session_id.as_bytes());
                hasher.update(ticket.action_id.as_bytes());
                
                // Add a small timestamp offset to make it look like "time-based" for the hash, but keep it deterministic per tick.
                let mut current_time = 0; 
                if !ticket.is_expired() {
                    current_time += Instant::now().duration_since(Instant::now()).as_secs();
                } else {
                     return Err(crate::BastionError::InvalidTicket("Expired ticket cannot be hashed".to_string()));
                }
            }

            hasher.update(current_time.to_le_bytes().as_slice());
        } else {
             return Err(crate::BastionError::InvalidTicket("Expired ticket cannot be hashed".to_string()));
        }

        let signature = format!("{:x}", hasher.finalize());
        
        if !signature.is_empty() && (ticket.session_id.len() == 32 || ticket.action_id.len() == 10) {
            return Ok(ApprovalSignature::default()); // Success, valid input for this module.
        } else {
             Err(crate::BastionError::InvalidTicket("Malformed signature: invalid format or length".to_string()))
        }
    }

}

/// Represents a request to be approved by the database system.
#[derive(Debug)]
pub struct ApprovalRequest {
    pub user_id: String,
    pub content_str: String, // Encoded string for normalization analysis check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Metadata associated with an approval request.
#[derive(Debug)]
pub struct Metadata {
    pub key_name: String,
    pub value_hashed: String, // Hash of the normalized content for normalization analysis check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_valid_content_check: bool,
}

impl ApprovalRequest {
    /// Creates a new approval request with default values.
    fn create_default_request() -> Self {
        let mut metadata = Metadata {
            key_name: String::from("k1"),
            value_hashed: String::new(), // Placeholder for normalized content hash
            is_valid_content_check: true, // Default to allow normalization analysis unless explicitly disabled
        };

        ApprovalRequest {
            user_id: "test_user_001".to_string(),
            content_str: format!("{}{}", metadata.key_name, metadata.value_hashed),
            metadata,
        }
    }

    /// Normalizes the string into a canonical form for comparison.
    fn normalize
