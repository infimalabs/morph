//! A cover on the readings themselves, against [`cover::rests`], which
//! subtracts the turn from each reach and from the climb. The readings
//! cover deals the whole numbers whose first reading lies within half a
//! unit of zero and whose reaches lie in a box, in order of the last
//! reading, and reads the turn as the first reading plus one half.
use super::super::{HEPTAGON, Rests};
use super::{ball, ball_four, fill, four_rests};
use crate::cover;
use core::f64::consts::{PI, TAU};
use std::{vec, vec::Vec};

/// The product of the differences of the rests: the room one whole number
/// takes among its readings.
fn room<const D: usize>(rests: [f64; D]) -> f64 {
    let mut room = 1.0;
    for (a, t) in rests.iter().enumerate() {
        for s in &rests[..a] {
            room *= (t - s).abs();
        }
    }
    room
}

/// Every whole number `a₀ + a₁t + …` whose reading at each rest `r` lies
/// in `low[r]..high[r]`, with its readings, in no order.
fn inside<const D: usize>(
    rests: [f64; D],
    low: [f64; D],
    high: [f64; D],
    mut visit: impl FnMut([i64; D], [f64; D]),
) {
    // `share[k][r]` is what reading `r` adds to coefficient `k`.
    let mut share = [[0.0; D]; D];
    for r in 0..D {
        let mut poly = [0.0; D];
        poly[0] = 1.0;
        for (degree, s) in (0..D).filter(|&s| s != r).enumerate() {
            for k in (0..=degree + 1).rev() {
                let lower = if k > 0 { poly[k - 1] } else { 0.0 };
                poly[k] = (lower - rests[s] * poly[k]) / (rests[r] - rests[s]);
            }
        }
        for (row, value) in share.iter_mut().zip(poly) {
            row[r] = value;
        }
    }
    let span = |k: usize| {
        let (mut least, mut most) = (0.0, 0.0);
        for r in 0..D {
            let (x, y) = (share[k][r] * low[r], share[k][r] * high[r]);
            least += x.min(y);
            most += x.max(y);
        }
        (least.floor() as i64 - 1, most.ceil() as i64 + 1)
    };
    let power = |t: f64, k: usize| t.powi(k as i32);
    let (first, last) = (rests[0], rests[D - 1]);
    let mut whole: [i64; D] = core::array::from_fn(|k| if k < 2 { 0 } else { span(k).0 });
    loop {
        let rest = |t: f64| (2..D).map(|k| whole[k] as f64 * power(t, k)).sum::<f64>();
        let (c0, c1) = (rest(first), rest(last));
        // a₀ + a₁·first and a₀ + a₁·last each lie in their window.
        let (x, y) = (
            (low[D - 1] - c1 - (high[0] - c0)) / (last - first),
            (high[D - 1] - c1 - (low[0] - c0)) / (last - first),
        );
        for a1 in x.min(y).floor() as i64..=x.max(y).ceil() as i64 {
            let base = c0 + a1 as f64 * first;
            for a0 in (low[0] - base).floor() as i64..=(high[0] - base).ceil() as i64 {
                whole[0] = a0;
                whole[1] = a1;
                let read: [f64; D] = core::array::from_fn(|r| {
                    let t = rests[r];
                    whole.iter().rev().fold(0.0, |sum, &a| sum * t + a as f64)
                });
                if (0..D).all(|r| (low[r]..high[r]).contains(&read[r])) {
                    visit(whole, read);
                }
            }
        }
        let mut k = 2;
        loop {
            if k >= D {
                return;
            }
            if whole[k] < span(k).1 {
                whole[k] += 1;
                break;
            }
            whole[k] = span(k).0;
            k += 1;
        }
    }
}

/// The window of the readings cover at `count` dots: its width, and how
/// far below zero each reach starts, as [`cover::rests`] places its window.
fn window<const D: usize>(rests: [f64; D], count: usize) -> (f64, f64) {
    let width = (room(rests) * count.max(1) as f64).powf(1.0 / (D - 1) as f64);
    (width, width.min(1.0) / 2.0)
}

/// The `count` whole numbers of the readings cover with their readings,
/// in order of the last reading.
fn dealt<const D: usize>(rests: [f64; D], count: usize) -> Vec<([i64; D], [f64; D])> {
    let (width, below) = window(rests, count);
    let mut depth = 1.25 * width + 4.0;
    loop {
        let low = core::array::from_fn(|r| match r {
            0 => -0.5,
            r if r == D - 1 => 0.0,
            _ => -below,
        });
        let high = core::array::from_fn(|r| match r {
            0 => 0.5,
            r if r == D - 1 => depth,
            _ => width - below,
        });
        let mut found = Vec::new();
        inside(rests, low, high, |whole, read| found.push((whole, read)));
        if found.len() >= count {
            found.sort_by(|a, b| a.1[D - 1].total_cmp(&b.1[D - 1]));
            found.truncate(count);
            return found;
        }
        depth *= 1.5;
    }
}

/// The readings cover's shares: the turn, each reach across the window,
/// and the middle of the rank's slot.
fn readings_cover<const D: usize>(rests: [f64; D], count: usize) -> Vec<[f64; D]> {
    let (width, below) = window(rests, count);
    dealt(rests, count)
        .into_iter()
        .enumerate()
        .map(|(rank, (_, read))| {
            core::array::from_fn(|r| match r {
                0 => read[0] + 0.5,
                r if r == D - 1 => (rank as f64 + 0.5) / count as f64,
                r => (read[r] + below) / width,
            })
        })
        .collect()
}

/// How many steps the readings cover's walk chooses among at `count`
/// dots, and the steps: each whole number to add, with its readings.
fn steps<const D: usize>(rests: [f64; D], count: usize) -> Vec<([i64; D], [f64; D])> {
    listed(rests, sides(rests, count), 0.0)
}

/// The window's sides at `count` dots: the turn's one, then each reach's
/// width. The last entry is not a side and is never read.
fn sides<const D: usize>(rests: [f64; D], count: usize) -> [f64; D] {
    let (width, _) = window(rests, count);
    core::array::from_fn(|r| match r {
        0 => 1.0,
        r if r == D - 1 => 0.0,
        _ => width,
    })
}

/// The steps of a walk in a window with these sides, least last reading
/// first. A box thinner than `slack` of its side counts as empty, so with
/// a positive slack rounding at a shared edge neither adds a step nor
/// leaves a sliver uncovered.
fn listed<const D: usize>(
    rests: [f64; D],
    side: [f64; D],
    slack: f64,
) -> Vec<([i64; D], [f64; D])> {
    let thin = side.map(|s| slack * s);
    let mut depth = 4.0 * room(rests) / side[..D - 1].iter().product::<f64>();
    loop {
        let low = core::array::from_fn(|r| if r == D - 1 { 1e-12 } else { -side[r] });
        let high = core::array::from_fn(|r| if r == D - 1 { depth } else { side[r] });
        let mut found = Vec::new();
        inside(rests, low, high, |whole, read| found.push((whole, read)));
        found.sort_by(|a, b| a.1[D - 1].total_cmp(&b.1[D - 1]));
        // The places of the window that no step yet fits from.
        let mut left = vec![([0.0; D], side)];
        let mut chosen = Vec::new();
        for (whole, read) in found {
            let from: [f64; D] = core::array::from_fn(|r| (-read[r]).max(0.0));
            let to: [f64; D] = core::array::from_fn(|r| side[r].min(side[r] - read[r]));
            if cut(&mut left, from, to, thin) {
                chosen.push((whole, read));
            }
            if left.is_empty() {
                return chosen;
            }
        }
        depth *= 2.0;
    }
}

/// Units of the heptagon law, `t` and `t + 1`, and of `x⁴ − 4x² − x + 1`,
/// `t`, `t + 1` and `t − 2`: whole numbers whose readings multiply to ±1.
const HEPTAGON_UNITS: [[i64; 3]; 2] = [[0, 1, 0], [1, 1, 0]];
const FOUR_UNITS: [[i64; 4]; 3] = [[0, 1, 0, 0], [1, 1, 0, 0], [-2, 1, 0, 0]];

/// The size of each unit's reading at each rest.
fn unit_sizes<const D: usize>(rests: [f64; D], units: &[[i64; D]]) -> Vec<[f64; D]> {
    let read = |unit: &[i64; D], t: f64| unit.iter().rev().fold(0.0, |sum, &a| sum * t + a as f64);
    units
        .iter()
        .map(|unit| rests.map(|t| read(unit, t).abs()))
        .collect()
}

/// The real powers of the units whose product has size `side[r] / aim` at
/// each rest `r` but the last, `aim` the `D`th root of the room.
fn unit_powers<const D: usize>(rests: [f64; D], units: &[[i64; D]], side: [f64; D]) -> Vec<f64> {
    let (sizes, n) = (unit_sizes(rests, units), D - 1);
    assert_eq!(units.len(), n);
    let aim = room(rests).ln() / D as f64;
    let mut rows: Vec<Vec<f64>> = (0..n)
        .map(|r| {
            let logs = sizes.iter().map(|size| size[r].ln());
            logs.chain([side[r].ln() - aim]).collect()
        })
        .collect();
    for i in 0..n {
        let pivot = (i..n).max_by(|&a, &b| rows[a][i].abs().total_cmp(&rows[b][i].abs()));
        rows.swap(i, pivot.unwrap());
        // Independent units leave a pivot.
        assert!(rows[i][i].abs() > 1e-6, "{rows:?}");
        let pivot = rows[i].clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k != i {
                let factor = row[i] / pivot[i];
                for (x, p) in row.iter_mut().zip(&pivot) {
                    *x -= factor * p;
                }
            }
        }
    }
    (0..n).map(|i| rows[i][n] / rows[i][i]).collect()
}

/// The window whose sides are the units to these real `powers`, times the
/// `D`th root of the room: every window is one of these, and whole powers
/// change nothing a walk can see.
fn shaped<const D: usize>(rests: [f64; D], units: &[[i64; D]], powers: &[f64]) -> [f64; D] {
    let sizes = unit_sizes(rests, units);
    let aim = room(rests).ln() / D as f64;
    core::array::from_fn(|r| {
        let log: f64 = sizes.iter().zip(powers).map(|(s, p)| p * s[r].ln()).sum();
        if r == D - 1 { 0.0 } else { (aim + log).exp() }
    })
}

/// The window `side` carried by a unit to sides near the `D`th root of the
/// room. **Proved.** A unit times a whole number is a whole number, and
/// multiplies its reading at each rest by the unit's reading there. So it
/// carries the candidates of a window to those of the window with each
/// side multiplied by the size of the unit's reading, keeps their order
/// by last reading when its own last reading is positive, as it or its
/// negative is, and carries each candidate's box to the candidate's box,
/// mirrored where a reading is negative. The carried window's list is the
/// first's, each step times the unit, and is as long.
fn carried<const D: usize>(rests: [f64; D], units: &[[i64; D]], side: [f64; D]) -> [f64; D] {
    let sizes = unit_sizes(rests, units);
    let mut out = side;
    for (size, power) in sizes.iter().zip(unit_powers(rests, units, side)) {
        for r in 0..D - 1 {
            out[r] *= size[r].powi(-power.round() as i32);
        }
    }
    out
}

/// Take the box `from..to` out of each box of `left`, on sides `0..D − 1`;
/// whether that took anything.
fn cut<const D: usize>(
    left: &mut Vec<([f64; D], [f64; D])>,
    low: [f64; D],
    high: [f64; D],
    thin: [f64; D],
) -> bool {
    let mut took = false;
    let mut kept = Vec::new();
    for (mut from, mut to) in left.drain(..) {
        if (0..D - 1).any(|r| from[r].max(low[r]) + thin[r] >= to[r].min(high[r])) {
            kept.push((from, to));
            continue;
        }
        took = true;
        for r in 0..D - 1 {
            if from[r] + thin[r] < low[r] {
                let mut below = to;
                below[r] = low[r];
                kept.push((from, below));
                from[r] = low[r];
            }
            if high[r] + thin[r] < to[r] {
                let mut above = from;
                above[r] = high[r];
                kept.push((above, to));
                to[r] = high[r];
            }
        }
    }
    *left = kept;
    took
}

/// How far a place lies from the seam, the half-space where longitude is
/// zero.
fn from_seam<const D: usize>(p: &[f64; D]) -> f64 {
    if p[0] >= 0.0 {
        p[1].abs()
    } else {
        p[0].hypot(p[1])
    }
}

/// The closest pair whose segment crosses the seam, among dots `clear`
/// keeps, in ideal spacings. A segment that crosses it is at least as long
/// as its two ends lie from it, so only dots within two spacings are
/// searched, and a pair closer than two spacings is the closest of all.
fn across<const D: usize>(
    points: &[[f64; D]],
    volume: f64,
    clear: impl Fn(&[f64; D], f64) -> bool,
) -> f64 {
    let spacing = (volume / points.len() as f64).powf(1.0 / D as f64);
    let near: Vec<_> = points
        .iter()
        .filter(|p| from_seam(p) < 2.0 * spacing && clear(p, spacing))
        .collect();
    let mut least = f64::INFINITY;
    for (n, a) in near.iter().enumerate() {
        for b in &near[..n] {
            if a[1] * b[1] >= 0.0 {
                continue;
            }
            let x = a[0] + (b[0] - a[0]) * a[1] / (a[1] - b[1]);
            if x > 0.0 {
                let squared: f64 = (0..D).map(|t| (a[t] - b[t]).powi(2)).sum();
                least = least.min(squared.sqrt());
            }
        }
    }
    let least = least / spacing;
    assert!(least < 2.0, "{least}");
    least
}

/// Clear of where longitude stops measuring distance: three spacings from
/// the plane through the 4-ball's centre, or from the 3-ball's axis and
/// centre.
fn off_plane(p: &[f64; 4], spacing: f64) -> bool {
    p[0].hypot(p[1]) > 3.0 * spacing
}

fn off_axis(p: &[f64; 3], spacing: f64) -> bool {
    let from_centre = p.iter().map(|x| x * x).sum::<f64>().sqrt();
    p[0].hypot(p[1]).min(from_centre) > 3.0 * spacing
}

/// In ideal spacings: the closest pair; the closest pair among dots three
/// spacings clear of the plane or axis and of the seam; the closest pair
/// across the seam among dots clear of the plane or axis; the
/// nearest-neighbour distance one dot in twenty falls below; the largest
/// hole found; and the largest hole found clear of both.
fn row<const D: usize>(
    dots: &[[f64; D]],
    volume: f64,
    clear: impl Fn(&[f64; D], f64) -> bool + Copy,
) -> [f64; 6] {
    let f = fill(dots, volume, |p, s| clear(p, s) && from_seam(p) > 3.0 * s);
    [f[0], f[1], across(dots, volume, clear), f[2], f[3], f[6]]
}

/// Measured, [`row`]'s six figures for four covers: four rests and the
/// readings cover in the 4-ball at `four` dots, then two clocks and the
/// readings cover in the ball at `three`. Clear of the seam each pair
/// reads alike; across it the readings cover comes closer, where the
/// existing one holds its floor.
fn seam_rows(four: usize, three: usize, want: [[f64; 6]; 4]) {
    let volume = [PI * PI / 2.0, 2.0 * TAU / 3.0];
    let rests: Vec<_> = cover::rests(four_rests(), four as u64)
        .unwrap()
        .map(ball_four)
        .collect();
    let read4: Vec<_> = readings_cover(four_rests(), four)
        .into_iter()
        .map(ball_four)
        .collect();
    let clocks: Vec<_> = cover::crystal(three as u64).map(ball).collect();
    let read3: Vec<_> = readings_cover(HEPTAGON, three)
        .into_iter()
        .map(ball)
        .collect();
    let rows = [
        ("four rests", four, row(&rests, volume[0], off_plane)),
        ("readings", four, row(&read4, volume[0], off_plane)),
        ("two clocks", three, row(&clocks, volume[1], off_axis)),
        ("readings", three, row(&read3, volume[1], off_axis)),
    ];
    for ((name, count, measured), want) in rows.into_iter().zip(want) {
        std::println!("{name}, {count}: {measured:.3?}");
        assert_eq!((1000.0 * measured[1]).round(), 1000.0 * want[1]);
        for (a, b) in measured.into_iter().zip(want) {
            assert!((a - b).abs() <= 0.001, "{name}, {count}: {measured:?}");
        }
    }
    for pair in rows.chunks(2) {
        let [(_, _, existing), (_, count, readings)] = [pair[0], pair[1]];
        // Across the seam the readings cover comes more than 0.06 spacings
        // closer than the existing cover.
        assert!(readings[2] < existing[2] - 0.06, "{count}");
        // Clear of the seam the two agree within 0.003 spacings, in the
        // closest pair and in the one-in-twenty distance.
        for column in [1, 3] {
            let apart = (readings[column] - existing[column]).abs();
            assert!(apart <= 0.003, "{count}: {apart}");
        }
    }
}

#[test]
fn the_readings_cover_opens_a_seam_the_existing_one_closes() {
    seam_rows(
        4_096,
        4_181,
        [
            [0.647, 0.801, 0.805, 0.787, 1.244, 0.928],
            [0.543, 0.803, 0.634, 0.785, 1.313, 0.923],
            [0.466, 0.903, 0.904, 0.906, 1.105, 0.853],
            [0.547, 0.902, 0.836, 0.905, 1.075, 0.850],
        ],
    );
}

#[test]
fn at_32768_dots_the_readings_cover_still_opens_the_seam() {
    seam_rows(
        32_768,
        32_768,
        [
            [0.542, 0.773, 0.775, 0.787, 1.186, 0.941],
            [0.522, 0.775, 0.633, 0.784, 1.237, 0.945],
            [0.441, 0.903, 0.905, 0.908, 1.133, 0.858],
            [0.433, 0.901, 0.721, 0.908, 1.069, 0.854],
        ],
    );
}

/// The readings themselves at unit density: the turn, each reach and the
/// climb over the window's width, in ideal spacings `n^(−1/D)`. With the
/// turn read straight, every pair holds the norm's floor; with the turn
/// read across the seam, only the weaker floor the other readings give.
fn flat_floors<const D: usize>(rests: [f64; D], count: usize) -> [f64; 2] {
    let (width, _) = window(rests, count);
    let spacing = (count as f64).powf(-1.0 / D as f64);
    let dots: Vec<[f64; D]> = dealt(rests, count)
        .into_iter()
        .map(|(_, read)| core::array::from_fn(|r| if r == 0 { read[0] } else { read[r] / width }))
        .collect();
    let (mut straight, mut across) = (f64::INFINITY, f64::INFINITY);
    for (n, a) in dots.iter().enumerate() {
        for b in &dots[..n] {
            let rest: f64 = (1..D).map(|r| (a[r] - b[r]).powi(2)).sum();
            let turn = a[0] - b[0];
            straight = straight.min((rest + turn * turn).sqrt());
            let wrapped = turn - turn.signum();
            across = across.min((rest + wrapped * wrapped).sqrt());
        }
    }
    [straight / spacing, across / spacing]
}

#[test]
fn the_norm_holds_the_readings_apart_except_across_the_seam() {
    fn check<const D: usize>(rests: [f64; D], count: usize, proved: [f64; 2], want: [f64; 2]) {
        let room = room(rests);
        let spacing = (count as f64).powf(-1.0 / D as f64);
        let d = D as f64;
        // Proved: the D readings multiply to at least 1/room in spacings.
        let floor = d.sqrt() * room.powf(-1.0 / d);
        // Proved: across the seam the turn is free, and the other D − 1
        // multiply to more than spacing/room.
        let seam = (d - 1.0).sqrt() * (spacing / room).powf(1.0 / (d - 1.0));
        let [straight, across] = flat_floors(rests, count);
        std::println!("{D}: floor {floor:.3} {straight:.3}, seam {seam:.3} {across:.3}");
        assert!(straight >= floor && across >= seam);
        assert!((floor - proved[0]).abs() <= 0.001 && (seam - proved[1]).abs() <= 0.001);
        assert!((straight - want[0]).abs() <= 0.001 && (across - want[1]).abs() <= 0.001);
    }
    check(four_rests(), 4_096, [0.775, 0.245], [0.850, 0.870]);
    check(HEPTAGON, 4_181, [0.905, 0.133], [0.992, 1.044]);
}

/// Measured: how many steps the readings cover's walk chooses among, at
/// each power of two dots from 64 to 16,777,216. The existing cover's
/// counts are pinned in `reduced_window_lengths_through_the_largest_dyadic_count`
/// and, for the heptagon law, in `two_reaches_take_few_steps`.
#[test]
fn the_readings_walk_takes_more_steps() {
    let sizes = || (6..=24).map(|k| 1_usize << k);
    let four: Vec<_> = sizes().map(|n| steps(four_rests(), n).len()).collect();
    let three: Vec<_> = sizes().map(|n| steps(HEPTAGON, n).len()).collect();
    assert_eq!(
        four,
        [
            20, 21, 16, 19, 17, 20, 18, 19, 20, 18, 22, 18, 20, 19, 21, 17, 21, 21, 18
        ]
    );
    assert_eq!(
        three,
        [8, 7, 8, 7, 7, 7, 7, 9, 8, 8, 7, 7, 7, 7, 7, 9, 7, 8, 7]
    );
}

/// The list's length at each power of two dots from 1 through 2^63,
/// counted in the window a unit carries each to. A plain search cannot
/// reach the largest: at 2^63 dots in four rests a step's last reading is
/// near 10^-12 and its terms near 10^7, closer than binary64 tells apart.
fn carried_lengths<const D: usize>(rests: [f64; D], units: &[[i64; D]]) -> Vec<usize> {
    let sizes = unit_sizes(rests, units);
    for size in &sizes {
        assert!((size.iter().product::<f64>() - 1.0).abs() <= 1e-12);
    }
    let aim = room(rests).powf(1.0 / D as f64);
    (0..64)
        .map(|k| {
            let side = carried(rests, units, sides(rests, 1 << k));
            // Every carried side is of the order of the room's root.
            let near = |s: &f64| (0.1..6.0).contains(&(s / aim));
            assert!(side[..D - 1].iter().all(near), "2^{k}: {side:?}");
            let length = listed(rests, side, 1e-9).len();
            // The same whether boxes a thousand times wider are ignored,
            assert_eq!(length, listed(rests, side, 1e-6).len(), "2^{k}");
            // in the window each unit carries this one on to,
            for size in &sizes {
                let on = core::array::from_fn(|r| side[r] * size[r]);
                assert_eq!(length, listed(rests, on, 1e-9).len(), "2^{k}");
            }
            // and by the plain search as far as that was run.
            if k <= 24 {
                assert_eq!(length, steps(rests, 1 << k).len(), "2^{k}");
            }
            length
        })
        .collect()
}

/// Measured: the readings cover's list at each power of two dots from 1
/// through 2^63, eight to a row, beside [`cover::rests`]' own. The existing
/// cover walks with fewer steps at every one, though its list grows.
#[test]
fn the_readings_walk_is_counted_through_the_largest_power_of_two() {
    let four = [
        [17, 15, 19, 16, 16, 18, 20, 21],
        [16, 19, 17, 20, 18, 19, 20, 18],
        [22, 18, 20, 19, 21, 17, 21, 21],
        [18, 17, 19, 19, 19, 19, 20, 18],
        [17, 17, 20, 18, 19, 15, 18, 19],
        [16, 19, 19, 18, 16, 22, 19, 16],
        [15, 18, 18, 21, 21, 21, 19, 18],
        [18, 22, 22, 20, 18, 22, 20, 18],
    ];
    let three = [
        [7, 6, 6, 6, 7, 8, 8, 7],
        [8, 7, 7, 7, 7, 9, 8, 8],
        [7, 7, 7, 7, 7, 9, 7, 8],
        [7, 7, 9, 8, 8, 7, 7, 7],
        [7, 7, 9, 7, 8, 7, 7, 8],
        [7, 9, 8, 7, 8, 7, 7, 9],
        [7, 8, 7, 7, 7, 7, 9, 8],
        [7, 8, 7, 7, 8, 7, 9, 8],
    ];
    let ours = carried_lengths(four_rests(), &FOUR_UNITS);
    assert_eq!(ours, four.as_flattened());
    let strip = carried_lengths(HEPTAGON, &HEPTAGON_UNITS);
    assert_eq!(strip, three.as_flattened());
    for k in 0..64 {
        let theirs = Rests::new(four_rests(), 1 << k).unwrap().steps.len();
        // At most two thirds as many, and at most half from 2^6 to 2^24.
        assert!(3 * theirs <= 2 * ours[k], "2^{k}: {theirs}");
        assert!(!(6..=24).contains(&k) || 2 * theirs <= ours[k], "2^{k}");
        // With one reach the existing list is the strip's three.
        let theirs = Rests::new(HEPTAGON, 1 << k).unwrap().steps.len();
        assert!(theirs == 3 && 2 * theirs <= strip[k], "2^{k}: {theirs}");
    }
    assert_eq!(Rests::new(four_rests(), 1 << 63).unwrap().steps.len(), 12);
    assert_eq!(ours[63], 18);
}

/// The least and greatest list length over a grid of `grid` real powers
/// of each unit from 0 to 1. Up to a unit every window is one of these
/// shapes or lies between neighbours of the grid.
fn over_shapes<const D: usize>(rests: [f64; D], units: &[[i64; D]], grid: usize) -> [usize; 2] {
    let (mut least, mut most) = (usize::MAX, 0);
    for mut at in 0..grid.pow(D as u32 - 1) {
        let powers: Vec<f64> = (0..D - 1)
            .map(|_| {
                let power = (at % grid) as f64 / grid as f64;
                at /= grid;
                power
            })
            .collect();
        let length = listed(rests, shaped(rests, units, &powers), 1e-9).len();
        least = least.min(length);
        most = most.max(length);
    }
    [least, most]
}

/// Measured: the shortest and longest list over 4,096 window shapes in
/// three rests and 13,824 in four. The longest found is a lower bound on
/// the bound the unit argument proves, not that bound.
#[test]
fn the_readings_list_stays_short_over_a_grid_of_window_shapes() {
    assert_eq!(over_shapes(HEPTAGON, &HEPTAGON_UNITS, 64), [7, 9]);
    assert_eq!(over_shapes(four_rests(), &FOUR_UNITS, 24), [15, 27]);
}

/// The cover's own windows are not typical shapes: the turn's side is the
/// whole number one, so a step and that step plus one fit from boxes that
/// meet exactly. At 2, 4 and 8 dots the heptagon list is shorter than at
/// any shape of the grid above, and a turn's side a thousandth off either
/// way lengthens it.
#[test]
fn a_whole_turn_side_shortens_the_heptagon_list() {
    for (k, want) in [(1, [8, 6, 7]), (2, [8, 6, 7]), (3, [7, 6, 7])] {
        let side = sides(HEPTAGON, 1 << k);
        let length = |turn| listed(HEPTAGON, [turn, side[1], side[2]], 1e-9).len();
        assert_eq!([0.999, 1.0, 1.001].map(length), want, "2^{k}");
    }
}

/// The walk on the listed steps deals what the search and sort find, and
/// the search finds what a plain search of a box of coefficients finds.
#[test]
fn the_readings_walk_deals_what_search_and_sort_find() {
    fn agree<const D: usize>(rests: [f64; D], count: usize) {
        let (width, below) = window(rests, count);
        let side: [f64; D] = core::array::from_fn(|r| if r == 0 { 1.0 } else { width });
        let offset: [f64; D] = core::array::from_fn(|r| if r == 0 { 0.5 } else { below });
        let list = steps(rests, count);
        let sorted = dealt(rests, count);
        let (mut whole, mut read) = sorted[0];
        for (n, &(want, _)) in sorted.iter().enumerate() {
            assert_eq!(whole, want, "{D} rests, {count}: dot {n}");
            let (step, adds) = list
                .iter()
                .find(|(_, adds)| {
                    (0..D - 1).all(|r| (0.0..side[r]).contains(&(read[r] + offset[r] + adds[r])))
                })
                .unwrap();
            for r in 0..D {
                whole[r] += step[r];
                read[r] += adds[r];
            }
        }
    }
    fn plain<const D: usize>(rests: [f64; D], count: usize, span: i64) {
        let (width, below) = window(rests, count);
        let mut found = Vec::new();
        let mut whole = [-span; D];
        'cells: loop {
            let read: [f64; D] = core::array::from_fn(|r| {
                whole
                    .iter()
                    .rev()
                    .fold(0.0, |sum, &a| sum * rests[r] + a as f64)
            });
            let fits = (-0.5..0.5).contains(&read[0])
                && (1..D - 1).all(|r| (-below..width - below).contains(&read[r]))
                && read[D - 1] >= 0.0;
            if fits {
                found.push((read[D - 1], whole));
            }
            for a in &mut whole {
                if *a < span {
                    *a += 1;
                    continue 'cells;
                }
                *a = -span;
            }
            break;
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ours: Vec<_> = dealt(rests, count)
            .into_iter()
            .map(|(whole, _)| whole)
            .collect();
        let theirs: Vec<_> = found
            .into_iter()
            .take(count)
            .map(|(_, whole)| whole)
            .collect();
        assert_eq!(ours, theirs, "{D} rests, {count}");
    }
    for count in [1, 2, 10, 100, 1_000, 4_096] {
        agree(four_rests(), count);
        agree(HEPTAGON, count);
    }
    plain(four_rests(), 20, 30);
    plain(HEPTAGON, 300, 60);
}
