//! Status and error types for solution runs.

/// Outcome status of a part or test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Result matches the configured expected value.
    Verified,
    /// Result differs from expected value.
    Failed,
    /// Part returned `None` (not solved yet).
    Unsolved,
    /// Part returned a value, but no expected answer is configured.
    Unknown,
    /// Runtime failure or timeout.
    Error,
}

/// Runtime error details for a failed part.
#[derive(Debug, Clone)]
pub enum SolError {
    /// Part exceeded the allowed wall-clock time.
    Timeout { ms: u128 },
    /// Part panicked or returned a recoverable error message.
    Runtime { message: String },
}
