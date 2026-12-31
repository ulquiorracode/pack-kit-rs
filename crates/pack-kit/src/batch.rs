//! Zero-boilerplate batch conversion between compact wire/disk arrays and flat RAM slices.

use crate::error::PackError;
use crate::policy::Packable;

/// Packs a slice of flat RAM domain records into a pre-allocated packed slice.
#[inline]
pub fn pack_slice_into<T: Packable>(src: &[T], dst: &mut [T::Packed]) -> Result<(), PackError> {
    if src.len() != dst.len() {
        return Err(PackError::SliceLengthMismatch {
            expected: src.len(),
            actual: dst.len(),
        });
    }
    for (s, d) in src.iter().zip(dst.iter_mut()) {
        *d = s.pack();
    }
    Ok(())
}

/// Unpacks a slice of compact packed records into a pre-allocated flat RAM slice.
#[inline]
pub fn unpack_slice_into<T: Packable>(src: &[T::Packed], dst: &mut [T]) -> Result<(), PackError> {
    if src.len() != dst.len() {
        return Err(PackError::SliceLengthMismatch {
            expected: src.len(),
            actual: dst.len(),
        });
    }
    for (s, d) in src.iter().zip(dst.iter_mut()) {
        *d = T::unpack(*s);
    }
    Ok(())
}

/// Packs a slice of domain records directly into a 64-byte cache-line aligned [`align_kit::CacheLineVec`].
#[cfg(all(feature = "alloc", feature = "align-kit"))]
pub fn pack_to_cacheline_vec<T: Packable>(src: &[T]) -> align_kit::CacheLineVec<T::Packed> {
    let mut out = align_kit::CacheLineVec::with_capacity(src.len());
    for item in src {
        out.push(item.pack());
    }
    out
}

/// Unpacks compact records directly into a 32-byte SIMD-aligned [`align_kit::SimdVec`].
#[cfg(all(feature = "alloc", feature = "align-kit"))]
pub fn unpack_to_simd_vec<T: Packable>(src: &[T::Packed]) -> align_kit::SimdVec<T> {
    let mut out = align_kit::SimdVec::with_capacity(src.len());
    for item in src {
        out.push(T::unpack(*item));
    }
    out
}
