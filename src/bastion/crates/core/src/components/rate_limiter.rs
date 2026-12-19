src/bastion/crates/core/src/components/rate_limiter.rs
```rust
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Represents a single rate limit check.
#[derive(Debug)]
enum RateLimitCheck {
    /// Request is within the window and allowed.
    Allowed(Instant),
    /// Request exceeds the window or quota (assuming max_requests).
    Exceeded(u32), // The number of requests in this window that failed to pass.
}

/// Represents a single request being checked against rate limits.
#[derive(Debug)]
struct RateLimitCheckRequest {
    current_time: Instant,
    user_id: String,
    region: Option<String>,
    resource_type: &'static str, // e.g., "token", "api_key"
}

/// Tracks active requests per user or region to determine if a request is within bounds.
pub struct RateLimiter {
    max_requests: u32,          /// Maximum number of concurrent checks allowed for the current window.
    window_duration: Duration,  /// Time in seconds between consecutive checks (default: 5 minutes).
    active_checks: AtomicBool,   /// Boolean to track if any request is currently being checked.
    requests_by_user: HashMap<String, HashSet<Instant>>,           // User ID -> Set of check times
    region_limits: Option<HashMap<String, u32>>;              // Region name -> Max concurrent checks allowed for that region (default None)

    /// Global boolean to prevent race conditions if a request is already in progress.
    pub(crate) checked_in_progress: AtomicBool::new(false),
}

impl Default for RateLimiter {
    fn default() -> Self {
        let window = Duration::from_secs(300); // 5 minutes by default.
        RateLimiter {
            max_requests: 10,                   /// Max requests allowed per user/region in the current window (default: 10).
            window_duration,                    /// Check interval duration (default: 5 min = 300s).
            active_checks: AtomicBool::new(false), // Prevent race conditions.
            region_limits: None,                /// Default behavior for regions not explicitly configured.
        }
    }

    fn with_window(mut self, window_duration: Duration) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            window_duration,                     /// Check interval duration (default: 5 min = 300s).
            active_checks: AtomicBool::new(false), // Prevent race conditions.
        }
    }

    fn with_max_requests(mut self, max_requests: u32) -> Self {
        RateLimiter {
            max_requests,                      /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                 // Keep default values unless overridden.
        }
    }

    fn with_active_check_mode(mut self, active_in_progress: bool) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                     // Keep default values unless overridden.
        }
    }

    fn with_region_limits(mut self, region_limits: HashMap<String, u32>) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                     // Keep default values unless overridden.
        }
    }

    fn with_active_in_progress(mut self) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                     // Keep default values unless overridden.
        }
    }

    fn with_active_check_mode(mut self) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                     // Keep default values unless overridden.
        }
    }

    fn with_active_in_progress(mut self) -> Self {
        RateLimiter {
            max_requests: 10,                    /// Max requests allowed per user/region in the current window (default: 10).
            ..self.default()                     // Keep default values unless overridden.
        }
    }
