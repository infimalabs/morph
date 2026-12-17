//! Exact transport versus live forecast obligations. Laws and actuation marks
//! are supplied; the replay never fits a recurrence or infers a hidden read.
use morph::{
    experimental::polynomial::{Block, CoprimeSplit, Error},
    polynomial::{Scaled, div_rem},
};

const LAW: [i128; 10] = [-1, -3, -2, 2, 3, -1, -4, -2, 1, 1];
const SOURCE: [i128; 2] = [1, 1];
const RECEIVER: [i128; 5] = [1, 0, -1, 0, 1];
const BIRTH: usize = 2;
const PARTIAL: usize = 4;
const REJOIN: usize = 6;
const TICKS: usize = 12;
const HORIZONS: [usize; 2] = [1, 3];

fn constant(p: &[i128]) -> i128 {
    p.first().copied().unwrap_or(0)
}

fn shift(state: &[i128], law: &[i128]) -> Result<Vec<i128>, Error> {
    let shifted: Vec<_> = std::iter::once(0).chain(state.iter().copied()).collect();
    Ok(div_rem(&shifted, law)?.1)
}

struct Plant {
    split: CoprimeSplit,
    source: usize,
    receiver: usize,
}

impl Plant {
    fn locate() -> Self {
        let split = CoprimeSplit::new(&LAW).unwrap();
        let find = |p: &[i128]| split.blocks().iter().position(|b| b.power() == p).unwrap();
        let source = find(&SOURCE);
        let receiver = find(&RECEIVER);
        Self {
            split,
            source,
            receiver,
        }
    }

    fn source(&self) -> &Block {
        &self.split.blocks()[self.source]
    }
    fn receiver(&self) -> &Block {
        &self.split.blocks()[self.receiver]
    }

    fn step(&self, s: &[i128], coupled: bool) -> Result<Vec<i128>, Error> {
        let mut next = shift(s, self.split.law())?;
        if coupled {
            // Multiply x, then add the source's raw residue times the
            // receiver cofactor. The added term vanishes at every other block.
            let src = constant(&div_rem(s, self.source().power())?.1);
            let lift = self.receiver().cofactor();
            next.resize(next.len().max(lift.len()), 0);
            for (c, &h) in next.iter_mut().zip(lift) {
                let term = h.checked_mul(src).ok_or(Error::ArithmeticLimit)?;
                *c = c.checked_add(term).ok_or(Error::ArithmeticLimit)?;
            }
        }
        Ok(next)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Obligation {
    issue: usize,
    target: usize,
    // Native constant-port units, not a block coordinate or a rescaled deadline.
    value: i128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Exact,
    Miss,
    Refused { source_mark: i128 },
}

#[derive(Default, Debug)]
struct Bill {
    paid_words: usize,
    step_calls: usize,
    transport_calls: usize,
    port_checks: usize,
    actuation_calls: usize,
    live_model_and_obligations: usize,
    live_obligations: usize,
}

// A partial sensor reports one source residue, not the joint constant port.
#[derive(Clone, Copy)]
enum Receipt<'a> {
    Full(&'a [i128]),
    Source(i128),
}

#[derive(Default)]
struct Reader {
    pending: Vec<Obligation>,
    next_parts: Option<Vec<Scaled>>,
    history: Vec<(Obligation, Outcome)>,
    bill: Bill,
}

impl Reader {
    fn settle<'a>(&mut self, t: usize, receipt: Receipt<'a>) -> Option<&'a [i128]> {
        self.bill.paid_words += match receipt {
            Receipt::Full(_) => LAW.len() - 1,
            Receipt::Source(_) => 1,
        };
        self.pending.retain(|&p| {
            if p.target != t {
                return true;
            }
            self.bill.port_checks += 1;
            let outcome = match receipt {
                Receipt::Full(s) if constant(s) == p.value => Outcome::Exact,
                Receipt::Full(_) => Outcome::Miss,
                Receipt::Source(source_mark) => Outcome::Refused { source_mark },
            };
            self.history.push((p, outcome));
            false
        });
        match receipt {
            Receipt::Full(s) => Some(s),
            Receipt::Source(_) => None,
        }
    }

    fn carry(&mut self, plant: &Plant, s: &[i128]) -> Result<Vec<Scaled>, Error> {
        self.bill.transport_calls += 1;
        plant.split.coordinates(s)
    }

    fn lift(&mut self, plant: &Plant, parts: &[Scaled]) -> Result<Vec<i128>, Error> {
        self.bill.transport_calls += 1;
        let value = plant.split.recompose(parts)?;
        assert_eq!(value.scale, 1, "the planted tape remains integral");
        let mut p = value.numerator;
        p.resize(LAW.len() - 1, 0);
        Ok(p)
    }

    fn issue(
        &mut self,
        plant: &Plant,
        t: usize,
        s: &[i128],
        split: bool,
        coupled: bool,
    ) -> Result<(), Error> {
        let last_hop = HORIZONS
            .into_iter()
            .rev()
            .find(|&hop| t + hop < TICKS)
            .unwrap_or(0);
        if last_hop == 0 {
            return Ok(());
        }
        let retained_words;
        if split {
            let mut parts = self.carry(plant, s)?;
            // Transport the live signed state before using the independent updates.
            self.bill.port_checks += 1;
            assert_eq!(self.lift(plant, &parts)?, s);
            for hop in 1..=last_hop {
                for (part, block) in parts.iter_mut().zip(plant.split.blocks()) {
                    part.numerator = shift(&part.numerator, block.power())?;
                    self.bill.step_calls += 1;
                }
                if hop == 1 {
                    self.next_parts = Some(parts.clone());
                }
                if HORIZONS.contains(&hop) {
                    let lifted = self.lift(plant, &parts)?;
                    self.pending.push(Obligation {
                        issue: t,
                        target: t + hop,
                        value: constant(&lifted),
                    });
                }
            }
            retained_words = self
                .next_parts
                .as_ref()
                .unwrap()
                .iter()
                .map(|q| q.numerator.len() + 1)
                .sum();
        } else {
            retained_words = s.len();
            let mut p = plant.step(s, coupled)?;
            for hop in 1..=last_hop {
                if hop > 1 {
                    p = plant.step(&p, coupled)?;
                }
                self.bill.step_calls += 1;
                self.bill.actuation_calls += usize::from(coupled);
                if HORIZONS.contains(&hop) {
                    self.pending.push(Obligation {
                        issue: t,
                        target: t + hop,
                        value: constant(&p),
                    });
                }
            }
        }
        let pending_words = 3 * self.pending.len();
        self.bill.live_obligations = self.bill.live_obligations.max(pending_words);
        self.bill.live_model_and_obligations = self
            .bill
            .live_model_and_obligations
            .max(retained_words + pending_words);
        Ok(())
    }
}

fn replay(plant: &Plant, seed: [i128; 9]) -> Result<[Reader; 2], Error> {
    let mut state = seed.to_vec();
    let [mut joint, mut transport] = [Reader::default(), Reader::default()];
    for t in 0..TICKS {
        let prior_parts = transport.next_parts.take();
        if t == PARTIAL {
            let mark = constant(&div_rem(&state, &SOURCE)?.1);
            let mut alternative = state.clone();
            for (slot, a) in alternative.iter_mut().zip(SOURCE) {
                *slot += a;
            }
            assert_eq!(mark, constant(&div_rem(&alternative, &SOURCE)?.1));
            assert_ne!(constant(&state), constant(&alternative));
            assert!(joint.settle(t, Receipt::Source(mark)).is_none());
            assert!(transport.settle(t, Receipt::Source(mark)).is_none());
        } else {
            let visible = joint.settle(t, Receipt::Full(&state)).unwrap();
            let visible_again = transport.settle(t, Receipt::Full(&state)).unwrap();
            if let Some(parts) = prior_parts {
                let independent = transport.lift(plant, &parts)?;
                transport.bill.port_checks += 1;
                assert_eq!(independent == visible, t != REJOIN);
            }
            joint.issue(plant, t, visible, false, t >= REJOIN)?;
            if t == REJOIN {
                // Carry the new signed receipt through the same split map,
                // then install the coupled law on the reconstructed state.
                let parts = transport.carry(plant, visible_again)?;
                let reconstructed = transport.lift(plant, &parts)?;
                transport.bill.port_checks += 1;
                assert_eq!(reconstructed, visible);
                transport.issue(plant, t, &reconstructed, false, true)?;
            } else {
                transport.issue(
                    plant,
                    t,
                    visible_again,
                    (BIRTH..REJOIN).contains(&t),
                    t >= REJOIN,
                )?;
            }
        }
        assert_eq!(joint.pending, transport.pending);
        if t + 1 < TICKS {
            state = plant.step(&state, t + 1 >= REJOIN)?;
            state.resize(LAW.len() - 1, 0);
        }
    }
    assert!(joint.pending.is_empty() && transport.pending.is_empty());
    Ok([joint, transport])
}

#[test]
fn rank_nine_rejoin_settles_original_targets_without_inventing_a_complement() {
    let plant = Plant::locate();
    let (f2, tail) = div_rem(&LAW, &RECEIVER).unwrap();
    assert!(tail.is_empty());
    assert_eq!(
        div_rem(&f2, &[1, 1, 1]).unwrap(),
        (vec![-1, -2, 0, 1], vec![])
    );
    assert_eq!(plant.split.blocks().len(), 4);
    for seed in [
        [1, -2, 3, -5, 8, -13, 0, 2, -1],
        [0, 1, -1, 4, 0, -1, 2, 6, -7],
    ] {
        let [joint, transport] = replay(&plant, seed).unwrap();
        assert_eq!(transport.history, joint.history);
        let trace = &transport.history;
        assert!(
            trace
                .iter()
                .any(|(p, out)| p.issue < BIRTH && p.target > BIRTH && *out == Outcome::Exact)
        );
        assert!(
            trace
                .iter()
                .all(|(p, out)| matches!(out, Outcome::Refused { .. }) == (p.target == PARTIAL))
        );
        assert!(
            trace
                .iter()
                .any(|(p, out)| p.target == PARTIAL && matches!(out, Outcome::Refused { .. }))
        );
        assert!(
            trace
                .iter()
                .any(|(p, out)| p.issue < REJOIN && p.target > REJOIN && *out == Outcome::Miss)
        );
        assert!(
            trace.iter().any(|(p, out)| p.issue == REJOIN
                && p.target == REJOIN + 1
                && *out == Outcome::Exact)
        );
        assert_eq!(joint.bill.paid_words, transport.bill.paid_words);
        for (name, arm) in [("never split", joint), ("split/rejoin", transport)] {
            assert_eq!(arm.bill.paid_words, 100);
            assert!(arm.bill.live_model_and_obligations <= 32);
            assert!(
                arm.bill.step_calls
                    + arm.bill.transport_calls
                    + arm.bill.actuation_calls
                    + arm.bill.port_checks
                    <= 128
            );
            println!(
                "{seed:?} {name}: {:?}; settlements {:?}",
                arm.bill, arm.history
            );
        }
    }
}

#[test]
fn rank_nine_rejoin_keeps_the_split_map_when_the_update_couples_blocks() {
    let plant = Plant::locate();
    // This state looks exactly like zero in the receiver, but not in the source.
    let input = plant.receiver().power();
    let zero = plant.split.coordinates(&[]).unwrap();
    let marked = plant.split.coordinates(input).unwrap();
    assert_eq!(zero[plant.receiver], marked[plant.receiver]);
    assert_ne!(zero[plant.source], marked[plant.source]);
    let free = plant.step(input, false).unwrap();
    let coupled = plant.step(input, true).unwrap();
    let a = plant.split.coordinates(&free).unwrap();
    let b = plant.split.coordinates(&coupled).unwrap();
    for (i, (a, b)) in a.iter().zip(&b).enumerate() {
        assert_eq!(a == b, i != plant.receiver);
    }
    let reconstructed = plant.split.recompose(&b).unwrap();
    assert_eq!(reconstructed.scale, 1);
    assert_eq!(reconstructed.numerator, coupled);
}
