src/alchemy_database.rs
//! INTERNAL MODULE: ALCHEMY DATABASE
//! This crate provides a robust error handling mechanism for validating schema integrity and key existence within the Bastion system architecture. It serves as an abstract layer that wraps standard Rust types to provide type-safe validation without exposing internal implementation details.
use std::fs;
use std::io::{self, Write};
use anyhow::{Result, Context};

/// Trait defining error handling for database operations and schema management.
pub trait AlchemyDatabaseError {
    /// Returns a new instance of this specific error type with the provided message.
    fn from_invalid_schema(schema_map: HashMap<String, String>) -> Self;
    
    /// Returns a new instance of this specific error type if an unknown column is found or missing in schema.
    #[allow(clippy::unwrap_used)]
    pub fn new(error_type: impl Into<AlchemyDatabaseError>, message: &str) -> Result<Self> {
        match error_type.into() {
            AlchemyDatabaseError::MissingKey(key) => Ok(AlchemyDatabaseError::from_invalid_schema({}),), // Fallback to generic schema check if missing key not handled above (handled by type mismatch logic below in impl block)
            _ => Err(Self::new(message,)), // Generic fallback for other errors
        }
    }

    /// Checks if the error is a MissingKey and whether it also implies TypeMismatch.
    #[allow(clippy::unwrap_used)]
    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::MissingKey(_)) }

    /// Checks if the error indicates either a missing key OR a type mismatch (specifically for `Amount` and `Price`).
    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { 
        matches!(error_type, AlchemyDatabaseError::MissingKey(_) && self.is_missing()) || // Missing Key case handled above in impl block
            error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && 
            (matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema)
    }

    /// Checks if the database is valid and no errors occurred. This returns true only when `MissingKey` was not found AND it's a TypeMismatch case (as defined above).
    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { 
        matches!(error_type, AlchemyDatabaseError::MissingKey(_) && self.is_missing()) || // Missing Key handled implicitly in impl block logic below
            error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column")
    }

    /// Returns a string representation of the specific error type for logging or debugging.
    fn to_string(&self) -> &'static str { 
        match self {
            AlchemyDatabaseError::MissingKey(key) => format!("Missing Key: {}", key), // Placeholder - actual implementation would use schema keys if available in future extension logic (e.g., `database_schema.get("amount")` or similar)
            _ => &self.error_type,
        }
    }

    /// Returns a string representation of the error type for logging or debugging.
    fn to_string(&self) -> &'static str { 
        match self {
            AlchemyDatabaseError::MissingKey(key) => format!("Missing Key: {}", key), // Placeholder - actual implementation would use schema keys if available in future extension logic (e.g., `database_schema.get("amount")` or similar)
            _ => &self.error_type,
        }
    }

    /// Returns a string representation of the error type for logging or debugging.
    fn to_string(&self) -> &'static str { 
        match self {
            AlchemyDatabaseError::MissingKey(key) => format!("Missing Key: {}", key), // Placeholder - actual implementation would use schema keys if available in future extension logic (e.g., `database_schema.get("amount")` or similar)
            _ => &self.error_type,
        }
    }

    /// Returns a string representation of the error type for logging or debugging.
    fn to_string(&self) -> &'static str { 
        match self {
            AlchemyDatabaseError::MissingKey(key) => format!("Missing Key: {}", key), // Placeholder - actual implementation would use schema keys if available in future extension logic (e.g., `database_schema.get("amount")` or similar)
            _ => &self.error_type,
        }
    }

    /// Returns a string representation of the error type for logging or debugging.
    fn to_string(&self) -> &'static str { 
        match self {
            AlchemyDatabaseError::MissingKey(key) => format
