use pack_kit::math::{
    chen_ho_pack_3dec, chen_ho_unpack_3dec, morton2d_decode_u16, morton2d_encode_u16,
    morton3d_decode_u10, morton3d_encode_u10,
};
use pack_kit::{
    Bounded, Pack, PackError, Packable, pack_slice_into, pack_to_cacheline_vec, unpack_slice_into,
    unpack_to_simd_vec,
};
use proptest::prelude::*;

/// 6 fields:
/// - Bit-aligned sum: 2 + 2 + 4 + 3 + 7 + 7 = 25 bits -> 4 bytes (`u32`)
/// - Mixed-Radix product: 3 * 4 * 15 * 6 * 101 * 91 = 9,926,280 <= 16,777,215 -> 3 bytes (`U24`)!
///
/// `#[pack(auto)]` MUST choose Mixed-Radix (`U24`, 3 bytes) because 3 < 4.
#[derive(Pack, Debug, Clone, Copy, PartialEq, Eq)]
#[pack(auto)]
struct ActorCompactAuto {
    team: Bounded<3>,
    stance: Bounded<4>,
    weapon: Bounded<15>,
    phase: Bounded<6>,
    hp: Bounded<101>,
    armor: Bounded<91>,
}

/// Same fields forced to `Speed` (bit-aligned `u32`, 4 bytes).
#[derive(Pack, Debug, Clone, Copy, PartialEq, Eq)]
#[pack(policy = PackPolicy::Speed)]
struct ActorCompactSpeed {
    team: Bounded<3>,
    stance: Bounded<4>,
    weapon: Bounded<15>,
    phase: Bounded<6>,
    hp: Bounded<101>,
    armor: Bounded<91>,
}

/// 4 fields where bit-aligned = 2+2+3+7 = 14 bits (2B `u16`) AND Mixed-Radix = 8,484 (2B `u16`).
/// `#[pack(auto)]` MUST choose `Speed` (1-cycle shifts) because Mixed-Radix does not save bytes!
#[derive(Pack, Debug, Clone, Copy, PartialEq, Eq)]
#[pack(auto)]
struct AutoPrefersSpeed {
    team: Bounded<3>,
    stance: Bounded<4>,
    weapon: Bounded<7>,
    hp: Bounded<101>,
}

#[test]
fn test_auto_policy_byte_boundary_selection() {
    const {
        assert!(PackedActorCompactAuto::IS_MIXED_RADIX);
        assert!(PackedActorCompactAuto::CARRIER_BYTES == 3);
        assert!(core::mem::size_of::<PackedActorCompactAuto>() == 3);

        assert!(!PackedActorCompactSpeed::IS_MIXED_RADIX);
        assert!(PackedActorCompactSpeed::CARRIER_BYTES == 4);
        assert!(core::mem::size_of::<PackedActorCompactSpeed>() == 4);

        assert!(!PackedAutoPrefersSpeed::IS_MIXED_RADIX);
        assert!(PackedAutoPrefersSpeed::CARRIER_BYTES == 2);
    }

    let sample = AutoPrefersSpeed {
        team: Bounded::lit::<1>(),
        stance: Bounded::lit::<2>(),
        weapon: Bounded::lit::<5>(),
        hp: Bounded::lit::<99>(),
    };
    assert_eq!(AutoPrefersSpeed::unpack(sample.pack()), sample);
}

#[test]
fn test_boundary_validation_rejects_corrupt_wire_states() {
    // Mixed-Radix: valid states are 0..9_926_280; anything >= TOTAL_STATES must fail.
    let bad_raw = odd_int::U24::from_u64(PackedActorCompactAuto::TOTAL_STATES).unwrap();
    assert_eq!(
        PackedActorCompactAuto::try_from_raw(bad_raw),
        Err(PackError::InvalidCarrierState {
            raw: PackedActorCompactAuto::TOTAL_STATES,
            total_states: PackedActorCompactAuto::TOTAL_STATES,
        })
    );
    let max_raw = odd_int::U24::from_u64(0x00FF_FFFF).unwrap();
    assert!(PackedActorCompactAuto::try_from_raw(max_raw).is_err());

    // Speed bitfield: upper unused bits or out-of-range field bits must fail.
    assert!(PackedActorCompactSpeed::try_from_raw(u32::MAX).is_err());
    assert!(PackedActorCompactSpeed::try_from_raw(3).is_err()); // team == 3 (>= 3)
}

#[test]
fn test_chen_ho_exhaustive_0_to_999() {
    for d2 in 0..10u8 {
        for d1 in 0..10u8 {
            for d0 in 0..10u8 {
                let code = chen_ho_pack_3dec(d2, d1, d0).expect("valid digits");
                assert!(code < 1024);
                let (u2, u1, u0) = chen_ho_unpack_3dec(code).expect("valid code");
                assert_eq!((u2, u1, u0), (d2, d1, d0), "mismatch at ({d2},{d1},{d0})");
            }
        }
    }
    assert!(chen_ho_pack_3dec(10, 0, 0).is_err());
    assert!(chen_ho_unpack_3dec(1024).is_err());
}

#[test]
fn test_morton_2d_and_3d_roundtrip() {
    for &(x, y) in &[(0, 0), (1, 0), (0, 1), (0xFFFF, 0xFFFF), (12345, 54321)] {
        let code = morton2d_encode_u16(x, y);
        assert_eq!(morton2d_decode_u16(code), (x, y));
    }
    for &(x, y, z) in &[(0, 0, 0), (1023, 1023, 1023), (512, 255, 777), (1, 2, 3)] {
        let code = morton3d_encode_u10(x, y, z).expect("valid 10-bit");
        assert_eq!(morton3d_decode_u10(code), (x, y, z));
    }
    assert!(morton3d_encode_u10(1024, 0, 0).is_err());
}

#[test]
fn test_batch_wire_ram_lift() {
    let items: Vec<ActorCompactAuto> = (0..128u64)
        .map(|i| ActorCompactAuto {
            team: Bounded::new(i % 3).unwrap(),
            stance: Bounded::new(i % 4).unwrap(),
            weapon: Bounded::new(i % 15).unwrap(),
            phase: Bounded::new(i % 6).unwrap(),
            hp: Bounded::new(i % 101).unwrap(),
            armor: Bounded::new(i % 91).unwrap(),
        })
        .collect();

    let packed_cl = pack_to_cacheline_vec(&items);
    assert_eq!((packed_cl.as_ptr() as usize) % 64, 0);
    let unpacked_simd = unpack_to_simd_vec::<ActorCompactAuto>(&packed_cl);
    assert_eq!((unpacked_simd.as_ptr() as usize) % 32, 0);
    assert_eq!(&unpacked_simd[..], &items[..]);

    let mut dst_packed = vec![items[0].pack(); items.len()];
    pack_slice_into(&items, &mut dst_packed).unwrap();
    let mut dst_unpacked = vec![items[0]; items.len()];
    unpack_slice_into(&dst_packed, &mut dst_unpacked).unwrap();
    assert_eq!(dst_unpacked, items);

    // Mismatched slice lengths must fail explicitly.
    assert!(pack_slice_into(&items, &mut dst_packed[..10]).is_err());
    assert!(unpack_slice_into(&dst_packed, &mut dst_unpacked[..10]).is_err());
}

proptest! {
    #[test]
    fn proptest_mixed_radix_and_delta_splice_roundtrip(
        team in 0u64..3,
        stance in 0u64..4,
        weapon in 0u64..15,
        phase in 0u64..6,
        hp in 0u64..101,
        armor in 0u64..91,
        new_hp in 0u64..101,
        new_weapon in 0u64..15,
    ) {
        let orig = ActorCompactAuto {
            team: Bounded::new(team).unwrap(),
            stance: Bounded::new(stance).unwrap(),
            weapon: Bounded::new(weapon).unwrap(),
            phase: Bounded::new(phase).unwrap(),
            hp: Bounded::new(hp).unwrap(),
            armor: Bounded::new(armor).unwrap(),
        };
        let mut p = orig.pack();
        prop_assert_eq!(ActorCompactAuto::unpack(p), orig);
        let validated = PackedActorCompactAuto::try_from_raw(p.into_raw()).unwrap();
        prop_assert_eq!(validated, p);

        // Delta-in-place splice must mutate ONLY the target field.
        p.set_hp(Bounded::new(new_hp).unwrap());
        p.set_weapon(Bounded::new(new_weapon).unwrap());
        let after = ActorCompactAuto::unpack(p);
        prop_assert_eq!(after.team.get(), team);
        prop_assert_eq!(after.stance.get(), stance);
        prop_assert_eq!(after.weapon.get(), new_weapon);
        prop_assert_eq!(after.phase.get(), phase);
        prop_assert_eq!(after.hp.get(), new_hp);
        prop_assert_eq!(after.armor.get(), armor);
    }

    #[test]
    fn proptest_speed_bitfield_roundtrip(
        team in 0u64..3,
        stance in 0u64..4,
        weapon in 0u64..15,
        phase in 0u64..6,
        hp in 0u64..101,
        armor in 0u64..91,
        new_armor in 0u64..91,
    ) {
        let orig = ActorCompactSpeed {
            team: Bounded::new(team).unwrap(),
            stance: Bounded::new(stance).unwrap(),
            weapon: Bounded::new(weapon).unwrap(),
            phase: Bounded::new(phase).unwrap(),
            hp: Bounded::new(hp).unwrap(),
            armor: Bounded::new(armor).unwrap(),
        };
        let mut p = orig.pack();
        prop_assert_eq!(ActorCompactSpeed::unpack(p), orig);
        p.set_armor(Bounded::new(new_armor).unwrap());
        prop_assert_eq!(p.armor().get(), new_armor);
        prop_assert_eq!(p.hp().get(), hp);
        prop_assert_eq!(p.team().get(), team);
        prop_assert!(PackedActorCompactSpeed::try_from_raw(p.into_raw()).is_ok());
    }

    #[test]
    fn proptest_arbitrary_u24_never_panics(raw in 0u64..=0x00FF_FFFFu64) {
        let carrier = odd_int::U24::from_u64(raw).unwrap();
        let res = PackedActorCompactAuto::try_from_raw(carrier);
        if raw < PackedActorCompactAuto::TOTAL_STATES {
            let p = res.unwrap();
            let u = ActorCompactAuto::unpack(p);
            prop_assert_eq!(u.pack(), p);
        } else {
            prop_assert!(res.is_err());
        }
    }
}
