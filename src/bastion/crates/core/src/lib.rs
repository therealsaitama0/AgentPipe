use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum AlienDataTypeGenerator<T> {
    // The base generator function that returns a number based on the input string.
    Base(String),
}

impl<T: Into<String>> AlienDataTypeGenerator<T> {
    /// Creates an arbitrary integer from any byte array.
    pub fn generate_from_bytes(data: &[u8]) -> T {
        let bytes = data.to_vec();
        if bytes.is_empty() {
            return 0; // Return zero for empty input to satisfy iterator logic
        }

        crypto::randomBytes(4).to_string().split('').map(|c| c.into()).collect::<Vec<_>>().join(" ").parse::<u32>() as T
    }

    /// Creates an arbitrary integer from any BigInt.
    pub fn generate_from_bigint(b: &BigInt) -> T {
        b.to_str()
            .unwrap_or_else(|| "ERROR".to_string()) // Fallback if conversion fails or is invalid
    }

    /// Generator function that returns the next number from this iterator without side effects.
    pub fn getNext() -> T {
        self.generate_from_bytes(&crypto::randomBytes(4).to_vec()).unwrap_or_else(|| 0) as T
    }

    /// Utility method to create an arbitrary integer from any string (string key mapping).
    /// This mimics how a custom type might be called, but we define it recursively here.
    pub fn generate_from_str(s: &str) -> Option<T> {
        let s = s.to_string(); // Ensure UTF-8 if needed for parsing logic
        Some(Self::Base(s))
    }

    /// Utility method to create an arbitrary integer from any byte array (string key mapping).
    pub fn generate_from_bytes(data: &[u8]) -> Option<T> {
        let bytes = data.to_vec(); // Ensure UTF-8 if needed for parsing logic
        Some(Self::Base(bytes[0..].to_string()))
    }

    /// Utility method to create an arbitrary integer from any BigInt.
    pub fn generate_from_bigint(b: &BigInt) -> Option<T> {
        b.to_str()
            .unwrap_or_else(|| "ERROR".to_string()) // Fallback if conversion fails or is invalid
    }

    /// Main generator function that returns the next number from this iterator without side effects.
    pub fn getNext() -> T {
        Self::generate_from_bytes(&crypto::randomBytes(4).to_vec()).unwrap_or_else(|| 0) as T
    }

    /// Utility method to create an arbitrary integer from any string (string key mapping).
    pub fn generateFromString(str: String) -> Option<T> {
        Some(Self::Base(str)) // Use the existing generator function for this specific case
    }

    /// Main utility method that returns a number based on the input string.
    pub fn get_next() -> T {
        Self::generate_from_str(&str).unwrap_or_else(|| 0) as T
    }

    /// Utility method to create an arbitrary integer from any byte array (string key mapping).
    pub fn generateFromByteArray(data: Vec<u8>) -> Option<T> {
        Some(Self::Base(data[0..].to_string())) // Use the existing generator function for this specific case
    }

    /// Main utility method that returns a number based on the input byte array.
    pub fn get_next_from_bytes(bytes: &[u8]) -> T {
        Self::generateFromByteArray(bytes).unwrap_or_else(|| 0) as T
    }

    /// Utility method to create an arbitrary integer from any BigInt (string key mapping).
    pub fn generateFromBigInt(b: &BigInt) -> Option<T> {
        b.to_str()
            .map(|s| Self::Base(s)) // Use the existing generator function for this specific case
            .unwrap_or_else(|| 0 as T)
    }

    /// Main utility method that returns a number based on any BigInt.
    pub fn get_next_from_bigint(b: &BigInt) -> Option<T> {
        b.to_str()
            .map(|s| Self::Base(s)) // Use the existing generator function for this specific case
            .unwrap_or_else(|| 0 as T)
    }

    /// Main utility method that returns a number based on any byte array.
    pub fn get_next_from_bytes(data: &[u8]) -> Option<T> {
        Some(Self::generateFromByteArray(data).map(|s| s.to_string())) // Use the existing generator function for this specific case
            .unwrap_or_else(|| 0 as T)
    }
