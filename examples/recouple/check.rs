use super::staged_phase::{MASS, WITNESS};
use super::{Details, Four, pentagon, turn};
use std::ops::Range;

// Each triple is [start, split, end] in leaf coordinates. Read actual leaves;
// never reconstruct a child using the rotation's predictor.
type Shape = [[usize; 3]; 3];
pub(super) const LEFT: Shape = [[0, 1, 2], [0, 2, 3], [0, 3, 4]];
pub(super) const OTHERS: [Shape; 4] = [
    [[0, 1, 3], [1, 2, 3], [0, 3, 4]],
    [[0, 1, 4], [1, 2, 3], [1, 3, 4]],
    [[0, 1, 4], [1, 2, 4], [2, 3, 4]],
    [[0, 1, 2], [0, 2, 4], [2, 3, 4]],
];

pub(super) fn encode(mass: Four, sums: Four, shape: Shape) -> Details {
    shape.map(|[lo, mid, hi]| {
        let a = mass[lo..mid].iter().sum::<i64>();
        let b = mass[mid..hi].iter().sum::<i64>();
        let l = sums[lo..mid].iter().sum::<i64>();
        let r = sums[mid..hi].iter().sum::<i64>();
        // ceil((b*l-a*r)/(a+b)), valid for signed moments too.
        -(a * r - b * l).div_euclid(a + b)
    })
}

fn check(mass: Four, sums: Four) -> (Details, Details) {
    let left = encode(mass, sums, LEFT);
    let phase = sums.iter().sum::<i64>().rem_euclid(mass.iter().sum());
    let states = pentagon(phase, mass, left);
    for (actual, shape) in states.into_iter().zip(OTHERS) {
        assert_eq!(actual, encode(mass, sums, shape));
    }
    (left, states[2])
}

pub(super) fn exhaust() {
    let mut cases = 0;
    for pattern in 0..81 {
        let mass = std::array::from_fn(|i| 1 + (pattern / 3_i64.pow(i as u32)) % 3);
        for word in 0..625 {
            let sums = std::array::from_fn(|i| (word / 5_i64.pow(i as u32)) % 5 - 2);
            check(mass, sums);
            cases += 1;
        }
    }
    println!("{cases} signed four-cell cases: both paths, reverse, and all direct shapes agree");
    let mut phase_two = [0, -1, 0];
    let mut phase_zero = phase_two;
    turn(2, [1; 3], [0, 1], &mut phase_two, true);
    turn(3, [1; 3], [0, 1], &mut phase_zero, true);
    assert_eq!((phase_two, phase_zero), ([0, -1, 0], [-1, 0, 0]));
    println!("same input details [0,-1]; at phases 2 and 0 the outputs are [0,-1] and [-1,0]");

    // At S = -1 and S + 16, four bits suffice for the first turn but not the second.
    let mass @ [a, b, c, d] = MASS;
    let [_, nested, right, balanced] = OTHERS;
    for (sums, bc) in WITNESS.into_iter().zip([0, 1]) {
        let phase = sums.iter().sum::<i64>().rem_euclid(32);
        let mut details = encode(mass, sums, balanced);
        assert_eq!(details, [0; 3]);
        turn(phase % 16, [a, b, c + d], [0, 1], &mut details, true);
        assert_eq!(details, encode(mass, sums, right));
        assert_eq!(details, [0; 3]);
        let bcd = phase - super::predict(phase, a, a + b + c + d) - details[0];
        turn(bcd, [b, c, d], [1, 2], &mut details, false);
        assert_eq!(details, encode(mass, sums, nested));
        assert_eq!(details, [0, bc, 0]);
    }

    // Raising one sample in D breaks the promise of whole levels per cell.
    for (last, cd) in [(30, -7), (31, -8)] {
        let sums = [56, -20, 30, last];
        let (left, right) = check(mass, sums);
        assert_eq!(left, [35, -18, -21]);
        assert_eq!(right, [14, -42, cd]);
        let phase = sums.iter().sum::<i64>().rem_euclid(32);
        for (actual, shape) in pentagon(phase, mass, left).into_iter().zip(OTHERS) {
            assert_eq!(actual, encode(mass, sums, shape));
        }
        if phase != 0 {
            assert_eq!(pentagon(0, mass, left)[2][2], -7);
        }
    }

    // In boundary order the inner A|B detail precedes the root AB|C.
    // For C = 0 the B|C predictor is floor(-1/2), not zero.
    for c in [0_i64, 1] {
        let (a, b) = (1_i64, -1_i64);
        let phase = (a + b + c).rem_euclid(3);
        let mut details = [
            a - (a + b).div_euclid(2),
            a + b - (2 * phase).div_euclid(3),
            0,
        ];
        assert_eq!(details, [1, 0, 0]);
        turn(phase, [1; 3], [0, 1], &mut details, true);
        assert_eq!(details, [1, -c, 0]);
        turn(phase, [1; 3], [0, 1], &mut details, false);
        assert_eq!(details, [1, 0, 0]);
        turn(0, [1; 3], [0, 1], &mut details, true);
        assert_eq!(details[1], 0);
    }
}

#[test]
fn one_split_needs_only_the_distinct_rounding_offsets() {
    use std::collections::BTreeSet;

    fn gcd(mut a: i64, mut b: i64) -> i64 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }

    for a in 1..=6 {
        for b in 1..=6 {
            for c in 1..=6 {
                let m = a + b;
                let w = m + c;
                let d = gcd(a, m);
                let (p, q, n) = (a / d, m / d, w / gcd(w, d));
                let mut count = q;
                for j in 1..p {
                    let i = (j * n + p - 1) / p;
                    if q * (i - 1) / n == q * i / n {
                        count += 1;
                    }
                }

                let mut offsets = BTreeSet::new();
                for total in -w..w {
                    let r = total.rem_euclid(w);
                    let h = p * (m * r / w) - q * (a * r / w);
                    offsets.insert(h);
                    assert!(-p < h && h < q);
                    if [a, b, c] == [1, 2, 2] {
                        assert_eq!(h, r / 2);
                    }
                    // Every possible threshold modulo q. Reconstruct at the
                    // signed total, then measure both contrasts on the leaves.
                    for u in -q..0 {
                        let v = -1;
                        let ab = (m * total).div_euclid(w) + u;
                        let x = (a * ab).div_euclid(m) + v;
                        let sums = [x, ab - x, total - ab, 0];
                        let direct = encode([a, b, c, 1], sums, OTHERS[0]);
                        assert_eq!(direct[0], v + (p * u + h).div_euclid(q));
                        let mut rotated = [v, u, 0];
                        turn(total, [a, b, c], [0, 1], &mut rotated, true);
                        assert_eq!(rotated[..2], direct[..2]);
                    }
                }
                assert_eq!(count, offsets.len() as i64);
            }
        }
    }

    // A short search for agreement of BOTH details can miss a separator.
    for (last, expected) in [(2, 6), (4, 7)] {
        let mut classes = BTreeSet::new();
        for total in 0..7 {
            let mut signature = Vec::new();
            for u in -1..=1 {
                for v in -1..=last {
                    let mut details = [v, u, 0];
                    turn(total, [1, 1, 5], [0, 1], &mut details, true);
                    signature.push(details);
                }
            }
            classes.insert(signature);
        }
        assert_eq!(classes.len(), expected);
    }
}

#[test]
fn requesting_the_inner_bc_split_separates_every_root_label_tie() {
    use super::staged_phase::offset;
    let [_, nested, right, balanced] = OTHERS;
    let ab = |s: i64| super::predict(s, 3, 4);
    // Construct actual signed leaves, independently of the contrast decoder.
    let read = |s, u, v| {
        let left = ab(s) + u;
        let a = super::predict(left, 7, 12) + v;
        let c = super::predict(s - left, 5, 8);
        let sums = [a, left - a, c, s - left - c];
        assert_eq!(encode(MASS, sums, balanced), [v, u, 0]);
        let root = encode(MASS, sums, right)[0];
        assert_eq!(root, v + (7 * u + offset(s)).div_euclid(12));
        (root, encode(MASS, sums, nested)[1])
    };

    let mut labels = [false; 13];
    for s in 0..32 {
        labels[(offset(s) + 3) as usize] = true;
        for t in s + 1..32 {
            if offset(s) != offset(t) {
                // Seven is its own inverse mod 12. Land the larger floor on a jump.
                let u = (-7 * offset(s).max(offset(t))).rem_euclid(12);
                assert_ne!(read(s, u, 0).0, read(t, u, 0).0);
            } else {
                // Set CD to one at s. Slide the B contrast through a whole period.
                let u = s - ab(s) - 1;
                assert!((-1..=1).any(|v| {
                    let x = read(s, u, v);
                    let y = read(t - 32, u, v);
                    x.0 == y.0 && x.1 != y.1
                }));
            }
        }
    }
    assert!(labels.into_iter().all(|used| used));
}

fn varint_bytes(x: u64) -> u32 {
    (64 - x.leading_zeros()).max(1).div_ceil(7)
}

pub(super) fn frames(input: &[u8], mass: Four, ranges: &[Range<usize>; 4]) -> (u32, u32, usize) {
    let (mut residual_bytes, mut left_sum_bytes, mut changed_mean) = (0, 0, 0);
    for frame in input.chunks_exact(64) {
        let sums =
            std::array::from_fn(|i| frame[ranges[i].clone()].iter().map(|&v| i64::from(v)).sum());
        let (left, _) = check(mass, sums);
        for (d, [lo, mid, _]) in left.into_iter().zip(LEFT) {
            residual_bytes += varint_bytes(((d << 1) ^ (d >> 63)) as u64);
            left_sum_bytes += varint_bytes(sums[lo..mid].iter().sum::<i64>() as u64);
        }
        let level = std::array::from_fn(|i| (sums[i] as f64 / mass[i] as f64).round_ties_even());
        changed_mean += usize::from(rounded(mass, level, LEFT) != rounded(mass, level, OTHERS[2]));
    }
    (residual_bytes, left_sum_bytes, changed_mean)
}

fn rounded(mass: Four, mut level: [f64; 4], mut shape: Shape) -> f64 {
    shape.sort_unstable_by_key(|[lo, _, hi]| hi - lo);
    for [lo, mid, hi] in shape {
        let a = mass[lo..mid].iter().sum::<i64>() as f64;
        let b = mass[mid..hi].iter().sum::<i64>() as f64;
        level[lo] = ((a * level[lo] + b * level[mid]) / (a + b)).round_ties_even();
    }
    level[0]
}
