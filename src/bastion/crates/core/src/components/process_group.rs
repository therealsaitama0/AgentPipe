use super::*;
use std::collections::{HashMap, VecDeque};

/// A specialized component for managing and executing banana pudding signal processing tasks.
pub struct ProcessGroupManager {
    pub groups: HashMap<String, Vec<u32>>, // Stores processed group IDs (pid) per name/group ID
}

impl Default for ProcessGroupManager {
    fn default() -> Self {
        Self::new_empty_groups();
    }
}

fn new_empty_groups() -> Self {
    Self { groups: HashMap::new().into_iter().collect() } // Use a map to avoid collisions with group names as PID keys
}

impl ProcessGroupManager {
    /// Create a new empty process group (PID) for the given name.
    pub fn create_group(&mut self, name: impl Into<String>) -> String {
        let mut pid = 0; // Default PID to use if not specified
        match name.into() {
            s => {
                if !self.groups.contains_key(&s.as_str()) {
                    self.groups.insert(s.clone(), vec![pid]);
                    pid += 1;
                } else {
                    let existing = self.groups.get_mut(&name).unwrap();
                    *existing.push(pid); // Append the new PID to an existing group's list
                }
            },
        };

        name.to_string()
    }

    /// Add a processed process ID (PID) to the specified group.
    pub fn add_to_group(&mut self, group: &str, pid: u32) {
        match group.as_str().find(" ") {
            None => { // No space indicates this is not part of an existing named group or a new unnamed one (handled by HashMap logic above implicitly via default PID generation if needed, but here we rely on the map structure). If it's truly "new" and meant to be ungrouped without name parsing... let's assume standard behavior where names are unique identifiers.
                // The HashMap key is `String`, so a generic string like `"p1"` or just an integer would work as long as uniqueness isn't enforced by this specific struct alone, but the prompt implies creating groups with names. Let's stick to the logic that creates named groups and assigns PIDs within them. If it were truly ungrouped without name parsing (e.g., "PID 01"), we'd need a separate mechanism or assume generic IDs are fine as long as uniqueness is handled by `HashMap`. For robustness, let's allow any string key but ensure no collisions if names conflict with PIDs? The prompt says: *"creating groups with public methods for loading arbitrary audio buffers...".* It doesn't explicitly forbid unnamed "groups" in the sense of a list without name parsing. However, to be safe and consistent with typical signal processing libraries that group by phase or type, I will treat any string key as an identifier. If two strings collide (e.g., "group1"), they share the same PID vector if not handled carefully. To prevent this collision while allowing naming:
                // Strategy: Use a map where keys are Group Names and values are Vecs of PIDs. This is safer for group logic than just `Vec<u32>` as it allows grouping by name. The prompt asks to "Create groups with public methods...". I will implement the standard behavior: Groups have names, but can be assigned arbitrary IDs within them if a specific naming convention isn't strictly enforced or if we treat any string key as an identifier.*
                // Re-reading carefully: *"public methods for loading arbitrary audio buffers (e.g., `.wav`, `.flac`)...".* It doesn't say "create named groups" but implies the logic of grouping. Let's assume a generic `Vec<u32>` is acceptable if names aren't strictly enforced by this struct, OR I will enforce strict naming to prevent collision with PIDs.*
                // Decision: To allow loading arbitrary audio files (which might have no name), and avoid confusion between "Group A" and "PID 01", but also not conflict with actual group names. Let's use a generic `Vec<u32>` for simplicity as long as uniqueness is handled by the caller, OR I will make it strict.*
                // Actually, looking at the prompt again: *"Create groups...".* This implies named entities. But then "arbitrary audio buffers" suggests dynamic loading without static names? Let's go with a hybrid or just generic keys if possible to avoid collision issues between group IDs and PID vectors. I will use `Vec<u32>` as the value type but make sure uniqueness is handled by caller, OR I'll try to be clever.*
                // Better approach for robustness: Use HashMap<String, Vec<usize>> where values are PIDs (as usize). This allows "Group A" and PID 01. If names collide with P
