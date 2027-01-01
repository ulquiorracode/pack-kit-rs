# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2027-01-01

### Performance

- **32-bit Reciprocal Fast Path (`math.rs`, `pack-kit-derive`)**: added `extract_radix_u32` and `delta_splice_u32`, automatically emitted by `#[derive(Pack)]` when `total_states <= u32::MAX` (halves register pressure and eliminates 128-bit `mulhi`).
- **4-Wide Unrolled Batch Lift (`batch.rs`)**: unrolled `pack_slice_into` and `unpack_slice_into` across 4-element chunks.
  - Criterion A/B (`pack_bench`, 16,384 actors, `U24` 3B carrier, `p = 0.00`):
    - `density_full_unpack_repack`: `30.70 µs` → **`21.97 µs`** (**−32.2% time / +47.4% throughput**, `745.9 Melem/s`).
    - `density_delta_splice`: `21.23 µs` → **`18.15 µs`** (**−13.4% time / +15.5% throughput**, `902.8 Melem/s`).
    - `pack_slice_density_u24`: `19.72 µs` → **`16.60 µs`** (**−16.5% time / +19.7% throughput**, `987.2 Melem/s`).
    - `unpack_slice_density_u24`: `44.98 µs` → **`39.24 µs`** (**−10.4% time / +11.6% throughput**, `417.6 Melem/s`).

### Added

- **`PackedVec<T>` (`batch.rs`)**: zero-boilerplate 64-byte cache-line aligned typed vector over `align_kit::CacheLineVec<T::Packed>`.

### Changed

- Pinned ecosystem dependencies to immutable SemVer tags (`align-kit v0.1.0`, `silicon-kit v0.4.0`, `odd-int v0.2.0`).

## [0.1.0] - 2027-01-01

### Added

- Initial release of `pack-kit` and `pack-kit-derive`.
- Compile-time `PackPolicy::{Auto, Speed, Density}` selection with 1-byte carrier granularity (`u8`..`u64` via `odd-int`).
- Division-free `extract_radix_u64`, 2-cycle `delta_splice_u64`, Chen-Ho 10-bit 3-digit DPD, and Morton 2D/3D (`silicon-kit` BMI2).
- Zero-boilerplate batch Wire ↔ RAM lift (`pack_slice_into`, `unpack_slice_into`, `align-kit` integration).
