//! One public preview bit and an irrevocable K4 service prefix.
use super::{Owners, booked, issue, live_records, notices};
use std::collections::BTreeMap;

const N: usize = 4;
const SUPPLY: usize = N - 1;
const STAMP: u8 = 7;
const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const D: usize = 3;

#[derive(Clone, Copy)]
enum Encoding {
    Groups,
    Recoded,
    Native,
}

#[derive(Clone, Copy)]
struct Schedule {
    encoding: Encoding,
    // Rows indexed by the delivered bit, then by the early issue slot.
    prefix: [[usize; 2]; 2],
    preview_after: usize,
    early: usize,
    late: usize,
}

const FIRST: Schedule = Schedule {
    encoding: Encoding::Groups,
    prefix: [[C, D], [A, B]],
    preview_after: 0,
    early: 2,
    late: 1,
};
const BETWEEN: Schedule = Schedule {
    encoding: Encoding::Recoded,
    prefix: [[D, C], [D, A]],
    preview_after: 1,
    ..FIRST
};
const AFTER: Schedule = Schedule {
    encoding: Encoding::Groups,
    prefix: [[D, C]; 2],
    preview_after: 2,
    ..BETWEEN
};
const NATIVE: Schedule = Schedule {
    encoding: Encoding::Native,
    prefix: [[A, B], [B, C]],
    ..FIRST
};
const NATIVE_BETWEEN: Schedule = Schedule {
    prefix: [[B, A], [B, C]],
    preview_after: 1,
    ..NATIVE
};
const DEFER: Schedule = Schedule {
    early: 1,
    late: 2,
    ..NATIVE
};
const DEFER_BETWEEN: Schedule = Schedule {
    prefix: [[B, C]; 2],
    preview_after: 1,
    ..DEFER
};

#[derive(Clone, Copy)]
struct Notice {
    members: Owners,
    stamp: u8,
}

impl Notice {
    fn contains(self, owner: usize) -> bool {
        self.members & (1 << owner) != 0
    }

    fn recoded_omission(self) -> usize {
        match (self.contains(A), self.contains(B), self.contains(C)) {
            (true, true, _) | (true, false, false) => A, // AB, AD
            (false, true, _) => B,                       // BC, BD
            _ => C,                                      // AC, CD
        }
    }

    fn preview(self, encoding: Encoding, coin: bool) -> bool {
        match encoding {
            Encoding::Groups => {
                (0..N)
                    .filter(|&i| self.contains(i))
                    .nth(usize::from(coin))
                    .unwrap()
                    >= C
            }
            Encoding::Recoded => self.recoded_omission() == C,
            Encoding::Native => self.contains(A),
        }
    }
}

#[derive(Clone, Copy)]
enum Tail {
    Private,
    Fixed,
    VisibleCoin,
    NoticeOrder,
}

// The stamp, bit timing, and order are observable and fixed independently
// of the private notice, except for the bit and the authorized choices.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Trace {
    bit: bool,
    order: [usize; SUPPLY],
    coin: Option<bool>,
}

#[derive(Clone, Copy)]
struct Restart {
    stamp: u8,
    stock: [super::Owner; N],
    trace: Trace,
}

fn install(schedule: Schedule, bit: bool) -> Restart {
    let mut stock = booked::<N>(0, true);
    let mut order = [N; SUPPLY];
    for (slot, entry) in order[..schedule.early].iter_mut().enumerate() {
        let owner = if slot < schedule.preview_after {
            assert_eq!(schedule.prefix[0][slot], schedule.prefix[1][slot]);
            schedule.prefix[0][slot]
        } else {
            schedule.prefix[usize::from(bit)][slot]
        };
        issue(&mut stock, owner, true);
        *entry = owner;
    }
    Restart {
        stamp: STAMP,
        stock,
        trace: Trace {
            bit,
            order,
            coin: None,
        },
    }
}

fn resume(
    mut saved: Restart,
    schedule: Schedule,
    notice: Notice,
    coin: bool,
    tail: Tail,
) -> Option<Trace> {
    if saved.stamp != notice.stamp || schedule.late < SUPPLY - schedule.early {
        return None;
    }
    let occupied = live_records(&saved.stock);
    let mut legal = (0..N).filter(|&i| notice.contains(i) && occupied & (1 << i) == 0);
    let omit = match schedule.encoding {
        Encoding::Recoded => legal.find(|&i| i == notice.recoded_omission())?,
        Encoding::Native if saved.trace.bit && occupied & 1 == 0 => A,
        _ => {
            let first = legal.next()?;
            if coin && !matches!(tail, Tail::Fixed) {
                legal.next().unwrap_or(first)
            } else {
                first
            }
        }
    };
    let remaining = &mut saved.trace.order[schedule.early..];
    for (slot, owner) in (0..N)
        .filter(|&i| i != omit && occupied & (1 << i) == 0)
        .enumerate()
    {
        remaining[slot] = owner;
    }
    if matches!(tail, Tail::NoticeOrder) && notice.members == (1 << C) | (1 << D) {
        remaining.reverse();
    }
    for &owner in remaining.iter() {
        issue(&mut saved.stock, owner, true);
    }
    assert_eq!(live_records(&saved.stock).count_ones(), SUPPLY as u32);
    assert!(saved.stock.iter().all(|o| o.assigned == o.locked));
    saved.trace.coin = matches!(tail, Tail::VisibleCoin).then_some(coin);
    Some(saved.trace)
}

// Independent referee: enumerate ordered issues and check required owners
// individually. It does not choose or compute a missing owner.
fn completions(prefix: &[usize], notice: Owners) -> impl Iterator<Item = [usize; SUPPLY]> + '_ {
    (0..N)
        .flat_map(|i| (0..N).flat_map(move |j| (0..N).map(move |k| [i, j, k])))
        .filter(move |issued| {
            issued.starts_with(prefix)
                && issued[0] != issued[1]
                && issued[0] != issued[2]
                && issued[1] != issued[2]
                && (0..N).all(|i| notice & (1 << i) != 0 || issued.contains(&i))
        })
}

// Each notice is equally likely; four independent fair coin tapes give
// integer likelihoods. Record the entire public schedule, not just a set.
fn weights(schedule: Schedule, tail: Tail) -> (BTreeMap<Trace, [usize; 6]>, usize) {
    let mut rows = BTreeMap::<Trace, [usize; 6]>::new();
    let mut refused = 0;
    for (row, members) in notices::<N>(2).into_iter().enumerate() {
        let notice = Notice {
            members,
            stamp: STAMP,
        };
        for send in [false, true] {
            let bit = notice.preview(schedule.encoding, send);
            let restart = install(schedule, bit);
            for receive in [false, true] {
                let mut orders = completions(&restart.trace.order[..schedule.early], members);
                if let Some(trace) = resume(restart, schedule, notice, receive, tail) {
                    assert!(orders.any(|order| order == trace.order));
                    rows.entry(trace).or_default()[row] += 1;
                } else {
                    assert!(schedule.late < SUPPLY - schedule.early || orders.next().is_none());
                    refused += 1;
                }
            }
        }
    }
    assert_eq!(rows.values().flatten().sum::<usize>() + refused, 6 * 4);
    (rows, refused)
}

fn posterior(schedule: Schedule, tail: Tail, numer: usize, denom: usize) {
    let (rows, refused) = weights(schedule, tail);
    assert_eq!(refused, 0);
    let peak_rows = rows.values().map(|weights| {
        (
            weights.iter().copied().max().unwrap(),
            weights.iter().sum::<usize>(),
        )
    });
    let mut attained = false;
    for (top, total) in peak_rows {
        assert!(top * denom <= numer * total);
        attained |= top * denom == numer * total;
    }
    assert!(attained);
}

#[test]
fn preview_slots_recoding_loses_posterior_with_each_installed_unit() {
    posterior(FIRST, Tail::Private, 1, 3);
    posterior(BETWEEN, Tail::Private, 1, 2);
    assert_eq!(weights(AFTER, Tail::Private).1, 4);

    let live = notices::<N>(2);
    for first in 0..N {
        for second in (0..N).filter(|&i| i != first) {
            assert!(
                live.iter()
                    .any(|&s| completions(&[first, second], s).next().is_none())
            );
        }
        // Given the first owner, each notice containing that owner forces
        // a different final allocation even if there is a second issue yet.
        let forced: Vec<_> = live
            .iter()
            .copied()
            .filter(|s| s & (1 << first) != 0)
            .map(|s| {
                let prefix = [first];
                let mut sets = completions(&prefix, s).map(|mut order| {
                    order.sort_unstable();
                    order
                });
                let only = sets.next().unwrap();
                assert!(sets.all(|x| x == only));
                only
            })
            .collect();
        assert_eq!(forced.len(), SUPPLY);
        assert!(
            forced
                .iter()
                .enumerate()
                .all(|(i, s)| !forced[..i].contains(s))
        );
    }
}

#[test]
fn preview_slots_native_prefix_cannot_hide_the_triangle_without_coins() {
    posterior(NATIVE, Tail::Private, 2, 3);
    posterior(NATIVE_BETWEEN, Tail::Private, 2, 3);
    posterior(NATIVE, Tail::Fixed, 1, 1);
    posterior(NATIVE, Tail::VisibleCoin, 1, 1);
    let triangle: Vec<_> = notices::<N>(2).into_iter().filter(|s| s & 1 == 0).collect();
    for first in 0..N {
        for second in (0..N).filter(|&i| i != first) {
            let prefix = [first, second];
            let answers: Vec<Vec<_>> = triangle
                .iter()
                .map(|&s| completions(&prefix, s).map(|o| o[2]).collect())
                .collect();
            if answers.iter().all(|choices| !choices.is_empty()) {
                // Every public prefix with an exact continuation has two
                // forced rows, with distinct outcomes, and one shared row.
                let forced: Vec<_> = answers
                    .iter()
                    .filter(|c| c.len() == 1)
                    .map(|c| c[0])
                    .collect();
                assert_eq!(forced.len(), 2);
                assert_ne!(forced[0], forced[1]);
                assert!(
                    answers
                        .iter()
                        .any(|c| c.len() == 2 && c.contains(&forced[0]) && c.contains(&forced[1]))
                );
            }
        }
    }
}

#[test]
fn preview_slots_deferral_spends_a_late_slot_and_reordering_discloses() {
    posterior(DEFER, Tail::Private, 1, 2);
    posterior(DEFER_BETWEEN, Tail::Private, 2, 3);
    posterior(DEFER, Tail::NoticeOrder, 1, 1);
    assert_eq!(weights(Schedule { late: 1, ..DEFER }, Tail::Private).1, 24);
    let notice = Notice {
        members: (1 << C) | (1 << D),
        stamp: STAMP,
    };
    let restart = install(DEFER, false);
    assert_eq!(live_records(&restart.stock), 1 << A);
    let safe = resume(restart, DEFER, notice, false, Tail::Private).unwrap();
    let leaking = resume(restart, DEFER, notice, false, Tail::NoticeOrder).unwrap();
    assert_ne!(safe.order, leaking.order);
    assert_eq!(safe.order[0], leaking.order[0]);
    assert_eq!(
        safe.order.iter().fold(0, |m, &i| m | 1 << i),
        leaking.order.iter().fold(0, |m, &i| m | 1 << i)
    );
    assert!(
        resume(
            restart,
            DEFER,
            Notice {
                stamp: STAMP + 1,
                ..notice
            },
            false,
            Tail::Private
        )
        .is_none()
    );
}
