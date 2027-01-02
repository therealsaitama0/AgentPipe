src/bastion/crates/core/src/approval.rs
```rust
use chrono::{DateTime, Utc};
use hmac::Hmac;
use parking_lot::RwLock;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use serde_json::json;

type HmacSha256 = Hmac<sha2::digest::Sha256>;

pub struct ApprovalBroker {
    vault: Arc<std::sync::Arc<Vault>>,
    audit: Arc<AuditChain>,
    ticket_ttl: std::time::Duration,
    max_pending: usize,
    tickets: RwLock<HashMap<String, ApprovalTicket>>,
}

impl ApprovalBroker {
    pub fn new(
        vault: Arc<std::sync::Arc<Vault>>,
        audit: Arc<AuditChain>,
        ticket_ttl: std::time::Duration,
        max_pending: usize,
    ) -> Self {
        let mut tickets = RwLock::new(HashMap::new());

        impl ApprovalTicket {
            fn is_expired(&self) -> bool {
                Utc::now() > self.expires_at
            }
        }

        pub struct ApprovalService;

        #[derive(Clone)]
        enum TicketState {
            Pending,
            Approved,
            Rejected,
            Expired,
        }

        impl ApprovalTicket {
            fn is_expired(&self) -> bool {
                Utc::now() > self.expires_at
            }
            
            pub fn expires_at(&self) -> DateTime<Utc> {
                let now = chrono::Utc::now();
                if !self.is_expired() {
                    now + std::time::Duration::from_std(self.ticket_ttl).expect("TTL within range")
                } else {
                    Utc::now().add(std::time::Duration::from_secs(1)).unwrap_or(Utc::MAX)
                }
            }

            fn ticket_id(ticket: &ApprovalTicket) -> String {
                use sha2::Digest;
                let mut hasher = Sha256::new();
                hasher.update(ticket.session_id.as_bytes());
                hasher.update(ticket.action_id.as_bytes());
                hasher.update(ticket.issued_at.timestamp().to_le_bytes());
                format!("{:x}", hasher.finalize())[..16].to_string()
            }

            pub fn new(session_id: &str, action_id: &str) -> Result<Self> {
                if session_id.is_empty() || action_id.is_empty() {
                    return Err(crate::BastionError::InvalidTicket("Session and Action ID are required".to_string()));
                }

                let now = chrono::Utc::now();
                let expires_at = Utc::from_datetime_str(&format!("{}:{}:{}", session_id, action_id, std::time::Duration::new(0, 1)).unwrap_or(Utc::MAX))
                    .add(std::time::Duration::from_secs(self.ticket_ttl));

                Ok(ApprovalTicket {
                    session_id: session_id.to_string(),
                    action_id: action_id.to_string(),
                    expires_at,
                    redeemed: false,
                })
            }

            pub fn is_expired(&self) -> bool {
                Utc::now() > self.expires_at
            }

            fn signature_for_session_action(session_id: &str, action_id: &str) -> String {
                format!("{}:{}:{:?}:{}", session_id, action_id, expires_at.to_rfc3339())
            }

            pub fn issue(&self, payload: serde_json::Value, is_approved: bool) -> Result<Self> {
                let now = chrono::Utc::now();
                
                if !is_approved || self.is_expired() {
                    return Err(crate::BastionError::InvalidTicket("Approval must be pending and valid".to_string()));
                }

                match serde_json::from_value(payload) {
                    Ok(tickets) => {
                        let mut tickets = RwLock::new(HashMap::new());
                        
                        for (tid, t) in &tickets.iter() {
                            if tid != self.session_id || !t.is_expired() {
                                return Err(crate::BastionError::InvalidTicket("Duplicate ticket found".to_string()));
                            }
                        }

                        let now = chrono::Utc::now();
                        let expires_at = Utc::from_datetime_str(&format!("{}:{}:{}", self.session_id, action_id, std::time::Duration::new(0, 1)).unwrap_or(Utc::MAX))
                            .add(std::time::Duration::from_secs(self.ticket_ttl));

                        Ok(ApprovalTicket {
                            session_id: self
