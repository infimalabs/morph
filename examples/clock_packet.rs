//! Send an unsigned payload as a word ending at an exact tick on three labeled clocks.
//! `cargo run --example clock_packet -- 8 65` or `--repair golden 8 65`.

use morph::partition::Partition;
use std::error::Error;

#[path = "support/snapshot.rs"]
pub mod snapshot;

#[path = "clock_packet/repair.rs"]
mod repair;
#[path = "clock_packet/twist.rs"]
mod twist;

#[derive(Clone, Copy)]
struct Clock {
    name: &'static str,
    costs: &'static [usize], // A, B, ... in lexicographic order
    bit_ticks: usize,        // duration of a fixed one-bit word; see the report
}

const CLOCKS: [Clock; 3] = [
    Clock {
        name: "golden",
        costs: &[1, 2],
        bit_ticks: 2,
    },
    Clock {
        name: "plastic",
        costs: &[2, 3],
        bit_ticks: 5,
    },
    Clock {
        name: "golden-block",
        costs: &[2, 2, 3],
        bit_ticks: 2,
    },
];

struct Frame {
    clock: Clock,
    count: Vec<u128>, // exact number of completions at each remaining duration
    payloads: u128,
}

impl Frame {
    fn new(clock: Clock, bits: u32) -> Result<Self, &'static str> {
        if bits > u64::BITS {
            return Err("payload width exceeds 64 bits");
        }
        Ok(Self::for_values(clock, 1u128 << bits))
    }

    // Payload words and side tags each have their own alphabet and deadline.
    fn for_values(clock: Clock, payloads: u128) -> Self {
        let bits = u128::BITS - (payloads - 1).leading_zeros();
        let mut count = Vec::with_capacity(bits as usize * clock.bit_ticks + 1);
        count.push(1);
        while count[count.len() - 1] < payloads {
            let t = count.len();
            let n = clock
                .costs
                .iter()
                .filter_map(|d| t.checked_sub(*d))
                .map(|r| count[r])
                .sum();
            count.push(n);
        }
        Self {
            clock,
            count,
            payloads,
        }
    }

    fn ticks(&self) -> usize {
        self.count.len() - 1
    }

    // Only interior boundaries <= u64::MAX can be passed by a u64 rank.
    // The implicit last branch does not need its (possibly wider) total.
    fn cuts<'a>(&self, t: usize, buf: &'a mut [u64; 2]) -> Partition<'a> {
        let mut end = 0;
        let mut used = 0;
        for &d in &self.clock.costs[..self.clock.costs.len() - 1] {
            end += t.checked_sub(d).map_or(0, |r| self.count[r]);
            let Ok(cut) = u64::try_from(end) else { break };
            buf[used] = cut;
            used += 1;
        }
        Partition::from_ends(&buf[..used]).expect("sums of nonnegative counts")
    }

    fn encode(&self, payload: u64, word: &mut Vec<u8>) -> Result<(), &'static str> {
        let mut rank = payload;
        if u128::from(rank) >= self.payloads {
            return Err("payload does not fit frame");
        }
        word.clear();
        let mut t = self.ticks();
        while t != 0 {
            let mut buf = [0; 2];
            let cuts = self.cuts(t, &mut buf);
            let i = cuts.prefix_len(rank);
            if i > 0 {
                rank -= buf[i - 1];
            }
            word.push(b'A' + i as u8);
            t -= self.clock.costs[i];
        }
        Ok(())
    }

    fn decode(&self, word: &[u8]) -> Option<u64> {
        let (mut t, mut rank) = (self.ticks(), 0u64);
        for &label in word {
            let i = usize::from(label.checked_sub(b'A')?);
            let mut buf = [0; 2];
            let cuts = self.cuts(t, &mut buf);
            if i > 0 {
                rank = rank.checked_add(cuts.range(i - 1)?.end)?;
            }
            t = t.checked_sub(*self.clock.costs.get(i)?)?;
        }
        (t == 0 && u128::from(rank) < self.payloads).then_some(rank)
    }
}

fn bytes(path: &str) -> Result<(), Box<dyn Error>> {
    let input = snapshot::read(path)?;
    let frames = CLOCKS.map(|clock| Frame::new(clock, 8).unwrap());
    let mut word = Vec::with_capacity(frames.iter().map(Frame::ticks).max().unwrap());
    let mut labels = [0u128; 3];
    for byte in &input {
        let mut value = u64::from(*byte);
        for (frame, used) in frames.iter().zip(&mut labels) {
            frame.encode(value, &mut word)?;
            *used += word.len() as u128;
            value = frame.decode(&word).ok_or("word did not decode")?;
            assert_eq!(value, u64::from(*byte));
        }
    }
    println!(
        "{} bytes; A/B/C are distinct labels of known duration",
        input.len()
    );
    for (frame, used) in frames.iter().zip(labels) {
        let n = input.len() as u128;
        println!(
            "{}: {used} labels, {} ticks; independent bits {} ticks",
            frame.clock.name,
            n * frame.ticks() as u128,
            n * (8 * frame.clock.bit_ticks) as u128
        );
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: clock_packet BITS PAYLOAD | --encode CLOCK BITS PAYLOAD | --decode CLOCK BITS WORD | --repair CLOCK BITS PAYLOAD | --bytes PATH | --twist";
    let first = args.next().ok_or(usage)?;
    if first == "--twist" {
        if args.next().is_some() {
            return Err(usage.into());
        }
        twist::report();
        return Ok(());
    }
    let second = args.next().ok_or(usage)?;
    if matches!(first.as_str(), "--decode" | "--encode" | "--repair") {
        let clock = CLOCKS
            .into_iter()
            .find(|c| c.name == second)
            .ok_or("unknown clock")?;
        let bits = args.next().ok_or(usage)?.parse()?;
        let input = args.next().ok_or(usage)?;
        if args.next().is_some() {
            return Err(usage.into());
        }
        if first == "--repair" {
            return repair::report(clock, bits, input.parse()?);
        }
        let frame = Frame::new(clock, bits)?;
        if first == "--encode" {
            let mut word = Vec::with_capacity(frame.ticks() / clock.costs[0]);
            frame.encode(input.parse()?, &mut word)?;
            println!("{}", std::str::from_utf8(&word)?);
        } else {
            println!(
                "{}",
                frame
                    .decode(input.as_bytes())
                    .ok_or("invalid or unused word")?
            );
        }
        return Ok(());
    }
    if args.next().is_some() {
        return Err(usage.into());
    }
    if first == "--bytes" {
        return bytes(&second);
    }
    let bits = first.parse()?;
    let mut value = second.parse()?;
    let mut word = Vec::new();
    for clock in CLOCKS {
        let frame = Frame::new(clock, bits)?;
        frame.encode(value, &mut word)?;
        value = frame.decode(&word).ok_or("word did not decode")?;
        println!(
            "{}: {} ticks, {} words, {} unused; {} -> {value}",
            clock.name,
            frame.ticks(),
            frame.count[frame.ticks()],
            frame.count[frame.ticks()] - frame.payloads,
            std::str::from_utf8(&word)?
        );
    }
    Ok(())
}

#[cfg(test)]
#[path = "clock_packet/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "clock_packet/ring.rs"]
mod ring;
