//! Power towers over the cubic stations: settled limits, alternating cycles,
//! every short station cycle and plastic's budget, escape heights, plastic's
//! partner threshold, the linger law at the `e^(1/e)` fold, the Salem rung
//! towers, the tree rung that first escapes, and the certified cycle at
//! 191/399 near the golden-density dial's measured edge.
//! Every number in docs/research/phase/towers.md is printed here. Except for
//! the linger table and the golden-density dial, which are plain binary64
//! iterations, each value is an outward-padded interval enclosure.
//!
//! ```sh
//! cargo run --release --example towers
//! ```

use dial::{edge_gaps, golden_density_dial};

#[path = "towers/dial.rs"]
mod dial;

use morph::cubic::{CubicStep, Orientation, Orientation::Forward, Orientation::Reciprocal};

/// Margin assumed for platform libm calls. Rust does not guarantee it;
/// the finite-word escape check uses bounded series instead.
const LIBM_ULPS: u32 = 4;
/// A tower has escaped once it passes this height.
const CAP: f64 = 100.0;

/// A closed interval known to contain the exact value.
#[derive(Clone, Copy, Debug)]
struct Iv {
    lo: f64,
    hi: f64,
}

fn down(mut x: f64, ulps: u32) -> f64 {
    for _ in 0..ulps {
        x = x.next_down();
    }
    x
}

fn up(mut x: f64, ulps: u32) -> f64 {
    for _ in 0..ulps {
        x = x.next_up();
    }
    x
}

impl Iv {
    fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    fn width(self) -> f64 {
        self.hi - self.lo
    }

    fn mid(self) -> f64 {
        0.5 * (self.lo + self.hi)
    }

    fn inside(self, outer: Self) -> bool {
        outer.lo < self.lo && self.hi < outer.hi
    }

    fn widen(self, by: f64) -> Self {
        Self {
            lo: self.lo - by,
            hi: self.hi + by,
        }
    }

    fn add(self, o: Self) -> Self {
        Self {
            lo: down(self.lo + o.lo, 1),
            hi: up(self.hi + o.hi, 1),
        }
    }

    fn mul(self, o: Self) -> Self {
        let c = [
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        ];
        Self {
            lo: down(c.into_iter().fold(f64::INFINITY, f64::min), 1),
            hi: up(c.into_iter().fold(f64::NEG_INFINITY, f64::max), 1),
        }
    }

    /// The reciprocal of an interval of one sign.
    fn recip(self) -> Self {
        assert!(self.lo > 0.0 || self.hi < 0.0, "reciprocal across zero");
        Self {
            lo: down(1.0 / self.hi, 1),
            hi: up(1.0 / self.lo, 1),
        }
    }

    fn ln(self) -> Self {
        Self {
            lo: down(self.lo.ln(), LIBM_ULPS),
            hi: up(self.hi.ln(), LIBM_ULPS),
        }
    }

    fn exp(self) -> Self {
        Self {
            lo: down(self.lo.exp(), LIBM_ULPS).max(0.0),
            hi: up(self.hi.exp(), LIBM_ULPS),
        }
    }

    /// `base^self` for a positive base.
    fn under(self, base: Self) -> Self {
        self.mul(base.ln()).exp()
    }
}

/// A named cubic station: the forward root of `r³ = 1 + q r` or its inverse.
#[derive(Clone, Copy)]
struct Station {
    name: &'static str,
    value: Iv,
}

/// Encloses morph's station factor by a sign change of its own cubic:
/// `x³ − q x − 1` for a forward root, `x³ + q x² − 1` for its reciprocal.
fn station(name: &'static str, q: i8, orientation: Orientation) -> Station {
    let factor = CubicStep::new(f64::from(q), orientation)
        .and_then(|step| step.scale().factor())
        .expect("named station");
    let qi = Iv::point(f64::from(q));
    let cubic = |x: f64| {
        let x = Iv::point(x);
        let xx = x.mul(x);
        let lead = xx.mul(x);
        let middle = match orientation {
            Forward => qi.mul(x).mul(Iv::point(-1.0)),
            Reciprocal => qi.mul(xx),
        };
        lead.add(middle).add(Iv::point(-1.0))
    };
    // Each cubic is negative just below its positive root and positive above.
    for ulps in 1..64 {
        let (lo, hi) = (down(factor, ulps), up(factor, ulps));
        if cubic(lo).hi < 0.0 && cubic(hi).lo > 0.0 {
            return Station {
                name,
                value: Iv { lo, hi },
            };
        }
    }
    panic!("{name}: no certified sign change near morph's factor");
}

fn stations() -> [Station; 6] {
    [
        station("plastic", 1, Forward),
        station("1/plastic", 1, Reciprocal),
        station("supergolden", -1, Reciprocal),
        station("1/supergolden", -1, Forward),
        station("golden", 2, Forward),
        station("1/golden", 2, Reciprocal),
    ]
}

fn get(name: &str) -> Station {
    stations()
        .into_iter()
        .find(|s| s.name == name)
        .expect("station name")
}

/// Applies one full cycle of bases, top of the tower first, and returns the
/// value after each base: `y_1 = a_1^y`, `y_2 = a_2^y_1`, ….
fn lap(bases: &[Station], mut y: Iv) -> impl Iterator<Item = Iv> + '_ {
    bases.iter().map(move |base| {
        y = y.under(base.value);
        y
    })
}

/// Successive endpoints, including the first fixed interval. A lap is a
/// pure composition of `Iv::under` for these bases: once both endpoint bits
/// repeat, every remaining lap would give the same interval.
fn endpoints(bases: &[Station], start: Iv) -> impl Iterator<Item = Iv> + '_ {
    let mut state = Some(start);
    std::iter::from_fn(move || {
        let y = state?;
        let next = lap(bases, y).last().unwrap();
        state = (next.lo.to_bits() != y.lo.to_bits() || next.hi.to_bits() != y.hi.to_bits())
            .then_some(next);
        Some(next)
    })
}

/// A certified settled cycle: one enclosure per phase, and the enclosed
/// multiplier `∏ ln y_i`.
struct Settled {
    phases: Vec<Iv>,
    log_product: Iv,
    contraction: f64,
}

/// Encloses the cycle a tower over `bases` settles into from `y_0 = 1`.
///
/// Iterate an enclosure from one, widen it to `Z`, and check that one lap
/// maps `Z` strictly into itself while its derivative, `∏ ln a_i · y_{i+1}`,
/// stays below one in size on `Z`. Then `Z` holds exactly one fixed point,
/// every enclosed iterate stays in `Z`, and the tower converges to it.
fn settle(bases: &[Station]) -> Option<Settled> {
    settle_widened(bases, 1e-13)
}

/// [`settle`] with the iterate widened by `by` before the lap check. A long
/// cycle gathers more rounding per lap, so its enclosure needs more room.
fn settle_widened(bases: &[Station], by: f64) -> Option<Settled> {
    let start = Iv::point(1.0);
    // The cap still binds. Measured once over the 1907 cycles of lengths 2
    // to 5 that settle: 1906 repeat an interval within 37 laps, one never.
    let y = endpoints(bases, start)
        .take(4000)
        .try_fold(start, |_, y| if y.hi > CAP { None } else { Some(y) })?;
    let z = y.widen(by);
    let mut image = z;
    let mut slope = Iv::point(1.0);
    for (base, y) in bases.iter().zip(lap(bases, z)) {
        image = y;
        slope = slope.mul(base.value.ln()).mul(y);
    }
    let contraction = slope.lo.abs().max(slope.hi.abs());
    if !image.inside(z) || contraction >= 1.0 {
        return None;
    }
    // Shrink: the fixed point stays inside every image of Z.
    let z = endpoints(bases, image).take(200).last().unwrap();
    let phases: Vec<_> = lap(bases, z).collect();
    let log_product = phases.iter().fold(Iv::point(1.0), |p, y| p.mul(y.ln()));
    Some(Settled {
        phases,
        log_product,
        contraction,
    })
}

/// The height at which a tower over the cycle `bases` first passes `CAP`.
fn escape(bases: &[Station], levels: usize) -> Option<usize> {
    escape_along(|k| bases[k % bases.len()].value, levels)
}

/// The height at which a tower whose level `k` (from 0) uses `base(k)` first
/// passes `CAP`, certified: every earlier enclosure lies wholly below it and
/// this one wholly above. `None` if a level straddles the cap or no level
/// passes it.
fn escape_along(base: impl Fn(usize) -> Iv, levels: usize) -> Option<usize> {
    first_crossing(|k, y| y.under(base(k)), levels)
}

fn first_crossing(mut step: impl FnMut(usize, Iv) -> Iv, levels: usize) -> Option<usize> {
    let mut y = Iv::point(1.0);
    for k in 0..levels {
        y = step(k, y);
        if y.lo > CAP {
            return Some(k + 1);
        }
        if y.hi >= CAP {
            return None;
        }
    }
    None
}

/// Encloses a root of `f` on `[lo, hi]` where `f` is certified negative at
/// `lo` and positive at `hi`, by bisection on certified signs.
fn bracket(f: impl Fn(f64) -> Iv, mut lo: f64, mut hi: f64) -> Iv {
    assert!(f(lo).hi < 0.0 && f(hi).lo > 0.0, "no certified sign change");
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        let v = f(mid);
        if v.hi < 0.0 {
            lo = mid;
        } else if v.lo > 0.0 {
            hi = mid;
        } else {
            break;
        }
    }
    Iv { lo, hi }
}

/// The repelling fixed point of `y ↦ b^y` above `e`, where `b^y − y` turns positive.
fn repelling(base: Station) -> Iv {
    bracket(
        |y| {
            let y = Iv::point(y);
            y.under(base.value).add(y.mul(Iv::point(-1.0)))
        },
        3.0,
        20.0,
    )
}

/// The base `b*` at which the alternating tower `a, b, a, b, …` folds.
///
/// At a fold the 2-cycle `y = a^z`, `z = b^y` has `ln y · ln z = 1`. With
/// `ln y = z ln a` this is `z ln a · ln z = 1`, increasing in `z > 1`; then
/// `y = a^z` and `ln b* = ln z / y`.
fn partner_threshold(a: Station) -> (Iv, Iv, Iv) {
    let la = a.value.ln();
    let z = bracket(
        |z| {
            let z = Iv::point(z);
            z.mul(la).mul(z.ln()).add(Iv::point(-1.0))
        },
        1.5,
        20.0,
    );
    let y = z.under(a.value);
    let b = z.ln().mul(y.recip()).exp();
    (b, y, z)
}

/// The fold base `e^(1/e)`, beyond which a single tower escapes.
fn fold() -> f64 {
    (1.0 / std::f64::consts::E).exp()
}

/// The linger constant: near the fold a tower spends about `C/√ε` levels.
fn linger_constant() -> f64 {
    let e = std::f64::consts::E;
    std::f64::consts::PI * 2f64.sqrt() * (1.0 / (2.0 * e) - 0.5).exp()
}

/// Height at which the binary64 tower over `b` first passes `CAP`.
fn linger(b: f64) -> usize {
    let mut y = 1.0f64;
    let mut height = 0;
    while y <= CAP {
        y = b.powf(y);
        height += 1;
    }
    height
}

/// Short-arm law `P_{1,2} = x³ − x − 1` (plastic's), lowest power first.
const PLASTIC_ARMS: [i64; 4] = [-1, -1, 0, 1];
/// Short-arm law `P_{1,3} = x⁴ − x² − x − 1 = (x + 1)(x³ − x² − 1)` (Narayana's).
const NARAYANA_ARMS: [i64; 5] = [-1, -1, -1, 0, 1];
/// `x⁵ − x⁴ − x³ + x² − 1`, the law of the third-smallest Pisot number θ₃.
const THETA3: [i64; 6] = [-1, 0, 1, -1, -1, 1];

/// Encloses an integer polynomial, lowest power first, at the point `x`.
fn eval(law: &[i64], x: f64) -> Iv {
    let x = Iv::point(x);
    law.iter().rev().fold(Iv::point(0.0), |acc, &k| {
        acc.mul(x).add(Iv::point(k as f64))
    })
}

/// The Coxeter stretch of the star `T(a, b, c)` whose short arms have the
/// law `short` (`P_{a,b}`, lowest power first): the root above one of the
/// blend `x^(c+2) P(x) − x^(a+b) P(1/x) = (x − 1) C(x)`. Past the affine rung
/// a star's Coxeter law has exactly one root above one (A'Campo, 1976), so
/// the certified sign change on `[1.01, 2]` encloses it.
fn star_stretch(short: &[i64], c: usize) -> Iv {
    let d = short.len() - 1;
    let mut blend = vec![0; c + 3 + d];
    for (i, &p) in short.iter().enumerate() {
        blend[c + 2 + i] += p;
        blend[d - i] -= p;
    }
    bracket(|x| eval(&blend, x), 1.01, 2.0)
}

/// A single tower base that is not one of the named stations.
fn rung(value: Iv) -> Station {
    Station {
        name: "rung",
        value,
    }
}

/// The Salem rungs `E_n = T(1, 2, n − 4)` for `n = 10..=30`: rank, stretch
/// and the enclosure its tower settles in.
fn salem_ladder() -> Vec<(usize, Iv, Iv)> {
    (10..=30)
        .map(|n| {
            let stretch = star_stretch(&PLASTIC_ARMS, n - 4);
            let tower = settle(&[rung(stretch)]).expect("Salem rung settles");
            (n, stretch, tower.phases[0])
        })
        .collect()
}

/// `e^(1/e)`, enclosed.
fn fold_iv() -> Iv {
    Iv::point(1.0).exp().recip().exp()
}

fn salem_towers() {
    let plastic = settle(&[get("plastic")]).expect("plastic settles").phases[0];
    println!(
        "\nSalem rungs E_n = T(1, 2, n − 4): tower over the stretch λ_n, gap to ^∞ρ = {}",
        show(plastic)
    );
    let ladder = salem_ladder();
    let gap = |tower: Iv| plastic.add(tower.mul(Iv::point(-1.0)));
    let mut previous: Option<Iv> = None;
    for &(n, stretch, tower) in &ladder {
        let ratio = previous.map(|p| gap(tower).mul(gap(p).recip()));
        previous = Some(tower);
        if n <= 16 || n % 5 == 0 || n == 29 {
            println!(
                "  E{n:<2}  λ = {:.12}  tower {}  gap {:.6e}{}",
                stretch.mid(),
                show(tower),
                gap(tower).mid(),
                ratio.map_or(String::new(), |r| format!("  ratio {:.6}", r.mid()))
            );
        }
    }
    println!("  1/ρ = {:.6}", get("plastic").value.recip().mid());

    let edge = fold_iv();
    let theta3 = bracket(|x| eval(&THETA3, x), 1.4, 1.45);
    let narayana = get("supergolden").value;
    let [r8, r9] = [8, 9].map(|r| star_stretch(&NARAYANA_ARMS, r));
    println!(
        "\nWhere tree towers stop settling: the edge e^(1/e) = {}",
        show(edge)
    );
    println!(
        "  θ₃ = {} < edge < Narayana = {}: {}",
        show(theta3),
        show(narayana),
        theta3.hi < edge.lo && edge.hi < narayana.lo
    );
    println!(
        "  T(1,3,8) λ = {} < edge < T(1,3,9) λ = {}: {}",
        show(r8),
        show(r9),
        r8.hi < edge.lo && edge.hi < r9.lo
    );
    for (name, base) in [("θ₃", theta3), ("T(1,3,8)", r8)] {
        let c = settle(&[rung(base)]).expect("settles below the edge");
        println!(
            "  {name:<8} tower settles at {}  multiplier ln y = {}",
            show(c.phases[0]),
            show(c.log_product)
        );
    }
    let eps = r9.mid() - fold();
    println!(
        "  T(1,3,9) tower escapes past {CAP} at height {}; ε = {eps:.6}, linger law C/√ε = {:.1}",
        escape(&[rung(r9)], 1000).map_or("uncertified".into(), |h| h.to_string()),
        linger_constant() / eps.sqrt()
    );
}

/// Short symbols for `stations()`, in order; odd indices are the reciprocals.
const SYMBOLS: [&str; 6] = ["ρ", "1/ρ", "ψ", "1/ψ", "φ", "1/φ"];

/// What a tower over a cycle of bases does, certified either way.
enum Fate {
    Settles(Settled),
    Escapes(usize),
    Unclassified,
}

fn fate(bases: &[Station]) -> Fate {
    match settle(bases) {
        Some(c) => Fate::Settles(c),
        None => escape(bases, 1000).map_or(Fate::Unclassified, Fate::Escapes),
    }
}

/// Every Lyndon word of length `n` over the six stations: each primitive
/// cycle exactly once, as its least rotation.
fn cycles(n: usize) -> Vec<Vec<usize>> {
    (0..6usize.pow(n as u32))
        .map(|mut code| {
            (0..n)
                .map(|_| {
                    let digit = code % 6;
                    code /= 6;
                    digit
                })
                .collect::<Vec<_>>()
        })
        .filter(|w| (1..n).all(|i| w[i..].iter().chain(&w[..i]).cmp(w.iter()).is_gt()))
        .collect()
}

fn label(word: &[usize]) -> String {
    word.iter()
        .map(|&i| SYMBOLS[i])
        .collect::<Vec<_>>()
        .join(" ")
}

/// The certified fates of every primitive cycle of length `n`.
struct Sweep {
    cycles: usize,
    settled: usize,
    escaped: Vec<(Vec<usize>, usize)>,
    unclassified: usize,
    /// Escaping cycles that contain a reciprocal station.
    reciprocal_escapes: usize,
    /// The largest `|∏ ln y_i|` over the settled cycles.
    widest: f64,
}

fn sweep(n: usize) -> Sweep {
    let all = stations();
    let words = cycles(n);
    let mut out = Sweep {
        cycles: words.len(),
        settled: 0,
        escaped: Vec::new(),
        unclassified: 0,
        reciprocal_escapes: 0,
        widest: 0.0,
    };
    for word in words {
        let bases: Vec<Station> = word.iter().map(|&i| all[i]).collect();
        match fate(&bases) {
            Fate::Settles(c) => {
                out.settled += 1;
                out.widest = out
                    .widest
                    .max(c.log_product.lo.abs().max(c.log_product.hi.abs()));
            }
            Fate::Escapes(h) => {
                if word.iter().any(|i| i % 2 == 1) {
                    out.reciprocal_escapes += 1;
                }
                out.escaped.push((word, h));
            }
            Fate::Unclassified => out.unclassified += 1,
        }
    }
    out
}

/// `m` plastics followed by `k` copies of `base`, top first.
fn budget_word(m: usize, base: Station, k: usize) -> Vec<Station> {
    let mut word = vec![get("plastic"); m];
    word.extend(std::iter::repeat_n(base, k));
    word
}

/// First contracting ordered block, with one certified crossing height per
/// smaller plastic count, starting at zero. An unresolved block proves no minimum.
fn least_plastics(base: Station, k: usize) -> (Vec<usize>, Settled) {
    let mut crossings = Vec::new();
    for m in 0..=20 {
        match fate(&budget_word(m, base, k)) {
            Fate::Escapes(h) => crossings.push(h),
            Fate::Settles(c) => return (crossings, c),
            Fate::Unclassified => panic!("unclassified block: {m} plastics, {k} {}", base.name),
        }
    }
    panic!("no settling block through twenty plastics")
}

fn station_sweep() {
    println!("\nEvery primitive station cycle, up to rotation: certified settle or escape");
    for n in 2..=5 {
        let s = sweep(n);
        println!(
            "  length {n}: {} cycles, {} settle, {} escape, {} unclassified; escapes with a reciprocal: {}; largest settled |∏ ln y| = {:.4}",
            s.cycles,
            s.settled,
            s.escaped.len(),
            s.unclassified,
            s.reciprocal_escapes,
            s.widest
        );
        let heights: Vec<String> = s
            .escaped
            .iter()
            .map(|(w, h)| format!("{} → {h}", label(w)))
            .collect();
        println!("    escape heights: {}", heights.join(", "));
    }

    println!("\nPlastic's budget: one ρ per lap followed by k copies of ψ");
    let [supergolden, golden] = ["supergolden", "golden"].map(get);
    for k in 1..=7 {
        match fate(&budget_word(1, supergolden, k)) {
            Fate::Settles(c) => println!("  ρ ψ^{k}: settles, multiplier {}", show(c.log_product)),
            Fate::Escapes(h) => println!("  ρ ψ^{k}: escapes past {CAP} at height {h}"),
            Fate::Unclassified => println!("  ρ ψ^{k}: unclassified"),
        }
    }
    println!("  Grouped blocks from 1: m plastics followed by k goldens");
    for k in 1..=4 {
        let (crossings, settled) = least_plastics(golden, k);
        println!(
            "  φ^{k}: least m = {}, multiplier {}; escape heights from m = 0 up to the minimum (exclusive): {crossings:?}",
            crossings.len(),
            show(settled.log_product)
        );
    }
}

fn show(iv: Iv) -> String {
    format!("{:.13} ± {:.1e}", iv.mid(), iv.width() / 2.0)
}

fn main() {
    println!(
        "Single towers b^b^b^… from y = 1 (fold at e^(1/e) = {:.12})",
        fold()
    );
    for s in stations() {
        match settle(&[s]) {
            Some(c) => println!(
                "  {:<14} settles at {}  multiplier ln y = {}  contraction ≤ {:.4}",
                s.name,
                show(c.phases[0]),
                show(c.log_product),
                c.contraction
            ),
            None => println!(
                "  {:<14} escapes past {CAP} at height {}",
                s.name,
                escape(&[s], 200).map_or("uncertified".into(), |h| h.to_string())
            ),
        }
    }
    let plastic = get("plastic");
    println!(
        "  plastic's repelling fixed point: {}",
        show(repelling(plastic))
    );

    println!("\nAlternating towers, top base first: phases and multiplier ∏ ln y_i");
    let cycles: [&[&str]; 7] = [
        &["plastic", "supergolden"],
        &["golden", "1/golden"],
        &["supergolden", "1/supergolden"],
        &["1/plastic", "golden"],
        &["plastic", "plastic", "golden"],
        &["plastic", "golden"],
        &["golden", "plastic"],
    ];
    for names in cycles {
        let bases: Vec<Station> = names.iter().map(|n| get(n)).collect();
        let label = names.join(", ");
        match settle(&bases) {
            Some(c) => {
                let phases: Vec<String> = c
                    .phases
                    .iter()
                    .map(|p| format!("{:.10}", p.mid()))
                    .collect();
                println!(
                    "  {label:<28} settles {}  multiplier {}",
                    phases.join(" → "),
                    show(c.log_product)
                );
            }
            None => println!(
                "  {label:<28} escapes past {CAP} at height {}",
                escape(&bases, 1000).map_or("uncertified".into(), |h| h.to_string())
            ),
        }
    }

    let (b, y, z) = partner_threshold(plastic);
    println!(
        "\nPlastic's partner threshold b* (ln y · ln z = 1): {}\n  at y = {}, z = {}\n  supergolden − b* = {:.6}, golden − b* = {:.6}",
        show(b),
        show(y),
        show(z),
        get("supergolden").value.mid() - b.mid(),
        get("golden").value.mid() - b.mid()
    );

    let c = linger_constant();
    println!(
        "\nLinger near the fold (binary64): h = first height past {CAP}, C = π√2·e^(1/(2e) − 1/2) = {c:.6}"
    );
    for k in 2..=8 {
        let b = fold() + 10f64.powi(-k);
        let eps = b - fold();
        let h = linger(b);
        println!(
            "  ε = 1e-{k}: h = {h:>6}  h√ε = {:.6}  C/√ε = {:.1}",
            h as f64 * eps.sqrt(),
            c / eps.sqrt()
        );
    }
    let s = get("supergolden").value.mid();
    println!(
        "  supergolden: ε = {:.6}, h = {}, C/√ε = {:.2}",
        s - fold(),
        linger(s),
        c / (s - fold()).sqrt()
    );

    salem_towers();

    station_sweep();

    golden_density_dial();
    edge_gaps();
}

#[cfg(test)]
#[path = "towers/tests.rs"]
mod tests;
