//! Which ordered surface/bulk pairs can the straight shell profile hold?
//!
//! With first exterior share `u` and first bulk share `v`, the profile
//! `c(X) = u + 4(v-u)(1 - X^(1/3))` runs from `4v-3u` at the centre to `u` at
//! the exterior, so it is a legal fraction iff `0 <= 4v-3u <= 1`. The quadratic
//! profile `a + (u-a)X^2` with `a = (3v-u)/2` integrates to the same `v`.
//! `--handoff` chooses marked trials when reciprocal choices are unknown.
//! `--order` uses only bounds on a marked midpoint and a tagged end.
use morph::{
    cubic::{CubicStep, Orientation},
    split,
};

/// First shares `x = 1/(1+m)` of the five stations in both orientations,
/// sorted, with the shared unity value once.
fn shares() -> Vec<(i8, Orientation, f64)> {
    let mut out: Vec<_> = (-2..=2)
        .flat_map(|q| {
            [Orientation::Forward, Orientation::Reciprocal].map(|o| {
                let scale = CubicStep::new(f64::from(q), o).unwrap().scale();
                (q, o, split::shares(scale)[1])
            })
        })
        .collect();
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out.dedup_by(|a, b| a.2 == b.2);
    out
}

fn centre(u: f64, v: f64) -> f64 {
    4. * v - 3. * u
}

// A trial starts on a fresh unit interval. Its first endpoint moves
// (1 - signed margin)/2. The two possible readings are `width` apart.
struct Trial {
    end: usize,
    width: f64,
}

impl Trial {
    fn bands(&self, error: f64) -> [[f64; 2]; 2] {
        [-self.width, self.width].map(|w| {
            let travel = (1. + w) / 2.;
            [travel - error, travel + error]
        })
    }

    fn distinguishable(&self, error: f64) -> bool {
        let [[_, hi], [lo, _]] = self.bands(error);
        // Refuse a mathematical tie even if rounding opens a gap, and vice versa.
        self.width > 2. * error && hi < lo
    }

    fn reverses(&self, travel: f64, error: f64) -> Result<bool, &'static str> {
        match self.bands(error).map(|[a, b]| (a..=b).contains(&travel)) {
            [true, false] => Ok(false),
            [false, true] => Ok(true),
            _ => Err("reading outside both predicted bands"),
        }
    }
}

enum Plan {
    Collapsed,
    Unresolved(usize),
    Trials(Vec<Trial>),
}

fn charge(leg: &str) -> Result<i8, &'static str> {
    match leg.parse() {
        Ok(q @ -2..=2) => Ok(q),
        _ => Err("expected comma-separated integer charges in -2..=2"),
    }
}

fn plan(route: &str, error: f64) -> Result<Plan, &'static str> {
    if !error.is_finite() || error < 0. {
        return Err("expected a finite nonnegative error");
    }
    let mut trials = Vec::new();
    let mut block = Trial { end: 0, width: 1. };
    let mut outcome = None;
    for (i, leg) in route.split(',').enumerate() {
        let q = charge(leg)?;
        if q == 0 {
            outcome = Some(Plan::Collapsed);
        }
        if outcome.is_some() {
            continue; // Still validate every charge; unity overrides an earlier weak leg.
        }
        let step = CubicStep::new(f64::from(q), Orientation::Forward).unwrap();
        let gain = split::margin(step.scale()).abs();
        let end = i + 1;
        let extended = Trial {
            end,
            width: block.width * gain,
        };
        if extended.distinguishable(error) {
            block = extended;
        } else {
            let single = Trial { end, width: gain };
            if single.distinguishable(error) {
                trials.push(block);
                block = single;
            } else {
                outcome = Some(Plan::Unresolved(end));
            }
        }
    }
    if let Some(outcome) = outcome {
        return Ok(outcome);
    }
    trials.push(block);
    Ok(Plan::Trials(trials))
}

fn number(s: &str) -> Result<f64, &'static str> {
    s.parse::<f64>()
        .ok()
        .filter(|x| x.is_finite())
        .ok_or("expected a finite number")
}

// A, the original midpoint, B and the moved A on one visible screen line.
// Divide the projected odds by the midpoint's odds to cancel perspective.
fn reading(s: &str) -> Result<f64, &'static str> {
    let mut fields = s.split(',');
    let a = number(fields.next().unwrap())?;
    let t = if let Some(mid) = fields.next() {
        let m = number(mid)?;
        let b = number(fields.next().ok_or("expected A,M,B,P")?)?;
        let p = number(fields.next().ok_or("expected A,M,B,P")?)?;
        if fields.next().is_some() || !((a < m && m < b) || (a > m && m > b)) {
            return Err("expected A,M,B,P with the midpoint strictly inside the image");
        }
        let left = (p - a) / (m - a);
        let right = (b - p) / (b - m);
        left / (left + right)
    } else {
        a
    };
    if (0. ..=1.).contains(&t) {
        Ok(t)
    } else {
        Err("expected a finite travel fraction in [0,1]")
    }
}

fn handoff(mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    const USAGE: &str = "usage: oriented_shells --handoff ERROR Q,Q,... [TRAVEL | A,M,B,P]...";
    let error = number(&args.next().ok_or(USAGE)?)?;
    let route = args.next().ok_or(USAGE)?;
    match plan(&route, error)? {
        Plan::Collapsed => println!("ends coincide; no order to recover"),
        Plan::Unresolved(i) => println!("cannot guarantee order: resolve leg {i} more finely"),
        Plan::Trials(trials) => {
            let count = trials.len();
            println!("marked trials: {count}; reset to unit width for each");
            let mut reversed = false;
            let mut first = 1;
            let mut missing = false;
            for trial in trials {
                let [[a, b], [c, d]] = trial.bands(error);
                let end = trial.end;
                println!("legs {first}..={end}: keep [{a}, {b}], swap [{c}, {d}]");
                first = end + 1;
                if let Some(input) = args.next() {
                    let t = reading(&input)?;
                    let swap = trial.reverses(t, error)?;
                    println!("  travel {t}: {}", if swap { "swap" } else { "keep" });
                    reversed ^= swap;
                } else {
                    missing = true;
                }
            }
            if args.next().is_some() {
                return Err("more readings than trials");
            }
            let order = match (missing, reversed) {
                (true, _) => "order unknown: supply one reading per trial",
                (false, true) => "final order: B A",
                (false, false) => "final order: A B",
            };
            println!("{order}");
            return Ok(());
        }
    }
    if args.next().is_some() {
        return Err("no marked trial requested");
    }
    Ok(())
}

fn pixel_band(field: &str) -> Result<[f64; 2], &'static str> {
    let (lo, hi) = field.split_once(',').ok_or("expected low,high")?;
    let band = [number(lo)?, number(hi)?];
    if band[0] > band[1] {
        return Err("pixel bounds must be in increasing order");
    }
    Ok(band)
}

// Possibilities [keep, swap] for one observed component. A constant
// component must show coincidence; a varying one excludes equality.
fn allowed(
    direction: &str,
    [m0, m1]: [f64; 2],
    [p0, p1]: [f64; 2],
    collapsed: bool,
) -> Result<[bool; 2], &'static str> {
    match direction {
        "+" if !collapsed => Ok([p0 < m1, m0 < p1]),
        "-" if !collapsed => Ok([m0 < p1, p0 < m1]),
        "0" | "+" | "-" => Ok([p0 <= m1 && m0 <= p1; 2]),
        _ => Err("expected initial direction +, - or 0"),
    }
}

// Independent stages: an even number of swaps preserves the order.
fn transfer([keep, swap]: [bool; 2], [ab, ba]: [bool; 2]) -> [bool; 2] {
    [(keep && ab) || (swap && ba), (keep && ba) || (swap && ab)]
}

fn pixel_order(mut args: impl Iterator<Item = String>) -> Result<&'static str, &'static str> {
    const USAGE: &str = "usage: oriented_shells --order [Nx]Q,... DIR Mlo,Mhi Plo,Phi [then ...]";
    let mut order = [true, false];
    let mut collapsed = false;
    loop {
        let route = args.next().ok_or(USAGE)?;
        let (count, route) = match route.split_once('x') {
            Some((n, legs)) => {
                let count = n
                    .parse::<std::num::NonZeroU64>()
                    .map_err(|_| "expected a positive repetition count")?;
                (count.get(), legs)
            }
            None => (1, route.as_str()),
        };
        let mut unity = false;
        for leg in route.split(',') {
            unity |= charge(leg)? == 0;
        }
        collapsed |= unity;
        let (mut keep, mut swap) = (true, true);
        let mut direction = args.next().ok_or(USAGE)?;
        let more = loop {
            let m = pixel_band(&args.next().ok_or(USAGE)?)?;
            let p = pixel_band(&args.next().ok_or(USAGE)?)?;
            let [k, s] = allowed(&direction, m, p, unity)?;
            keep &= k;
            swap &= s;
            let Some(next) = args.next() else { break false };
            if next == "then" {
                break true;
            }
            direction = next;
        };
        // A repeated block uses the same hidden choice, not a fresh draw.
        if count % 2 == 0 {
            keep |= swap;
            swap = false;
        }
        order = transfer([keep, swap], order);
        if !more {
            break;
        }
    }
    match order {
        [false, false] => Err("no order fits the bounds and directions"),
        _ if collapsed => Ok("ends coincide; no order to recover"),
        [true, true] => Ok("order unknown: resolve the tag against the midpoint on another axis"),
        [true, false] => Ok("final order: A B"),
        [false, true] => Ok("final order: B A"),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if let Some(mode) = args.next() {
        let result = match mode.as_str() {
            "--handoff" => handoff(args),
            "--order" => pixel_order(args).map(|order| println!("{order}")),
            _ => Err("expected --handoff, --order or no arguments"),
        };
        if let Err(message) = result {
            eprintln!("{message}");
            std::process::exit(2);
        }
        return;
    }
    let s = shares();
    println!("surface \\ bulk centre value 4v-3u; * marks an illegal straight profile");
    for &(q, o, u) in &s {
        let row: Vec<String> = s
            .iter()
            .map(|&(_, _, v)| {
                let c = centre(u, v);
                format!("{c:+.4}{}", if (0. ..=1.).contains(&c) { ' ' } else { '*' })
            })
            .collect();
        println!("{q:+} {o:?} {u:.6} | {}", row.join(" "));
    }
    let failing = s
        .iter()
        .flat_map(|&(_, _, u)| s.iter().map(move |&(_, _, v)| centre(u, v)))
        .filter(|c| !(0. ..=1.).contains(c))
        .count();
    println!("{failing} of {} ordered pairs fail", s.len() * s.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Trace the boundary by its normal angle, then let the jaws see
    // only Cartesian points. All sampled normals have a contact point.
    const N: usize = 120;

    fn angle(i: usize) -> f64 {
        std::f64::consts::TAU * i as f64 / N as f64
    }

    fn scan(m: f64, a: f64, b: f64) -> [f64; N] {
        let rim: [_; N] = std::array::from_fn(|i| {
            let t = angle(i);
            let (s, c) = t.sin_cos();
            let (v, u) = (m * t).sin_cos();
            let h = 10. + a * u + b * v;
            let slope = m * (b * u - a * v);
            [3. + c * h - s * slope, -4. + s * h + c * slope]
        });
        std::array::from_fn::<_, N, _>(|i| {
            let (s, c) = angle(i).sin_cos();
            rim.iter()
                .map(|[x, y]| c * x + s * y)
                .fold(f64::NEG_INFINITY, f64::max)
        })
    }

    #[test]
    fn constant_width_can_hide_a_failed_triangular_fit() {
        let faces = |h: &[f64; N], i| [h[i], h[(i + N / 3) % N], h[(i + 2 * N / 3) % N]];
        let gauge = |h: &[f64; N], i| faces(h, i).iter().sum::<f64>() / 3.;
        // Shift the part until it touches face zero. This relaxes both
        // remaining constraints. Do their allowed vertical intervals meet?
        let fits = |[u, v, w]: [f64; 3], radius: f64| {
            let x = radius - u;
            let lower = (2. * (w - radius) - x) / 3_f64.sqrt();
            let upper = (2. * (radius - v) + x) / 3_f64.sqrt();
            lower <= upper
        };
        let disk = scan(3., 0., 0.);
        let lobes = scan(3., 1., 0.);
        assert!(fits(faces(&disk, 0), 10.5));
        assert!(!fits(faces(&lobes, 0), 10.5));
        assert!(fits(faces(&lobes, N / 6), 10.5));

        for (a, b) in [(0., 0.), (1., 0.), (0., 1.), (0., -1.), (-0.6, 0.8)] {
            let h = scan(3., a, b);
            let r = (h[0] + h[N / 2]) / 2.;
            let (x, y) = (gauge(&h, 0) - r, gauge(&h, N / 12) - r);
            for i in 0..N {
                let (s, c) = (3. * angle(i)).sin_cos();
                let predicted = r + x * c + y * s;
                assert!((h[i] + h[(i + N / 2) % N] - 20.).abs() < 1e-12);
                assert!((predicted - (10. + a * c + b * s)).abs() < 1e-12);
                assert!(fits(faces(&h, i), predicted + 1e-9));
                assert!(!fits(faces(&h, i), predicted - 1e-9));
            }
        }

        // A fifth harmonic can pass each time but not at one fixed center.
        let fifth = scan(5., 0.25, 0.);
        for i in 0..N {
            assert!((gauge(&fifth, i) - gauge(&disk, i)).abs() < 1e-12);
            assert!((fifth[i] + fifth[(i + N / 2) % N] - 20.).abs() < 1e-12);
        }
        let peaks = (0..5).map(|j| fifth[j * (N / 5)]).sum::<f64>() / 5.;
        assert!((peaks - 10.25).abs() < 1e-12);
        // The unknown position cancels when the same mount records both
        // tight fits. Project the predicted shift onto each face normal.
        for (i, dx) in [(0, -0.25), (N / 12, 0.25)] {
            for j in [i, i + N / 3, i + 2 * N / 3] {
                assert!((fifth[j] + dx * angle(j).cos() - disk[j]).abs() < 1e-12);
            }
        }
    }

    fn arc_velocity(cap: f64, wall: f64) -> [f64; 2] {
        let x = wall.min(3_f64.sqrt() * cap / 2.);
        [x, (cap * cap - x * x).sqrt()]
    }

    // On one peak-to-midpoint arc, solve for arrival at y = −√3 x.
    fn arc_price(walls: &[f64], radius: f64, duration: f64, amplitude: f64) -> f64 {
        let root3 = 3_f64.sqrt();
        let goal = root3 * radius * walls.len() as f64 / duration;
        let (mut low, mut high) = (0., amplitude);
        while high - low > 1e-14 {
            let cap = (low + high) / 2.;
            let gain: f64 = walls
                .iter()
                .map(|&b| {
                    let [x, y] = arc_velocity(cap, b);
                    root3 * x + y
                })
                .sum();
            if gain < goal {
                low = cap;
            } else {
                high = cap;
            }
        }
        high
    }

    // Replay the indexed arc against the Cartesian contact scan.
    fn assert_indexed_arc(
        walls: &[f64],
        speed: f64,
        radius: f64,
        slack: f64,
        step: f64,
        required: impl Fn(usize, [f64; 2]) -> f64,
    ) {
        let mut centre = [-radius, 0.];
        let mut released = false;
        for (i, &wall) in walls.iter().enumerate() {
            let [x, y] = arc_velocity(speed, wall);
            centre[0] += step * x;
            centre[1] += step * y;
            if x < wall {
                released = true;
            } else {
                assert!(!released);
            }
            let need = required(i + 1, centre);
            assert!(need <= slack + 1e-12);
            if !released {
                assert!((need - slack).abs() < 1e-12);
            }
        }
        assert!((3_f64.sqrt() * centre[0] + centre[1]).abs() < 1e-12);
        if slack > 0. && radius > 0. {
            assert!(released);
        }
    }

    fn orbit(i: usize, radius: f64) -> [f64; 2] {
        let (s, c) = (5. * angle(i)).sin_cos();
        [-radius * c, radius * s]
    }

    fn distance([x, y]: [f64; 2], [u, v]: [f64; 2]) -> f64 {
        (x - u).hypot(y - v)
    }

    fn mix(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
        std::array::from_fn(|j| a[j] + t * (b[j] - a[j]))
    }

    fn chord<const STEP: usize>(stop: impl Fn(usize) -> [f64; 2], i: usize) -> [f64; 2] {
        let j = i / STEP * STEP;
        mix(stop(j), stop(j + STEP), (i - j) as f64 / STEP as f64)
    }

    fn checked_stops<const STEP: usize>(
        r: f64,
        mid: f64,
        slack: f64,
        required: impl Fn(usize, [f64; 2]) -> f64,
    ) -> (impl Fn(usize) -> [f64; 2] + Copy, f64) {
        let stop = move |i: usize| orbit(i, if i.is_multiple_of(2 * STEP) { r } else { mid });
        let leg = (r * r + mid * mid - r * mid).sqrt();
        for i in (0..N).step_by(STEP) {
            assert!(required(i, stop(i)) <= slack + 1e-12);
            assert!((distance(stop(i), stop(i + STEP)) - leg).abs() < 1e-12);
            if i.is_multiple_of(2 * STEP) {
                assert!((distance(stop(i), stop(i + 2 * STEP)) - 3_f64.sqrt() * r).abs() < 1e-12);
                if r > 0. {
                    assert!(required(i, orbit(i, r - 1e-6)) > slack);
                }
            } else if mid > r / 2. {
                // Even a slightly shorter leg misses the allowed ray.
                let short = orbit(i, mid - 1e-6);
                assert!(distance(stop(i - STEP), short) < leg);
                assert!(required(i, short) > slack);
            }
        }
        (stop, leg)
    }

    #[test]
    fn constant_width_stops_underprice_the_slide_between_them() {
        const A: f64 = 0.25;
        const STEP: usize = N / 30;
        let disk = scan(3., 0., 0.);
        let part = scan(5., A, 0.);
        // Read a fixed lab face in the rotating part's frame. Subtract
        // the disk scan to remove the common offset and radius.
        let required = |i: usize, [x, y]: [f64; 2]| {
            [0, N / 3, 2 * N / 3]
                .map(|j| {
                    let k = (j + N - i % N) % N;
                    let (s, c) = angle(j).sin_cos();
                    part[k] - disk[k] + c * x + s * y
                })
                .into_iter()
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let duration = std::f64::consts::PI / 3.;
        let price = |walls: &[f64], radius| arc_price(walls, radius, duration, A);

        // Endpoints with half weight; no inverse-trig estimate of the
        // departure angle enters either bound.
        const M: usize = STEP * 64;
        let h = duration / M as f64;
        let ends: [_; 2 * M] = std::array::from_fn(|i| A * (h * i.div_ceil(2) as f64).sin());
        let middle: [_; M] = std::array::from_fn(|i| A * (h * (i as f64 + 0.5)).sin());
        // Use a separate mesh for the actual stops. On the quadrature
        // mesh itself a midpoint overstates even the mean wall speed.
        let step = duration / STEP as f64;
        let chord_scale = (step / 2.).sin() / (step / 2.);
        let mean: [_; STEP] = std::array::from_fn(|i| {
            A * (((i as f64) * step).cos() - ((i + 1) as f64 * step).cos()) / step
        });

        for slack in [0., A / 5., A / 3., A / 2., A, 2. * A] {
            let r = (A - slack).max(0.);
            let mid = (r / 2.).max(A - 2. * slack);
            let (stop, leg) = checked_stops::<STEP>(r, mid, slack, required);
            let dt = angle(STEP);
            let error = 25. * A * dt * dt / 8.;
            let weight = error / (slack + error);
            let speed = (1. - weight) * leg / dt + weight * 5. * A;
            let chord = |i| chord::<STEP>(stop, i);
            let corrected = |i| mix(chord(i), orbit(i, A), weight);
            for i in 0..N {
                assert!(required(i, orbit(i, r)) <= slack + 1e-12);
                assert!(required(i, corrected(i)) <= slack + 1e-12);
                assert!(distance(corrected(i), corrected(i + 1)) <= speed * angle(1) + 1e-12);
            }

            assert!((price(&[A / (2. * duration)], r) * duration - leg).abs() < 1e-12);
            let indexed = price(&mean, r);
            let lower = price(&middle, r);
            let upper = price(&ends, r);
            assert!(indexed <= lower + 1e-12 && lower <= upper + 1e-12);
            if slack == 0. {
                assert!((indexed - A * chord_scale).abs() < 1e-12);
                assert!((upper - A).abs() < 1e-12);
            } else if slack < A {
                // The true price lies strictly between the fine indexer
                // and the circle that stays at radius r.
                assert!(indexed < lower && upper < r);
            }
            assert!(upper - lower < 1e-6);
            assert!(5. * lower <= speed + 1e-12);
            if slack == A / 2. {
                assert!(5. * lower > leg / dt);
            }

            assert_indexed_arc(&mean, indexed, r, slack, step, required);
            if slack == A / 2. {
                for i in (0..N).step_by(N / 5) {
                    assert!(required(i, stop(0)) <= slack + 1e-12);
                }
                assert!(required(1, chord(1)) > slack);
                assert!(required(N / 15, stop(0)) > slack);
            }
        }
    }

    #[test]
    fn every_three_leg_placement_decodes_through_either_lens() {
        let stations = shares();
        for &(q, _, x) in &stations {
            for &(r, _, y) in &stations {
                for &(s, _, z) in &stations {
                    let [a, b] = [x, y, z]
                        .into_iter()
                        .fold([0., 1.], |[a, b], t| [a + t * (b - a), b + t * (a - b)]);
                    let route = format!("{q},{r},{s}");
                    match plan(&route, 1e-10).unwrap() {
                        Plan::Collapsed => assert!((a - b).abs() < 1e-14),
                        Plan::Trials(trials) => {
                            let [trial] = &trials[..] else { panic!() };
                            for (m, b_screen, p) in [(0.5, 1., a), (2., 3., 6. * a / (1. + a))] {
                                let image = format!("0,{m},{b_screen},{p}");
                                let t = reading(&image).unwrap();
                                assert!((t - a).abs() < 1e-14);
                                assert_eq!(trial.reverses(t, 1e-10), Ok(a > b));
                                let possible = allowed("+", [m; 2], [p; 2], false);
                                assert_eq!(possible, Ok([a < b, a > b]));
                            }
                        }
                        Plan::Unresolved(_) => panic!(),
                    }
                }
            }
        }
    }

    #[test]
    fn touching_pixel_bands_decide_order_and_the_second_axis_can_break_a_tie() {
        let read = |s: &str| pixel_order(s.split_whitespace().map(str::to_owned));
        assert_eq!(read("1,1,1 + 99,101 101,103"), Ok("final order: B A"));
        assert_eq!(read("1,1,1 - -1,1 1,3"), Ok("final order: A B"));
        let resolved = read("1,1,1 + 99,101 100,103 - 4,4 3,3");
        assert_eq!(resolved, Ok("final order: B A"));
        assert!(read("1 + 1,3 2,4 - 4,6 5,7").unwrap().contains("unknown"));
        assert!(read("1 + 1,1 2,2 - 1,1 2,2").is_err());
        assert!(read("1 + 1,1 1,1").is_err());
        assert!(read("1 0 1,1 1,1").unwrap().contains("unknown"));
        assert!(read("1,0 + 1,2 2,3").unwrap().contains("coincide"));
        assert!(read("1,0 + 1,1 2,2").is_err());
        let flat = "0 5,5 5,5 0 -3,-3 -3,-3";
        assert!(read(&format!("1 {flat}")).unwrap().contains("unknown"));
        for axes in [format!("{flat} - 4,4 3,3"), format!("- 4,4 3,3 {flat}")] {
            assert_eq!(read(&format!("1,1,1 {axes}")), resolved);
        }
    }

    #[test]
    fn observing_a_swap_twice_is_not_doing_it_twice() {
        let read = |s: &str| pixel_order(s.split_whitespace().map(str::to_owned));
        let swap = "+ 0,0 1,1";
        let twice = format!("1 {swap} then 1 {swap}");
        assert_eq!(read(&format!("1 {swap} {swap}")), Ok("final order: B A"));
        assert_eq!(read(&twice), Ok("final order: A B"));
        let unknown = read(&format!("{twice} then 1 + 0,1 0,1"));
        let merged = read(&format!("{twice} then 0 + 0,1 0,1"));
        assert!(unknown.unwrap().contains("unknown"));
        assert!(merged.unwrap().contains("coincide"));
        assert!(read(&format!("1 {swap} + 1,1 0,0 then 1 {swap}")).is_err());
        assert_eq!(read("1 + 0,1 0,1 then 1 + 0,1 0,1"), unknown);
        assert_eq!(read("2x1 + 0,1 0,1"), Ok("final order: A B"));
        assert_eq!(read("3x1 + 0,1 0,1"), unknown);
        assert_eq!(read("2x0 + 0,1 0,1"), merged);
        assert!(read("2x1 + 0,0 0,0").is_err());
    }

    #[test]
    fn opposite_plastic_returns_fit_the_same_two_ranges() {
        let step = CubicStep::new(1., Orientation::Forward).unwrap().scale();
        let width = step.factor().unwrap().powi(21) / 2.;
        for (last, offset) in [(step, -0.25), (step.inverse(), 0.25)] {
            let mut a = 100.5 - width / 2.;
            let mut b = 100.5 + width / 2.;
            for leg in [step, step, last] {
                let shift = split::shares(leg)[1] * (b - a);
                a += shift;
                b -= shift;
            }
            assert!((a - 100.5 - offset).abs() < 1e-12);
            assert!((100. ..=103.).contains(&a));
            assert!((99. ..=101.).contains(&((a + b) / 2.)));
        }
        assert_eq!(
            allowed("+", [99., 101.], [100., 103.], false),
            Ok([true; 2])
        );
    }

    #[test]
    fn reset_before_the_error_bands_touch() {
        let Plan::Trials(trials) = plan("1,1,1", 0.005).unwrap() else {
            panic!()
        };
        let [first, second] = &trials[..] else {
            panic!()
        };
        assert_eq!((first.end, second.end), (2, 3));
        assert_eq!(first.reverses(0.49, 0.005), Ok(false));
        assert_eq!(second.reverses(0.57, 0.005), Ok(true));
        assert!(second.reverses(0.5, 0.005).is_err());
        let tie = second.width / 2.;
        assert!(matches!(plan("1", tie), Ok(Plan::Unresolved(1))));
        assert!(matches!(plan("1,0", tie), Ok(Plan::Collapsed)));
        assert!(plan("0,3", tie).is_err());
        assert!(plan("1", f64::NAN).is_err());
        for input in ["1,1,2,1", "1,3,2,1", "0,1,2", "NaN", "0,1,2,3"] {
            assert!(reading(input).is_err());
        }
        assert_eq!(reading("3,2,0,2"), Ok(0.5));
    }

    #[test]
    fn straight_profile_fails_for_36_of_81_pairs_and_the_quadratic_holds_all() {
        let s = shares();
        assert_eq!(s.len(), 9);
        let mut failing = 0;
        for &(_, _, u) in &s {
            for &(_, _, v) in &s {
                failing += usize::from(!(0. ..=1.).contains(&centre(u, v)));
                let a = (3. * v - u) / 2.;
                assert!(0.123 < a && a < 0.877, "u={u} v={v} a={a}");
            }
        }
        assert_eq!(failing, 36);
    }

    #[test]
    fn golden_surface_with_reciprocal_plastic_bulk_needs_113_percent_at_the_centre() {
        let phi = (1. + 5_f64.sqrt()) / 2.;
        let rho = CubicStep::new(1., Orientation::Forward)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        assert!((rho.powi(3) - rho - 1.).abs() < 1e-12);
        let s = shares();
        let find = |x: f64| s.iter().find(|e| (e.2 - x).abs() < 1e-12).unwrap().2;
        let golden = find(1. / (1. + phi));
        let plastic = find(1. / (1. + rho));
        let reciprocal_plastic = find(rho / (1. + rho));
        let reciprocal_golden = find(phi / (1. + phi));
        let legal = |u: f64, v: f64| (0. ..=1.).contains(&centre(u, v));
        assert!((centre(golden, reciprocal_plastic) - 1.13346).abs() < 5e-6);
        // Reversing both layers keeps the straight profile legal; reversing one does not.
        assert!(legal(golden, plastic) && legal(reciprocal_golden, reciprocal_plastic));
        assert!(!legal(golden, reciprocal_plastic) && !legal(reciprocal_golden, plastic));
    }
}
