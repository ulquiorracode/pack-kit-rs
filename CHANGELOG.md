# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2027-01-01

### Added

- Initial release of `pack-kit` and `pack-kit-derive`.
- Compile-time `PackPolicy::{Auto, Speed, Density}` selection with 1-byte carrier granularity (`u8`..`u64` via `odd-int`).
- Division-free `extract_radix_u64`, 2-cycle `delta_splice_u64`, Chen-Ho 10-bit 3-digit DPD, and Morton 2D/3D (`silicon-kit` BMI2).
- Zero-boilerplate batch Wire ↔ RAM lift (`pack_slice_into`, `unpack_slice_into`, `align-kit` integration).
