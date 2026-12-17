//! Rauzy tiles of the plastic and supergolden substitutions.
//!
//! Each tile is the closure of the prefix vectors of a periodic point,
//! projected onto the plane on which the incidence matrix multiplies by its
//! complex root β. Every letter's image has one piece with an empty prefix, so
//! the tile is β times itself plus one β-scaled subtile for each letter after
//! the first in an image. With one such letter the extra share is forced to
//! 1 − λ⁻¹, a single power λ⁻ᵏ when the greedy expansion of 1 is 1 0…0 1.
//! Those lag laws xᵏ − xᵏ⁻¹ − 1 have Pisot roots exactly for k = 2, 3, 4, 5.
use std::collections::BTreeSet;
use std::f64::consts::PI;

type Vector = [i64; 3];
type Matrix = [[i64; 3]; 3];

#[derive(Clone, Copy, Debug)]
struct Complex(f64, f64);

impl Complex {
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1)
    }
    fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1)
    }
    fn mul(self, o: Self) -> Self {
        Self(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn div(self, o: Self) -> Self {
        let n = o.0 * o.0 + o.1 * o.1;
        Self(
            (self.0 * o.0 + self.1 * o.1) / n,
            (self.1 * o.0 - self.0 * o.1) / n,
        )
    }
    fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
}

struct Substitution {
    name: &'static str,
    // x³ + c₂x² + c₁x + c₀ as [c₂, c₁, c₀].
    law: [i64; 3],
    images: [&'static [usize]; 3],
}

const LETTERS: [char; 3] = ['a', 'b', 'c'];
const PLASTIC: Substitution = Substitution {
    name: "plastic",
    law: [0, -1, -1],
    images: [&[1], &[2], &[0, 1]],
};
const SUPERGOLDEN: Substitution = Substitution {
    name: "supergolden",
    law: [-1, 0, -1],
    images: [&[0, 1], &[2], &[0]],
};

impl Substitution {
    fn apply(&self, word: &[usize]) -> Vec<usize> {
        word.iter()
            .flat_map(|&x| self.images[x].iter().copied())
            .collect()
    }

    // m[i][j] counts letter i in the image of letter j.
    fn incidence(&self) -> Matrix {
        let mut m = [[0; 3]; 3];
        for (j, image) in self.images.iter().enumerate() {
            for &i in *image {
                m[i][j] += 1;
            }
        }
        m
    }

    fn rule(&self) -> String {
        let word = |w: &[usize]| w.iter().map(|&x| LETTERS[x]).collect::<String>();
        (0..3)
            .map(|j| format!("{}→{}", LETTERS[j], word(self.images[j])))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn times(m: &Matrix, v: &Vector) -> Vector {
    std::array::from_fn(|i| (0..3).map(|j| m[i][j] * v[j]).sum())
}

fn cross<T: Copy>(
    a: [T; 3],
    b: [T; 3],
    mul: impl Fn(T, T) -> T,
    sub: impl Fn(T, T) -> T,
) -> [T; 3] {
    [
        sub(mul(a[1], b[2]), mul(a[2], b[1])),
        sub(mul(a[2], b[0]), mul(a[0], b[2])),
        sub(mul(a[0], b[1]), mul(a[1], b[0])),
    ]
}

struct Tile {
    lambda: f64,
    beta: Complex,
    // Prefix vectors checked against the set equation, over the whole orbit.
    checked: usize,
    // Largest |z(M·p + s) − (β z(p) + z(s))| over those vectors.
    error: f64,
    shares: [f64; 3],
    eigenvector: [f64; 3],
    // Share of the points that fall in a piece with a nonempty prefix.
    extra: f64,
    // e with (sum of extra subtile shares)/λ = λ^(−e), from the eigenvector.
    exponent: f64,
    coincidence: [Option<usize>; 3],
    diameter: f64,
    // Pieces of the level-n decomposition: Σ_j |σⁿ(j)|, n = 0..=10.
    pieces: Vec<usize>,
    // Greedy digits of 1 in base λ.
    expansion: Vec<i64>,
}

// The first depth k at which σᵏ(i) and σᵏ(j) hold the same letter after prefixes
// with equal letter counts, for the pairs ab, ac and bc.
fn coincidence(s: &Substitution, depth: usize) -> [Option<usize>; 3] {
    let marks = |w: &[usize]| {
        let mut p = [0; 3];
        let mut out = BTreeSet::new();
        for &x in w {
            out.insert((p, x));
            p[x] += 1;
        }
        out
    };
    [(0, 1), (0, 2), (1, 2)].map(|(i, j)| {
        let (mut u, mut v) = (vec![i], vec![j]);
        (1..=depth).find(|_| {
            (u, v) = (s.apply(&u), s.apply(&v));
            !marks(&u).is_disjoint(&marks(&v))
        })
    })
}

type Pair = (Vec<usize>, Vec<usize>);

// The lengths at which two words have had equal letter counts.
fn cuts(x: &[usize], y: &[usize]) -> Vec<usize> {
    let mut excess = [0_i64; 3];
    let ends = x.iter().zip(y).enumerate().filter_map(|(i, (&p, &q))| {
        excess[p] += 1;
        excess[q] -= 1;
        (excess == [0; 3]).then_some(i + 1)
    });
    ends.collect()
}

// A balanced pair, two words with equal letter counts, cut at every such
// length. Each factor is irreducible; a one-letter factor is a coincidence.
fn factors(x: &[usize], y: &[usize]) -> Vec<Pair> {
    let ends = cuts(x, y);
    assert!(
        x.len() == y.len() && ends.last() == Some(&x.len()),
        "not balanced"
    );
    let starts = std::iter::once(0).chain(ends.iter().copied());
    starts
        .zip(&ends)
        .map(|(from, &to)| (x[from..to].to_vec(), y[from..to].to_vec()))
        .collect()
}

// The pairs (ij, ji) of two different letters.
fn swaps() -> Vec<Pair> {
    let all = (0..3).flat_map(|i| (0..3).map(move |j| (i, j)));
    all.filter(|(i, j)| i != j)
        .map(|(i, j)| (vec![i, j], vec![j, i]))
        .collect()
}

// The balanced pair algorithm: apply the substitution to both words of every
// pair, factor, and keep the set of factors.
struct Balanced {
    // Every irreducible pair met, in order of discovery.
    pairs: Vec<Pair>,
    // The factors of the image of each pair, in order.
    images: Vec<Vec<usize>>,
    // The first step at which the set of factors repeats, and that set.
    rank: usize,
    stable: BTreeSet<usize>,
}

// None if more than a thousand pairs arise or the set of factors never repeats.
fn balanced(s: &Substitution, power: usize, seeds: &[Pair]) -> Option<Balanced> {
    const LIMIT: usize = 1000;
    fn place(pairs: &mut Vec<Pair>, pair: Pair) -> usize {
        pairs.iter().position(|p| *p == pair).unwrap_or_else(|| {
            pairs.push(pair);
            pairs.len() - 1
        })
    }
    let image = |w: &[usize]| (0..power).fold(w.to_vec(), |w, _| s.apply(&w));
    let mut pairs = Vec::new();
    let mut stable: BTreeSet<usize> = seeds
        .iter()
        .flat_map(|(x, y)| factors(x, y))
        .map(|pair| place(&mut pairs, pair))
        .collect();
    let mut images: Vec<Vec<usize>> = Vec::new();
    while images.len() < pairs.len() {
        if pairs.len() > LIMIT {
            return None;
        }
        let (x, y) = &pairs[images.len()];
        let found = factors(&image(x), &image(y));
        images.push(
            found
                .into_iter()
                .map(|pair| place(&mut pairs, pair))
                .collect(),
        );
    }
    for rank in 0..LIMIT {
        let next: BTreeSet<usize> = stable
            .iter()
            .flat_map(|&i| images[i].iter().copied())
            .collect();
        if next == stable {
            return Some(Balanced {
                pairs,
                images,
                rank,
                stable,
            });
        }
        stable = next;
    }
    None
}

impl Balanced {
    fn coincidence(&self, i: usize) -> bool {
        let (x, y) = &self.pairs[i];
        x.len() == 1 && x == y
    }

    // Whether the images of every pair met hold a coincidence at some depth.
    fn terminates(&self) -> bool {
        let mut reached: Vec<bool> = (0..self.pairs.len()).map(|i| self.coincidence(i)).collect();
        loop {
            let grown: Vec<bool> = self
                .images
                .iter()
                .zip(&reached)
                .map(|(row, &r)| r || row.iter().any(|&j| reached[j]))
                .collect();
            if grown == reached {
                return reached.iter().all(|&r| r);
            }
            reached = grown;
        }
    }

    // One step on a count of each pair: the counts in the factored image.
    fn step(&self, counts: &[u128]) -> Vec<u128> {
        let mut out = vec![0; counts.len()];
        for (row, &count) in self.images.iter().zip(counts) {
            for &j in row {
                out[j] += count;
            }
        }
        out
    }

    // Let A count each repeating pair that is not a coincidence in the image
    // of each such pair. This returns (vᵢ, (Av)ᵢ) for v = Aʳ·1 with
    // r = rounds. When v is positive the growth of A lies between the least
    // and the greatest ratio (Av)ᵢ/vᵢ.
    fn growth(&self, rounds: usize) -> Vec<(u128, u128)> {
        let open: Vec<usize> = self
            .stable
            .iter()
            .copied()
            .filter(|&i| !self.coincidence(i))
            .collect();
        let grow = |v: &[u128]| {
            let mut w = vec![0; v.len()];
            for &i in &open {
                w[i] = self.images[i].iter().map(|&j| v[j]).sum();
            }
            w
        };
        let mut v = vec![0; self.pairs.len()];
        for &i in &open {
            v[i] = 1;
        }
        for _ in 0..rounds {
            v = grow(&v);
        }
        let w = grow(&v);
        open.iter().map(|&i| (v[i], w[i])).collect()
    }
}

// The plastic word fixed by σ³ that starts with the letter, to n letters.
fn periodic(letter: usize, n: usize) -> Vec<usize> {
    let mut word = vec![letter];
    while word.len() < n {
        word = (0..3).fold(word, |w, _| PLASTIC.apply(&w));
    }
    word.truncate(n);
    word
}

// For the plastic words fixed by σ³ from letters i and j: the algorithm from
// their first balanced prefixes, and for each image of that pair under σ³
// its length with the count of lengths up to there at which the two words
// have equal letter counts.
fn merging(i: usize, j: usize, levels: usize) -> (Balanced, Vec<(u128, u128)>) {
    let (u, v) = (periodic(i, 64), periodic(j, 64));
    let first = cuts(&u, &v)[0];
    let seed = (u[..first].to_vec(), v[..first].to_vec());
    let b = balanced(&PLASTIC, 3, &[seed]).expect("finitely many pairs");
    let mut counts = vec![0_u128; b.pairs.len()];
    counts[0] = 1;
    let mut out = Vec::new();
    for _ in 0..=levels {
        let lengths = counts.iter().zip(&b.pairs);
        out.push((
            lengths.map(|(&c, pair)| c * pair.0.len() as u128).sum(),
            counts.iter().sum(),
        ));
        counts = b.step(&counts);
    }
    (b, out)
}

// Greedy digits of 1 in base λ: each digit is the whole part of λ times the
// rest. Floats choose the digits; the exact check is that x^k − Σ dᵢ x^(k−i)
// leaves no remainder modulo the law, k being the number of digits.
fn greedy(s: &Substitution, lambda: f64) -> Vec<i64> {
    let mut digits = Vec::new();
    let mut rest = 1.0_f64;
    loop {
        rest *= lambda;
        let near = rest.round();
        if (rest - near).abs() < 1e-9 {
            digits.push(near as i64);
            break;
        }
        digits.push(rest.floor() as i64);
        rest = rest.fract();
        assert!(digits.len() < 12, "{}: no short finite expansion", s.name);
    }
    let mut poly: Vec<i64> = std::iter::once(1)
        .chain(digits.iter().map(|d| -d))
        .collect();
    assert!(poly.len() > 3);
    for i in 0..poly.len() - 3 {
        let lead = poly[i];
        for (t, c) in s.law.iter().enumerate() {
            poly[i + 1 + t] -= lead * c;
        }
    }
    assert_eq!(
        poly[poly.len() - 3..],
        [0; 3],
        "{}: expansion is not exact",
        s.name
    );
    digits
}

// The root above 1 of g, which is negative at 1 and positive at 2.
fn bisect(g: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (1.0_f64, 2.0_f64);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if g(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

// The lag law xᵏ − xᵏ⁻¹ − 1 in descending coefficients. When k ≡ 5 (mod 6) the
// sixth-turn factor x² − x + 1 divides it exactly and is removed.
fn lag_law(k: usize) -> Vec<i64> {
    let mut f = vec![0; k + 1];
    (f[0], f[1], f[k]) = (1, -1, -1);
    if k % 6 != 5 {
        return f;
    }
    for i in 0..k - 1 {
        let lead = f[i];
        f[i + 1] += lead;
        f[i + 2] -= lead;
    }
    assert_eq!(f[k - 1..], [0, 0], "x² − x + 1 must divide the lag law");
    f.truncate(k - 1);
    f
}

// Every root of a monic polynomial, by simultaneous (Weierstrass) iteration.
fn roots(f: &[i64]) -> Vec<Complex> {
    let eval = |z: Complex| {
        f.iter().fold(Complex(0.0, 0.0), |acc, &c| {
            acc.mul(z).add(Complex(c as f64, 0.0))
        })
    };
    let seed = Complex(0.4, 0.9);
    let mut z: Vec<Complex> = std::iter::successors(Some(Complex(1.0, 0.0)), |w| Some(w.mul(seed)))
        .take(f.len() - 1)
        .collect();
    for _ in 0..1_000 {
        for i in 0..z.len() {
            let spread = (0..z.len())
                .filter(|&j| j != i)
                .fold(Complex(1.0, 0.0), |acc, j| acc.mul(z[i].sub(z[j])));
            z[i] = z[i].sub(eval(z[i]).div(spread));
        }
    }
    for &w in &z {
        assert!(eval(w).abs() < 1e-9, "root iteration did not converge");
    }
    z
}

struct Lag {
    k: usize,
    lambda: f64,
    // Roots of the law left after removing x² − x + 1, by modulus against 1.
    above: usize,
    on: usize,
    below: usize,
}

impl Lag {
    // One root above 1, every other inside the circle.
    fn pisot(&self) -> bool {
        self.above == 1 && self.on == 0
    }
}

fn lag(k: usize) -> Lag {
    let lambda = bisect(|x| x.powi(k as i32 - 1) * (x - 1.0) - 1.0);
    let z = roots(&lag_law(k));
    let count = |keep: &dyn Fn(f64) -> bool| z.iter().filter(|w| keep(w.abs() - 1.0)).count();
    assert!(z.iter().any(|w| w.sub(Complex(lambda, 0.0)).abs() < 1e-9));
    Lag {
        k,
        lambda,
        above: count(&|d| d > 1e-9),
        on: count(&|d| d.abs() <= 1e-9),
        below: count(&|d| d < -1e-9),
    }
}

// Lag laws for k = 2..=12.
fn lags() -> Vec<Lag> {
    (2..=12).map(lag).collect()
}

fn tile_spectrum(s: &Substitution, m: &Matrix) -> (f64, Complex) {
    let trace = m[0][0] + m[1][1] + m[2][2];
    let minors = m[0][0] * m[1][1] - m[0][1] * m[1][0] + m[0][0] * m[2][2] - m[0][2] * m[2][0]
        + m[1][1] * m[2][2]
        - m[1][2] * m[2][1];
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    assert_eq!(
        [-trace, minors, -det],
        s.law,
        "{}: characteristic law",
        s.name
    );
    assert_eq!(det, 1, "unimodular");

    // The real root by bisection; β from the trace and |β|² = det/λ.
    let law = |x: f64| ((x + s.law[0] as f64) * x + s.law[1] as f64) * x + s.law[2] as f64;
    let (mut lo, mut hi) = (1.0, 2.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if law(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let lambda = 0.5 * (lo + hi);
    let re = 0.5 * (trace as f64 - lambda);
    (lambda, Complex(re, (1.0 / lambda - re * re).sqrt()))
}

fn contractive_projection(m: &Matrix, beta: Complex) -> impl Fn(&Vector) -> Complex {
    // z(x) = w·x with wM = βw: w spans the null space of Mᵀ − β.
    let row = |i: usize| -> [Complex; 3] {
        std::array::from_fn(|j| {
            Complex(
                m[j][i] as f64 - if i == j { beta.0 } else { 0.0 },
                if i == j { -beta.1 } else { 0.0 },
            )
        })
    };
    let w = cross(row(0), row(1), Complex::mul, Complex::sub);
    let z = move |v: &Vector| {
        (0..3).fold(Complex(0.0, 0.0), |acc, i| {
            acc.add(w[i].mul(Complex(v[i] as f64, 0.0)))
        })
    };
    let scale = (0..3).map(|i| w[i].abs()).fold(0.0, f64::max);
    for j in 0..3 {
        let e = std::array::from_fn(|i| i64::from(i == j));
        assert!(z(&times(m, &e)).sub(beta.mul(z(&e))).abs() < 1e-12 * scale);
    }
    move |v: &Vector| {
        let p = z(v);
        Complex(p.0 / scale, p.1 / scale)
    }
}

struct ProjectedPrefixes {
    checked: usize,
    error: f64,
    extra: usize,
    points: Vec<(Complex, usize)>,
}

fn projected_prefixes(
    s: &Substitution,
    n: usize,
    m: &Matrix,
    beta: Complex,
    z: impl Fn(&Vector) -> Complex,
) -> ProjectedPrefixes {
    // A periodic orbit: σᵖ(a) starts with a, so iterating σᵖ from a grows one word.
    let period = (1..=3)
        .find(|&p| {
            let w = (0..p).fold(vec![0], |w, _| s.apply(&w));
            w.len() > 1 && w[0] == 0
        })
        .unwrap();
    let mut first = vec![0];
    while first.len() < n {
        for _ in 0..period {
            first = s.apply(&first);
        }
    }
    first.truncate(n);
    let mut orbit = vec![first];
    for _ in 1..period {
        let mut next = s.apply(orbit.last().unwrap());
        next.truncate(n);
        orbit.push(next);
    }

    // Set equation on prefixes: target = σ(source) splits each prefix as
    // σ(source[..j]) and a proper prefix of σ(source[j]); its vector is
    // M·P(source[..j]) plus that prefix's counts.
    let (mut checked, mut error, mut extra, mut points) = (0, 0.0_f64, 0, Vec::new());
    for t in 0..period {
        let (source, target) = (&orbit[(t + period - 1) % period], &orbit[t]);
        let (mut base, mut running, mut k) = ([0; 3], [0; 3], 0);
        'source: for &letter in source {
            let mut tail = [0; 3];
            for (offset, &x) in s.images[letter].iter().enumerate() {
                if k == target.len() {
                    break 'source;
                }
                assert_eq!(target[k], x, "{}: orbit does not close", s.name);
                let image = times(m, &base);
                assert_eq!(running, std::array::from_fn(|i| image[i] + tail[i]));
                let point = z(&running);
                error = error.max(point.sub(beta.mul(z(&base)).add(z(&tail))).abs());
                if t == 0 {
                    points.push((point, x));
                    extra += usize::from(offset > 0);
                }
                tail[x] += 1;
                running[x] += 1;
                k += 1;
                checked += 1;
            }
            base[letter] += 1;
        }
        assert_eq!(k, target.len());
    }
    ProjectedPrefixes {
        checked,
        error,
        extra,
        points,
    }
}

fn tile(s: &Substitution, n: usize) -> Tile {
    let m = s.incidence();
    let (lambda, beta) = tile_spectrum(s, &m);
    let z = contractive_projection(&m, beta);

    // Right Perron–Frobenius eigenvector, Mv = λv, summing to one.
    let shifted = |i: usize| -> [f64; 3] {
        std::array::from_fn(|j| m[i][j] as f64 - if i == j { lambda } else { 0.0 })
    };
    let v = cross(shifted(0), shifted(1), |a, b| a * b, |a, b| a - b);
    let total: f64 = v.iter().sum();
    let eigenvector = v.map(|x| x / total);
    assert!(eigenvector.iter().all(|&x| x > 0.0));

    let ProjectedPrefixes {
        checked,
        error,
        extra,
        points,
    } = projected_prefixes(s, n, &m, beta, z);

    let counts = points.iter().fold([0; 3], |mut c, &(_, x)| {
        c[x] += 1;
        c
    });
    let shares = counts.map(|c| c as f64 / points.len() as f64);
    // Letters after the first in an image each add one β-scaled subtile.
    let added: f64 = (0..3)
        .map(|j| (s.images[j].len() - 1) as f64 * eigenvector[j])
        .sum();
    let exponent = -(added / lambda).ln() / lambda.ln();
    let diameter = (0..180)
        .map(|d| {
            let (sin, cos) = (PI * f64::from(d) / 180.0).sin_cos();
            let (lo, hi) = points
                .iter()
                .fold((f64::MAX, f64::MIN), |(lo, hi), &(p, _)| {
                    let r = p.0 * cos + p.1 * sin;
                    (lo.min(r), hi.max(r))
                });
            hi - lo
        })
        .fold(0.0, f64::max);
    Tile {
        lambda,
        beta,
        checked,
        error,
        shares,
        eigenvector,
        extra: extra as f64 / points.len() as f64,
        exponent,
        coincidence: coincidence(s, 20),
        diameter,
        pieces: (0..=10)
            .scan(vec![vec![0], vec![1], vec![2]], |words, _| {
                let count = words.iter().map(Vec::len).sum();
                *words = words.iter().map(|w| s.apply(w)).collect();
                Some(count)
            })
            .collect(),
        expansion: greedy(s, lambda),
    }
}

fn report(s: &Substitution, t: &Tile) {
    let b = t.beta;
    println!(
        "{} {}: λ = {:.10}, β = {:.10} + {:.10}i",
        s.name,
        s.rule(),
        t.lambda,
        b.0,
        b.1
    );
    println!(
        "  |β|² = {:.10} against 1/λ = {:.10}; turn per level {:.2}°; inflation |1/β| = {:.10} = √λ",
        b.abs().powi(2),
        1.0 / t.lambda,
        b.1.atan2(b.0).to_degrees(),
        1.0 / b.abs()
    );
    println!(
        "  {} prefix vectors over the orbit satisfy the set equation exactly; projected error {:.1e}",
        t.checked, t.error
    );
    for ((letter, share), vector) in LETTERS.iter().zip(t.shares).zip(t.eigenvector) {
        println!("  subtile {letter}: share of points {share:.6}, eigenvector {vector:.6}");
    }
    let depths = t
        .coincidence
        .map(|d| d.map_or("none".into(), |d| d.to_string()));
    println!(
        "  strong coincidence depth: ab {}, ac {}, bc {}",
        depths[0], depths[1], depths[2]
    );
    println!(
        "  points in the extra piece {:.6}; 1 = λ^-1 + λ^-{:.6}; diameter {:.4} (largest basis image has length 1)",
        t.extra, t.exponent, t.diameter
    );
    println!("  pieces per level: {:?}", t.pieces);
    let digits: String = t.expansion.iter().map(i64::to_string).collect();
    println!(
        "  greedy expansion of 1 = .{digits}, exact modulo the law; its length is the split exponent"
    );
}

fn report_pairs(s: &Substitution) {
    let b = balanced(s, 1, &swaps()).expect("finitely many pairs");
    println!(
        "  balanced pairs from every (ij, ji): the set repeats after {} steps with {} irreducible pairs, {} of them coincidences; every pair reaches a coincidence: {}",
        b.rank,
        b.stable.len(),
        b.stable.iter().filter(|&&i| b.coincidence(i)).count(),
        b.terminates()
    );
}

fn main() {
    for s in [&PLASTIC, &SUPERGOLDEN] {
        let t = tile(s, 200_000);
        report(s, &t);
        report_pairs(s);
    }
    let rho = bisect(|x| x * x * x - x - 1.0);
    println!("lag laws xᵏ − xᵏ⁻¹ − 1, x² − x + 1 removed when k ≡ 5 (mod 6); ρ = {rho:.10}");
    for l in lags() {
        let verdict = if l.pisot() {
            format!("Pisot, tile contracts in {} real dimensions", l.below)
        } else {
            "not Pisot".to_string()
        };
        println!(
            "  k={:2} λ={:.10} roots above/on/below 1: {}/{}/{}  {verdict}",
            l.k, l.lambda, l.above, l.on, l.below
        );
    }
    let ratios = balanced(&PLASTIC, 3, &swaps())
        .expect("finitely many pairs")
        .growth(40);
    let ratio = |pick: fn(f64, f64) -> f64, start: f64| {
        let all = ratios.iter().map(|&(v, w)| w as f64 / v as f64);
        all.fold(start, pick)
    };
    println!(
        "plastic pairs without coincidence grow per σ³ by between {:.9} and {:.9}, against ρ³ = {:.9}",
        ratio(f64::min, f64::INFINITY),
        ratio(f64::max, 0.0),
        rho + 1.0
    );
    for (i, j) in [(0, 1), (1, 2), (0, 2)] {
        let (_, levels) = merging(i, j, 20);
        print!(
            "  words from {} and {}: letter counts differ at",
            LETTERS[i], LETTERS[j]
        );
        for (length, equal) in [levels[0], levels[8], levels[20]] {
            let share = (length - equal) as f64 / length as f64;
            print!(" {share:.6} of lengths up to {length};");
        }
        println!();
    }
}

#[cfg(test)]
fn assert_split(s: &Substitution, expansion: &[i64]) {
    let t = tile(s, 100_000);
    assert_eq!(t.expansion, expansion);
    let exponent = expansion.len() as f64;
    assert!((t.exponent - exponent).abs() < 1e-9, "{}", t.exponent);
    assert!((t.lambda.powf(-exponent) - t.extra).abs() < 1e-3);
    assert!((t.beta.abs().powi(2) * t.lambda - 1.0).abs() < 1e-12);
    assert!(t.error < 1e-9);
    assert!(t.coincidence.iter().all(Option::is_some));
    for (share, vector) in t.shares.iter().zip(t.eigenvector) {
        assert!((share - vector).abs() < 1e-3);
    }
}

#[test]
fn plastic_tile_splits_by_the_greedy_expansion_10001() {
    assert_split(&PLASTIC, &[1, 0, 0, 0, 1]);
}

#[test]
fn supergolden_tile_splits_by_the_greedy_expansion_101() {
    assert_split(&SUPERGOLDEN, &[1, 0, 1]);
}

// Siegel: ρ is the smallest Pisot number, so λ_k < ρ rules out every k ≥ 6.
#[test]
fn lag_laws_are_pisot_exactly_from_golden_to_plastic() {
    let rho = bisect(|x| x * x * x - x - 1.0);
    let lags = lags();
    let pisot: Vec<(usize, usize)> = lags
        .iter()
        .filter(|l| l.pisot())
        .map(|l| (l.k, l.below))
        .collect();
    assert_eq!(pisot, [(2, 1), (3, 2), (4, 3), (5, 2)]);
    assert!((lags[3].lambda - rho).abs() < 1e-12);
    for l in &lags[4..] {
        assert!(l.lambda < rho - 1e-3, "k={}: {}", l.k, l.lambda);
    }
}

#[test]
fn plastic_dials_have_the_same_share_exponent() {
    let rho = bisect(|x| x * x * x - x - 1.0);
    for n in 1..=32 {
        let radius = f64::from(n) / 33.0;
        for angle in [0.0, PI / 3.0, 0.8 * PI] {
            let c = Complex(radius * angle.cos(), radius * angle.sin());
            let d = rho.ln() / -c.abs().ln();
            for (a, b) in [(1, 5), (2, 3)] {
                let power = |n| (0..n).fold(Complex(1.0, 0.0), |z, _| z.mul(c)).abs();
                let (u, v) = (power(a), power(b));
                let total = |s| u.powf(s) + v.powf(s);
                assert!((total(d) - 1.0).abs() < 1e-12);
                assert!(total(d / 2.0) > total(d) && total(d) > total(2.0 * d));
            }
        }
    }
}

#[test]
fn sixth_turn_projection_certificates() {
    // h[j] bounds 2 Re(exp(ijπ/3) z), in units of 10^-8.
    const S: i128 = 100_000_000;
    let shift = [2, 1, -1, -2, -1, 1].map(|v| v * S);
    for p in (760_i128..=868).step_by(2) {
        for (a, b, last_proved) in [(1, 5, 808), (2, 3, 804)] {
            let scale = |e: usize| {
                let (num, den) = (p.pow(e as u32), 1000_i128.pow(e as u32));
                move |x: i128| -(-x * num).div_euclid(den)
            };
            let (left, right) = (scale(a), scale(b));
            let mut h = [8 * S; 6];
            for _ in 0..64 {
                h = std::array::from_fn(|j| {
                    left(h[(j + a) % 6]).max(shift[j] + right(h[(j + b) % 6]))
                });
            }
            // Lower support of the translated piece minus upper of the other.
            let gaps: [i128; 6] = std::array::from_fn(|j| {
                shift[j] - right(h[(j + b + 3) % 6]) - left(h[(j + a) % 6])
            });
            assert_eq!(
                gaps.iter().any(|&g| g > 0),
                p <= last_proved,
                "{p} {a} {gaps:?}"
            );
        }
    }
}

// Theorem 5.8.8 of the chapter the page cites turns this termination into the
// tiling property, for a unit Pisot irreducible substitution.
#[test]
fn balanced_pair_algorithm_terminates_for_both_tiles() {
    for (s, rank, stable, longest) in [(&PLASTIC, 18, 61, 16), (&SUPERGOLDEN, 4, 9, 5)] {
        let b = balanced(s, 1, &swaps()).expect("finitely many pairs");
        assert_eq!((b.rank, b.stable.len()), (rank, stable), "{}", s.name);
        assert_eq!(b.stable.iter().filter(|&&i| b.coincidence(i)).count(), 3);
        let lengths = b.stable.iter().map(|&i| b.pairs[i].0.len());
        assert_eq!(lengths.max(), Some(longest));
        assert!(b.terminates(), "{}", s.name);
    }
}

#[test]
fn plastic_words_merge_at_the_growth_of_pairs_without_coincidence() {
    let set = |b: &Balanced| {
        let stable = b.stable.iter().map(|&i| b.pairs[i].clone());
        stable.collect::<BTreeSet<_>>()
    };
    let cube = balanced(&PLASTIC, 3, &swaps()).expect("finitely many pairs");
    assert_eq!(set(&cube), set(&balanced(&PLASTIC, 1, &swaps()).unwrap()));

    // Exact bounds on the growth of the 58 pairs that are not coincidences.
    let ratios = cube.growth(40);
    assert_eq!(ratios.len(), 58);
    for &(v, w) in &ratios {
        assert!(v > 0 && 2_272_782 * v <= 1_000_000 * w && 1_000_000 * w <= 2_272_783 * v);
    }
    // Length grows by ρ³ = ρ + 1 > 2.3247: x³ − x − 1 is negative at 1.3247.
    assert!(13_247_i64.pow(3) < 13_247 * 10_i64.pow(8) + 10_i64.pow(12));

    let rho = bisect(|x| x * x * x - x - 1.0);
    let (v, w) = ratios[0];
    let rate = w as f64 / v as f64 / (rho + 1.0);
    assert!((rate - 0.977_659).abs() < 1e-6, "{rate}");
    for (i, j, first) in [(0, 1, 8), (1, 2, 11), (0, 2, 14)] {
        let (b, levels) = merging(i, j, 31);
        assert_eq!(set(&b), set(&cube));
        assert_eq!(levels[0], (first, 1));
        // The matrix counts against a direct count on the words themselves.
        let n = levels[8].0 as usize;
        let ends = cuts(&periodic(i, n), &periodic(j, n));
        for &(length, equal) in &levels[..=8] {
            let direct = ends.iter().filter(|&&k| k as u128 <= length).count();
            assert_eq!(direct as u128, equal);
        }
        let apart = |n: usize| (levels[n].0 - levels[n].1) as f64 / levels[n].0 as f64;
        let fall = apart(31) / apart(30);
        assert!((fall - rate).abs() < 1e-6, "{i} {j} {fall} {rate}");
    }
}
