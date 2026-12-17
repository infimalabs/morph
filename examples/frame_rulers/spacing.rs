//! Integer certificates for separation in absolute natural-log magnitude.
#[path = "cover.rs"]
pub(super) mod cover;
const UNIT: i64 = 100_000_000;
// Endpoints below and one unit above enclose the respective logs (certified below).
const G: i64 = 48_121_182;
const P: i64 = 28_119_957;

// Enclose exp(x/UNIT) by outward-rounded Taylor terms on a finer grid.
// x/UNIT < 2; after term 13 each ratio is < 2/14, so twice term 13 bounds the tail.
const GRID: u128 = 1_000_000_000_000;
fn exp_bounds(x: i64) -> (u128, u128) {
    let x = x as u128;
    let unit = UNIT as u128;
    assert!(x < 2 * unit);
    let (mut lo, mut hi) = (GRID, GRID);
    let (mut sum_lo, mut sum_hi) = (lo, hi);
    for n in 1..=12 {
        lo = lo * x / (n * unit);
        hi = (hi * x).div_ceil(n * unit);
        sum_lo += lo;
        sum_hi += hi;
    }
    (sum_lo, sum_hi + 2 * (hi * x).div_ceil(13 * unit))
}

// z^degree - z - 1 increases for z >= 1. Compare without dividing by GRID.
fn certify_log(x: i64, degree: u32) {
    let (_, below) = exp_bounds(x);
    let (above, _) = exp_bounds(x + 1);
    let rhs = |z| (z + GRID) * GRID.pow(degree - 1);
    assert!(below.pow(degree) < rhs(below) && above.pow(degree) > rhs(above));
}

// Absolute value of a log displacement in units of 1/UNIT, enclosing both signs.
fn gap(a: i64, b: i64) -> (i64, i64) {
    let base = a * G + b * P;
    let lo = base + a.min(0) + b.min(0);
    let hi = base + a.max(0) + b.max(0);
    (lo.max(-hi).max(0), hi.max(-lo))
}

fn census(r: i64) {
    let mut best = (i64::MAX, i64::MAX);
    let mut rival = i64::MAX;
    let mut delta = [0; 2];
    // Every difference is realizable; omit its negative and the identical pair.
    for a in 0..=2 * r {
        for b in -2 * r..=2 * r {
            if a == 0 && b <= 0 {
                continue;
            }
            let bounds = gap(a, b);
            if bounds.1 < best.1 {
                rival = rival.min(best.0);
                best = bounds;
                delta = [a, b];
            } else {
                rival = rival.min(bounds.0);
            }
        }
    }
    assert!(0 < best.0 && best.1 < rival);
    // Best approximation: the winner is the last convergent p/q of ln φ / ln ρ
    // with numerator p <= 2r, at difference (q, -p).
    let (mut prev, mut last) = ([0, 1], [1, 0]);
    for digit in cover::quotients(G, P + 1) {
        let next = [digit * last[0] + prev[0], digit * last[1] + prev[1]];
        if next[0] > 2 * r {
            break;
        }
        (prev, last) = (last, next);
    }
    assert_eq!(delta, [last[1], -last[0]]);
    let first = delta.map(|d| if d < 0 { r } else { -r });
    let second = [first[0] + delta[0], first[1] + delta[1]];
    println!(
        "box ±{r}: {first:?} vs {second:?}; scalar gap in [{}, {}]/{UNIT}; midpoint ambiguous at half that gap",
        best.0, best.1
    );
}

// Compare the inverse to a literal nearest-row search, using rational observations.
// In these units each true log coefficient is within 1 of its bracket midpoint.
fn check_two_ports(r: i64) {
    let (g, p) = (2 * G + 1, 2 * P + 1);
    let read = |a: i64, b: i64| (a * g + b * p, -a * g + b * p);
    let round = |n: i64, d: i64| (n + d / 2).div_euclid(d);
    // Leave room for the 2r coefficient uncertainty in either observation.
    let noise = P - 2 * r - 1;
    for (a, b) in [(-r, r), (0, 0), (r, r)] {
        let (x, y) = read(a, b);
        for (dx, dy) in [(noise, noise), (-noise, noise), (noise, -noise)] {
            let (x, y) = (x + dx, y + dy);
            let decoded = (round(x - y, 2 * g), round(x + y, 2 * p));
            let candidates = (-r..=r).flat_map(|i| (-r..=r).map(move |j| (i, j)));
            let ordinary = candidates.min_by_key(|&(i, j)| {
                let (u, v) = read(i, j);
                (u - x).abs().max((v - y).abs())
            });
            assert_eq!(Some(decoded), ordinary);
            assert_eq!(decoded, (a, b));
        }
    }
}

pub(super) fn run() {
    certify_log(G, 2);
    certify_log(P, 3);
    for r in [4, 16, 64] {
        census(r);
        check_two_ports(r);
    }
    println!("two ports: sup-norm gap ln(ρ); (0,0) and (0,1) meet at (ln(ρ)/2, ln(ρ)/2)");
}
