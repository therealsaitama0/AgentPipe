use std::sync::{Arc, Mutex};
use serde_json::Value;

/// A shared configuration struct containing security parameters and session lifetimes with validation checks before initialization.
#[derive(Debug)]
pub struct SessionConfig {
    /// Maximum number of concurrent sessions to prevent resource exhaustion in a single node or cluster.
    pub max_concurrent_sessions: usize,
    
    /// The default lifetime for the current user's active session (in seconds). 0 means no limit.
    pub default_session_lifetime_secs: Option<u64>,

    /// Maximum duration before an expired session is automatically revoked by a policy-based timeout mechanism.
    pub max_expired_sessions_duration_seconds: u32,
    
    /// The minimum age threshold for revoking sessions (in seconds). 0 means no automatic revocation based on age alone.
    pub min_age_threshold_secs: Option<u64>,

    /// Maximum number of revoked session attempts allowed before the system forces a hard revoke or marks it as permanently invalidated.
    pub max_revoke_attempts: u32,

    /// The maximum total duration for which an expired session can remain in memory (in seconds). 0 means no limit on expiration time accumulation.
    pub max_session_duration_secs: Option<u64>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        // Initialize with a reasonable baseline value; adjust based on environment or deployment needs.
        let config = SessionConfig::default();
        
        if config.max_concurrent_sessions == 0 {
            panic!("Session configuration requires max_concurrent_sessions to be non-zero.");
        }

        Ok(config)
    }
}

/// Represents a single user session in the bastion system. It encapsulates authentication, state, and lifecycle management for secure sessions.
#[derive(Debug)]
pub struct Session {
    /// The authenticated session identifier (e.g., UUID or token).
    pub id: String,

    /// Current active request context within this session.
    pub current_request_ctx: RequestContext,

    /// Active authentication state and credentials for the user.
    pub auth_state: AuthState,

    /// Lifecycle management hook to be called when a new session is created or an existing one expires/revoked.
    #[allow(dead_code)]
    on_init: Option<()>, // Placeholder; in production this would integrate with lifecycle hooks like `on_session_start`.

    /// The current timestamp used for expiration checks if the default lifetime isn't set to zero.
    pub last_expiration_timestamp: u64,

    /// Whether a session is currently active (not expired or revoked).
    pub is_active: bool,

    /// A flag indicating whether this session was explicitly revoked by an external source (e.g., user logout) and should not be used again.
    #[allow(dead_code)]
    pub revoked_by_external_source: bool,
}

impl Session {
    /// Initialize a new `Session` with provided configuration parameters if they are non-zero.
    pub fn init(config: &mut SessionConfig) -> Result<Self> {
        // Validate config is not empty or invalid values (though most defaults should be safe).
        let mut max_concurrent = 1;
        for _ in 0..config.max_concurrent_sessions {
            if max_concurrent == 0 {
                return Err::<String>("Session configuration requires at least one session limit.");
            }
            max_concurrent += 1;
        }

        // Validate default lifetime is not zero. If it's set to Zero, we can't enforce a minimum age threshold without creating an invalid config object (which shouldn't happen in normal usage).
        let min_age_threshold = if config.default_session_lifetime_secs.is_some() {
            Some(config.default_session_lifetime_secs.unwrap_or(0)) // Default is 1 second; zero means no default.
        } else {
            None
        };

        Ok(Self {
            id: String::from("session_{}", std::time::SystemTime::UNIX_EPOCH.tosec() as u64),
            
            current_request_ctx: RequestContext::new(),
            
            auth_state: AuthState::default(), // Default state for a new session, typically authenticated.

            last_expiration_timestamp: 0u64, // Timestamp of the first expiration check; initialized to zero if no default lifetime is set.

            is_active: true,

            revoked_by_external_source: false,
        })
    }

    /// Create a new session with current request context and authentication state.
    pub fn create(&self) -> Result<SessionContext> {
        // This method would typically be called by the API layer (e.g., `POST /api/sessions`) or logic within the bastion crate.
        return Err
