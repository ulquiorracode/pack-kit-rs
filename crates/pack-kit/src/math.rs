//! Layer 1 pure `const` and `#[inline(always)]` structural encoding kernels.
//!
//! Includes division-free compile-time reciprocal division/modulo, 2-cycle delta-in-place
//! mixed-radix splicing, IEEE-754 Chen-Ho 3-digit 10-bit packing, and Morton 2D/3D codes.

use crate::error::PackError;

/// Extracts a mixed-radix field `(raw / STRIDE) % RADIX` using compile-time constant division.
///
/// Because `STRIDE` and `RADIX` are `const` generics, LLVM lowers both `/` and `%` into
/// reciprocal multiply-shift sequences with zero runtime `div` instructions.
#[inline(always)]
pub const fn extract_radix_u64<const STRIDE: u64, const RADIX: u64>(raw: u64) -> u64 {
    const {
        assert!(STRIDE >= 1, "STRIDE must be >= 1");
        assert!(RADIX >= 2, "RADIX must be >= 2");
    }
    let shifted = if STRIDE == 1 { raw } else { raw / STRIDE };
    shifted % RADIX
}

/// Updates a single mixed-radix field in-place without unpacking neighboring fields.
///
/// Uses the identity `raw_new = raw_old + new_val * STRIDE - old_val * STRIDE` (~2 ALU cycles).
#[inline(always)]
pub const fn delta_splice_u64<const STRIDE: u64>(raw: u64, old_val: u64, new_val: u64) -> u64 {
    const {
        assert!(STRIDE >= 1, "STRIDE must be >= 1");
    }
    if STRIDE == 1 {
        raw.wrapping_sub(old_val).wrapping_add(new_val)
    } else {
        raw.wrapping_sub(old_val.wrapping_mul(STRIDE))
            .wrapping_add(new_val.wrapping_mul(STRIDE))
    }
}

/// Extracts a mixed-radix field `(raw / STRIDE) % RADIX` using 32-bit compile-time reciprocal
/// multiply-shift (avoids 128-bit `mulhi` and halves register pressure when `total_states <= u32::MAX`).
#[inline(always)]
pub const fn extract_radix_u32<const STRIDE: u32, const RADIX: u32>(raw: u32) -> u32 {
    const {
        assert!(STRIDE >= 1, "STRIDE must be >= 1");
        assert!(RADIX >= 2, "RADIX must be >= 2");
    }
    let shifted = if STRIDE == 1 { raw } else { raw / STRIDE };
    shifted % RADIX
}

/// Updates a single mixed-radix field in-place in 32-bit arithmetic (~2 ALU cycles).
#[inline(always)]
pub const fn delta_splice_u32<const STRIDE: u32>(raw: u32, old_val: u32, new_val: u32) -> u32 {
    const {
        assert!(STRIDE >= 1, "STRIDE must be >= 1");
    }
    if STRIDE == 1 {
        raw.wrapping_sub(old_val).wrapping_add(new_val)
    } else {
        raw.wrapping_sub(old_val.wrapping_mul(STRIDE))
            .wrapping_add(new_val.wrapping_mul(STRIDE))
    }
}

/// Extracts a bit-aligned field `(raw >> SHIFT) & MASK` in 1 cycle.
#[inline(always)]
pub const fn extract_bits_u64<const SHIFT: u32, const MASK: u64>(raw: u64) -> u64 {
    const {
        assert!(SHIFT < 64, "SHIFT must be < 64");
    }
    (raw >> SHIFT) & MASK
}

/// Updates a bit-aligned field in-place in 2 cycles.
#[inline(always)]
pub const fn splice_bits_u64<const SHIFT: u32, const MASK: u64>(raw: u64, new_val: u64) -> u64 {
    const {
        assert!(SHIFT < 64, "SHIFT must be < 64");
    }
    (raw & !(MASK << SHIFT)) | ((new_val & MASK) << SHIFT)
}

/// Packs 3 decimal digits (`0..=9` each, 1,000 states) into 10 bits using IEEE-754
/// Densely Packed Decimal (Chen-Ho) pure boolean logic — zero multiplications or divisions.
#[inline]
pub const fn chen_ho_pack_3dec(d2: u8, d1: u8, d0: u8) -> Result<u16, PackError> {
    if d2 >= 10 {
        return Err(PackError::ValueOutOfBounds {
            value: d2 as u64,
            max_exclusive: 10,
        });
    }
    if d1 >= 10 {
        return Err(PackError::ValueOutOfBounds {
            value: d1 as u64,
            max_exclusive: 10,
        });
    }
    if d0 >= 10 {
        return Err(PackError::ValueOutOfBounds {
            value: d0 as u64,
            max_exclusive: 10,
        });
    }

    let a = (d2 >> 3) & 1;
    let b = (d2 >> 2) & 1;
    let c = (d2 >> 1) & 1;
    let d = d2 & 1;

    let e = (d1 >> 3) & 1;
    let f = (d1 >> 2) & 1;
    let g = (d1 >> 1) & 1;
    let h = d1 & 1;

    let i = (d0 >> 3) & 1;
    let j = (d0 >> 2) & 1;
    let k = (d0 >> 1) & 1;
    let m = d0 & 1;

    let (p, q, r, s, t, u, v, w, x, y) = match (a, e, i) {
        (0, 0, 0) => (b, c, d, f, g, h, 0, j, k, m),
        (0, 0, 1) => (b, c, d, f, g, h, 1, 0, 0, m),
        (0, 1, 0) => (b, c, d, j, k, h, 1, 0, 1, m),
        (1, 0, 0) => (j, k, d, f, g, h, 1, 1, 0, m),
        (1, 1, 0) => (j, k, d, 0, 0, h, 1, 1, 1, m),
        (1, 0, 1) => (f, g, d, 0, 1, h, 1, 1, 1, m),
        (0, 1, 1) => (b, c, d, 1, 0, h, 1, 1, 1, m),
        _ => (0, 0, d, 1, 1, h, 1, 1, 1, m),
    };

    let code = ((p as u16) << 9)
        | ((q as u16) << 8)
        | ((r as u16) << 7)
        | ((s as u16) << 6)
        | ((t as u16) << 5)
        | ((u as u16) << 4)
        | ((v as u16) << 3)
        | ((w as u16) << 2)
        | ((x as u16) << 1)
        | (y as u16);

    Ok(code)
}

/// Unpacks a 10-bit IEEE-754 Densely Packed Decimal (Chen-Ho) code back into 3 decimal digits.
#[inline]
pub const fn chen_ho_unpack_3dec(code10: u16) -> Result<(u8, u8, u8), PackError> {
    if code10 >= 1024 {
        return Err(PackError::InvalidCarrierState {
            raw: code10 as u64,
            total_states: 1024,
        });
    }

    let p = ((code10 >> 9) & 1) as u8;
    let q = ((code10 >> 8) & 1) as u8;
    let r = ((code10 >> 7) & 1) as u8;
    let s = ((code10 >> 6) & 1) as u8;
    let t = ((code10 >> 5) & 1) as u8;
    let u = ((code10 >> 4) & 1) as u8;
    let v = ((code10 >> 3) & 1) as u8;
    let w = ((code10 >> 2) & 1) as u8;
    let x = ((code10 >> 1) & 1) as u8;
    let y = (code10 & 1) as u8;

    let (d2, d1, d0) = if v == 0 {
        (
            (p << 2) | (q << 1) | r,
            (s << 2) | (t << 1) | u,
            (w << 2) | (x << 1) | y,
        )
    } else {
        match (w, x) {
            (0, 0) => ((p << 2) | (q << 1) | r, (s << 2) | (t << 1) | u, 8 | y),
            (0, 1) => ((p << 2) | (q << 1) | r, 8 | u, (s << 2) | (t << 1) | y),
            (1, 0) => (8 | r, (s << 2) | (t << 1) | u, (p << 2) | (q << 1) | y),
            _ => match (s, t) {
                (0, 0) => (8 | r, 8 | u, (p << 2) | (q << 1) | y),
                (0, 1) => (8 | r, (p << 2) | (q << 1) | u, 8 | y),
                (1, 0) => ((p << 2) | (q << 1) | r, 8 | u, 8 | y),
                _ => (8 | r, 8 | u, 8 | y),
            },
        }
    };

    Ok((d2, d1, d0))
}

#[inline(always)]
const fn split_by_1_u16(x: u16) -> u32 {
    let mut v = x as u32;
    v = (v | (v << 8)) & 0x00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333;
    v = (v | (v << 1)) & 0x5555_5555;
    v
}

#[inline(always)]
const fn compact_by_1_u32(mut v: u32) -> u16 {
    v &= 0x5555_5555;
    v = (v | (v >> 1)) & 0x3333_3333;
    v = (v | (v >> 2)) & 0x0F0F_0F0F;
    v = (v | (v >> 4)) & 0x00FF_00FF;
    v = (v | (v >> 8)) & 0x0000_FFFF;
    v as u16
}

#[inline(always)]
const fn split_by_2_u10(x: u16) -> u32 {
    let mut v = (x as u32) & 0x03FF;
    v = (v | (v << 16)) & 0x0300_00FF;
    v = (v | (v << 8)) & 0x0300_F00F;
    v = (v | (v << 4)) & 0x030C_30C3;
    v = (v | (v << 2)) & 0x0924_9249;
    v
}

#[inline(always)]
const fn compact_by_2_u32(mut v: u32) -> u16 {
    v &= 0x0924_9249;
    v = (v | (v >> 2)) & 0x030C_30C3;
    v = (v | (v >> 4)) & 0x0300_F00F;
    v = (v | (v >> 8)) & 0x0300_00FF;
    v = (v | (v >> 16)) & 0x0000_03FF;
    v as u16
}

/// Encodes two 16-bit coordinates `(x, y)` into a 32-bit Z-order Morton code.
///
/// Uses BMI2 `pdep` via `silicon-kit` when enabled and supported, otherwise branchless magic bits.
#[inline]
pub fn morton2d_encode_u16(x: u16, y: u16) -> u32 {
    #[cfg(all(feature = "silicon-kit", target_arch = "x86_64"))]
    {
        let caps = silicon_kit::CpuCaps::detect();
        if caps.has_bmi2() {
            return (silicon_kit::bits::pdep64(x as u64, 0x5555_5555)
                | silicon_kit::bits::pdep64(y as u64, 0xAAAA_AAAA)) as u32;
        }
    }
    split_by_1_u16(x) | (split_by_1_u16(y) << 1)
}

/// Decodes a 32-bit Z-order Morton code into `(x, y)`.
#[inline]
pub fn morton2d_decode_u16(code: u32) -> (u16, u16) {
    #[cfg(all(feature = "silicon-kit", target_arch = "x86_64"))]
    {
        let caps = silicon_kit::CpuCaps::detect();
        if caps.has_bmi2() {
            return (
                silicon_kit::bits::pext64(code as u64, 0x5555_5555) as u16,
                silicon_kit::bits::pext64(code as u64, 0xAAAA_AAAA) as u16,
            );
        }
    }
    (compact_by_1_u32(code), compact_by_1_u32(code >> 1))
}

/// Encodes three 10-bit coordinates (`0..1024`) into a 30-bit Z-order Morton code inside `u32`.
#[inline]
pub fn morton3d_encode_u10(x: u16, y: u16, z: u16) -> Result<u32, PackError> {
    if x >= 1024 {
        return Err(PackError::ValueOutOfBounds {
            value: x as u64,
            max_exclusive: 1024,
        });
    }
    if y >= 1024 {
        return Err(PackError::ValueOutOfBounds {
            value: y as u64,
            max_exclusive: 1024,
        });
    }
    if z >= 1024 {
        return Err(PackError::ValueOutOfBounds {
            value: z as u64,
            max_exclusive: 1024,
        });
    }
    #[cfg(all(feature = "silicon-kit", target_arch = "x86_64"))]
    {
        let caps = silicon_kit::CpuCaps::detect();
        if caps.has_bmi2() {
            return Ok((silicon_kit::bits::pdep64(x as u64, 0x0924_9249)
                | silicon_kit::bits::pdep64(y as u64, 0x1249_2492)
                | silicon_kit::bits::pdep64(z as u64, 0x2492_4924)) as u32);
        }
    }
    Ok(split_by_2_u10(x) | (split_by_2_u10(y) << 1) | (split_by_2_u10(z) << 2))
}

/// Decodes a 30-bit Z-order Morton code into three 10-bit coordinates `(x, y, z)`.
#[inline]
pub fn morton3d_decode_u10(code: u32) -> (u16, u16, u16) {
    #[cfg(all(feature = "silicon-kit", target_arch = "x86_64"))]
    {
        let caps = silicon_kit::CpuCaps::detect();
        if caps.has_bmi2() {
            return (
                silicon_kit::bits::pext64(code as u64, 0x0924_9249) as u16,
                silicon_kit::bits::pext64(code as u64, 0x1249_2492) as u16,
                silicon_kit::bits::pext64(code as u64, 0x2492_4924) as u16,
            );
        }
    }
    (
        compact_by_2_u32(code),
        compact_by_2_u32(code >> 1),
        compact_by_2_u32(code >> 2),
    )
}
