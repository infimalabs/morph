//! Fractional service opportunities, indivisible arrivals, and the queue between them.
use morph::credit::{Credit, Share};
use std::error::Error;

#[path = "flow/bytes.rs"]
mod bytes;
#[path = "flow/pulses.rs"]
mod pulses;
#[path = "flow/range.rs"]
mod range;
#[path = "flow/repack.rs"]
mod repack;
#[path = "support/snapshot.rs"]
pub mod snapshot;
#[path = "flow/topology.rs"]
mod topology;

const TICKS: u64 = 65_536;
const RATE: u64 = 96; // Numerators and phases in this experiment use a 256-unit grid.

fn rate(k: u64) -> Share {
    Share::of(k, 256 - k).unwrap()
}

fn clock(phase: u64) -> Credit {
    Credit::from_bits(phase << 56)
}

fn grant(c: &mut Credit, n: u64, p: Share) -> u64 {
    let (a, next) = c.grant(n, p);
    *c = next;
    a
}

// SplitMix64. Taking the top byte couples all candidate sender rates on the same tape.
fn draw(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *seed;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    (x ^ (x >> 31)) >> 56
}

#[derive(Default)]
struct Link {
    sent: u64,
    done: u64,
    peak: u64,
    before: u64,
    area: u64,
}

impl Link {
    fn queued(&self) -> u64 {
        self.sent - self.done
    }

    fn tick(&mut self, arrival: u64, service: u64) -> u64 {
        self.sent += arrival;
        let available = self.queued();
        self.before = self.before.max(available);
        let served = available.min(service);
        self.done += served;
        let left = self.queued();
        self.peak = self.peak.max(left);
        self.area += left;
        served
    }
}

#[derive(Clone, Copy)]
enum Grants {
    Carry(Credit),
    Random(u64),
}

impl Grants {
    fn tick(&mut self, k: u64, p: Share) -> u64 {
        match self {
            Self::Carry(c) => grant(c, 1, p),
            Self::Random(seed) => u64::from(draw(seed) < k),
        }
    }
}

fn replay(mut sender: Grants, mut receiver: Grants, k: u64, ack_delay: u64) -> Link {
    let (arrive, serve) = (rate(k), rate(RATE));
    let mut link = Link::default();
    let mut ready = 0;
    for t in 0..TICKS {
        let offered = sender.tick(k, arrive);
        let allowed = ack_delay == 0 || (t >= ready && link.queued() == 0);
        if link.tick(offered * u64::from(allowed), receiver.tick(RATE, serve)) != 0 {
            ready = t + ack_delay;
        }
    }
    link
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let file = args
        .next()
        .unwrap_or_else(|| "examples/support/snapshot/field-records.txt".into());
    if file == "--pulses" {
        return pulses::run(args).map_err(Into::into);
    }
    if file == "--pulse-meter" {
        return Ok(pulses::run_meter(args)?);
    }
    if file == "--range" || file == "--resume-range" {
        return Ok(range::run(file == "--resume-range", args)?);
    }
    if file == "--batch-range" {
        return Ok(range::batch::run(args)?);
    }
    if file == "--flush-range" {
        return Ok(range::batch::run_flush(args)?);
    }
    if file == "--repack" {
        return Ok(repack::run(args)?);
    }
    if args.next().is_some() {
        return Err("usage: flow [FILE]".into());
    }
    let input = snapshot::read(file)?;
    let a = Grants::Carry(clock(192));
    let b = Grants::Carry(clock(17));
    let ra = Grants::Random(42);
    let rb = Grants::Random(73);
    println!("{TICKS} ticks; receiver {RATE}/256. Queue peaks before/after same-tick service.");
    for (label, sender, receiver, k, ack) in [
        ("carry/carry", a, b, RATE, 0),
        ("coin/carry", ra, b, RATE, 0),
        ("carry/coin", a, rb, RATE, 0),
        ("coin/coin", ra, rb, RATE, 0),
        ("wait 4 ticks for ACK", a, b, RATE, 4),
        ("sender +1/256", a, b, RATE + 1, 0),
    ] {
        let q = replay(sender, receiver, k, ack);
        println!(
            "{label:21} sent {:5} completed {:5} remaining {:4} peak {}/{} mean after {:.3}",
            q.sent,
            q.done,
            q.queued(),
            q.before,
            q.peak,
            q.area as f64 / TICKS as f64
        );
        if label == "carry/carry" {
            assert!(q.peak <= 1 && q.before <= 2);
        } else if matches!(sender, Grants::Random(_)) || matches!(receiver, Grants::Random(_)) {
            assert!(q.peak > 1);
        }
    }
    let result = |k| replay(ra, b, k, 0);
    let mut low = 0;
    let mut high = RATE;
    while high - low > 1 {
        let m = (low + high) / 2;
        if result(m).peak <= 1 {
            low = m;
        } else {
            high = m;
        }
    }
    let (pass, fail) = (result(low), result(high));
    assert!(pass.peak <= 1 && fail.peak > 1);
    println!(
        "seed 42: highest coin rate with post-service peak <=1: {low}/256 ({} sent; give up {}/256); next {high}/256 peaks at {}",
        pass.sent,
        RATE - low,
        fail.peak
    );
    topology::chain();
    topology::fork();
    topology::throttle();
    let (mut schedule, mut noise) = (clock(192), ra);
    let p = rate(RATE);
    let (mut blocked, mut guessed, mut arrivals) = (0, 0, 0);
    for _ in 0..TICKS {
        let predicted = grant(&mut schedule, 1, p);
        let coin = noise.tick(RATE, p);
        blocked += predicted;
        arrivals += coin;
        guessed += predicted * coin;
    }
    println!(
        "same {blocked} predicted slots unavailable: carry loses {blocked}/{blocked} offers, coin loses {guessed}/{arrivals}"
    );
    bytes::compare(&input)
}
