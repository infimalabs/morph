//! Small signed fixtures: the detector sees only the square of the oldest word.
use morph::experimental::cartan::determinant;
use morph::experimental::{
    joining::short_next,
    rank::{Certificate::*, certify},
};

fn tape<const N: usize>(mut seed: [i64; 3]) -> [i64; N] {
    std::array::from_fn(|_| {
        let word = seed[0];
        seed = short_next(seed).unwrap();
        word
    })
}

#[test]
fn squaring_keeps_both_cubics_and_raises_the_volume_to_the_fourth_power() {
    for (seed, volume) in [([1, 0, 0], -1_i64), ([3, 0, 2], -23), ([0; 3], 0)] {
        let s = tape::<11>(seed);
        let y = s.map(|v| v * v);
        if volume == 0 {
            assert_eq!(certify(&y, 0), Ok(Inconclusive { determinant: 0 }));
            continue;
        }
        assert_eq!(
            certify(&s[..5], 0),
            Ok(AtLeast {
                order: 3,
                determinant: volume,
            })
        );
        assert_eq!(
            certify(&y, 0),
            Ok(AtLeast {
                order: 6,
                determinant: 8 * volume.pow(4),
            })
        );
        // Apply the squared-root law first, then the reciprocal-root law.
        let mixed: [i64; 8] = std::array::from_fn(|i| y[i + 3] - 2 * y[i + 2] + y[i + 1] - y[i]);
        for w in mixed.windows(4) {
            assert_eq!(w[3] + w[2], w[0]);
        }
    }
}

#[test]
fn six_consecutive_squares_recover_the_outer_product_but_five_can_miss_a_sign() {
    let [x, y] = [[1, 0, 1], [1, 0, -1]].map(|seed| tape::<6>(seed).map(|v| v * v));
    assert_eq!(x[..5], y[..5]);
    assert_eq!((x[5], y[5]), (4, 0));
    for a in -2..=2 {
        for b in -2..=2 {
            for c in -2..=2 {
                let [aa, bb, cc, d, e, f] = tape::<6>([a, b, c]).map(|v| v * v);
                let ab = d - aa - bb;
                let bc = e - bb - cc;
                let ac = f - d - e + bb;
                assert_eq!([ab, bc, ac], [2 * a * b, 2 * b * c, 2 * a * c]);
            }
        }
    }
}

#[test]
fn central_bin_reduces_to_five_cuts_from_tick_fourteen() {
    let rows = meters::<17>();
    let [a, b, c] = rows[14];
    for &[x, y, z] in &rows[14..] {
        assert!(z > x && y > z && x + z > y);
    }
    let maxima = std::array::from_fn(|i| {
        let [u, v, w] = rows[i + 4];
        let (x, y) = (c * u - a * w, c * v - b * w);
        x.abs().max(y.abs()).max((x - y).abs()) + w.abs()
    });
    assert_eq!(maxima, [10, 8, 9, 10, 8, 6, 8, 9, 11, 12]);
    assert!(maxima.into_iter().all(|m| m <= c));
    // Integrate the three section areas with Simpson's rule (quadratic).
    let scale = 2 * a * (b - a);
    let area = |y: i64| 3 * scale - (b - c - y).pow(2) - (b - c + y).pow(2);
    assert_eq!(81 * (area(-1) + 4 * area(0) + area(1)), 37 * 3 * scale * c);

    let s = tape::<14>([-9, 0, 8]);
    assert!([0, 1, 2, 3, 13].into_iter().all(|i| s[i].abs() <= 9));
    assert_eq!(s[12], 11);
}

#[test]
fn central_bin_octagon_vertices_and_shift_in_the_plastic_field() {
    use morph::ring::Plastic;
    let zero = Plastic([0; 3]);
    let one = Plastic([1, 0, 0]);
    let rho = Plastic([0, 1, 0]);
    let inv = Plastic([-1, 0, 1]);
    let add = |x: Plastic, y: Plastic| Plastic(std::array::from_fn(|i| x.0[i] + y.0[i]));
    let neg = |x: Plastic| Plastic(x.0.map(|v| -v));
    let mul = |x: Plastic, y| x.checked_mul(y).unwrap();
    let q = add(rho, neg(inv));
    let h = add(one, neg(q));
    // One vertex from each antipodal pair, with its third and fourth readings.
    for [a, b, c, d] in [
        [one, neg(one), q, zero],
        [one, zero, neg(inv), one],
        [q, h, neg(one), one],
        [neg(h), one, neg(one), q],
    ] {
        assert_eq!(add(mul(inv, a), mul(rho, b)), neg(c));
        assert_eq!(add(a, b), d);
        assert_eq!(add(b, c), neg(add(mul(h, a), mul(add(rho, neg(one)), d))));
    }
}

const TICKS: [usize; 7] = [0, 1, 2, 5, 9, 11, 17];

fn scheduled() -> [[i64; 3]; 7] {
    let rows = meters::<18>();
    TICKS.map(|t| rows[t])
}

fn det([a, b, c]: [i64; 3], [d, e, f]: [i64; 3], [g, h, k]: [i64; 3]) -> i64 {
    a * (e * k - f * h) - b * (d * k - f * g) + c * (d * h - e * g)
}

#[test]
fn any_three_of_the_seven_scheduled_rows_span() {
    let rows = scheduled();
    for (i, &u) in rows.iter().enumerate() {
        for (j, &v) in rows.iter().enumerate().skip(i + 1) {
            for &w in &rows[j + 1..] {
                assert_ne!(det(u, v, w), 0, "{u:?} {v:?} {w:?}");
            }
        }
    }
}

#[test]
fn even_samples_span_with_and_without_an_outside_reference() {
    let rows = meters::<13>();
    let even: [_; 7] = std::array::from_fn(|i| rows[2 * i]);
    for (i, &a) in even.iter().enumerate() {
        for (j, &b) in even.iter().enumerate().skip(i + 1) {
            for (k, &c) in even.iter().enumerate().skip(j + 1) {
                assert_ne!(det(a, b, c), 0);
                for d in &even[k + 1..] {
                    // Eliminate the column of ones for the constant amplitude.
                    let diff = |r: [i64; 3]| std::array::from_fn(|n| r[n] - d[n]);
                    assert_ne!(det(diff(a), diff(b), diff(c)), 0);
                }
            }
        }
    }
}

#[test]
fn calibrating_the_reference_breaks_the_six_reading_ambiguity() {
    // Each pair ties up to, but not including, its last required reading.
    for (last, left, right) in [
        (4, ([-1, 2, -1], 0), ([-1, 0, -1], 0)),
        (5, ([1, 0, 0], 1), ([1, -2, 0], 1)),
        (6, ([-1, -2, 1], 3), ([1, -2, 3], 1)),
    ] {
        let [a, b] = [left, right].map(|(seed, h)| {
            let s = tape::<13>(seed);
            std::array::from_fn::<_, 7, _>(|i| (s[2 * i] + h).pow(2))
        });
        assert_eq!(a[..last], b[..last]);
        assert_ne!(a[last], b[last]);
    }

    // A known unit reference does not rescue seven consecutive ticks.
    let powers = tape::<8>([0, 0, -2]).map(|s| (s + 1).pow(2));
    assert_eq!(powers[..7], [1; 7]);
    assert_eq!(powers[7], 9);
}

#[test]
fn earliest_deadlines_for_one_wrong_square() {
    let rows = meters::<13>();
    // A bit per tick. Include every plane spanned by two meter rows,
    // even when one or both of its defining rows go unread.
    let mut planes = [0_u16; 13 * 12 / 2];
    let mut n = 0;
    for (i, &u) in rows.iter().enumerate() {
        for &v in &rows[..i] {
            for (j, &w) in rows.iter().enumerate() {
                if det(u, v, w) == 0 {
                    planes[n] |= 1 << j;
                }
            }
            assert_ne!(planes[n], (1 << rows.len()) - 1, "parallel meter rows");
            n += 1;
        }
    }
    let corrects = |mask: u16| {
        planes.iter().enumerate().all(|(i, &a)| {
            planes[..=i]
                .iter()
                .all(|&b| (mask & !(a | b)).count_ones() >= 3)
        })
    };
    for (last, schedule, count) in [
        (12, 0b1_0101_0101_0101_u16, 4),
        (10, 0b100_0111_1111, 2),
        (9, 0b11_0111_1111, 2),
    ] {
        assert!(corrects(schedule));
        let mut winners = 0;
        for mask in 0_u16..1 << (last + 1) {
            if mask.count_ones() == schedule.count_ones() && corrects(mask) {
                assert_ne!(mask & (1 << last), 0);
                winners += 1;
            }
        }
        assert_eq!(winners, count);
    }

    let [a, b] = [[1, -1, 0], [-1, -1, 2]].map(|v| tape::<9>(v).map(|x| x * x));
    assert_eq!(a[2..4], [0, 0]);
    assert_eq!(b[2..4], [4, 4]);
    assert_eq!(a[..2], b[..2]);
    assert_eq!(a[4..], b[4..]);
}

#[test]
fn every_three_on_the_fourteen_tick_grid_have_the_predicted_power_of_two() {
    let rows = meters::<100>();
    for i in 0..6 {
        for j in i + 1..7 {
            for k in j + 1..8 {
                let gaps: usize = (j - i) * (k - i) * (k - j);
                let [d, shifted] = [0, 1].map(|t| {
                    let mut m = [i, j, k].map(|n| rows[t + 14 * n].map(i128::from));
                    morph::determinant_in_place(&mut m.each_mut().map(|r| &mut r[..])).unwrap()
                });
                assert_eq!(d, shifted);
                assert_eq!(d.trailing_zeros(), 5 + gaps.trailing_zeros());
            }
        }
    }
}

// Bounded integer replay. Discard a suspect row, take the first three
// survivors and try their signs up to global reversal. Cramer's rule
// keeps the denominator until an integral candidate has been found.
fn recover(rows: &[[i64; 3]; 7], read: [Option<i64>; 7]) -> Option<[i64; 3]> {
    // When the erasures are known, require every remaining measurement.
    let suspects = match read.iter().position(Option::is_none) {
        Some(i) => i..=i,
        None => 0..=6,
    };
    for skip in suspects {
        let mut kept = (0..7).filter(|&i| i != skip && read[i].is_some());
        let ids: [usize; 3] = std::array::from_fn(|_| kept.next().unwrap());
        let [a, b, c] = std::array::from_fn(|j| ids.map(|i| rows[i][j]));
        let d = det(a, b, c);
        let values = ids.map(|i| read[i].unwrap());
        let roots = values.map(|v| v.max(0).isqrt());
        if roots.map(|x| x * x) != values {
            continue;
        }
        let [x, y, z] = roots;
        for rhs in [[x, y, z], [x, -y, z], [x, y, -z], [x, -y, -z]] {
            let n = [det(rhs, b, c), det(a, rhs, c), det(a, b, rhs)];
            if n.iter().any(|v| v % d != 0) {
                continue;
            }
            let seed = n.map(|v| v / d);
            if (0..7).all(|i| i == skip || read[i].is_none_or(|v| v == dot(rows[i], seed).pow(2))) {
                return Some(seed);
            }
        }
    }
    None
}

#[test]
fn seven_squares_correct_one_substitution_or_two_erasures() {
    let rows = scheduled();
    let seed = [1, -1, 0];
    let words = tape::<18>(seed);
    let clean = TICKS.map(|t| Some(words[t].pow(2)));
    let check = |received| {
        let found = recover(&rows, received).unwrap();
        assert!(found == seed || found == seed.map(|x| -x));
    };
    for i in 0..7 {
        let mut received = clean;
        for wrong in [49, 2, -1] {
            received[i] = Some(wrong);
            check(received);
        }
        for j in i + 1..7 {
            let mut erased = clean;
            erased[i] = None;
            erased[j] = None;
            check(erased);
        }
    }
    let [a, b] = [[1, -1, 1], [1, -1, -1]].map(|v| rows.map(|r| dot(r, v).pow(2)));
    let mixed = [1, 1, 1, 1, 1, 64];
    for code in [a, b] {
        assert_eq!(mixed.iter().zip(code).filter(|(x, y)| **x != *y).count(), 1);
    }
}

#[test]
fn the_squared_clock_needs_its_whole_dual_to_keep_a_pairing() {
    // Six consecutive squares, followed by the prediction from the product law.
    let step = |[a, b, c, d, e, f]: [i64; 6]| [b, c, d, e, f, -a + b - c + d + e + f];
    let dual = |[a, b, c, d, e, f]: [i64; 6]| [b + a, c - a, d + a, e + a, f + a, -a];
    let y = tape::<11>([1, -2, 3]).map(|v| v * v);
    for w in y.windows(7) {
        assert_eq!(step(w[..6].try_into().unwrap()), w[1..]);
    }
    let law = [1, -1, 1, -1, -1, -1, 1];
    let mut reversed = law;
    reversed.reverse();
    assert_eq!(super::exact::polynomial_gcd(&law, &reversed), [1]);
    let basis = |i: usize| std::array::from_fn(|j| i64::from(i == j));
    for i in 0..6 {
        for j in 0..6 {
            let pairs = step(basis(i)).into_iter().zip(dual(basis(j)));
            assert_eq!(pairs.map(|(x, y)| x * y).sum::<i64>(), i64::from(i == j));
        }
    }
}

// Rows of the signed meter, in the order used before squaring.
fn meters<const N: usize>() -> [[i64; 3]; N] {
    let [x, y, z] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(tape::<N>);
    std::array::from_fn(|i| [x[i], y[i], z[i]])
}

fn dot(a: [i64; 3], b: [i64; 3]) -> i64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

#[test]
fn hiding_one_axis_releases_the_radial_reading() {
    let rows = meters::<6>();
    for d in [3_i64, 4, 5, 6, 7, 24] {
        // Covariance times d²(d+2)/2.
        let mut scaled = vec![vec![0; 6]; 6];
        for (i, u) in rows.into_iter().enumerate() {
            for (j, v) in rows.into_iter().enumerate() {
                scaled[i][j] = d * dot(u, v).pow(2) - dot(u, u) * dot(v, v);
            }
        }
        assert_eq!(determinant(&scaled), Some(8 * (d - 3) * d.pow(5)));
        let radial: i64 = scaled[..3]
            .iter()
            .map(|row| row[..3].iter().sum::<i64>())
            .sum();
        assert_eq!(radial, 3 * (d - 3));
        if d == 3 {
            assert!(scaled.iter().all(|row| row[..3].iter().sum::<i64>() == 0));
            scaled.remove(2);
            for row in &mut scaled {
                row.remove(2);
            }
            assert_ne!(determinant(&scaled).unwrap(), 0);
        }
    }
}

#[test]
fn the_leech_shell_matches_the_six_meters_but_not_the_sixth_radial_moment() {
    let rows = meters::<6>();
    let mut sums = [0_i64; 6];
    let mut products = [[0_i64; 6]; 6];
    let mut moments = [0_i128; 7];
    for x in morph::experimental::leech::shortest_golay_coordinates() {
        let v = [x[0], x[1], x[2]].map(i64::from);
        let y = rows.map(|r| dot(r, v).pow(2));
        for i in 0..6 {
            sums[i] += y[i];
            for j in 0..=i {
                products[i][j] += y[i] * y[j];
            }
        }
        let radius = i128::from(y[0] + y[1] + y[2]);
        let mut power = 1;
        for moment in &mut moments {
            *moment += power;
            power *= radius;
        }
    }
    // The integer coordinates have squared length 32 before normalization.
    let count = 196_560;
    assert_eq!(moments[0], i128::from(count));
    for (i, u) in rows.into_iter().enumerate() {
        assert_eq!(24 * sums[i], count * 32 * dot(u, u));
        for (j, &v) in rows[..=i].iter().enumerate() {
            let fourth = dot(u, u) * dot(v, v) + 2 * dot(u, v).pow(2);
            assert_eq!(24 * 26 * products[i][j], count * 32 * 32 * fourth);
        }
    }
    for j in 0..6 {
        let twice = 2 * j as i128;
        let matches = moments[j + 1] * (24 + twice) == moments[j] * 32 * (3 + twice);
        assert_eq!(matches, j < 5);
    }
}
