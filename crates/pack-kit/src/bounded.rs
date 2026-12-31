//! Domain-bounded integer values validated once at the boundary.

use crate::error::PackError;

/// An unsigned integer statically guaranteed to satisfy `0 <= value < MAX`.
///
/// Validates bounds once at construction (`Bounded::new`), allowing downstream packing and
/// arithmetic kernels to operate with zero runtime branches or panics.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Bounded<const MAX: u64>(u64);

impl<const MAX: u64> Bounded<MAX> {
    const CHECK_MAX: () = assert!(MAX >= 2, "Bounded<MAX> requires MAX >= 2");

    /// Exclusive upper bound for this domain type.
    pub const MAX_EXCLUSIVE: u64 = MAX;

    /// Number of bits required for bit-aligned storage (`ceil(log2(MAX))`).
    pub const BIT_WIDTH: u32 = (u64::BITS - (MAX - 1).leading_zeros());

    /// Validates `val < MAX` once at the boundary.
    #[inline(always)]
    pub const fn new(val: u64) -> Result<Self, PackError> {
        let () = Self::CHECK_MAX;
        if val < MAX {
            Ok(Self(val))
        } else {
            Err(PackError::ValueOutOfBounds {
                value: val,
                max_exclusive: MAX,
            })
        }
    }

    /// Compile-time checked constant literal (`assert!(V < MAX)`).
    #[inline(always)]
    pub const fn lit<const V: u64>() -> Self {
        let () = Self::CHECK_MAX;
        const {
            assert!(V < MAX, "Bounded::lit constant V must be < MAX");
        }
        Self(V)
    }

    /// Constructs a `Bounded<MAX>` without checking bounds.
    ///
    /// # Safety
    /// The caller must guarantee `val < MAX`. Violating this invariant can corrupt packed
    /// neighbor fields when spliced into a mixed-radix carrier.
    #[inline(always)]
    pub const unsafe fn new_unchecked(val: u64) -> Self {
        let () = Self::CHECK_MAX;
        Self(val)
    }

    /// Returns the underlying integer guaranteed to be `< MAX`.
    #[inline(always)]
    pub const fn get(self) -> u64 {
        self.0
    }
}
