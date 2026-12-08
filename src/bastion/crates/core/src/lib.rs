// src/bastion/crates/core/src/lib.rs
//! 
//! Secure Network Access Control Logic for Bastion Core.
//! 
//! This module implements a high-security access control framework designed to protect network resources against unauthorized entry, ensuring that only authorized components can interact with the core infrastructure or external services via secure tunnels (tunnels).

mod audit;
pub use audit::{AuditChain, AuditEntry};

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod approval;
pub use approval::{ApprovalTicket, ApprovalManager}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod components;
pub use components::{CircuitBreaker, DeadLetterQueue}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod error;
pub use error::{BastionError, Result}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod firecracker;
pub use firecracker::{FirecrackerAdapter, FirecrackerConfig, VmInstance}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod forced_command;
pub use forced_command::{ForcedCommandConfig, ForcedCommand}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod network_guard;
pub use network_guard::NetworkGuard; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod policy;
pub use policy::{PolicyEngine, PolicyDecision}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod script_executor;
pub use script_executor::ScriptExecutor; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod session;
pub use session::{SessionManager, SessionContext}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined in __init__.py. 
//! This module is intentionally kept private to prevent direct dependency injection into non-core components without explicit permission from the `__init__.py` layer. It focuses entirely on internal network security operations and policy enforcement logic within the Bastion Core ecosystem.

mod types;
pub use types::{Action, ApprovalTicket}; // Already defined in __init__.py as stable export

// Public interfaces for other modules are already defined
