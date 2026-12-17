use super::{CAP, Iv, Station, escape, first_crossing, get, settle, settle_widened, show};
use std::sync::LazyLock;

/// Golden densities are fractions of `2^DENSITY_BITS`, so every word is exact.
const DENSITY_BITS: u32 = 48;
/// Levels a dial tower must stay bounded to count as settled.
const DIAL_LEVELS: usize = 100_000;

/// A rotation word: level `k` takes golden when `phase + k·density` crosses
/// an integer on its way to `phase + (k+1)·density`, and plastic otherwise.
#[derive(Clone, Copy, Debug)]
struct Word {
    density: u64,
    phase: u64,
}

impl Word {
    fn at(alpha: f64, phase: f64) -> Self {
        let scale = (1u64 << DENSITY_BITS) as f64;
        Self {
            density: (alpha * scale).round() as u64,
            phase: (phase * scale).round() as u64,
        }
    }

    fn alpha(self) -> f64 {
        self.density as f64 / (1u64 << DENSITY_BITS) as f64
    }

    fn with_alpha(self, alpha: f64) -> Self {
        Self {
            density: Self::at(alpha, 0.0).density,
            ..self
        }
    }

    fn golden(self, k: usize) -> bool {
        let floor = |k: usize| {
            (k as u128 * u128::from(self.density) + u128::from(self.phase)) >> DENSITY_BITS
        };
        floor(k + 1) != floor(k)
    }

    /// `golden(k)` for `k = 0, 1, …`, keeping the fractional part of
    /// `phase + k·density` in a `u64`: `DENSITY_BITS` fractional bits plus the
    /// carry out of them, which is the letter.
    fn letters(self) -> impl Iterator<Item = bool> {
        const MASK: u64 = (1 << DENSITY_BITS) - 1;
        let mut fraction = self.phase & MASK;
        std::iter::repeat_with(move || {
            fraction += self.density;
            let carry = fraction >> DENSITY_BITS != 0;
            fraction &= MASK;
            carry
        })
    }
}

/// Check this particular word without using platform `ln`, `exp` or `powf`
/// to enclose an iterate. The cubic sign checks enclose both bases in [1, 2].
fn dial_crossing(word: Word, levels: usize) -> Option<usize> {
    let one = Iv::point(1.0);
    let remainder = Iv {
        lo: 0.0,
        hi: f64::EPSILON,
    };
    let logs = ["plastic", "golden"].map(|name| {
        let b = get(name).value;
        assert!(1.0 <= b.lo && b.hi <= 2.0);
        // ln b = 2 atanh z. For z <= 1/3 the omitted tail is at most
        // 2 (1/3)^33 / (33 (1 - 1/9)) < 2^-52.
        let z = b.add(Iv::point(-1.0)).mul(b.add(one).recip());
        let zz = z.mul(z);
        let mut p = Iv::point(0.0);
        for k in (0..16).rev() {
            p = Iv::point(f64::from(2 * k + 1)).recip().add(zz.mul(p));
        }
        Iv::point(2.0).mul(z).mul(p).add(remainder)
    });
    first_crossing(
        |k, y| {
            let mut x = y.mul(logs[usize::from(word.golden(k))]);
            let mut halves = 0;
            while x.hi > 1.0 {
                x = x.mul(Iv::point(0.5));
                halves += 1;
            }
            // The true reduced argument is in [0, 1]; the positive tail
            // beyond degree 18 is <= e / 19! < 2^-52.
            let mut p = one;
            for n in (1..=18).rev() {
                p = one.add(x.mul(p).mul(Iv::point(f64::from(n)).recip()));
            }
            p = p.add(remainder);
            for _ in 0..halves {
                p = p.mul(p);
            }
            p
        },
        levels,
    )
}

/// A binary64 tower along a word: escaped at a height, or bounded with its
/// Lyapunov exponent, the mean of `ln|ln b_k · y_{k+1}|` after a burn-in.
#[derive(Debug, PartialEq)]
enum Ride {
    Escaped(usize),
    Bounded(f64),
}

/// Climbs `y ← b^y` from one along `word` for up to `levels` levels, handing
/// each level, its `ln b` and its new `y` to `visit`. Returns the height at
/// which `y` passes `CAP`, if it does.
fn climb(word: Word, levels: usize, mut visit: impl FnMut(usize, f64, f64)) -> Option<usize> {
    let [plastic, golden] = ["plastic", "golden"].map(|name| get(name).value.mid());
    let (lp, lg) = (plastic.ln(), golden.ln());
    let mut y = 1.0f64;
    for (k, letter) in word.letters().take(levels).enumerate() {
        let (b, lb) = if letter { (golden, lg) } else { (plastic, lp) };
        y = b.powf(y);
        if y > CAP {
            return Some(k + 1);
        }
        visit(k, lb, y);
    }
    None
}

fn ride(word: Word, levels: usize) -> Ride {
    let burn = levels / 100;
    let mut sum = 0.0f64;
    let escaped = climb(word, levels, |k, lb, y| {
        if k >= burn {
            sum += (lb * y).abs().ln();
        }
    });
    match escaped {
        Some(height) => Ride::Escaped(height),
        None => Ride::Bounded(sum / (levels - burn) as f64),
    }
}

/// Level caps at which the edge is bracketed, each ten times the last.
const EDGE_CAPS: [usize; 3] = [DIAL_LEVELS, 10 * DIAL_LEVELS, 100 * DIAL_LEVELS];
/// Word phases at which the edge is bracketed.
const EDGE_PHASES: [f64; 3] = [0.0, 0.37, 0.81];

/// Bisect the density between `lo`, bounded for `cap` levels, and `hi`, which
/// escapes within them. Returns `(bounded, escaped)`.
fn bisect(mut lo: Word, mut hi: Word, cap: usize) -> (Word, Word) {
    let escapes = |word| climb(word, cap, |_, _, _| ()).is_some();
    assert!(!escapes(lo));
    assert!(escapes(hi));
    while hi.density - lo.density > 1 << 12 {
        let mid = Word {
            density: lo.density + (hi.density - lo.density) / 2,
            ..lo
        };
        if escapes(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (lo, hi)
}

/// The edge at one phase: its bracket at each level cap and the limit
/// `α∞` extrapolated from them.
struct Edge {
    brackets: [(Word, Word); 3],
    limit: f64,
}

/// A word that escapes within one cap escapes within the next, so each search
/// starts from the last escaped end and from `1e-7` below it. Next to the edge
/// escape waits about `K/ε` levels, so the escaped end at cap `N` sits near
/// `α∞ + K/N`, and the last two caps give `α∞`.
///
/// `seeded` starts each cap's search from that law at the rational break
/// instead: the rational-word probe measures escape less than eight periods
/// after the first break, and `K/ε` predicts that break. It only places the
/// two ends: `bisect` still climbs both words and rejects the bracket if
/// either prediction is wrong.
fn edge(phase: f64, caps: [usize; 3], seeded: bool) -> Edge {
    let (mut lo, mut hi) = (Word::at(0.47, phase), Word::at(0.49, phase));
    let brackets = caps.map(|cap| {
        if seeded {
            let q = EDGE_Q as f64;
            let k = (1.0 - (q * phase).fract()) / q;
            let density = |n: usize| EDGE_P as f64 / q + k / n as f64;
            lo = Word::at(density(cap), phase);
            hi = Word::at(density(cap - 8 * EDGE_Q as usize), phase);
        }
        let bracket = bisect(lo, hi, cap);
        hi = bracket.1;
        lo = hi.with_alpha(hi.alpha() - 1e-7);
        bracket
    });
    let [n, m] = [caps[1], caps[2]].map(|cap| cap as f64);
    let [a, b] = [brackets[1].1, brackets[2].1].map(Word::alpha);
    Edge {
        brackets,
        limit: (m * b - n * a) / (m - n),
    }
}

/// The edge at each of `EDGE_PHASES`.
fn edges(caps: [usize; 3], seeded: bool) -> [Edge; 3] {
    std::thread::scope(|scope| {
        EDGE_PHASES
            .map(|phase| scope.spawn(move || edge(phase, caps, seeded)))
            .map(|worker| worker.join().expect("tower phase computation panicked"))
    })
}

/// The edges, computed once. The example searches blind at `EDGE_CAPS` and
/// prints the full census. The tests seed three smaller, well-separated caps
/// that resolve the same edge to their stated precision; one of them replays
/// the blind search on request.
static EDGES: LazyLock<[Edge; 3]> = LazyLock::new(|| {
    if cfg!(test) {
        edges([50_000, 500_000, 4_000_000], true)
    } else {
        edges(EDGE_CAPS, false)
    }
});

/// `α∞`: the mean of the phases' limits.
fn limit() -> f64 {
    EDGES.iter().map(|e| e.limit).sum::<f64>() / EDGES.len() as f64
}

/// How far apart the phases put a value of their edges.
fn spread(value: impl Fn(&Edge) -> f64) -> f64 {
    let (lo, hi) = EDGES
        .iter()
        .map(value)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
    hi - lo
}

/// The longest stretch of levels whose bases alternate.
fn longest_alternation(word: Word, levels: usize) -> usize {
    let (mut best, mut run) = (1, 1);
    for k in 1..levels {
        run = if word.golden(k) != word.golden(k - 1) {
            run + 1
        } else {
            1
        };
        best = best.max(run);
    }
    best
}

/// Least-squares slope of `ln h` against `ln ε`.
fn log_log_slope(points: &[(f64, usize)]) -> f64 {
    let xy: Vec<(f64, f64)> = points
        .iter()
        .map(|&(eps, h)| (eps.ln(), (h as f64).ln()))
        .collect();
    let n = xy.len() as f64;
    let (mx, my) = (
        xy.iter().map(|p| p.0).sum::<f64>() / n,
        xy.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let sxy: f64 = xy.iter().map(|(x, y)| (x - mx) * (y - my)).sum();
    let sxx: f64 = xy.iter().map(|(x, _)| (x - mx) * (x - mx)).sum();
    sxy / sxx
}

/// Distances past `α∞` where escape follows `h ≈ 6/√ε`.
const ROOT_EPS: [f64; 9] = [1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6];
/// Distances past `α∞` where escape waits about `K/ε` levels.
const WAIT_EPS: [f64; 5] = [1e-7, 3e-8, 1e-8, 3e-9, 1e-9];
/// Distances below `α∞` at which the Lyapunov exponent is read.
const BELOW_EPS: [f64; 9] = [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10];

/// Escape heights at `α∞ + ε` for each `ε`, at the given phase.
fn escape_heights(phase: f64, eps: &[f64]) -> Vec<(f64, usize)> {
    eps.iter()
        .map(
            |&eps| match ride(Word::at(limit() + eps, phase), EDGE_CAPS[2]) {
                Ride::Escaped(h) => (eps, h),
                Ride::Bounded(_) => panic!("no escape at α∞ + {eps}"),
            },
        )
        .collect()
}

/// The Lyapunov exponent at `α∞ − ε`, phase 0, over the largest cap.
fn lyapunov_below(eps: f64) -> f64 {
    match ride(Word::at(limit() - eps, 0.0), EDGE_CAPS[2]) {
        Ride::Bounded(lyapunov) => lyapunov,
        Ride::Escaped(h) => panic!("escape at α∞ − {eps}, height {h}"),
    }
}

pub(super) fn golden_density_dial() {
    let phi = get("golden").value.mid();
    println!(
        "\nGolden-density dial: level k takes golden when k·α crosses an integer, plastic otherwise"
    );
    for (label, alpha) in [
        ("0", 0.0),
        ("0.1", 0.1),
        ("0.2", 0.2),
        ("0.3", 0.3),
        ("1/φ²", 1.0 / (phi * phi)),
        ("0.4", 0.4),
        ("0.45", 0.45),
        ("0.47", 0.47),
    ] {
        match ride(Word::at(alpha, 0.0), 2 * DIAL_LEVELS) {
            Ride::Bounded(lyapunov) => println!(
                "  α = {label:<5} bounded through {} levels, Lyapunov exponent {lyapunov:.9}",
                2 * DIAL_LEVELS
            ),
            Ride::Escaped(h) => println!("  α = {label:<5} escapes at height {h}"),
        }
    }
    let plastic = settle(&[get("plastic")]).unwrap().log_product;
    println!(
        "  ln of plastic's certified multiplier: {:.9}",
        plastic.mid().ln()
    );

    println!("\nEdge: bounded below, escaped above, at each level cap (binary64)");
    for (phase, edge) in EDGE_PHASES.iter().zip(EDGES.iter()) {
        for (cap, (lo, hi)) in EDGE_CAPS.iter().zip(&edge.brackets) {
            println!(
                "  phase {phase:.2}, cap {cap:>8}: [{:.12}, {:.12}]",
                lo.alpha(),
                hi.alpha()
            );
        }
        println!("  phase {phase:.2}, limit: α∞ = {:.12}", edge.limit);
    }
    for (i, cap) in EDGE_CAPS.iter().enumerate() {
        println!(
            "  spread across phases at cap {cap:>8}: {:.1e}",
            spread(|e| e.brackets[i].1.alpha())
        );
    }
    println!(
        "  α∞ = {:.12}; spread of the phases' limits {:.1e}",
        limit(),
        spread(|e| e.limit)
    );
    let past = Word::at(limit() + 1e-6, 0.0);
    let certified = dial_crossing(past, 4 * DIAL_LEVELS);
    println!(
        "  phase 0, density {}/2^{DENSITY_BITS} (estimated edge + 1e-6): first level certified above {CAP}: {}",
        past.density,
        certified.map_or("uncertified".into(), |h| h.to_string())
    );
    for side in [-1e-4, 1e-4] {
        println!(
            "  longest alternating run at α∞ {side:+e}: {} levels",
            longest_alternation(Word::at(limit() + side, 0.0), 4 * DIAL_LEVELS)
        );
    }

    println!(
        "\nApproach from below, phase 0: λ = Lyapunov exponent over {} levels",
        EDGE_CAPS[2]
    );
    for eps in BELOW_EPS {
        let lyapunov = lyapunov_below(eps);
        println!(
            "  α∞ − {eps:.0e}: λ = {lyapunov:.7}  λ/√ε = {:.4}",
            lyapunov / eps.sqrt()
        );
    }

    println!("\nEscape past the edge: h = height past {CAP}");
    let root = escape_heights(0.0, &ROOT_EPS);
    for &(eps, h) in &root {
        println!(
            "  phase 0.00, α∞ + {eps:.0e}: h = {h:>7}  h√ε = {:.3}",
            h as f64 * eps.sqrt()
        );
    }
    println!(
        "  log-log slope for ε from 1e-2 to 1e-6: {:.4}",
        log_log_slope(&root)
    );
    for phase in [0.0, 0.37] {
        for (eps, h) in escape_heights(phase, &WAIT_EPS) {
            println!(
                "  phase {phase:.2}, α∞ + {eps:.0e}: h = {h:>7}  h√ε = {:.3}  hε = {:.3e}",
                h as f64 * eps.sqrt(),
                h as f64 * eps
            );
        }
    }
}

/// Levels each orbit runs beyond a gap window: the attractor's burn-in
/// before it and the repeller's start after it. Next to the edge both orbits
/// converge within about `1/|λ| ≈ 3000` levels, far inside this margin.
const GAP_MARGIN: usize = DIAL_LEVELS;
/// Levels over which the gap is read at each distance below the edge.
const GAP_LEVELS: usize = 20 * DIAL_LEVELS;
/// Distances below `α∞` at which the gap is read.
const GAP_EPS: [f64; 8] = [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9];
/// Windows over which the least gap is taken next to the edge.
const GAP_WINDOWS: [usize; 3] = [DIAL_LEVELS, 10 * DIAL_LEVELS, 100 * DIAL_LEVELS];

/// The gap between the repelling and the attracting orbit over one window.
#[derive(Debug)]
struct Gap {
    least: f64,
    /// Level of the least gap.
    at: usize,
    mean: f64,
}

/// The gap `r_k − a_k` along a word below the edge, over each window of
/// levels starting at `GAP_MARGIN`. The attracting orbit `a` runs forward
/// from 1. The repelling orbit `r` runs backward by `r_k = ln r_{k+1} / ln b_k`
/// from `CAP` at the far end, the inverse of one tower level.
fn gaps(word: Word, windows: &[usize]) -> Vec<Gap> {
    let [plastic, golden] = ["plastic", "golden"].map(|name| get(name).value.mid());
    let base = |k: usize| if word.golden(k) { golden } else { plastic };
    let end = windows.iter().max().map_or(0, |n| n + 2 * GAP_MARGIN);
    let mut gap = Vec::with_capacity(end);
    let mut y = 1.0f64;
    for k in 0..end {
        gap.push(y);
        y = base(k).powf(y);
        assert!(y < CAP, "escaped at level {}", k + 1);
    }
    let mut r = CAP;
    for k in (0..end).rev() {
        r = r.ln() / base(k).ln();
        gap[k] = r - gap[k];
    }
    windows
        .iter()
        .map(|&n| {
            let window = &gap[GAP_MARGIN..GAP_MARGIN + n];
            let (at, &least) = window
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            Gap {
                least,
                at: GAP_MARGIN + at,
                mean: window.iter().sum::<f64>() / n as f64,
            }
        })
        .collect()
}

pub(super) fn edge_gaps() {
    println!(
        "\nBelow the edge, phase 0: gap r − a between the repelling and attracting orbits over {GAP_LEVELS} levels"
    );
    for eps in GAP_EPS {
        let [gap] = gaps(Word::at(limit() - eps, 0.0), &[GAP_LEVELS])
            .try_into()
            .unwrap();
        println!(
            "  α∞ − {eps:.0e}: least {:.4e}  mean {:.4e}  least/√ε {:.4}  mean/√ε {:.4}",
            gap.least,
            gap.mean,
            gap.least / eps.sqrt(),
            gap.mean / eps.sqrt()
        );
    }
    println!("\nAt α∞ − 1e-9: least gap by window length");
    for phase in EDGE_PHASES {
        let word = Word::at(limit() - 1e-9, phase);
        for (n, gap) in GAP_WINDOWS.iter().zip(gaps(word, &GAP_WINDOWS)) {
            println!(
                "  phase {phase:.2}, {n:>8} levels: least {:.4e} at level {:>8}  mean {:.4e}",
                gap.least, gap.at, gap.mean
            );
        }
    }
    println!(
        "\nExtrapolated edge minus rational candidate: α∞ − 191/399 = {:.1e}",
        limit() - EDGE_P as f64 / EDGE_Q as f64
    );
    let lyapunov = lyapunov_below(1e-10);
    for (p, q) in [(146, 305), (EDGE_P, EDGE_Q), (45, 94)] {
        let bases = periodic_word(p, q);
        match settle_widened(&bases, CYCLE_ROOM) {
            Some(cycle) => {
                let product = cycle.log_product;
                let exponent = product.lo.abs().max(product.hi.abs()).ln() / q as f64;
                println!(
                    "  density {p}/{q}: certified {q}-cycle, multiplier {}, ln|multiplier|/{q} = {exponent:.7e}",
                    show(product)
                );
            }
            None => println!(
                "  density {p}/{q}: escapes at height {}",
                escape(&bases, 10_000).map_or("uncertified".into(), |h| h.to_string())
            ),
        }
    }
    println!("  measured exponent at α∞ − 1e-10: {lyapunov:.7e}");
    for phase in WAIT_PHASES {
        for eps in [1e-7, 1e-8, 1e-9] {
            let word = break_word(eps, phase);
            let (broken, h) = break_and_escape(word);
            println!(
                "  rounded 191/399 + {eps:.0e}, phase {phase:.2}: K(θ)/ε = {:.1}, first changed level {broken}, escape level {h}, {} levels later",
                lattice_wait(word),
                h - broken
            );
        }
    }
}

/// Rational candidate near the extrapolated escape boundary.
const EDGE_P: u64 = 191;
const EDGE_Q: u64 = 399;
/// Widening that certifies the cycles of a few hundred levels near the edge.
const CYCLE_ROOM: f64 = 1e-9;

/// One period of the phase-0 word of density `p/q`, in exact integers.
fn periodic_word(p: u64, q: u64) -> Vec<Station> {
    let [plastic, golden] = ["plastic", "golden"].map(get);
    (0..q)
        .map(|k| {
            if (k + 1) * p / q != k * p / q {
                golden
            } else {
                plastic
            }
        })
        .collect()
}

/// Phases at which the first break and escape past 191/399 are compared
/// with the lattice wait.
const WAIT_PHASES: [f64; 4] = [0.0, 0.37, 0.5, 0.81];

/// The rounded word of density 191/399 + `eps` at `phase`.
fn break_word(eps: f64, phase: f64) -> Word {
    Word::at(EDGE_P as f64 / EDGE_Q as f64 + eps, phase)
}

/// `K(θ)/ε` for the rounded word, exactly: the points `θ + k·191/399` sit on
/// the 1/399 lattice, the closest one below an integer is `K(θ) = (1 − {399θ})/399`
/// short of it, and the extra density `ε` closes that gap after `K(θ)/ε`
/// levels. In units of `2^-48`, `399ε = δ` and `{399θ} = 399·phase mod 2^48`.
fn lattice_wait(word: Word) -> f64 {
    let scale = 1u128 << DENSITY_BITS;
    let delta = EDGE_Q as u128 * u128::from(word.density) - EDGE_P as u128 * scale;
    let rest = EDGE_Q as u128 * u128::from(word.phase) % scale;
    (scale - rest) as f64 / delta as f64
}

/// Return two one-based heights on a word just past 191/399: the first letter
/// that differs from the letter 399 levels earlier, and the first iterate above the cap.
fn break_and_escape(word: Word) -> (usize, usize) {
    let q = EDGE_Q as usize;
    let broken = (q..)
        .find(|&k| word.golden(k) != word.golden(k - q))
        .unwrap();
    let Ride::Escaped(h) = ride(word, EDGE_CAPS[2]) else {
        panic!("no escape on {word:?}")
    };
    (broken + 1, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_dial_stays_stable_below_the_edge_and_starts_at_plastic() {
        let phi = get("golden").value.mid();
        for alpha in [0.0, 0.1, 0.2, 0.3, 1.0 / (phi * phi), 0.4, 0.45, 0.47] {
            let Ride::Bounded(lyapunov) = ride(Word::at(alpha, 0.0), 2 * DIAL_LEVELS) else {
                panic!("escaped at {alpha}");
            };
            assert!(lyapunov < 0.0, "{alpha}: {lyapunov}");
        }
        let Ride::Bounded(at_zero) = ride(Word::at(0.0, 0.0), 2 * DIAL_LEVELS) else {
            unreachable!()
        };
        let multiplier = settle(&[get("plastic")]).unwrap().log_product.mid();
        assert!((at_zero - multiplier.ln()).abs() < 1e-9, "{at_zero}");
    }

    #[test]
    fn edge_brackets_agree_across_phases_more_closely_as_the_cap_grows() {
        let spreads = [0, 1, 2].map(|i| spread(|e| e.brackets[i].1.alpha()));
        assert!(spreads[1] < spreads[0] / 5.0, "{spreads:?}");
        assert!(spreads[2] < spreads[1] / 5.0, "{spreads:?}");
        assert!(spread(|e| e.limit) < 1e-10);
        assert!(
            0.4786967418 < limit() && limit() < 0.4786967420,
            "{}",
            limit()
        );
    }

    #[test]
    #[ignore = "the example's blind search at its own caps; cargo test --release --example towers -- --ignored blind"]
    fn the_blind_search_at_the_example_caps_finds_the_seeded_edge() {
        let blind = edges(EDGE_CAPS, false);
        let limits = blind.each_ref().map(|e| e.limit);
        let mean = limits.iter().sum::<f64>() / 3.0;
        assert!((mean - limit()).abs() < 1e-11, "{mean} {}", limit());
        for found in limits {
            assert!((found - mean).abs() < 1e-10, "{limits:?}");
        }
    }

    #[test]
    fn escape_just_past_the_edge_is_certified_and_follows_the_square_root_law() {
        let past = Word::at(limit() + 1e-6, 0.0);
        assert_eq!(dial_crossing(past, 4 * DIAL_LEVELS), Some(5952));
        let slope = log_log_slope(&escape_heights(0.0, &ROOT_EPS));
        assert!((slope + 0.5).abs() < 0.1, "{slope}");
    }

    #[test]
    fn next_to_the_edge_escape_waits_like_one_over_the_distance() {
        let h = escape_heights(0.0, &[1e-6, 1e-8, 1e-9]);
        let wait = |(eps, h): (f64, usize)| h as f64 * eps;
        let root = |(eps, h): (f64, usize)| h as f64 * eps.sqrt();
        assert!((wait(h[1]) / wait(h[2]) - 1.0).abs() < 0.1, "{h:?}");
        assert!(root(h[2]) > 2.0 * root(h[0]), "{h:?}");
    }

    #[test]
    fn the_lyapunov_exponent_stays_negative_at_the_edge() {
        for eps in [1e-8, 1e-9] {
            let lyapunov = lyapunov_below(eps);
            assert!(lyapunov < -3e-4, "{eps}: {lyapunov}");
        }
    }

    #[test]
    fn the_certified_191_over_399_cycle_matches_the_sampled_plateau() {
        let edge = EDGE_P as f64 / EDGE_Q as f64;
        assert!((limit() - edge).abs() < 1e-11, "{}", limit());
        let cycle =
            settle_widened(&periodic_word(EDGE_P, EDGE_Q), CYCLE_ROOM).expect("191/399 settles");
        let product = cycle.log_product;
        assert!(0.0 < product.lo && product.hi < 1.0, "{product:?}");
        let plateau = lyapunov_below(1e-10);
        for end in [product.lo, product.hi] {
            let exponent = end.abs().ln() / EDGE_Q as f64;
            assert!((exponent - plateau).abs() < 1e-7, "{exponent} {plateau}");
        }
        assert!(settle_widened(&periodic_word(146, 305), CYCLE_ROOM).is_some());
        let neighbour = periodic_word(45, 94);
        assert!(settle_widened(&neighbour, CYCLE_ROOM).is_none());
        assert!(escape(&neighbour, 10_000).is_some());
    }

    #[test]
    fn just_past_191_over_399_escape_follows_the_first_break_of_period_399() {
        for (eps, first) in [(1e-7, 25231), (1e-8, 250666), (1e-9, 2506612)] {
            let word = break_word(eps, 0.0);
            let (broken, h) = break_and_escape(word);
            // Independent reference: the first excess cumulative hit over the
            // exact rational word must occur at the first changed level.
            let first_hit = (1..=h).find(|&n| {
                let n = n as u128;
                ((n * u128::from(word.density)) >> DENSITY_BITS)
                    != n * u128::from(EDGE_P) / u128::from(EDGE_Q)
            });
            assert_eq!(first_hit, Some(broken));
            assert_eq!(broken, first);
            let expected = 1.0 / (EDGE_Q as f64 * eps);
            assert!(
                (broken as f64 / expected - 1.0).abs() < 0.01,
                "{eps}: {broken}"
            );
            assert_eq!(h - broken, 1854);
        }
    }

    #[test]
    fn the_first_break_past_191_over_399_waits_for_the_lattice_gap_at_every_phase() {
        // Delays after the break at ε = 1e-7, by phase; at 1e-8 and 1e-9 every
        // sampled phase waits 1854 levels.
        for (phase, delay) in WAIT_PHASES.into_iter().zip([1854, 1931, 1878, 1856]) {
            for eps in [1e-7, 1e-8, 1e-9] {
                let word = break_word(eps, phase);
                let (broken, h) = break_and_escape(word);
                let wait = lattice_wait(word);
                assert!(
                    wait <= broken as f64 && (broken as f64) < wait + EDGE_Q as f64,
                    "phase {phase}, {eps}: {broken} against {wait}"
                );
                let expected = if eps < 5e-8 { 1854 } else { delay };
                assert_eq!(h - broken, expected, "phase {phase}, {eps}");
            }
        }
    }

    #[test]
    fn below_the_edge_the_attractor_and_repeller_stay_apart() {
        // Down to 1e-6 the gap closes like the square root of the distance.
        let [far, near] = [1e-4, 1e-6].map(|eps| {
            let [gap] = gaps(Word::at(limit() - eps, 0.0), &[DIAL_LEVELS])
                .try_into()
                .unwrap();
            gap.mean / eps.sqrt()
        });
        assert!((far / near - 1.0).abs() < 0.02, "{far} {near}");
        // Next to the edge the least gap stops falling as the window grows.
        for phase in EDGE_PHASES {
            let windows = gaps(Word::at(limit() - 1e-9, phase), &GAP_WINDOWS[..2]);
            assert_eq!(windows[0].least, windows[1].least, "{phase}");
            assert!(windows[0].least > 8e-4, "{phase}: {:?}", windows[0]);
        }
    }
}
