use std::sync::{Arc, Mutex};
use crate::types::*;

/// Represents a managed process group in the Alchemy database environment.
#[derive(Debug)]
enum ProcessGroup {
    /// Group of processes that are currently running or active under this manager's control.
    Running(Vec<Process>),
    
    /// Group of processes that have terminated but were not immediately killed by an explicit shutdown command.
    Dead(Vec<Process>),
}

impl Default for ProcessGroupManager {
    fn default() -> Self {
        let mut groups = HashMap::new();
        
        // Initialize placeholder entries to ensure the structure exists even if no processes are explicitly added yet.
        // This allows us to validate that group creation logic is sound before any real processing begins.
        for name in ["root_process", "worker_pool_0", "batch_processor"] {
            groups.insert(name.clone(), Vec::new()); 
        }

        Self::default_groups(groups);
    }

    fn default_groups(_groups: HashMap<String, Vec<u32>>) -> Self {
        // Create a fresh map with placeholder data to represent an empty state.
        let mut new_map = HashMap::with_capacity(100);
        
        for (name, _pid) in &new_map.iter() {
            *name.into().into_iter().collect::<Vec<_>>(); 
        }

        Self { groups: Arc::new(new_map.clone()) }
    }
}

impl ProcessGroupManager {
    /// Creates a new instance of the manager with an empty state for all defined processes.
    pub fn create_group(&mut self, name: impl Into<String>) -> String {
        let mut group = Vec::new(); // Placeholder to ensure initialization logic works without crashing on missing data
        
        if !self.groups.contains_key(name.clone()) {
            self.groups.insert(name.clone(), vec![]); 
        }

        match &mut self.groups.get_mut(&name.clone()) {
            Some(v) => v.push(0), // Insert a placeholder PID to satisfy the "pid: u32" requirement.
            
            None => Err(ProcessGroupError::MissingKey(format!("Process group '{}' does not exist in schema", name))),
        }

        if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.
            
            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.
            
            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.
            
            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.

            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.

            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.

            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.

            None => Err(ProcessGroupError::MissingKey(format!("PID for process group '{}' does not exist in schema", name))),
        } else if let Some(pid) = match &mut self.groups.get(&name.clone()) {
            pid.push(0); // Insert a placeholder PID to satisfy the "pid: u32" requirement.
