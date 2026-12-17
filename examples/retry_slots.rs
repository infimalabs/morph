//! Delays after one common failure: `retry_slots [SLOTS [MAX_CLIENTS]]`.
#[path = "stations/grid.rs"]
mod grid;
use morph::turn::{golden, rank};
use std::error::Error;

// Linear gaps in a single window: slot 0 and the last slot are not neighbors.
struct Slots {
    ordered: Vec<u64>,
    gap: u64,
    peak: usize,
}

impl Slots {
    fn new(n: usize) -> Self {
        Self {
            ordered: Vec::with_capacity(n),
            gap: u64::MAX,
            peak: 0,
        }
    }

    fn add(&mut self, slot: u64) {
        let lo = self.ordered.partition_point(|&x| x < slot);
        let hi = self.ordered.partition_point(|&x| x <= slot);
        self.peak = self.peak.max(hi - lo + 1);
        if lo > 0 {
            self.gap = self.gap.min(slot - self.ordered[lo - 1]);
        }
        if let Some(&next) = self.ordered.get(lo) {
            self.gap = self.gap.min(next - slot);
        }
        self.ordered.insert(lo, slot);
    }
}

// Seeded SplitMix64. Reject the incomplete residue block before reducing
// to slots; birthday probabilities below describe independent uniform draws.
fn jitter(seed: &mut u64, w: u64) -> u64 {
    loop {
        *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        if z >= w.wrapping_neg() % w {
            return z % w;
        }
    }
}

fn arc(delta: u64) -> u64 {
    let x = golden(delta);
    x.min(x.wrapping_neg())
}

fn prefix(w: u64, clients: usize) {
    let mut turn = Slots::new(clients);
    let mut random = Slots::new(clients);
    let (mut seed, mut smallest, mut log_clear) = (17, u64::MAX, 0.0_f64);
    println!("{w} slots from one common start. Gap in slots / maximum clients in one slot.");
    println!("   n     golden       bound       even      jitter    P(any collision, iid)");
    for id in 0..clients as u64 {
        turn.add(rank(golden(id), w));
        random.add(jitter(&mut seed, w));
        let n = id + 1;
        if n == 1 {
            println!("   1       -/1           -         -/1         -/1    0 (no pair)");
            continue;
        }
        smallest = smallest.min(arc(id));
        let bound = rank(smallest, w);
        assert!(turn.gap >= bound);
        let collision = if id < w {
            log_clear += (-(id as f64) / w as f64).ln_1p();
            -log_clear.exp_m1()
        } else {
            1.0
        };
        // Even slots are floor(i*w/n), i=0..n-1; changing n moves them.
        println!(
            "{n:4} {:7}/{:<3} {bound:9} {:7}/{:<3} {:7}/{:<3} {collision:12.8}",
            turn.gap,
            turn.peak,
            w / n,
            n.div_ceil(w),
            random.gap,
            random.peak
        );
    }
}

fn attempts(w: u64) {
    // Stable tickets, one shared failure epoch per attempt. Gaps in IDs are
    // retained rather than renumbering survivors when the population changes.
    println!("\nbackoff: tickets and golden delays (fresh common start each attempt)");
    for (attempt, ids) in [
        &[0, 1, 2, 3, 4, 5][..],
        &[0, 2, 3, 5, 6, 7][..],
        &[0, 3, 5, 7, 8, 9][..],
    ]
    .iter()
    .enumerate()
    {
        let window = w << attempt;
        let mut slots = Slots::new(ids.len());
        print!("  W={window}:");
        for &id in *ids {
            let slot = rank(golden(id), window);
            slots.add(slot);
            print!(" {id}:{slot}");
        }
        let span = ids[ids.len() - 1] - ids[0];
        let bound = rank((1..=span).map(arc).min().unwrap(), window);
        assert!(slots.gap >= bound);
        println!("   gap {}, bound by ticket span {bound}", slots.gap);
    }
    // Inverse of the odd step modulo 2^64: Newton doubles the correct bits.
    let mut other = 1u64;
    for _ in 0..6 {
        other = other.wrapping_mul(2u64.wrapping_sub(golden(other)));
    }
    assert_eq!(golden(other), 1);
    println!("arbitrary distinct tickets 0 and {other}: both in slot 0 (positions 0 and 1)");
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run("retry minimum linear gap (16 tickets, 64 slots)", |_, k| {
        let mut slots = Slots::new(16);
        for id in 0..16 {
            slots.add(rank(k.wrapping_mul(id), 64));
        }
        slots.gap
    }) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    let w: u64 = args.next().as_deref().unwrap_or("64").parse()?;
    let n: usize = args.next().as_deref().unwrap_or("24").parse()?;
    if args.next().is_some() || !(1..=u64::MAX / 4).contains(&w) || !(1..=256).contains(&n) {
        return Err("usage: retry_slots [SLOTS in 1..=u64::MAX/4 [MAX_CLIENTS in 1..=256]]".into());
    }
    prefix(w, n);
    attempts(w);
    Ok(())
}
