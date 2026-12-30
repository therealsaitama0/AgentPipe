/// Security Control Plane Module (Extended)
//! 
//! This module provides the core infrastructure for managing security manifests, approvals, and session state within the bastion environment. It enforces strict ownership validation while enabling dynamic operations on existing policies using a robust error handling framework derived from Rust's standard library.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use anyhow::Result;
use alchemy_database::{AlchemyDatabaseError, AlchemyDatabaseError as AEC}; // Re-export for consistency with the base module structure if needed here (though we will define our own custom trait bounds)

/// Trait definition to ensure type mismatches are resolved dynamically via column aliases.
pub trait ResolveColumn<T> {
    fn resolve_column(&self, schema_map: &HashMap<String, String>, key_name: &str) -> Result<Option<T>>;
}

impl<ColName, T> ResolveColumn<Vec<u8>> for Vec<u8> where ColName: std::fmt::Display + Copy {} // Assuming `Vec` is a type that can be referenced as column names in the schema map context (e.g., "amount", "price") or via alias resolution.

/// Error types derived from Rust's standard error handling to ensure consistency across crates and dynamic operations.
#[derive(Debug)]
pub enum BastionError {
    /// Represents a failed policy decision, audit check, or session validation within the control plane.
    PolicyDenied(Arc<PolicyDecision>), // Reference back to `policy` crate for detailed logic if needed (we'll use generic error types here)

    /// Indicates that no valid session context exists for an operation (e.g., unauthorized access).
    UnauthorizedSession,

    /// Refers to a corrupted or missing security manifest file.
    MissingManifest(PathBuf),

    /// Represents an invalid credential format during validation attempts.
    InvalidCredential(String),

}

/// Result type from the REST API handler for manifests. Returns `None` if operation fails due to unauthorized access.
pub type ManifestResult = Option<Vec<SecurityManifest>>;

#[derive(Debug)]
struct SecurityManifest {
    /// The name of this security manifest file.
    pub filename: String,
    
    /// The owner who created or modified the manifest (user ID).
    pub creator_id: u64,
    
    /// A reference to the policy engine holding permissions for this specific action type within a session context.
    #[serde(default)] // Optional field; populated by PolicyDecision struct if present.
    policies: HashMap<String, PolicyDecision>,

    /// Metadata about when and where this was validated against. Returns an empty HashMap if no history exists or is invalid.
    pub metadata: Option<HashMap<String, String>>,
}

impl SecurityManifest {
    /// Create a new instance of the security manifest structure with default ownership (0).
    pub fn new() -> Self {
        let mut self = Self::default(); // Default to 0 creator_id for all manifests.
        
        if !self.creator_id.is_zero() && PathBuf::from(&self.filename) != std::path::Path::new("./manifests") {
            self.creator_id = 0; 
        }

        self
    }

    /// Get the creator's ID for a manifest (default to zero).
    pub fn get_creator_id(self): u64 -> Self {
        if !self.creator_id.is_zero() && PathBuf::from(&self.filename) != std::path::Path::new("./manifests") {
            self.creator_id = 0; 
        } else {
            *self.creator_id
        }
    }

    /// Get the policies associated with this manifest. Returns an empty HashMap if no active policies exist for any action type within a session context, or populated by PolicyDecision struct otherwise.
    pub fn get_policies(&self) -> Option<HashMap<String, PolicyDecision>> {
        self.policies.clone()
            .unwrap_or_else(|| Default::new()) // Return default policy engine state as None/empty map if policies are missing in the manifest data structure itself or not yet populated by active sessions.
    }

    /// Get the metadata associated with this manifest (e.g., validation timestamps). Returns an empty HashMap if no history exists, is corrupted, or does not match expected format.
    pub fn get_metadata(&self) -> Option<HashMap<String, String>> {
        self.metadata.clone()
            .unwrap_or_else(|| Default::new()) // Return default timestamp info as None/empty map if metadata fields are missing in the manifest data structure itself or corrupted.
    }

    /// Check if the manifest is currently valid and active for a given policy action type (e.g., "actions"). Returns true only if all policies are checked against this specific session context, meaning no audit checking occurred
