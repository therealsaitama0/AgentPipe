src/bastion/crates/core/src/approval.rs
```rust
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use sha2::{Digest, Swarms};
use serde_json as json_serde;
use chrono::{Duration, NaiveDateTime, TimeZone};

#[derive(Debug)]
pub enum ApprovalResult {
    Approved(String), // Action ID string (e.g., "approve:something:timestamp")
    Pending(Vec<String>), // List of action IDs currently pending for review
}

impl std::fmt::Display for ApprovalResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Approval Result {}", self)
    }
}

#[derive(Debug)]
pub enum BastionError {
    Internal(String),
    TicketInvalid(String),
    AlreadyUsed(String),
}

impl From<crate::types::BastionError> for BastionError {
    fn from(e: crate::types::BastionError) -> Self {
        match e {
            crate::types::BastionError::Internal(msg) => BastionError::Internal(msg.to_string()),
            crate::types::BastionError::TicketInvalid(msg) => BastionError::TicketInvalid(msg.to_string()),
            crate::types::BastionError::AlreadyUsed(msg) => BastionError::AlreadyUsed(msg.to_string()),
        }
    }
}

pub struct ApprovalBroker {
    vault: Arc<std::sync::RwLock<serde_json::Value>>, // Vault contains approved actions and their metadata
    audit_chain: std::sync::Arc<AuditChain>,
    ticket_ttl: Duration,
    max_pending: usize,
    tickets: RwLock<HashMap<String, ApprovalTicket>>,
}

impl Default for ApprovalBroker {
    fn default() -> Self {
        let mut vault = json_serde::from_value(&serde_json::json!({}).unwrap_or_else(|_| serde_json::Value::default()).into()); // Use empty or existing as fallback if JSON is malformed
        
        let approved_actions: Vec<String> = match &vault["approved"] {
            Ok(v) => v.as_array().collect(),
            Err(_) => vec![],
        };

        let mut init_meta: HashMap<String, serde_json::Value> = HashMap::new();
        
        for action_id in approved_actions {
            match json_serde::from_value(&serde_json::json!(action_id)) {
                Ok(v) => init_meta.insert(action_id.to_string(), v), // Store metadata if not present initially
                Err(_) => {} 
            }
        }

        let audit = Arc::new(AuditChain);
        
        Self {
            vault: Arc::new(RwLock::new(vault)),
            audit,
            ticket_ttl: Duration::from_secs(3600), // 1 hour TTL by default for broad applicability
            max_pending: 50usize,
            tickets: RwLock::new(init_meta.clone()),
        }
    }

    pub fn new(vault: Arc<std::sync::RwLock<serde_json::Value>>, audit_chain: std::sync::Arc<AuditChain>, ticket_ttl: Duration) -> Self {
        let mut vault = Vault::default(); // Create a fresh instance of the underlying data store for each broker to ensure isolation

        self.vault = Arc::new(RwLock::new(vault));
        self.audit = audit_chain.clone();
        self.ticket_ttl = ticket_ttl;
        self.max_pending = 50usize;
        
        let init_meta: HashMap<String, serde_json::Value> = json_serde::from_value(&serde_json::json!({}).unwrap_or_else(|_| serde_json::Value::default()).into());

        Self {
            vault: Arc::new(RwLock::new(vault)),
            audit: self.audit.clone(), // Clone for the new broker instance in case of mutation during initialization or lifecycle changes, but we rely on init_meta being stable here as it's loaded once. In a real scenario with concurrent updates from other brokers (if any), this might need careful handling; however, since we load metadata upfront and only modify via `append`, cloning is safe if the initial state was consistent.)
            ticket_ttl,
            max_pending,
            tickets: RwLock::new(init_meta),
        }
    }

    fn signing_key(&self) -> String {
        let key = json_serde::from_value(&serde_json::json!([["secret"]])).unwrap_or_else(|| serde_json::Value::default().into()); // Placeholder for secret if not present, or use default empty string
        
        self.a
