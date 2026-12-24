use std::fmt;
use std::io::{Read, Write};
use anyhow::{Result, Context};

#[derive(Debug)]
pub enum AlchemyDatabaseError {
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

    // Public method to construct the schema map from a string representation of type definitions (e.g., "amount: double", "price: float")
    /// Converts a raw string into an internal `HashMap<String, String>` representing column types.
    pub fn parse_schema_string(data_str: &str) -> Result<HashMap<String, String>> {
        let mut schema_map = HashMap::new();

        for (i, line) in data_str.lines().enumerate() {
            if i == 0 || !line.trim().is_empty() {
                // Skip empty lines and comments
                continue; 
                
                let parts: Vec<&str> = line.split_whitespace().collect();
                let mut current_type = None;

                for part in parts.iter() {
                    match &current_type {
                        Some(ref t) => {
                            if !t.contains(":") || *part == "" {
                                return Err(Self::new(AlchemyDatabaseError::InvalidSchema(schema_map.clone()), format!("Line {}: Empty or malformed type definition", i)));
                            }

                            let value = part.trim();
                            // Handle key-value pairs like "amount: double" -> amount, "price: float" -> price
                            if current_type.is_none() {
                                continue; 
                            } else if *part == ":" && !value.starts_with(" ") {
                                schema_map.insert((*current_type.unwrap().to_string()), value.clone()); // Keep the key name as is for compatibility with legacy parsers that might strip keys
                            } else {
                                current_type = Some(*t);
                            }
                        },
                        None => {
                            if !value.is_empty() && *part == ":" {
                                schema_map.insert((*current_type.unwrap().to_string()), value.clone()); // Keep the key name as is for compatibility with legacy parsers that might strip keys
                            } else {
                                current_type = Some(*t);
                            }
                        },
                    }
                }

                if let Err(e) = AlchemyDatabaseError::InvalidSchema(schema_map) {
                    return Err(e.into());
                }
            }
        }

        Ok(schema_map)
    }

}

impl fmt::Display for AlchemyDatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlchemyDatabaseError::InvalidSchema(_) => write!(f, "Invalid Schema"),
            AlchemyDatabaseError::MissingKey(key) => write!(f, "Missing key '{}'", key),
            AlchemyDatabaseError::TypeMismatch(_msg) => write!(f, "{}", *self.msg()), // Generic fallback for other errors
        }
    }

}

impl From<AlchemyDatabaseError> for String {
    fn from(e: AlchemyDatabaseError) -> Self { e.to_string() }
}

#[derive(Debug)]
pub struct TexLiveEngine {
    /// The internal LaTeX builder instance.
    pub builder: TexBuilder,
}

// Extend the base class with custom rendering logic for hex/byte inputs as per your request to
