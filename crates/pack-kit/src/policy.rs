//! Packing policy taxonomy and `Packable` trait contract.

/// Compile-time packing strategy controlling the trade-off between ALU cycles and byte footprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackPolicy {
    /// Scrooge smart selection: chooses 1-cycle bit-shift packing unless Mixed-Radix
    /// strictly reduces the carrier's byte footprint (e.g., `u32 -> U24` or `U24 -> u16`).
    Auto,
    /// Always uses power-of-two bit-aligned shifts and masks (1 ALU cycle per field read).
    Speed,
    /// Always uses Mixed-Radix arithmetic packing to minimize state space and maximize
    /// unused niche states.
    Density,
}

/// Trait implemented by unpacked domain records that can convert to/from a compact packed carrier.
pub trait Packable: Sized + Copy {
    /// The compact `#[repr(transparent)]` packed carrier type.
    type Packed: Copy;

    /// Total number of valid logical states (`prod(R_i)` or `1 << bit_sum`).
    const TOTAL_STATES: u64;

    /// Exact serialized byte size of `Self::Packed`.
    const CARRIER_BYTES: usize;

    /// Packs this domain record into its compact carrier representation.
    fn pack(self) -> Self::Packed;

    /// Unpacks a compact carrier representation back into the flat domain record.
    fn unpack(packed: Self::Packed) -> Self;
}
