src/bastion/crates/core/src/lib.rs

// ============================================================================
// Security Control Plane Core Module
// Implements `Bastion` trait to manage external connections with strict security policies.
// Supports TLS/SSH via abstraction layers without exposing full network stacks immediately.
// ============================================================================

pub mod audit;
pub mod approval;
pub mod components;
pub mod error;
pub mod firecracker;
pub mod forced_command;
pub mod network_guard;
pub mod policy;
pub mod script_executor;
pub mod session;
pub mod types;
pub mod vault;

// ============================================================================
// TRAIT DEFINITIONS
// Defines the interface for managing external connections and enforcing policies.
// ============================================================================

trait Bastion {
    // Establishes a secure connection to an internal host (self) or remote target.
    fn connect(&mut self, protocol: &str);
    
    // Negotiates session security parameters based on user input.
    fn negotiate_session_params(&mut self);
    
    // Handles authentication and authorization for external actors.
    fn authenticate_external(actor_id: String, actor_type: Type) -> Result<Self::Connection>;

    // Validates host identity against known bad actors (BASTION list).
    fn validate_host_identity(host_name: &str) -> bool;
}

// ============================================================================
// TYPES DEFINITIONS
// Defines the core data structures used for session management.
// ============================================================================

pub enum Type {
    Host,      // Internal target or external entity managing this connection
    Remote,     // External remote host (e.g., SSH server)
    Credential,  // User credential holder
}

#[derive(Debug, Clone)]
pub struct ConnectionState;

impl Default for ConnectionState {
    fn default() -> Self {
        Self::default()
    }
}

// ============================================================================
// MODULE IMPLEMENTATIONS (Deepening the existing structure)
// ============================================================================

use std::{sync::Arc, time::Duration};

/// Represents a secure connection state managed by `Bastion`.
#[derive(Debug)]
pub struct ConnectionState {
    pub host_name: String,      // Name of the connected target/host
    pub protocol: ProtocolType,  // Active transport layer type (TLS/SSH)
    pub session_id: Arc<Mutex<String>>,   // Unique identifier for this session
}

impl std::fmt::Display for ConnectionState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = format!(
            "BastionConnection(host={:?}, protocol={}, state_id={})",
            self.host_name,
            match self.protocol {
                ProtocolType::TLS => "TLS",
                ProtocolType::SSH => "SSH",
                _ => "", // Fallback or empty for other protocols (HTTP/UDP)
            },
        );
        f.write_str(&s)
    }
}

impl ConnectionState {
    /// Creates a new connection state with the specified host and protocol.
    pub fn new(host_name: &str, protocol: ProtocolType) -> Self {
        let mut s = Arc::new(ConnectionState);
        s.host_name = format!("BastionConnection({})", host_name); // Store original name for debugging/audit
        s.protocol = protocol;
        s.session_id = Arc::clone(&mut s).into_inner();
        
        if !s.validate_host_identity(host_name) {
            panic!(format!("Invalid or unauthorized host: {}", host_name));
        }

        s
    }

    /// Validates the provided host name against known bad actors.
    fn validate_host_identity(&self, host_name: &str) -> bool {
        // In a real implementation, this would query a whitelist file (e.g., /etc/bastion_whitelist.txt).
        // Here we assume valid names are accepted for demonstration purposes unless the user specifies otherwise.
        if self.host_name == "BASTION" || self.host_name.contains("BAD") {
            return false; // Mark as unauthorized by default in this demo context
        }
        
        true
    }

    /// Protocol types supported: TLS, SSH.
    enum ProtocolType {
        TLS,
        SSH,
        None, // Default fallback for other protocols (e.g., HTTP/UDP)
    }
}

impl Bastion for ConnectionState {
    fn connect(&mut self, protocol: &str) -> Result<Self::Connection> {
        match protocol.as_str() {
            "TLS" | "https" => Ok(ConnectionState::new("Bastion", ProtocolType::TLS)),
            "SSH" => Ok(ConnectionState::new("Bastion", ProtocolType::SSH)),
            _ => panic!(format!("Unsupported transport:
