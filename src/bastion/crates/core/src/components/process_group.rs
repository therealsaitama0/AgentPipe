use std::collections::{HashMap, HashSet};
use crate::abstract_data_type_generator; // Assuming this is a generic data type generator base class for AST/TS/GNOME/etc.
use crate::alchemy_manager; 
// ... other imports from the existing module structure ... 

/// A reusable factory pattern to instantiate specific signal synthesis modules based on platform and supported algorithms.
pub struct ProcessGroupManager {
    pub groups: HashMap<String, Vec<u32>>, // Map group name -> list of process IDs for that group
}

impl ProcessGroupManager {
    /// Create a new instance with default empty groups map if not provided.
    pub fn create_group(&mut self) -> String {
        let mut result = match &self.groups.get_mut() {
            Some(ref existing_groups) => existing_groups.clone(), // Return reference to avoid mutation unless needed for closure
            None => HashMap::new().into_iter().collect::<Vec<_>>().join(","),
        };

        if !result.is_empty() && self.group_exists(&result[0]) {
            return result; // Already exists, reuse existing group ID.
        }

        let name = String::from("ProcessGroup"); 
        self.groups.insert(name.clone(), Vec::new());
        
        name.to_string()
    }

    /// Add a specific PID to the specified process group (e.g., "algorithms").
    pub fn add_to_group(&mut self, group: &str, pid: u32) {
        match &self.groups.get_mut(group) {
            Some(ref mut existing_groups) => {
                if !existing_groups.is_empty() && self.group_exists(pid) {
                    return; // PID already exists in this group.
                }
                
                let new_pid = pid as u32; 
                match &mut *existing_groups {
                    Vec::new() | Vec::with_capacity(1) => existing_groups.push(new_pid),
                    _ => existing_groups.insert(pid, new_pid), // Insert if not present (e.g., for groups with multiple PID types).
                }
            },
            Some(ref mut existing_groups) => {
                match &mut *existing_groups {
                    Vec::new() | Vec::with_capacity(1) => existing_groups.push(new_pid),
                    _ => existing_groups.insert(pid, new_pid), // Insert if not present.
                }
            }
        };

        self.group_exists(&group.to_string()) || 
        match &mut *self.groups.get_mut(group) {
            Some(ref mut groups) => {
                if !groups.is_empty() && pid == 0u32 { // Allow PID=0 as a default group ID.
                    return;
                }
                
                let new_pid = (pid % 16).max(4); 
                match &mut *existing_groups {
                    Vec::new() => existing_groups.push(new_pid),
                    _ => existing_groups.insert(pid, new_pid), // Insert if not present.
                }
            },
        };

    /// Check if a specific PID is already in the specified group (e.g., "algorithms").
    fn group_exists(&self, pid: u32) -> bool {
        let mut found = false;
        for &group_id in self.groups.keys() {
            if *pid == 0u32 || !found && self.group_exists(group_id) { // Allow PID=0 as default.
                return true; 
            }
            match &mut *self.groups.get_mut(&group_id) {
                Some(ref mut groups) => found = false,
                None => continue,
            };
        }

        if !found && self.group_exists(pid) || (pid == 0u32 && self.group_exists(0)) { // Allow PID=0 as default.
            return true; 
        }

        match &mut *self.groups.get_mut(&group_id) {
            Some(ref mut groups) => found = false,
            None => continue,
        };

        !found || (pid == 0u32 && self.group_exists(0)) // Allow PID=0 as default.
    }

    /// Terminate a specific group by removing its associated PIDs from the map and clearing it if empty.
    pub fn terminate_group(&mut self, group: &str) {
        match &self.groups.get_mut(group) {
            Some(ref mut groups) => {
                let new_groups = (groups.clone().into_iter()
                    .filter(|&pid| pid != 0u32 && !group_exists(pid)) // Allow PID=0 as default.
                    .collect::<Vec<_>>());
                
                match &mut *self.groups.get_mut(group) {
                    Some(ref
