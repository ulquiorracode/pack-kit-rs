# pack-kit

Zero-allocation `#![no_std]` structural multi-field packing for high-throughput Rust systems.

[![CI](https://github.com/ulquiorracode/pack-kit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ulquiorracode/pack-kit-rs/actions)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![no_std](https://img.shields.io/badge/no__std-supported-success)](crates/pack-kit/Cargo.toml)
[![MSRV: 1.85](https://img.shields.io/badge/MSRV-1.85-orange.svg)](Cargo.toml)

## Overview

`pack-kit` bridges the gap between bloated `#[repr(C)]` structs and opaque block compression (`Zstd`/`LZ4`). It packs multiple heterogeneous domain fields into minimal 1-byte-granularity integer carriers (`u8`, `u16`, `odd_int::U24`, `u32`, `U40`, `U48`, `U56`, `u64`) while preserving `O(1)` lazy single-field reads, 2-cycle delta-in-place field mutation, and fail-fast boundary validation with zero UB.

For deep design invariants, compile-time division elimination, and safety contracts, see [ARCHITECTURE.md](ARCHITECTURE.md).

## Compile-Time Policies

| Policy | Macro Syntax | Behavior |
| :--- | :--- | :--- |
| **`Auto`** *(default)* | `#[pack(auto)]` | Selects 1-cycle bit-aligned shifts unless Mixed-Radix strictly reduces the byte carrier size (e.g., `u32` → `U24`) |
| **`Speed`** | `#[pack(speed)]` | Always uses bit-aligned shifts and masks (1 ALU cycle per read) |
| **`Density`** | `#[pack(density)]` | Always uses Mixed-Radix arithmetic to minimize total state space and maximize niche states |

> Stringly-typed attributes (e.g., `#[pack(policy = "auto")]`) are strictly rejected at compile time.

## Quick Start

```rust
use pack_kit::{Bounded, Pack, Packable};

// Bitfields need 25 bits (4 bytes u32), but Mixed-Radix product is
// 3 * 4 * 15 * 6 * 101 * 91 = 9,926,280 <= 16,777,215 -> 3 bytes (odd_int::U24)!
#[derive(Pack, Debug, Clone, Copy, PartialEq, Eq)]
#[pack(auto)]
pub struct ActorState {
    pub team: Bounded<3>,
    pub stance: Bounded<4>,
    pub weapon: Bounded<15>,
    pub phase: Bounded<6>,
    pub hp: Bounded<101>,
    pub armor: Bounded<91>,
}

let mut packed = ActorState {
    team: Bounded::lit::<1>(),
    stance: Bounded::lit::<2>(),
    weapon: Bounded::lit::<7>(),
    phase: Bounded::lit::<0>(),
    hp: Bounded::new(100).unwrap(),
    armor: Bounded::new(50).unwrap(),
}.pack();

// Lazy single-field read without unpacking neighbors:
assert_eq!(packed.hp().get(), 100);
// 2-cycle delta-in-place mutation:
packed.set_hp(Bounded::new(75).unwrap());
assert_eq!(packed.hp().get(), 75);
```

## Benchmarks (`16,384` Actors, 6 Bounded Fields)

Measured via Criterion (`cargo bench -p pack-kit --bench pack_bench`, release LTO):

| Operation / Layout | Footprint | Time (16,384 elems) | Throughput | Notes |
| :--- | :---: | :---: | :---: | :--- |
| Flat `#[repr(C)]` (`6 B/elem`) single-field read | `98,304 B` | `2.58 µs` | `6.34 Gelem/s` | Baseline |
| `PackPolicy::Speed` (`u32`, `4 B/elem`) read | `65,536 B` (**-33.3%**) | `2.71 µs` | `6.04 Gelem/s` | Within 5% of flat struct |
| `PackPolicy::Density` (`U24`, `3 B/elem`) read | `49,152 B` (**-50.0%**) | `33.68 µs` | `486 Melem/s` | Compact wire/disk format |
| `Density` full unpack + repack mutation | `49,152 B` | `30.70 µs` | `534 Melem/s` | Baseline mutation |
| `Density` **delta-in-place splice** mutation | `49,152 B` | `21.23 µs` | `772 Melem/s` | **1.45x faster** in-place |
| Batch Wire↔RAM `pack_slice` (`U24`) | `49,152 B` | `19.72 µs` | `831 Melem/s` | Bulk flat → wire |
| Batch Wire↔RAM `unpack_slice` (`U24`) | `98,304 B` | `44.98 µs` | `364 Melem/s` | Bulk wire → flat RAM |

## License

Dual-licensed under MIT OR Apache-2.0.
