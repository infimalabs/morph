// Two loxodromic maps with separate centres, played against four discs.
//
// A map z ↦ (az + b)/(cz + d) with ad − bc = 1 stretches by |g′(z)| =
// 1/|cz + d|², and over a disc of centre m and radius r the modulus |cz + d|
// runs exactly between |cm + d| ∓ |c|r. Bounding every one-letter stretch on
// every nested disc of one depth brackets the exponent δ at which the cell
// transfer matrix has spectral radius one: the limit set's Hausdorff
// dimension.
//
// Every bound is computed in interval arithmetic. Each operation rounds to
// nearest and then steps one double outward, so the interval holds the exact
// result for all operands inside its inputs. Map entries start as such
// enclosures, so the brackets concern the exact maps, not stored ones.
use super::screw::{Cx, cdiv, cmul, csub};
use std::collections::HashMap;
use std::f64::consts::{LN_2, PI, SQRT_2};
use std::ops::{Add, Div, Mul, Neg, Sub};

/// A closed interval of reals.
#[derive(Clone, Copy, Debug)]
struct Iv {
    lo: f64,
    hi: f64,
}

impl Iv {
    fn point(x: f64) -> Self {
        Self { lo: x, hi: x }
    }

    /// Both neighbours of a double: holds any real whose nearest double is
    /// `x`, such as std's constants for π and ln 2.
    fn around(x: f64) -> Self {
        Self::outward(x, x)
    }

    /// Rounded-to-nearest endpoints, each stepped one double outward.
    fn outward(lo: f64, hi: f64) -> Self {
        Self {
            lo: lo.next_down(),
            hi: hi.next_up(),
        }
    }

    /// `±size`, for a series tail bounded by `size`.
    fn tail(size: f64) -> Self {
        Self {
            lo: -size,
            hi: size,
        }
    }

    fn mid(self) -> f64 {
        self.lo / 2.0 + self.hi / 2.0
    }

    fn sqr(self) -> Self {
        let (near, far) = if self.lo > 0.0 {
            (self.lo, self.hi)
        } else if self.hi < 0.0 {
            (-self.hi, -self.lo)
        } else {
            (0.0, self.hi.max(-self.lo))
        };
        let lo = if near == 0.0 {
            0.0
        } else {
            (near * near).next_down()
        };
        Self {
            lo,
            hi: (far * far).next_up(),
        }
    }

    /// The root of an interval known to hold only nonnegative reals, such as
    /// a norm whose lower end rounded below zero.
    fn sqrt(self) -> Self {
        Self {
            lo: self.lo.max(0.0).sqrt().next_down().max(0.0),
            hi: self.hi.sqrt().next_up(),
        }
    }

    fn recip(self) -> Self {
        Self::point(1.0) / self
    }
}

impl Add for Iv {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::outward(self.lo + other.lo, self.hi + other.hi)
    }
}

impl Neg for Iv {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
}

impl Sub for Iv {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + -other
    }
}

impl Mul for Iv {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let products = [
            self.lo * other.lo,
            self.lo * other.hi,
            self.hi * other.lo,
            self.hi * other.hi,
        ];
        Self::outward(
            products.into_iter().fold(f64::INFINITY, f64::min),
            products.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

impl Div for Iv {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        assert!(
            other.lo > 0.0 || other.hi < 0.0,
            "division by an interval holding 0"
        );
        let quotients = [
            self.lo / other.lo,
            self.lo / other.hi,
            self.hi / other.lo,
            self.hi / other.hi,
        ];
        Self::outward(
            quotients.into_iter().fold(f64::INFINITY, f64::min),
            quotients.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
}

/// A rectangle of complex numbers.
#[derive(Clone, Copy, Debug)]
struct Cz {
    re: Iv,
    im: Iv,
}

impl Cz {
    fn point((re, im): Cx) -> Self {
        Self {
            re: Iv::point(re),
            im: Iv::point(im),
        }
    }

    fn real(re: Iv) -> Self {
        Self {
            re,
            im: Iv::point(0.0),
        }
    }

    fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    fn scale(self, s: Iv) -> Self {
        Self {
            re: s * self.re,
            im: s * self.im,
        }
    }

    fn norm(self) -> Iv {
        self.re.sqr() + self.im.sqr()
    }

    fn modulus(self) -> Iv {
        self.norm().sqrt()
    }

    /// A point of the rectangle, for display and for choosing centres.
    fn mid(self) -> Cx {
        (self.re.mid(), self.im.mid())
    }
}

impl Add for Cz {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}

impl Neg for Cz {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

impl Sub for Cz {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self + -other
    }
}

impl Mul for Cz {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }
}

/// Enclosures of `[a, b, c, d]` for z ↦ (az + b)/(cz + d), whose exact
/// entries satisfy ad − bc = 1.
type Mobius = [Cz; 4];

/// A Gaussian integer x + iy.
type Gauss = (i128, i128);

/// The unit (3 + 4i)/5 that turns the square pair, times 5.
const TURN: Gauss = (3, 4);

/// The identity turn, times 5.
const STILL: Gauss = (5, 0);

/// A closed disc of double centre and radius: the cells are such discs, each
/// containing the exact disc it stands for.
#[derive(Clone, Copy, Debug)]
struct Disc {
    centre: Cx,
    radius: f64,
}

/// Enclosures of a disc's exact centre and radius.
#[derive(Clone, Copy, Debug)]
struct Ball {
    centre: Cz,
    radius: Iv,
}

impl Disc {
    fn ball(self) -> Ball {
        Ball {
            centre: Cz::point(self.centre),
            radius: Iv::point(self.radius),
        }
    }
}

impl Ball {
    /// A disc containing every disc whose centre and radius lie in the
    /// enclosures: centred inside the rectangle, its radius reaches the
    /// rectangle's farthest corner plus the largest radius.
    fn cover(self) -> Disc {
        let centre = self.centre.mid();
        let reach = |side: Iv, at: f64| {
            let (below, above) = (
                Iv::point(at) - Iv::point(side.lo),
                Iv::point(side.hi) - Iv::point(at),
            );
            Iv::point(below.hi.max(above.hi))
        };
        let corner = reach(self.centre.re, centre.0).sqr() + reach(self.centre.im, centre.1).sqr();
        Disc {
            centre,
            radius: (corner.sqrt() + self.radius).hi,
        }
    }
}

fn cadd((a, b): Cx, (c, d): Cx) -> Cx {
    (a + c, b + d)
}

fn scale(s: f64, (a, b): Cx) -> Cx {
    (s * a, s * b)
}

fn modulus((a, b): Cx) -> f64 {
    a.hypot(b)
}

fn csqrt(z: Cx) -> Cx {
    let (r, t) = (modulus(z).sqrt(), z.1.atan2(z.0) / 2.0);
    (r * t.cos(), r * t.sin())
}

fn gmul((a, b): Gauss, (c, d): Gauss) -> Gauss {
    (a * c - b * d, a * d + b * c)
}

fn gsub((a, b): Gauss, (c, d): Gauss) -> Gauss {
    (a - c, b - d)
}

fn gbar((a, b): Gauss) -> Gauss {
    (a, -b)
}

fn inverse([a, b, c, d]: Mobius) -> Mobius {
    [d, -b, -c, a]
}

/// ln x for a positive normal double. Splitting x = 2ᵉ·m with m in
/// [1/√2, √2] leaves t = (m − 1)/(m + 1) with |t| < 0.172, and
/// ln m = 2(t + t³/3 + t⁵/5 + …). After twelve terms the tail is below
/// 2|t|²⁵/(25(1 − t²)) < 10⁻¹⁹.
fn ln(x: f64) -> Iv {
    assert!(x.is_normal() && x > 0.0, "ln of {x}");
    let bits = x.to_bits();
    let mut exponent = (bits >> 52) as i32 - 1023;
    let mut m = f64::from_bits(bits & ((1 << 52) - 1) | 1023 << 52);
    if m > SQRT_2 {
        m /= 2.0;
        exponent += 1;
    }
    let (m, one) = (Iv::point(m), Iv::point(1.0));
    let t = (m - one) / (m + one);
    assert!(-0.172 < t.lo && t.hi < 0.172);
    let t2 = t.sqr();
    let odd = (0..12).rev().fold(Iv::point(0.0), |sum, k| {
        one / Iv::point(f64::from(2 * k + 1)) + t2 * sum
    });
    Iv::around(LN_2) * Iv::point(f64::from(exponent)) + Iv::point(2.0) * t * odd + Iv::tail(1e-19)
}

/// Bounds on eʸ, from below or above. Writing y = n·ln 2 + r with r in
/// [0, 0.75) leaves eʳ = Σ rᵏ/k!, whose terms are all nonnegative, so
/// rounding every step one way bounds the twenty-term sum that way. The
/// tail is positive and below e^0.75·0.75²¹/21! < 10⁻²⁰, far under one step
/// at 1, so stepping up once more covers it.
fn exp(y: f64, up: bool) -> f64 {
    let step = |x: f64| if up { x.next_up() } else { x.next_down() };
    let mut n = (y / LN_2).floor();
    let mut r = Iv::point(y) - Iv::around(LN_2) * Iv::point(n);
    if r.lo < 0.0 {
        n -= 1.0;
        r = Iv::point(y) - Iv::around(LN_2) * Iv::point(n);
    }
    assert!(0.0 <= r.lo && r.hi < 0.75, "reduced exponent {r:?}");
    let r = if up { r.hi } else { r.lo };
    let mut sum = 1.0;
    for k in (1..=20).rev() {
        sum = step(1.0 + step(step(r * sum) / f64::from(k)));
    }
    if up {
        sum = sum.next_up();
    }
    step(sum * 2f64.powi(n as i32)).max(0.0)
}

/// cos x and sin x for 0 ≤ x ≤ 1.1 from their Taylor series, whose tails
/// after the x²² and x²³ terms are below 1.1²⁴/24! < 10⁻²⁰.
fn cos_sin(x: Iv) -> (Iv, Iv) {
    assert!(0.0 <= x.lo && x.hi <= 1.1);
    let (u, one) = (x.sqr(), Iv::point(1.0));
    // 1 − u/(f(f+1))·(1 − u/((f+2)(f+3))·(…)) from f = 1 for cos, 2 for sin.
    let series = |first: u32| {
        (0..11).rev().fold(one, |sum, k| {
            let f = first + 2 * k;
            one - u * sum / Iv::point(f64::from(f * (f + 1)))
        })
    };
    (series(1) + Iv::tail(1e-20), x * series(2) + Iv::tail(1e-20))
}

/// The disc bounded by the image of a ball's circle under g. With
/// μ = cm + d and k = |μ|² − |c|²r², its centre is ((am + b)μ̄ − a·c̄·r²)/k
/// and its radius r/|k|, enclosed for every map and disc inside the inputs.
/// The flag is true when the pole lies outside the disc (k > 0), so g
/// carries the disc onto the new one, and false when it lies inside (k < 0),
/// so g carries the outside there. `None` if the enclosure of k holds 0.
fn image([a, b, c, d]: Mobius, Ball { centre, radius }: Ball) -> Option<(Ball, bool)> {
    let mu = c * centre + d;
    let r2 = radius.sqr();
    let k = mu.norm() - c.norm() * r2;
    let outside = k.lo > 0.0;
    if !outside && k.hi >= 0.0 {
        return None;
    }
    let top = (a * centre + b) * mu.conj() - (a * c.conj()).scale(r2);
    let size = if outside { k } else { -k };
    let ball = Ball {
        centre: top.scale(k.recip()),
        radius: radius / size,
    };
    Some((ball, outside))
}

/// Least and greatest |g′| = 1/|cz + d|² on a disc that keeps the pole
/// outside, rounded outward.
fn stretch([_, _, c, d]: Mobius, disc: Disc) -> (f64, f64) {
    let Ball { centre, radius } = disc.ball();
    let mid = (c * centre + d).modulus();
    let spread = c.modulus() * radius;
    let near = mid - spread;
    assert!(near.lo > 0.0, "pole inside a cell");
    ((mid + spread).sqr().recip().lo, near.sqr().recip().hi)
}

/// The multiplier k with |k| ≥ 1 of the map at the centres of its
/// enclosures: the eigenvalues are λ^{±1} with λ + 1/λ = tr, and k = λ².
/// For display, not for bounds.
fn multiplier(g: Mobius) -> Cx {
    let [a, _, _, d] = g.map(Cz::mid);
    let t = cadd(a, d);
    let mut l = scale(0.5, cadd(t, csqrt(csub(cmul(t, t), (4.0, 0.0)))));
    if modulus(l) < 1.0 {
        l = cdiv((1.0, 0.0), l);
    }
    cmul(l, l)
}

/// A Schottky family. Letter 2i is generator i and letter 2i + 1 its
/// inverse. Generator i carries the outside of its source disc onto its
/// target disc, so `discs[2i]` is the target and `discs[2i + 1]` the source:
/// each letter carries the outside of its inverse's disc into its own. Each
/// stored disc contains the exact one.
struct Pair {
    maps: Vec<Mobius>,
    discs: Vec<Disc>,
}

impl Pair {
    /// `None` unless each generator's pole provably lies inside its source
    /// disc and the covers of all source and target discs are provably
    /// pairwise disjoint. Ping-pong then makes the exact group free, and its
    /// limit set lies in the discs.
    fn new(generators: &[(Mobius, Ball)]) -> Option<Self> {
        let mut maps = Vec::new();
        let mut discs = Vec::new();
        for &(g, source) in generators {
            let (target, outside) = image(g, source)?;
            if outside {
                return None;
            }
            maps.extend([g, inverse(g)]);
            discs.extend([target.cover(), source.cover()]);
        }
        let apart = |p: &Disc, q: &Disc| {
            let gap = (Cz::point(p.centre) - Cz::point(q.centre)).norm();
            gap.lo > (Iv::point(p.radius) + Iv::point(q.radius)).sqr().hi
        };
        let disjoint = discs
            .iter()
            .enumerate()
            .all(|(i, p)| discs[i + 1..].iter().all(|q| apart(p, q)));
        disjoint.then_some(Self { maps, discs })
    }

    /// The discs of reduced words of length `depth`, keyed by the word in
    /// base four with its first letter most significant. The word a·w has
    /// a cover of g_a(cover of w), nested in the disc of a. The pole of g_a
    /// lies in the disc of a⁻¹, apart from that of w's first letter; each
    /// step checks that it stays outside the cover, so g_a carries the exact
    /// disc of w into the image of its cover.
    fn cells(&self, depth: u32) -> Vec<(u64, Disc)> {
        let mut cells: Vec<(u64, Disc)> = (0u64..).zip(self.discs.iter().copied()).collect();
        for length in 1..depth {
            let lead = 4u64.pow(length - 1);
            cells = cells
                .iter()
                .flat_map(|&(word, disc)| {
                    (0..self.maps.len() as u64)
                        .filter(move |&a| a ^ 1 != word / lead)
                        .map(move |a| {
                            let (cell, outside) = image(self.maps[a as usize], disc.ball())
                                .expect("pole off every cell circle");
                            assert!(outside, "pole inside a cell");
                            (a * 4 * lead + word, cell.cover())
                        })
                })
                .collect();
        }
        cells
    }

    /// Row u = a·w lists each successor v = w·b with enclosures of ln of the
    /// least and greatest |g_a′| on the disc of v. The expanding map g_a⁻¹
    /// carries the limit points in u onto those in its successors,
    /// stretching by 1/|g_a′|.
    fn steps(&self, depth: u32) -> Vec<Vec<(usize, f64, f64)>> {
        let cells = self.cells(depth);
        let index: HashMap<u64, usize> = cells
            .iter()
            .enumerate()
            .map(|(i, &(word, _))| (word, i))
            .collect();
        let lead = 4u64.pow(depth - 1);
        cells
            .iter()
            .map(|&(word, _)| {
                let g = self.maps[(word / lead) as usize];
                (0..self.maps.len() as u64)
                    .filter(|&b| b != (word % 4) ^ 1)
                    .map(|b| {
                        let j = index[&(word % lead * 4 + b)];
                        let (low, high) = stretch(g, cells[j].1);
                        (j, ln(low).lo, ln(high).hi)
                    })
                    .collect()
            })
            .collect()
    }

    /// Bounds on δ from the depth-`depth` cells. The pressure at s lies
    /// between the logarithms of the spectral radii of the least and the
    /// greatest stretches raised to s, and vanishes only at δ. So a
    /// greatest-stretch radius of at most one gives δ ≤ s, and a
    /// least-stretch radius of at least one gives δ ≥ s. Each power is
    /// e^{s·ln}, rounded down for the least and up for the greatest.
    fn bracket(&self, depth: u32) -> (f64, f64) {
        let steps = self.steps(depth);
        let rows = |s: f64, greatest: bool| -> Vec<Vec<(usize, f64)>> {
            steps
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|&(j, low, high)| {
                            let weight = if greatest {
                                exp((Iv::point(s) * Iv::point(high)).hi, true)
                            } else {
                                exp((Iv::point(s) * Iv::point(low)).lo, false)
                            };
                            (j, weight)
                        })
                        .collect()
                })
                .collect()
        };
        let mut x = vec![1.0; steps.len()];
        let upper = search(2.0, 0.0, |s| {
            spectral(&rows(s, true), &mut x, |low, high| high <= 1.0 || low > 1.0).1 <= 1.0
        });
        let lower = search(0.0, 2.0, |s| {
            spectral(&rows(s, false), &mut x, |low, high| {
                low >= 1.0 || high < 1.0
            })
            .0 >= 1.0
        });
        (lower, upper)
    }
}

/// Halves between `good` and `bad` 48 times, moving `good` only to points
/// where `holds` was checked true. Returns `good`.
fn search(mut good: f64, mut bad: f64, mut holds: impl FnMut(f64) -> bool) -> f64 {
    for _ in 0..48 {
        let mid = (good + bad) / 2.0;
        if holds(mid) {
            good = mid;
        } else {
            bad = mid;
        }
    }
    good
}

/// Collatz–Wielandt bounds on the spectral radius of a nonnegative matrix
/// given by rows of (column, weight): for every positive x the least and
/// greatest (Ax)ᵢ/xᵢ enclose it, here rounded outward. Power iteration from
/// `x` only tightens them; it stops once `settled` accepts the bounds or
/// they meet to rounding.
fn spectral(
    rows: &[Vec<(usize, f64)>],
    x: &mut Vec<f64>,
    settled: impl Fn(f64, f64) -> bool,
) -> (f64, f64) {
    let (mut low, mut high) = (0.0_f64, f64::INFINITY);
    for _ in 0..400 {
        assert!(
            x.iter().all(|&v| v > 0.0),
            "power iterate left the positive cone"
        );
        // Weights and iterate are nonnegative, so each product and sum
        // rounded down and up encloses (Ax)ᵢ.
        let y: Vec<(f64, f64)> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .fold((0.0, 0.0), |(lo, hi): (f64, f64), &(j, w)| {
                        let p = w * x[j];
                        (
                            (lo + p.next_down()).next_down(),
                            (hi + p.next_up()).next_up(),
                        )
                    })
            })
            .collect();
        let (lo, hi) = y
            .iter()
            .zip(x.iter())
            .fold((f64::INFINITY, 0.0_f64), |(lo, hi), (&(a, b), &v)| {
                (lo.min((a / v).next_down()), hi.max((b / v).next_up()))
            });
        low = low.max(lo);
        high = high.min(hi);
        let top = y.iter().map(|v| v.1).fold(0.0, f64::max);
        *x = y.iter().map(|v| v.1 / top).collect();
        if settled(low, high) || hi - lo <= 1e-14 * hi {
            break;
        }
    }
    (low, high)
}

/// McMullen's symmetric pair of pants at θ degrees: circles orthogonal to
/// the unit circle, centred at sec(θ/2)·e^{2πik/3} with radius tan(θ/2), each
/// cutting an arc θ from it. The reflections ρₖ in them generate Γ_θ, whose
/// orientation-keeping half is free on ρ₀ρ₁ and ρ₀ρ₂, with sources D₁ and
/// D₂, and has the same limit set. The cube roots of unity are 1 and
/// (−1 ± i√3)/2, and π comes enclosed, so every entry is.
fn pants(degrees: f64) -> Pair {
    let half = Iv::point(degrees) * Iv::around(PI) / Iv::point(360.0);
    let (cos, sin) = cos_sin(half);
    let (sec, tan) = (cos.recip(), sin / cos);
    let r2 = tan.sqr();
    let (one, half_root) = (Iv::point(1.0), Iv::point(3.0).sqrt() / Iv::point(2.0));
    let centre = |k: usize| {
        let im = [Iv::point(0.0), half_root, -half_root][k];
        let re = if k == 0 { one } else { Iv::point(-0.5) };
        Cz { re, im }.scale(sec)
    };
    let first = centre(0);
    // ρ₀ρⱼ(z) = c₀ + r²(z − cⱼ)/(e(z − cⱼ) + r²) with e = c̄ⱼ − c̄₀; the
    // matrix below has determinant r⁴.
    let product = |k: usize| {
        let cj = centre(k);
        let e = cj.conj() - first.conj();
        let m = [
            first * e + Cz::real(r2),
            (first - cj).scale(r2) - first * e * cj,
            e,
            Cz::real(r2) - e * cj,
        ];
        let source = Ball {
            centre: cj,
            radius: tan,
        };
        (m.map(|v| v.scale(r2.recip())), source)
    };
    Pair::new(&[product(1), product(2)]).expect("disjoint circles below 120 degrees")
}

/// Gaussian integers times 10 for two maps with isometric discs of radius 2.
/// Generator one has source −3 and target 3 and is turned by the unit w/5;
/// generator two is its quarter-turn conjugate z ↦ i·g₁(−iz), with source
/// −3i and target 3i. With target t, source −t and turn w the map is
/// [t·w, t²·w − 4w̄, w, t·w]/10, of determinant ww̄/25 = 1.
fn square(w: Gauss) -> [[Gauss; 4]; 2] {
    let generator = |t: Gauss, w: Gauss| {
        let tw = gmul(t, w);
        [tw, gsub(gmul(gmul(t, t), w), gmul((4, 0), gbar(w))), w, tw]
    };
    [generator((3, 0), w), generator((0, 3), gmul((0, -1), w))]
}

/// Enclosures of the entries divided by ten.
fn tenths(m: [Gauss; 4]) -> Mobius {
    let tenth = |x: i128| Iv::point(x as f64) / Iv::point(10.0);
    m.map(|(x, y)| Cz {
        re: tenth(x),
        im: tenth(y),
    })
}

/// A disc with exact double centre and radius.
fn exact(centre: Cx, radius: f64) -> Ball {
    Disc { centre, radius }.ball()
}

fn square_pair(w: Gauss) -> Pair {
    let [one, two] = square(w).map(tenths);
    Pair::new(&[
        (one, exact((-3.0, 0.0), 2.0)),
        (two, exact((0.0, -3.0), 2.0)),
    ])
    .expect("radius-2 discs 3√2 apart")
}

/// The untwisted square's first map alone: two fixed points, dimension 0.
fn single() -> Pair {
    Pair::new(&[(tenths(square(STILL)[0]), exact((-3.0, 0.0), 2.0))])
        .expect("one map's two discs are apart")
}

pub(super) fn print() {
    println!("Two loxodromes against four discs: certified bounds on the limit-set dimension δ");
    let settings: [(&str, Pair, &[u32], &str); 6] = [
        (
            "pants θ=10°",
            pants(10.0),
            &[1, 2, 3, 4],
            "McMullen 0.11600945",
        ),
        (
            "pants θ=110°",
            pants(110.0),
            &[2, 4, 6, 8],
            "McMullen 0.70055063",
        ),
        (
            "pants θ=119°",
            pants(119.0),
            &[2, 4, 6, 8],
            "McMullen 0.92152480",
        ),
        (
            "square, still",
            square_pair(STILL),
            &[2, 4, 6, 8],
            "real k, fixed points on |z|=√5",
        ),
        (
            "square, turned by (3+4i)/5",
            square_pair(TURN),
            &[2, 4, 6, 8],
            "nonreal k",
        ),
        ("one map", single(), &[4], "limit set two points"),
    ];
    for (name, pair, depths, note) in settings {
        let k = multiplier(pair.maps[0]);
        println!(
            "{name}: k = {:.6}·e^({:.4}° i); {note}",
            modulus(k),
            k.1.atan2(k.0).to_degrees()
        );
        for &depth in depths {
            let (lower, upper) = pair.bracket(depth);
            println!(
                "  depth {depth}: {lower:.10} ≤ δ ≤ {upper:.10}  width {:.2e}",
                upper - lower
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gadd((a, b): Gauss, (c, d): Gauss) -> Gauss {
        (a + c, b + d)
    }

    fn gnorm((x, y): Gauss) -> i128 {
        x * x + y * y
    }

    fn det([a, b, c, d]: [Gauss; 4]) -> Gauss {
        gsub(gmul(a, d), gmul(b, c))
    }

    fn compose([a, b, c, d]: [Gauss; 4], [e, f, g, h]: [Gauss; 4]) -> [Gauss; 4] {
        [
            gadd(gmul(a, e), gmul(b, g)),
            gadd(gmul(a, f), gmul(b, h)),
            gadd(gmul(c, e), gmul(d, g)),
            gadd(gmul(c, f), gmul(d, h)),
        ]
    }

    /// The point z = p/q as [p, q], with ∞ = [1, 0].
    fn act([a, b, c, d]: [Gauss; 4], [p, q]: [Gauss; 2]) -> [Gauss; 2] {
        [gadd(gmul(a, p), gmul(b, q)), gadd(gmul(c, p), gmul(d, q))]
    }

    /// [zw] = p_z·q_w − p_w·q_z, so z − w = [zw]/(q_z·q_w).
    fn join([p, q]: [Gauss; 2], [r, s]: [Gauss; 2]) -> Gauss {
        gsub(gmul(p, s), gmul(r, q))
    }

    fn fixed(g: Mobius) -> [Cx; 2] {
        let [a, b, c, d] = g.map(Cz::mid);
        let root = csqrt(cadd(cmul(csub(a, d), csub(a, d)), scale(4.0, cmul(b, c))));
        let half = |s: f64| cdiv(cadd(csub(a, d), scale(s, root)), scale(2.0, c));
        [half(1.0), half(-1.0)]
    }

    #[test]
    fn brackets_narrow_with_depth_and_bound_the_dimension() {
        let cases: [(Pair, [u32; 3]); 4] = [
            (pants(10.0), [1, 2, 3]),
            (pants(119.0), [5, 6, 7]),
            (square_pair(STILL), [2, 4, 6]),
            (square_pair(TURN), [2, 4, 6]),
        ];
        for (pair, depths) in cases {
            let brackets = depths.map(|depth| pair.bracket(depth));
            for (lower, upper) in brackets {
                assert!(0.0 < lower && lower <= upper && upper < 2.0);
            }
            for pair in brackets.windows(2) {
                let ((a, b), (c, d)) = (pair[0], pair[1]);
                assert!(d - c < b - a, "no narrowing: {:?}", pair);
            }
        }
        // The turned pair's multipliers are not real: tr² = 4t²w² with
        // w = 3 + 4i has imaginary part 36·24 for t = 3.
        for m in square(TURN) {
            let trace = gadd(m[0], m[3]);
            assert_ne!(gmul(trace, trace).1, 0);
        }
        let k = multiplier(square_pair(TURN).maps[0]);
        assert!(k.1.abs() > 1.0);
    }

    #[test]
    fn real_controls_stay_below_one() {
        // The pants maps keep the unit circle; their fixed points lie on it
        // and their traces are real.
        let pants = pants(119.0);
        for g in [pants.maps[0], pants.maps[2]] {
            let point = g.map(Cz::mid);
            assert!(cadd(point[0], point[3]).1.abs() < 1e-12);
            for z in fixed(g) {
                assert!((modulus(z) - 1.0).abs() < 1e-12);
            }
        }
        let (lower, upper) = pants.bracket(6);
        assert!(lower <= 0.92152480 && 0.92152480 <= upper && upper < 1.0);
        // The still square: traces 3, 3 and 9/2 are real, so the group is
        // Fuchsian; with a = d the fixed points solve z² = b/c, and
        // |b/c| = 5 puts all four on |z| = √5.
        let [one, two] = square(STILL);
        for m in [one, two, compose(one, two)] {
            assert_eq!(gadd(m[0], m[3]).1, 0);
        }
        for [a, b, c, d] in [one, two] {
            assert_eq!(a, d);
            assert_eq!(gnorm(b), 25 * gnorm(c));
        }
        assert!(square_pair(STILL).bracket(6).1 < 1.0);
    }

    #[test]
    fn symmetric_pants_reproduce_mcmullen() {
        // McMullen 1998, Table 12, θ = 10°: 0.11600945.
        let (lower, upper) = pants(10.0).bracket(4);
        assert_eq!((lower * 1e8).round(), 11600945.0);
        assert_eq!((upper * 1e8).round(), 11600945.0);
        assert!(upper - lower < 1e-8);
        // θ = 110°: 0.70055063, inside a wider bracket.
        let (lower, upper) = pants(110.0).bracket(7);
        assert!(lower <= 0.70055063 && 0.70055063 <= upper);
    }

    #[test]
    fn a_turn_keeps_discs_and_stretch_but_moves_the_dimension() {
        let (still, turned) = (square_pair(STILL), square_pair(TURN));
        for (p, q) in still.discs.iter().zip(&turned.discs) {
            assert!(modulus(csub(p.centre, q.centre)) < 1e-12);
            assert!((p.radius - q.radius).abs() < 1e-12);
        }
        // |g′(z)| = 1/(|c|²·|z + d/c|²) sees only |c| and the source centre.
        for (g, h) in still.maps.iter().zip(&turned.maps) {
            for z in [(0.0, 0.0), (1.0, 2.0), (-0.5, 0.25), (4.0, -1.0)] {
                let at = |g: &Mobius| {
                    let [_, _, c, d] = g.map(Cz::mid);
                    let (x, y) = cadd(cmul(c, z), d);
                    x * x + y * y
                };
                assert!((at(g) - at(h)).abs() < 1e-12 * at(g));
            }
        }
        let (a, b) = still.bracket(6);
        let (c, d) = turned.bracket(6);
        assert!(d < a, "turned [{c}, {d}] meets still [{a}, {b}]");
    }

    #[test]
    fn one_map_has_dimension_zero() {
        let (lower, upper) = single().bracket(4);
        assert_eq!(lower, 0.0);
        assert!(upper < 1e-12);
    }

    #[test]
    fn overlapping_or_misplaced_discs_are_refused() {
        let g = tenths(square(STILL)[0]);
        let source = exact((-3.0, 0.0), 2.0);
        assert!(Pair::new(&[(g, source), (g, source)]).is_none());
        assert!(Pair::new(&[(g, exact((-30.0, 0.0), 2.0))]).is_none());
    }

    #[test]
    fn exact_image_points_lie_in_their_cells() {
        // Points of each last letter's exact disc, including its boundary,
        // carried through the word by the exact Gaussian matrices, land in
        // the computed cell: |p/q − m| ≤ r with p/q exact and the test
        // itself rounded outward.
        let centres: [Gauss; 4] = [(3, 0), (-3, 0), (0, 3), (0, -3)];
        let offsets: [Gauss; 9] = [
            (0, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
        ];
        let undo = |[a, b, c, d]: [Gauss; 4]| [d, gsub((0, 0), b), gsub((0, 0), c), a];
        let mut checked = 0;
        for w in [STILL, TURN] {
            let [one, two] = square(w);
            let letters = [one, undo(one), two, undo(two)];
            for (word, Disc { centre, radius }) in square_pair(w).cells(6) {
                let letter = |i: u32| letters[(word >> (2 * (6 - i)) & 3) as usize];
                for offset in offsets {
                    let mut point = [gadd(centres[(word & 3) as usize], offset), (1, 0)];
                    for i in (1..=5).rev() {
                        point = act(letter(i), point);
                    }
                    let [p, q] = point;
                    let (top, size) = (gmul(p, gbar(q)), gnorm(q));
                    let over = |x: i128| Iv::around(x as f64) / Iv::around(size as f64);
                    let z = Cz {
                        re: over(top.0),
                        im: over(top.1),
                    };
                    let distance = (z - Cz::point(centre)).norm();
                    assert!(
                        distance.hi <= Iv::point(radius).sqr().lo,
                        "{word:o} {offset:?}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 2 * 4 * 3usize.pow(5) * 9);
    }

    #[test]
    fn maps_keep_cross_ratios_and_scale_chords() {
        let [one, two] = square(TURN);
        let points: [[Gauss; 2]; 5] = [
            [(1, 0), (0, 0)],
            [(0, 0), (1, 0)],
            [(2, 1), (1, 0)],
            [(-9, 8), (5, 0)],
            [(-3, 1), (1, 0)],
        ];
        let cross = |p: &[[Gauss; 2]; 5]| {
            (
                gmul(join(p[0], p[2]), join(p[1], p[3])),
                gmul(join(p[0], p[3]), join(p[1], p[2])),
            )
        };
        for m in [one, two, compose(one, two)] {
            let images = points.map(|p| act(m, p));
            // Every bracket scales by det, so every cross-ratio stays put.
            for (i, j) in (0..5).flat_map(|i| (0..5).map(move |j| (i, j))) {
                assert_eq!(
                    join(images[i], images[j]),
                    gmul(det(m), join(points[i], points[j]))
                );
            }
            let ((n, d), (n2, d2)) = (cross(&points), cross(&images));
            assert_ne!(d, (0, 0));
            assert_eq!(gmul(n, d2), gmul(n2, d));
        }
        // |g(z) − g(w)|² = |z − w|²·|det|²/(|q′_z/q_z|²·|q′_w/q_w|²): for
        // the normalized map, chords scale by 1/(|cz + d|·|cw + d|).
        let ratio = |m: [Gauss; 4], z: [Gauss; 2], w: [Gauss; 2]| {
            let (gz, gw) = (act(m, z), act(m, w));
            let after = gnorm(join(gz, gw)) * gnorm(z[1]) * gnorm(w[1]);
            let before = gnorm(join(z, w)) * gnorm(gz[1]) * gnorm(gw[1]);
            after.cmp(&before)
        };
        // On the source isometric circle |z + 3| = 2 the factor is exactly 1.
        let circle: [[Gauss; 2]; 3] = [[(-9, 8), (5, 0)], [(-3, 2), (1, 0)], [(-23, 6), (5, 0)]];
        for [p, q] in circle {
            assert_eq!(gnorm(gadd(p, gmul((3, 0), q))), 4 * gnorm(q));
        }
        for z in circle {
            for w in circle {
                assert_eq!(ratio(one, z, w), std::cmp::Ordering::Equal);
            }
        }
        // Outside the source disc chords shrink; inside they grow.
        assert_eq!(
            ratio(one, [(0, 0), (1, 0)], [(1, 1), (1, 0)]),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            ratio(one, [(-3, 0), (1, 0)], [(-3, 1), (1, 0)]),
            std::cmp::Ordering::Greater
        );
    }
}
