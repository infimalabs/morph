//! Locate either owner's grants and the peer prefix needed to publish in order.
//! The CLI queries the first owner on a frozen, one-unit-per-tick clock.
//! `cargo run --example grant_ticks -- 0,1,2,3 8@1:3 4@0:1 2@1:0`

#[path = "grant_ticks/receipts.rs"]
mod receipts;

use morph::credit::{Credit, Share};
use morph::partition::Partition;
use std::error::Error;

struct Rate {
    credit: Credit,
    share: Share,
}

struct History {
    tick_ends: Vec<u64>,
    grant_ends: Vec<u64>,
    rates: Vec<Rate>,
    carry: Credit,
}

impl History {
    fn new(epochs: usize) -> Self {
        Self {
            tick_ends: Vec::with_capacity(epochs),
            grant_ends: Vec::with_capacity(epochs),
            rates: Vec::with_capacity(epochs),
            carry: Credit::EVEN,
        }
    }

    fn push(&mut self, ticks: u64, share: Share) -> Result<(), &'static str> {
        let end = self
            .tick_ends
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(ticks)
            .ok_or("total ticks exceed u64")?;
        let (grants, carry) = self.carry.grant(ticks, share);
        self.rates.push(Rate {
            credit: self.carry,
            share,
        });
        self.tick_ends.push(end);
        self.grant_ends
            .push(self.grant_ends.last().copied().unwrap_or(0) + grants);
        self.carry = carry;
        Ok(())
    }

    fn clocks(&self) -> [Clock<'_>; 2] {
        let ticks = Partition::from_ends(&self.tick_ends).expect("cumulative ticks");
        let first = Partition::from_ends(&self.grant_ends).expect("cumulative grants");
        [Owner::A, Owner::B].map(|owner| Clock {
            owner,
            ticks,
            first,
            rates: &self.rates,
        })
    }
}

#[derive(Clone, Copy)]
enum Owner {
    A,
    B,
}

#[derive(Debug, PartialEq, Eq)]
struct Grant {
    tick: u64,
    // With our own preceding grants published, the peer must have published
    // at least this many consecutive grants of the same run.
    peer_prefix: u64,
}

struct Clock<'a> {
    owner: Owner,
    ticks: Partition<'a>,
    first: Partition<'a>,
    rates: &'a [Rate],
}

impl Clock<'_> {
    // Number of grants issued strictly before the given tick boundary.
    fn rank(&self, before: u64) -> Option<u64> {
        let a = if before == self.ticks.total() {
            self.first.total()
        } else {
            let (i, offset) = self.ticks.locate(before)?;
            let rate = &self.rates[i];
            let (local, _) = rate.credit.grant(offset, rate.share);
            self.first.range(i)?.start + local
        };
        Some(match self.owner {
            Owner::A => a,
            Owner::B => before - a,
        })
    }

    fn select(&self, grant: u64) -> Option<Grant> {
        let i = match self.owner {
            Owner::A => self.first.prefix_len(grant),
            Owner::B => {
                // B's cumulative ends are tick ends minus A's ends. Search
                // that monotone difference without storing a third index.
                let (mut lo, mut hi) = (0, self.rates.len());
                while lo < hi {
                    let mid = lo.midpoint(hi);
                    if self.ticks.range(mid)?.end - self.first.range(mid)?.end <= grant {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                lo
            }
        };
        let rate = self.rates.get(i)?;
        let start = self.ticks.range(i)?.start;
        let first = self.first.range(i)?.start;
        let bits = rate.credit.bits();
        let p = rate.share.numerator();
        let (prior, phase, numerator) = match self.owner {
            Owner::A => (first, bits, p),
            Owner::B => (start - first, !bits, Share::ALL.numerator() - p),
        };
        // The selected epoch contains a grant, so the numerator is positive.
        let j = grant - prior;
        let offset = (((u128::from(j) + 1) << 64) - 1 - u128::from(phase)) / numerator;
        let tick = start + offset as u64;
        Some(Grant {
            tick,
            peer_prefix: tick - grant,
        })
    }
}

fn command(input: &str) -> Result<(u64, [u64; 2]), Box<dyn Error>> {
    let (ticks, weights) = input.split_once('@').ok_or("expected TICKS@A:B")?;
    let (a, b) = weights.split_once(':').ok_or("expected weights A:B")?;
    Ok((ticks.parse()?, [a.parse()?, b.parse()?]))
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let queries = args
        .next()
        .ok_or("usage: grant_ticks GRANT[,GRANT...] [TICKS@A:B ...]")?;
    if queries == "--receipts" {
        return receipts::run(args);
    }
    let mut history = History::new(args.len());
    for arg in args {
        let (ticks, [a, b]) = command(&arg)?;
        let share = Share::of(a, b).ok_or("two zero weights have no share")?;
        history.push(ticks, share)?;
    }
    let [clock, _] = history.clocks();
    println!(
        "{} ticks, {} grants to A",
        clock.ticks.total(),
        clock.first.total()
    );
    for query in queries.split(',') {
        let grant = query.parse()?;
        if let Some(Grant { tick: t, .. }) = clock.select(grant) {
            println!(
                "grant {grant}: tick {t}, prefix {} -> {}",
                clock.rank(t).unwrap(),
                clock.rank(t + 1).unwrap()
            );
        } else {
            println!("grant {grant}: no such grant");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_rates_match_an_explicit_tick_history() {
        for a in 0..=8 {
            for b in 0..=8 {
                for c in 0..=8 {
                    let mut history = History::new(4);
                    let mut ticks = Vec::new();
                    let mut eighths = 0;
                    for (duration, rate) in [(5, a), (0, 8), (7, b), (3, c)] {
                        history
                            .push(duration, Share::of(rate, 8 - rate).unwrap())
                            .unwrap();
                        for _ in 0..duration {
                            let old = (eighths + 4) / 8;
                            eighths += rate;
                            ticks.push((eighths + 4) / 8 != old);
                        }
                    }
                    let clocks = history.clocks();
                    let mut done = [0, 0];
                    for (i, &issued) in ticks.iter().enumerate() {
                        let t = i as u64;
                        let owner = usize::from(!issued);
                        for (side, clock) in clocks.iter().enumerate() {
                            assert_eq!(clock.rank(t), Some(done[side]));
                            if let Some(next) = clock.select(done[side]) {
                                let peer = done[1 - side];
                                assert_eq!(peer >= next.peer_prefix, side == owner);
                                assert_eq!(next.tick == t, side == owner);
                                if side == owner {
                                    assert_eq!(next.peer_prefix, peer);
                                }
                            } else {
                                assert_ne!(side, owner);
                            }
                        }
                        done[owner] += 1;
                    }
                    for (clock, grants) in clocks.iter().zip(done) {
                        assert_eq!(clock.rank(15), Some(grants));
                        assert_eq!(clock.select(grants), None);
                        assert_eq!(clock.rank(16), None);
                    }
                }
            }
        }
    }

    #[test]
    fn publication_needs_a_hole_free_peer_prefix_from_this_run() {
        let mut history = History::new(1);
        for empty in history.clocks() {
            assert_eq!(empty.rank(0), Some(0));
            assert_eq!(empty.select(0), None);
        }
        history.push(3, Share::of(1, 1).unwrap()).unwrap(); // A B A
        let [a, b] = history.clocks();
        let mut published = [0, 0];
        let next = b.select(published[1]).unwrap();
        assert_eq!(next.tick, 1);
        let ready = |peer| peer >= next.peer_prefix;
        assert!(!ready(published[0]));
        // A discards the private result and restarts from its published prefix.
        let discarded = a.select(published[0]).unwrap();
        assert_eq!(discarded.tick, 0);
        let retried = a.select(published[0]).unwrap();
        assert_eq!(retried, discarded);
        assert_eq!(retried.peer_prefix, published[1]);
        published[0] += 1;
        assert_eq!(b.select(published[1]).unwrap(), next);
        assert!(ready(published[0]));

        // All three bad reports look like one completion. None covers tick 0.
        let hole = [false, true];
        let previous_run = [true, false];
        let mut withdrawn = previous_run;
        let count = |a: [bool; 2]| a.into_iter().filter(|&done| done).count() as u64;
        let saved = count(withdrawn);
        withdrawn[0] = false;
        for (report, actual) in [
            (count(hole), hole),
            (count(previous_run), [false; 2]),
            (saved, withdrawn),
        ] {
            assert!(ready(report));
            assert!(!actual[0]);
        }
    }

    #[test]
    fn the_final_tick_needs_no_full_width_expansion() {
        let third = u64::MAX / 3;
        for (share, a, b) in [
            (Share::ALL, u64::MAX, 0),
            (Share::NOTHING, 0, u64::MAX),
            (Share::of(1, 1).unwrap(), 1 << 63, (1 << 63) - 1),
            (Share::of(1, 2).unwrap(), third, 2 * third),
        ] {
            let mut history = History::new(1);
            history.push(u64::MAX, share).unwrap();
            assert!(history.push(1, share).is_err());
            for (clock, grants) in history.clocks().iter().zip([a, b]) {
                assert_eq!(clock.rank(u64::MAX), Some(grants));
                assert_eq!(clock.select(grants), None);
                if grants > 0 {
                    // For both mixed rates A gets the final tick, B the one before.
                    let penultimate = matches!(clock.owner, Owner::B) && a != 0;
                    let tick = u64::MAX - 1 - u64::from(penultimate);
                    let last = clock.select(grants - 1).unwrap();
                    assert_eq!(last.tick, tick);
                    assert_eq!(last.peer_prefix, tick - (grants - 1));
                }
            }
        }
    }
}
