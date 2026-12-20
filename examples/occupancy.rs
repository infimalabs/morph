//! A paid second sensor on the UCI Occupancy Detection recordings. See docs/research/occupancy.md.
use cache::manifest::{BACK, FORWARD, OCCUPANCY, TRAIN, Text};
use morph::paid_read::price_read;
use std::{array, path::Path, process::ExitCode};

#[path = "support/corpus/acquire.rs"]
mod acquire;
#[path = "occupancy/audit.rs"]
mod audit;
#[path = "support/corpus.rs"]
#[allow(dead_code)] // This consumer only needs the occupancy manifest and text reader.
mod cache;
#[path = "occupancy/partition.rs"]
mod partition;
struct Sample {
    sensors: [f64; 2],
    occupied: bool,
}
fn load(dir: &Path, text @ (file, n, _, _): Text) -> Vec<Sample> {
    let data = cache::read_text(dir, text).unwrap_or_else(|e| panic!("{file}: {e}"));
    let mut last = "";
    let mut samples = Vec::with_capacity(n);
    for line in std::str::from_utf8(&data).unwrap().lines().skip(1) {
        let mut fields = line.split(',');
        let stamp = fields.nth(1).unwrap().trim_matches('"');
        assert!(stamp > last, "timestamps not strictly increasing in {file}");
        last = stamp;
        let light = fields.nth(2).unwrap().parse().unwrap();
        let co2 = fields.next().unwrap().parse().unwrap();
        let occupied = match fields.nth(1) {
            Some("0") => false,
            Some("1") => true,
            _ => panic!("invalid occupancy"),
        };
        samples.push(Sample {
            sensors: [light, co2],
            occupied,
        });
    }
    assert_eq!(samples.len(), n);
    samples
}
const B: usize = 8;
type Counts = [u64; 2];
type Joint = [[Counts; B]; B];
struct Fit {
    cuts: [[f64; B - 1]; 2],
    joint: Joint,
    global: Counts,
    light_threshold: f64,
    stress_radius: f64,
}
fn bin(value: f64, cuts: &[f64; B - 1]) -> usize {
    cuts.partition_point(|&cut| value > cut)
}
fn majority(c: Counts, fallback: bool) -> bool {
    if c == [0, 0] { fallback } else { c[1] > c[0] }
}
fn fit(rows: &[Sample]) -> Fit {
    let cuts = array::from_fn(|ch| {
        let mut v: Vec<_> = rows.iter().map(|r| r.sensors[ch]).collect();
        v.sort_unstable_by(f64::total_cmp);
        array::from_fn(|i| v[((i + 1) * v.len()).div_ceil(B) - 1])
    });
    let mut global = [0; 2];
    let mut joint = [[[0; 2]; B]; B];
    for r in rows {
        let i = usize::from(r.occupied);
        global[i] += 1;
        joint[bin(r.sensors[0], &cuts[0])][bin(r.sensors[1], &cuts[1])][i] += 1;
    }
    // Sweep occupied if light >= t. Start with all vacant; on a tie keep the higher threshold.
    let mut sorted: Vec<_> = rows.iter().collect();
    sorted.sort_unstable_by(|a, b| b.sensors[0].total_cmp(&a.sensors[0]));
    let mut errors = global[1];
    let mut best = errors;
    let mut light_threshold = f64::INFINITY;
    for group in sorted.chunk_by(|a, b| a.sensors[0] == b.sensors[0]) {
        for r in group {
            if r.occupied { errors -= 1 } else { errors += 1 }
        }
        if errors < best {
            best = errors;
            light_threshold = group[0].sensors[0];
        }
    }
    let nearest = rows.len().div_ceil(10) - 1;
    let distance = |r: &Sample| (r.sensors[0] - light_threshold).abs();
    let (_, boundary, _) =
        sorted.select_nth_unstable_by(nearest, |a, b| distance(a).total_cmp(&distance(b)));
    Fit {
        cuts,
        joint,
        global,
        light_threshold,
        stress_radius: distance(boundary),
    }
}
#[derive(Clone, Copy)]
struct Branch {
    buy: bool,
    stop: bool,
    replies: [bool; B],
}
impl Branch {
    fn act(&self, buy: bool, read: impl FnOnce() -> usize) -> bool {
        if buy { self.replies[read()] } else { self.stop }
    }
}
fn reduce(replies: [Counts; B], loss: u64, prior: bool) -> Branch {
    let mut totals = [0; 2];
    let losses = replies.map(|[vacant, occupied]| {
        totals[0] += vacant;
        totals[1] += occupied;
        [loss * occupied, loss * vacant]
    });
    let stop = majority(totals, prior);
    Branch {
        buy: price_read(&losses, totals.iter().sum(), 1).is_some_and(|v| v.buy),
        stop,
        replies: replies.map(|c| majority(c, stop)),
    }
}
// Independent control: enumerate all 256 contingent guesses without using the value reduction.
fn enumerate(replies: [Counts; B], loss: u64, prior: bool) -> Branch {
    let mistakes = |mask: usize| {
        replies
            .iter()
            .enumerate()
            .map(|(k, c)| c[1 - ((mask >> k) & 1)])
            .sum::<u64>()
    };
    let vacant = mistakes(0);
    let occupied = mistakes(255);
    let mass = vacant + occupied;
    let stop = if mass == 0 { prior } else { occupied < vacant };
    let (informed, mask) = (0..256).map(|m| (mistakes(m), m)).min().unwrap();
    Branch {
        buy: informed * loss + mass < vacant.min(occupied) * loss,
        stop,
        replies: array::from_fn(|k| {
            if replies[k] == [0, 0] {
                stop
            } else {
                mask & (1 << k) != 0
            }
        }),
    }
}
// One calibration flip moves a label inside one reply bin, keeping exposure counts and fees.
// The gross value of the reading is loss · min(P, N), P and N summing the positive and
// negative occupied-minus-vacant margins; a flip moves min(P, N) by at most 2. Returns the
// purchase that survives every `flips` relabelings of this bin, or None. Ties stop.
fn survives(replies: [Counts; B], loss: u64, flips: u64) -> Option<bool> {
    let (mut positive, mut negative, mut mass) = (0, 0, 0);
    for [vacant, occupied] in replies {
        positive += occupied.saturating_sub(vacant);
        negative += vacant.saturating_sub(occupied);
        mass += vacant + occupied;
    }
    let gain = positive.min(negative);
    let reach = 2 * flips.min(mass);
    if loss * gain.saturating_sub(reach) > mass {
        Some(true)
    } else if loss * (gain + reach) <= mass {
        Some(false)
    } else {
        None
    }
}
#[derive(Default)]
struct Score {
    first: u64,
    second: u64,
    fp: u64,
    fn_: u64,
    prev: Option<bool>,
    changes: u64,
    edge_errors: u64,
    delay: Option<u64>,
    detected: u64,
    lag: u64,
    max_lag: u64,
}
impl Score {
    fn observe(&mut self, y: bool, guess: bool) {
        let wrong = y != guess;
        self.fp += u64::from(wrong && !y);
        self.fn_ += u64::from(wrong && y);
        if self.prev.replace(y).is_some_and(|p| p != y) {
            self.changes += 1;
            self.edge_errors += u64::from(wrong);
            self.delay = Some(0);
        }
        if let Some(d) = self.delay {
            if wrong {
                self.delay = Some(d + 1)
            } else {
                self.detected += 1;
                self.lag += d;
                self.max_lag = self.max_lag.max(d);
                self.delay = None;
            }
        }
    }
    fn print(&self, name: &str, loss: u64) {
        println!(
            "{name:12} {:5} {:5} {:4} {:4} {:6}   {}/{}      {} / {} / {}      {}",
            self.first,
            self.second,
            self.fp,
            self.fn_,
            self.first + self.second + loss * (self.fp + self.fn_),
            self.edge_errors,
            self.changes,
            self.lag,
            self.detected,
            self.max_lag,
            self.changes - self.detected
        );
    }
}
fn replay(f: &Fit, compact: &partition::Partition, rows: &[Sample], ch: usize, loss: u64) {
    let replies = |i: usize| {
        array::from_fn(|j| {
            if ch == 0 {
                f.joint[i][j]
            } else {
                f.joint[j][i]
            }
        })
    };
    let prior = f.global[1] > f.global[0];
    let table: [_; B] = array::from_fn(|i| reduce(replies(i), loss, prior));
    let literal: [_; B] = array::from_fn(|i| enumerate(replies(i), loss, prior));
    for i in 0..B {
        compact.check(i, replies(i), loss, literal[i], table[i]);
    }
    let training: u64 = f.global.iter().sum();
    let quota: u64 = (0..B)
        .filter(|&i| table[i].buy)
        .map(|i| replies(i).iter().flatten().sum::<u64>())
        .sum();
    let mut credit = 0;
    let mut scores: [Score; 6] = array::from_fn(|_| Score::default());
    let (mut difficult, mut near_errors, mut exposure) = (0, [0; 6], [0_u64; B]);
    for row in rows {
        let first = row.sensors[ch];
        let i = bin(first, &f.cuts[ch]);
        let b = table[i];
        let e = literal[i];
        exposure[i] += 1;
        assert_eq!(b.buy, e.buy);
        credit += quota;
        let scheduled = credit >= training;
        if scheduled {
            credit -= training;
        }
        let mut decisions = [false; 6];
        for (k, (model, buy)) in [
            (b, b.buy),
            (e, e.buy),
            (b, false),
            (b, true),
            (b, scheduled),
            (b, ch == 1),
        ]
        .into_iter()
        .enumerate()
        {
            let s = &mut scores[k];
            s.first += 1;
            let mut second = || {
                s.second += 1;
                row.sensors[1 - ch]
            };
            decisions[k] = if k == 5 {
                (if buy { second() } else { first }) >= f.light_threshold
            } else {
                model.act(buy, || bin(second(), &f.cuts[1 - ch]))
            };
        }
        assert_eq!(decisions[0], decisions[1]);
        // Scorer-only slice: even a CO2-only policy is assessed on these same rows.
        if (row.sensors[0] - f.light_threshold).abs() <= f.stress_radius {
            difficult += 1;
            for (errors, guess) in near_errors.iter_mut().zip(decisions) {
                *errors += usize::from(guess != row.occupied);
            }
        }
        for (s, g) in scores.iter_mut().zip(decisions) {
            s.observe(row.occupied, g);
        }
    }
    println!(
        "{} first, mistake {loss}, fixed-rate {quota}/{training}",
        if ch == 0 { "light" } else { "CO2" }
    );
    println!(
        "policy       first extra   FP   FN   bill  edge-wrong/changes  lag-sum / found / max  missed-runs"
    );
    for (s, name) in scores.iter().zip([
        "value",
        "enumeration",
        "single",
        "always",
        "fixed-rate",
        "light-cut",
    ]) {
        s.print(name, loss);
    }
    println!(
        "Within {:.2} lux of the training cut: errors {:?} of {difficult} in policy order",
        f.stress_radius, near_errors
    );
    // Certificates read the training counts and each row's first bin, never a test label.
    println!("calibration flips    buys certified / unresolved    stops certified / unresolved");
    let masses: [u64; B] = array::from_fn(|i| replies(i).iter().flatten().sum());
    for (name, flips) in [
        ("0", [0; B]),
        ("1", [1; B]),
        ("1% of bin", masses.map(|n| n.div_ceil(100))),
        ("5% of bin", masses.map(|n| n.div_ceil(20))),
    ] {
        let mut rows = [[0; 2]; 2];
        for i in 0..B {
            let certificate = survives(replies(i), loss, flips[i]);
            if flips[i] == 0 {
                assert_eq!(certificate, Some(table[i].buy));
            }
            rows[usize::from(!table[i].buy)][usize::from(certificate.is_none())] += exposure[i];
        }
        println!(
            "{name:17} {:9} / {:<10}  {:13} / {}",
            rows[0][0], rows[0][1], rows[1][0], rows[1][1]
        );
    }
}
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(first) = args.next() else {
        eprintln!("usage: occupancy (DIR | --fetch ROOT) [--audit | --audit-receipts]");
        return ExitCode::from(2);
    };
    let fetch = first == "--fetch";
    let root = if fetch {
        let Some(root) = args.next() else {
            eprintln!("--fetch requires a cache root");
            return ExitCode::from(2);
        };
        root
    } else {
        first
    };
    let mode = args.next();
    if mode
        .as_ref()
        .is_some_and(|m| m != "--audit" && m != "--audit-receipts")
        || args.next().is_some()
    {
        eprintln!("expected --audit or --audit-receipts");
        return ExitCode::from(2);
    }
    let dir = if fetch {
        match acquire::sync(Path::new(&root), OCCUPANCY) {
            Ok(dir) => dir,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        root.into()
    };
    let dir = dir.as_path();
    let f = fit(&load(dir, TRAIN));
    if let Some(mode) = mode {
        audit::run(&load(dir, FORWARD), &f, mode == "--audit-receipts");
        return ExitCode::SUCCESS;
    }
    let partitions = partition::calibrate(&f);
    println!("training light threshold (lux): {}", f.light_threshold);
    for (name, file) in [("earlier backcast", BACK), ("forward", FORWARD)] {
        let rows = load(dir, file);
        println!("{name}: {} rows", rows.len());
        for (ch, compact) in partitions.iter().enumerate() {
            for loss in [10, 100] {
                replay(&f, compact, &rows, ch, loss);
            }
        }
    }
    ExitCode::SUCCESS
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paid_branch_cannot_see_second_or_truth_before_purchase() {
        let mut rows = [[0; 2]; B];
        rows[0] = [3, 0];
        rows[1] = [0, 2];
        for loss in [1, 10] {
            let b = reduce(rows, loss, false);
            for (reply, y) in [(0, true), (1, false), (2, true)] {
                let mut reads = 0;
                let guess = b.act(b.buy, || {
                    reads += 1;
                    reply
                });
                let mut s = Score::default();
                s.observe(y, guess);
                assert_eq!(reads, u64::from(loss == 10));
                assert_eq!(guess, loss == 10 && reply == 1);
            }
        }
    }
    #[test]
    fn ties_and_absent_strata() {
        let mut r = [[0; 2]; B];
        r[0] = [0, 3];
        r[1] = [1, 0];
        for make in [reduce, enumerate] {
            let b = make(r, 4, false);
            assert!(!b.buy);
            assert!(b.act(true, || 7));
            let empty = make([[0; 2]; B], 100, true);
            assert!(empty.stop && !empty.buy);
        }
    }
    #[test]
    fn flip_certificate_never_contradicts_literal_tables() {
        // Visit every table within `flips` relabelings, recording the fewest that reverse `buy`.
        fn reverse(t: [Counts; B], loss: u64, buy: bool, flips: u64, depth: u64, min: &mut u64) {
            if enumerate(t, loss, false).buy != buy {
                *min = (*min).min(depth);
            }
            for j in 0..B {
                for from in 0..2 {
                    if depth < flips && t[j][from] > 0 {
                        let mut u = t;
                        u[j][from] -= 1;
                        u[j][1 - from] += 1;
                        reverse(u, loss, buy, flips, depth + 1, min);
                    }
                }
            }
        }
        // Bins 0 and 1 hold up to three labels of each kind, bin 2 at most one; five never reply.
        let radices = [4, 4, 4, 4, 2, 2];
        let (mut certified, mut ties, mut empty, mut reversed) = ([0; 2], 0, 0, 0);
        for code in 0..radices.iter().product() {
            let (mut t, mut rest) = ([[0; 2]; B], code);
            for (slot, radix) in t.iter_mut().take(3).flatten().zip(radices) {
                *slot = rest % radix;
                rest /= radix;
            }
            let mass: u64 = t.iter().flatten().sum();
            let totals = t.iter().fold([0, 0], |a, c| [a[0] + c[0], a[1] + c[1]]);
            let informed: u64 = t.iter().map(|c| c[0].min(c[1])).sum();
            for loss in [3, 10] {
                let buy = enumerate(t, loss, false).buy;
                let tie = mass > 0 && loss * (totals[0].min(totals[1]) - informed) == mass;
                assert!(!(tie && buy));
                ties += u64::from(tie);
                let mut min = u64::MAX;
                reverse(t, loss, buy, 2, 0, &mut min);
                for flips in 0..=2 {
                    match survives(t, loss, flips) {
                        Some(b) => {
                            assert!(b == buy && min > flips, "{t:?} {loss} {flips}");
                            certified[usize::from(b)] += u64::from(flips > 0);
                            empty += u64::from(flips > 0 && mass == 0);
                        }
                        None => reversed += u64::from(min <= flips),
                    }
                }
            }
        }
        let coverage = [certified[0], certified[1], ties, empty, reversed];
        assert!(!coverage.contains(&0), "{coverage:?}");
    }
    #[test]
    fn missed_changed_runs_are_not_zero_delay() {
        let mut s = Score::default();
        for (y, g) in [
            (false, false),
            (true, false),
            (true, false),
            (false, true),
            (false, false),
        ] {
            s.observe(y, g);
        }
        assert_eq!(
            (s.changes, s.edge_errors, s.detected, s.lag, s.max_lag),
            (2, 2, 1, 1, 1)
        );
    }
}
