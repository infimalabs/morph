//! Generated private index and retry decisions, with no source reads while pricing.
extern crate std;

use morph::paid_read::{ReadChoice, ReadMenu, price_read};
use morph::partition::{Partition, RankSpan, SpanError};

const DEFER: usize = 0;
const LEFT: usize = 1;
const RIGHT: usize = 2;
const CUT: usize = 0;
const EXACT: usize = 1;
const LATE: usize = 2;
const MASS: u64 = 8; // four possible positions, each with timely and late cut delivery
const LOW: [Option<u64>; 2] = [Some(1), Some(6)];
const HIGH: [Option<u64>; 2] = [Some(3), Some(6)];
const TIE: [Option<u64>; 2] = [Some(4), Some(8)];
type Menu = ReadMenu<2, 4>;
type Loss = [u64; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Byte,
    Target,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Domain {
    unit: Unit,
    revision: u64,
    order: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct View {
    domain: Domain,
    // Current child ends in the six-unit parent, not in the logical tape.
    ends: [u64; 3],
}

fn view(unit: Unit) -> View {
    View {
        domain: Domain {
            unit,
            revision: 1,
            order: 1,
        },
        ends: [3, 3, 6],
    }
}

fn parent() -> Partition<'static> {
    Partition::from_ends(&[1, 1, 7, 8]).unwrap()
}

#[path = "choices.rs"]
mod choices;

fn narrow(possible: RankSpan, observed: core::ops::Range<u64>) -> Option<RankSpan> {
    let prior = possible.ranks();
    RankSpan::new(
        8,
        prior.start.max(observed.start)..prior.end.min(observed.end),
    )
}

// One unknown point in the old cell, NOT a request for all four units.
fn hint(saved: Domain, current: Domain) -> Option<RankSpan> {
    if saved != current {
        return None;
    }
    let old = Partition::from_ends(&[2, 6, 8])?;
    RankSpan::new(old.total(), old.range(1)?)
}

// Keep the entire residual span. Choosing an action alone proves nothing.
fn locate(view: View, possible: RankSpan) -> Result<(usize, RankSpan), SpanError> {
    let (frame, local) = possible.locate(parent())?;
    assert_eq!(frame, 2);
    let children = Partition::from_ends(&view.ends).unwrap();
    let (cell, offsets) = local.locate(children)?;
    assert_eq!(offsets.lift(children, cell), Some(local));
    assert_eq!(local.lift(parent(), frame), Some(possible));
    Ok((if cell == 0 { LEFT } else { RIGHT }, offsets))
}

// The cheap directory only distinguishes ranks below four. An exact index
// is always timely. A late cheap answer cannot be used at the deadline.
fn reply(channel: usize, rank: u64, late: bool) -> usize {
    match channel {
        CUT if late => LATE,
        CUT => usize::from(rank >= 4),
        EXACT => (rank - 2) as usize,
        _ => unreachable!(),
    }
}

struct Model {
    cut: [Loss; 3],
    exact: [Loss; 4],
}

impl Model {
    fn generate(view: View) -> Self {
        let mut model = Self {
            cut: [[0; 3]; 3],
            exact: [[0; 3]; 4],
        };
        for rank in hint(view.domain, view.domain).unwrap().ranks() {
            let left = rank < 1 + view.ends[0];
            let costs = if left { [8, 0, 40] } else { [8, 40, 0] };
            for late in [false, true] {
                let cut = &mut model.cut[reply(CUT, rank, late)];
                let exact = &mut model.exact[reply(EXACT, rank, late)];
                for i in 0..3 {
                    cut[i] += costs[i];
                    exact[i] += costs[i];
                }
            }
        }
        model
    }

    fn prepare(&self) -> Menu {
        Menu::prepare([&self.cut, &self.exact], MASS).unwrap()
    }

    fn direct(&self, fees: [Option<u64>; 2], budget: u64) -> Option<usize> {
        let channels: [&[Loss]; 2] = [&self.cut, &self.exact];
        channels
            .into_iter()
            .enumerate()
            .filter_map(|(i, rows)| {
                let fee = fees[i].filter(|&fee| fee <= budget)?;
                let q = price_read(rows, MASS, fee).unwrap();
                q.buy.then_some((q.informed + MASS * fee, i))
            })
            .min()
            .map(|(_, i)| i)
    }
}

struct Reader {
    view: View,
    possible: RankSpan,
    menu: Menu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    view: View,
    channel: usize,
    attempt: usize,
}

// One host session per replay. Never reset its sequence while replies can return.
#[derive(Default, Debug, PartialEq, Eq)]
struct Bill {
    attempts: usize,
    fees: u64,
}

impl Reader {
    fn new(saved: Domain, current: View) -> Option<Self> {
        let possible = hint(saved, current.domain)?;
        Some(Self {
            view: current,
            possible,
            menu: Model::generate(current).prepare(),
        })
    }

    // The host verifies the issuing request before using even a plausible row.
    fn decide(
        &self,
        current: View,
        fees: [Option<u64>; 2],
        budget: u64,
        bill: &mut Bill,
        ask: impl FnOnce(Request) -> Option<(Request, usize)>,
    ) -> Option<(usize, RankSpan)> {
        if current != self.view {
            return None;
        }
        let mut possible = self.possible;
        let action = match self.menu.select(fees, budget).unwrap() {
            ReadChoice::Stop(action) => action,
            ReadChoice::Buy { channel, fee, read } => read.act(|| {
                let request = Request {
                    view: current,
                    channel,
                    attempt: bill.attempts.checked_add(1)?,
                };
                bill.fees = bill.fees.checked_add(fee)?;
                bill.attempts = request.attempt;
                let (stamp, row) = ask(request)?;
                if stamp != request {
                    return None;
                }
                let observed = match (channel, row) {
                    (CUT, 0) => 0..4,
                    (CUT, 1) => 4..8,
                    (CUT, LATE) => 0..8,
                    (EXACT, 0..=3) => 2 + row as u64..3 + row as u64,
                    _ => return None,
                };
                possible = narrow(possible, observed)?;
                Some(row)
            })?,
        };
        if action != DEFER && locate(current, possible).ok()?.0 != action {
            return None;
        }
        Some((action, possible))
    }
}

fn channel(choice: ReadChoice<'_>) -> Option<usize> {
    match choice {
        ReadChoice::Stop(_) => None,
        ReadChoice::Buy { channel, .. } => Some(channel),
    }
}

#[test]
fn tape_fetches_the_proven_frame_not_a_guessed_byte() {
    let tape = *b"abcdefgh";
    let v = view(Unit::Byte);
    let reader = Reader::new(v.domain, v).unwrap();
    let (_, offsets) = reader.possible.locate(parent()).unwrap();
    assert_eq!(offsets.ranks(), 1..5);
    assert_eq!(offsets.exact(), None);
    assert_eq!(locate(v, reader.possible), Err(SpanError::Split { cut: 3 }));
    let mut bill = Bill::default();
    let mut direct = Bill::default();
    let fetch = |action, remaining: &mut usize| {
        let frame = match action {
            LEFT => 1..4,
            RIGHT => 4..7,
            _ => return None,
        };
        *remaining = remaining.checked_sub(frame.len())?;
        Some(&tape[frame])
    };
    let mut remaining = 24;
    let mut direct_remaining = remaining;
    for rank in 2..6 {
        for fees in [LOW, HIGH] {
            let (action, residual) = reader
                .decide(v, fees, 8, &mut bill, |request| {
                    Some((request, reply(request.channel, rank, false)))
                })
                .unwrap();
            let decoded = fetch(action, &mut remaining).unwrap();
            let (_, local) = locate(v, residual).unwrap();
            // Same index, fees and ceiling; the direct caller always buys precision.
            let fee = fees[EXACT].filter(|&f| f <= 8).unwrap();
            direct.attempts += 1;
            direct.fees += fee;
            let known = 2 + reply(EXACT, rank, false) as u64;
            let direct_action = if known < 4 { LEFT } else { RIGHT };
            assert_eq!(known, rank);
            assert_eq!(fetch(direct_action, &mut direct_remaining), Some(decoded));
            if fees == LOW {
                assert_eq!(local.exact(), None);
                assert_eq!(decoded, if rank < 4 { b"bcd" } else { b"efg" });
            } else {
                let exact = decoded[local.exact().unwrap() as usize];
                assert_eq!(exact, tape[rank as usize]);
            }
        }
    }
    assert_eq!((remaining, direct_remaining), (0, 0));
    assert_eq!(fetch(LEFT, &mut remaining), None);
    assert_eq!(direct.fees, 48);
    assert_eq!(
        bill,
        Bill {
            attempts: 8,
            fees: 28
        }
    );
    // With the original exact locus, skip the missing-address question entirely.
    let exact = parent().point((2, 3)).unwrap();
    let (frame, offset) = locate(v, exact).unwrap();
    let decoded = fetch(frame, &mut 3).unwrap();
    assert_eq!(decoded[offset.exact().unwrap() as usize], b'e');
    assert_eq!(parent().locate(8), None);
    assert_eq!(RankSpan::new(8, 8..8), None);
    std::println!(
        "tape: {bill:?} vs exact-only {direct:?}, 24 frame bytes; known rank: one frame, no index"
    );
}

#[test]
fn retry_uses_a_group_only_when_the_whole_residual_agrees() {
    let v = view(Unit::Target);
    let reader = Reader::new(v.domain, v).unwrap();
    let mut bill = Bill::default();
    let targets = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let retry = |view: View, action| match action {
        LEFT => &targets[1..1 + view.ends[0] as usize],
        RIGHT => &targets[1 + view.ends[0] as usize..7],
        _ => &targets[..0],
    };
    let ask = |request: Request| Some((request, reply(request.channel, 3, false)));
    let (action, r) = reader.decide(v, LOW, 8, &mut bill, ask).unwrap();
    assert_eq!(r.ranks(), 2..4);
    assert_eq!(retry(v, action), ["b", "c", "d"]);
    let moved = View {
        ends: [2, 2, 6],
        ..v
    };
    assert_eq!(reader.decide(moved, LOW, 8, &mut bill, ask), None);
    let revised = Reader::new(v.domain, moved).unwrap();
    let (action, residual) = revised.decide(moved, LOW, 1, &mut bill, ask).unwrap();
    assert_eq!(residual, r);
    assert_eq!(locate(moved, residual), Err(SpanError::Split { cut: 2 }));
    assert!(retry(moved, action).is_empty());
    let (action, exact) = revised.decide(moved, LOW, 8, &mut bill, ask).unwrap();
    assert_eq!(exact.exact(), Some(3));
    assert_eq!(retry(moved, action), ["d", "e", "f", "g"]);
    assert_eq!(
        bill,
        Bill {
            attempts: 3,
            fees: 8
        }
    );
    std::println!("retry: {bill:?}, two selected groups and one unresolved split");
}
