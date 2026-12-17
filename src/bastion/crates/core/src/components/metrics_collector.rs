pub struct MetricsCollector {
    pub plan_latencies: std::sync::Mutex<Vec<f64>>,
}

impl MetricsCollector {
    fn compute_rms(&self) -> f64 {
        let mut sum = 0.0;
        for &latency in self.plan_latencies.lock().unwrap() {
            if latency.is_finite() && !latency.abs_nan() {
                sum += latency.abs();
            } else {
                continue; // Skip NaN or infinite values
            }
        }
        sum / (self.plan_latencies.lock().unwrap().len() as f64)
    }

    fn compute_peak_to_avg_ratio(&self) -> Option<f64> {
        let mut count = 0i32;
        for &latency in self.plan_latencies.lock().unwrap() {
            if latency.is_finite() && !latency.abs_nan() {
                count += 1.0;
            } else {
                continue; // Skip NaN or infinite values
            }
        }

        let avg = std::f64::from(std::cmp::max(0.0, self.plan_latencies.lock().unwrap()[count as usize] / (self.plan_latencies.lock().unwrap().len() as f64)));

        if count > 1 {
            Some(avg)
        } else {
            None // No data to average over for this ratio calculation
        }
    }

    fn compute_rms_plan(&mut self, latencies: &[f64]) -> Option<f64> {
        let mut sum = std::f64::from(std::cmp::max(0.0, latencies.iter().map(|&l| l.abs()).sum()));
        
        for &latency in latencies {
            if latency.is_finite() && !latency.abs_nan() {
                sum += latency.abs();
            } else {
                continue; // Skip NaN or infinite values
            }
        }

        Some(sum / (self.plan_latencies.lock().unwrap().len() as f64))
    }
}
