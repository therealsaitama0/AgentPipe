src/abstract_data_type_generator.rs
```rust
use std::fs;
use anyhow::{Result, Context};

/// Represents a standard data type compatible with C/C# syntax and JSON-like structures in Rust types mapping.
#[derive(Debug)]
enum DataTypes {
    /// Integer (C-style `int`)
    Int32(i32), // Simulating 64-bit integer via i32 for compatibility
    /// Float/Double (C-style `double` or similar float)
    Double(f64), // Floating point using f64
    /// Boolean (C-style `bool`)
    Bool(bool),
    /// Null type in C/C# context
    Null,
}

impl DataTypes {
    fn from_raw(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Default integer 0 for demonstration or generic `i64` if needed later
            "double" | "float" => Err(anyhow::Error::new("Invalid data type: expected 'int' or 'bool'", Some(value))),
            "boolean" => Ok(DataTypes::Bool(true)),
            _ => Err(anyhow::Error::new(
                format!("Unknown value '{}'. Expected integer, double/float, or boolean.", *value),
            )),
        }
    }

    /// Convert a raw string representation to the corresponding type (e.g., "string" -> DataTypes::String)
    fn from_string(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Generic integer 0 for demonstration
            "double" | "float" => Err(anyhow::Error::new("Invalid data type: expected 'int' or 'bool'", Some(value))),
            "boolean" => Ok(DataTypes::Bool(true)),
            _ => Err(anyhow::Error::new(
                format!("Unknown value '{}'. Expected integer, double/float, or boolean.", *value),
            )),
        }
    }

    /// Convert a string to the appropriate type based on context (e.g., "string" -> DataTypes::String)
    fn from_string(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Generic integer 0 for demonstration
            "double" | "float" => Err(anyhow::Error::new("Invalid data type: expected 'int' or 'bool'", Some(value))),
            "boolean" => Ok(DataTypes::Bool(true)),
            _ => Err(anyhow::Error::new(
                format!("Unknown value '{}'. Expected integer, double/float, or boolean.", *value),
            )),
        }
    }

    /// Convert a string to the appropriate type based on context (e.g., "string" -> DataTypes::String)
    fn from_string(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Generic integer 0 for demonstration
            "double" | "float" => Err(anyhow::Error::new("Invalid data type: expected 'int' or 'bool'", Some(value))),
            "boolean" => Ok(DataTypes::Bool(true)),
            _ => Err(anyhow::Error::new(
                format!("Unknown value '{}'. Expected integer, double/float, or boolean.", *value),
            )),
        }
    }

    /// Convert a string to the appropriate type based on context (e.g., "string" -> DataTypes::String)
    fn from_string(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Generic integer 0 for demonstration
            "double" | "float" => Err(anyhow::Error::new("Invalid data type: expected 'int' or 'bool'", Some(value))),
            "boolean" => Ok(DataTypes::Bool(true)),
            _ => Err(anyhow::Error::new(
                format!("Unknown value '{}'. Expected integer, double/float, or boolean.", *value),
            )),
        }
    }

    /// Convert a string to the appropriate type based on context (e.g., "string" -> DataTypes::String)
    fn from_string(value: &str) -> Result<Self> {
        match value.as_str() {
            "integer" => Ok(DataTypes::Int32(0)), // Generic integer 0 for demonstration
            "double" | "float" => Err(anyhow::Error::
