//! # pack-kit
//!
//! Zero-allocation `#![no_std]` structural multi-field packing for high-throughput Rust systems.
//!
//! - **Layer 1 (`math`)**: division-free compile-time reciprocal arithmetic, 2-cycle delta-in-place
//!   field mutation (`delta_splice_u64`), IEEE-754 Chen-Ho 3-digit 10-bit packing, and Morton 2D/3D
//!   bit interleaving (accelerated via `silicon-kit` BMI2 `pdep`/`pext` when enabled).
//! - **Layer 2 (`bounded`, `carrier`, `policy`, `batch`)**: `Bounded<MAX>` domain values, 1-byte
//!   carrier granularity via `odd-int` (`u8`, `u16`, `U24`, `u32`, `U40`, `U48`, `U56`, `u64`),
//!   explicit `PackPolicy::{Auto, Speed, Density}`, and zero-boilerplate Disk/Wire ↔ RAM batch lift.
//! - **Layer 3 (`derive`)**: optional type-safe `#[derive(Pack)]` macro (strictly rejecting
//!   stringly-typed attributes at compile time).
//!
//! ```compile_fail
//! use pack_kit::{Bounded, Pack};
//!
//! #[derive(Pack, Copy, Clone)]
//! #[pack(policy = "auto")]
//! struct BadStringlyTyped {
//!     a: Bounded<3>,
//! }
//! ```

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod batch;
pub mod bounded;
pub mod carrier;
pub mod error;
pub mod math;
pub mod policy;

#[cfg(all(feature = "alloc", feature = "align-kit"))]
pub use batch::{PackedVec, pack_to_cacheline_vec, unpack_to_simd_vec};
pub use batch::{pack_slice_into, unpack_slice_into};
pub use bounded::Bounded;
pub use carrier::{
    Carrier, Carrier1, Carrier2, Carrier3, Carrier4, Carrier5, Carrier6, Carrier7, Carrier8,
};
pub use error::PackError;
pub use policy::{PackPolicy, Packable};

#[cfg(feature = "derive")]
pub use pack_kit_derive::Pack;
