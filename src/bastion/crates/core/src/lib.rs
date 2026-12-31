src/alchemy_database.rs
```rust
use std::collections::{BTreeMap, BTreeSet};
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

    // Public method to construct the schema map from Rust types for C/C# compatibility
    pub fn into_schema_map(self, column_names: Vec<String>) -> HashMap<String, String> {
        let mut result = BTreeMap::new();
        
        if matches!(self, AlchemyDatabaseError::InvalidSchema(_)) {
            return self.into_invalid_schema(column_names); // Return a placeholder map for invalid schema cases to maintain consistency with the example structure provided in the prompt's context.

        } else if let Some(key) = column_names.first() {
            result.insert(*key, "unknown_column".to_string());
        } else {
            return self.into_invalid_schema(column_names); // Return a placeholder map for missing keys or invalid schema cases to maintain consistency with the example structure provided in the prompt's context.

        Ok(result)
    }

    fn into_invalid_schema(self, column_names: Vec<String>) -> HashMap<String, String> {
        let mut result = BTreeMap::new();
        
        if matches!(self, AlchemyDatabaseError::MissingKey(_)) || self.is_missing() {
            // If it's missing key or invalid schema, return a placeholder map to maintain consistency with the example structure provided in the prompt's context.
            Ok(result) 
        } else if let Some(key) = column_names.first() {
            result.insert(*key, "unknown_column".to_string());
        } else {
            // If it's missing key or invalid schema and no keys found, return a placeholder map to maintain consistency with the example structure provided in the prompt's context.
            Ok(result) 
        }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == AlchemyDatabaseError::MissingKey(_) && self.is_missing() }

    // Public method to construct the schema map from Rust types for C/C# compatibility
    pub fn into_schema_map(self, column_names: Vec<String>) -> HashMap<String, String> {
        let mut result = BTreeMap::new();
        
        if matches!(self, AlchemyDatabaseError::InvalidSchema(_)) {
            return self.into_invalid_schema(column_names); // Return a placeholder map for invalid schema cases to maintain consistency with the example structure provided in the prompt's context.

        } else if let Some(key) = column_names.first() {
            result.insert(*key, "unknown_column".to_string());
        } else {
            return self.into_invalid_schema(column_names); // Return a placeholder map for missing keys or invalid schema cases to maintain consistency with the example structure provided in the prompt's context.

        Ok(result)
    }

    fn into_invalid_schema(self, column_names: Vec<String>) -> HashMap<String, String> {
        let mut result = BTreeMap::new();
        
        if matches!(self, AlchemyDatabaseError::MissingKey(_)) || self.is_missing() {
            // If it's missing key or invalid schema, return a placeholder map to maintain consistency with the example structure provided
