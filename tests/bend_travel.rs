//! How far points travel while a bend closes a shape. Each bend is measured
//! against the straight-line move between the same end places, which is
//! the least any motion can travel, and against another closed-form motion
//! that holds every share in every frame. The alternatives lower mean
//! squared speed for roll, cap and fill. Fill already travels straight.
//! The fan resting on its inner edge costs more by both measures.

#[path = "travel/acquisition.rs"]
mod acquisition;
#[path = "travel/band_floor.rs"]
mod band_floor;
#[path = "travel/cloud_clock.rs"]
mod cloud_clock;
#[path = "motions/geometry.rs"]
mod geometry;
#[path = "travel/labelled_turn.rs"]
mod labelled_turn;
#[path = "travel/rebound.rs"]
mod rebound;
#[path = "travel/rim_pace.rs"]
mod rim_pace;
#[path = "travel/solids.rs"]
mod solids;

use geometry::{Point, at, distance};
use morph::LogScale;
use morph::cut::transport;
use morph::experimental::arc::warped_fraction;
use morph::experimental::bend::{Bend, fill_amount, leg_durations};
use std::f64::consts::{FRAC_1_PI, PI};

/// The sphere's radius, `1/√π`, half that of the disk of area 4.
const SPHERE: f64 = 0.564_189_583_547_756_3;

/// Midpoints of `n` equal steps of each share in `vary`, the other shares
/// at `rest`. Shares are fractions of length, area or volume, so equal
/// steps weigh every point by its measure.
fn grid(vary: &[usize], n: usize, rest: Point) -> Vec<Point> {
    let mut out = vec![rest];
    for &k in vary {
        out = out
            .iter()
            .flat_map(|&point| {
                (0..n).map(move |i| {
                    let mut point = point;
                    point[k] = (i as f64 + 0.5) / n as f64;
                    point
                })
            })
            .collect();
    }
    out
}

/// The mean path length and mean summed squared speed of the points
/// `shares` moved by `place` from time 0 to 1 in `steps` equal steps.
fn travel(shares: &[Point], steps: usize, place: impl Fn(Point, f64) -> Point) -> [f64; 2] {
    let mut sums = [0.0; 2];
    for &shares in shares {
        let mut last = place(shares, 0.0);
        for step in 1..=steps {
            let next = place(shares, step as f64 / steps as f64);
            let moved = distance(next, last);
            sums[0] += moved;
            sums[1] += moved * moved * steps as f64;
            last = next;
        }
    }
    sums.map(|sum| sum / shares.len() as f64)
}

/// The straight-line move between the bend's end places.
fn straight(bend: Bend, shares: &[Point]) -> [f64; 2] {
    travel(shares, 1, |shares, t| {
        let (from, to) = (at(bend, shares, 0.0), at(bend, shares, 1.0));
        [0, 1, 2].map(|k| from[k] + t * (to[k] - from[k]))
    })
}

/// The height of the rolled segment's centroid, `(1 − sinc πa)/(πa)`.
fn roll_centroid(amount: f64) -> f64 {
    let k = PI * amount;
    if k < 1e-4 {
        k / 6.0
    } else {
        (1.0 - k.sin() / k) / k
    }
}

/// The height of the resting fan's centroid: the annular sector of
/// half-angle `k = πa` and radii `rᵢ < rₒ` has its centroid `2(rₒ³ − rᵢ³)
/// sin k / (3k(rₒ² − rᵢ²))` beyond its center, which sits `rᵢ` below the
/// inner edge's midpoint at depth `1 − a`.
fn fan_centroid(amount: f64) -> f64 {
    if amount == 0.0 || amount == 1.0 {
        return 0.0;
    }
    let k = PI * amount;
    let inner = (1.0 - amount) / k;
    let outer = (inner * inner + 4.0 / k).sqrt();
    let reach = 2.0 * (outer * outer + outer * inner + inner * inner) / (3.0 * (outer + inner));
    reach * k.sin() / k - inner - (1.0 - amount)
}

/// The roll moved down so its centroid travels `λ` of the way from the
/// roll's own path to the straight uniform one.
fn lowered_roll(lambda: f64) -> impl Fn(Point, f64) -> Point {
    move |shares, t| {
        let mut point = at(Bend::Roll, shares, t);
        point[1] -= lambda * (roll_centroid(t) - t * FRAC_1_PI);
        point
    }
}

/// The fan with its inner edge's midpoint running straight to the center:
/// the library's frames, which keep their centroid at the origin, moved
/// back up by the resting centroid.
fn resting_fan(shares: Point, t: f64) -> Point {
    let mut point = at(Bend::Fan, shares, t);
    point[2] += fan_centroid(t);
    point
}

/// The cap run by `1 − (1 − t)^1.4`, moved down so its centroid, at
/// `amount/√π` above the foot, rises uniformly.
fn eased_cap(shares: Point, t: f64) -> Point {
    let amount = 1.0 - (1.0 - t).powf(1.4);
    let mut point = at(Bend::Cap, shares, amount);
    point[1] -= (amount - t) * SPHERE;
    point
}

/// The fill run so the hollow's area, not its radius, shrinks uniformly.
fn eased_fill(shares: Point, t: f64) -> Point {
    at(Bend::Fill, shares, 1.0 - (1.0 - t).sqrt())
}

#[test]
fn a_speed_limit_survives_a_change_of_units_and_a_stop() {
    for unit in [1e-250, 1.0, 1e250] {
        let legs = [(unit, unit), (0.0, 0.0), (0.25 * unit, unit)];
        let [first, stop, last] = leg_durations(&legs, 4.0 * unit).unwrap();
        assert_eq!(stop, 0.0);
        assert!((first - 0.75).abs() < 1e-14 && (last - 0.25).abs() < 1e-14);
    }
    // Even marks with no weight in the mean must respect the ceiling.
    let legs = [(1.0, 1.0), (0.0, 3.0)];
    assert_eq!(leg_durations(&legs, 6.0), Some([0.5, 0.5]));
    assert_eq!(leg_durations(&[(0.0, 0.0); 2], 1.0), Some([0.5; 2]));
    assert_eq!(
        leg_durations(&[(0.0, 1.0), (0.0, 3.0)], 8.0),
        Some([0.25, 0.75])
    );
    assert_eq!(leg_durations(&[], 1.0), None);
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert_eq!(leg_durations(&legs, bad), None);
        assert_eq!(leg_durations(&[(bad, 1.0)], 2.0), None);
        assert_eq!(leg_durations(&[(1.0, bad)], 2.0), None);
        assert_eq!(fill_amount(0.5, bad), None);
        assert_eq!(fill_amount(bad, 1.0), None);
    }
    assert_eq!(leg_durations(&[(2.0, 1.0)], 3.0), None);
    assert_eq!(leg_durations(&[(0.0, 0.0)], 0.0), None);
    assert_eq!(leg_durations(&[(1.0, 1.0), (0.0, 1e-250)], 1e250), None);
}

#[test]
fn a_speed_limit_prices_simultaneous_motion_not_just_totals() {
    // Two dots each travel one unit along perpendicular axes.
    assert_eq!(leg_durations(&[(1.0, 1.0)], 1.0), Some([1.0]));
    assert_eq!(leg_durations(&[(0.5_f64.sqrt(), 1.0); 2], 1.0), None);

    // One, four, then all nine dots move a unit. Check the active ceiling
    // against every feasible allocation of twenty ticks, in both orders.
    for counts in [[1, 4, 9], [9, 4, 1]] {
        let legs = counts.map(|n| ((f64::from(n) / 9.0).sqrt(), 1.0));
        assert_eq!(leg_durations(&legs, 3.0), Some([1.0 / 3.0; 3]));
        let times = leg_durations(&legs, 4.0).unwrap();
        assert!((times.iter().sum::<f64>() - 1.0).abs() < 1e-14);
        assert!(times.iter().all(|&t| t >= 0.25));
        let cost = |d: [f64; 3]| (0..3).map(|i| f64::from(counts[i]) / d[i]).sum::<f64>();
        let mut best = f64::INFINITY;
        for a in 5..=10 {
            for b in 5..=15 - a {
                best = best.min(cost([a, b, 20 - a - b].map(|n| f64::from(n) / 20.0)));
            }
        }
        assert!((cost(times) - best).abs() < 1e-12 && best < cost([1.0 / 3.0; 3]));
    }
}

#[test]
fn fill_clock_bounds_every_layer_and_reaches_the_limit() {
    assert_eq!(fill_amount(0.5, SPHERE.next_down()), None);
    assert_eq!(fill_amount(1.0_f64.next_up(), SPHERE), None);
    for t in [0.0, 1e-20, 0.4, 1.0] {
        assert_eq!(fill_amount(t, SPHERE), Some(t));
    }
    assert_eq!(fill_amount(1e-20, f64::MAX), Some(5e-21));
    assert_eq!(fill_amount(1.0, f64::MAX), Some(1.0));
    for floor in [1.0_f64, 0.75, 0.5, 0.125] {
        let join = (1.0 - floor * floor).sqrt();
        for v in [0.0, 0.001, 0.5, 1.0] {
            let place = |t| at(Bend::Fill, [0.25, 0.75, v], t);
            for reverse in [false, true] {
                let elapsed = |t: f64| if reverse { 1.0 - t } else { t };
                let mut amount = fill_amount(elapsed(0.0), SPHERE / floor).unwrap();
                assert_eq!(place(amount), place(elapsed(0.0)));
                for i in 1..=128 {
                    let t = f64::from(i) / 128.0;
                    let next = fill_amount(elapsed(t), SPHERE / floor).unwrap();
                    let speed = 128.0 * distance(place(amount), place(next));
                    assert!(speed <= SPHERE / floor + 1e-10);
                    if v == 0.0 && elapsed(t).min(elapsed(t - 1.0 / 128.0)) >= join {
                        assert!((speed - SPHERE / floor).abs() < 1e-10);
                    }
                    assert!(if reverse {
                        next < amount
                    } else {
                        next > amount
                    });
                    amount = next;
                }
                assert_eq!(place(amount), place(elapsed(1.0)));
            }
        }
    }
}

#[test]
fn fill_clock_keeps_the_last_hollow_until_closure() {
    let last = 1.0_f64.next_down();
    let gap = 1.0 - last;
    let inner = |amount| at(Bend::Fill, [0.25, 0.75, 0.0], amount);
    // The first two ceilings leave the area clock active until the end
    // of representable time. The third puts the last instant on the cap.
    for floor in [gap, 0.75 * gap, (2.0 * gap).sqrt()] {
        let mut previous = 0.0;
        for t in [last.next_down(), last, 1.0] {
            let amount = fill_amount(t, SPHERE / floor).unwrap();
            assert!(amount > previous && amount <= 1.0);
            // At these scales the first correction to the squared hollow
            // is m²/4; the neglected O(gap²) is below one ulp of amount.
            let left = 1.0 - t;
            let radius = if left <= floor * floor / 2.0 {
                left / floor
            } else {
                (left - floor * floor / 4.0).sqrt()
            };
            assert!((distance(inner(amount), inner(1.0)) - SPHERE * radius).abs() < 1e-15);
            previous = amount;
        }
        assert_eq!(previous, 1.0);
    }
}

#[test]
fn fill_clock_distinguishes_the_branch_at_the_last_two_instants() {
    let last = 1.0_f64.next_down();
    let scale = f64::from(1 << 28);
    for (a, penultimate, final_open) in [
        (3.0, 3.70..3.72, 2.39..2.41), // Area at both.
        (5.0, 3.11..3.13, 1.59..1.61), // Area, then speed cap.
        (6.0, 2.66..2.68, 1.32..1.35), // Speed cap at both.
    ] {
        let limit = SPHERE * scale / a;
        for (t, expected) in [(last.next_down(), penultimate), (last, final_open)] {
            let hollow = (1.0 - fill_amount(t, limit).unwrap()) * scale;
            // Bounds enclose the analytic branches in scaled radius units. At
            // a=3, rounding the join to t=last wrongly selects a hollow of 8/3.
            // The unused branch cannot land in any of these intervals.
            assert!(
                expected.contains(&hollow),
                "a={a}, t={t:?}, hollow={hollow}"
            );
        }
        assert_eq!(fill_amount(1.0, limit), Some(1.0));
    }
}

#[test]
fn fill_clock_switch_keeps_the_inner_radius_on_both_sides() {
    // R/V = 2^-25. The exact switch is between 1 - 5·2^-53 and
    // 1 - 4·2^-53. Round 1-b from the two analytic radius branches
    // at 100 decimal digits; choosing the other branch at n=5
    // gives 1 - 5·2^-28, which is outside the comparison tolerance.
    let limit = SPHERE * f64::from(1 << 25);
    let inner = |amount| at(Bend::Fill, [0.25, 0.75, 0.0], amount);
    let closed = inner(1.0);
    for (n, expected) in [
        (5, 0.999_999_981_749_879_3),
        (4, 0.999_999_985_098_838_8),
        (1, 0.999_999_996_274_709_7),
        (0, 1.0),
    ] {
        let remaining = f64::from(n) * (1.0 - 1.0_f64.next_down());
        let amount = fill_amount(1.0 - remaining, limit).unwrap();
        assert!((amount - expected).abs() <= f64::EPSILON);
        let radius = distance(inner(amount), closed);
        assert!((radius - SPHERE * (1.0 - expected)).abs() <= SPHERE * f64::EPSILON);
        assert_eq!(radius == 0.0, n == 0);
    }
}

#[test]
fn fill_clock_has_less_than_one_percent_excess_for_every_limit() {
    // Enclose the two increasing roots sqrt(g/(b R²)) and (2/3)sqrt(b)
    // on each closed interval by integer endpoints in units of 1/S.
    const N: u128 = 1024;
    const S: u128 = 100_000;
    let mut lower = [0, 0];
    let mut halves = [0, 0];
    for i in 1..=N {
        let p = i.pow(3) + 3 * i * i * N + 6 * i * N * N + 5 * N.pow(3);
        let d = N * N + N * i + i * i;
        let roots = [
            (S * S * 3 * N * i * i * p / (5 * d.pow(3))).isqrt(),
            (S * S * 4 * i / (9 * N)).isqrt(),
        ];
        let gap = 1 + roots[0]
            .saturating_sub(lower[1])
            .max(roots[1].saturating_sub(lower[0]));
        halves[usize::from(i > N / 2)] += gap * gap;
        lower = roots;
    }
    assert!(2000 * (halves[0] + halves[1]) < 3 * N * S * S);
    assert!(1000 * halves[1] < N * S * S);
}

#[test]
fn fill_clock_spends_more_time_on_the_first_half_of_the_route() {
    // Measure actual chords on each leg independently of the integrated law.
    const N: usize = 96;
    let step = 1.0 / N as f64;
    let mut length = [0.0; 2];
    let mut cost = [0.0; 2];
    // Compare radius, area, volume and the area clock limited to 2R.
    let mut legs = [(0.0, 0.0); N];
    let mut prices = [0.0; 4];
    for (i, leg_motion) in legs.iter_mut().enumerate() {
        let t = i as f64 * step;
        let next = (i + 1) as f64 * step;
        let b = 1.0 - (t + next) / 2.0;
        let g = 0.6 * SPHERE.powi(2) * b.powi(3) * (b.powi(3) + 3.0 * b * b + 6.0 * b + 5.0)
            / (1.0 + b + b * b).powi(3);
        let dz = step * g.sqrt();
        let leg = usize::from(i >= N / 2);
        length[leg] += dz;
        let chord_squared = |v| {
            let position = |t| at(Bend::Fill, [0.25, 0.75, v], t);
            distance(position(t), position(next)).powi(2)
        };
        // Resolve the inner layers on a radius grid, weighting by depth width.
        let mean = (0..N)
            .map(|j| {
                let r = (j as f64 + 0.5) * step;
                let width = step * (3.0 * r * r + 0.25 * step * step);
                width * chord_squared(r.powi(3))
            })
            .sum::<f64>();
        cost[leg] += mean / dz;
        *leg_motion = (mean.sqrt(), SPHERE * step);
        let remaining = |b: f64| {
            let k = 1.0 + 0.75_f64.sqrt();
            let clipped = if k * b <= 0.5 {
                0.5 * b
            } else {
                (k * b * b + 0.25 / k) / 2.0
            };
            [b, b * b, b.powi(3), clipped]
        };
        let a = remaining(1.0 - t);
        let b = remaining(1.0 - next);
        for j in 0..4 {
            prices[j] += mean / (a[j] - b[j]);
        }
        if i == N - 1 {
            // This last step alone costs the centre label more than the
            // entire original constant-radius-speed trip.
            assert!(chord_squared(0.0) * length.iter().sum::<f64>() / dz > SPHERE.powi(2));
        }
    }
    let [radius, eased, volume, clipped] = prices;
    let best = leg_durations(&legs, 2.0 * SPHERE).unwrap();
    let bounded: f64 = legs.iter().zip(best).map(|((r, _), t)| r * r / t).sum();
    assert!(eased < bounded && bounded < clipped && clipped < volume && volume < radius);
    assert!((clipped / radius - 0.81).abs() < 0.001);
    for (cost, expected) in prices.into_iter().zip([0.1372, 0.1055, 0.1333, 0.1112]) {
        assert!((cost / SPHERE.powi(2) - expected).abs() < 0.0002);
    }
    let [ab, bc] = length;
    let arrival = ab / (ab + bc);
    let energy = |u: f64| cost[0] * ab / u + cost[1] * bc / (1.0 - u);
    assert!(arrival > 0.5);
    assert!(energy(arrival) < eased && energy(arrival) < energy(0.5));
    for u in [0.5, arrival] {
        let expected = (ab + bc).powi(2) + (ab - u * (ab + bc)).powi(2) / (u * (1.0 - u));
        assert!((energy(u) / expected - 1.0).abs() < 0.002);
    }
}

#[test]
fn keeping_a_displayed_tilt_costs_only_its_departure_from_the_free_turn() {
    // Circle to disk, J normalized by its initial value. Integrate the
    // actual turned increments independently of the appointment price.
    let k = (2.0 * PI).sqrt();
    let turn = |t: f64| {
        let (s, c) = (PI * t / 2.0).sin_cos();
        (k * s).atan2(c)
    };
    let end = PI / 2.0;
    for t in [0.25, 0.5, 0.75] {
        let free = turn(t);
        for pin in [free, t * end] {
            let mut cost = 0.0;
            for (a, b, angle) in [(0.0, t, pin), (t, 1.0, end - pin)] {
                let rate = angle / (turn(b) - turn(a));
                let dt = (b - a) / 512.0;
                for i in 0..512 {
                    let x = a + f64::from(i) * dt;
                    let (s, c) = (end * (x + dt / 2.0)).sin_cos();
                    let delta = rate * (turn(x + dt) - turn(x));
                    cost += (c * c + k * k * s * s) * delta * delta / dt;
                }
            }
            let u = free / end;
            let expected = k * (end * end + (pin - free).powi(2) / (u * (1.0 - u)));
            assert!((cost / expected - 1.0).abs() < 1e-5);
        }
    }
}

#[test]
fn seam_labels_do_not_travel_at_the_mean_cost() {
    let disk = 2.0 * SPHERE;
    // Stop short of closure to compare finite integrals even on the rim.
    // Under t = end * u, length is unchanged and energy picks up a factor end.
    for (s, end) in [(0.0_f64, 1.0), (0.5, 1.0), (1.0, 0.75), (1.0, 0.99)] {
        let [length, energy] = travel(&[[0.25, s, 0.0]], 2000, |p, u| at(Bend::Cap, p, end * u));
        let v = s.sqrt();
        assert!((length - disk * v * (end * v).asin()).abs() < 1e-6);
        assert!((energy / end - disk * disk * s * v * (end * v).atanh()).abs() < 3e-5);
    }
    let inner = [[0.25, 0.5, 0.0]];
    for end in [0.75_f64, 0.99] {
        let run = |ease| {
            travel(&inner, 2000, |p, u| {
                if ease {
                    eased_fill(p, end * u)
                } else {
                    at(Bend::Fill, p, end * u)
                }
            })
        };
        let [length, energy] = run(false);
        assert!((length - SPHERE * end).abs() < 1e-10);
        assert!((energy / end - SPHERE * SPHERE * end).abs() < 1e-10);
        let [length, energy] = run(true);
        assert!((length - SPHERE * (1.0 - (1.0 - end).sqrt())).abs() < 1e-10);
        assert!((energy / end + SPHERE * SPHERE * (-end).ln_1p() / 4.0).abs() < 3e-6);
    }
    let mid = [[0.5; 3]];
    assert_eq!(travel(&mid, 2, |p, t| at(Bend::Roll, p, t)), [0.0; 2]);
    assert!(travel(&mid, 2, lowered_roll(0.3))[0] > 0.0);
}

#[test]
fn closing_bends_join_only_in_their_last_frame_and_only_where_forced() {
    let top = [0.0, 2.0 * SPHERE, 0.0];
    for amount in [0.5, 0.9, 0.99, 1.0] {
        let closed = amount == 1.0;
        // The far edges of the roll, tube and fan meet only at the end. The
        // cap's two edges are the disk's seam radius and stay joined.
        for bend in [Bend::Roll, Bend::Tube, Bend::Fan, Bend::Cap] {
            for up in [0.25, 0.75] {
                let gap = distance(
                    at(bend, [0.0, up, 0.0], amount),
                    at(bend, [1.0, up, 0.0], amount),
                );
                assert_eq!(
                    gap < 1e-12,
                    closed || bend == Bend::Cap,
                    "{bend:?} {amount} {gap}"
                );
            }
        }
        // The fan's inner edge, the cap's rim and the fill's hollow each
        // shrink to one point only at the end: the disk's center, the
        // sphere's top and the ball's center.
        for (bend, edge, point) in [
            (Bend::Fan, [0.0, 0.0, 0.0], [0.0; 3]),
            (Bend::Cap, [0.0, 1.0, 0.0], top),
            (Bend::Fill, [0.0, 0.3, 0.0], [0.0, SPHERE, 0.0]),
        ] {
            for across in [0.2, 0.7] {
                let mut shares = edge;
                shares[0] = across;
                let off = distance(at(bend, shares, amount), point);
                assert_eq!(off < 1e-12, closed, "{bend:?} {amount} {across} {off}");
            }
        }
    }
    // The tube's seam is one straight generator, as long as the cylinder.
    let ends = [0.0, 1.0].map(|up| at(Bend::Tube, [0.0, up, 0.0], 1.0));
    assert!((distance(ends[0], ends[1]) - 2.0).abs() < 1e-15);
    assert!(
        ends.iter()
            .all(|end| end[0].abs() < 1e-15 && (end[1] - 2.0 * FRAC_1_PI).abs() < 1e-15)
    );
}

#[test]
fn share_holding_alternatives_beat_the_roll_cap_and_fill_but_not_the_fan() {
    let line = grid(&[0], 1000, [0.5; 3]);
    let sheet = grid(&[0, 1], 64, [0.5; 3]);
    // The cap and the fill turn nothing about their axis, so a point's
    // travel does not depend on its first share, nor the fill's on its
    // second.
    let ring = grid(&[1], 400, [0.3, 0.5, 0.5]);
    let depth = grid(&[2], 1000, [0.3, 0.6, 0.5]);
    let steps = 200;
    let roll = travel(&line, steps, |u, t| at(Bend::Roll, u, t));
    let fill = travel(&depth, steps, |u, t| at(Bend::Fill, u, t));
    // Mean path length and summed squared speed: the bend, the straight
    // line and a motion that holds every share, each against its table
    // entry, and whether the bend is the one of the two that travels less.
    let rows = [
        (
            Bend::Roll,
            [
                roll,
                straight(Bend::Roll, &line),
                travel(&line, steps, lowered_roll(0.3)),
            ],
            [[0.496, 0.436], [0.444, 1.0 / 3.0], [0.493, 0.422]],
            false,
        ),
        (
            Bend::Fan,
            [
                travel(&sheet, steps, |u, t| at(Bend::Fan, u, t)),
                straight(Bend::Fan, &sheet),
                travel(&sheet, steps, resting_fan),
            ],
            [[1.049, 1.608], [0.814, 0.824], [1.065, 1.676]],
            true,
        ),
        (
            Bend::Cap,
            [
                travel(&ring, steps, |u, t| at(Bend::Cap, u, t)),
                straight(Bend::Cap, &ring),
                travel(&ring, steps, eased_cap),
            ],
            [[0.680, 0.734], [0.650, 0.594], [0.676, 0.650]],
            false,
        ),
        (
            Bend::Fill,
            [
                fill,
                straight(Bend::Fill, &depth),
                travel(&depth, steps, eased_fill),
            ],
            [[0.141, 0.0437], [0.141, 0.0318], [0.141, 0.0336]],
            false,
        ),
    ];
    assert_travel_table(&rows, fill);
    assert_straight_shares_break(&line);
    assert_centroids(&line, &ring, steps, roll);
}

type TravelRow = (Bend, [[f64; 2]; 3], [[f64; 2]; 3], bool);

fn assert_travel_table(rows: &[TravelRow], fill: [f64; 2]) {
    for &(bend, [moved, line, held], table, least) in rows {
        for (measured, entry) in [moved, line, held].iter().zip(table) {
            for k in 0..2 {
                let off = (measured[k] / entry[k] - 1.0).abs();
                assert!(off < 2e-3, "{bend:?} {measured:?} {entry:?}");
            }
        }
        // Of the bend and the other motion that holds every share, one
        // travels less on average by both measures, except along the
        // fill's paths, which are already the straight ones.
        let (less, more) = if least { (moved, held) } else { (held, moved) };
        assert!(less[1] < more[1], "{bend:?}");
        if bend == Bend::Fill {
            assert!((moved[0] - line[0]).abs() < 1e-12 && (held[0] - line[0]).abs() < 1e-12);
        } else {
            assert!(less[0] < more[0], "{bend:?}");
        }
    }
    // Closed forms: the straight roll's summed squared speed is 1/3, and
    // the fill moves each point straight in along its radius, a mean of a
    // quarter of the sphere's radius, with summed squared speed at least
    // a tenth of its square. The cube root's slope at the center limits
    // the midpoint sums to about 4e-6.
    assert!((rows[0].1[1][1] - 1.0 / 3.0).abs() < 1e-6);
    assert!((fill[0] - SPHERE / 4.0).abs() < 1e-5);
    assert!((rows[3].1[1][1] - SPHERE * SPHERE / 10.0).abs() < 1e-5);
}

fn assert_straight_shares_break(line: &[Point]) {
    // No straight move holds its shares. Halfway the straight roll's point
    // with share u moves at |cos(π(2u − 1)/2)| per unit of its line's
    // length, so the frame is 4/π long instead of 2. The straight fan, cap
    // and fill spread their area or volume unevenly across the frame.
    let h = 1e-6;
    let halfway = |bend: Bend, shares: Point| {
        let (from, to) = (at(bend, shares, 0.0), at(bend, shares, 1.0));
        [0, 1, 2].map(|k| (from[k] + to[k]) / 2.0)
    };
    let rate = |bend: Bend, shares: Point, k: usize| {
        let (mut up, mut down) = (shares, shares);
        up[k] += h;
        down[k] -= h;
        let (p, q) = (halfway(bend, up), halfway(bend, down));
        [0, 1, 2].map(|axis| (p[axis] - q[axis]) / (2.0 * h))
    };
    let length: f64 = line
        .iter()
        .map(|&u| distance(rate(Bend::Roll, u, 0), [0.0; 3]) / line.len() as f64)
        .sum();
    assert!((length - 4.0 / PI).abs() < 1e-6, "{length}");
    let cross = |u: Point, v: Point| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    for bend in [Bend::Fan, Bend::Cap, Bend::Fill] {
        let measure = |shares: Point| {
            let swept = cross(rate(bend, shares, 0), rate(bend, shares, 1));
            if bend == Bend::Fill {
                let deep = rate(bend, shares, 2);
                swept
                    .iter()
                    .zip(deep)
                    .map(|(a, b)| a * b)
                    .sum::<f64>()
                    .abs()
            } else {
                distance(swept, [0.0; 3])
            }
        };
        let spread: Vec<f64> = [[0.5, 0.5, 0.5], [0.1, 0.9, 0.9], [0.3, 0.2, 0.1]]
            .map(measure)
            .to_vec();
        let (least, most) = spread
            .iter()
            .fold((f64::MAX, 0.0f64), |(lo, hi), &m| (lo.min(m), hi.max(m)));
        assert!(most > 1.15 * least, "{bend:?} {spread:?}");
    }
}

fn assert_centroids(line: &[Point], ring: &[Point], steps: usize, roll: [f64; 2]) {
    // The tube travels exactly as the roll: its second share only rides
    // along the axis.
    let tube = travel(&grid(&[0], 1000, [0.5, 0.3, 0.5]), steps, |u, t| {
        at(Bend::Tube, u, t)
    });
    assert!((tube[0] - roll[0]).abs() < 1e-12 && (tube[1] - roll[1]).abs() < 1e-12);

    // Moving the roll so its centroid rises uniformly saves exactly the
    // centroid's squared speed beyond uniform, and costs path length.
    let uniform = travel(line, steps, lowered_roll(1.0));
    let excess: f64 = (1..=steps)
        .map(|step| {
            let (from, to) = ((step - 1) as f64 / steps as f64, step as f64 / steps as f64);
            let rise = roll_centroid(to) - roll_centroid(from) - FRAC_1_PI / steps as f64;
            rise * rise * steps as f64
        })
        .sum();
    assert!(
        (roll[1] - uniform[1] - excess).abs() < 1e-5,
        "{roll:?} {uniform:?} {excess}"
    );
    assert!((excess - 0.02747).abs() < 1e-5 && (uniform[0] - 0.504).abs() < 1e-3);
    assert!((fan_centroid(0.5) + 0.106).abs() < 5e-4);

    // The closed-form centroids: the roll's and the cap's against their
    // frames, and the fan's at the origin.
    let fine = grid(&[0, 1], 200, [0.5; 3]);
    for t in [0.25, 0.5, 0.75] {
        let mean = |shares: &[Point], k: usize, place: &dyn Fn(Point) -> Point| {
            shares.iter().map(|&u| place(u)[k]).sum::<f64>() / shares.len() as f64
        };
        let rolled = mean(line, 1, &|u| at(Bend::Roll, u, t)) - roll_centroid(t);
        let fanned = mean(&fine, 2, &|u| at(Bend::Fan, u, t));
        let capped = mean(ring, 1, &|u| at(Bend::Cap, u, t)) - t * SPHERE;
        assert!(
            rolled.abs() < 1e-6 && fanned.abs() < 2e-5 && capped.abs() < 1e-12,
            "{t}: {rolled} {fanned} {capped}"
        );
    }
}

#[test]
fn sliding_the_rolls_shares_gains_travel_only_by_breaking_its_lengths() {
    let line = grid(&[0], 1000, [0.5; 3]);
    let steps = 200;
    let roll = travel(&line, steps, |u, t| at(Bend::Roll, u, t));
    // Slide every share along the roll by a warp that is the identity at
    // both ends: the circle warp fixing the seam, or the cut transport.
    let warped = |strength: f64| {
        move |u: Point, t: f64| {
            let warp = strength * (PI * t).sin();
            at(
                Bend::Roll,
                [warped_fraction(warp, 0.5, u[0]).unwrap(), 0.0, 0.0],
                t,
            )
        }
    };
    let cut = |strength: f64| {
        move |u: Point, t: f64| {
            let power = LogScale::from_factor((strength * (PI * t).sin()).exp()).unwrap();
            at(Bend::Roll, [transport(u[0], power).unwrap(), 0.0, 0.0], t)
        }
    };
    for strength in [-0.1, 0.1] {
        let transported = travel(&line, steps, cut(strength));
        assert!(
            transported[0] > roll[0] && transported[1] > roll[1],
            "{strength} {transported:?}"
        );
    }
    let slid = travel(&line, steps, warped(0.1));
    assert!(slid[0] < roll[0] && slid[1] < roll[1], "{slid:?} {roll:?}");
    assert!(
        (slid[0] - 0.490).abs() < 1e-3 && (slid[1] - 0.416).abs() < 1e-3,
        "{slid:?}"
    );
    // It does so by stretching lengths: halfway, where the warp is 0.1,
    // the length per share runs from 2·0.9/1.1 to 2·1.1/0.9, not 2.
    let h = 1e-6;
    let length = |u: f64| {
        let place = warped(0.1);
        distance(place([u + h, 0.0, 0.0], 0.5), place([u - h, 0.0, 0.0], 0.5)) / (2.0 * h)
    };
    let lengths: Vec<f64> = (1..100).map(|i| length(f64::from(i) / 100.0)).collect();
    let (least, most) = lengths
        .iter()
        .fold((f64::MAX, 0.0f64), |(lo, hi), &l| (lo.min(l), hi.max(l)));
    assert!(
        (least - 1.8 / 1.1).abs() < 2e-3 && (most - 2.2 / 0.9).abs() < 2e-3,
        "{least} {most}"
    );
    // Holding every share instead and lowering the roll saves more squared
    // speed than the warp does.
    let uniform = travel(&line, steps, lowered_roll(1.0));
    assert!(uniform[1] < slid[1]);
}
