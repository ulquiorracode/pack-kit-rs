# Roadmap

## v0.1.0 (Shipped)

- [x] `Bounded<MAX>`, `Carrier` (1-byte granularity via `odd-int`), `PackPolicy::{Auto, Speed, Density}`.
- [x] Division-free `extract_radix_u64`, 2-cycle `delta_splice_u64`, IEEE-754 Chen-Ho 10-bit DPD, Morton 2D/3D (`silicon-kit` BMI2).
- [x] Type-safe `#[derive(Pack)]` macro with strict compile-time rejection of string literals.
- [x] Batch Wire/Disk ↔ RAM lift (`pack_slice_into`, `unpack_slice_into`, `align-kit` vectors).

## v0.2.0 (Planned)

- [ ] `#[derive(Pack)]` support for `#[repr(u8)]` enums and nested `Packable` structs.
- [ ] Optional `zerocopy` direct byte-slice casting for packed carriers.
- [ ] Miri CI verification gate.
