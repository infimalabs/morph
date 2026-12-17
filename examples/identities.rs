//! The numbers quoted in docs/research/identities/, each computed here and
//! none copied. `cargo run --release --example identities`
use morph::LogScale;
use morph::cubic::{CubicStep, Orientation::Forward};
use morph::{split, turn};
use std::f64::consts::PI;

/// How closely two computed values must agree to be printed as equal.
const CLOSE: f64 = 1e-9;

/// The point where `f`, negative at `lo` and positive at `hi`, crosses zero.
fn crossing(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The number above one with `r^n = r + 1`: golden at two, plastic at three.
fn self_similar(n: i32) -> f64 {
    crossing(|r| r.powi(n) - r - 1.0, 1.0, 2.0)
}

/// The number above one with `r - 1 = r^-l`: doubling at zero, golden at
/// one, supergolden at two, and plastic at four.
fn subtractive(l: i32) -> f64 {
    crossing(|r| r - 1.0 - r.powi(-l), 1.0, 3.0)
}

/// Multiply in the whole numbers of the base `r^N = r + 1`, lowest power first.
fn times<const N: usize>(a: [i64; N], b: [i64; N]) -> [i64; N] {
    let mut full = [0; 5];
    for (i, x) in a.into_iter().enumerate() {
        for (j, y) in b.into_iter().enumerate() {
            full[i + j] += x * y;
        }
    }
    // r^k = r^(k-N+1) + r^(k-N), from the top down.
    for k in (N..2 * N - 1).rev() {
        full[k + 1 - N] += full[k];
        full[k - N] += full[k];
    }
    std::array::from_fn(|i| full[i])
}

/// Solve `u + v = 1` exactly over the signed powers `±r^a` of the base
/// `r^N = r + 1`. Check that the norm bound leaves only `|a| <= reach`, then
/// enumerate, count the orbits under `u -> 1 - u` and `u -> 1/u`, and check
/// that `0, 1, r, ..., r^N` differ pairwise by units.
fn exceptional_units<const N: usize>(
    name: &str,
    reach: i32,
    positive: &[(i32, i32)],
    orbits: usize,
) {
    let r = self_similar(N as i32);
    let past = f64::from(reach + 1);
    let conjugates = N as i32 - 1;
    let norm_floor =
        (1.0 - r.powf(-past)) * (r.powf(past / f64::from(conjugates)) - 1.0).powi(conjugates);
    assert!(norm_floor > 1.0);
    let one: [i64; N] = std::array::from_fn(|i| i64::from(i == 0));
    let step: [i64; N] = std::array::from_fn(|i| i64::from(i == 1));
    // r^-1 = r^(N-1) - 1.
    let back: [i64; N] = std::array::from_fn(|i| i64::from(i == N - 1) - i64::from(i == 0));
    let mut units = Vec::new();
    let (mut up, mut down) = (one, one);
    for a in 0..=reach {
        for sign in [1, -1] {
            units.push(((sign, a), up.map(|c| sign * c)));
            if a > 0 {
                units.push(((sign, -a), down.map(|c| sign * c)));
            }
        }
        up = times(up, step);
        down = times(down, back);
    }
    let unit = |x: [i64; N]| units.iter().find(|(_, u)| *u == x).map(|&(key, _)| key);
    let exceptional: Vec<_> = units
        .iter()
        .filter_map(|&(key, u)| unit(std::array::from_fn(|i| one[i] - u[i])).map(|v| (key, v)))
        .collect();
    let mut shares: Vec<_> = exceptional
        .iter()
        .filter(|&&((s, a), (t, b))| s == 1 && t == 1 && a < 0 && a >= b)
        .map(|&((_, a), (_, b))| (-a, -b))
        .collect();
    shares.sort_unstable();
    assert_eq!(shares, positive);
    let mut seen = vec![false; exceptional.len()];
    let mut found = 0;
    for start in 0..exceptional.len() {
        if seen[start] {
            continue;
        }
        found += 1;
        seen[start] = true;
        let mut stack = vec![start];
        while let Some(at) = stack.pop() {
            let ((sign, a), complement) = exceptional[at];
            for next in [complement, (sign, -a)] {
                let index = exceptional
                    .iter()
                    .position(|&(key, _)| key == next)
                    .unwrap();
                if !seen[index] {
                    seen[index] = true;
                    stack.push(index);
                }
            }
        }
    }
    assert_eq!(found, orbits);
    let mut nodes = vec![[0; N], one];
    for _ in 0..N {
        nodes.push(times(*nodes.last().unwrap(), step));
    }
    for (i, x) in nodes.iter().enumerate() {
        for y in &nodes[..i] {
            assert!(unit(std::array::from_fn(|k| x[k] - y[k])).is_some());
        }
    }
    println!(
        "  {name}: the norm bound leaves |a| <= {reach}; u + v = 1 has {} unordered solutions in units, {} units u with 1 - u a unit; orbits under u -> 1 - u and u -> 1/u: {found}; positive shares {shares:?}; 0, 1, r, ..., r^{N} differ pairwise by units",
        exceptional.len() / 2,
        exceptional.len()
    );
}

/// The positive size of the cubic family at `charge`: `r^3 = 1 + charge r`.
fn forward(charge: f64) -> f64 {
    crossing(|r| r * r * r - charge * r - 1.0, 0.0, 4.0)
}

fn same(a: f64, b: f64) {
    assert!((a - b).abs() < CLOSE, "{a} and {b} differ");
}

/// The whole-number ruler that starts with `seed` and makes each later mark
/// the sum of the marks `lags` places back.
fn whole_ruler(seed: &[u64], lags: [usize; 2]) -> Vec<u64> {
    let mut marks = seed.to_vec();
    for next in seed.len()..40 {
        marks.push(marks[next - lags[0]] + marks[next - lags[1]]);
    }
    marks
}

fn numbers(golden: f64, plastic: f64) {
    println!("1. The two numbers");
    println!("  golden {golden:.10}, plastic {plastic:.10}");
    for (name, r, up, down) in [("golden", golden, 2, 1), ("plastic", plastic, 3, 4)] {
        same(r + 1.0, r.powi(up));
        same(r - 1.0, r.powi(-down));
        println!(
            "  {name} + 1 = {:.10} = {name} to the power {up}; {name} - 1 = {:.10} = {name} to the power -{down}",
            r + 1.0,
            r - 1.0
        );
    }
    println!("  adding family, and one unit down as a power at each degree n of r^n = r + 1:");
    for n in 2..=5 {
        let r = self_similar(n);
        println!(
            "    degree {n}: r = {r:.10}, r - 1 = r to the power {:.4}",
            (r - 1.0).ln() / r.ln()
        );
    }
    println!("  subtracting family r - 1 = r^-l:");
    for l in 0..=5 {
        println!("    l = {l}: r = {:.10}", subtractive(l));
    }

    let golden_parts = [golden.powi(-1), golden.powi(-2)];
    let plastic_add = [plastic.powi(-2), plastic.powi(-3)];
    let plastic_subtract = [plastic.powi(-1), plastic.powi(-5)];
    for parts in [golden_parts, plastic_add, plastic_subtract] {
        same(parts.into_iter().sum(), 1.0);
    }
    let moved = plastic_subtract[0] - plastic_add[0];
    same(moved, plastic.powi(-6));
    println!(
        "  golden split: 1 = {:.10} +{:.10}; second share {:.10}",
        golden_parts[0], golden_parts[1], golden_parts[1]
    );
    println!(
        "  plastic adding split: 1 = {:.10} +{:.10}; subtracting split: 1 = {:.10} +{:.10}; adding second share {:.10}; larger-share change = rho^-6 = {moved:.10}",
        plastic_add[0], plastic_add[1], plastic_subtract[0], plastic_subtract[1], plastic_add[1]
    );
    exceptional_units::<2>("golden", 2, &[(1, 2)], 1);
    exceptional_units::<3>("plastic", 5, &[(1, 5), (2, 3)], 2);

    println!("  farthest any power in a range sits from a whole number:");
    for (name, r) in [
        ("golden", golden),
        ("plastic", plastic),
        ("one and a half", 1.5),
    ] {
        let far = [1, 11, 21, 31].map(|first| {
            let distance = |n: i32| (r.powi(n) - r.powi(n).round()).abs();
            let farthest = (first..first + 10).map(distance).fold(0.0, f64::max);
            format!("powers {first} to {}: {farthest:.6}", first + 9)
        });
        println!("    {name}: {}", far.join(", "));
    }

    report_whole_rulers();

    println!("  the two halves multiplied, r squared less one as a whole power of r:");
    for (name, r, up, down) in [("golden", golden, 2, 1), ("plastic", plastic, 3, 4)] {
        same(r * r - 1.0, r.powi(up - down));
        println!(
            "    {name} squared = {:.10} = 1 + {:.10} = 1 + {name} to the power {}",
            r * r,
            r * r - 1.0,
            up - down
        );
    }

    compare_powers(golden, plastic);
}

fn report_whole_rulers() {
    println!("  neighbors on the whole-number rulers, their sum and their difference:");
    for (name, ruler, up, down, small) in [
        ("Fibonacci", whole_ruler(&[1, 1], [1, 2]), 2, 1, 13),
        ("Padovan", whole_ruler(&[1, 1, 1], [2, 3]), 3, 4, 16),
    ] {
        let places = down..ruler.len() - up;
        for at in places.clone() {
            assert_eq!(ruler[at] + ruler[at + 1], ruler[at + up]);
            assert_eq!(ruler[at + 1] - ruler[at], ruler[at - down]);
        }
        let at = ruler.iter().rposition(|&mark| mark == small);
        let at = at.expect("the example mark is on the ruler");
        let (sum, large) = (ruler[at + up], ruler[at + up - 1]);
        println!(
            "    {name}: {small} + {} = {sum}, {up} marks above {small}; {sum} - {large} = {}, {down} below {large}; of {} marks built, both hold at all {} places where both results fall on the ruler",
            ruler[at + 1],
            sum - large,
            ruler.len(),
            places.len()
        );
    }
}

fn compare_powers(golden: f64, plastic: f64) {
    let (mut nearest, mut pair) = (f64::INFINITY, (0, 0));
    for i in 1..=60 {
        for j in 1..=60 {
            let apart = (f64::from(i) * golden.ln() - f64::from(j) * plastic.ln()).abs();
            if apart < nearest {
                (nearest, pair) = (apart, (i, j));
            }
        }
    }
    assert!(nearest > CLOSE, "a power of golden met a power of plastic");
    println!(
        "  nearest a power of golden comes to a power of plastic, exponents 1 through 60: golden to the {} over plastic to the {} = {:.10}",
        pair.0,
        pair.1,
        golden.powi(pair.0) / plastic.powi(pair.1)
    );
    let step = plastic.ln();
    let mut landings: Vec<f64> = (1..=200)
        .map(|steps| (f64::from(steps) * golden.ln()).rem_euclid(step) / step)
        .collect();
    landings.sort_by(f64::total_cmp);
    let around = landings[0] + 1.0 - landings[landings.len() - 1];
    let gaps = landings.windows(2).map(|two| two[1] - two[0]);
    let (widest, narrowest) = gaps.fold((around, around), |(wide, narrow), gap| {
        (wide.max(gap), narrow.min(gap))
    });
    println!(
        "  200 golden steps, each brought back by whole plastic steps into one plastic step: widest empty stretch {widest:.4} of the step, narrowest {narrowest:.4}"
    );
}

#[cfg_attr(test, test)]
fn family() {
    println!("2. The family and its stations");
    println!("  charge | factor run forward | run backward | the two other roots");
    for charge in -3..=3_i32 {
        let q = f64::from(charge);
        let r = forward(q);
        if let Some(step) = CubicStep::new(q, Forward) {
            same(step.scale().factor().expect("a finite factor"), r);
        }
        // What is left of m^3 - q m - 1 once the root r is divided out.
        let (sum, product) = (-r, r * r - q);
        let spread = sum * sum - 4.0 * product;
        let others = if spread < 0.0 {
            format!(
                "a pair of magnitude {:.6} turning {:.3} degrees a step",
                product.sqrt(),
                (-spread).sqrt().atan2(sum).to_degrees()
            )
        } else {
            format!(
                "{:.6} and {:.6}, each reverses sign (half a turn per step){}",
                0.5 * (sum + spread.sqrt()),
                0.5 * (sum - spread.sqrt()),
                if charge == 2 {
                    "; minus one preserves length"
                } else {
                    ""
                }
            )
        };
        let shipped = if charge.abs() <= 2 {
            ""
        } else {
            " (outside the shipped range)"
        };
        println!("  {charge:+} | {r:.6} | {:.6} | {others}{shipped}", 1.0 / r);
        // The inverse family at the same charge: s^3 + q s^2 = 1.
        same(crossing(|s| s * s * s + q * s * s - 1.0, 0.0, 4.0), 1.0 / r);
    }
    println!(
        "  continuous charge interval from -2 to +2, both ways: {:.6} to {:.6}",
        forward(-2.0),
        1.0 / forward(-2.0)
    );
    println!("  the nine factors: each station beside its inverse, and the power each balances");
    for charge in [2.0, 1.0, 0.0, -1.0, -2.0] {
        let r = forward(charge);
        let power = balancing_power(r);
        let inverse = if charge == 0.0 {
            "its own inverse".into()
        } else {
            format!("its inverse {:.6} by power {:.6}", 1.0 / r, 1.0 / power)
        };
        same(balancing_power(1.0 / r), 1.0 / power);
        println!("    charge {charge:+}: {r:.6} by power {power:.6}, {inverse}");
    }
    println!("  one unit up and one unit down, as powers of the number itself:");
    let supergolden = 1.0 / forward(-1.0);
    let supersilver = 1.0 / forward(-2.0);
    same(supergolden - 1.0, supergolden.powi(-2));
    same(supersilver - 2.0, supersilver.powi(-2));
    for (name, x) in [
        ("golden", forward(2.0)),
        ("plastic", forward(1.0)),
        ("supergolden", supergolden),
        ("supersilver", supersilver),
    ] {
        let power = |of: f64| of.ln() / x.ln();
        println!(
            "    {name} {x:.6}: up {:.4}, down {:.4}",
            power(x + 1.0),
            power(x - 1.0)
        );
    }
    println!(
        "    supersilver less two is its power {:.4}",
        (supersilver - 2.0).ln() / supersilver.ln()
    );
    let places = (-3..=3_i32).map(|step| format!("{step:+} lands on {}", step.rem_euclid(6)));
    println!(
        "  moves on a circle of six places: {}",
        places.collect::<Vec<_>>().join(", ")
    );
}

/// The turn of each step of plastic's unused pair of roots, in radians.
fn plastic_pair_turn(plastic: f64) -> f64 {
    let pair_real = -plastic / 2.0;
    (plastic.recip() - pair_real * pair_real)
        .sqrt()
        .atan2(pair_real)
}

fn root_pairs(golden: f64, plastic: f64) {
    println!("  products of the seed cubic's two unused roots (Vieta):");
    println!("    charge | other-root product | forward reciprocal");
    for charge in -2..=2_i32 {
        let q = f64::from(charge);
        let r = forward(q);
        let product = r * r - q;
        same(product, r.recip());
        println!("    {charge:+} | {product:.10} | {:.10}", r.recip());
    }

    let unity_turn = 2.0 * PI / 3.0;
    same((3.0 * unity_turn).rem_euclid(2.0 * PI), 0.0);
    let golden_inverse = -golden.recip();
    same(golden_inverse.powi(2).signum(), 1.0);
    println!(
        "  direction periods: unity's unused roots 3; golden station's roots -1 and {golden_inverse:.10} both 2"
    );

    let pair_product = plastic.recip();
    let pair_turn = plastic_pair_turn(plastic);
    let mut closest = (f64::INFINITY, 0);
    for step in 1..=2_000 {
        let around = (f64::from(step) * pair_turn).rem_euclid(2.0 * PI);
        let error = around.min(2.0 * PI - around);
        if error < closest.0 {
            closest = (error, step);
        }
    }
    assert_eq!(closest.1, 183);
    println!(
        "  plastic unused pair: magnitude {:.9}, turn {:.9} degrees; closest direction return in steps 1..=2000 is {:.9} degrees at step {}",
        pair_product.sqrt(),
        pair_turn.to_degrees(),
        closest.0.to_degrees(),
        closest.1
    );

    let mut lucas = [0_i64; 8];
    (lucas[0], lucas[1]) = (2, 1);
    for step in 2..lucas.len() {
        lucas[step] = lucas[step - 1] + lucas[step - 2];
    }
    println!("  golden trace, steps 1..=7:");
    println!("    step | forward power | nearest-whole gap | with conjugate | Lucas");
    for (step, &whole) in lucas.iter().enumerate().skip(1) {
        let forward = golden.powi(step as i32);
        let trace = forward + golden_inverse.powi(step as i32);
        same(trace, whole as f64);
        println!(
            "    {step} | {forward:.9} | {:.9} | {trace:.9} | {whole}",
            (forward - forward.round()).abs()
        );
    }

    let mut perrin = [0_i64; 10];
    (perrin[0], perrin[1], perrin[2]) = (3, 0, 2);
    for step in 3..perrin.len() {
        perrin[step] = perrin[step - 2] + perrin[step - 3];
    }
    let mut conjugate_sum = [0.0_f64; 10];
    (conjugate_sum[0], conjugate_sum[1]) = (2.0, -plastic);
    for step in 2..conjugate_sum.len() {
        conjugate_sum[step] =
            -plastic * conjugate_sum[step - 1] - pair_product * conjugate_sum[step - 2];
    }
    println!("  plastic trace, steps 1..=9:");
    println!("    step | forward power | nearest-whole gap | with conjugate pair | Perrin");
    for (step, &whole) in perrin.iter().enumerate().skip(1) {
        let forward = plastic.powi(step as i32);
        let trace = forward + conjugate_sum[step];
        same(trace, whole as f64);
        println!(
            "    {step} | {forward:.9} | {:.9} | {trace:.9} | {whole}",
            (forward - forward.round()).abs()
        );
    }

    let half_turn_radius = plastic / (1.0 + plastic).sqrt();
    let unused_magnitude = pair_product.sqrt();
    same(half_turn_radius, unused_magnitude);
    println!(
        "  plastic orbit coincidence: scaled half-turn radius {half_turn_radius:.9}; unused-pair magnitude {unused_magnitude:.9}"
    );
}

/// The first share less the second at these odds, from the library.
fn margin(odds: f64) -> f64 {
    split::margin(LogScale::from_factor(odds).expect("positive odds"))
}

fn splits(golden: f64, plastic: f64) {
    println!("3. A split and its margin");
    let [first, second] = split::shares(LogScale::from_factor(golden).expect("positive odds"));
    println!("  shares at golden: {first:.6} and {second:.6}");
    let (u, v) = (margin(golden), margin(plastic));
    same(u, golden.powi(-3));
    same(v, plastic.powi(-7));
    println!(
        "  first share less second: one 0, golden {u:+.6}, plastic {v:+.6}, golden run backward {:+.6}",
        margin(1.0 / golden)
    );
    println!("  those are golden to the power -3 and plastic to the power -7");
    let both = (u + v) / (1.0 + u * v);
    same(both, margin(golden * plastic));
    println!("  golden then plastic: {both:+.6}, by the combining rule and by reading the product");
    println!(
        "  half of each, how far the first share sits above a half: golden {:+.6}, plastic {:+.6}, golden then plastic {:+.6}",
        0.5 * u,
        0.5 * v,
        0.5 * both
    );
}

/// The share of a round ball's skin inside a cylinder about the line of
/// sight, in `dimension` dimensions, where the cylinder covers `t` of the
/// flat disk.
fn skin(dimension: i32, t: f64) -> f64 {
    1.0 - (1.0 - t).powf(0.5 * f64::from(dimension - 2))
}

/// The same for the ball's bulk.
fn bulk(dimension: i32, t: f64) -> f64 {
    1.0 - (1.0 - t).powf(0.5 * f64::from(dimension))
}

/// The power whose cut balances at odds `m`: the inner disk's share by it
/// equals the annulus's share of the flat disk.
fn balancing_power(m: f64) -> f64 {
    (1.0 + m).ln() / (1.0 + 1.0 / m).ln()
}

fn ball(golden: f64, plastic: f64) {
    println!("4. The ball seen flat");
    let outside = [1.0 - skin(3, 0.5), 0.5, 1.0 - bulk(3, 0.5)];
    let logs = outside.map(|share: f64| -share.ln() / -outside[0].ln());
    println!(
        "  a cylinder over half the disk leaves outside: skin {:.6}, disk {:.6}, bulk {:.6}; their logarithms stand as {:.4} : {:.4} : {:.4}",
        outside[0], outside[1], outside[2], logs[0], logs[1], logs[2]
    );
    // Where the share inside by one measure equals the disk's share outside.
    let golden_cut = crossing(|t| skin(3, t) - (1.0 - t), 0.0, 1.0);
    let plastic_cut = crossing(|t| bulk(3, t) - (1.0 - t), 0.0, 1.0);
    same(golden_cut, 1.0 / golden);
    same(plastic_cut, plastic.powi(-3));
    println!(
        "  skin against disk balances where the cylinder covers {golden_cut:.6} of the disk: {:.6} of the skin inside, {:.6} of the disk in the annulus",
        skin(3, golden_cut),
        1.0 - golden_cut
    );
    println!(
        "  bulk against disk balances where it covers {plastic_cut:.6}: {:.6} of the bulk in the annulus, {:.6} of the disk inside",
        1.0 - bulk(3, plastic_cut),
        plastic_cut
    );
    // Guess skin in the annulus, or bulk in the inner disk: the worse of
    // the two mistakes at each of a thousand cuts.
    let rarest = |worse: &dyn Fn(f64) -> f64| {
        let cuts = (1..1000).map(|i| f64::from(i) / 1000.0);
        cuts.min_by(|&a, &b| worse(a).total_cmp(&worse(b)))
            .expect("a cut")
    };
    println!(
        "  of a thousand cuts, the worse mistake is rarest at {:.3} for skin against disk and at {:.3} for bulk against disk",
        rarest(&|t| skin(3, t).max(1.0 - t)),
        rarest(&|t| (1.0 - bulk(3, t)).max(t))
    );
    let powers = |odds: [f64; 5]| {
        odds.map(|m| format!("{:.6} by power {:.6}", m, balancing_power(m)))
            .join(", ")
    };
    println!(
        "  balance points: {}",
        powers([1.0 / golden, 1.0 / plastic, 1.0, plastic, golden])
    );
    println!(
        "  the five stations: {}",
        powers([-2.0, -1.0, 0.0, 1.0, 2.0].map(forward))
    );
    println!(
        "  golden times plastic, {:.6}, balances the power {:.4}",
        golden * plastic,
        balancing_power(golden * plastic)
    );
    println!("  share inside a cylinder over half the disk, by the ball's dimension:");
    for dimension in 2..=5 {
        println!(
            "    {dimension}: skin {:.6}, disk 0.500000, bulk {:.6}; the skin of the ball two dimensions up {:.6}",
            skin(dimension, 0.5),
            bulk(dimension, 0.5),
            skin(dimension + 2, 0.5)
        );
    }
    let mut volumes = vec![1.0, 2.0];
    for dimension in 2..=6 {
        volumes.push(2.0 * PI / f64::from(dimension) * volumes[dimension as usize - 2]);
    }
    let surface = 3.0 * volumes[3];
    same(surface, 4.0 * PI);
    println!("  unit 3-ball boundary: 3 V_3 = {surface:.6}");
    let volumes = volumes.iter().map(|volume| format!("{volume:.6}"));
    println!(
        "  volume of the unit ball in 0 to 6 dimensions, each from the one two below: {}",
        volumes.collect::<Vec<_>>().join(", ")
    );
}

/// `1/(σ²H²)` for the binomial at depth `n` and weight `p`, H its largest
/// class probability, stepped through log ratios of neighboring classes.
fn peak_statistic(n: u32, p: f64) -> f64 {
    let depth = f64::from(n);
    let mut log = depth * (1.0 - p).ln();
    let mut peak = log;
    for k in 0..n {
        log += (f64::from(n - k) / f64::from(k + 1)).ln() + (p / (1.0 - p)).ln();
        peak = peak.max(log);
    }
    1.0 / (depth * p * (1.0 - p) * (2.0 * peak).exp())
}

/// Count each signed exponent pair once. Increasing shells distinguish the
/// first qualifying size from the frequency over the entire finite domain.
fn power_hits(golden: f64, plastic: f64) {
    #[derive(Default)]
    struct Hits {
        count: usize,
        least: i32,
        first: Vec<f64>,
    }
    const BOUND: i32 = 42;
    let targets = [("pi", PI), ("3", 3.0), ("e", std::f64::consts::E)];
    let mut hits: [[Hits; 2]; 3] = Default::default();
    let mut candidates = 0;
    for size in 0..=BOUND {
        for a in -size..=size {
            let b = size - a.abs();
            let ga = golden.powi(a);
            for b in [-b, b].into_iter().take(if b == 0 { 1 } else { 2 }) {
                candidates += 1;
                let x = ga * plastic.powi(b);
                for ((_, target), row) in targets.iter().zip(&mut hits) {
                    let error = (x / target - 1.0).abs();
                    for (tol, h) in [0.05, 0.01].into_iter().zip(row) {
                        if error <= tol {
                            if h.count == 0 {
                                h.least = size;
                            }
                            if h.least == size {
                                h.first.push(x);
                            }
                            h.count += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(candidates, 1 + 2 * BOUND * (BOUND + 1));
    for ((name, _), row) in targets.into_iter().zip(hits) {
        for (pct, h) in [5, 1].into_iter().zip(row) {
            assert!(h.count > 0);
            let first = h
                .first
                .iter()
                .map(|x| format!("{x:.6}"))
                .collect::<Vec<_>>()
                .join(", ");
            println!(
                "    {name} within {pct}%: first |a|+|b|={} ({first}); {}/{candidates} signed pairs through {BOUND}",
                h.least, h.count
            );
        }
    }
}

fn where_pi(golden: f64, plastic: f64) {
    println!("  where pi enters a ball and where it cancels:");
    let step = |d: f64| 2.0 * PI / d;
    println!(
        "    unit-ball volume two dimensions up, 2pi/d: {:.6} at 6, {:.6} at 2pi = {:.6}, {:.6} at 7",
        step(6.0),
        step(2.0 * PI),
        2.0 * PI,
        step(7.0)
    );
    println!(
        "    share of a 3-ball within half its radius: {:.6}, {}%",
        0.5_f64.powi(3),
        100.0 * 0.5_f64.powi(3)
    );
    let chi = 2.0 * 0.5_f64.atan();
    println!(
        "    share of rotations within stereographic chart radius one half, (2chi - sin 2chi)/pi: {:.7}",
        (2.0 * chi - (2.0 * chi).sin()) / PI
    );
    let depth = 4096;
    let weights = [
        ("one half", 0.5),
        ("golden", golden.powi(-2)),
        ("plastic", plastic.powi(-3)),
        ("ordinary", 0.1),
        ("ordinary", 0.8),
    ];
    let peaks = weights.map(|(name, p)| format!("{name} {p:.6}: {:.6}", peak_statistic(depth, p)));
    println!(
        "    1/(variance x peak^2) at depth {depth}, against 2pi {:.6}: {}",
        2.0 * PI,
        peaks.join(", ")
    );
    println!(
        "    cubic family at charge pi: rest {:.6}; auxiliary product pi/3 = {:.6}",
        forward(PI),
        PI / 3.0
    );
    power_hits(golden, plastic);
}

/// Scan the prefixes of the actual 64-bit walk, starting with zero.
/// Return the largest observed gap ratio and the first count above golden squared.
fn evenness(step: u64, limit: usize) -> (f64, Option<usize>) {
    let mut points = Vec::with_capacity(limit);
    points.push(0_u64);
    let mut worst = 1.0_f64;
    let mut first = None;
    for count in 2..=limit {
        let next = ((count - 1) as u64).wrapping_mul(step);
        points.insert(points.partition_point(|&p| p < next), next);
        let wrap = points[0].wrapping_sub(points[count - 1]);
        let (narrow, wide) = points.windows(2).fold((wrap, wrap), |(lo, hi), pair| {
            let gap = pair[1] - pair[0];
            (lo.min(gap), hi.max(gap))
        });
        // For r >= 1, r > phi² iff (r - 1)² > r. No rounded threshold.
        if first.is_none()
            && u128::from(wide - narrow).pow(2) > u128::from(wide) * u128::from(narrow)
        {
            first = Some(count);
        }
        worst = worst.max(wide as f64 / narrow as f64);
    }
    (worst, first)
}

/// Whether the bare loop `x[t+1] = x[t] - gain * x[t-age]` grows: whether
/// its largest swing in the last 500 of 4,000 ticks exceeds the largest in
/// the 500 before.
fn swings(age: usize, gain: f64) -> bool {
    let mut x = vec![0.0; age];
    x.push(1.0);
    for t in age..age + 4000 {
        let next = x[t] - gain * x[t - age];
        if next.abs() > 1e100 {
            return true;
        }
        x.push(next);
    }
    let peak = |values: &[f64]| {
        values
            .iter()
            .fold(0.0, |most: f64, value| most.max(value.abs()))
    };
    let (earlier, later) = x[x.len() - 1000..].split_at(500);
    peak(later) > peak(earlier)
}

fn circles(golden: f64, plastic: f64) {
    println!("5. Circles and turns");
    let (worst, first) = evenness(turn::golden(1), 2000);
    assert_eq!(first, Some(6));
    println!(
        "  shipped golden step, 2 to 2,000 points: worst gap ratio {worst:.6} rounded; ideal golden squared {:.6} rounded; first exact exceedance at {} points",
        golden * golden,
        first.unwrap()
    );
    // A turn of the square root of two less one, to the nearest odd place.
    let silver = ((2.0_f64.sqrt() - 1.0) * 2.0_f64.powi(64)) as u64 | 1;
    println!(
        "  a step of root two less one of a turn, the same counts: worst gap ratio {:.6} rounded",
        evenness(silver, 2000).0
    );
    let golden_angle = 360.0 / (golden * golden);
    let pair_turn = plastic_pair_turn(plastic).to_degrees();
    let gap = pair_turn - golden_angle;
    let beat = 360.0 / gap;
    let tick = beat.floor();
    println!(
        "  golden angle {golden_angle:.4} degrees; plastic unused-pair turn {pair_turn:.4} degrees; gap {gap:.4} degrees a step; interpolated beat {beat:.2} steps; at tick {tick:.0} still {:.2} degrees apart",
        360.0 - tick * gap
    );
    println!(
        "  a loop steering from a reading some ticks old: age | sides | upper gain limit (excluded) | clearing time above | gain at which the simulated loop turns"
    );
    for age in 0..=8_usize {
        let sides = 4 * age + 2;
        let push = 2.0 * (PI / sides as f64).sin();
        let turned = crossing(|gain| if swings(age, gain) { 1.0 } else { -1.0 }, 0.0, 2.5);
        println!(
            "    {age} | {sides} | {push:.5} | {:.5} | {turned:.5}",
            1.0 / push
        );
    }
    let limit = |age: f64| 0.5 / (PI / (4.0 * age + 2.0)).sin();
    same(limit(1.0), 1.0);
    same(limit(2.0), golden);
    same(limit(4.0), 1.0 + forward(3.0));
    println!(
        "  clearing time at age 1 is one; at age 2, golden; at age 4, one more than the factor at charge +3"
    );
}

fn bookkeeping(golden: f64, plastic: f64) {
    println!("6. Exact bookkeeping");
    // A power as whole-number amounts of fixed lengths: multiply by the
    // number once a step, and let its rule replace the length that overflows.
    let mut parts = [1_u32, 0]; // ones and goldens
    for power in 1..=10 {
        parts = [parts[1], parts[0] + parts[1]];
        same(
            golden.powi(power),
            f64::from(parts[0]) + f64::from(parts[1]) * golden,
        );
        if power % 5 == 0 {
            println!(
                "  golden to the power {power} = {} goldens + {}",
                parts[1], parts[0]
            );
        }
    }
    let mut parts = [1_u32, 0, 0]; // ones, plastics and plastic squareds
    for power in 1..=7 {
        parts = [parts[2], parts[0] + parts[2], parts[1]];
        let [ones, plastics, squares] = parts.map(f64::from);
        same(
            plastic.powi(power),
            ones + plastics * plastic + squares * plastic * plastic,
        );
    }
    println!(
        "  plastic to the power 7 = {} plastic squareds + {} plastics + {}",
        parts[2], parts[1], parts[0]
    );
    let (x, error) = (7_i64, 5_i64);
    let reading = |width: i64| width * x + error;
    println!(
        "  a level of {x} read with a shared error of {error}: widths 2 and 3 read {} and {}, difference {}; widths 2 and 5 read {} and {}, difference {}",
        reading(2),
        reading(3),
        reading(3) - reading(2),
        reading(2),
        reading(5),
        reading(5) - reading(2)
    );
}

fn main() {
    let (golden, plastic) = (self_similar(2), self_similar(3));
    numbers(golden, plastic);
    family();
    root_pairs(golden, plastic);
    splits(golden, plastic);
    ball(golden, plastic);
    where_pi(golden, plastic);
    circles(golden, plastic);
    bookkeeping(golden, plastic);
}
