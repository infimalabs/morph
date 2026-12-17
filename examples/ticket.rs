//! Two addresses from one numbered ticket. `ticket [table START COUNT]`.
#[path = "stations/grid.rs"]
mod grid;
#[path = "support/snapshot.rs"]
pub mod snapshot;
use morph::turn::{golden, rank};
use std::error::Error;

const SLOTS: usize = 64;
const SHARDS: usize = 8;
const CELLS: usize = SLOTS * SHARDS;
const RULES: [(&str, Rule); 6] = [
    ("golden high/low", Rule::Golden),
    ("golden high/id", Rule::IdShard),
    ("id mod/mod", Rule::Remainders),
    ("mixed high/low", Rule::Mixed),
    ("golden high/high", Rule::HighShard),
    ("striped grid", Rule::Grid),
];

#[derive(Clone, Copy)]
enum Rule {
    Golden,
    IdShard,
    Remainders,
    Mixed,
    HighShard,
    Grid,
}

// SplitMix64's public permutation, not a private draw.
fn mix(t: u64) -> u64 {
    let x = t.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn high_low(position: u64) -> (usize, usize) {
    (
        rank(position, SLOTS as u64) as usize,
        (position % SHARDS as u64) as usize,
    )
}

impl Rule {
    fn place(self, t: u64) -> (usize, usize) {
        let hi = |p| rank(p, SLOTS as u64) as usize;
        let lo = |p: u64| (p % SHARDS as u64) as usize;
        match self {
            Self::Golden => high_low(golden(t)),
            Self::IdShard => (hi(golden(t)), lo(t)),
            Self::Remainders => ((t % SLOTS as u64) as usize, lo(t)),
            Self::Mixed => high_low(mix(t)),
            Self::HighShard => {
                let p = golden(t);
                (hi(p), rank(p, SHARDS as u64) as usize)
            }
            Self::Grid => {
                let r = lo(t);
                let q = t / SHARDS as u64 % SLOTS as u64;
                ((q as usize + r * (SLOTS / SHARDS)) % SLOTS, r)
            }
        }
    }
}

struct Census {
    pairs: [[u64; SLOTS]; SHARDS],
    slots: [u64; SLOTS],
    shards: [u64; SHARDS],
    bytes: [u64; SHARDS],
}

impl Census {
    fn new() -> Self {
        Self {
            pairs: [[0; SLOTS]; SHARDS],
            slots: [0; SLOTS],
            shards: [0; SHARDS],
            bytes: [0; SHARDS],
        }
    }

    fn record(&mut self, (slot, shard): (usize, usize), bytes: u64) {
        self.pairs[shard][slot] += 1;
        self.slots[slot] += 1;
        self.shards[shard] += 1;
        self.bytes[shard] += bytes;
    }
}

fn span(counts: &[u64]) -> (u64, u64) {
    (*counts.iter().min().unwrap(), *counts.iter().max().unwrap())
}

/// Count empty slots, not the distance between occupied endpoints.
fn empty_arc(slots: &[u64]) -> usize {
    let mut longest = 0;
    let mut run = 0;
    for &n in slots.iter().chain(slots) {
        run = if n == 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    longest.min(slots.len())
}

fn compare(start: u64, count: u64, table: bool) {
    println!("\nstart {start}, {count} tickets; ideal count per pair = {count}/{CELLS}");
    println!(
        "rule              shard min..max  slot min..max  joint min..max  empty pairs  longest empty slot arc"
    );
    for (name, rule) in RULES {
        let mut c = Census::new();
        for i in 0..count {
            c.record(rule.place(start.wrapping_add(i)), 0);
        }
        let (a, b) = span(&c.shards);
        let (x, y) = span(&c.slots);
        let pairs = c.pairs.as_flattened();
        let (lo, hi) = span(pairs);
        let empty = pairs.iter().filter(|&&n| n == 0).count();
        let arc = empty_arc(&c.slots);
        println!("{name:<17} {a}..{b}  {x}..{y}  {lo}..{hi}  {empty}  {arc}");
        if table {
            for (shard, row) in c.pairs.iter().enumerate() {
                println!("  shard {shard}: {row:?}");
            }
        }
    }
}

/// Exact maximum max-bin minus min-bin across the given starts, and its
/// first witness. Moving one ticket at each end preserves the entire census.
fn worst_window(m: usize, first: u64, starts: usize) -> (u64, u64) {
    let shard = |t| (golden(t) % m as u64) as usize;
    let mut bins = vec![0; m];
    for i in 0..m {
        bins[shard(first.wrapping_add(i as u64))] += 1;
    }
    let mut worst = (0, first);
    for i in 0..starts {
        let t = first.wrapping_add(i as u64);
        let (lo, hi) = span(&bins);
        if hi - lo > worst.0 {
            worst = (hi - lo, t);
        }
        bins[shard(t)] -= 1;
        bins[shard(t.wrapping_add(m as u64))] += 1;
    }
    worst
}

fn workload() {
    // One global ticket per intact source line.
    let records = snapshot::FIELD_RECORDS;
    let mut counts = RULES.map(|_| Census::new());
    let mut t = 0;
    for line in records.split_inclusive(|&b| b == b'\n') {
        for ((_, rule), c) in RULES.iter().zip(&mut counts) {
            c.record(rule.place(t), line.len() as u64);
        }
        t += 1;
    }
    let total = records.len();
    println!("\nfield records: {t} lines, {total} bytes, {SHARDS} shards x {SLOTS} slots");
    for ((name, _), c) in RULES.iter().zip(&counts) {
        assert_eq!(c.bytes.iter().sum::<u64>(), total as u64);
        println!(
            "{name:<17} peak slot {}, bytes {:?}",
            span(&c.slots).1,
            c.bytes
        );
    }
}

fn periodic() {
    println!("\n512 tickets: 64 bytes every eighth ticket, one byte otherwise");
    let step = (golden(1) % SHARDS as u64) as usize;
    for (name, rule) in RULES {
        let mut c = Census::new();
        let mut hits = 0;
        let mut previous = rule.place(0).1;
        for t in 0..512 {
            let (slot, shard) = rule.place(t);
            if t != 0 && (previous + step) % SHARDS == shard {
                hits += 1;
            }
            previous = shard;
            c.record((slot, shard), if t % 8 == 0 { 64 } else { 1 });
        }
        println!(
            "{name:<17} bytes {:?}; last shard + {step}: {hits}/511 predictions",
            c.bytes
        );
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run(
        "unvisited slot/shard pairs (512 tickets, 64 slots x 8 shards)",
        |_, k| {
            let mut c = Census::new();
            for t in 0..CELLS {
                c.record(high_low(k.wrapping_mul(t as u64)), 0);
            }
            c.pairs.as_flattened().iter().filter(|&&n| n == 0).count()
        },
    ) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    if let Some(cmd) = args.next() {
        let usage = "usage: ticket [table START COUNT], 1 <= COUNT <= 1000000";
        if cmd != "table" {
            return Err(usage.into());
        }
        let start = args.next().ok_or(usage)?.parse()?;
        let count = args.next().ok_or(usage)?.parse()?;
        if args.next().is_some() || !(1..=1_000_000).contains(&count) {
            return Err(usage.into());
        }
        compare(start, count, true);
        return Ok(());
    }
    println!(
        "m-ticket windows at all starts 0..4096 (end excluded): worst shard spread @ first start"
    );
    for m in [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 15, 16, 32, 64, 128, 256] {
        let (spread, start) = worst_window(m, 0, 4096);
        if m.is_power_of_two() {
            assert_eq!(spread, 0);
        }
        println!("  {m} shards: {spread} @ {start}");
    }
    for (start, count) in [(0, 16), (0, 512), (4093, 512), (0, 4096)] {
        compare(start, count, false);
    }
    workload();
    periodic();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_golden_slot_can_split_across_the_counter_seam_in_one_tick() {
        let step = golden(1);
        let pair = [!step, step.wrapping_neg()];
        assert_eq!(pair.map(|p| high_low(p).0), [24, 24]);
        let next = pair.map(|p| p.wrapping_add(step));
        assert_eq!(next, [u64::MAX, 0]);
        assert_eq!(next.map(|p| high_low(p).0), [63, 0]);
    }

    #[test]
    fn equal_width_clock_and_address_reads_have_different_future_information() {
        for width in 2..=6 {
            let period = 1_u64 << width;
            for step in (1..period).step_by(2) {
                for kept in 1..width {
                    let labels = 1 << kept;
                    let block = period / labels;
                    let low = |p: u64| p % labels;
                    let high = |p: u64| rank(p << (64 - width), labels);
                    for p in 0..period {
                        let next = (p + step) % period;
                        assert_eq!(low(next), (low(p) + step) % labels);
                        assert_eq!(high(p), p / block);
                        for q in p + 1..(high(p) + 1) * block {
                            // Start with identical high labels. Within one residual
                            // cycle some tick puts a boundary between the two states.
                            assert!((1..block).any(|t| {
                                high((p + t * step) % period) != high((q + t * step) % period)
                            }));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unaligned_and_wrapping_windows_keep_every_binary_shard() {
        for k in 0..=8 {
            let m = 1 << k;
            for start in [0, u64::MAX - 255] {
                assert_eq!(worst_window(m, start, 4096), (0, start));
            }
        }
        assert_eq!(worst_window(3, 0, 4096), (3, 3));
        let witness = [3, 4, 5].map(|t| golden(t) % 3);
        assert!(witness.iter().all(|&r| r == witness[0]));
    }

    #[test]
    fn grid_covers_every_pair_once_even_across_ticket_wrap() {
        for start in [0_u64, 4093, u64::MAX - 17] {
            let mut c = Census::new();
            for i in 0..CELLS as u64 {
                c.record(Rule::Grid.place(start.wrapping_add(i)), 0);
            }
            assert_eq!(span(c.pairs.as_flattened()), (1, 1));
        }
        assert_eq!(empty_arc(&[0, 0, 1, 0]), 3);
    }
}
