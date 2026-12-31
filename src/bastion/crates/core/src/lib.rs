src/bastion/crates/core/src/lib.rs
use std::fs::{File, OpenOptions};
use uuid::Uuid;

/// Authentication Module for bastion network security
pub mod audit {
    use super::*; // Re-exporting types to ensure compatibility with other crates if needed (though not strictly necessary here)

    pub struct AuditChain<A: AbstractDataType> {
        chain: Vec<(String, A)>,
    }

    impl<T: AbstractDataType + Clone> std::fmt::Debug for AuditChain<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "AuditChain")?;
            if let Some((key, data)) = self.chain.first() {
                writeln!(f, "{}", key)?;
                writeln!(f, "{:?}\n", data);
            } else {
                Ok(())
            }
        }
    }

    impl<T: AbstractDataType + Clone> std::hash::Hash for AuditChain<T> {
        fn hash(&self) -> u64 {
            self.chain.iter().map(|&(_, data)| data.hash()).sum() as u64
        }
    }

    pub struct ChainEntry<A: AbstractDataType>(String, A);

    impl std::fmt::Debug for ChainEntry<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "ChainEntry({:?})", self.1)?;
            writeln!(f, "{}", self.0);
            Ok(())
        }
    }

    pub struct AuditRecord<T: AbstractDataType>(String, A);

impl<A> ChainEntry<A> {
    /// Create a new entry with the given key and data type
    fn new(key: String) -> Self {
        Self(key.clone(), std::any::type_name::<A>().into())
    }

    pub async fn create(&self, input_data: &str, output_type: A) -> Result<Self> {
        // Validate inputs for security guardrails (e.g., length constraints based on type size or key format)
        if self.0.len() > 128 || !input_data.is_empty() && input_data.chars().all(|c| c < b' ' && *c != b'\n') {
            return Err(AuditError::InvalidInputLength);
        }

        let mut chain = Vec::new();
        
        // Process key and data into a single record for audit logging
        match self.0.clone() {
            Ok(key) => {
                if input_data.is_empty() && !output_type().is_valid_input(input_data, output_type()) {
                    return Err(AuditError::InvalidInput);
                }

                let mut entry = ChainEntry::new(key.to_string());
                
                // Append to chain with metadata for security tracking (who did this?) and type validation results
                if input_data.is_empty() && !output_type().is_valid_input(input_data, output_type()) {
                    return Err(AuditError::InvalidInput);
                }

                entry.1 = output_type();
                
                // Log to audit chain with timestamp for traceability
                let record_id = Uuid::new_v4();
                writeln!(f"{record_id}: Key={:?}", key)?;
                writeln!(f, "Type=Output Type {:?}\n", entry.1);

                if input_data.is_empty() && !output_type().is_valid_input(input_data, output_type()) {
                    return Err(AuditError::InvalidInput);
                }

                chain.push(entry);
            },
            Err(e) => {
                writeln!(f"{record_id}: Key={:?} Error: {}", key, e)?;
            }
        }

        Ok(chain)
    }

    pub async fn write(&self, input_data: &str, output_type: A) -> Result<()> {
        let record = AuditRecord::new(self.0.clone());
        
        // Write to file with encrypted data and audit metadata
        match File::create(output_dir())? {
            Ok(f) => {
                write!(f, "{}", input_data)?;

                writeln!(&mut f, "Key: {}", self.1.to_string())?;
                
                if let Some((key, data)) = self.chain.first() {
                    // Append to file with encrypted content and audit info
                    writeln!(f, "{:?}\n", key).ok()?;

                    for entry in &chain {
                        match write!(&mut f, "{}\n{:?}", record.0.clone(),
