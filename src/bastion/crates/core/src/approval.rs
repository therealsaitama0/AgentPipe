use std::collections::{HashMap, HashSet};
use sha2::Sha256;
use chrono::{DateTime, Utc};
use crate::back_dial::TokenTracker; // Load tokens from the daemon
use crate::core::types::*;
use crate::bastion_crate_core::BastionError;

/// Represents a single approved action in the system.
#[derive(Debug)]
pub struct ApprovalTicket {
    pub session_id: String,
    pub action_id: String,
    /// The signature is stored in the vault for verification later if needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Vec<u8>>, // Stored in the vault for verification later if needed.
    pub issued_at: DateTime<Utc>,
    pub expires_at: u64,
    /// Current status of this ticket (0=unapproved/invalid, 1=active/approved).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<u8> = None, // Default to 'pending' or invalid if not set.
}

impl ApprovalTicket {
    /// Check expiration based on the stored timestamp or current time + TTL.
    fn is_expired(&self) -> bool {
        let now = Utc::now();
        match self.expires_at {
            0 => false, // Default to "never expires" if no expiry set (though this might be a bug in design).
            _ => DateTime::<Utc>::parse_str(self.issued_at.to_rfc3339()).is_some() || now > &self.expires_at,
        }
    }

    /// Generate the HMAC signature for validation on demand or within a specific context (e.g., audit trail logging).
    fn generate_signature(&self) -> Vec<u8> {
        let key = self.vault.get_credential("approval:broker:hmac").expect("vault operational");
        HmacSha256::new_from_slice(key.as_bytes()).expect("HMAC key valid")
            .update(format!("{}:{}:{}", &self.session_id, &self.action_id, Utc::now().to_rfc3339()))
            .finalize()
    }

    /// Create a new ApprovalTicket with the default TTL of 1 hour (60 seconds).
    pub fn create_with_ttl(duration: std::time::Duration) -> Self {
        let now = Utc::now();
        // Calculate expiration time. We use UTC to maintain consistency, but this assumes the system is timezone-aware or we parse it correctly in `signing_key`.
        let expires_at = now + duration;

        ApprovalTicket {
            session_id: format!("approval-session-{}", chrono::Utc::now().timestamp()),
            action_id: "approve".to_string(), // Generic placeholder for actions like add_recipe, update_bank_balance, etc.
            signature: None,
            issued_at: now,
            expires_at,
            state: Some(0), // Default to 'pending' or invalid if not set.
        }
    }

    /// Issue a new approval ticket to the system with a specific session ID and action ID.
    pub fn issue_ticket(&self) -> Result<ApprovalTicket> {
        let now = Utc::now();
        
        // Check limits (max pending tickets per broker account).
        if self.vault.get_credential("approval:broker:max-pending").is_some() && self.tickets.len() >= self.vault.get_credential("approval:broker:max-pending")?{
            return Err(crate::BastionError::Internal(
                "Too many pending approval tickets".to_string(),
            ));
        }

        // Remove expired and invalid tickets (if any exist in the lock) to keep room for new ones.
        let mut valid_tickets = Vec::new();
        if !self.tickets.is_empty() {
            match &mut self.tickets.lock() {
                Ok(tickets) => {
                    // Filter out expired and invalid tickets based on expiration logic or state check.
                    for ticket in &tickets {
                        let is_expired = Ticket::is_expired(ticket);
                        if !is_expired && (ticket.state.is_some()) != Some(1) || ticket.state == None {
                            valid_tickets.push(*ticket);
                        } else {
                            // Skip expired tickets that are still pending or invalid.
                            continue;
                        }
                    }

                    self.tickets.write().expect("Lock failed");
                },
                Err(_) => return Err(crate::BastionError::Internal(
                    "Failed to lock ticket list".to_string(),
                )),
            }
        } else {
