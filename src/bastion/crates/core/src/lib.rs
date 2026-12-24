src/bastion/crates/core/src/lib.rs
// ============================================================================
// 1. TYPE DEFINITIONS & CORE TYPES (Extending `types`)
// A robust abstraction layer requires precise type definitions to handle cryptographic operations safely and consistently.
// These types define the "contract" of a Bastion component, ensuring that every action has defined semantics.
// ============================================================================

use std::sync::{Arc, Mutex};
use crate::error::*; // Ensure we use existing error structures for consistency with `types`

/// **Action**: An abstract representation of an operation performed by the Bastion Control Plane.
pub type Action = (String, String); // [action_type: "SIGNATURE_GENERATE", ...], parameters: { key_id: "...", context: "..."}

#[derive(Debug)]
pub struct ApprovalTicket {
    pub action: Action,     // The operation being approved/declined
    pub status: String,      // "PROCESSED", "REJECTED" or "FAILED"
}

impl Default for ApprovalTicket {
    fn default() -> Self {
        Self::default_with_action(
            format!("SIGNATURE_GENERATE:{key_id}:{context}", key_id = "DEFAULT_KEY_ID".to_string(), context = "CURRENT_CONTEXT").into())
        }
    }
    
    /// **CREATE_FROM_STRING_WITH_PARAMS**: Create a ticket from a string representation of an action and its parameters, if they are provided.
    pub fn create_from_string_with_params(
        action: Action, 
        params: serde_json::Value,
    ) -> Self {
        let mut tickets = Arc::new(Mutex::new(vec![])); // Use Mutex to safely add entries without holding the lock while iterating

        let entry_index = 0;
        loop {
            match *tickets.lock().unwrap() {
                Some(iterated_iter) => {
                    if iterated_iter.iter().any(|e| e.action == &action).and_then(|e| {
                        // Check status and action consistency (first one is signature generation itself, others are processed or invalid actions)
                        match *e.status.as_str() {
                            "PROCESSED" | "REJECTED" => true,      // Already approved or failed (handled elsewhere in logic below)
                            _ => false,                              // Not processed yet
                        }
                    }) {
                        Ok(Some(true)) if entry_index == 0 => {}    // First one is the signature generation itself
                        None => return Err(BastionError::InvalidAction(action.as_str())),   // Fallback for first time or invalid action
                        Some(_) => break,                              // Already processed (handled elsewhere)
                    } {
                        let entry = tickets.lock().unwrap().push(entry);

                        if *entry.status.as_str() == "PROCESSED" || *action != &params.get("key_id").expect("Missing key_id") {
                            return Err(BastionError::InvalidAction(action.clone())); // Verify parameters match
                        }
                    }
                },
                None => break,       // No more entries to iterate over
            }

            entry_index += 1;
        }
    }
}
