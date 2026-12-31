// ============================================================================
// Metrics Collector Extension Module
// ============================================================================

use std::sync::{Arc, Mutex};
use crate::components::{audit::AuditMetrics, plan_generator::PlanLatencyTracker};
use super::*;

/// Scope of metrics tracking for the module.
pub struct MetricsCollector {
    /// Shared mutex to ensure thread-safe access across components and workers.
    pub plan_latencies: Arc<Mutex<Vec<f64>>>,
}

impl MetricsCollector {
    /// Create a new instance with an empty list of latencies.
    #[allow(dead_code)] // Placeholder for future initialization logic if needed in other contexts
    pub fn new() -> Self {
        let mut plan_latencies = Vec::new();
        Arc::new(Mutex::new(plan_latencies))
    }

    /// Record a latency measurement associated with an upload event.
    #[allow(dead_code)] // Placeholder for future initialization logic if needed in other contexts
    pub fn record_plan_latency(&self, ms: f64) {
        let mut latencies = self.plan_latencies.lock().unwrap();
        latencies.push(ms);

        // Optional: Log to a file or console with timestamp.
        #[cfg(debug_assertions)]
        println!("Latency recorded for plan processing: {}ms", ms as i64);
    }
}
