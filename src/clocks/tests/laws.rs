//! The covers a caller's law deals, built with the `experimental` feature.
use super::{Near, Pair, TAU, ball, near_turn, spread};
use crate::clocks::{forms, read, room, window_three};
use crate::cover;
use crate::experimental::unified::{
    UnifiedLaw,
    covers::{self, law_forms, window_three_for},
};
use crate::turn;
use std::vec::Vec;

#[test]
fn whole_coefficients_through_forty_prepare_both_strips() {
    for a in -40..=40 {
        for b in -40..=40 {
            let law = UnifiedLaw::new(f64::from(a), f64::from(b)).unwrap();
            for count in [1, 64, 4096] {
                let supported = (a, b) != (-3, 3);
                let counted = covers::cubic(law, count);
                assert_eq!(
                    counted.map(|mut walk| (walk.size_hint().0, walk.next().unwrap()[0])),
                    supported.then_some((count as usize, 0.0)),
                    "{a} {b} {count}"
                );
                assert_eq!(
                    window_three_for(law, count)
                        .and_then(|mut w| w.next())
                        .is_some(),
                    supported,
                    "{a} {b} {count}"
                );
            }
        }
    }
}

#[test]
fn widely_separated_coefficients_deal_the_ordered_lattice() {
    for (a, b) in [(0.0, 33.0), (-29.0, 0.0), (-8.0, 32.0), (1000.0, -2000.0)] {
        let law = UnifiedLaw::new(a, b).unwrap();
        let [turn, r, c] = law_forms(law).unwrap();
        let area = (r[0] * c[1] - r[1] * c[0]).abs();
        for count in [1, 4096] {
            let width = (area * count as f64).sqrt();
            let inset = 0.5_f64.min(area.sqrt() / 2.0);
            // Enumerate a complete rectangle in reading space. Invert
            // the two forms for the j bounds, then enumerate each row
            // between its two reach boundaries. No walk or grid here.
            let top = 2.0 * width;
            let limit = ((width * c[0].abs() + top * r[0].abs()) / area).ceil() as i64;
            let mut points = Vec::new();
            for j in -limit..=limit {
                let lo = (-inset - j as f64 * r[1]) / r[0];
                let hi = lo + width / r[0];
                for i in lo.min(hi).floor() as i64..=lo.max(hi).ceil() as i64 {
                    let pair = [i, j];
                    let across = read(r, pair) + inset;
                    let depth = read(c, pair);
                    if (0.0..width).contains(&across) && (0.0..top).contains(&depth) {
                        points.push((depth, across, pair));
                    }
                }
            }
            points.sort_unstable_by(|u, v| u.0.total_cmp(&v.0).then(u.1.total_cmp(&v.1)));
            let mut cover = covers::cubic(law, count).unwrap();
            let mut reference = points.iter().skip_while(|point| point.2 != [0, 0]);
            for rank in 0..count {
                let &(_, across, pair) = reference.next().unwrap();
                assert_eq!(cover.pair, pair, "{a} {b} {count} {rank}");
                let dot = cover.next().unwrap();
                assert!(near_turn(turn, pair, dot[0]));
                assert!((dot[1] - across / width).abs() < 1e-12);
                assert_eq!(dot[2], turn::order(rank, count));
            }
            assert_eq!(cover.next(), None);
        }
    }
}

#[test]
fn chosen_laws_deal_the_ordered_lattice_in_both_windows() {
    // Includes `a = −3`, on the edge of the quadrant `rest` reads.
    let laws = [
        (0.0, -1.0),
        (-1.0, 0.0),
        (0.0, -3.0),
        (0.0, 0.0),
        (-3.0, -1.0),
        (1.0, -2.0),
    ];
    for (a, b) in laws {
        let law = UnifiedLaw::new(a, b).unwrap();
        let readings = law_forms(law).unwrap();
        if (a, b) == (0.0, -1.0) {
            assert!((room(readings) - 23_f64.sqrt() / 2.0).abs() < 1e-12);
        }
        for n in [0, 1, 7, 64] {
            assert_ordered_lattice(law, readings, n);
        }
    }
    // Three rests at 1: nothing reaches.
    let still = UnifiedLaw::new(-3.0, 3.0).unwrap();
    assert!(covers::cubic(still, 8).is_none());
    assert!(window_three_for(still, 8).is_none());
    let heptagon = UnifiedLaw::new(1.0, -2.0).unwrap();
    // Both original constructors accept every u64, without traversing
    // or storing the population to prepare the first point.
    assert_eq!(cover::crystal(u64::MAX).next().unwrap()[0], 0.0);
    assert_eq!(window_three(u64::MAX).next().unwrap().0, [0, 0]);
    for n in [1, 7, 500, 4096] {
        assert!(covers::cubic(heptagon, n).unwrap().eq(cover::crystal(n)));
        assert!(window_three_for(heptagon, n).unwrap().eq(window_three(n)));
    }
}

/// Plastic's law `x³ − x − 1` is `UnifiedLaw::forward(1)`. At two dots the
/// family's turns at that law are [`cover::plastic`]'s first turns
/// mirrored. At three they part: the family's third dot is a second whole
/// number of the law, at turn `1/ρ²`, where plastic reads `2/ρ`. Whichever
/// of plastic's turns is read, either way round, some turn of the family
/// then has no plastic dot within a twentieth of a turn; the closest
/// reading leaves `1/ρ² + 2/ρ − 2 ≈ 0.0796`.
#[test]
fn the_plastic_cover_leaves_the_family_at_the_plastic_law_at_three_dots() {
    let law = UnifiedLaw::forward(1.0).unwrap();
    let apart = |a: f64, b: f64| (a - b).abs().min(1.0 - (a - b).abs());
    let readings: [fn([f64; 3]) -> f64; 4] = [|d| d[0], |d| 1.0 - d[0], |d| d[1], |d| 1.0 - d[1]];
    let worst = |count: u64, read: fn([f64; 3]) -> f64| {
        let near = |turn: f64| {
            (0..count)
                .map(|dot| apart(turn, read(cover::plastic(dot, count))))
                .fold(1.0, f64::min)
        };
        let family = covers::cubic(law, count).unwrap();
        family.map(|[turn, ..]| near(turn)).fold(0.0, f64::max)
    };
    let mut pair = covers::cubic(law, 2).unwrap();
    for dot in 0..2 {
        let [turn, ..] = pair.next().unwrap();
        assert!(apart(turn, readings[1](cover::plastic(dot, 2))) < 1e-12);
    }
    assert!(pair.next().is_none());
    let parted = readings.map(|read| worst(3, read));
    assert!(parted.into_iter().all(|gap| gap > 0.05), "{parted:?}");
    let (first, second) = turn::plastic(1);
    let rho = |position: u64| position as f64 / (1_u128 << 64) as f64;
    let least = rho(second) + 2.0 * rho(first) - 2.0;
    assert!((parted[1] - least).abs() < 1e-12, "{parted:?} {least}");
}

/// The closest pair in the unit cube (not a torus), in units of the side
/// of one dot's share of volume. Hold the precision printed in `cover`.
#[test]
fn plastic_cube_spacing_depends_on_the_reading_and_count() {
    let law = UnifiedLaw::forward(1.0).unwrap();
    for (count, powers, rests) in [(64, 1018, 1012), (1024, 927, 1016), (4096, 966, 1032)] {
        let thousandths = |points: &[[f64; 3]]| {
            (1000.0 * (count as f64).cbrt() * crate::closest::closest_pair(points)).round() as u32
        };
        let mut points: Vec<_> = (0..count).map(|i| cover::plastic(i, count)).collect();
        assert_eq!(thousandths(&points), powers, "{count} powers");
        points.clear();
        points.extend(covers::cubic(law, count).unwrap());
        assert_eq!(thousandths(&points), rests, "{count} rests");
    }
}

#[test]
fn meeting_rests_deal_the_lattice_from_the_value_and_slope() {
    // For (x − t)(x − h)² the turn reads [t, t²], the reach subtracts
    // that from [h, h²], and the climb differentiates x and x² at h.
    for (a, b, readings) in [
        (1.0, -1.0, [[1.0, 1.0], [-2.0, 0.0], [1.0, -2.0]]),
        (
            -4.25,
            5.0,
            [[0.25, 1.0 / 16.0], [1.75, 63.0 / 16.0], [1.0, 4.0]],
        ),
    ] {
        let law = UnifiedLaw::new(a, b).unwrap();
        for n in [0, 1, 7, 64, 500] {
            assert_ordered_lattice(law, readings, n);
        }
    }
}

fn assert_ordered_lattice(law: UnifiedLaw, [turn, reach, climb]: [[f64; 2]; 3], n: u64) {
    let [a, b] = law.coefficients();
    let room = (reach[0] * climb[1] - reach[1] * climb[0]).abs();
    let width = (room * n.max(1) as f64).sqrt();
    // Enumerate every pair up to twice the window's climb. Inverting
    // the two readings bounds |i| and |j| over that rectangle.
    let top = 2.0 * width;
    let bound = |k: usize| ((climb[k].abs() * width + reach[k].abs() * top) / room).ceil() as i64;
    let (imax, jmax) = (bound(1), bound(0));
    let mut reference: Vec<_> = (-imax..=imax)
        .flat_map(|i| (-jmax..=jmax).map(move |j| [i, j]))
        .map(|pair: Pair| {
            // At x³=1 the two imaginary coefficients are opposites.
            // Form the difference first to keep exact row ties.
            let depth = if a == 0.0 && b == 0.0 {
                (pair[0] - pair[1]) as f64 * climb[0]
            } else {
                read(climb, pair)
            };
            (pair, read(reach, pair) + 0.5, depth)
        })
        .filter(|&(_, r, c)| (0.0..width).contains(&r) && (0.0..top).contains(&c))
        .collect();
    reference.sort_by(|u, v| u.2.partial_cmp(&v.2).unwrap().then(u.1.total_cmp(&v.1)));
    let window = window_three_for(law, n).unwrap().map(|v| v.0);
    assert!(
        window.eq(reference
            .iter()
            .filter(|v| n != 0 && v.2 < width)
            .map(|v| v.0)),
        "window {a} {b} {n}"
    );
    let mut cover = covers::cubic(law, n).unwrap();
    let mut reference = reference.iter().skip_while(|v| v.0 != [0, 0]);
    for rank in 0..n {
        let &(pair, height, _) = reference.next().expect("box contains the counted strip");
        let dot = cover.next().unwrap();
        assert!(near_turn(turn, pair, dot[0]), "{a} {b} {n} {rank}");
        assert!(
            (dot[1] - height / width).abs() < 1e-12,
            "{a} {b} {n} {rank}"
        );
        assert_eq!(dot[2], (rank as f64 + 0.5) / n as f64);
    }
    assert_eq!(cover.next(), None);
}

/// Among the reversed law's `n` dots, how many share no turn with a dot
/// of the law; and over those that do, the largest difference between
/// one's height and the other's order, either way round.
fn reversal(law: UnifiedLaw, n: u64) -> (usize, f64) {
    let by_turn = |law: UnifiedLaw| {
        let mut dots: Vec<_> = covers::cubic(law, n).unwrap().collect();
        dots.sort_by(|a, b| a[0].total_cmp(&b[0]));
        dots
    };
    let (ours, back) = (by_turn(law), by_turn(law.reversed()));
    // At the counts tested two dots of the heptagon law never share a
    // turn this closely, and the two laws round a shared turn far closer.
    let same = 1e-9;
    for dots in [&ours, &back] {
        assert!(
            dots.windows(2)
                .all(|pair| pair[1][0] - pair[0][0] > 2.0 * same)
        );
    }
    let (mut at, mut alone, mut trade) = (0, 0, 0.0_f64);
    for [turn, height, order] in back {
        while at < ours.len() && ours[at][0] < turn - same {
            at += 1;
        }
        match ours.get(at) {
            Some(&[t, h, o]) if (t - turn).abs() <= same => {
                trade = trade.max((height - o).abs()).max((order - h).abs());
                at += 1; // A dot can partner only one reversed dot.
            }
            _ => alone += 1,
        }
    }
    (alone, trade)
}

#[test]
fn the_reversed_law_deals_the_same_dots_with_height_and_order_exchanged() {
    let law = UnifiedLaw::new(1.0, -2.0).unwrap();
    for n in [79_u64, 1036, 4096, 32768] {
        let width = (7.0 * n as f64).sqrt();
        let (alone, trade) = reversal(law, n);
        // The unpaired lie along the strip's edges. Order is a rank, so
        // the trade is close and not exact.
        assert!((alone as f64) < width / 4.0, "{n} {alone}");
        assert!(trade > 0.0 && trade < 1.0 / width, "{n} {trade}");
    }
    // Without whole coefficients the turn pairing is not guaranteed.
    let (alone, _) = reversal(UnifiedLaw::new(1.5, -2.5).unwrap(), 4096);
    assert!(alone > 2048, "{alone}");
}

#[test]
fn in_the_ball_the_reversed_law_parts_the_two_dots_the_law_crowds_at_the_centre() {
    let law = UnifiedLaw::new(1.0, -2.0).unwrap();
    let dealt = |law: UnifiedLaw, count: u64| -> Vec<[f64; 3]> {
        let dots = covers::cubic(law, count).unwrap();
        dots.map(ball).collect()
    };
    let spacing = |count: u64| (2.0 * TAU / 3.0 / count as f64).cbrt();
    for count in [2000_u64, 4096, 8000, 16000, 32768] {
        let (ours, back) = (dealt(law, count), dealt(law.reversed(), count));
        let apart: f64 = (0..3).map(|k| (ours[0][k] - ours[1][k]).powi(2)).sum();
        let first = apart.sqrt() / spacing(count);
        let (ours, back) = (spread(&ours), spread(&back));
        if count < 32768 {
            // The law's first two dots point nearly the same way out of
            // the centre; the reversed law's do not.
            assert!((ours[0] - first).abs() < 1e-12, "{count} {ours:?} {first}");
            assert!(first > 0.36 && first < 0.55, "{count} {first}");
            assert!(back[0] > ours[0] + 0.09, "{count} {ours:?} {back:?}");
        } else {
            assert!((ours[0] - back[0]).abs() < 0.02, "{ours:?} {back:?}");
        }
        for twentieth in [ours[2], back[2]] {
            assert!(twentieth > 0.90 && twentieth < 0.91, "{count} {twentieth}");
        }
    }
    // One cover under two namings is not two covers.
    let count = 4096;
    let mut both = dealt(law, count / 2);
    both.extend(dealt(law.reversed(), count / 2));
    let near = Near::new(&both, 1.5 * spacing(count));
    let crowded = |(i, p): &(usize, &[f64; 3])| near.nearest(p, *i) < 0.7 * spacing(count);
    let crowded = both.iter().enumerate().filter(crowded).count();
    assert!(crowded * 10 > 6 * both.len(), "{crowded}");
}

#[test]
fn golden_alone_deals_rays_and_a_rest_at_unity_one_turn() {
    let golden = UnifiedLaw::forward(2.0).unwrap();
    let root = 5.0_f64.sqrt();
    let back = (-(1.0 + root) / 2.0).rem_euclid(1.0);
    let round = |turn: f64| turn.min(1.0 - turn);
    for (n, expected) in [(4096_u64, 43), (32768, 121)] {
        let width = (root * n as f64).sqrt();
        let mut dots: Vec<_> = covers::cubic(golden, n).unwrap().collect();
        dots.sort_by(|a, b| a[1].total_cmp(&b[1]));
        // Each ray's turn and height, and how many dots it holds.
        let mut rays: Vec<([f64; 2], usize)> = Vec::new();
        for [turn, height, _] in dots {
            match rays.last_mut() {
                Some(([t, h], size)) if (height - *h).abs() < 1e-11 => {
                    assert!(round((turn - *t).abs()) < 1e-11, "{n} {turn} {t}");
                    *size += 1;
                }
                _ => rays.push(([turn, height], 1)),
            }
        }
        assert_eq!(rays.len(), expected);
        assert_eq!(rays.len(), ((width - 0.5) / root).ceil() as usize);
        assert!((rays[0].0[1] - 0.5 / width).abs() < 1e-11, "{n}");
        for pair in rays.windows(2) {
            let [[t0, h0], [t1, h1]] = [pair[0].0, pair[1].0];
            assert!((h1 - h0 - root / width).abs() < 1e-11, "{n} {h0} {h1}");
            let step = (t1 - t0).rem_euclid(1.0);
            assert!(round((step - back).abs()) < 1e-11, "{n} {t0} {t1}");
        }
        let even = n as usize / rays.len();
        let shared = |&(_, size): &([f64; 2], usize)| size == even || size == even + 1;
        assert!(rays.iter().all(shared), "{n} {even}");
    }
    for a in [1.0, 1.5, 2.0] {
        let law = UnifiedLaw::new(a, -a).unwrap();
        let mut dots = covers::cubic(law, 4096).unwrap();
        assert!(dots.all(|[turn, ..]| turn == 0.0), "{a}");
    }
}

#[test]
fn integral_changes_of_generator_deal_one_counted_cover_each_way() {
    let deal = |[a, b]: [f64; 2]| covers::cubic(UnifiedLaw::new(a, b).unwrap(), 4096).unwrap();
    for (law, same) in [
        ([4.0, 3.0], [1.0, -2.0]),
        ([-5.0, 6.0], [1.0, -2.0]),
        ([-3.0, -4.0], [2.0, -1.0]),
        ([-6.0, 5.0], [2.0, -1.0]),
        ([-1.0, -2.0], [0.0, 1.0]),
        ([-1.0, 2.0], [0.0, -1.0]),
        ([3.0, 2.0], [0.0, -1.0]),
    ] {
        assert!(
            deal(law)
                .map(|d| d.map(f64::to_bits))
                .eq(deal(same).map(|d| d.map(f64::to_bits))),
            "{law:?} {same:?}"
        );
    }
    // Squaring [1,−3] gives an index-two suborder, not another basis.
    assert_ne!(deal([1.0, -3.0]).next(), deal([-7.0, 11.0]).next());
}

#[test]
fn the_heptagon_laws_cyclic_rests_are_the_clocks_readings_in_order() {
    let [turn, reach, climb] = forms();
    let rests = UnifiedLaw::new(1.0, -2.0).unwrap().cyclic_rests().unwrap();
    let ours = [turn[0], reach[0] + turn[0], climb[0] + turn[0]];
    for (t, rest) in ours.into_iter().zip(rests) {
        assert!((t - rest).abs() < 1e-14, "{t} {rest}");
    }
}
