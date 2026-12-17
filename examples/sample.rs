//! Keep events without reading their values; audit both the count and the estimated total.
//! `cargo run --offline --release --example sample [-- FILE ...]`
#[path = "sample/adaptive.rs"]
mod adaptive;
#[path = "sample/search.rs"]
mod search;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use morph::{
    credit::{Credit, Share},
    turn::{golden, rank},
};
use std::{
    error::Error,
    io::{BufRead, BufReader},
};

const N: u64 = 4096;
const HIGH: u64 = 64;
const PREFIXES: [u64; 4] = [17, 128, 1024, 1692];
const METHODS: [&str; 8] = [
    "every kth",
    "raw golden",
    "block golden",
    "banked block",
    "whole quotas",
    "random 17",
    "random 31",
    "random 73",
];
const SEEDS: [u64; 3] = [17, 31, 73];

// SplitMix64, evaluated directly at the event number. A repeatable control, not independent entropy.
fn mixed(i: u64, seed: u64) -> u64 {
    let mut x = seed.wrapping_add(i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn raw_pick(i: u64, k: u64) -> bool {
    rank(golden(i), k) == 0
}

fn block_pick(i: u64, k: u64) -> bool {
    i % k == rank(golden(i / k), k)
}

#[derive(Default, Clone, Copy)]
struct Reading {
    kept: u64,
    estimated: i128,
}

struct Source {
    k: u64,
    share: Share,
    credit: Credit,
    seen: u64,
    truth: i128,
    readings: [Reading; METHODS.len()],
}

impl Source {
    fn new(k: u64) -> Self {
        assert!(matches!(k, 2 | 4 | 8)); // the target is an exact number of eighths
        Self {
            k,
            share: Share::of(1, k - 1).unwrap(),
            credit: Credit::from_bits(0),
            seen: 0,
            truth: 0,
            readings: Default::default(),
        }
    }

    fn event(&mut self, global: u64, bytes: u64) {
        let (i, k) = (self.seen, self.k);
        let (grant, next) = self.credit.grant(1, self.share);
        self.credit = next;
        let [a, b, c] = SEEDS.map(|s| rank(mixed(global, s), k) == 0);
        let rotated_slot = block_pick(i, k);
        let decisions = [
            i.is_multiple_of(k),
            raw_pick(i, k),
            rotated_slot,
            i >= k && rotated_slot,
            grant != 0,
            a,
            b,
            c,
        ];
        for (reading, keep) in self.readings.iter_mut().zip(decisions) {
            if keep {
                reading.kept += 1;
                reading.estimated += i128::from(bytes) * i128::from(k);
            }
        }
        self.seen += 1;
        self.truth += i128::from(bytes);
    }
}

struct Trial {
    sources: Vec<Source>,
    n: u64,
}

impl Trial {
    fn new(rates: impl Iterator<Item = u64>) -> Self {
        Self {
            sources: rates.map(Source::new).collect(),
            n: 0,
        }
    }

    fn event(&mut self, source: usize, value: u64) {
        self.sources[source].event(self.n, value);
        self.n += 1;
        if PREFIXES.contains(&self.n) {
            self.report();
        }
    }

    fn finish(&self) {
        if !PREFIXES.contains(&self.n) {
            self.report();
        }
    }

    fn report(&self) {
        let truth = self.sources.iter().map(|s| s.truth).sum::<i128>();
        println!(
            "prefix {}: true total {truth} bytes; columns: all, then sources in input order",
            self.n
        );
        for (m, name) in METHODS.iter().enumerate() {
            let cells = self.sources.iter().map(|s| {
                (
                    s.readings[m].kept,
                    u128::from(s.seen) * u128::from(8 / s.k),
                    s.readings[m].estimated - s.truth,
                )
            });
            let all = cells
                .clone()
                .fold((0, 0, 0), |(a, b, c), (x, y, z)| (a + x, b + y, c + z));
            print!("  {name:<12}");
            for (kept, eighths, error) in std::iter::once(all).chain(cells) {
                print!(
                    "  {kept}:{}.{:03}:{error:+}",
                    eighths / 8,
                    eighths % 8 * 125
                );
            }
            println!();
        }
    }
}

fn file_trial(files: &[String]) -> Result<(), Box<dyn Error>> {
    let rates = [2, 4, 8, 8].into_iter().cycle().take(files.len());
    println!("\nfile lines (including line endings), concatenated in argument order");
    for (file, k) in files.iter().zip(rates.clone()) {
        println!("  {file}: target 1/{k}");
    }
    let mut trial = Trial::new(rates);
    // Only a count crosses a buffer boundary, even for a multi-megabyte line.
    for (s, path) in files.iter().enumerate() {
        let mut input = BufReader::new(snapshot::open(path).map_err(|e| format!("{path}: {e}"))?);
        let mut pending = 0;
        loop {
            let buf = input.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let size = buf.len();
            for piece in buf.split_inclusive(|&b| b == b'\n') {
                pending += piece.len() as u64;
                if piece.ends_with(b"\n") {
                    trial.event(s, pending);
                    pending = 0;
                }
            }
            input.consume(size);
        }
        if pending != 0 {
            trial.event(s, pending);
        }
    }
    trial.finish();
    Ok(())
}

fn synthetic(label: &str, high: impl Fn(u64) -> bool) {
    println!("\n{label}: one source, target 1/4");
    let mut trial = Trial::new(std::iter::once(4));
    for i in 0..N {
        trial.event(0, if high(i) { HIGH } else { 0 });
    }
    trial.finish();
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut files: Vec<_> = std::env::args().skip(1).collect();
    if files == ["--adaptive"] {
        adaptive::run();
        return Ok(());
    }
    if files.is_empty() {
        files.extend(
            [
                "examples/support/snapshot/calibration.txt",
                "examples/support/snapshot/field-records.txt",
            ]
            .map(String::from),
        );
    }
    println!(
        "Each cell is kept events : exact target count : signed byte error (sum of k times kept bytes minus all bytes). Positive is high. One local clock per source; all rules see the same events."
    );
    synthetic("every fourth event is large", |i| i % 4 == 0);
    for (label, pick) in [
        ("raw golden", raw_pick as fn(u64, u64) -> bool),
        ("block golden", block_pick),
    ] {
        let (period, mask, error) = search::periodic(N, 4, 64, pick);
        println!(
            "\n{label}: worst absolute error with 0 or {HIGH} bytes, {N} events, periods 1..64: period {period}, mask {mask:#018x}, signed error {error:+} bytes"
        );
        synthetic("replaying that periodic witness", |i| {
            mask >> (i % u64::from(period)) & 1 != 0
        });
    }
    synthetic("only block golden's retained events are large", |i| {
        block_pick(i, 4)
    });
    file_trial(&files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pausing_a_source_neither_spends_its_quota_nor_restarts_its_block() {
        let mut sources = [Source::new(2), Source::new(8)];
        for t in 0..512 {
            let s = usize::from((t / 11) % 3 == 0);
            let source = &mut sources[s];
            source.event(t, 13);
            let (n, k) = (source.seen, source.k);
            let block = source.readings[2];
            let banked = source.readings[3];
            let quota = source.readings[4];
            assert!((block.kept * k).abs_diff(n) < k);
            assert!(banked.kept <= n / k && n / k - banked.kept <= 1);
            assert_eq!(quota.kept, n / k);
            assert_eq!(quota.estimated - source.truth, -13 * i128::from(n % k));
        }
    }
}
