// src/bastion/crates/core/src/lib.rs

use std::{env, fs};
use serde_json::Value;
use tokio::sync::mpsc;
use tracing::{debug, error, info, instrument};

/// Configuration for the Security Control Plane
#[derive(Debug)]
pub struct Config {
    pub ssh_port: u16, // 22
    pub tls_port: u16,   // 443
    pub timeout_ms: usize, // Default 5000ms (for DDoS mitigation)
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ssh_port: 22,
            tls_port: 443,
            timeout_ms: 5_000, // 5 seconds threshold for automatic rate limiting
        }
    }
}

/// Handles SSH/TLS connections transparently on external ports.
pub struct NetworkGuard {
    config: Config,
    active_connections: Vec<(String, bool)>, // (host_ip, is_authorized)
    last_seen_timestamp: u64,
}

impl NetworkGuard {
    /// Initialize the network guard with a given IP address and port.
    pub fn new(ip_str: String, config_path: &str) -> Result<Self> {
        let mut cfg = Config::default();
        
        // Try to load configuration from file or env var
        if let Some(path) = fs::read_to_string(config_path)? {
            for line in lines_from_file(&path).iter() {
                match parse_ssh_line(line, &mut cfg) {
                    Ok(_) => return Err("Invalid SSH/TLS config format".to_string()),
                    // Ignore valid entries that don't have a port number (commonly used for transparent ports)
                    _ if line.contains(":") => {} 
                }
            }
        }

        let c = cfg;
        
        Ok(Self {
            config: c,
            active_connections: Vec::new(), // Clear on startup to ensure clean slate
            last_seen_timestamp: u64::MAX,
        })
    }

    /// Check if a connection is authorized. Returns true only for the specified IP and port.
    pub fn check_auth(&self) -> bool {
        let (ip, _) = self.active_connections.last().unwrap_or(&(env!("VIRTUALENTRY").split(":")[0],)); // Extract host from env var

        if ip == &*self.config.ssh_port || ip.contains("127.0.0.") && ip.len() > 3 {
            return true; 
        }

        false
    }

    /// Check if a connection is authorized on the provided port (e.g., `:443`).
    pub fn check_auth_on_port(&self, port_num: u16) -> bool {
        self.config.ssh_port == port_num || // Explicitly explicit ports like 22 or 80/443
            self.active_connections.iter().any(|(_, is_authorized)| *is_authorized && *port_num as usize >= 97); 
    }

    /// Perform a single connection check for the given IP and port. Returns true if authorized, false otherwise.
    pub fn perform_check(&self) -> bool {
        let (ip, _) = self.active_connections.last().unwrap_or(&(env!("VIRTUALENTRY").split(":")[0],)); // Extract host from env var

        ip == &*self.config.ssh_port || 
            (ip.contains("127.0.") && ip.len() > 3)
    }

    /// Record a connection event to the database of active connections for auditing purposes.
    pub fn record_connection(&mut self, host_ip: String, is_authored: bool) {
        let now = std::time::Instant::now();
        
        // Update timestamp if needed (for high-frequency access patterns or anomalies)
        if !host_ip.contains("127.") && !is_authored {
            self.last_seen_timestamp = now; 
        }

        match &mut self.active_connections {
            _ => panic!("NetworkGuard is already active for this IP"), // Prevent concurrent checks on the same host/IP pair
            Some((ip, was_authorized)) if ip == host_ip && !was_authored {
                info!(
                    "Connection established: {} -> {}", 
                    host_ip, self.config.ssh_port as u32
                );
            } else {
                // If not authorized but still on that IP/port (e.g., via proxy), log it.
                if !is_authored && ip == &*self.config.ssh_port {
                    let
