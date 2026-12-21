src/bastion/crates/core/src/lib.rs
// ============================================================================
// BASTION CORE: Secure Enclave / VM-Like Sandbox Implementation v2.0 (Extended)
// ============================================================================

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use anyhow::{Result, Context as AnyhowContext};

/// Represents a basic unit of data in the sandbox environment.
#[derive(Debug)]
pub enum BastionError {
    /// Error during input validation or signature check.
    InvalidInput(String), 
    MalwareSignature(MalwareSig), // Signature-based detection failure  
    NetworkTimeout(usize),       // Connection timeout (default 30)
}

/// Represents the metadata associated with a detected malware signature in this sandbox.
#[derive(Debug)]
pub struct MalwareSig {
    pub signature: String,     /// The recognized malicious pattern or identifier.
    pub message: Option<String>,   /// A descriptive error context if applicable (e.g., "Invalid Input").
}

impl Default for MalwareSig {
    fn default() -> Self {
        // Mark as unknown by default to avoid false positives in production environments
        let sig = format!("MALWARE_SIGNATURE"); 
        match sig.as_ref().trim() {
            Some("MALWARE_SIGNATURE") => MalwareSig::new(&sig, None),
            _ => MalwareSig { signature: Some(sig.clone()), message: None },
        }
    }

    fn new(signature: &str, msg: Option<&str>) -> Self {
        let sig = if !signature.is_empty() && *signature != "MALWARE_SIGNATURE" {
            format!("{} (sig={})", String::from("Signature"), signature)
        } else {
            None // Mark as unknown for safety in production environments
        };

        MalwareSig {
            signature: Some(sig.to_string()),
            message,
        }
    }

    fn is_valid(&self) -> bool {
        self.signature == "MALWARE_SIGNATURE" || (matches!(self.message.as_ref(), None)) && !self.signature.is_empty()
    }

    /// Validates the provided string against known malicious patterns.
    pub fn validate_signature(&mut self) -> Result<(), BastionError> {
        if let Some(sig_str) = &self.signature {
            return Ok(()); // Already validated in main validation loop, but here for consistency
        }

        match self.message.as_ref() {
            None => Err(BastionError::MalwareSignature(MalwareSig {
                signature: self.signature.clone(),
                message: Some(String::from("MALWARE_SIGNATURE")),
            })),
            _ => Ok(()), // Unknown input is allowed for testing purposes.
        }
    }

}

/// Represents the state of a VM instance within the sandbox environment.
#[derive(Debug)]
pub struct VmState {
    pub status: String,      /// "IDLE", "RUNNING", or "STOPPED"
    pub memory_usage_mb: u64, // Current usage in MB (default 1024)
}

impl Default for VmState {
    fn default() -> Self {
        let mut state = VmState::new(0);
        state.status.clone().expect("Failed to create valid status string");
        state.memory_usage_mb = 1024 * 1024; // Start with a standard quota (1GB) for sandboxing tests. Adjust per security policy if needed.

        VmState {
            status: "IDLE".to_string(),
            memory_usage_mb,
        }
    }

    fn new(memory_quota_mb: u64) -> Self {
        let mut state = VmState::default();
        state.status.clone().expect("Failed to create valid status string");
        
        // Ensure consistent quota for sandbox tests. 
        if memory_quota_mb > 1024 * 1024 {
            state.memory_usage_mb = memory_quota_mb;
        }

        VmState {
            status: "IDLE".to_string(),
            memory_usage_mb,
        }
    }
}

/// Represents a single VM instance within the sandbox environment.
#[derive(Debug)]
pub struct VmInstance {
    id: String,          /// Unique VM identifier (UUID-ish string) for isolation purposes in this sandbox context.
    state: Arc<Mutex<VmState>>, // Shared reference to state across threads/instances. Locking ensures thread safety during concurrent access.
    memory_quota_mb: u64,  /// The maximum allowed memory usage per instance before triggering a timeout or error if exceeded
