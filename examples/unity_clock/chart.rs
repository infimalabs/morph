//! Two changes of coordinates for the same mixed product.
use super::{SixRegister, basis, step};

fn product(x: SixRegister, y: SixRegister) -> SixRegister {
    x.checked_mul(y).unwrap()
}

fn neg(x: SixRegister) -> SixRegister {
    SixRegister(x.0.map(|r| r.map(|v| -v)))
}

#[test]
fn the_signed_clock_axes_are_an_integral_conformal_frame() {
    let o = basis(1);
    let infinity = neg(o.plastic_step().unwrap());
    let phi = basis(0).golden_step().unwrap();
    let u = (0..3).fold(phi, |x, _| x.plastic_step().unwrap());
    let v = phi.undo_plastic().unwrap();
    let axes = [o, infinity, basis(0), u, neg(v), v.undo_plastic().unwrap()];
    let mut columns = axes.map(|x| {
        let [[a, b, c], [d, e, f]] = x.0;
        [a, b, c, d, e, f].map(i128::from)
    });
    assert_eq!(morph::determinant_in_place(&mut columns).unwrap().abs(), 1);
    for (i, x) in axes.into_iter().enumerate() {
        for (j, y) in axes.into_iter().enumerate() {
            let expected = match (i, j) {
                (0, 1) | (1, 0) | (5, 5) => -1,
                (2, 2) | (3, 3) | (4, 4) => 1,
                _ => 0,
            };
            assert_eq!(product(x, y).0[0][0], expected);
        }
    }
    let shifted = infinity.plastic_step().unwrap();
    assert_eq!(product(shifted, shifted).0[0][0], 1);
}

#[test]
fn point_membership_requires_the_whole_chart_at_the_right_scale() {
    let p = [1 << 31, 0, -(1 << 31)];
    let x = SixRegister::from_point(p).unwrap();
    assert_eq!(x.0[0][2], i64::MIN);
    assert_eq!(x.to_point(), Some(p));
    assert_eq!(SixRegister::from_point([p[0], 1, p[2]]), None);
    assert_eq!(SixRegister::from_point([i64::MIN; 3]), None);
    let moved = x.plastic_step().unwrap();
    assert_eq!(moved.to_point(), None);
    assert_eq!(moved.undo_plastic().unwrap().to_point(), Some(p));
    for i in 0..6 {
        let mut changed = x;
        changed.0[i / 3][i % 3] += 1;
        assert_eq!(changed.to_point(), None);
    }
}

#[test]
fn the_distance_lens_moves_back_twice() {
    let points: [[i64; 3]; 5] = [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let mut distances = points.map(|p| {
        points.map(|q| {
            let expected: i64 = p.into_iter().zip(q).map(|(x, y)| (x - y).pow(2)).sum();
            let mut x = SixRegister::from_point(p).unwrap();
            let mut y = SixRegister::from_point(q).unwrap();
            let mut lens = basis(0);
            for (gold, plastic) in [(false, true), (true, false), (true, true)] {
                x = step(x, gold, plastic, true).unwrap();
                y = step(y, gold, plastic, true).unwrap();
                for _ in 0..2 {
                    lens = step(lens, gold, plastic, false).unwrap();
                }
                assert_eq!(product(lens, product(x, y)).0[0][0], -2 * expected);
            }
            i128::from(expected)
        })
    });
    assert_ne!(morph::determinant_in_place(&mut distances).unwrap(), 0);
}

// Two lies. Each link carries the checks it toggles and the labels it
// changes on the spanning tree (outer path, then spokes). One bit per dot.
fn two_bad_ranges(m: usize, mut opposite: impl FnMut(usize, usize) -> bool) -> u64 {
    assert!((5..=31).contains(&m) && m % 2 == 1);
    let bit = |i: usize| 1_u64 << i;
    let row = bit(m) - 1;
    let links = (0..m).flat_map(|i| {
        let suffix = row & (!0 << (i + 1));
        let outer = bit(m) | bit(i) | bit((i + m - 1) % m);
        let spoke = bit(i) | bit((i + m - 2) % m);
        [
            (i, (i + 1) % m, outer, suffix | (suffix << m)),
            (i, m + i, spoke, bit(m + i)),
            (m + i, m + (i + 2) % m, bit(i), 0),
        ]
    });
    let (mut failed, mut labels) = (0, 0);
    for (i, j, checks, flip) in links.clone() {
        if opposite(i, j) {
            failed ^= checks;
            labels ^= flip;
        }
    }
    if failed == 0 {
        return labels;
    }
    let mut disagrees = |s: u64, i: usize, offset: usize| {
        let j = (i + offset) % m + if i < m { m } else { 0 };
        opposite(i, j) != ((s >> i ^ s >> j) & 1 != 0)
    };
    if let Some((i, j, _, flip)) = links.clone().find(|&(_, _, c, _)| c == failed) {
        labels ^= flip;
        for end in [i, j] {
            if disagrees(labels, end, 1) {
                if disagrees(labels, end, 2) {
                    labels ^= bit(end);
                }
                break;
            }
        }
        return labels;
    }

    // Exactly one member of each possible pair failed this short check.
    let witness = bit(failed.trailing_zeros() as usize);
    let mut first = None;
    for (_, _, c, f) in links.clone().filter(|&(_, _, c, _)| c & witness != 0) {
        for (_, _, d, g) in links.clone() {
            if c ^ d != failed {
                continue;
            }
            let candidate = labels ^ f ^ g;
            if let Some(old) = first {
                let mut cut: u64 = old ^ candidate;
                if cut.count_ones() > 2 {
                    cut ^= bit(2 * m) - 1;
                }
                let i = cut.trailing_zeros() as usize;
                return if disagrees(old, i, 1) { candidate } else { old };
            }
            first = Some(candidate);
        }
    }
    first.unwrap()
}

#[test]
fn uncalibrated_ranges_correct_two_lies_even_on_fresh_checks() {
    for m in [5, 7, 9, 13, 31] {
        let actual = 0x96da_27b3_091d_c5e7_u64 & ((1 << (2 * m)) - 1);
        let budget = 3 * m + 3;
        let mut worst = 0;
        for last in 0..=budget {
            for first in 0..=last {
                let mut seen = [0_u64; 62];
                let mut paid = 0;
                let answer = two_bad_ranges(m, |i, j| {
                    let (a, b) = (i.min(j), i.max(j));
                    assert!(a < b && b < 2 * m);
                    assert_eq!(seen[a] & (1 << b), 0);
                    seen[a] |= 1 << b;
                    paid += 1;
                    ((actual >> a ^ actual >> b) & 1 != 0) ^ (paid == first || paid == last)
                });
                let diff = actual ^ answer;
                assert!(diff == 0 || diff == (1 << (2 * m)) - 1);
                worst = worst.max(paid);
            }
        }
        assert_eq!(worst, budget);
    }
}

// One possibly false answer. A path that disagrees with its closing
// link has exactly one bad link, so all subsequent probes are reliable.
fn recover_sides(side: &mut [bool], mut opposite: impl FnMut(usize, usize) -> bool) {
    let n = side.len();
    assert!(n >= 4);
    side[0] = false;
    let mut cap = 2;
    // r checks can cover 2^r − r marks, counting the root.
    let mut capacity = 2;
    while capacity < n {
        cap *= 2;
        capacity += cap - 1;
    }
    let mut start = 0;
    while start + 1 < n {
        let end = (start + cap - 1).min(n - 1);
        for i in start + 1..=end {
            side[i] = side[i - 1] ^ opposite(i - 1, i);
        }
        if side[end] != opposite(0, end) {
            // Prefix labels first go wrong at hi. A false closing
            // link alone means hi = end + 1 and nothing needs flipping.
            let (mut lo, mut hi) = (start, end + 1);
            while hi - lo > 1 {
                let mid = (lo + hi) / 2;
                // Never repeat the first or closing link. By the time
                // one end needs testing, the other end's side is known.
                let actual = if mid == 1 {
                    !side[end] ^ opposite(end, mid)
                } else if mid == end {
                    side[1] ^ opposite(1, mid)
                } else {
                    opposite(0, mid)
                };
                if side[mid] == actual {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            for label in &mut side[hi..end + 1] {
                *label = !*label;
            }
            for (i, label) in side.iter_mut().enumerate().skip(end + 1) {
                *label = opposite(0, i);
            }
            return;
        }
        start = end;
        cap /= 2;
    }
}

#[test]
fn uncalibrated_ranges_meet_the_one_lie_count_without_repeating_a_pair() {
    for n in 4..=64 {
        let mut worst = 0;
        for fault in 0..=2 * n {
            let mut seen = [0_u64; 64];
            let mut paid = 0;
            let mut side = [false; 64];
            let known = |i: usize| i.count_ones() % 2 == 1;
            recover_sides(&mut side[..n], |a, b| {
                let (i, j) = (a.min(b), a.max(b));
                assert_ne!(i, j);
                assert_eq!(seen[i] & (1 << j), 0);
                seen[i] |= 1 << j;
                paid += 1;
                known(i) ^ known(j) ^ (paid == fault)
            });
            assert!(side[..n].iter().enumerate().all(|(i, &s)| s == known(i)));
            worst = worst.max(paid);
        }
        // Each answer string identifies the side pattern AND the lie
        // position (or no lie). One fewer binary answer cannot suffice.
        let patterns = 1_u128 << (n - 1);
        assert!(patterns * (worst + 1) as u128 <= 1_u128 << worst);
        assert!(patterns * worst as u128 > 1_u128 << (worst - 1));
    }
}

#[test]
fn uncalibrated_ranges_need_three_fixed_links_across_every_cut() {
    for n in 2_usize..=12 {
        let links = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
            .filter(|&(i, j)| j - i == 1 || j - i == n - 1 || j - i == n / 2);
        if n >= 4 {
            assert_eq!(links.clone().count(), (3 * n).div_ceil(2));
        }
        // Hold the last sign fixed to quotient out the global flip.
        let cuts = (1_usize..1 << (n - 1)).map(|mask| {
            links
                .clone()
                .filter(|&(i, j)| ((mask >> i) ^ (mask >> j)) & 1 != 0)
                .count()
        });
        assert_eq!(cuts.min(), Some(3.min(n - 1)));
    }
}

fn mark(p: [i64; 3], gain: i64) -> SixRegister {
    let x = SixRegister::from_point(p).unwrap();
    SixRegister(x.0.map(|row| row.map(|v| v * gain)))
}

fn read(x: SixRegister, y: SixRegister) -> i128 {
    -x.checked_pairing(y).unwrap() / 2
}

// The fixtures have integral projections. Border the anchor matrix once
// per requested entry to evaluate xᵀ A⁻¹ y without resolving any gains.
fn projection<const N: usize, const B: usize>(
    gram: [[i128; N]; N],
) -> impl Fn([i128; N], [i128; N]) -> i128 {
    use morph::determinant_in_place as det;
    assert_eq!(B, N + 1);
    let divisor = -det(&mut { gram }).unwrap();
    move |x, y| {
        let mut bordered = [[0; B]; B];
        for i in 0..N {
            bordered[i][..N].copy_from_slice(&gram[i]);
            bordered[i][N] = y[i];
            bordered[N][i] = x[i];
        }
        let numerator = det(&mut bordered).unwrap();
        assert_eq!(numerator % divisor, 0);
        numerator / divisor
    }
}

#[test]
fn uncalibrated_ranges_with_three_anchors_can_leave_a_cycle_ambiguous() {
    let anchors = [mark([-1, 0, 0], 1), mark([0, 0, 0], 2), mark([1, 0, 0], 3)];
    let packet = |x| anchors.map(|a| read(x, a));
    let middle = projection::<3, 4>(anchors.map(packet));
    let capture = |directions: [[i64; 2]; 4]| {
        let dots = std::array::from_fn::<_, 4, _>(|i| {
            let [y, z] = directions[i];
            mark([i as i64, y, z], i as i64 + 1)
        });
        let cycle = std::array::from_fn::<_, 4, _>(|i| read(dots[i], dots[(i + 1) % 4]));
        let actual = [read(dots[0], dots[2]), read(dots[1], dots[3])];
        ((dots.map(packet), cycle), actual)
    };

    // Predict both missing ranges from packets and cycle alone.
    let predict = |(packets, cycle): ([[i128; 3]; 4], [i128; 4])| {
        let h = packets.map(|x| packets.map(|y| middle(x, y)));
        let link = |i: usize| h[i][(i + 1) % 4] - cycle[i];
        [0, 1].map(|i| {
            let j = i + 2;
            let through = |k: usize| {
                let (prev, next) = ((k + 3) % 4, (k + 1) % 4);
                let (u, v) = (link(prev), link(k));
                let a = h[k][k];
                let square = (a * h[prev][prev] - u * u) * (a * h[next][next] - v * v);
                let root = square.isqrt();
                assert_eq!(root * root, square);
                [u * v - root, u * v + root].map(|dot| {
                    assert_eq!(dot % a, 0);
                    h[i][j] - dot / a
                })
            };
            let other = through((i + 3) % 4);
            let mut common = through(i + 1).into_iter().filter(|d| other.contains(d));
            let high = common.next().unwrap();
            [common.next().unwrap_or(high), high]
        })
    };

    let (tape, actual) = capture([[5, 0], [3, 4], [0, 5], [-4, 3]]);
    assert_eq!(predict(tape), actual.map(|x| [x, x]));
    let (tape, left) = capture([[5, 0], [3, 4], [5, 0], [0, 5]]);
    let (same, right) = capture([[5, 0], [3, 4], [5, 0], [0, -5]]);
    assert_eq!(tape, same);
    assert_eq!(left[0], right[0]);
    assert_eq!([left[1], right[1]], [112, 752]);
    assert_eq!(predict(tape), [[left[0]; 2], [112, 752]]);
}

#[test]
fn uncalibrated_ranges_predict_pairs_but_a_sphere_point_cannot_relay_a_side() {
    let anchors = [
        mark([3, 0, 0], 1),
        mark([-3, 0, 0], 2),
        mark([0, 3, 0], 3),
        mark([0, 0, 3], 1),
    ];
    let packet = |x| anchors.map(|a| read(x, a));
    let middle = projection::<4, 5>(anchors.map(packet));
    // Radius-three inversion exchanges a cube corner at gain 3g
    // with three times that corner at gain g.
    let shell = mark([0, -3, 0], 2);
    assert_eq!(middle(packet(shell), packet(shell)), 0);
    let choices: [[_; 2]; 8] = std::array::from_fn(|i| {
        let p = std::array::from_fn(|j| if i & (1 << j) == 0 { -1 } else { 1 });
        let gain = i as i64 + 1;
        let pair = [mark(p, 3 * gain), mark(p.map(|x| 3 * x), gain)];
        assert_eq!(packet(pair[0]), packet(pair[1]));
        assert_eq!(read(pair[0], shell), read(pair[1], shell));
        pair
    });
    let packets = choices.map(|pair| packet(pair[0]));
    let h = packets.map(|x| packets.map(|y| middle(x, y)));
    // The product is integral here; neither factor need be rational.
    let diagonal = std::array::from_fn::<_, 8, _>(|i| h[i][i]);
    let gap = diagonal.map(|x| diagonal.map(|y| (x * y).isqrt()));
    for mask in 0_usize..256 {
        let x: [_; 8] = std::array::from_fn(|i| choices[i][(mask >> i) & 1]);
        for fault in 0..=8 {
            let mut paid = 0;
            let mut side = [false; 8];
            recover_sides(&mut side, |i, j| {
                paid += 1;
                let d = read(x[i], x[j]);
                let answer = if paid == fault { 2 * h[i][j] - d } else { d };
                answer > h[i][j]
            });
            for i in 0..8 {
                for j in 0..i {
                    let sign = if side[i] == side[j] { -1 } else { 1 };
                    let d = h[i][j] + sign * gap[i][j];
                    assert_eq!(d, read(x[i], x[j]));
                }
            }
        }
    }

    // Ten dots. One false ring edge and one false check look just like
    // inverting its second endpoint and lying on the other two incident
    // edges. Even the numeric answers agree through request seventeen.
    let mut dots = [mark([1, 0, 0], 9); 10];
    dots[9] = mark([-1, 0, 0], 9);
    for (dot, pair) in dots.iter_mut().zip(choices) {
        *dot = pair[0];
    }
    let v = dots.map(packet);
    let h = v.map(|x| v.map(|y| middle(x, y)));
    let mut prefix = [(0, 0, 0); 17];
    for inverted in [false, true] {
        dots[1] = choices[1][usize::from(inverted)];
        let mut paid = 0;
        let mut lies = 0;
        let side = two_bad_ranges(5, |i, j| {
            paid += 1;
            let d = read(dots[i], dots[j]);
            let lie = if inverted {
                paid <= 15 && paid != 1 && (i == 1 || j == 1)
            } else {
                paid == 1 || paid == 17
            };
            lies += usize::from(lie);
            let answer = if lie { 2 * h[i][j] - d } else { d };
            if let Some(report) = prefix.get_mut(paid - 1) {
                if inverted {
                    assert_eq!(*report, (i, j, answer));
                } else {
                    *report = (i, j, answer);
                }
            }
            answer > h[i][j]
        });
        assert_eq!((paid, lies), (18, 2));
        assert_eq!(side, if inverted { 2 } else { 0 });
    }
}

#[test]
fn integral_translations_preserve_all_four_glue_classes() {
    // Doubled E8 coordinates, with ordinary integral null coefficients.
    type Mark = (i64, [i64; 8], i64);
    let translate = |(a, v, b): Mark, t: [i64; 8]| {
        let dot = v.into_iter().zip(t).map(|(x, y)| (x + a * y) * y);
        let twice = dot.sum::<i64>();
        let shifted = || std::array::from_fn::<_, 8, _>(|i| v[i] + 2 * a * t[i]);
        (twice % 2 == 0).then(|| (a, shifted(), b + twice / 2))
    };
    let norm = |(a, v, b): Mark| v.map(|x| x * x).iter().sum::<i64>() - 8 * a * b;
    let t = [1, 1, 0, 0, 0, 0, 0, 0];
    for k in 0..4 {
        let start = (1, [k; 8], 0);
        let moved = translate(start, t).unwrap();
        assert_eq!(moved.2, k + 1);
        assert_eq!(norm(moved), norm(start));
        assert_eq!(translate(moved, t.map(|x| -x)), Some(start));
    }
    assert_eq!(translate((1, [0; 8], 0), [1, 0, 0, 0, 0, 0, 0, 0]), None);
}

#[test]
fn centering_reduces_the_worst_pair_fold_not_every_square() {
    let center = |x: SixRegister| SixRegister(x.0.map(|[a, b, c]| [a + c, b, c]));
    let ordinary = std::array::from_fn::<_, 6, _>(basis);
    let centered = ordinary.map(|x| SixRegister(x.0.map(|[a, b, c]| [a - c, b, c])));
    for (axes, expected) in [
        (ordinary, [6, 10, 8, 9, 15, 12]),
        (centered, [8, 6, 8, 12, 9, 12]),
    ] {
        let shifted = axes == centered;
        let mut widths = [0; 6];
        for x in axes {
            for y in axes {
                let z = product(x, y);
                let out = if shifted { center(z) } else { z };
                for (width, n) in widths.iter_mut().zip(out.0.into_iter().flatten()) {
                    *width += n.abs();
                }
            }
        }
        assert_eq!(widths, expected);
    }
    let x = SixRegister([[1; 3], [0; 3]]);
    assert_eq!(product(x, x).0[0], [3, 5, 4]);
    assert_eq!(center(product(x, x)).0[0], [7, 5, 4]);
}
