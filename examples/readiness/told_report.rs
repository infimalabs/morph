//! Aggregate-only reports for the exact one-minute warning and the causal repeat-gap controls.
use super::{Even, POLICIES, Tick, Work, advise, panel_draw, prices, told_arms, transition};
use std::thread;

#[path = "told_echo.rs"]
mod echo;
#[path = "told_warned.rs"]
mod warned;
const P: [u64; 6] = [1, 2, 4, 8, 16, 32];
const LABEL: [&str; 3] = ["on demand", "hold", "stepper"];
const ECHO: [&str; 2] = ["echo", "twin"];
type Block = (usize, Vec<Tick>);
type Rows = [Work; 11];
// Fixed on demand and keep-one, then (hold, stepper, demand) per variant.
fn arm(rule: usize, word: usize) -> usize {
    2 + 3 * word + [2, 0, 1][rule]
}
fn cost(w: Work, p: u64, worth: u64) -> i64 {
    let mut rates = prices(p);
    rates[5] *= worth;
    w.bill(&rates).unwrap().try_into().unwrap()
}

// Independent audit of the two fixed policies; the stepper is scored only by the native rule.
#[derive(Copy, Clone, Default)]
struct Audit {
    work: Work,
    asks: [usize; 5],
}

impl Audit {
    fn charge(&mut self, ready: bool, present: bool, jobs: usize, look: bool, echo: bool) -> usize {
        let served = usize::from(ready && jobs > 0);
        let waiting = jobs - served;
        self.work.reads += 1 + u64::from(look) + u64::from(echo);
        self.work.idle += u64::from(present && ready && served == 0);
        self.work.warm += u64::from(present && !ready);
        self.work.serving += served as u64;
        self.work.waits += waiting as u64;
        self.work.moves += u64::from(present != ready);
        waiting
    }
}

fn warned_flags(
    start: bool,
    ask: bool,
    ready: bool,
    jobs: usize,
    stay: bool,
    hit: bool,
    has_next: bool,
) -> [bool; 5] {
    [
        start,
        ask && ready && jobs == 0 && !stay,
        jobs > 0 && !ready,
        !ready && jobs == 0 && has_next && !hit,
        false,
    ]
}

#[derive(Default)]
struct GapHistory {
    quiet: Option<usize>,
    carry: Option<usize>,
    gaps: [Option<usize>; 2],
}

impl GapHistory {
    fn observe(&mut self, closed: Option<usize>) {
        match closed {
            Some(0) => {
                if let Some(q) = &mut self.quiet {
                    *q += 1;
                }
            }
            Some(_) => {
                if let Some(q) = self.quiet.replace(0).filter(|&q| q > 0) {
                    self.gaps = [Some(q), self.gaps[0]];
                }
            }
            None => {}
        }
    }

    fn advance(&mut self, tape: &[Tick], t: usize, skip: usize, oracle: bool) {
        let closed = if t == 0 {
            self.carry
        } else {
            Some(tape[t - 1].offers)
        };
        self.observe(closed);
        if !oracle
            && t == 0
            && let Some(q) = &mut self.quiet
        {
            *q += skip;
        }
    }

    fn echo(&self, word: usize) -> bool {
        (word == 1 || self.gaps[0] == self.gaps[1])
            && self
                .quiet
                .zip(self.gaps[0])
                .is_some_and(|(q, g)| q + 1 == g)
    }

    fn hold_at(&self, live: bool, ready: bool, ahead: bool, hold: usize) -> (bool, bool) {
        let look = live && ready && !ahead && hold > 0;
        (look, look && self.quiet.is_some_and(|q| q < hold))
    }

    fn request(&self, oracle: bool, word: usize, live: bool, ready: bool, hit: bool) -> bool {
        word != 0
            && if oracle {
                hit && (word == 2 || ready)
            } else {
                live && self.echo(word)
            }
    }
}

fn rebuild(blocks: &[Block], hold: usize, word: usize, oracle: bool) -> Audit {
    let mut a = Audit::default();
    let mut history = GapHistory::default();
    for (skip, tape) in blocks {
        if oracle {
            history.quiet = None;
            history.carry = None;
        }
        let (mut ready, mut ahead, mut queue, mut t) = (false, false, 0, 0);
        while t < tape.len() || ready || queue > 0 {
            let live = t < tape.len();
            if live {
                history.advance(tape, t, *skip, oracle);
            }
            let hit = tape.get(t + 1).is_some_and(|x| x.offers > 0);
            let jobs = queue + tape.get(t).map_or(0, |x| x.offers);
            let (look, stay) = history.hold_at(live, ready, ahead, hold);
            let ask = history.request(oracle, word, live, ready, hit);
            let start = ask && !ready && jobs == 0;
            let flags = if oracle {
                warned_flags(start, ask, ready, jobs, stay, hit, t + 1 < tape.len())
            } else {
                [
                    ask,
                    ask && hit,
                    start,
                    start && hit,
                    ask && t + 1 == tape.len(),
                ]
            };
            for (n, flag) in a.asks.iter_mut().zip(flags) {
                *n += usize::from(flag);
            }
            let present = jobs > 0 || stay || ask;
            queue = a.charge(ready, present, jobs, look, !oracle && ask);
            ready = present;
            ahead = start;
            t += 1;
        }
        history.carry = tape.last().map(|x| x.offers);
    }
    a.work.predicates = a.work.reads;
    a
}

fn score_blocks(blocks: &[Block], oracle: bool, p: u64) -> Rows {
    let even = Even::of(&prices(p), true);
    let mut arms = told_arms(if oracle { "--warned" } else { "--echo" }, even);
    let mut rows = Rows::default();
    for (skip, tape) in blocks {
        // The aggregate scorer needs no per-job latency, per-opening log or advice vector.
        for (i, total) in rows.iter_mut().enumerate() {
            let mut opening = arms
                .get_mut(i.wrapping_sub(2))
                .map(|a| a.told_decision(tape, *skip, even));
            let (mut ready, mut queue, mut t) = (false, 0, 0);
            while t < tape.len() || ready || queue > 0 {
                let tick = tape.get(t).copied().unwrap_or_default();
                let (prepare, reads, tests) = if t >= tape.len() {
                    (false, 0, 0)
                } else if let Some(f) = &mut opening {
                    f(t, ready).0
                } else {
                    advise(POLICIES[i], &tape[..t], ready, 0, even.hold)
                };
                let (next, left, mut w) = transition(ready, queue, tick, prepare);
                w.reads = 1 + reads;
                w.predicates = 1 + tests;
                *total = total.join(w).unwrap();
                ready = next;
                queue = left;
                t += 1;
            }
            drop(opening);
            if i >= 2 {
                arms[i - 2].carry = tape.last().map(|x| x.offers);
            }
        }
    }
    rows
}
#[derive(Default)]
struct Fixed {
    agree: [usize; 3],
    seen: [[usize; 5]; 3],
}
impl Fixed {
    fn add(&mut self, a: &[Audit; 3], rows: &Rows, rule: usize, duplicate: bool) {
        for (w, a) in a.iter().enumerate() {
            self.agree[w] += usize::from(a.work == rows[arm(rule, w)]);
            if duplicate && w == 0 {
                self.agree[w] += usize::from(a.work == rows[0]);
            }
            for (x, n) in self.seen[w].iter_mut().zip(a.asks) {
                *x += n;
            }
        }
    }
}
struct Record {
    rows: [Rows; 6],
    demand: [Audit; 3],
    holds: [[Audit; 3]; 6],
    blocks: usize,
}
fn record(blocks: &[Block], oracle: bool) -> Record {
    Record {
        rows: P.map(|p| score_blocks(blocks, oracle, p)),
        demand: std::array::from_fn(|w| rebuild(blocks, 0, w, oracle)),
        holds: P.map(|p| std::array::from_fn(|w| rebuild(blocks, (2 * p + 2) as usize, w, oracle))),
        blocks: blocks.len(),
    }
}
fn tapes(row: &[(u32, u32)]) -> Vec<Block> {
    panel_draw::scored(row)
        .map(|(t, skip, bins)| {
            let mut tape = vec![Tick::default(); panel_draw::BLOCK as usize];
            for &(at, n) in bins {
                tape[(at - t) as usize].offers = n as usize;
            }
            (skip as usize, tape)
        })
        .collect()
}
#[derive(Copy, Clone, Default)]
struct Est {
    v: f64,
    se: f64,
}
impl Est {
    fn shown(self) -> String {
        if self.se.is_nan() {
            "no standard error".into()
        } else {
            format!("{:.2}", self.se)
        }
    }
}
struct Bills {
    rows: Vec<[i64; 11]>,
    floor: Vec<i64>,
    total: i64,
}
impl Bills {
    fn new(records: &[Record], pi: usize, worth: u64) -> Self {
        let rows: Vec<_> = records
            .iter()
            .map(|r| r.rows[pi].map(|w| cost(w, P[pi], worth)))
            .collect();
        let floor: Vec<_> = rows.iter().map(|r| r[0].min(r[1]).min(r[2])).collect();
        let total = floor.iter().sum();
        Self { rows, floor, total }
    }
    fn part(&self, a: usize, b: Option<usize>) -> Est {
        let delta = |r: &[i64; 11], f: i64| r[a] - b.map_or(f, |i| r[i]);
        let sum = self
            .rows
            .iter()
            .zip(&self.floor)
            .map(|(r, &f)| delta(r, f))
            .sum::<i64>();
        let v = (100 * sum) as f64 / self.total as f64;
        let n = self.rows.len() as f64;
        let deleted = || {
            self.rows
                .iter()
                .zip(&self.floor)
                .map(|(r, &f)| (100 * (sum - delta(r, f))) as f64 / (self.total - f) as f64)
        };
        let mean = deleted().sum::<f64>() / n;
        let se = ((n - 1.) / n * deleted().map(|x| (x - mean).powi(2)).sum::<f64>()).sqrt();
        Est { v, se }
    }
}
struct Cell {
    excess: [[Est; 3]; 3],
    delta: [[[Est; 2]; 3]; 3],
    whole: [Est; 3],
    lower: [[usize; 2]; 3],
    must: Option<(f64, f64)>,
    follows: Option<f64>,
}
struct Family {
    name: String,
    n: usize,
    demand: Fixed,
    cells: Vec<Cell>,
}
fn rate(n: usize, d: usize) -> Option<f64> {
    (d != 0).then(|| n as f64 / d as f64)
}
fn range(v: &[f64]) -> (f64, f64) {
    (
        v.iter().copied().fold(f64::INFINITY, f64::min),
        v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}
fn spans(v: &[f64]) -> String {
    let (a, b) = range(v);
    if v.is_empty() {
        "no cell".into()
    } else {
        format!("{a:+.2} to {b:+.2}")
    }
}
fn family(name: &str, records: &[Record], oracle: bool) -> Family {
    let n = records.len();
    let mut demand = Fixed::default();
    for r in records {
        demand.add(&r.demand, &r.rows[0], 0, !oracle);
    }
    let mut f = Family {
        name: name.into(),
        n,
        demand,
        cells: Vec::new(),
    };
    if n == 0 {
        println!("{name}: no record with a scored block, no rate");
        return f;
    }
    println!(
        "{name}: {n} records, {} blocks",
        records.iter().map(|r| r.blocks).sum::<usize>()
    );
    let mut agree = [0; 3];
    for r in records {
        for rows in &r.rows {
            for w in 0..3 {
                let ok = r.demand[w].work == rows[arm(0, w)];
                let ref_ok = w != 0 || r.demand[w].work == rows[0];
                agree[w] += if oracle {
                    usize::from(ok && ref_ok)
                } else {
                    usize::from(ok) + usize::from(w == 0 && ref_ok)
                };
            }
        }
    }
    if oracle {
        warned::header(&f, agree)
    } else {
        echo::header(&f, agree)
    }
    for (pi, p) in P.into_iter().enumerate() {
        let bills = Bills::new(records, pi, 1);
        let mut held = Fixed::default();
        for r in records {
            held.add(&r.holds[pi], &r.rows[pi], 1, false);
        }
        let excess = std::array::from_fn(|r| std::array::from_fn(|w| bills.part(arm(r, w), None)));
        let changes = |b: &Bills| {
            std::array::from_fn(|r| {
                std::array::from_fn(|k| {
                    let (a, z) = if oracle { (k, k + 1) } else { (k + 1, 0) };
                    b.part(arm(r, a), Some(arm(r, z)))
                })
            })
        };
        let delta = [
            changes(&bills),
            changes(&Bills::new(records, pi, 2)),
            changes(&Bills::new(records, pi, 4)),
        ];
        let whole = std::array::from_fn(|r| bills.part(arm(r, 0), Some(arm(r, 2))));
        let lower = std::array::from_fn(|r| {
            std::array::from_fn(|k| {
                bills
                    .rows
                    .iter()
                    .filter(|x| x[arm(r, k + 1)] < x[arm(r, 0)])
                    .count()
            })
        });
        let mut c = Cell {
            excess,
            delta,
            whole,
            lower,
            must: None,
            follows: None,
        };
        println!("  price {p}:");
        if oracle {
            let spared = records
                .iter()
                .map(|r| r.rows[pi][arm(0, 0)].waits as i64 - r.rows[pi][arm(0, 2)].waits as i64)
                .sum::<i64>();
            warned::cell(&f, &held, &mut c, p, spared)
        } else {
            echo::cell(&f, &held, &c, p, bills.total)
        }
        f.cells.push(c);
    }
    f
}
fn draw(name: &str, scale: f64, first: u32, n: u32, oracle: bool) -> Vec<Record> {
    if n == 0 {
        return Vec::new();
    }
    let chunk = n.div_ceil(thread::available_parallelism().map_or(1, |v| v.get() as u32));
    thread::scope(|s| {
        let jobs: Vec<_> = (0..n)
            .step_by(chunk as usize)
            .map(|i| {
                s.spawn(move || {
                    (i..(i + chunk).min(n))
                        .filter_map(|k| {
                            let blocks = tapes(&panel_draw::generated(name, scale, first + k));
                            (!blocks.is_empty()).then(|| record(&blocks, oracle))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|job| job.join().unwrap())
            .collect()
    })
}
pub(super) fn run(mode: &str) {
    let oracle = mode == "--hold-warned";
    let mut args = std::env::args().skip(2);
    if oracle {
        warned::hand()
    } else {
        echo::hand()
    }
    let mut first = if oracle { 3200 } else { 3600 };
    let mut n = 400;
    let mut families = panel_draw::FAMILIES;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--first" => first = args.next().unwrap().parse().unwrap(),
            "--records" => n = args.next().unwrap().parse().unwrap(),
            "--scales" => {
                for (_, s) in &mut families {
                    *s = args.next().unwrap().parse().unwrap();
                    assert!(s.is_finite() && *s > 0.);
                }
            }
            _ => panic!("unknown report option {arg}"),
        }
    }
    let mut sets = Vec::new();
    for (name, scale) in families.into_iter().chain(
        [("regular", 1.), ("jittered", 1.)]
            .into_iter()
            .take(if oracle { 0 } else { 2 }),
    ) {
        let rows = draw(name, scale, first, n, oracle);
        let missing = n as usize - rows.len();
        if missing != 0 {
            println!(
                "{name}: {missing} of {n} seeds gave a record without a scored block, left out"
            );
        }
        sets.push((name, rows));
    }
    let fs: Vec<_> = sets
        .into_iter()
        .map(|(name, r)| family(name, &r, oracle))
        .collect();
    if oracle {
        println!("== over the cells");
        warned::summary(&fs)
    } else {
        println!("== over the cells of the generated families");
        echo::summary(&fs[..5]);
        for f in &fs[5..] {
            println!("== the {} control", f.name);
            echo::summary(std::slice::from_ref(f));
            echo::by_price(f)
        }
    }
}
