//! Retain a two-channel quadratic moment, then choose a projection after sealing.
use morph::moment::{CaptureError, Gram};
use std::fmt;

const SEED: u64 = 0x6a09_e667_f3bc_c909;
const BYTE_BUDGET: usize = 48;
const READ_BUDGET: usize = 3;

#[derive(Clone, Copy)]
struct Reading {
    x_tick: u8,
    x: Option<i64>,
    y_tick: u8,
    y: Option<i64>,
}

impl Reading {
    const fn paired(x: i64, y: i64) -> Self {
        Self {
            x_tick: 0,
            x: Some(x),
            y_tick: 0,
            y: Some(y),
        }
    }

    const fn delayed(x: i64, y: i64) -> Self {
        Self {
            x_tick: 0,
            x: Some(x),
            y_tick: 1,
            y: Some(y),
        }
    }

    const fn dropped(x: i64) -> Self {
        Self {
            x_tick: 0,
            x: Some(x),
            y_tick: 0,
            y: None,
        }
    }

    fn pair(&self) -> Result<(i64, i64), Unknown> {
        let (Some(x), Some(y)) = (self.x, self.y) else {
            return Err(Unknown::Dropped);
        };
        if self.x_tick != self.y_tick {
            return Err(Unknown::Delayed);
        }
        Ok((x, y))
    }
}

#[derive(Clone, Copy, Debug)]
enum Unknown {
    Delayed,
    Dropped,
    Overflow,
}

impl fmt::Display for Unknown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Delayed => f.write_str("channel timestamps differ"),
            Self::Dropped => f.write_str("one channel is missing"),
            Self::Overflow => f.write_str("exact i128 accumulator overflowed"),
        }
    }
}

#[derive(Clone, Copy)]
struct ComplexMoment {
    total: i128,
    square_re: i128,
    square_im: i128,
}

#[derive(Clone, Copy)]
struct FixedProjections {
    x: i128,
    diagonal: i128,
    y: i128,
}

#[derive(Clone, Copy)]
struct Pca {
    high: f64,
    low: f64,
    angle: f64,
}

impl Pca {
    fn from_moments(fixed: FixedProjections, complex: ComplexMoment) -> Self {
        let a = fixed.x as f64;
        let b = (complex.square_im / 2) as f64;
        let c = fixed.y as f64;
        let mean = (a + c) / 2.0;
        let radius = ((a - c).mul_add((a - c) / 4.0, b * b)).sqrt();
        Self {
            high: mean + radius,
            low: mean - radius,
            angle: 0.5 * (2.0 * b).atan2(a - c),
        }
    }

    fn energy(self, query: Query) -> f64 {
        let angle = (query.v as f64).atan2(query.u as f64);
        let relative = angle - self.angle;
        self.high * relative.cos().powi(2) + self.low * relative.sin().powi(2)
    }
}

struct Sealed {
    pairs: usize,
    gram: Gram,
    complex: ComplexMoment,
    fixed: FixedProjections,
    pca: Pca,
}

fn checked_add(cell: &mut i128, add: i128) -> Result<(), Unknown> {
    *cell = cell.checked_add(add).ok_or(Unknown::Overflow)?;
    Ok(())
}

fn square(value: i128) -> Result<i128, Unknown> {
    value.checked_mul(value).ok_or(Unknown::Overflow)
}

fn seal(readings: &[Reading]) -> Result<Sealed, Unknown> {
    let gram = Gram::capture(readings.iter().map(Reading::pair)).map_err(|error| match error {
        CaptureError::Pair(error) => error,
        CaptureError::Overflow => Unknown::Overflow,
    })?;
    let mut complex = ComplexMoment {
        total: 0,
        square_re: 0,
        square_im: 0,
    };
    let mut fixed = FixedProjections {
        x: 0,
        diagonal: 0,
        y: 0,
    };

    for reading in readings {
        let (x, y) = reading.pair()?;
        let (x, y) = (i128::from(x), i128::from(y));
        let (xx, yy) = (square(x)?, square(y)?);
        let xy = x.checked_mul(y).ok_or(Unknown::Overflow)?;

        checked_add(
            &mut complex.total,
            xx.checked_add(yy).ok_or(Unknown::Overflow)?,
        )?;
        checked_add(
            &mut complex.square_re,
            xx.checked_sub(yy).ok_or(Unknown::Overflow)?,
        )?;
        checked_add(
            &mut complex.square_im,
            xy.checked_mul(2).ok_or(Unknown::Overflow)?,
        )?;

        checked_add(&mut fixed.x, xx)?;
        checked_add(
            &mut fixed.diagonal,
            square(x.checked_add(y).ok_or(Unknown::Overflow)?)?,
        )?;
        checked_add(&mut fixed.y, yy)?;
    }

    Ok(Sealed {
        pairs: readings.len(),
        gram,
        complex,
        fixed,
        pca: Pca::from_moments(fixed, complex),
    })
}

#[derive(Clone, Copy)]
struct Query {
    label: &'static str,
    u: i64,
    v: i64,
    threshold_num: i128,
    threshold_den: i128,
}

impl Query {
    fn direction_norm(self) -> Option<i128> {
        let (u, v) = (i128::from(self.u), i128::from(self.v));
        // Each i64 square fits i128; their sum need not.
        (u * u).checked_add(v * v).filter(|&n| n > 0)
    }

    fn threshold(self) -> f64 {
        self.threshold_num as f64 / self.threshold_den as f64
    }
}

const QUERIES: [Query; 6] = [
    Query {
        label: "x",
        u: 1,
        v: 0,
        threshold_num: 10,
        threshold_den: 1,
    },
    Query {
        label: "y",
        u: 0,
        v: 1,
        threshold_num: 10,
        threshold_den: 1,
    },
    Query {
        label: "common",
        u: 1,
        v: 1,
        threshold_num: 20,
        threshold_den: 1,
    },
    Query {
        label: "differential",
        u: 1,
        v: -1,
        threshold_num: 20,
        threshold_den: 1,
    },
    Query {
        label: "one-to-two",
        u: 1,
        v: 2,
        threshold_num: 12,
        threshold_den: 1,
    },
    Query {
        label: "fine-y",
        u: 0,
        v: 1,
        threshold_num: 1,
        threshold_den: 2,
    },
];

/// An exact normalized energy, or a floating-point estimate from the eigen summary.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Energy {
    Ratio(i128, i128),
    Approx(f64),
}

impl Energy {
    fn above(self, q: Query) -> Option<bool> {
        match self {
            Self::Ratio(n, d) => {
                Some(n.checked_mul(q.threshold_den)? > d.checked_mul(q.threshold_num)?)
            }
            Self::Approx(e) => Some(e > q.threshold()),
        }
    }

    fn value(self) -> f64 {
        match self {
            Self::Ratio(n, d) => n as f64 / d as f64,
            Self::Approx(e) => e,
        }
    }
}

fn oracle(readings: &[Reading], q: Query) -> Option<Energy> {
    let (u, v) = (i128::from(q.u), i128::from(q.v));
    let mut sum = 0_i128;
    for r in readings {
        let dot = (u * i128::from(r.x?)).checked_add(v * i128::from(r.y?))?;
        sum = sum.checked_add(dot.checked_mul(dot)?)?;
    }
    Some(Energy::Ratio(sum, q.direction_norm()?))
}

/// The deployed query gets its own record, not the full seal or the oracle's pairs.
#[derive(Clone, Copy)]
enum Stored {
    Total(i128),
    Marginals(i128, i128),
    Complex(ComplexMoment),
    Real(Gram),
    Eigen(Pca),
    Projections(FixedProjections),
}

impl Stored {
    fn project(self, q: Query) -> Option<Energy> {
        let (u, v) = (i128::from(q.u), i128::from(q.v));
        let (uu, uv, vv) = (u * u, u * v, v * v);
        let n = match self {
            Self::Total(t) => return Some(Energy::Ratio(t, 2)),
            Self::Eigen(p) => return Some(Energy::Approx(p.energy(q))),
            Self::Marginals(a, c) => uu.checked_mul(a)?.checked_add(vv.checked_mul(c)?)?,
            Self::Real(g) => g.project(q.u, q.v)?,
            Self::Projections(f) => f.numerator(uu, uv, vv)?,
            Self::Complex(m) => m.numerator(q, uu - vv, uv)?,
        };
        Some(Energy::Ratio(n, q.direction_norm()?))
    }
}

impl FixedProjections {
    fn numerator(self, uu: i128, uv: i128, vv: i128) -> Option<i128> {
        let twice_b = self.diagonal.checked_sub(self.x)?.checked_sub(self.y)?;
        uu.checked_mul(self.x)?
            .checked_add(uv.checked_mul(twice_b)?)?
            .checked_add(vv.checked_mul(self.y)?)
    }
}

impl ComplexMoment {
    fn numerator(self, q: Query, difference: i128, product: i128) -> Option<i128> {
        let twice = q
            .direction_norm()?
            .checked_mul(self.total)?
            .checked_add(difference.checked_mul(self.square_re)?)?
            .checked_add(product.checked_mul(self.square_im)?.checked_mul(2)?)?;
        assert_eq!(twice % 2, 0);
        Some(twice / 2)
    }
}

#[derive(Clone, Copy)]
enum Arm {
    Raw,
    Total,
    Marginals,
    Complex,
    Gram,
    Pca,
    Fixed,
}

impl Arm {
    const ALL: [Self; 7] = [
        Self::Raw,
        Self::Total,
        Self::Marginals,
        Self::Complex,
        Self::Gram,
        Self::Pca,
        Self::Fixed,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Raw => "raw oracle",
            Self::Total => "total only",
            Self::Marginals => "marginals A,C",
            Self::Complex => "complex T,S",
            Self::Gram => "real Gram A,B,C",
            Self::Pca => "frozen PCA/eigen",
            Self::Fixed => "fixed 0/45/90",
        }
    }

    const fn index(self) -> usize {
        self as usize
    }

    /// Retained payload bytes and returned query scalars; excludes common framing.
    fn cost(self, pairs: usize) -> (usize, usize) {
        match self {
            Self::Raw => (16 * pairs, 2 * pairs),
            Self::Total => (16, 1),
            Self::Marginals => (32, 2),
            Self::Pca => (24, 3),
            Self::Complex | Self::Gram | Self::Fixed => (48, 3),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Stats {
    decisions: usize,
    wrong: usize,
    max_error: f64,
}

fn score_query(s: &Sealed, truth: Energy, q: Query, stats: &mut [Stats; 7]) {
    let Some(expected) = truth.above(q) else {
        return;
    };
    stats[Arm::Raw.index()].decisions += 1;
    for (arm, record) in [
        (Arm::Total, Stored::Total(s.complex.total)),
        (Arm::Marginals, Stored::Marginals(s.fixed.x, s.fixed.y)),
        (Arm::Complex, Stored::Complex(s.complex)),
        (Arm::Gram, Stored::Real(s.gram)),
        (Arm::Pca, Stored::Eigen(s.pca)),
        (Arm::Fixed, Stored::Projections(s.fixed)),
    ] {
        let Some(estimate) = record.project(q) else {
            continue;
        };
        if matches!(arm, Arm::Complex | Arm::Gram | Arm::Fixed) {
            assert_eq!(estimate, truth);
        }
        let Some(decision) = estimate.above(q) else {
            continue;
        };
        let stat = &mut stats[arm.index()];
        stat.decisions += 1;
        stat.wrong += usize::from(decision != expected);
        stat.max_error = stat.max_error.max((estimate.value() - truth.value()).abs());
    }
}

fn baseline() -> Option<Arm> {
    [Arm::Total, Arm::Marginals]
        .into_iter()
        .filter(|arm| {
            let (bytes, reads) = arm.cost(0);
            bytes <= BYTE_BUDGET && reads <= READ_BUDGET
        })
        .min_by_key(|arm| arm.cost(0))
}

fn keep(candidate: Stats, baseline: Stats, expected: usize) -> bool {
    let (bytes, reads) = Arm::Gram.cost(0);
    bytes <= BYTE_BUDGET
        && reads <= READ_BUDGET
        && candidate.decisions == expected
        && baseline.decisions == expected
        && candidate.wrong < baseline.wrong
}

fn score_fixture(
    name: &str,
    readings: &[Reading],
    stats: &mut [Stats; 7],
    windows: &mut usize,
    pairs: &mut usize,
) {
    let sealed = match seal(readings) {
        Ok(sealed) => sealed,
        Err(unknown) => {
            println!("  {name:<18} unknown: {unknown}; no summary and no decision");
            return;
        }
    };
    *windows += 1;
    *pairs += sealed.pairs;
    println!(
        "  {name:<18} sealed {} pairs: A={} B={} C={} raw-bytes={}",
        sealed.pairs,
        sealed.fixed.x,
        sealed.complex.square_im / 2,
        sealed.fixed.y,
        16 * sealed.pairs
    );
    for query in QUERIES {
        if let Some(truth) = oracle(readings, query) {
            score_query(&sealed, truth, query, stats);
        }
    }
}

fn noise() -> [Reading; 8] {
    let mut state = SEED;
    std::array::from_fn(|_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let x = ((state >> 16) % 11) as i64 - 5;
        state = state.rotate_left(23).wrapping_add(0x9e37_79b9_7f4a_7c15);
        let y = ((state >> 16) % 11) as i64 - 5;
        Reading::paired(x, y)
    })
}

fn protocol() -> Arm {
    println!(
        "Seed: 0x{SEED:016x}. Calibrated integer residual units; paired channels share a tick."
    );
    println!(
        "Normalization: divide squared projection by u^2+v^2. Precision: raw and three-field arms use checked i128; frozen PCA uses binary64."
    );
    println!(
        "Decision test fixed before results: projected energy is strictly above the printed rational threshold. Retained budget {BYTE_BUDGET} bytes/window and at most {READ_BUDGET} scalar reads/query."
    );
    println!(
        "Cross-term keep test: fewer wrong held-out decisions than the cheapest no-cross summary within budget. Complex earns no preference over an equal-width real or fixed-projection tie."
    );
    let baseline = baseline().expect("an admissible no-cross baseline");
    println!(
        "Preselected cheapest by retained bytes then query reads: {}.",
        baseline.name()
    );
    println!("Frozen query protocol (applied only after capture):");
    for query in QUERIES {
        println!(
            "  {:<12} direction ({:+},{:+}), threshold {}/{}",
            query.label, query.u, query.v, query.threshold_num, query.threshold_den
        );
    }
    println!("Fixtures:");
    baseline
}

const NULL: [Reading; 4] = [
    Reading::paired(1, 0),
    Reading::paired(-1, 0),
    Reading::paired(0, 1),
    Reading::paired(0, -1),
];

fn fixtures() -> ([Stats; 7], usize, usize) {
    const COMMON: [Reading; 4] = [
        Reading::paired(3, 3),
        Reading::paired(-3, -3),
        Reading::paired(2, 2),
        Reading::paired(-2, -2),
    ];
    const DIFFERENTIAL: [Reading; 4] = [
        Reading::paired(3, -3),
        Reading::paired(-3, 3),
        Reading::paired(2, -2),
        Reading::paired(-2, 2),
    ];
    const GAIN: [Reading; 4] = [
        Reading::paired(2, 6),
        Reading::paired(-2, -6),
        Reading::paired(3, 9),
        Reading::paired(-3, -9),
    ];
    const ROTATED: [Reading; 4] = [
        Reading::paired(-6, 2),
        Reading::paired(6, -2),
        Reading::paired(-9, 3),
        Reading::paired(9, -3),
    ];
    const WIDE: [Reading; 2] = [Reading::paired(134_217_728, 0), Reading::paired(0, 1)];
    const DELAYED: [Reading; 2] = [Reading::paired(1, 1), Reading::delayed(2, 2)];
    const DROPPED: [Reading; 2] = [Reading::paired(1, 1), Reading::dropped(2)];
    const OVERFLOW: [Reading; 3] = [
        Reading::paired(i64::MAX, 0),
        Reading::paired(i64::MAX, 0),
        Reading::paired(i64::MAX, 0),
    ];

    let mut stats = [Stats::default(); 7];
    let (mut windows, mut pairs) = (0, 0);
    let fixtures: [(&str, &[Reading]); 10] = [
        ("common mode", &COMMON),
        ("differential", &DIFFERENTIAL),
        ("null", &NULL),
        ("gain mismatch 1:3", &GAIN),
        ("basis rotation 90", &ROTATED),
        ("seeded noise", &noise()),
        ("wide exact", &WIDE),
        ("pair delay", &DELAYED),
        ("channel dropout", &DROPPED),
        ("overflow", &OVERFLOW),
    ];
    for (name, readings) in fixtures {
        score_fixture(name, readings, &mut stats, &mut windows, &mut pairs);
    }
    (stats, windows, pairs)
}

fn check_query_overflow() {
    // Separate refusal witness: the capture fits, the requested numerator does not.
    let edge = [Reading::paired(0, i64::MAX)];
    let s = seal(&edge).expect("single marginal fits i128");
    let q = QUERIES[4];
    assert!(oracle(&edge, q).is_none());
    for record in [
        Stored::Real(s.gram),
        Stored::Complex(s.complex),
        Stored::Projections(s.fixed),
    ] {
        assert!(record.project(q).is_none());
    }
    println!("  sealed (0,i64::MAX), direction (1,2): exact query overflow, unknown (not scored)");
}

fn report_totals(stats: &[Stats; 7], windows: usize, pairs: usize, queries: usize) {
    println!(
        "\nArm totals over {windows} sealed windows, {pairs} pairs, {queries} held-out queries:"
    );
    println!(
        "  arm | retained bytes | source scalar reads | query scalar reads | wrong/scored | unknown | max absolute energy error"
    );
    for arm in Arm::ALL {
        let stat = stats[arm.index()];
        let (bytes, source_reads, query_reads) = match arm {
            Arm::Raw => {
                let (bytes, reads) = arm.cost(pairs);
                (bytes, reads, reads * QUERIES.len())
            }
            _ => {
                let (bytes, reads) = arm.cost(0);
                (bytes * windows, 2 * pairs, reads * queries)
            }
        };
        println!(
            "  {} | {bytes} | {source_reads} | {query_reads} | {}/{} | {} | {:.6}",
            arm.name(),
            stat.wrong,
            stat.decisions,
            queries - stat.decisions,
            stat.max_error
        );
    }
    println!(
        "Query arithmetic (logical payload, not CPU timing): raw forms and squares a dot product per pair then sums; total compares T/2; marginals weight A,C by u²,v² and add; Gram also adds 2uvB; fixed first recovers 2B as diagonal−x−y; complex combines (u²+v²)T, (u²−v²)Re S and 2uv Im S then halves. Exact projected sums divide by u²+v²; decisions cross-multiply the rational threshold. Eigen uses atan2, cosine, sine and two weighted squares. Oracle checks and report conversion to binary64 are scorer work."
    );
    println!(
        "Capture checks every exact multiply and sum. The overflow, delay and dropout fixtures returned unknown; no zero was inserted. PCA stores binary64 and exposes its rounding loss on the wide fixture."
    );
}

fn verdict(stats: &[Stats; 7], baseline: Arm, queries: usize) {
    let total = stats[Arm::Total.index()];
    let marginals = stats[Arm::Marginals.index()];
    let gram = stats[Arm::Gram.index()];
    let complex = stats[Arm::Complex.index()];
    let fixed = stats[Arm::Fixed.index()];
    let pca = stats[Arm::Pca.index()];
    let selected = stats[baseline.index()];
    assert_eq!(complex.decisions, gram.decisions);
    assert_eq!(fixed.decisions, gram.decisions);
    assert_eq!(complex.wrong, gram.wrong);
    assert_eq!(fixed.wrong, gram.wrong);
    assert_eq!(complex.max_error, 0.0);
    assert_eq!(gram.max_error, 0.0);
    assert_eq!(fixed.max_error, 0.0);

    println!(
        "\nVerdict: retain a cross term: {}, {} wrong versus {} for the cheapest no-cross arm {}.",
        if keep(gram, selected, queries) {
            "pass"
        } else {
            "do not prefer"
        },
        gram.wrong,
        selected.wrong,
        baseline.name()
    );
    println!(
        "No-cross controls: total {} wrong; marginals {} wrong.",
        total.wrong, marginals.wrong
    );
    // On an isotropic window T/2 is the exact projected energy for every direction.
    let isotropic = seal(&NULL).expect("paired null");
    let mut tie = [Stats::default(); 7];
    for q in QUERIES {
        score_query(&isotropic, oracle(&NULL, q).unwrap(), q, &mut tie);
    }
    let (candidate, comparator) = (tie[Arm::Gram.index()], tie[baseline.index()]);
    assert_eq!(
        (candidate.decisions, comparator.decisions),
        (QUERIES.len(), QUERIES.len())
    );
    assert_eq!((candidate.wrong, comparator.wrong), (0, 0));
    assert!(!keep(candidate, comparator, QUERIES.len()));
    println!("Isotropic window alone: 0 wrong against 0; do not prefer the extra fields.");
    println!(
        "Complex preference: fail. Complex T,S, real Gram A,B,C and fixed 0/45/90 use the same 48 bytes, 3 query reads and make identical exact decisions."
    );
    println!(
        "Frozen PCA uses fewer bytes but made {} wrong decision(s); raw pairs preserve event order, which no sealed three-field summary can recover.",
        pca.wrong
    );
}

fn main() {
    let baseline = protocol();
    let (stats, windows, pairs) = fixtures();
    check_query_overflow();
    let queries = windows * QUERIES.len();
    report_totals(&stats, windows, pairs, queries);
    verdict(&stats, baseline, queries);
}

#[test]
fn retained_projection_matches_raw_on_all_held_out_decisions() {
    let (stats, _, _) = fixtures();
    let gram = stats[Arm::Gram.index()];
    let marginals = stats[Arm::Marginals.index()];
    assert_eq!((gram.decisions, gram.wrong), (42, 0));
    assert_eq!((marginals.decisions, marginals.wrong), (42, 4));
    check_query_overflow();
}
