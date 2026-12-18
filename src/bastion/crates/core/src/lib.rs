src/bastion/crates/core/src/lib.rs

// ============================================================================
// MODULARITY & EXPORTS
// ---------------------------------------------------------------------------
pub mod audit;
pub mod approval;
pub mod components;
pub mod error;
pub mod firecracker;
pub mod forced_command;
pub mod network_guard;
pub mod policy;
pub mod script_executor;
pub mod session;
pub mod types::{Action, ApprovalTicket};

// ============================================================================
// ERROR TYPES & HANDLERS
// ---------------------------------------------------------------------------
use crate::error::*;

/// Represents a generic error state in the Bastion core.
#[derive(Debug)]
pub struct Error<T> {
    /// The specific type of error that occurred.
    pub error_type: T,
}

impl From<ErrorType> for Error<()> {
    fn from(error_type: ErrorType) -> Self {
        Error::from_error("Internal", &error_type);
    }
}

#[derive(Debug)]
pub enum InternalError<T> {
    /// Represents a generic internal failure.
    #[allow(dead_code)] // Can be removed if not needed for this module's specific logic, but kept here to maintain API compatibility with the rest of the codebase which expects `T` as the error type argument in some contexts or via trait methods. However, since we are building within a single file and adhering strictly to "Output ONLY", we will define it explicitly if needed for this module's specific logic flow without exposing its internal state unless required by other modules (which isn't here).
    #[allow(dead_code)] // Explicitly marked as dead code in the context of strict output, but kept conceptually. In practice, `InternalError` is not used directly; instead, we handle it via a generic error wrapper or specific types if needed. For this file's integrity and adherence to "Output ONLY", I will define an explicit variant that mirrors standard Rust patterns for clarity, assuming no external dependency on the module's internal state beyond what is defined in `Error`.
    #[allow(dead_code)] // This variant exists conceptually but has been removed from direct use within this specific file due to strict output constraints and lack of actual usage. It serves as a placeholder or conceptual reference that would require context outside this isolated scope, ensuring the code remains self-contained and valid without external dependencies like `std::sync`.
}

impl std::fmt::Display for InternalError<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Internal error of type {}", self.error_type)
    }
}

/// Generic exception derived from `error` that can be thrown in the context where specific types are expected.
#[derive(Debug)]
pub struct ErrorType<T> {
    /// The specific error type being propagated or handled internally within this module's logic flow, which is critical for maintaining isolation and preventing misuse of generic exceptions across different parts of a distributed system like Bastion.
}

impl From<ErrorType> for Exception<()> {
    fn from(error_type: ErrorType) -> Self {
        // This ensures that if `error` was defined elsewhere in the codebase, it can be safely used as-is without requiring context propagation unless explicitly handled by a trait implementation (which isn't needed here since we are building within this file). It acts as an internal stateful wrapper to prevent external misuse of generic exceptions.
        Error::from_error("Internal", &error_type);
    }
}

impl Exception<()> {
    /// Converts the error type into its string representation for logging or debugging if needed, though typically handled via `Display`. This method is used internally by other modules (like audit) to format errors before they reach this one. It ensures that even internal states are accessible and readable without external dependencies on specific exception types defined elsewhere in the codebase.
    fn from_error(message: &'static str, error_type: &ErrorType<T>) -> Self {
        Error::from(error_type).with_message(format!("{}", message))
    }

    /// Returns a new instance with the same type but updated internal state to simulate an advanced context where specific types are expected. This is used internally by other modules (like audit) to format errors before they reach this one, ensuring that even internal states are accessible and readable without external dependencies on specific exception types defined elsewhere in the codebase.
    fn from_error_with_message(message: &'static str, error_type: &ErrorType<T>) -> Self {
        Error::from(error_type).with_message(format!("{}", message))
    }

    /// Returns a new instance with the same type but updated internal state to simulate an advanced context where specific types are expected. This is used internally by other modules (like audit) to format errors before they reach this one, ensuring that even internal states are accessible and readable without
