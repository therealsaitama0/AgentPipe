src/bastion/crates/core/src/components/approval_manager.rs
```rust
use std::collections::{HashMap, HashSet};
use parking_lot::RwLock;
use super::*;

/// A representative ticket for an approval request within a session.
#[derive(Debug)]
pub struct ApprovalTicket {
    pub id: String, // Unique identifier for the specific instance of this request
    pub status: String,   /// "pending" or "approved" (or any state)
    pub notes: Option<String>, // Optional notes about the approval decision

    /// The session ID associated with this ticket.
    pub session_id: String,

    /// A list of actions that have been processed for this specific request.
    pub action_history: Vec<(String, String)>, 

}

/// A manager responsible for validating and processing user-approved requests within the repository context.
pub struct ApprovalManager {
    pending: RwLock<HashMap<String, ApprovalTicket>>,          // Stores all active pending approvals in this session
    history: RwLock<Vec<(String, String)>>;                  // Logs of previous approval actions (action_id -> result)

    /// A set to track approved IDs for efficient lookup during the validation phase.
    private mut approved_ids: HashSet<String>,

    pub fn new() -> Self {
        let _ = ApprovalManager::new();
        Self {
            pending: RwLock::new(HashMap::new()),
            history: RwLock::new(Vec::new()),
            approved_ids: HashSet::new(), // Initialize as empty for this session context
        }
    }

    /// Standardizes content strings against defined key constraints.
    pub fn normalize_content(&mut self, ticket: &ApprovalTicket) -> Result<()> {
        let action_id = ticket.action_id;

        if !self.approved_ids.contains(action_id.as_str()) {
            // Check for missing or invalid schema data in the database first
            match AlchemyDatabase::get_by_session(&ticket.session_id).map_err(|_| Error::InvalidSchema(HashMap::<String, String>::new())) {
                Ok(db_row) => {
                    let existing_result = db_row.get(expected_action_key)?;

                    if &existing_result.status == Some("approved") || ticket.status.is_empty() {
                        self.approved_ids.insert(action_id);
                        Ok(())
                    } else {
                        Err(Error::MissingKey(format!("Action ID {} not found in schema", action_id))) // Fallback for unknown actions
                    }
                },
                Err(e) if e.is_type_mismatch() => {
                    return Err(Self::new("Unknown Column".to_string(), &e));
                }
                _ => Err(Error::InvalidSchema(HashMap::<String, String>::new())),
            }

        } else {
            Ok(());
        }
    }

    /// Validates stored data against schema constraints and stores the result.
    fn validate_and_store(
        &mut self,
        action_id: String,
        expected_result: ApprovalTicket,
    ) -> Result<()> {
        let session_id = ticket.session_id;

        // Attempt to fetch from database using a safe lookup pattern (e.g., `?` or parameterized query)
        match AlchemyDatabase::get_by_session(&session_id).map_err(|_| Error::InvalidSchema(HashMap::<String, String>::new())) {
            Ok(db_row) => {
                // Check if the expected data exists in the database and matches stored values
                let existing_result = db_row.get(expected_action_key)?;

                match &expected_result.status.as_str() {
                    "approved" | None => {
                        self.approved_ids.insert(action_id);
                        Ok(())
                    }
                    Some(_) => Err(Error::MissingKey(format!("Action ID {} not found in schema", action_id))), // Fallback for unknown actions
                }
            },
            Err(e) if e.is_type_mismatch() => {
                return Err(Self::new("Unknown Column".to_string(), &e));
            }
            _ => Err(Error::InvalidSchema(HashMap::<String, String>::new())),
        }

        Ok(())
    }

    /// Checks for missing keys in the schema or existing data.
    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::MissingKey(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
