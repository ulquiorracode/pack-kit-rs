//! Zero-boilerplate batch conversion between compact wire/disk arrays and flat RAM slices.

use crate::error::PackError;
use crate::policy::Packable;

/// Packs a slice of flat RAM domain records into a pre-allocated packed slice (4-wide unrolled).
#[inline]
pub fn pack_slice_into<T: Packable>(src: &[T], dst: &mut [T::Packed]) -> Result<(), PackError> {
    if src.len() != dst.len() {
        return Err(PackError::SliceLengthMismatch {
            expected: src.len(),
            actual: dst.len(),
        });
    }
    let mut s_chunks = src.chunks_exact(4);
    let mut d_chunks = dst.chunks_exact_mut(4);
    for (sc, dc) in (&mut s_chunks).zip(&mut d_chunks) {
        dc[0] = sc[0].pack();
        dc[1] = sc[1].pack();
        dc[2] = sc[2].pack();
        dc[3] = sc[3].pack();
    }
    for (s, d) in s_chunks
        .remainder()
        .iter()
        .zip(d_chunks.into_remainder().iter_mut())
    {
        *d = s.pack();
    }
    Ok(())
}

/// Unpacks a slice of compact packed records into a pre-allocated flat RAM slice (4-wide unrolled).
#[inline]
pub fn unpack_slice_into<T: Packable>(src: &[T::Packed], dst: &mut [T]) -> Result<(), PackError> {
    if src.len() != dst.len() {
        return Err(PackError::SliceLengthMismatch {
            expected: src.len(),
            actual: dst.len(),
        });
    }
    let mut s_chunks = src.chunks_exact(4);
    let mut d_chunks = dst.chunks_exact_mut(4);
    for (sc, dc) in (&mut s_chunks).zip(&mut d_chunks) {
        dc[0] = T::unpack(sc[0]);
        dc[1] = T::unpack(sc[1]);
        dc[2] = T::unpack(sc[2]);
        dc[3] = T::unpack(sc[3]);
    }
    for (s, d) in s_chunks
        .remainder()
        .iter()
        .zip(d_chunks.into_remainder().iter_mut())
    {
        *d = T::unpack(*s);
    }
    Ok(())
}

/// Zero-boilerplate 64-byte cache-line aligned vector of packed domain records.
#[cfg(all(feature = "alloc", feature = "align-kit"))]
#[derive(Debug)]
pub struct PackedVec<T: Packable> {
    inner: align_kit::CacheLineVec<T::Packed>,
}

#[cfg(all(feature = "alloc", feature = "align-kit"))]
impl<T: Packable> Default for PackedVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(all(feature = "alloc", feature = "align-kit"))]
impl<T: Packable> PackedVec<T> {
    /// Creates an empty 64-byte aligned packed vector.
    #[inline]
    pub fn new() -> Self {
        Self {
            inner: align_kit::CacheLineVec::new(),
        }
    }

    /// Creates a 64-byte aligned packed vector with pre-allocated capacity.
    #[inline]
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            inner: align_kit::CacheLineVec::with_capacity(cap),
        }
    }

    /// Packs and appends a domain record.
    #[inline]
    pub fn push(&mut self, value: T) {
        self.inner.push(value.pack());
    }

    /// Returns the unpacked domain record at `index`.
    #[inline]
    pub fn get(&self, index: usize) -> Option<T> {
        self.inner.as_slice().get(index).copied().map(T::unpack)
    }

    /// Returns a reference to the compact packed carrier at `index`.
    #[inline]
    pub fn get_packed(&self, index: usize) -> Option<&T::Packed> {
        self.inner.as_slice().get(index)
    }

    /// Returns a mutable reference to the compact packed carrier at `index` (for delta-in-place splice).
    #[inline]
    pub fn get_packed_mut(&mut self, index: usize) -> Option<&mut T::Packed> {
        self.inner.as_mut_slice().get_mut(index)
    }

    /// Returns the number of stored packed records.
    #[inline]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` if the vector is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Returns the contiguous slice of compact packed carriers.
    #[inline]
    pub fn as_packed_slice(&self) -> &[T::Packed] {
        self.inner.as_slice()
    }

    /// Lifts all packed records into a 32-byte SIMD-aligned RAM vector.
    #[inline]
    pub fn unpack_all_simd(&self) -> align_kit::SimdVec<T> {
        unpack_to_simd_vec(self.inner.as_slice())
    }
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
