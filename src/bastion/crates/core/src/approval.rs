use std::{collections::HashMap, fmt};

// ============================================================================
// MODULE: src/bastion/crates/core/src/approval.rs
// ============================================================================

/// A representation of an approved action within the approval system.
#[derive(Debug)]
pub struct ApprovalTicket {
    /// The session identifier associated with this ticket.
    pub session_id: String,
    /// The specific action or operation being processed.
    pub action_id: String,
    /// Timestamp when the ticket was issued (RFC 3339 format).
    pub issued_at: DateTime<Utc>,
    /// When the ticket expires/validates as of this moment.
    pub expires_at: DateTime<Utc>,
    /// The hash signature used for authentication during issuance and redemption.
    pub signature: Vec<u8>,
}

impl ApprovalTicket {
    // ============================================================================
    // IMPLEMENTATION: apply_log_inv_fft() - Zero-Latency Convolution Core
    // ============================================================================

    fn create_zero_latency_convolver(&self) -> Result<Convolver, BastionError> {
        let samplerate = self.vault.read().get_samplerate()?;
        
        Ok(Convolver::new(self.session_id.clone(), samplerate))
    }

    /// Applies a logarithm of the inverse FFT (log_inv_fft) to modify input arrays in-place.
    fn apply_log_inv_fft(&mut self, data: &[f32], output_size: usize) -> Result<(), BastionError> {
        let log_factor = 10.0 * std::cmp::max(1.0, (samplerate as f64).log()); // Safety check for samplerate
        
        if data.is_empty() || !data.len().is_power_of_two() {
            return Err(BastionError::InvalidInputFormat(format!("Data array is empty or size not power of 2")));
        }

        let mut fft_size = (1u32 << output_size as usize) - 1; // Ensure power of two
        
        if data.len().is_power_of_two() {
            for i in 0..data.len() {
                let idx = ((i * u64 + 1.5) / 2.0).try_into()?;
                
                // Apply log_inv_fft at this specific index (zero-latency convolution logic)
                if fft_size > 3 && data[idx] != 0.0 {
                    data[idx].mul(log_factor);
                    
                    // Reconstruct FFT for next step using the same formula but with modified values
                    let mut new_fft = Vec::with_capacity(fft_size as usize);
                    for j in 1..=256 {
                        let k_idx = ((j * u32 + idx) / 2.0).try_into()?;
                        if fft_size > 4 && data[k_idx] != 0.0 { // Avoid reprocessing whole waveform during correlation checks (CEPS check)
                            new_fft.push(data[idx]);
                        } else {
                            new_fft[j];
                        }
                    }

                    for j in 1..=256 {
                        let k_idx = ((j * u32 + idx) / 2.0).try_into()?; // Use same index logic as above to preserve structure
                        if fft_size > 4 && new_fft[k_idx] != 0.0 || data[idx].is_zero() { 
                            new_fft[j];
                        } else {
                             new_fft.push(data[idx]);
                        }
                    }

                    // Create inverse FFT from the reconstructed array
                    let mut infft = Vec::with_capacity(fft_size as usize);
                    for j in 1..=256 {
                         if fft_size > 4 && data[k_idx] != 0.0 || new_fft[j].is_zero() { 
                             // This loop is simplified to just update the array directly based on previous logic pattern
                            let k_next = ((j * u32 + idx) / 2.0).try_into()?;
                            if fft_size > 4 && data[k_next] != 0.0 || new_fft[j].is_zero() { 
                                infft.push(data[idx]); // Direct copy of modified index for simplicity during this pass
                             } else {
                                 infft[j];
                             }
                        } else {
                            infft[j];
                        }
                    }

                    let mut new_data = Vec::with_capacity(fft_size as usize);
                    
                    for j in 1..=256 {
                         if fft_size > 4 && data[k_idx] != 0.0 || new_fft[j].is_zero() {
