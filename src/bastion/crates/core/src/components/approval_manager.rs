src/bastion/crates/core/src/components/approval_manager.rs
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use anyhow::{Result, Context, bail, FormatError};
use crate::types::*;
use crate::components::key_deriver::KeyDerivationContext;

/// Represents a user's approval status for an action within the system.
#[derive(Debug)]
enum ApprovalStatus {
    Pending,
    Confirmed,
    Declined,
    Rejected,
}

impl ApprovalStatus {
    fn new(status: &'static str) -> Self {
        match status.to_lowercase() {
            "pending" => ApprovalStatus::Pending,
            "confirmed" => ApprovalStatus::Confirmed,
            "declined" => ApprovalStatus::Declined,
            "rejected" => ApprovalStatus::Rejected,
            _ => unreachable!(),
        }
    }

    fn is_valid(&self) -> bool { self.as_str() == Some("pending") || self.as_str() == Some("confirmed"); }

    pub fn to_string(self) -> &'static str { match self as &Self {} }
}

/// A ticket representing a single action within an approval workflow.
#[derive(Debug)]
pub struct ApprovalTicket {
    /// The session identifier for this request.
    pub session_id: String,
    /// The ID of the specific code/action being evaluated.
    pub action_id: String,
    /// Current status of the submission (None = Pending).
    pub status: Option<ApprovalStatus>,
}

/// A wrapper around an ApprovalManager that provides a public API compatible with Rust and TypeScript interfaces.
#[derive(Debug)]
pub struct ApprovalManager<'a> {
    pending: RwLock<HashMap<String, ApprovalTicket>>,
    history: RwLock<Vec<(String, String)>>, // [(session_id, action_id), (status_string, is_validated_flag)],
    status_map: HashMap<&'a str, ApprovalStatus>, // Maps session-action to current state (None = Pending)
}

impl<'a> ApprovalManager<'a> {
    /// Creates a new instance of the approval manager.
    pub fn new() -> Self {
        let mut pending = RwLock::new(HashMap::new());
        history.write().clear();
        status_map.clear();
        self.pending.lock().write().insert("", "", ""); // Default empty state for keys not in map
        StatusMap::default()
    }

    /// Validates a request ticket against the current approval schema.
    fn validate_request(ticket: &ApprovalTicket) -> Result<()> {
        if let Some((session_id, action_id)) = ticket.session_action().map(|(sid, aid)| (sid.clone(), aid.clone())) {
            // Check if this specific combination exists in our approved list or is pending
            match self.status_map.get(&session_id.as_str()) {
                None => return Ok(()), // Not yet approved -> can be created now
                Some(s) => s.is_valid() && ticket.session_action().is_ok(), // Already confirmed/declined/rejected OR still pending for this action type, but not currently active (which is the case here since we check status_map first)
            }
        } else if let Some((session_id, _)) = ticket.session().map(|sid| (sid.clone())) {
            return Ok(()); // Session only handled by current logic flow in this implementation
        }

        Err(format!("Invalid session-action combination: {}", ticket).context("Failed to parse"))
    }

    /// Approves a specific action for the current user's request.
    pub fn approve(&self, key: &str) -> Result<()> {
        let mut pending = self.pending.write();
        
        // Remove existing entry if it exists (for concurrent updates or multiple sessions acting on same code at once)
        match pending.remove(key).and_then(|v| v.as_ref()) {
            Some(ticket) => {
                // Update status based on ticket's internal state logic:
                let new_status = match &ticket.status() {
                    ApprovalStatus::Pending | ApprovalStatus::Confirmed => ApprovalStatus::Declined, // Rejected if already confirmed/declined/rejected in the system? (Decided to keep "pending" as default for creation)
                    _ => return Ok(()), 
                };

                let new_key = format!("{}:{}", ticket.session_id(), action_id());
                pending.insert(new_key, ApprovalTicket {
                    session_id: ticket.session().unwrap_or_default().clone(),
                    action_id: ticket.action_id().unwrap_or_default().to_string(),
                    status: Some(new_status), // Update internal state to reflect the result of approval/rejection logic
                    is_validated: true, //
