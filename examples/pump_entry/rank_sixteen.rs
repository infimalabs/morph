//! Coordinates are doubled: all even or all odd, with coordinate sum divisible by four.
//! Count short vectors without storing the higher shells; keep labels only for roots.

type Root = [i8; 16];

#[path = "shell_drift.rs"]
mod shell_drift;

fn d16_edge(index: usize) -> (usize, i32) {
    match index {
        15 => (15, -1),
        14 => (0, -1),
        i => (i + 1, 1),
    }
}

fn census<const N: usize>() -> ([usize; 4], Vec<[i8; N]>) {
    fn visit<const N: usize>(
        x: &mut [i8; N],
        i: usize,
        norm: i16,
        sum: i16,
        odd: bool,
        emit: &mut impl FnMut(&[i8; N], usize),
    ) {
        if i == N {
            if sum % 4 == 0 {
                assert_eq!(norm % 8, 0);
                emit(x, norm as usize / 8);
            }
            return;
        }
        let tail_min = if odd { (N - i - 1) as i16 } else { 0 };
        let choices: &[i8] = if odd {
            &[-3, -1, 1, 3]
        } else {
            &[-4, -2, 0, 2, 4]
        };
        for &v in choices {
            let v16 = i16::from(v);
            let next = norm + v16 * v16;
            if next + tail_min <= 24 {
                x[i] = v;
                visit(x, i + 1, next, sum + v16, odd, emit);
            }
        }
    }
    let mut counts = [0; 4];
    let mut roots = Vec::new();
    for odd in [false, true] {
        visit(&mut [0; N], 0, 0, 0, odd, &mut |r, k| {
            counts[k] += 1;
            if k == 1 {
                roots.push(*r);
            }
        });
    }
    (counts, roots)
}

fn root_components(roots: &[Root]) -> Vec<usize> {
    let mut seen = vec![false; roots.len()];
    let mut sizes = Vec::new();
    for seed in 0..roots.len() {
        if seen[seed] {
            continue;
        }
        seen[seed] = true;
        let mut todo = vec![seed];
        let mut size = 0;
        while let Some(i) = todo.pop() {
            size += 1;
            let mut angles = [0; 5];
            for (j, s) in roots.iter().enumerate() {
                let dot: i16 = roots[i]
                    .iter()
                    .zip(s)
                    .map(|(&x, &y)| i16::from(x) * i16::from(y))
                    .sum();
                assert_eq!(dot % 4, 0);
                angles[(2 + dot / 4) as usize] += 1;
                if dot != 0 && !seen[j] {
                    seen[j] = true;
                    todo.push(j);
                }
            }
            assert_eq!(angles, [1, 56, 366, 56, 1]);
        }
        sizes.push(size);
    }
    sizes
}

#[test]
fn shell_and_angle_counts_tie_but_labelled_components_separate() {
    let (eight, roots8) = census::<8>();
    let (sixteen, roots16) = census::<16>();
    let double: [usize; 4] =
        std::array::from_fn(|k| (0..=k).map(|i| eight[i] * eight[k - i]).sum());
    assert_eq!(double, sixteen);
    assert_eq!(sixteen, [1, 480, 61_920, 1_050_240]);
    let mut roots88 = Vec::with_capacity(2 * roots8.len());
    for i in [0, 8] {
        for r in &roots8 {
            let mut v = [0; 16];
            v[i..i + 8].copy_from_slice(r);
            roots88.push(v);
        }
    }
    assert_eq!(root_components(&roots88), [240, 240]);
    assert_eq!(root_components(&roots16), [480]);
}

#[test]
fn aligned_rank_sixteen_neighbors_share_two_glue_cosets() {
    // Labels 0,v,s,c = 0,1,2,3; addition modulo D8 is XOR.
    let block = |label: u8| {
        let mut v = [i16::from(label >> 1); 8];
        v[0] += 2 * i16::from(label & 1);
        v
    };
    let member =
        |v: &[i16]| v.iter().all(|x| (x - v[0]) % 2 == 0) && v.iter().sum::<i16>() % 4 == 0;
    let mut e = Vec::new();
    let mut d = Vec::new();
    for i in 0..4 {
        for j in 0..4 {
            let (a, b) = (block(i), block(j));
            if member(&a) && member(&b) {
                e.push((i, j));
            }
            let both: [i16; 16] = std::array::from_fn(|k| if k < 8 { a[k] } else { b[k - 8] });
            if member(&both) {
                d.push((i, j));
            }
        }
    }
    assert_eq!(e, [(0, 0), (0, 2), (2, 0), (2, 2)]);
    assert_eq!(d, [(0, 0), (1, 1), (2, 2), (3, 3)]);
    let intersection: Vec<_> = e.iter().copied().filter(|p| d.contains(p)).collect();
    assert_eq!(intersection, [(0, 0), (2, 2)]);
    let sum: std::collections::BTreeSet<_> = e
        .iter()
        .flat_map(|&(a, b)| d.iter().map(move |&(c, f)| (a ^ c, b ^ f)))
        .collect();
    assert_eq!(sum.len(), 8);
    // Four times the inner product of (s,0) with (v,v) in doubled coordinates.
    assert_eq!(
        block(2)
            .iter()
            .zip(block(1))
            .map(|(a, b)| a * b)
            .sum::<i16>(),
        2
    );
}

#[test]
fn the_d16_sweep_also_has_order_thirty_but_its_sixth_power_fixes_four_modes() {
    // Each edge of the signed permutation acts on one exact basis vector.
    // A fifth-turn average has trace equal to the fixed-space dimension.
    let mut trace_sum = 0;
    let mut return_times = [0; 16];
    for (seed, period) in return_times.iter_mut().enumerate() {
        let (mut index, mut sign) = (seed, 1);
        for n in 0..30 {
            if n % 6 == 0 && index == seed {
                trace_sum += sign;
            }
            let (next, factor) = d16_edge(index);
            index = next;
            sign *= factor;
            if index == seed && sign == 1 && *period == 0 {
                *period = n + 1;
            }
        }
    }
    assert_eq!(return_times[..15], [30; 15]);
    assert_eq!(return_times[15], 2);
    assert_eq!(trace_sum, 5 * 4);
}

#[test]
fn minus_fifteen_splits_one_primitive_clock_or_two() {
    use super::{cartan, characteristic, coxeter, coxeter_element, mul};

    let block = coxeter_element(&cartan(8));
    let mut double = vec![vec![0; 16]; 16];
    let mut signed = vec![vec![0; 16]; 16];
    for j in 0..16 {
        let start = 8 * (j / 8);
        double[j][start..start + 8].copy_from_slice(&block[j % 8]);
        let (i, sign) = d16_edge(j);
        signed[i][j] = sign.into();
    }
    let phi30 = coxeter(8);
    let phi10 = [1, -1, 1, -1, 1];
    let phi6 = [1, -1, 1];
    let phi2_squared = [1, 2, 1];
    assert_eq!(characteristic(&double), mul(&phi30, &phi30));
    assert_eq!(
        characteristic(&signed),
        mul(&phi30, &mul(&phi10, &mul(&phi6, &phi2_squared)))
    );

    // ζ ↦ ζ^17 conjugates both √5 (17 ≡ 2 mod 5) and √−3 (17 ≡ 2
    // mod 3). Its four powers fix their product: orbits under these
    // powers are irreducible factors over Q(√−15).
    let orbit = |n, mut k| {
        let mut exponents = Vec::new();
        let first = k;
        loop {
            exponents.push(k);
            k = (17 * k) % n;
            if k == first {
                break;
            }
        }
        exponents.sort_unstable();
        exponents
    };
    assert_eq!(orbit(30, 1), [1, 17, 19, 23]);
    assert_eq!(orbit(30, 7), [7, 11, 13, 29]);
    assert_eq!(orbit(10, 1), [1, 3, 7, 9]);
    assert_eq!(orbit(6, 1), [1, 5]);
    assert_eq!(orbit(2, 1), [1]);
}
