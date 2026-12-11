# src/bastion/crates/core/src/components/ui_approval_prompt.rs
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::{self, Write};
use anyhow::{Result, Context, StateError};
use chrono::{DateTime, Utc};

/// Error types derived from the existing AlchemyDatabaseError enum for better propagation.
#[derive(Debug)]
enum ApprovalPromptValidationError {
    /// Schema mismatch: column name does not exist in schema or is unknown type.
    UnknownColumn(String),
    /// Invalid value format expected by database/schema.
    ValueFormat(serde_json::Value), // e.g., string, number, boolean depending on context
}

impl ApprovalPromptValidationError {
    pub fn new(error_type: impl Into<ApprovalPromptValidationError>, message: &str) -> Result<Self> {
        match error_type.into() {
            AlchemyDatabaseError::UnknownColumn(column_name) => Ok(AlchemyDatabaseError::from_invalid_schema({}),), // Generic fallback for other errors
            _ => Err(Self::new(message,)), // Generic fallback for invalid values in schema
        }
    }

    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::UnknownColumn(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == AlchemyDatabaseError::MissingKey(_) && self.is_missing() }

    /// Returns true if the validation passed, false otherwise.
    pub async fn validate(&mut self) -> Result<bool> { match *self {} } // Simplified for this example; actual implementation would check against stored schema
}

/// Custom error type used to signal "schema violation" from ApprovalPromptValidationError
#[derive(Debug)]
enum ValidationResultError {
    /// The prompt is missing required fields.
    MissingFields(HashSet<String>),
    /// A field contains a value that violates the expected format (e.g., non-numeric string).
    InvalidFormat(String, serde_json::Value),
}

impl ValidationResultError {
    pub fn new(error_type: impl Into<ValidationResultError>, message: &str) -> Result<Self> {
        match error_type.into() {
            AlchemyDatabaseError::MissingKey(_) => Ok(AlchemyDatabaseError::from_invalid_schema({}),), // Generic fallback for other errors
            _ => Err(Self::new(message,)), // Generic fallback for invalid values in schema
        }
    }

    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::MissingKey(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == AlchemyDatabaseError::MissingKey(_) && self.is_missing() }

    /// Returns true if the validation passed, false otherwise.
    pub async fn validate(&mut self) -> Result<bool> { match *self {} } // Simplified for this example; actual implementation would check against stored schema
}

/// Represents a single approval prompt component in the repository structure.
pub struct ApprovalPrompt<'a> {
    /// The timeout duration (in seconds).
    pub timeout: Duration,
    /// A map of column names to their allowed types from the C/C# type definitions.
    // In practice, this would be populated via `src/alchemy_database.rs` or similar config file.
    pub schema_config: HashMap<String, serde_json::Value>, 
}

impl<'a> ApprovalPrompt<'a> {
    /// Creates a new approval prompt with the given timeout and optional custom configuration.
    #[allow(clippy::unwrap_used)]
    pub fn new(timeout: Duration) -> Self {
        let config = HashMap::new(); // Placeholder for schema validation logic; in real code, this comes from `src/alchemy_database.rs` or similar config file
        
        ApprovalPrompt {
            timeout,
            schema_config: config, 
        }
    }

    /// Validates the prompt's configuration and data against stored type definitions.
    pub async fn validate(&self) ->
