use core::hint::black_box;
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use pack_kit::math::{
    chen_ho_pack_3dec, chen_ho_unpack_3dec, morton3d_decode_u10, morton3d_encode_u10,
};
use pack_kit::{Bounded, Pack, Packable, pack_slice_into, unpack_slice_into};

#[repr(C)]
#[derive(Clone, Copy)]
struct ActorFlatReprC {
    team: u8,
    stance: u8,
    weapon: u8,
    phase: u8,
    hp: u8,
    armor: u8,
}

#[derive(Pack, Clone, Copy)]
#[pack(auto)]
struct ActorDensity {
    team: Bounded<3>,
    stance: Bounded<4>,
    weapon: Bounded<15>,
    phase: Bounded<6>,
    hp: Bounded<101>,
    armor: Bounded<91>,
}

#[derive(Pack, Clone, Copy)]
#[pack(policy = PackPolicy::Speed)]
struct ActorSpeed {
    team: Bounded<3>,
    stance: Bounded<4>,
    weapon: Bounded<15>,
    phase: Bounded<6>,
    hp: Bounded<101>,
    armor: Bounded<91>,
}

fn generate_realistic_actors(
    n: usize,
) -> (Vec<ActorFlatReprC>, Vec<ActorDensity>, Vec<ActorSpeed>) {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed >> 32
    };
    let mut flat = Vec::with_capacity(n);
    let mut dens = Vec::with_capacity(n);
    let mut spd = Vec::with_capacity(n);
    for _ in 0..n {
        let team = next() % 3;
        let stance = next() % 4;
        let weapon = next() % 15;
        let phase = next() % 6;
        let hp = next() % 101;
        let armor = next() % 91;
        flat.push(ActorFlatReprC {
            team: team as u8,
            stance: stance as u8,
            weapon: weapon as u8,
            phase: phase as u8,
            hp: hp as u8,
            armor: armor as u8,
        });
        dens.push(ActorDensity {
            team: Bounded::new(team).unwrap(),
            stance: Bounded::new(stance).unwrap(),
            weapon: Bounded::new(weapon).unwrap(),
            phase: Bounded::new(phase).unwrap(),
            hp: Bounded::new(hp).unwrap(),
            armor: Bounded::new(armor).unwrap(),
        });
        spd.push(ActorSpeed {
            team: Bounded::new(team).unwrap(),
            stance: Bounded::new(stance).unwrap(),
            weapon: Bounded::new(weapon).unwrap(),
            phase: Bounded::new(phase).unwrap(),
            hp: Bounded::new(hp).unwrap(),
            armor: Bounded::new(armor).unwrap(),
        });
    }
    (flat, dens, spd)
}

fn bench_pack_kit(c: &mut Criterion) {
    let n = 16_384usize;
    let (flat, dens_src, spd_src) = generate_realistic_actors(n);
    let mut dens_packed = vec![dens_src[0].pack(); n];
    pack_slice_into(&dens_src, &mut dens_packed).unwrap();
    let mut spd_packed = vec![spd_src[0].pack(); n];
    pack_slice_into(&spd_src, &mut spd_packed).unwrap();

    println!(
        "16,384 actors footprint: repr(C)={} B ({} B/elem), Speed(u32)={} B ({} B/elem), Density(U24)={} B ({} B/elem)",
        n * core::mem::size_of::<ActorFlatReprC>(),
        core::mem::size_of::<ActorFlatReprC>(),
        n * core::mem::size_of::<PackedActorSpeed>(),
        core::mem::size_of::<PackedActorSpeed>(),
        n * core::mem::size_of::<PackedActorDensity>(),
        core::mem::size_of::<PackedActorDensity>(),
    );

    let mut read_g = c.benchmark_group("pack_single_field_read_16k");
    read_g.throughput(Throughput::Elements(n as u64));
    read_g.bench_function("flat_repr_c_6B", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for a in black_box(&flat) {
                sum += a.hp as u64;
            }
            black_box(sum)
        });
    });
    read_g.bench_function("pack_speed_u32_4B", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for a in black_box(&spd_packed) {
                sum += a.hp().get();
            }
            black_box(sum)
        });
    });
    read_g.bench_function("pack_density_u24_3B", |b| {
        b.iter(|| {
            let mut sum = 0u64;
            for a in black_box(&dens_packed) {
                sum += a.hp().get();
            }
            black_box(sum)
        });
    });
    read_g.finish();

    let mut mut_g = c.benchmark_group("pack_inplace_mutate_16k");
    mut_g.throughput(Throughput::Elements(n as u64));
    mut_g.bench_function("density_full_unpack_repack", |b| {
        let mut work = dens_packed.clone();
        let hp_val = Bounded::<101>::lit::<50>();
        b.iter(|| {
            for a in &mut work {
                let mut u = ActorDensity::unpack(*a);
                u.hp = black_box(hp_val);
                *a = u.pack();
            }
            black_box(work[0])
        });
    });
    mut_g.bench_function("density_delta_splice", |b| {
        let mut work = dens_packed.clone();
        let hp_val = Bounded::<101>::lit::<50>();
        b.iter(|| {
            for a in &mut work {
                a.set_hp(black_box(hp_val));
            }
            black_box(work[0])
        });
    });
    mut_g.finish();

    let mut lift_g = c.benchmark_group("pack_batch_lift_16k");
    lift_g.throughput(Throughput::Elements(n as u64));
    lift_g.bench_function("pack_slice_density_u24", |b| {
        let mut dst = dens_packed.clone();
        b.iter(|| {
            pack_slice_into(black_box(&dens_src), &mut dst).unwrap();
            black_box(dst[0])
        });
    });
    lift_g.bench_function("unpack_slice_density_u24", |b| {
        let mut dst = dens_src.clone();
        b.iter(|| {
            unpack_slice_into(black_box(&dens_packed), &mut dst).unwrap();
            black_box(dst[0].hp.get())
        });
    });
    lift_g.finish();

    let mut math_g = c.benchmark_group("pack_math_kernels_4096");
    let digits: Vec<(u8, u8, u8)> = (0..4096)
        .map(|i| {
            (
                ((i * 7) % 10) as u8,
                ((i * 13) % 10) as u8,
                ((i * 17) % 10) as u8,
            )
        })
        .collect();
    math_g.throughput(Throughput::Elements(4096));
    math_g.bench_function("chen_ho_roundtrip_10bit", |b| {
        b.iter(|| {
            let mut acc = 0u32;
            for &(d2, d1, d0) in black_box(&digits) {
                let c10 = chen_ho_pack_3dec(d2, d1, d0).unwrap();
                let (u2, u1, u0) = chen_ho_unpack_3dec(c10).unwrap();
                acc += (u2 as u32) + (u1 as u32) + (u0 as u32);
            }
            black_box(acc)
        });
    });
    math_g.bench_function("morton3d_u10_roundtrip", |b| {
        b.iter(|| {
            let mut acc = 0u32;
            for i in 0..4096u16 {
                let x = (i.wrapping_mul(37)) & 1023;
                let y = (i.wrapping_mul(73)) & 1023;
                let z = (i.wrapping_mul(113)) & 1023;
                let m = morton3d_encode_u10(black_box(x), black_box(y), black_box(z)).unwrap();
                let (dx, dy, dz) = morton3d_decode_u10(m);
                acc ^= (dx as u32) ^ (dy as u32) ^ (dz as u32);
            }
            black_box(acc)
        });
    });
    math_g.finish();
}

criterion_group!(benches, bench_pack_kit);
criterion_main!(benches);
