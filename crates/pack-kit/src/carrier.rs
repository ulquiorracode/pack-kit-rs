//! 1-byte granularity integer carriers (`u8`, `u16`, `U24`, `u32`, `U40`, `U48`, `U56`, `u64`).

/// Storage carrier capable of holding a packed multi-field integer value.
pub trait Carrier: Copy + Eq + Sized {
    /// Exact serialized byte width of this carrier (`1..=8`).
    const BYTES: usize;
    /// Maximum representable integer value (`(1 << (BYTES * 8)) - 1`).
    const MAX_VAL: u64;

    /// Converts a valid `u64` value (`<= MAX_VAL`) into this carrier.
    fn from_u64_trunc(v: u64) -> Self;
    /// Extracts the raw `u64` value from this carrier.
    fn to_u64(self) -> u64;
}

impl Carrier for u8 {
    const BYTES: usize = 1;
    const MAX_VAL: u64 = u8::MAX as u64;
    #[inline(always)]
    fn from_u64_trunc(v: u64) -> Self {
        v as u8
    }
    #[inline(always)]
    fn to_u64(self) -> u64 {
        self as u64
    }
}

impl Carrier for u16 {
    const BYTES: usize = 2;
    const MAX_VAL: u64 = u16::MAX as u64;
    #[inline(always)]
    fn from_u64_trunc(v: u64) -> Self {
        v as u16
    }
    #[inline(always)]
    fn to_u64(self) -> u64 {
        self as u64
    }
}

impl Carrier for u32 {
    const BYTES: usize = 4;
    const MAX_VAL: u64 = u32::MAX as u64;
    #[inline(always)]
    fn from_u64_trunc(v: u64) -> Self {
        v as u32
    }
    #[inline(always)]
    fn to_u64(self) -> u64 {
        self as u64
    }
}

impl Carrier for u64 {
    const BYTES: usize = 8;
    const MAX_VAL: u64 = u64::MAX;
    #[inline(always)]
    fn from_u64_trunc(v: u64) -> Self {
        v
    }
    #[inline(always)]
    fn to_u64(self) -> u64 {
        self
    }
}

#[cfg(feature = "odd-int")]
macro_rules! impl_odd_carrier {
    ($ty:ty, $bytes:expr, $max:expr) => {
        impl Carrier for $ty {
            const BYTES: usize = $bytes;
            const MAX_VAL: u64 = $max;
            #[inline(always)]
            fn from_u64_trunc(v: u64) -> Self {
                <$ty>::from_u64(v & $max).expect("masked value fits carrier")
            }
            #[inline(always)]
            fn to_u64(self) -> u64 {
                <$ty>::to_u64(&self)
            }
        }
    };
}

#[cfg(feature = "odd-int")]
impl_odd_carrier!(odd_int::U24, 3, 0x00FF_FFFF);
#[cfg(feature = "odd-int")]
impl_odd_carrier!(odd_int::U40, 5, 0x00FF_FFFF_FFFF);
#[cfg(feature = "odd-int")]
impl_odd_carrier!(odd_int::U48, 6, 0xFFFF_FFFF_FFFF);
#[cfg(feature = "odd-int")]
impl_odd_carrier!(odd_int::U56, 7, 0x00FF_FFFF_FFFF_FFFF);

/// 1-byte carrier (`u8`).
pub type Carrier1 = u8;
/// 2-byte carrier (`u16`).
pub type Carrier2 = u16;
/// 3-byte carrier (`odd_int::U24` when `odd-int` feature is enabled, otherwise `u32`).
#[cfg(feature = "odd-int")]
pub type Carrier3 = odd_int::U24;
/// 3-byte carrier fallback (`u32` when `odd-int` feature is disabled).
#[cfg(not(feature = "odd-int"))]
pub type Carrier3 = u32;
/// 4-byte carrier (`u32`).
pub type Carrier4 = u32;
/// 5-byte carrier (`odd_int::U40` when `odd-int` feature is enabled, otherwise `u64`).
#[cfg(feature = "odd-int")]
pub type Carrier5 = odd_int::U40;
/// 5-byte carrier fallback (`u64` when `odd-int` feature is disabled).
#[cfg(not(feature = "odd-int"))]
pub type Carrier5 = u64;
/// 6-byte carrier (`odd_int::U48` when `odd-int` feature is enabled, otherwise `u64`).
#[cfg(feature = "odd-int")]
pub type Carrier6 = odd_int::U48;
/// 6-byte carrier fallback (`u64` when `odd-int` feature is disabled).
#[cfg(not(feature = "odd-int"))]
pub type Carrier6 = u64;
/// 7-byte carrier (`odd_int::U56` when `odd-int` feature is enabled, otherwise `u64`).
#[cfg(feature = "odd-int")]
pub type Carrier7 = odd_int::U56;
/// 7-byte carrier fallback (`u64` when `odd-int` feature is disabled).
#[cfg(not(feature = "odd-int"))]
pub type Carrier7 = u64;
/// 8-byte carrier (`u64`).
pub type Carrier8 = u64;
