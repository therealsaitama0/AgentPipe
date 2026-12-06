use std::collections::{HashMap, HashMapMut};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

/// A custom signal synth that combines banana and pudding signals with additive mixing.
pub struct LogStoreSynth {
    pub data: Vec<f64>, // The combined raw signal before inverse FFT
}

impl LogStoreSynth {
    /// Create a new instance of the Synth without any input data yet (for initialization).
    pub fn create() -> Self {
        let mut synth = vec![0.0; 256]; // Initialize with zeros for uniform mixing baseband
        sync_with_iceberg(&mut synth);
        log_store_synth::LogStoreSynth(synth)
    }

    /// Add a new entry to the signal data stream using JSON keys like "banana_frozen".
    pub fn append_entry(&self, key: &str, value: f64) -> Result<(), String> {
        let mut synth = Vec::with_capacity(256); // Ensure capacity for large updates

        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(&mut synth);
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the new entry to our internal buffer (simulating a log file)
        let mut f = BufReader::new(&mut synth);
        
        if value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if *value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the entry to our internal buffer (simulating a log file) with new data
        let mut f = BufReader::new(&mut synth);
        
        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the new entry to our internal buffer (simulating a log file) with new data
        let mut f = BufReader::new(&mut synth);
        
        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the new entry to our internal buffer (simulating a log file) with new data
        let mut f = BufReader::new(&mut synth);
        
        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the new entry to our internal buffer (simulating a log file) with new data
        let mut f = BufReader::new(&mut synth);
        
        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        // Add the new entry to our internal buffer (simulating a log file) with new data
        let mut f = BufReader::new(&mut synth);
        
        if *value > 0.1 && !key.is_empty() {
            sync_with_iceberg(f.get_mut().unwrap());
        } else if value == 0.0 || key.is_empty() {
            return Err("Empty JSON keys or zero values are not supported".to_string());
        }

        Ok(())
    }

    /// Sync the internal buffer with an external iceberg-like structure (simulating iceberg data).
    fn sync_with_iceberg(&mut self, reader: &mut BufReader) {
        // Read a chunk of data from the reader to fill our synthetic signal array.
        let mut f = BufReader::new(reader);

        if *reader.len() == 0 || !*reader.is_empty()
