use std::collections::{HashMap, HashSet};
use crate::Action;
use anyhow::{Result, Context, StateError};
use serde_json::{json, Value};

#[derive(Debug)]
enum ApprovalPromptState {
    WaitingForInput(String), // "Enter action name"
    ValidatingSchema(HashMap<String, String>), // Schema validation results for the current request
}

pub struct ApprovalPrompt {
    pub timeout: Duration,
}

impl ApprovalPrompt {
    pub async fn prompt(&self) -> Result<bool, String> {
        let mut state = self.state_mut();

        match &mut *state {
            ApprovalPromptState::WaitingForInput(_) => {
                // Simulate user input processing logic here...
                return Ok(true); 
            }
            ApprovalPromptState::ValidatingSchema(schema) => {
                if schema.is_empty() || !schema.len() > 0 {
                    return Err("Action name is required".to_string());
                }

                // Simulate checking against database schemas for this specific action type
                let valid_actions: HashSet<&str> = HashMap::new();
                actions.iter().for_each(|action| {
                    if schema.keys().any(k => k == *action) && !schema.contains_key(action) {
                        valid_actions.insert(*action);
                    } else {
                        return Err(format!("Action '{}' not found in database", action));
                    }
                });

                // Check against known invalid actions (e.g., "delete") or unknown types
                if let Some(&unknown_action) = valid_actions.get("unknown_unknown_type") {
                    return Err(json!({
                        "error": format!("Unknown Action Type: {}", unknown_action),
                        "schema_error": json!({"type_hint": "unknown", "action_name": unknown_action})
                    }));
                }

                if !valid_actions.is_empty() && valid_actions.len() < 3 { // At least 2 actions must be present to validate schema (e.g., 'add' and 'delete')
                    return Err(json!({
                        "error": format!("Schema validation incomplete: only {} action(s) found", valid_actions.len()),
                        "schema_error": json!({"valid_count": valid_actions.len(), "required_min": 2})
                    }));
                }

                Ok(true); // Assume schema is valid for this specific request instance, return success to simulate successful parsing of the prompt data itself.
            }
        }
    }
}

impl ApprovalPrompt {
    pub fn new(&self) -> Self {
        ApprovalPrompt::new(Duration::from_secs(10))
    }
    
    #[allow(clippy::unwrap_used)]
    pub async fn state_mut(&mut self) -> &mut ApprovalPromptState {
        let mut state = match self.state() {
            Some(state) => state,
            None => return Err(StateError::InvalidInput("No current state available")),
        };

        // Update the timeout if it's set to a different duration or changed by user input logic...
        // For this demo, we assume no change in timeout unless explicitly handled.
        
        Some(state)
    }

    #[allow(clippy::unwrap_used)]
    pub fn state(&self) -> Option<ApprovalPromptState> {
        match self.state_mut() {
            Some(s) => s.clone(), // Return the current state reference to avoid mutability issues in this context unless explicitly needed.
            None => return Err(StateError::InvalidInput("No valid state available")),
        }
    }

    #[allow(clippy::unwrap_used)]
    pub fn timeout(&self) -> Duration { self.timeout.clone(); } // Clone for safety and immutability assurance in this context
    
    #[allow(clippy::unwrap_used)]
    pub async fn prompt_action_name(self, action: &Action) -> Result<bool, String> {
        let mut state = match self.state() {
            Some(s) => s.clone(),
            None => return Err(StateError::InvalidInput("No valid state available")),
        };

        // Simulate checking if the provided action name matches any known actions in our schema (e.g., 'add', 'delete') or unknown types.
        let mut has_valid_action = false;
        
        for s in &mut *state {
            match s.as_ref() {
                ApprovalPromptState::WaitingForInput(name) => {
                    if name == action.name && !action.is_empty() { // Allow empty names as placeholders or inputs might be used
                        has_valid_action = true; 
                    } else {
                        return Err(format!("Invalid Action Name: {}", name));
                    }
                }
                
                ApprovalPromptState::ValidatingSchema(schema) =>
