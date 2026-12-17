//! Reuse a common advance without forgetting what a later pickup can separate.
use std::num::NonZeroI64;

use morph::{partition::Partition, split::IntegerWeights};

const START: [i64; 3] = [4, 4, 6];
const LEDGER: [u64; 3] = [1, 2, 3];
const BILLS: u64 = LEDGER.len() as u64;

// Apply the same split at both joins: the left origin advances once; a contrast
// survives precisely where decoding a later signed pickup needs it.
fn fold(origin: i64, other: i64) -> Option<NonZeroI64> {
    NonZeroI64::new(other - origin)
}

fn unfold(origin: i64, contrast: Option<NonZeroI64>) -> i64 {
    origin + contrast.map_or(0, NonZeroI64::get)
}

#[derive(Clone, Copy)]
struct Beam {
    origin: i64,
    inner: Option<NonZeroI64>,
}

impl Beam {
    fn from_pair([origin, other]: [i64; 2]) -> Self {
        Self {
            origin,
            inner: fold(origin, other),
        }
    }

    fn words(self) -> u64 {
        1 + u64::from(self.inner.is_some())
    }
}

#[derive(Clone, Copy)]
enum State {
    Literal([i64; 3]),
    Child(Beam, i64),
    Root(Beam, Option<NonZeroI64>),
    Parity(bool),
}

impl State {
    fn exact(self) -> Option<[i64; 3]> {
        let (left, right) = match self {
            Self::Literal(values) => return Some(values),
            Self::Child(left, right) => (left, right),
            Self::Root(left, outer) => (left, unfold(left.origin, outer)),
            Self::Parity(_) => return None,
        };
        Some([left.origin, unfold(left.origin, left.inner), right])
    }

    // The right owner may have no coordinate, but keeps its ledger slot.
    fn layout(self) -> [u64; 2] {
        match self {
            Self::Literal(_) => [2, 1],
            Self::Child(left, _) => [left.words(), 1],
            Self::Root(left, outer) => [left.words(), u64::from(outer.is_some())],
            Self::Parity(_) => [1, 0],
        }
    }

    fn parity(self) -> [bool; 3] {
        match self {
            Self::Parity(odd) => [odd; 3],
            _ => self.exact().unwrap().map(is_odd),
        }
    }

    fn advance(&mut self, by: i64) -> u64 {
        match self {
            Self::Literal(values) => {
                for value in values {
                    *value += by;
                }
                3
            }
            Self::Child(left, right) => {
                left.origin += by;
                *right += by;
                2
            }
            Self::Root(left, _) => {
                left.origin += by;
                1
            }
            Self::Parity(odd) => {
                *odd ^= is_odd(by);
                1
            }
        }
    }
}

fn is_odd(value: i64) -> bool {
    value % 2 != 0
}

#[derive(Clone, Copy)]
enum Event {
    FoldChild,
    FoldRoot,
    Advance(i64),
    Parity,
    LeftTick(Option<i64>),
    Signed(Option<[i64; 3]>),
    Reset(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Receipt {
    Fold { joined: bool, rank: u64 },
    Advance,
    Parity([bool; 3]),
    LeftTick { rank: u64 },
    Signed([i64; 3]),
    Reset,
    Capacity { needed: u64 },
    Depth { needed: u64 },
    Unavailable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    Literal,
    StaticChain,
    Nested,
    ParityOnly,
}

#[derive(Debug, Default)]
struct Work {
    updates: u64,
    reads: u64,
    live: u64,
    peak: u64,
    residual: u64,
    depth: u64,
    refusals: u64,
}

// Morph apportions one grant, first across state and ledger, then across the
// branches. Admit only if each requested range fits its own assigned width.
fn split(grant: u64, demand: [u64; 2]) -> [u64; 2] {
    let mut cuts = IntegerWeights::of(&demand).unwrap().ends(grant);
    let ends = [cuts.next().unwrap(), cuts.next().unwrap()];
    let partition = Partition::from_ends(&ends).unwrap();
    std::array::from_fn(|i| {
        let range = partition.range(i).unwrap();
        range.end - range.start
    })
}

fn admit(grant: u64, [left, right]: [u64; 2]) -> Result<u64, Receipt> {
    let needed = left + right + BILLS;
    let [model, bills] = split(grant.min(needed), [left + right, BILLS]);
    let [a, b] = split(model, [left, right]);
    if a < left || b < right || bills < BILLS {
        Err(Receipt::Capacity { needed })
    } else {
        Ok(needed)
    }
}

struct Reader {
    state: State,
    left_known: bool,
    bills: [u64; 3],
    rule: Rule,
    grant: u64,
    depth_cap: u64,
    work: Work,
}

impl Reader {
    fn new(rule: Rule, grant: u64, depth_cap: u64) -> Result<Self, Receipt> {
        let state = State::Literal(START);
        let peak = admit(grant, state.layout())?;
        Ok(Self {
            state,
            left_known: true,
            bills: LEDGER,
            rule,
            grant,
            depth_cap: if rule == Rule::StaticChain {
                depth_cap.min(1)
            } else {
                depth_cap
            },
            work: Work {
                live: peak,
                peak,
                ..Work::default()
            },
        })
    }

    fn install(&mut self, next: State) -> Result<(), Receipt> {
        let old = self.state.layout();
        let new = next.layout();
        let live = BILLS + new.iter().sum::<u64>();
        if old != new || std::mem::discriminant(&self.state) != std::mem::discriminant(&next) {
            // Charge coexistence until the replacement is installed. The three
            // outstanding bills never move or get copied by a fold.
            let peak = admit(self.grant, [old[0] + new[0], old[1] + new[1]])?;
            self.work.peak = self.work.peak.max(peak);
        }
        self.work.live = self.work.live.max(live);
        let residual = match next {
            State::Child(left, _) => u64::from(left.inner.is_some()),
            State::Root(left, outer) => {
                u64::from(left.inner.is_some()) + u64::from(outer.is_some())
            }
            _ => 0,
        };
        self.work.residual = self.work.residual.max(residual);
        self.state = next;
        Ok(())
    }

    fn read_exact(&mut self, offered: Option<[i64; 3]>) -> Result<[i64; 3], Receipt> {
        if self.left_known
            && let Some(values) = self.state.exact()
        {
            return Ok(values);
        }
        let measured = offered.ok_or(Receipt::Unavailable)?;
        self.install(State::Literal(measured))?;
        self.left_known = true;
        self.work.reads += 3;
        Ok(measured)
    }

    fn fold(&mut self, root: bool) -> Result<Receipt, Receipt> {
        if !self.left_known {
            return Err(Receipt::Unavailable);
        }
        let [a, b, c] = self.state.exact().ok_or(Receipt::Unavailable)?;
        let left = Beam::from_pair([a, b]);
        let outer = fold(left.origin, c);
        let (joined, rank) = if root {
            (
                left.inner.is_none() && outer.is_none(),
                left.words() + u64::from(outer.is_some()),
            )
        } else {
            (left.inner.is_none(), left.words())
        };
        if self.rule == Rule::Nested {
            self.install(if root {
                State::Root(left, outer)
            } else {
                State::Child(left, c)
            })?;
        } else if self.rule == Rule::ParityOnly && root && self.state.parity() == [is_odd(a); 3] {
            self.install(State::Parity(is_odd(a)))?;
        }
        Ok(Receipt::Fold { joined, rank })
    }

    fn left_tick(&mut self, tick: Option<i64>) -> Result<Receipt, Receipt> {
        let Some(by) = tick else {
            self.left_known = false;
            return Err(Receipt::Unavailable);
        };
        if !self.left_known {
            return Err(Receipt::Unavailable);
        }
        let [a, mut b, c] = self.state.exact().ok_or(Receipt::Unavailable)?;
        b += by;
        let left = Beam::from_pair([a, b]);
        let outer = fold(left.origin, c);
        // The child's new contrast changes the needed path, and the
        // parent derives rank from that receipt, not the tape clock.
        let depth = 1 + u64::from(left.inner.is_some());
        if depth > self.depth_cap {
            return Err(Receipt::Depth { needed: depth });
        }
        self.install(match self.state {
            State::Literal(_) => State::Literal([a, b, c]),
            State::Child(_, _) => State::Child(left, c),
            State::Root(_, _) => State::Root(left, outer),
            State::Parity(_) => unreachable!("exact state checked above"),
        })?;
        self.work.depth = self.work.depth.max(depth);
        self.work.updates += u64::from(by != 0);
        self.bills[1] += 1;
        Ok(Receipt::LeftTick {
            rank: left.words() + u64::from(outer.is_some()),
        })
    }

    fn reset(&mut self, value: i64) {
        // Many-to-one: this is the first legal permanent root join.
        let writes = self.state.layout().iter().sum::<u64>();
        match &mut self.state {
            State::Literal(values) => *values = [value; 3],
            State::Child(left, right) => {
                left.origin = value;
                *right = value;
                left.inner = None;
            }
            State::Root(left, outer) => {
                left.origin = value;
                left.inner = None;
                *outer = None;
            }
            State::Parity(odd) => *odd = is_odd(value),
        }
        // Reset clears contrasts in place; it doesn't allocate a staging copy.
        self.work.updates += writes;
        self.left_known = true;
    }

    fn try_step(&mut self, event: Event) -> Result<Receipt, Receipt> {
        Ok(match event {
            Event::FoldChild | Event::FoldRoot => {
                return self.fold(matches!(event, Event::FoldRoot));
            }
            Event::Advance(by) => {
                self.work.updates += self.state.advance(by);
                self.bills.iter_mut().for_each(|bill| *bill += 1);
                Receipt::Advance
            }
            Event::Parity if self.left_known => Receipt::Parity(self.state.parity()),
            Event::Parity => return Err(Receipt::Unavailable),
            Event::Signed(port) => Receipt::Signed(self.read_exact(port)?),
            Event::LeftTick(tick) => return self.left_tick(tick),
            Event::Reset(value) => {
                self.reset(value);
                Receipt::Reset
            }
        })
    }

    fn step(&mut self, event: Event) -> Receipt {
        self.try_step(event).unwrap_or_else(|refusal| {
            self.work.refusals += 1;
            refusal
        })
    }
}

const PREFIX: [Event; 4] = [
    Event::FoldChild,
    Event::FoldRoot,
    Event::Advance(3),
    Event::Parity,
];
const TAIL: [Event; 5] = [
    Event::Signed(None),
    Event::Reset(7),
    Event::FoldRoot,
    Event::Advance(1),
    Event::Signed(None),
];

fn replay(
    rule: Rule,
    grant: u64,
    depth: u64,
    delivered: Option<i64>,
) -> Result<(Reader, Vec<Receipt>), Receipt> {
    let mut reader = Reader::new(rule, grant, depth)?;
    let receipts = PREFIX
        .into_iter()
        .chain([Event::LeftTick(delivered)])
        .chain(TAIL)
        .map(|event| reader.step(event))
        .collect();
    Ok((reader, receipts))
}

pub(super) fn run() {
    println!(
        "One root grant; three balances and separate incurred bills. Peak includes the handoff."
    );
    for (rule, grant, depth, delivered) in [
        (Rule::Literal, 8, 2, Some(1)),
        (Rule::Nested, 8, 2, Some(1)),
        (Rule::Nested, 8, 2, Some(0)),
        (Rule::Nested, 8, 2, None),
        (Rule::StaticChain, 8, 2, Some(1)),
        (Rule::Nested, 7, 2, Some(1)),
        (Rule::Nested, 0, 2, Some(1)),
    ] {
        print!("{rule:?} grant={grant} delivered={delivered:?}: ");
        match replay(rule, grant, depth, delivered) {
            Ok((reader, receipts)) => {
                println!("{receipts:?}; bills={:?}; {:?}", reader.bills, reader.work);
            }
            Err(refusal) => println!("{refusal:?} before replay"),
        }
    }
    let mut reader = Reader::new(Rule::ParityOnly, 8, 2).unwrap();
    for event in PREFIX {
        reader.step(event);
    }
    let no_read = reader.step(Event::Signed(None));
    let paid = reader.step(Event::Signed(Some([7, 7, 9])));
    println!(
        "Parity-only: {no_read:?} without a separating port; with it {paid:?}; {:?}",
        reader.work
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compared_paths_agree_only_until_the_inner_clock_is_delivered() {
        let mut prefix: Option<Vec<Receipt>> = None;
        for tick in [Some(1), Some(0), None] {
            let (literal, expected) = replay(Rule::Literal, 8, 2, tick).unwrap();
            let (nested, got) = replay(Rule::Nested, 8, 2, tick).unwrap();
            assert_eq!(got, expected);
            assert_eq!(nested.bills, literal.bills);
            assert!(nested.work.updates < literal.work.updates);
            assert_eq!(nested.work.reads, 0);
            assert_eq!(
                got[0],
                Receipt::Fold {
                    joined: true,
                    rank: 1
                }
            );
            assert_eq!(
                got[1],
                Receipt::Fold {
                    joined: false,
                    rank: 2
                }
            );
            assert_eq!(got[3], Receipt::Parity([true; 3]));
            assert_eq!(
                got[4],
                match tick {
                    Some(tick) => Receipt::LeftTick {
                        rank: 2 + u64::from(tick != 0)
                    },
                    None => Receipt::Unavailable,
                }
            );
            assert_eq!(
                got[5],
                match tick {
                    Some(tick) => Receipt::Signed([7, 7 + tick, 9]),
                    None => Receipt::Unavailable,
                }
            );
            assert_eq!(
                got[7],
                Receipt::Fold {
                    joined: true,
                    rank: 1
                }
            );
            assert_eq!(got[9], Receipt::Signed([8; 3]));
            assert_eq!(
                nested.work.depth,
                match tick {
                    Some(1) => 2,
                    Some(_) => 1,
                    None => 0,
                }
            );
            assert_eq!(nested.work.residual, if tick == Some(1) { 2 } else { 1 });
            if let Some(earlier) = &prefix {
                assert_eq!(got[..PREFIX.len()], earlier[..PREFIX.len()]);
            } else {
                prefix = Some(got);
            }
        }
    }

    #[test]
    fn grant_and_depth_change_admission_not_the_needed_rank() {
        let (wide, got) = replay(Rule::Nested, 8, 2, Some(1)).unwrap();
        let (tight, refused) = replay(Rule::Nested, 7, 2, Some(1)).unwrap();
        assert_eq!(refused[0], Receipt::Capacity { needed: 8 });
        assert_eq!(refused[4], got[4]);
        assert_eq!(refused[5], got[5]);
        assert_eq!(wide.work.peak, 8);
        assert!(tight.work.peak < wide.work.peak);
        for (rule, depth) in [(Rule::StaticChain, 2), (Rule::Nested, 1)] {
            let (reader, capped) = replay(rule, 8, depth, Some(1)).unwrap();
            assert_eq!(capped[4], Receipt::Depth { needed: 2 });
            assert_eq!(capped[5], Receipt::Signed([7, 7, 9]));
            assert_eq!(reader.bills, [3, 4, 5]);
        }
        assert!(matches!(
            replay(Rule::Nested, 0, 2, Some(1)),
            Err(Receipt::Capacity { needed: 6 })
        ));
    }

    #[test]
    fn parity_agreement_cannot_supply_a_signed_pickup() {
        let mut reader = Reader::new(Rule::ParityOnly, 8, 2).unwrap();
        for event in PREFIX {
            reader.step(event);
        }
        assert_eq!(reader.step(Event::Signed(None)), Receipt::Unavailable);
        assert_eq!(reader.work.reads, 0);
        assert_eq!(
            reader.step(Event::Signed(Some([7, 7, 9]))),
            Receipt::Signed([7, 7, 9])
        );
        assert_eq!(reader.work.reads, 3);
        assert_eq!(reader.bills, [2, 3, 4]);
        let mut same_port = Reader::new(Rule::Literal, 8, 2).unwrap();
        same_port.state = State::Literal([4; 3]);
        same_port.step(Event::Advance(3));
        assert_eq!(same_port.step(Event::Parity), Receipt::Parity([true; 3]));
        assert_eq!(same_port.step(Event::Signed(None)), Receipt::Signed([7; 3]));
    }
}
