use super::{
    A, B, COMMANDS, Command, MOD, Phase, Q, RAW, RECORD, STATES, Word, packed, packed_tick, tick,
    word,
};

#[path = "adaptive_diagnostic_replay.rs"]
mod replay;

const PARITIES: u8 = 0b1111;
const Y_ODD: u8 = 0b1100;
const Z_ODD: u8 = 0b1010;
const RECORD_LIMIT: usize = RECORD.len();
const RAW_LIMIT: usize = RAW.len() - 1;

#[derive(Clone, Copy)]
enum Quality {
    Record,
    Raw,
}

impl Quality {
    fn limit(self) -> usize {
        match self {
            Self::Record => RECORD_LIMIT,
            Self::Raw => RAW_LIMIT,
        }
    }
}

// Bit 2p+z represents the opening parities (p,z). Keep the lifted
// displacement for that opening, not just its current observation.
#[derive(Clone, Copy)]
struct Branch {
    possible: u8,
    shifted: u8,
    b: u8,
    at_q: bool,
}

const OPEN: Branch = Branch {
    possible: PARITIES,
    shifted: 0,
    b: 0,
    at_q: true,
};

impl Branch {
    fn returned(self, quality: Quality) -> bool {
        if !self.at_q || self.possible.count_ones() != 1 || self.possible & self.shifted != 0 {
            return false;
        }
        let odd_z = self.possible & Z_ODD != 0;
        match quality {
            Quality::Record => self.b.is_multiple_of(2) || !odd_z,
            Quality::Raw => self.b == 0 || (self.b.is_multiple_of(2) && !odd_z),
        }
    }

    fn step(mut self, command: Command) -> [Self; 2] {
        match command {
            A => {
                let toggles = if self.b.is_multiple_of(2) {
                    Y_ODD
                } else {
                    Y_ODD ^ Z_ODD
                };
                self.shifted ^= toggles;
                self.at_q = false;
            }
            B => {
                self.b = (self.b + 1) % MOD;
                self.at_q = true;
            }
        }
        [!self.shifted, self.shifted].map(|reply| Self {
            possible: self.possible & reply,
            ..self
        })
    }
}

fn wins(node: Branch, quality: Quality, left: usize) -> bool {
    node.returned(quality)
        || (left > 0
            && COMMANDS.into_iter().any(|command| {
                node.step(command)
                    .into_iter()
                    .all(|seen| seen.possible == 0 || wins(seen, quality, left - 1))
            }))
}

// Independent referee: an entry is (original, actual live word); keys are
// literal reported x values. The referee never computes a or b counts.
const AT_X: usize = STATES / MOD as usize;
type Live = [Option<(Word, Word)>; AT_X];

fn literal_returned(live: &Live, phase: Phase, quality: Quality) -> bool {
    let mut label = None;
    matches!(phase, Q)
        && live.iter().flatten().all(|&(opening, now)| {
            let first = packed(true, Q, opening);
            let agreed = *label.get_or_insert(first) == first;
            agreed
                && match quality {
                    Quality::Record => packed(true, Q, now) == first,
                    Quality::Raw => now == opening,
                }
        })
}

fn literal(live: &Live, phase: Phase, quality: Quality, left: usize) -> bool {
    literal_returned(live, phase, quality)
        || (left > 0
            && COMMANDS.into_iter().any(|command| {
                let mut replies = [[None; AT_X]; MOD as usize];
                let mut after = None;
                for (entry, pair) in live.iter().enumerate() {
                    if let Some((opening, state)) = *pair {
                        let Some((phase, reported, state)) = tick(true, phase, command, state)
                        else {
                            return false;
                        };
                        after = Some(phase);
                        replies[usize::from(reported)][entry] = Some((opening, state));
                    }
                }
                let Some(phase) = after else {
                    unreachable!("only nonempty reply sets recur")
                };
                replies.iter().all(|reply| {
                    reply.iter().all(Option::is_none) || literal(reply, phase, quality, left - 1)
                })
            }))
}

#[test]
fn clock_adaptive_diagnostic_minimax_matches_literal_policy_trees() {
    for quality in [Quality::Record, Quality::Raw] {
        for left in 0..=RAW.len() {
            let predicted = wins(OPEN, quality, left);
            assert_eq!(predicted, left >= quality.limit(), "budget {left}");
            for x in 0..usize::from(MOD) {
                let live = std::array::from_fn(|i| {
                    let opening = word(x + i * usize::from(MOD));
                    Some((opening, opening))
                });
                assert_eq!(
                    literal(&live, Q, quality, left),
                    predicted,
                    "x {x}; budget {left}"
                );
            }
        }
    }
}
