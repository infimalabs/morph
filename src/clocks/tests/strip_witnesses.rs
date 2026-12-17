/// A whole number's turn read in whole numbers: the coefficients'
/// binary64 digits on one grid, summed exactly, the whole turns dropped
/// and what is left cut to 53 places.
fn exact_turn<const N: usize>(form: [f64; N], whole: [i64; N]) -> f64 {
    let parts = form.map(|x| {
        let bits = x.to_bits();
        let exponent = (bits >> 52 & 0x7ff) as i32;
        let digits = ((bits & ((1 << 52) - 1)) | u64::from(exponent != 0) << 52) as i128;
        (
            if x < 0.0 { -digits } else { digits },
            exponent.max(1) - 1075,
        )
    });
    let parts = parts.iter().zip(whole).filter(|(part, _)| part.0 != 0);
    let grid = parts.clone().map(|(part, _)| part.1).min().unwrap_or(0);
    let sum: i128 = parts
        .map(|(&(digits, exponent), a)| {
            let on_grid = digits.checked_mul(1 << (exponent - grid)).unwrap();
            on_grid.checked_mul(a.into()).unwrap()
        })
        .sum();
    let places = u32::try_from(-grid).unwrap();
    let part = sum.rem_euclid(1 << places);
    let cut = if places < 53 {
        part << (53 - places)
    } else {
        part >> (places - 53)
    };
    cut as f64 / (1_u64 << 53) as f64
}

/// Whether a dealt turn is the binary64 forms' own but for their
/// rounding, which steps taken from a law do not share: a rest is
/// within half its last place and its square within that rest's whole
/// last place more, each as often as its coefficient is large; a step
/// is within `2⁻⁶⁴` of its law's; and the share has its own last place.
fn near_turn(form: [f64; 2], pair: Pair, share: f64) -> bool {
    const LAST: f64 = f64::EPSILON;
    let gap = (share - exact_turn(form, pair)).abs();
    let step = 2_f64.powi(-64);
    let sizes = pair.map(|c| c.abs() as f64);
    let slack = sizes[0] * form[0].abs().mul_add(LAST, step)
        + sizes[1] * (3.0 * form[1].abs()).mul_add(LAST, step)
        + 2.0 * LAST;
    gap.min(1.0 - gap) <= slack
}

#[test]
fn a_turn_is_its_reading_modulo_one_in_whole_numbers() {
    assert_eq!([3.0, 1e300, 2_f64.powi(-65), 0.0].map(around), [0; 4]);
    assert_eq!(around(0.5), 1 << 63);
    assert_eq!(around(-0.25), 3 << 62);
    assert_eq!(around(2_f64.powi(-64)), 1);
    // Past 64 places a number is cut toward zero, whatever its sign.
    assert_eq!(around(-1.5 * 2_f64.powi(-64)), u64::MAX);
    assert_eq!(around(1.0 + 2_f64.powi(-52)), 1 << 12);
    let [turn, ..] = forms();
    let steps = turn.map(around);
    for i in -300..=300 {
        for j in -300..=300 {
            assert_eq!(turn_share(steps, [i, j]), exact_turn(turn, [i, j]));
        }
    }
    // Far out, where a binary64 sum has no places left to give.
    let far = [(1 << 60) + 1, 3 - (1 << 61)];
    assert_eq!(turn_share(steps, far), exact_turn(turn, far));
}

#[test]
fn counted_clock_keeps_the_last_rank_inside_the_unit_interval() {
    for count in [1 << 53, u64::MAX] {
        let mut walk = cover::crystal(count);
        // Only the rank determines the order coordinate; skip the prefix.
        walk.dealt = count - 1;
        assert_eq!(walk.next().unwrap()[2], 1.0_f64.next_down());
        assert_eq!(walk.next(), None);
    }
}

#[test]
fn the_readings_are_the_laws_rests_and_one_pair_takes_room_seven() {
    let [turn, reach, climb] = forms();
    for t in [turn[0], reach[0] + turn[0], climb[0] + turn[0]] {
        assert!((((t + 1.0) * t - 2.0) * t - 1.0).abs() < 1e-14, "{t}");
    }
    let room = reach[0] * climb[1] - reach[1] * climb[0];
    assert!((room.abs() - 7.0).abs() < 1e-12);
}

#[test]
fn the_walk_deals_the_strips_pairs_in_order_of_climb() {
    let [_, reach, climb] = forms();
    for count in [1_u64, 2, 3, 7, 50, 333, 4_181] {
        let mut clocks = cover::crystal(count);
        let width = clocks.width;
        let walked: Vec<Pair> = (0..count).map(|_| clocks.advance().0).collect();
        assert_eq!(clocks.next(), None);
        // Every pair that climbs and fits the strip, sorted by climb.
        let bound = (2.0 * width) as i64 + 4;
        let mut fitting: Vec<(f64, Pair)> = (-bound..=bound)
            .flat_map(|i| (-bound..=bound).map(move |j| [i, j]))
            .filter(|&pair| (0.0..width).contains(&(read(reach, pair) + 0.5)))
            .map(|pair| (read(climb, pair), pair))
            .filter(|&(climbed, _)| climbed >= 0.0)
            .collect();
        fitting.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sorted = fitting.iter().take(walked.len()).map(|(_, pair)| pair);
        assert!(walked.iter().eq(sorted), "count {count}");
    }
    assert_eq!(cover::crystal(0).next(), None);
    assert_eq!(cover::crystal(5).size_hint(), (5, Some(5)));
}

#[test]
fn window_three_keeps_every_address_and_only_rescales_its_readings() {
    use std::collections::BTreeMap;
    let [turn, reach, climb] = forms();
    let mut previous = BTreeMap::new();
    for size in [0, 1, 2, 3, 7, 50, 333, 1000, 1001, 4181, 16384] {
        let width = (7.0 * size as f64).sqrt();
        // Inverting the two linear forms (determinant 7, coefficients
        // smaller than 4) puts every selected coordinate inside ±2W+2.
        let limit = (2.0 * width).ceil() as i64 + 2;
        let mut expected: Vec<_> = (-limit..=limit)
            .flat_map(|i| (-limit..=limit).map(move |j| [i, j]))
            .filter(|&p| {
                (0.0..width).contains(&(read(reach, p) + 0.5))
                    && (0.0..width).contains(&read(climb, p))
            })
            .collect();
        expected.sort_by(|&a, &b| read(climb, a).total_cmp(&read(climb, b)));
        let got: Vec<_> = super::window_three(size).collect();
        assert!(expected.iter().copied().eq(got.iter().map(|x| x.0)));
        let mut current = BTreeMap::new();
        for (p, [phase, h, d]) in got {
            assert!(near_turn(turn, p, phase));
            let numerators = [h * width, d * width];
            for (actual, want) in numerators
                .into_iter()
                .zip([read(reach, p) + 0.5, read(climb, p)])
            {
                assert!((actual - want).abs() < 1e-11);
            }
            current.insert(p, (phase.to_bits(), numerators));
        }
        for (p, (phase, old)) in previous {
            let (new_phase, new) = current[&p];
            assert_eq!(phase, new_phase);
            assert!(
                new.into_iter()
                    .zip(old)
                    .all(|(a, b): (f64, f64)| (a - b).abs() < 1e-11)
            );
        }
        previous = current;
    }
    let mut range = (i64::MAX, i64::MIN);
    for n in (1000..1200).chain(16384..16400) {
        let error = super::window_three(n).count() as i64 - n as i64;
        range = (range.0.min(error), range.1.max(error));
    }
    assert_eq!(range, (0, 4));
}

#[test]
fn two_dots_close_in_two_readings_are_far_in_the_third() {
    let [turn, reach, climb] = forms();
    let mut clocks = cover::crystal(1_000);
    let pairs: Vec<Pair> = (0..1_000).map(|_| clocks.advance().0).collect();
    let mut least = f64::INFINITY;
    for (n, &a) in pairs.iter().enumerate() {
        for &b in &pairs[..n] {
            let between = [a[0] - b[0], a[1] - b[1]];
            let u = read(turn, between);
            let u = u - u.round();
            let product = u * (read(reach, between) + u) * (read(climb, between) + u);
            least = least.min(product.abs());
        }
    }
    // A unit of the law attains the floor.
    assert!((least - 1.0).abs() < 1e-9, "{least}");
}

/// The unit ball read by a turn of longitude, an equal-area height and
/// an equal-volume radius.
fn ball([turn, height, volume]: [f64; 3]) -> [f64; 3] {
    let (z, radius) = (2.0 * height - 1.0, volume.cbrt());
    let (sin, cos) = (TAU * turn).sin_cos();
    let ring = radius * (1.0 - z * z).max(0.0).sqrt();
    [ring * cos, ring * sin, radius * z]
}

/// In ideal spacings `∛(4π/3n)`: the closest pair, the closest pair
/// among dots three spacings clear of the axis and the centre, and the
/// nearest-neighbour distance that one dot in twenty falls below.
fn spread(points: &[[f64; 3]]) -> [f64; 3] {
    let spacing = (2.0 * TAU / 3.0 / points.len() as f64).cbrt();
    let near = Near::new(points, 1.5 * spacing);
    near.pair_distances(spacing, |p| p[0].hypot(p[1]) > 3.0 * spacing)
}

#[test]
fn in_the_ball_two_clocks_hold_off_the_axis_and_centre_where_one_does_not() {
    for count in [4_181_u64, 131_072] {
        let two: Vec<_> = cover::crystal(count).map(ball).collect();
        let one: Vec<_> = (0..count)
            .map(|dot| ball(cover::plastic(dot, count)))
            .collect();
        let (two, one) = (spread(&two), spread(&one));
        std::println!("{count} dots: two clocks {two:.3?}, cover::plastic {one:.3?}");
        let expected = if count == 4_181 { 902.0 } else { 889.0 };
        assert_eq!((1000.0 * two[1]).round(), expected);
        // Clear of the axis and the centre, and for nineteen dots in
        // twenty, two clocks hold where one does not.
        assert!(two[1] > 0.88 && one[1] < 0.70, "{two:?} {one:?}");
        assert!(two[2] > 0.90 && one[2] < 0.75, "{two:?} {one:?}");
        // The axis and the centre cost two clocks the worst pair.
        assert!(
            two[0] > 0.41 && two[0] < one[0] && one[0] > 0.53,
            "{two:?} {one:?}"
        );
    }
}

/// The indexed ball in binary64 (not the Lab's rounded vertices).
/// `cargo test --release --lib plastic_pairs_at_large_counts -- --ignored --nocapture`
#[test]
#[ignore = "prices the closest pair on million-dot ball deals"]
fn plastic_pairs_at_large_counts() {
    for count in [262_144, 1_048_576, 4_194_304, 8_388_608] {
        let dots: Vec<_> = (0..count).map(|i| ball(cover::plastic(i, count))).collect();
        let spacing = (2.0 * TAU / (3.0 * count as f64)).cbrt();
        let near = Near::new(&dots, 1.25 * spacing);
        let mut least = f64::INFINITY;
        let mut ends = Vec::new();
        for (i, p) in dots.iter().enumerate() {
            let distance = near.nearest(p, i);
            if distance < least {
                least = distance;
                ends.clear();
            }
            if distance == least {
                ends.push(i);
            }
        }
        // A nearest-neighbour query can choose either partner in a tie.
        // Every attaining pair has *both* ends in this shortlist.
        for (at, &j) in ends.iter().enumerate() {
            for &i in &ends[..at] {
                let gap = (0..3)
                    .map(|k| (dots[i][k] - dots[j][k]).powi(2))
                    .sum::<f64>();
                if gap.sqrt() != least {
                    continue;
                }
                let heights = [i, j].map(|k| 2.0 * cover::plastic(k as u64, count)[1] - 1.0);
                std::println!(
                    "{count}: {:.8} spacings, ({i}, {j}), difference {}, heights {heights:.8?}",
                    least / spacing,
                    j - i
                );
            }
        }
        if count == 262_144 {
            assert_eq!(ends, [1439, 1618]);
            assert_eq!((least / spacing * 10_000.0).round(), 5323.0);
        }
    }
}

// Reference chart for D=3, using the axial coordinate and the azimuth
// along the four sides of the transverse square. No production sampler.
#[cfg(feature = "experimental")]
fn ball_from_cube([x, y, z]: [f64; 3]) -> [f64; 3] {
    let side = y.abs().max(z.abs());
    let radius = side.max(x.abs());
    if side == 0.0 {
        return [x, 0.0, 0.0];
    }
    let axial = if side >= x.abs() {
        2.0 * x / 3.0
    } else {
        x * (1.0 - (side / x).powi(2) / 3.0)
    };
    let octant = if y.abs() >= z.abs() {
        if y > 0.0 { z / y } else { 4.0 + z / y }
    } else if z > 0.0 {
        2.0 - y / z
    } else {
        6.0 - y / z
    };
    let ring = ((radius - axial.abs()) * (radius + axial.abs())).sqrt();
    let (s, c) = (octant * (TAU / 8.0)).sin_cos();
    [axial, ring * c, ring * s]
}

/// Compare each persistent address to an independent finite-grid reading.
#[cfg(feature = "experimental")]
#[test]
fn a_cover_is_one_lattice_through_an_opening_window_or_says_why_not() {
    use crate::experimental::{concentric, layered};
    use std::collections::HashSet;
    let counts = [1_000_u64, 1_001, 1_024, 4_181, 16_384];

    const GOLD: u64 = 0x9e37_79b9_7f4a_7c15;
    const PLASTIC: [u64; 2] = [0xc13f_a9a9_02a6_328f, 0x91e1_0da5_c79e_7b1d];
    // Odd word steps of the shell-free ball. The lower binary64 bracket
    // for x³(1+x)=1 is 0x1.a36a9465a325dp-1; round each successive
    // binary64 power times 2⁶⁴ down and set the low bit.
    const BALL: [u64; 3] = [
        0xd1b5_4a32_d192_e801,
        0xabc9_8388_fb8f_a001,
        0x8cb9_2ba7_2f3d_8001,
    ];
    let share = |i: u64, step: u64, phase: u64| {
        let word = (u128::from(i) * u128::from(step) + u128::from(phase)) as u64;
        (word >> 11) as f64 / (1_u64 << 53) as f64
    };
    let compare = |i, n| {
        let order = ((i as f64 + 0.5) / n as f64).min(1.0_f64.next_down());
        assert_eq!(cover::golden(i, n), [share(i, GOLD, 0), order]);
        let [p, q] = PLASTIC.map(|step| share(i, step, 0));
        assert_eq!(cover::plastic(i, n), [p, q, order]);
        let cube = core::array::from_fn(|j| {
            let phase = GOLD.wrapping_mul(1 + j as u64);
            2.0 * share(i, BALL[j], phase) - 1.0
        });
        let actual = concentric::cover_concentric::<3>(i, n).unwrap();
        for (a, b) in actual.into_iter().zip(ball_from_cube(cube)) {
            assert!((a - b).abs() < 1e-12, "address {i}, count {n}: {a} != {b}");
        }
    };
    for n in counts {
        for i in (0..n).step_by(7) {
            compare(i, n);
        }
    }
    compare(u64::MAX - 1, u64::MAX);

    // Two clocks: the label is the pair. Its reach is read from the pair
    // alone; the window is the strip and the first `count` by climb.
    let [_, reach, climb] = forms();
    let pairs = |n: u64| -> Vec<Pair> {
        let mut walk = cover::crystal(n);
        (0..n).map(|_| walk.advance().0).collect()
    };
    let (mut dropped, mut steps, mut worst, mut deepest) = (0, 0, 0.0_f64, 0);
    for n in (1_000..1_200).chain(16_384..16_400) {
        let (now, next) = (pairs(n), pairs(n + 1));
        let kept: HashSet<Pair> = next.iter().copied().collect();
        let width = (7.0 * n as f64).sqrt();
        for (rank, &p) in now.iter().enumerate() {
            assert!(read(reach, p) + 0.5 >= 0.0 && read(reach, p) + 0.5 < width);
            // The chart's order is a rank; the reading it stands for is
            // the climb over the strip's width. Their gap, in dots.
            let gap = (rank as f64 + 0.5) - read(climb, p) / width * n as f64;
            worst = worst.max(gap.abs());
            if !kept.contains(&p) {
                dropped += 1;
                deepest = deepest.max(n as usize - rank);
            }
        }
        steps += 1;
    }
    std::println!(
        "two clocks: {dropped} pairs dropped over {steps} steps, none deeper than \
         {deepest} from the top; rank off climb by {worst:.2} dots"
    );
    // The count cuts the top of the climb where a reading would not, so
    // a pair can leave, but only from the last few places.
    assert!(dropped > 0 && deepest <= 4 && worst < 16.0);
    // A pair kept from one count to the next keeps its turn to the bit,
    // and its height only rescales with the strip.
    let wide = |n: u64| (7.0 * n as f64).sqrt();
    for n in [1_000_u64, 4_181] {
        let laid = |n: u64| pairs(n).into_iter().zip(cover::crystal(n));
        let next: std::collections::HashMap<Pair, [f64; 3]> = laid(n + 1).collect();
        for (pair, [turn, height, _]) in laid(n) {
            if let Some(&[t, h, _]) = next.get(&pair) {
                assert_eq!(turn.to_bits(), t.to_bits());
                assert!((height * wide(n) - h * wide(n + 1)).abs() < 1e-9);
            }
        }
    }

    // Layered: the same golden label and turn, but the chart that reads
    // the order re-forms with the count, so dots jump.
    let disk = |[turn, share]: [f64; 2]| {
        let (s, c) = (TAU * turn).sin_cos();
        [share.sqrt() * c, share.sqrt() * s, 0.0]
    };
    let apart =
        |a: [f64; 3], b: [f64; 3]| (0..3).map(|j| (a[j] - b[j]).powi(2)).sum::<f64>().sqrt();
    let (mut least, mut slide) = ([f64::INFINITY; 2], 0.0_f64);
    for (k, range) in [1_000..1_100_u64, 8_000..8_030].into_iter().enumerate() {
        for n in range {
            let mut jump = 0.0_f64;
            for i in 0..n {
                let a = layered::cover_ball::<3>(i, n).unwrap();
                let b = layered::cover_ball::<3>(i, n + 1).unwrap();
                jump = jump.max(apart(a, b));
                let a = disk(cover::golden(i, n));
                let b = disk(cover::golden(i, n + 1));
                slide = slide.max(apart(a, b) * n as f64);
            }
            least[k] = least[k].min(jump * n as f64);
        }
    }
    std::println!(
        "layered: at every step some dot jumps {least:.1?}/count; \
         the golden disk slides at most {slide:.3}/count"
    );
    // If only order varies and the chart is 20-Lipschitz in that share,
    // then the displacement is at most 20/(n+1). A threshold need not obey it.
    assert!(slide <= 0.5 + 1e-9 && least[0] > 20.0 && least[1] > 20.0);
}

/// The rests of `x⁴ − x³ − 3x² + x + 1`, largest first: the least law of
/// four real rests, which holds golden's law inside it.
fn golden_four() -> [f64; 4] {
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    let pair = |b: f64| [1.0, -1.0].map(|sign| (b + sign * (b * b + 4.0).sqrt()) / 2.0);
    let ([a, c], [b, d]) = (pair(phi), pair(-1.0 / phi));
    [a, b, c, d]
}

#[test]
fn two_rests_give_the_golden_disk_mirrored_and_three_the_strip() {
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    for count in [1_u64, 2, 3, 7, 64, 4_096] {
        let ours: Vec<_> = cover::rests([phi, -1.0 / phi], count).unwrap().collect();
        assert_eq!(ours.len() as u64, count);
        for (dot, [around, order]) in ours.into_iter().enumerate() {
            let [golden, slot] = cover::golden(dot as u64, count);
            let mirrored = (1.0 - golden).rem_euclid(1.0);
            assert!((around - mirrored).abs() <= 1e-9, "{dot}: {around}");
            assert_eq!(order, slot);
        }
    }
    // At the heptagon's rests the walk deals the crystal's dots in the
    // crystal's order with the crystal's shares, bit for bit: one
    // reading of the turn and one of the height serve both.
    let bits = |dot: [f64; 3]| dot.map(f64::to_bits);
    for count in [1_u64, 2, 3, 7, 64, 1_000, 1_024, 4_096, 99_991, 1 << 20] {
        let ours = cover::rests(HEPTAGON, count).unwrap().map(bits);
        assert!(ours.eq(cover::crystal(count).map(bits)), "{count}");
    }
}

/// The heptagon's discriminant is 49, golden's 5, and the two quartics'
/// 1957 and 725. The crystal's forms give its room exactly.
#[test]
fn a_whole_law_s_room_is_the_root_of_its_discriminant_rounded_once() {
    assert_eq!(super::room(forms()), 7.0);
    assert_eq!(super::rests_room(HEPTAGON), 7.0);
    let phi = (1.0 + 5_f64.sqrt()) / 2.0;
    assert_eq!(super::rests_room([phi, -1.0 / phi]), 5_f64.sqrt());
    assert_eq!(super::rests_room(four_rests()), 1957_f64.sqrt());
    assert_eq!(super::rests_room(golden_four()), 725_f64.sqrt());
    // Numbers that are no whole law's rests keep their own product.
    assert_eq!(super::rests_room([0.3, 1.7]), 1.7 - 0.3);
    assert_eq!(super::rests_room([1.0, 1.0]), 0.0);
}

#[test]
fn four_rests_are_the_laws_and_their_whole_numbers_multiply_to_whole_numbers() {
    let rests = four_rests();
    assert!(rests.windows(2).all(|pair| pair[0] > pair[1]));
    for t in rests {
        assert!((((t * t - 4.0) * t - 1.0) * t + 1.0).abs() <= 1e-13, "{t}");
    }
    for t in golden_four() {
        assert!(((((t - 1.0) * t - 3.0) * t + 1.0) * t + 1.0).abs() <= 1e-13);
    }
    // One whole number takes the root of the discriminant.
    let room = |rests: [f64; 4]| {
        let pairs = (0..4).flat_map(|a| (0..a).map(move |b| (a, b)));
        pairs
            .map(|(a, b)| (rests[a] - rests[b]).powi(2))
            .product::<f64>()
    };
    assert!((room(rests) - 1957.0).abs() <= 1e-9, "{}", room(rests));
    assert!((room(golden_four()) - 725.0).abs() <= 1e-9);
    // Under every squeeze two whole numbers stay this many ideal
    // spacings apart.
    let floor = |room: f64| 2.0 / room.powf(0.125);
    assert!((floor(1957.0) - 0.775).abs() <= 5e-4);
    assert!((floor(725.0) - 0.878).abs() <= 5e-4);
    // A law of two rests inside pairs the four rests so that the two
    // products sum to a whole number. The least law has one such
    // pairing, golden's. This law has none: the three sums are the
    // rests of `y³ + 4y² − 4y − 17`, which has no whole one.
    let sums = |t: [f64; 4]| {
        [
            t[0] * t[1] + t[2] * t[3],
            t[0] * t[2] + t[1] * t[3],
            t[0] * t[3] + t[1] * t[2],
        ]
    };
    let whole = |y: &f64| (y - y.round()).abs() <= 1e-9;
    for y in sums(rests) {
        assert!((((y + 4.0) * y - 4.0) * y - 17.0).abs() <= 1e-9, "{y}");
        assert!((y - y.round()).abs() >= 0.03, "{y}");
    }
    assert_eq!(sums(golden_four()).iter().filter(|y| whole(y)).count(), 1);
    // Two dots differ by a whole number, whose four readings multiply to
    // a whole number that is not zero; a unit attains one.
    let dots: Vec<[i64; 4]> = window_rests(rests, 600).unwrap().map(|dot| dot.0).collect();
    let mut least = f64::INFINITY;
    for (n, a) in dots.iter().enumerate() {
        for b in &dots[..n] {
            let read = |t: f64| {
                (0..4)
                    .rev()
                    .fold(0.0, |sum, k| sum * t + (a[k] - b[k]) as f64)
            };
            let product: f64 = rests.into_iter().map(read).product();
            assert!((product - product.round()).abs() <= 1e-6, "{a:?} {b:?}");
            least = least.min(product.abs());
        }
    }
    assert!((least - 1.0).abs() <= 1e-9, "{least}");
}

#[test]
fn rests_deal_exact_counts_in_range_or_refuse() {
    for count in [0_u64, 1, 2, 3, 10, 1_000] {
        let dots: Vec<_> = cover_four_rests(count).unwrap().collect();
        assert_eq!(dots.len() as u64, count);
        assert!(dots.iter().flatten().all(|s| (0.0..1.0).contains(s)));
        if let Some(first) = dots.first() {
            // The first dot is zero, half a unit into each window.
            let half = 0.5 / (1957_f64.sqrt() * count as f64).cbrt();
            let want = [0.0, half, half, 0.5 / count as f64];
            assert!(first.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1e-12));
        }
    }
    let mut large = cover_four_rests(u64::MAX).unwrap();
    // At this count the last rank's midpoint rounds up to one.
    large.dealt = u64::MAX - 1;
    assert_eq!(large.next().unwrap()[3], 1.0_f64.next_down());
    assert!(large.next().is_none());
    assert!(cover::rests([1.5], 10).is_none());
    assert!(cover::rests([1.0, 1.0], 10).is_none());
    assert!(cover::rests([1.0, f64::NAN], 10).is_none());
    assert!(cover::rests([f64::INFINITY, 0.0], 10).is_none());
    // At the extremes of scale and spread a law is refused or dealt in
    // full, never dealt wrong.
    let sound = |dots: Option<Rests<3>>| {
        dots.is_none_or(|dots| {
            let dots: Vec<_> = dots.collect();
            dots.len() == 10 && dots.iter().flatten().all(|s| (0.0..=1.0).contains(s))
        })
    };
    for scale in [1e-300, 1e-150, 1e-8, 1.0, 1e8, 1e150, 1e200, f64::MAX] {
        assert!(sound(cover::rests([scale, 0.0, -scale], 10)), "{scale}");
        assert!(sound(cover::rests([scale, 1.0, -1.0], 10)), "{scale}");
        assert!(sound(cover::rests([1.0, 1.0 - scale, -1.0], 10)), "{scale}");
    }
}

/// The whole numbers a search of the window finds, sorted by climb,
/// every reading taken in binary64: what the walk must deal. The
/// constant is left at zero.
fn searched<const D: usize>(rests: [f64; D], count: usize) -> Vec<[i64; D]> {
    let mut room = 1.0;
    for (a, t) in rests.iter().enumerate() {
        for s in &rests[..a] {
            room *= (t - s).abs();
        }
    }
    let width = (room * count as f64).powf(1.0 / (D - 1) as f64);
    let read = |whole: &[i64; D], r: usize| {
        let at = |t: f64| whole.iter().rev().fold(0.0, |sum, &a| sum * t + a as f64);
        at(rests[r]) - at(rests[0])
    };
    // Coefficients this far from zero hold every whole number of the
    // window down to the depth searched.
    let span = (2.0 * width) as i64 + 4;
    let mut depth = 1.25 * width;
    loop {
        let mut found: Vec<(f64, [i64; D])> = Vec::new();
        let mut whole = [-span; D];
        whole[0] = 0;
        'cells: loop {
            let fits = |r: usize| (-0.5..width - 0.5).contains(&read(&whole, r));
            let climb = read(&whole, D - 1);
            if (1..D - 1).all(fits) && (0.0..depth).contains(&climb) {
                found.push((climb, whole));
            }
            let mut k = 1;
            loop {
                if k >= D {
                    break 'cells;
                }
                if whole[k] < span {
                    whole[k] += 1;
                    break;
                }
                whole[k] = -span;
                k += 1;
            }
        }
        if found.len() >= count {
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            found.truncate(count);
            return found.into_iter().map(|(_, whole)| whole).collect();
        }
        depth *= 1.5;
    }
}

#[test]
fn the_last_grid_unit_of_a_wide_window_stays_below_a_full_share() {
    // A window 2^60 grid units wide: its last unit becomes 2^60 in
    // binary64, a full share before the helper.
    let (scale, width) = (2_f64.powi(60), 1.0);
    let last = (1_i128 << 60) - 1;
    assert_eq!(last as f64 / scale / width, 1.0);
    assert!(across_share(last, scale, width) < 1.0);
    // Readings binary64 holds exactly are unchanged.
    assert_eq!(across_share(1 << 59, scale, width), 0.5);
    assert_eq!(across_share(0, scale, width), 0.0);
    let below = (1_i128 << 60) - (1 << 8);
    assert_eq!(across_share(below, scale, width), below as f64 / scale);
}

/// A share from the whole reading rounded once by the language's own
/// conversion.
fn rounded_whole(across: i128, scale: f64, width: f64) -> f64 {
    (across as f64 / (scale * width)).min(1.0 - f64::EPSILON / 2.0)
}

#[test]
fn a_reading_of_any_width_rounds_once_as_the_whole_number_does() {
    // A scale past every reading, so the share shows each rounded bit.
    let scale = 2_f64.powi(127);
    let agree = |across: i128| {
        for across in [across, -across] {
            let whole = rounded_whole(across, scale, 1.0);
            let ours = across_share(across, scale, 1.0);
            assert_eq!(ours.to_bits(), whole.to_bits(), "{across:#x}");
        }
    };
    let mut state = 1_u128;
    for bits in 1..127 {
        let top = 1_i128 << (bits - 1);
        // The ends of the width, then each side of a tie in the 53rd
        // place with that place even and odd, alone and with one bit
        // far below it.
        agree(top);
        agree(top | (top - 1));
        if bits > 54 {
            let half = 1_i128 << (bits - 54);
            for kept in [top, top | half << 1] {
                for tie in [kept | half, kept | (half - 1), kept | half | 1] {
                    agree(tie);
                }
            }
        }
        for _ in 0..64 {
            state = state.wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645) | 1;
            agree(top | (state >> (128 - bits)) as i128 & (top - 1));
        }
    }
}
