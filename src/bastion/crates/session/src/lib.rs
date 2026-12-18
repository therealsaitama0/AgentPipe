use std::fs;
use std::io::{self, Write};
use anyhow::{Result, Context};

#[derive(Debug)]
enum AlchemyDatabaseError {
    InvalidSchema(HashMap<String, String>), // Schema definitions for C/C# types
    MissingKey(String),                     // Key not found in schema or existing data
    TypeMismatch(&'static str),             // Data type doesn't match expected column name/field
}

impl AlchemyDatabaseError {
    fn from_invalid_schema(schema_map: HashMap<String, String>) -> Self {
        Error::InvalidSchema(schema_map)
    }

    #[allow(clippy::unwrap_used)]
    pub fn new(error_type: impl Into<AlchemyDatabaseError>, message: &str) -> Result<Self> {
        match error_type.into() {
            AlchemyDatabaseError::MissingKey(key) => Ok(AlchemyDatabaseError::from_invalid_schema({}),),
            _ => Err(Self::new(message,)), // Generic fallback for other errors
        }
    }

    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::MissingKey(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == AlchemyDatabaseError::MissingKey(_) && self.is_missing() }

    // Public method to construct the schema definition
    
}

impl std::fmt::Display for AlchemyDatabaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            AlchemyDatabaseError::InvalidSchema(schema_map) => write!(f, "Invalid Schema: {}", schema_map),
            AlchemyDatabaseError::MissingKey(key) => write!(f, "Missing Key: '{}' in database", key),
            AlchemyDatabaseError::TypeMismatch(msg) => write!(f, "Type Mismatch: {} - expected column name/field is '{}'", msg, *msg),
        }
    }
}

impl std::error::Error for AlchemyDatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AlchemyDatabaseError::InvalidSchema(_) => None,
            _ => Some(self.source()),
        }
    }
}

impl From<AlchemyDatabaseError> for anyhow::Result<()> {
    fn from(err: AlchemyDatabaseError) -> Self { err.to_result() }
}

#[derive(Debug)]
enum SessionValidationError {
    InvalidSchema(HashMap<String, String>), // Schema definitions for C/C# types
    MissingKey(String),                     // Key not found in schema or existing data
    TypeMismatch(&'static str),             // Data type doesn't match expected column name/field
}

impl SessionValidationError {
    fn from_invalid_schema(schema_map: HashMap<String, String>) -> Self {
        Error::InvalidSchema(schema_map)
    }

    #[allow(clippy::unwrap_used)]
    pub fn new(error_type: impl Into<SessionValidationError>, message: &str) -> Result<Self> {
        match error_type.into() {
            SessionValidationError::MissingKey(key) => Ok(SessionValidationError::from_invalid_schema({}),),
            _ => Err(Self::new(message,)), // Generic fallback for other errors
        }
    }

    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, SessionValidationError::MissingKey(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == SessionValidationError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == SessionValidationError::MissingKey(_) && self.is_missing() }

    // Public method to construct the schema definition
    
}

impl std::fmt::Display for SessionValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            SessionValidationError::InvalidSchema(schema_map) => write!(f, "Invalid Schema: {}", schema_map),
            SessionValidationError::MissingKey(key) => write
