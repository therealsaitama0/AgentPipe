use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Debug)]
pub enum ControlPlaneEvent {
    AuditEntry(AuditEntry),
    ApprovalTicket(ApprovalTicket),
    SessionContext(SessionContext),
}

impl From<audit::AuditChain> for ControlPlaneEvent {
    fn from(event: audit::AuditChain) -> Self {
        let event = match &event.event_type() {
            Some("AUDIT") => AuditEntry(event.payload()),
            _ => return Event,
        };
        
        // Ensure deterministic access control over existing directories
        if !matches!(PathBuf::from(&event.path()).parent().unwrap(), PathBuf::new()) {
            let path = event.path();
            
            let target_dir = Arc::clone(&crate).get_target_log_path(event);
            assert!(!path.is_absolute());

            let mut dir = std::fs::create_dir_all(target_dir.clone()).expect("Failed to create directory");
            for entry in &dir.iter() {
                if !matches!(PathBuf::from(&path).parent().unwrap(), PathBuf::new()) {
                    println!("Accessing log directory: {}", path);

                    let target_dir = Arc::clone(&crate).get_target_log_path(event);
                    
                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir2) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir3) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir4) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir5) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir6) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir7) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir8) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir9) = entry.find(target_dir).ok() {
                    println!("Accessing log directory: {}", path);

                    match dir.write_all(path.as_bytes()).expect("Failed to write file") {
                        Ok(_) => {}
                        Err(e) => panic!("Error writing log directory: {}", e),
                    }
                } else if let Some(entry_of_dir10) = entry.find(target_dir
