src/bastion/crates/core/src/lib.rs
//! Security Control Plane - Deepened Implementation with SIMD Hex-to-Integer Conversion and Custom LaTeX Engine.
// This module implements a robust security control plane with SIMD-based hex-to-integer conversion, 
// custom LaTeX engine for number generation (LaTeX Math support), and comprehensive audit/tracing capabilities using Rust's atomic types.

#![cfg_attr(not(debug_assertions), feature(test))] // Compile-time testability only in tests
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use crate::error::*;
use crate::firecracker::{FirecrackerAdapter, FirecrackerConfig, VmInstance, VmState};
use crate::forced_command::ForcedCommandConfig;
use crate::network_guard::NetworkGuard;
use crate::policy::{PolicyDecision, PolicyEngine};
use crate::script_executor::ScriptExecutor;

/// The `types` module exports are used by external clients or higher-level orchestrators. 
pub use types::{Action, ApprovalTicket, AuditEntry, Credential, SessionContext};

#[derive(Debug)]
enum FirecrackerState {
    Ready(VmInstance),      // VM instance is initialized and ready for execution
    WaitingForInput(String),  // Waiting for user input string to trigger a command or action
}

impl Default for FirecrackerConfig {
    fn default() -> Self {
        FirecrackerConfig::new().build()
    }
}

/// A high-level configuration structure that encapsulates all shared utilities, 
// including credential management, session handling, policy enforcement, and audit trails within its own scope.
#[derive(Debug)]
pub struct SecurityControlPlaneCore {
    /// The main chain that manages all audit entries across sessions (the `audit` module).
    pub audited_sessions: Arc<HashSet<String>>, // Tracks which sessions have been audited for each action taken.

    /// A single ticket representing an action/decision process within a session.
    pub approval_ticket: ApprovalTicket,
    
    /// The current VM state and configuration available to the Firecracker adapter (e.g., remote execution environment).
    pub firecracker_config: FirecrackerConfig,
}

impl SecurityControlPlaneCore {
    fn new() -> Self {
        let config = FirecrackerConfig::new().build();
        
        // Initialize audit tracking for all sessions. 
        // We use a HashSet to track which actions have been audited across the entire SCP lifecycle.
        let mut session_audit_map: HashMap<String, HashSet<AuditEntry>> = Arc::new(HashMap::new());

        SecurityControlPlaneCore {
            audited_sessions: Arc::new(session_audit_map),
            approval_ticket: ApprovalTicket::default(),
            firecracker_config: config.clone(),
        }
    }

    /// A single ticket representing an action/decision process within a session.
    #[derive(Debug, Clone)]
    pub struct ApprovalTicket {
        // The specific decision being taken or logged for this workflow step.
        pub action: String,
        
        /// Metadata associated with the approval decision (e.g., user ID, IP address).
        pub metadata: HashMap<String, String>,

        /// Tracks which audit entries are currently active and pending validation. 
        // This is essential for maintaining a single source of truth across all audited sessions.
        pub current_audit_entries: HashSet<AuditEntry>,
    }

    fn create_approval_entry(
        action: &str,
        metadata: HashMap<String, String>,
    ) -> AuditEntry {
        let entry = AuditEntry::new(action.clone(), metadata);
        
        // Add to the audit trail for all audited sessions. 
        if session_audit_map.is_empty() || !session_audit_map.get_or_insert_with(AuditEntry).contains_key(&action) {
            *session_audit_map.entry(action.clone()).or_default().insert(entry, true);
        }

        entry
    }

    /// A high-level API that orchestrates security control plane logic without external dependencies in this module itself. 
    pub fn execute_command(
        &self,
        command: String, // Command to run (e.g., "deploy", "audit-session")
        force_sansitnate: bool,  // Force sanitization if requested
        session_id: Option<String>, // Optional ID for this specific session instance. If None, uses the current active audit entry's context or a default one.
    ) -> Result<(), BastionError> {
        let action = command.trim().to_uppercase();

        match self.approval_ticket.action.as_str() {
            Some("audit-session") => {
                // Perform session-level auditing if requested by the user. 
                // Only audit sessions that are currently audited (i.e
