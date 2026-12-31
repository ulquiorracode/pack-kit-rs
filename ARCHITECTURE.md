# Architecture & Safety Invariants

## 1. Three-Layer Design

1. **Layer 1 (`pack_kit::math`)**: Pure `const` and `#[inline(always)]` arithmetic kernels with zero macros:
   - `extract_radix_u64<STRIDE, RADIX>`: compile-time constant division/modulo lowered by LLVM to reciprocal multiply-shift sequences (0 runtime `div`).
   - `delta_splice_u64<STRIDE>`: mutates a single field in a mixed-radix carrier via `raw - old * STRIDE + new * STRIDE` (~2 ALU cycles) without unpacking neighbor fields.
   - `chen_ho_pack_3dec` / `chen_ho_unpack_3dec`: IEEE-754 Densely Packed Decimal (3 decimal digits `0..=9` in 10 bits using pure boolean logic).
   - `morton2d_*` / `morton3d_*`: Z-order bit interleaving using `silicon-kit` BMI2 `pdep`/`pext` when available, with branchless magic-bit fallback.
2. **Layer 2 (`bounded`, `carrier`, `policy`, `batch`)**:
   - `Bounded<const MAX: u64>` validates `val < MAX` once at the boundary (`Parse, don't validate`).
   - `Carrier` provides 1-byte granularity (`u8`, `u16`, `U24`, `u32`, `U40`, `U48`, `U56`, `u64`) via optional `odd-int`.
   - `batch` provides zero-boilerplate Disk/Wire ↔ RAM conversion (`pack_slice_into`, `unpack_slice_into`, `pack_to_cacheline_vec`, `unpack_to_simd_vec`).
3. **Layer 3 (`pack-kit-derive`)**:
   - Strictly typed attributes (`#[pack(auto)]`, `#[pack(speed)]`, `#[pack(density)]`, `#[pack(policy = PackPolicy::Auto)]`). String literals fail fast with `compile_error!`.

## 2. Boundary Safety & Zero-UB Guarantee

- External wire/disk bytes MUST enter via `PackedT::try_from_raw(raw) -> Result<Self, PackError>`.
  - In Mixed-Radix mode, rejects any `raw >= TOTAL_STATES`.
  - In Bit-Aligned mode, rejects any non-zero unused upper bits and any field exceeding its `Bounded<MAX>`.
- Once validated, all field getters and setters are 100% safe, infallible, and branchless.
- An explicit `unsafe fn from_raw_unchecked` escape hatch exists for audited zero-copy paths.
