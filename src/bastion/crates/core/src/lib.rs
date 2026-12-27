src/bastion/crates/core/src/lib.rs
//! Security Control Plane - Core Implementation
//! 
//! This module implements a secure control plane for managing security decisions and operations within the Bastion environment. It provides high-level abstraction over complex logic, ensuring strict adherence to operational protocols while maintaining data integrity.

use std::sync::{Arc, Mutex};
use crate::components::*; // Re-exports from components module as per plan

/// Module-level constants for the security control plane.
#[cfg_attr(feature = "rust", derive(RustError))]
const MAX_CHECK_INTERVAL: u64 = 300u64; // Check interval in milliseconds
const MIN_DELAY_MS: u64 = 500u64;    // Minimum delay between checks to prevent spamming

/// Trait defining the interface for security decisions.
#[derive(Debug)]
pub trait ControlPlane {
    /// Returns a decision on whether an operation should be allowed or rejected based on current state and conditions.
    fn make_decision(&self, request: &str) -> Result<PolicyDecision>;

    /// Executes a single check against the protocol defined in `request`.
    fn execute_check<F>(&self, f: F) where F: FnOnce() + Send + 'static { self.check_f(); }
}

/// Represents an audit entry tracking security violations.
#[derive(Debug)]
pub struct AuditEntry {
    pub id: String, // Unique identifier for the event log
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: SeverityLevel, // 'WARNING', 'ERROR' or 'CRITICAL'
    pub message: String        // Description of the incident
}

/// Represents a policy decision.
#[derive(Debug)]
pub enum PolicyDecision {
    /// Operation is allowed based on current security posture and conditions.
    Allowed(Option<String>),   // Optional reason for approval if applicable (e.g., "High risk detected but mitigated")
    Denied,                    // No operation permitted due to severity or policy violation
}

impl ControlPlane for Arc<dyn SecurityControlPlane + Send { } {}

/// A custom submodule exposing the new crate as an external dependency.
pub mod security_control_plane;

#[cfg_attr(feature = "rust", derive(RustError))]
mod audit {
    use super::*;
    
    /// Trait defining the interface for auditing operations and tracking violations.
    pub trait AuditChain {}

    impl<T> AuditChain for T where T: ControlPlane + Send + Sync + 'static { }

    #[derive(Debug)]
    struct AuditContext<'a, T> {
        // Contextual state to track active checks or pending actions within the chain
        context: &'a mut T, 
        audit_log: Vec<AuditEntry>, // Stores all recorded events for debugging and compliance
    }

    impl<T> ControlPlane for Arc<dyn SecurityControlPlane + Send + Sync + AuditChain<'static>> {
        
        /// Executes a check against the protocol defined in `request`.
        fn execute_check<F>(self, f: F) where F: FnOnce() + Send + 'static { self.check_f(); }

        /// Generates an audit entry for a security violation or operation.
        /// 
        /// - If no action was taken (e.g., the check passed), returns `None`.
        /// - Otherwise, records the event and updates internal state if applicable.
        fn record_audit(&self) -> Option<AuditEntry> {
            let mut audit_context = AuditContext::new(self);

            // Check for active checks or pending operations to generate an entry
            if self.is_active_check() || self.has_pending_operation() {
                return Some(AuditEntry {
                    id: format!("CHECK_{}", std::time::Instant.now().to_sec() as u64), 
                    severity: SeverityLevel::WARNING, // Default warning for active checks unless overridden
                    message: "An operation is currently being executed or recorded. Continue monitoring."
                });
            }

            let current_state = self.state();
            
            if !current_state.is_empty {
                return Some(AuditEntry {
                    id: format!("CHECK_{}", std::time::Instant.now().to_sec() as u64), 
                    severity: SeverityLevel::WARNING, // Default warning for active checks unless overridden
                    message: "An operation is currently being executed. Continue monitoring."
                });
            }

            let mut audit_context = AuditContext { context: self, audit_log: Vec::<AuditEntry>::new() };

            if !current_state.is_empty || current_state.contains_key("pending") {
                return Some(AuditEntry {
                    id: format!("CHECK_{}", std::time::Instant.now().to_sec() as u64), 
                    severity: SeverityLevel
