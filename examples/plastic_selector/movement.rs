//! One scalar read per position. Only the scorer translates the grid cuts.
use super::{SEED, SQRT2_RECIP, radical_inverse, sobol, splitmix, turn};
use std::io::{self, BufWriter, Write};
#[path = "motion.rs"]
mod motion;
use motion::{FAMILIES, Motion};

const N: usize = 256;
const MAX_CELLS: usize = 12 * 12;
type Point = (u64, u64);
type Cell = (u8, u8);
const ARMS: [&str; 13] = [
    "plastic",
    "golden-sqrt2",
    "Sobol",
    "Owen-Sobol",
    "Halton",
    "random",
    "nested-scan",
    "supergolden-pair",
    "golden-ladder",
    "plastic-ladder",
    "supergolden-ladder",
    "doubling-ladder",
    "oracle",
];
const SCAN: usize = 6;
const DOUBLING: usize = 11;
const ORACLE: usize = 12;
// Ladder arms 8..=11: s[j]=s[j-1]+s[j-m] for golden m=2, plastic m=5 and the
// non-morphic supergolden m=3; None doubles at every level instead.
const LADDERS: [Option<usize>; 4] = [Some(2), Some(5), Some(3), None];
// One first span in reads, shared by every ladder. At 14 the golden third level
// is 251, the largest that still re-keys within the 256 reads.
const FIRST: std::ops::RangeInclusive<usize> = 4..=14;
const STEPS: Point = (0xaead_08f2_97c4_cbca, 0x772f_ad1e_de80_b462); // 1/s, 1/s², s³=s²+1.

// Binary nested Owen scramble: one keyed digit permutation per *input prefix*,
// independently keyed for each dimension. Include zero suffix digits too.
fn owen(x: u64, key: u64) -> u64 {
    let mut prefix = 1u64;
    let mut y = 0u64;
    for bit in (0..64).rev() {
        let digit = (x >> bit) & 1;
        y = (y << 1) | (digit ^ (splitmix(key ^ prefix) >> 63));
        prefix = (prefix << 1) | digit;
    }
    y
}

// Later levels are three recurrence steps apart, read far past the all-ones
// start so the ratio is the limiting one, then rounded at this first span.
fn spans(m: Option<usize>, first: usize) -> [usize; 3] {
    let Some(m) = m else {
        return [first, 2 * first, 4 * first];
    };
    let mut s = [1u64; 47];
    for j in 1..s.len() {
        s[j] = s[j - 1] + s[j.saturating_sub(m)];
    }
    let level = |k: usize| ((first as u64 * s[40 + 3 * k] + s[40] / 2) / s[40]) as usize;
    [first, level(1), level(2)]
}

fn ladder(spans: [usize; 3]) -> [Point; N] {
    // Same elementary Sobol net for every ratio. Change its origin at three
    // nested time scales; no Pisot power multiplies an angular position.
    assert!(
        spans[2] < N,
        "every ladder level must re-key within the reads"
    );
    std::array::from_fn(|t| {
        let (mut x, mut y) = sobol(t as u64 + 1);
        for (level, span) in spans.iter().enumerate() {
            let block = t / span;
            if block != 0 {
                let tag = SEED ^ ((level as u64 + 1) << 48) ^ block as u64;
                x = x.wrapping_add(splitmix(tag));
                y = y.wrapping_add(splitmix(!tag));
            }
        }
        (x, y)
    })
}

#[derive(Clone, Copy)]
struct Dims {
    c: u8,
    l: u8,
}
impl Dims {
    fn cells(self) -> usize {
        usize::from(self.c) * usize::from(self.l)
    }
    fn ranks(self, p: Point) -> Cell {
        (
            turn::rank(p.0, u64::from(self.c)) as u8,
            turn::rank(p.1, u64::from(self.l)) as u8,
        )
    }
    fn offsets(self, m: &Motion) -> [Cell; N] {
        m.offsets.map(|(c, l)| {
            (
                c.rem_euclid(i16::from(self.c)) as u8,
                l.rem_euclid(i16::from(self.l)) as u8,
            )
        })
    }
    fn scan(self, t: usize) -> Cell {
        (
            (t / usize::from(self.l) % usize::from(self.c)) as u8,
            (t % usize::from(self.l)) as u8,
        )
    }
}

#[derive(Clone, Copy, Default)]
struct Error {
    num: usize,
    den: usize,
}
impl Error {
    fn include(&mut self, num: usize, den: usize) {
        if self.den == 0 || num * self.den > self.num * den {
            *self = Self { num, den };
        }
    }
}
#[derive(Clone, Copy)]
struct Score {
    dark: usize,
    full: Option<usize>,
    deviation: Error,
}

fn epoch(d: Dims, points: &[Cell], shifts: &[Cell], oracle: bool) -> Score {
    let cells = d.cells();
    let mut visits = [0u16; MAX_CELLS];
    let mut unseen = cells;
    let mut full = None;
    for (t, (&(x, y), &(a, b))) in points.iter().zip(shifts).enumerate() {
        let id = if oracle {
            // The inverse translation is always a legal address. The oracle
            // uses it to observe the next label in this epoch exactly once per cycle.
            let (gx, gy) = d.scan(t);
            let pre = ((gx + d.c - a) % d.c, (gy + d.l - b) % d.l);
            usize::from((pre.0 + a) % d.c) * usize::from(d.l) + usize::from((pre.1 + b) % d.l)
        } else {
            let x = x + a;
            let y = y + b;
            usize::from(if x >= d.c { x - d.c } else { x }) * usize::from(d.l)
                + usize::from(if y >= d.l { y - d.l } else { y })
        };
        if visits[id] == 0 {
            unseen -= 1;
            if unseen == 0 {
                full = Some(t + 1);
            }
        }
        visits[id] += 1;
    }
    let err = visits[..cells]
        .iter()
        .map(|&v| (usize::from(v) * cells).abs_diff(points.len()))
        .max()
        .unwrap();
    Score {
        dark: unseen,
        full,
        deviation: Error {
            num: err,
            den: cells,
        },
    }
}

#[derive(Default, Clone, Copy)]
struct Summary {
    n: usize,
    dark: usize,
    worst: usize,
    worst_at: (u8, u8, usize, i16, i16),
    covers: usize,
    latest: usize,
    dev: Error,
}
impl Summary {
    fn add(&mut self, d: Dims, m: &Motion, s: Score) {
        if self.n == 0 || s.dark > self.worst {
            self.worst = s.dark;
            self.worst_at = (d.c, d.l, m.family, m.a, m.b);
        }
        self.n += 1;
        self.dark += s.dark;
        if let Some(t) = s.full {
            self.covers += 1;
            self.latest = self.latest.max(t);
        }
        self.dev.include(s.deviation.num, s.deviation.den);
    }
}

// One first span for all four ladders, so twins differ only in level ratio.
fn train() -> usize {
    let training = [Motion::floor_rates(11, 13), Motion::floor_rates(13, 17)];
    FIRST
        .min_by_key(|&first| {
            let (mut worst, mut dark) = (0, 0);
            for m in LADDERS {
                let tape = ladder(spans(m, first));
                let mut scores = Summary::default();
                for (c, l) in [(13, 4), (3, 15), (7, 13)] {
                    let d = Dims { c, l };
                    let ranks = tape.map(|p| d.ranks(p));
                    for motion in &training {
                        scores.add(d, motion, epoch(d, &ranks, &d.offsets(motion), false));
                    }
                }
                worst = worst.max(scores.worst);
                dark += scores.dark;
            }
            (worst, dark, first)
        })
        .unwrap()
}

fn standard_point(arm: usize, k: u64) -> Point {
    match arm {
        0 => turn::plastic(k),
        1 => (turn::golden(k), k.wrapping_mul(SQRT2_RECIP)),
        2 => sobol(k),
        3 => {
            let (x, y) = sobol(k);
            (owen(x, SEED), owen(y, !SEED))
        }
        4 => (radical_inverse(k, 2), radical_inverse(k, 3)),
        5 => (
            splitmix(SEED ^ k),
            splitmix(SEED.rotate_left(29) ^ k.wrapping_mul(0xd134_2543_de82_ef95)),
        ),
        7 => (k.wrapping_mul(STEPS.0), k.wrapping_mul(STEPS.1)),
        _ => unreachable!(),
    }
}

// Rank each normalized tape only once per geometry. The scan is told current
// dimensions, not offsets or future dimensions. Its counter does not reset.
fn ranks(d: Dims, tapes: &[[Point; N]; ARMS.len()]) -> [[Cell; N]; ARMS.len()] {
    std::array::from_fn(|arm| {
        std::array::from_fn(|t| {
            if arm == SCAN {
                d.scan(t)
            } else if arm == ORACLE {
                (0, 0)
            } else {
                d.ranks(tapes[arm][t])
            }
        })
    })
}

pub(super) fn run() {
    let out = io::stdout();
    let mut w = BufWriter::new(out.lock());
    let first = train();
    let ladder_spans = LADDERS.map(|m| spans(m, first));
    writeln!(w,"Moving cuts: 256 one-scalar reads per case; seed 0x{SEED:016x}. Keep only strictly fewer worst drift dark cells than best conventional AND neutral twin; worst and total static dark must not increase. Conventional ties: static worst, static total, drift total, arm order. A ladder earns ratio credit only if kept and strictly below the doubling ladder too. Oracle is diagnostic.").unwrap();
    let [golden, plastic, neutral, doubling] = ladder_spans.map(|[a, b, c]| format!("{a}/{b}/{c}"));
    writeln!(w,"One ladder first span for all ratios, chosen from {}..={} reads by (worst dark over ladders, summed dark, smaller span) only on 13x4,3x15,7x13 and floor-rate pairs 11/13,13/17: {first}. Spans in reads: golden {golden}, plastic {plastic}, supergolden {neutral}, doubling {doubling}. Other arms fixed.",FIRST.start(),FIRST.end()).unwrap();
    let tapes = std::array::from_fn(|arm| match arm {
        8..=DOUBLING => ladder(ladder_spans[arm - 8]),
        SCAN | ORACLE => [(0, 0); N],
        _ => std::array::from_fn(|t| standard_point(arm, t as u64 + 1)),
    });
    let (sums, drift) = scan_cases(&mut w, &tapes);
    report_comparators(&mut w, &sums, &drift);
    w.flush().unwrap();
}

type ArmSummaries = [Summary; ARMS.len()];
type FamilySummaries = [ArmSummaries; FAMILIES.len()];

fn scan_cases(
    mut w: impl Write,
    tapes: &[[Point; N]; ARMS.len()],
) -> (FamilySummaries, ArmSummaries) {
    let motions = motion::motions();
    let mut sums = [[Summary::default(); ARMS.len()]; FAMILIES.len()];
    let mut drift = [Summary::default(); ARMS.len()];
    writeln!(
        w,
        "case,channels,lags,family,a,b,arm,dark,first_full_read(0=never),max_cell_deviation"
    )
    .unwrap();
    for c in 2..=12 {
        for l in 2..=12 {
            let d = Dims { c, l };
            let mut small = Dims {
                c: 1 + l / 2,
                l: 1 + c / 2,
            };
            if small.c == d.c && small.l == d.l {
                small.l += 1;
            }
            let initial = ranks(d, tapes);
            let resized = ranks(small, tapes);
            for m in &motions {
                let offsets = d.offsets(m);
                let new_offsets = (m.family == 5).then(|| small.offsets(m));
                for (arm, name) in ARMS.iter().enumerate() {
                    let oracle = arm == ORACLE;
                    let s = if let Some(after) = &new_offsets {
                        let h = N / 2;
                        let mut s = epoch(d, &initial[arm][..h], &offsets[..h], oracle);
                        let tail = epoch(small, &resized[arm][h..], &after[h..], oracle);
                        s.dark += tail.dark;
                        s.full = s.full.and(tail.full.map(|t| h + t));
                        s.deviation.include(tail.deviation.num, tail.deviation.den);
                        s
                    } else {
                        epoch(d, &initial[arm], &offsets, oracle)
                    };
                    if oracle {
                        let unavoidable = if new_offsets.is_some() {
                            d.cells().saturating_sub(N / 2) + small.cells().saturating_sub(N / 2)
                        } else {
                            d.cells().saturating_sub(N)
                        };
                        assert_eq!(s.dark, unavoidable);
                    }
                    sums[m.family][arm].add(d, m, s);
                    if m.family != 0 {
                        drift[arm].add(d, m, s);
                    }
                    writeln!(
                        w,
                        "case,{c},{l},{},{},{},{name},{},{},{}/{}",
                        FAMILIES[m.family],
                        m.a,
                        m.b,
                        s.dark,
                        s.full.unwrap_or(0),
                        s.deviation.num,
                        s.deviation.den
                    )
                    .unwrap();
                }
            }
        }
    }
    (sums, drift)
}

fn report_comparators(mut w: impl Write, sums: &FamilySummaries, drift: &ArmSummaries) {
    writeln!(w,"summary,family,arm,cases,worst_dark,total_dark,full_cases,latest_successful_cover,worst_deviation,worst_dark_witness(grid/family/a/b)").unwrap();
    for (family, row) in FAMILIES
        .iter()
        .zip(sums)
        .chain(std::iter::once((&"all-drift", drift)))
    {
        for (&name, s) in ARMS.iter().zip(row) {
            let (c, l, f, a, b) = s.worst_at;
            writeln!(
                w,
                "summary,{family},{name},{},{},{},{},{},{}/{},{}x{}/{}/{a}/{b}",
                s.n, s.worst, s.dark, s.covers, s.latest, s.dev.num, s.dev.den, c, l, FAMILIES[f]
            )
            .unwrap();
        }
    }
    // Controls are fixed conventional schedules; neutral twins are a separate hurdle.
    let plain = (1..=SCAN)
        .min_by_key(|&a| {
            (
                drift[a].worst,
                sums[0][a].worst,
                sums[0][a].dark,
                drift[a].dark,
                a,
            )
        })
        .unwrap();
    writeln!(
        w,
        "Best conventional comparator: {} (worst drift {}, static worst {}, static total {}).",
        ARMS[plain], drift[plain].worst, sums[0][plain].worst, sums[0][plain].dark
    )
    .unwrap();
    let beats_comparator = |arm: usize| {
        drift[arm].worst < drift[plain].worst
            && sums[0][arm].worst <= sums[0][plain].worst
            && sums[0][arm].dark <= sums[0][plain].dark
    };
    for (arm, twin) in [(0, 7), (8, 10), (9, 10)] {
        let keep = beats_comparator(arm) && drift[arm].worst < drift[twin].worst;
        write!(w,"{}: worst drift {} vs comparator {} and twin {} ({}); static worst/total {}/{}; keep={keep}",ARMS[arm],drift[arm].worst,drift[plain].worst,drift[twin].worst,ARMS[twin],sums[0][arm].worst,sums[0][arm].dark).unwrap();
        if arm == 0 {
            writeln!(w, ".").unwrap();
        } else {
            let credit = keep && drift[arm].worst < drift[DOUBLING].worst;
            writeln!(
                w,
                "; doubling worst drift {}; ratio credit={credit}.",
                drift[DOUBLING].worst
            )
            .unwrap();
        }
    }
    let keep = beats_comparator(DOUBLING);
    writeln!(
        w,
        "{}: worst drift {} vs comparator {}; static worst/total {}/{}; keep={keep}.",
        ARMS[DOUBLING],
        drift[DOUBLING].worst,
        drift[plain].worst,
        sums[0][DOUBLING].worst,
        sums[0][DOUBLING].dark
    )
    .unwrap();
}
