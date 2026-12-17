//! Compare two declared explanations of the same log, not all possible causes.
use super::{LUCAS, MAX_ORDER, Realign, Report, next_word};

const PLASTIC: &[i64] = &[-1, -1, 0, 1];
const PREFIX: [i64; 7] = [1, 0, 1, 1, 2, 3, 5];

struct Fork {
    tick: usize,
    disputed: [i64; 2],
    following: [i64; 2],
}

impl Fork {
    // Same marked prehistory. Under a log error the latent recurrence sees
    // the correct word, not its mistranscription. The switched law sees its own word.
    fn new(tick: usize, prior: [i64; 3]) -> Option<Self> {
        let pair = |law| {
            let at = next_word(law, &prior)?;
            Some((at, next_word(law, &[prior[1], prior[2], at])?))
        };
        let (g, gg) = pair(LUCAS)?;
        let (p, pp) = pair(PLASTIC)?;
        Some(Self {
            tick,
            disputed: [g, p],
            following: [gg, pp],
        })
    }

    fn decide(&self, read: Read) -> Verdict {
        let (expected, value) = match read {
            Read::Retained {
                tick,
                value: Some(v),
            } if tick == self.tick => (self.disputed, v),
            Read::Next(v) => (self.following, v),
            // Resetting state acquires nothing. An echo is not a second measurement.
            _ => return Verdict::Open,
        };
        match expected.map(|v| v == value) {
            [true, false] => Verdict::LogError,
            [false, true] => Verdict::Switch,
            [true, true] => Verdict::Open,
            [false, false] => Verdict::Neither,
        }
    }
}

#[derive(Clone, Copy)]
enum Read {
    Reset,
    Echo,
    // This receipt is authorized, independently retained and delivered before
    // the following ordinary tick. None means the requested value is missing.
    Retained { tick: usize, value: Option<i64> },
    Next(i64),
}

impl Read {
    fn cost(self) -> (usize, usize) {
        (
            usize::from(matches!(self, Self::Next(_))),
            usize::from(matches!(self, Self::Retained { .. })),
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Open,
    LogError,
    Switch,
    Neither,
}

pub(super) fn replay() {
    let tick = PREFIX.len();
    let fork = Fork::new(tick, *PREFIX.last_chunk().unwrap()).unwrap();
    let mut tracker = Realign::new(MAX_ORDER);
    for w in PREFIX {
        tracker.push(w);
    }
    let sealed = tracker.push(5);
    assert_eq!(sealed, Report::Break { forecast: 8 });
    println!(
        "\nTick {tick}, observed 5: {sealed}. Both histories give the same log; attribution Open."
    );
    println!(
        "Only two hypotheses: a single bad log word with Fibonacci continuing, or a fixed switch to plastic on the prior history. No live acquisition."
    );
    println!("policy; later ordinary words; independent requests; attribution");
    for (label, read) in [
        ("immediate reset", Read::Reset),
        ("echo of logged 5", Read::Echo),
        (
            "retained slot missing",
            Read::Retained { tick, value: None },
        ),
        (
            "retained slot = 8",
            Read::Retained {
                tick,
                value: Some(8),
            },
        ),
        (
            "retained slot = 5",
            Read::Retained {
                tick,
                value: Some(5),
            },
        ),
        ("wait: next = 13", Read::Next(13)),
        ("wait: next = 8", Read::Next(8)),
    ] {
        let (words, acquisitions) = read.cost();
        println!("{label}; {words}; {acquisitions}; {:?}", fork.decide(read));
    }
    let zero = Fork::new(tick, [0; 3]).unwrap();
    println!(
        "All-zero prehistory: retained 0 -> {:?}; next 0 -> {:?}. Neither law leaves zero.",
        zero.decide(Read::Retained {
            tick,
            value: Some(0)
        }),
        zero.decide(Read::Next(0))
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_break_allows_two_different_next_words() {
        let tick = PREFIX.len();
        let fork = Fork::new(tick, *PREFIX.last_chunk().unwrap()).unwrap();
        for (retained, next, cause) in [(8, 13, Verdict::LogError), (5, 8, Verdict::Switch)] {
            let mut tracker = Realign::new(MAX_ORDER);
            for word in PREFIX {
                tracker.push(word);
            }
            let first = tracker.push(5);
            let receipt = Read::Retained {
                tick,
                value: Some(retained),
            };
            assert_eq!(fork.decide(receipt), cause);
            assert_eq!(receipt.cost(), (0, 1));
            let ordinary = Read::Next(next);
            assert_eq!(fork.decide(ordinary), cause);
            assert_eq!(ordinary.cost(), (1, 0));
            assert!(matches!(tracker.push(next), Report::Abstain(_)));
            assert_eq!(first, Report::Break { forecast: 8 });
        }
        assert_eq!(Read::Reset.cost(), (0, 0));
        for read in [
            Read::Reset,
            Read::Echo,
            Read::Retained { tick, value: None },
            Read::Retained {
                tick: tick - 1,
                value: Some(8),
            },
        ] {
            assert_eq!(fork.decide(read), Verdict::Open);
        }
        assert_eq!(
            fork.decide(Read::Retained {
                tick,
                value: Some(7)
            }),
            Verdict::Neither
        );
        assert_eq!(fork.decide(Read::Next(7)), Verdict::Neither);
    }

    #[test]
    fn a_shared_zero_mode_cannot_identify_a_switch() {
        let fork = Fork::new(7, [0; 3]).unwrap();
        assert_eq!(fork.decide(Read::Next(0)), Verdict::Open);
        assert_eq!(
            fork.decide(Read::Retained {
                tick: 7,
                value: Some(0)
            }),
            Verdict::Open
        );
    }
}
