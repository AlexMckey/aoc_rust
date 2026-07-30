//! Status and error types for solution runs.

/// Outcome status of a part or test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Result matches expected value, or no expected value was provided.
    Verified,
    /// Result differs from expected value.
    Failed,
    /// Part returned `None` (not solved yet).
    Unsolved,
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
