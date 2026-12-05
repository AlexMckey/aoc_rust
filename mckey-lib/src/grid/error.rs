//! Errors for grid construction / conversion.

use std::fmt;

/// Error building or converting a grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GridError {
    /// Width/height negative, or empty shape not `0×0`.
    InvalidDimensions { width: i32, height: i32 },
    /// Flat buffer length ≠ `width * height`.
    LengthMismatch { expected: usize, got: usize },
    /// `from_rows` / `from_lines`: rows have different lengths.
    UnequalRowWidths,
    /// Explicit sparse bounds do not cover every key.
    BoundsDoNotCoverKeys,
}

impl fmt::Display for GridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GridError::InvalidDimensions { width, height } => {
                write!(f, "invalid grid dimensions {width}x{height}")
            }
            GridError::LengthMismatch { expected, got } => {
                write!(f, "expected {expected} cells, got {got}")
            }
            GridError::UnequalRowWidths => f.write_str("grid rows must have equal widths"),
            GridError::BoundsDoNotCoverKeys => f.write_str("sparse bounds do not contain all keys"),
        }
    }
}

impl std::error::Error for GridError {}
