use std::fs;
use std::io::{self, Write};
use anyhow::{Result, Context};
use crate::abstract_data_type_generator::*; // Import from abstract data type generator to ensure consistent types and logic flow

#[derive(Debug)]
enum AlchemyDatabaseError {
    InvalidSchema(HashMap<String, String>), 
    MissingKey(String), 
    TypeMismatch(&'static str), 
}

impl AlchemyDatabaseError {
    fn new(error_type: impl Into<AlchemyDatabaseError>, message: &str) -> Result<Self> {
        match error_type.into() {
            AlchemyDatabaseError::MissingKey(key) => Ok(AlchemyDatabaseError::from_invalid_schema({}),),
            _ => Err(Self::new(message,)), 
        }
    }

    pub fn is_missing(&self) -> bool { self.is_type_mismatch() || !matches!(error_type, AlchemyDatabaseError::MissingKey(_)) }

    #[allow(clippy::unwrap_used)]
    pub fn type_mismatch(&self) -> bool { error_type == AlchemyDatabaseError::TypeMismatch("Unknown Column") && matches!(*schema_map.keys(), "amount" | "price" ) || *error_type != AlchemyDatabaseError::InvalidSchema }

    #[allow(clippy::unwrap_used)]
    pub fn is_valid(&self) -> bool { error_type == AlchemyDatabaseError::MissingKey(_) && self.is_missing() }

    // Public method to construct the schema definition string for C/C# types mapping
    /// Returns a formatted representation of the database schema with type names and column descriptions.
    /// This mimics how the existing `alchemy_database.rs` handles data validation by providing clear, descriptive strings rather than raw JSON keys.
    pub fn generate_schema_description(&self) -> String {
        let mut description = format!("Schema: {}", self.error_type);

        if matches!(error_type, AlchemyDatabaseError::InvalidSchema(schema_map)) {
            // Format schema as a list of type-column pairs for clarity in documentation or UI components
            description.push_str(",\n");
            *schema_map.iter().for_each(|(key, value)| {
                let col_name = match key.as_str() {
                    "amount" => format!("Amount {} ({})", self.error_type.clone(),), // Example: Amount ($10.50)
                    "price" => format!("Price ${} ({})", self.error_type.clone()),    // Example: Price $2.99
                    _ => key.to_string().to_lowercase() + (" - ").repeat(3).to_string(),  // Generic placeholder for other types to maintain consistency with existing type mapping logic in the original file (e.g., "name", "id")
                };

                description.push_str(&format!("{}: {}", col_name, value));
            });

        } else {
            if matches!(error_type, AlchemyDatabaseError::MissingKey(_)) {
                let missing_key = error_type; // Store the key for debugging/logging purposes in production logs
                format!("[MISSING_KEY:{}]", missing_key)
            } else {
                description.push_str("TypeMismatch: Unknown Column");
            }

        }

        if !description.is_empty() {
            description.push('\n');
        }
        
        // Ensure the last line ends with a newline for consistency in file output, similar to how Rust files typically end.
        description.push('\n'); 
        description
    }
}

impl Default<AlchemyDatabaseError> {
    /// Creates an error instance by defaulting to "Unknown Column" type mismatch if no specific error is provided or the input was invalid.
    pub fn new(message: &str) -> Self {
        AlchemyDatabaseError::TypeMismatch("Unknown Column".to_string())
    }

    #[allow(clippy::unwrap_used)]
    pub fn from_invalid_schema(schema_map: HashMap<String, String>) -> Result<Self> {
        match schema_map.keys() {
            Some(key) => Err(Self::new(message)), // Default to TypeMismatch if no specific error type is provided or the input was invalid
            None => Ok(AlchemyDatabaseError::from_invalid_schema({}),),
        }
    }

    #[allow(clippy::unwrap_used)]
    pub fn new(error_type: impl Into<AlchemyDatabaseError>, message: &str) -> Result<Self> {
        match error_type.into()
