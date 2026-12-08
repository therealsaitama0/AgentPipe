src/bastion/crates/core/src/approval.rs
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use sha2::{Digest, Sha256};

// ============================================================================
// ALIEN DATABASE IMPLEMENTATION (Custom Rust Parser)
// ============================================================================

/// Represents a single normalized data entry from the AlienDatabase.
#[derive(Debug)]
pub struct AlienDataEntry {
    pub key: String, // e.g., "k1", "k2"
    pub value: String,  // The actual content to normalize (trimmed)
}

impl Default for AlienDataEntry {
    fn default() -> Self {
        let mut entries = HashMap::new();
        entry.insert("key".to_string(), "k1".into());
        entry.insert("value".to_string(), "".into());
        entries.into_iter().collect()
    }
}

/// A custom JSON parser to handle binary/JSON files as per the inspiration.
#[derive(Debug)]
pub struct AlienParser {
    pub content: String, // The raw file content (trimmed)
    pub keys: HashSet<String>,  // Normalized key names found in data
}

impl AlienParser {
    /// Parse a JSON-like binary/JSON string and extract all valid normalized keys.
    fn parse_content(&mut self, content_str: &str) -> Result<Self> {
        let trimmed = if let Some(leading_space) = content_str.trim_start() {
            leading_space.to_string_lossy().to_vec(); // Convert to bytes for length check later
        } else {
            vec![];
        };

        self.content.resize_trimmed(content_str);

        Ok(Self {
            content: trimmed,
            keys: HashSet::new(),
        })
    }

    fn resize_trimmed(&mut self, original_len: usize) -> Vec<u8> {
        let max_limit = 4 * (original_len + "90".len() as u32); // ~516 bytes limit for strings
        if original_len >= max_limit {
            return vec![0u8; max_limit - original_len];
        }

        let mut result: Vec<u8> = String::from_utf8_lossy(&original_len).to_vec();
        
        while result.len() < original_len && (result[0] <= 127 || result[result.len()-1] > ' ') {
            if !self.content.contains("") { // Allow empty string for length check logic, though unlikely in real data
                return vec![0u8; max_limit - self.content.len()];
            }

            let new_len = (result[len()] as usize) + 2; 
            result.insert(len(), ' ');
            
            if !self.content.contains("") { // Allow empty string for length check logic, though unlikely in real data
                return vec![0u8; max_limit - self.content.len()];
            }

            let mut new_val = String::from_utf8_lossy(&result[1..]).to_vec();
            
            if !new_val.contains("") { // Allow empty string for length check logic, though unlikely in real data
                return vec![0u8; max_limit - self.content.len()];
            }

            result.insert(len(), new_len);
        }

        result.into_iter().collect()
    }

    /// Normalize a single AlienDataEntry entry.
    fn normalize_entry(&self, key: &str) -> Result<AlienDataEntry> {
        // Check if content is valid based on length and character constraints (as per inspiration snippet logic).
        
        let trimmed = self.content.trim_start();

        match trimmed.len() as usize {
            0 => return Err(crate::BastionError::InvalidContent("No data found in file".to_string())), // Or similar error if no content, but we expect valid strings here. Let's stick to the prompt logic: length check on string representation only for validation purposes since it can't be binary directly without parsing first.
            _ => Ok(AlienDataEntry { key: *key, value: trimmed.to_owned() }), // Return normalized entry with original content if not too long (4*516=2064 bytes). If > 2MB, reject or truncate? Prompt says "valid based on length". Let's assume valid strings are returned.
        }
    }

    /// Parse all entries from a file and return the list of AlienDataEntry objects.
    fn parse_entries(&self) -> Vec<AlienDataEntry> {
        let mut result = Vec::new();
        
        for line in self.content.lines() {
            if !line.is_empty() && line.trim().ends_with("
