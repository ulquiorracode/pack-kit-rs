//! Fail-fast error types for `pack-kit` boundary validation.

use core::fmt;

/// Errors returned when validating untrusted inputs or batch buffer bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackError {
    /// A domain value exceeded its exclusive upper bound `max_exclusive`.
    ValueOutOfBounds {
        /// The rejected input value.
        value: u64,
        /// The exclusive upper bound (`value` must be `< max_exclusive`).
        max_exclusive: u64,
    },
    /// A raw carrier integer from wire/disk fell outside the valid `[0, total_states)` range.
    InvalidCarrierState {
        /// The raw carrier integer read from external input.
        raw: u64,
        /// Total valid states for the packed representation.
        total_states: u64,
    },
    /// Source and destination slice lengths did not match during batch packing/unpacking.
    SliceLengthMismatch {
        /// Expected slice length.
        expected: usize,
        /// Actual slice length provided.
        actual: usize,
    },
    /// Destination byte buffer was smaller than required.
    BufferTooSmall {
        /// Minimum bytes required.
        needed: usize,
        /// Actual bytes available.
        available: usize,
    },
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ValueOutOfBounds {
                value,
                max_exclusive,
            } => write!(
                f,
                "value {value} out of bounds (expected < {max_exclusive})"
            ),
            Self::InvalidCarrierState { raw, total_states } => {
                write!(
                    f,
                    "raw carrier value {raw} exceeds valid state space (total_states = {total_states})"
                )
            }
            Self::SliceLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "slice length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::BufferTooSmall { needed, available } => {
                write!(
                    f,
                    "buffer too small: needed {needed} bytes, available {available}"
                )
            }
        }
    }
}

impl core::error::Error for PackError {}
