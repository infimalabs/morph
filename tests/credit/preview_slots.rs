//! Deadline and disclosure witnesses on the shared ordered commitment.
use super::preview::{Commitment, tail};
use super::{Owners, notices, serve_rows};
use std::collections::{BTreeMap, BTreeSet};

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
struct Schedule<'a> {
    encoding: Encoding,
    prefixes: [&'a [usize]; 2],
    blind: usize,
    late: usize,
}

const fn k4<'a>(encoding: Encoding, prefixes: [&'a [usize]; 2], blind: usize) -> Schedule<'a> {
    Schedule {
        encoding,
        prefixes,
        blind,
        late: SUPPLY - prefixes[0].len(),
    }
}

const FIRST: Schedule<'_> = k4(Encoding::Groups, [&[C, D], &[A, B]], 0);
const BETWEEN: Schedule<'_> = k4(Encoding::Recoded, [&[D, C], &[D, A]], 1);
const AFTER: Schedule<'_> = k4(Encoding::Groups, [&[D, C]; 2], 2);
const NATIVE: Schedule<'_> = k4(Encoding::Native, [&[A, B], &[B, C]], 0);
const NATIVE_BETWEEN: Schedule<'_> = k4(Encoding::Native, [&[B, A], &[B, C]], 1);
const DEFER: Schedule<'_> = k4(Encoding::Native, [&[A], &[B]], 0);
const DEFER_BETWEEN: Schedule<'_> = k4(Encoding::Native, [&[B]; 2], 1);

fn contains(members: Owners, owner: usize) -> bool {
    members & (1 << owner) != 0
}

fn recoded_omission(members: Owners) -> usize {
    match (
        contains(members, A),
        contains(members, B),
        contains(members, C),
    ) {
        (true, true, _) | (true, false, false) => A, // AB, AD
        (false, true, _) => B,                       // BC, BD
        _ => C,                                      // AC, CD
    }
}

impl<'a> Schedule<'a> {
    fn prefix(self, bit: bool) -> &'a [usize] {
        assert_eq!(
            self.prefixes[0][..self.blind],
            self.prefixes[1][..self.blind]
        );
        self.prefixes[usize::from(bit)]
    }

    fn bit(self, s: Owners, coin: bool) -> bool {
        match self.encoding {
            Encoding::Groups => {
                (0..N)
                    .filter(|&i| contains(s, i))
                    .nth(usize::from(coin))
                    .unwrap()
                    >= C
            }
            Encoding::Recoded => recoded_omission(s) == C,
            Encoding::Native => contains(s, A),
        }
    }

    fn hits(self, s: Owners, bit: bool, paid: Owners) -> Owners {
        let eligible = s & !paid;
        match self.encoding {
            Encoding::Recoded => eligible & (1 << recoded_omission(s)),
            Encoding::Native if bit && contains(eligible, A) => 1,
            _ => eligible,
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

type Saved<const K: usize> = (u8, Commitment<K>);

fn resume<const K: usize>(
    (stamp, saved): Saved<K>,
    late: usize,
    (received_stamp, members): (u8, Owners),
    omit: usize,
    mode: Tail,
) -> Option<[usize; K]> {
    let paid = saved.paid();
    if stamp != received_stamp || late < K - 1 - paid.count_ones() as usize {
        return None;
    }
    let suffix = tail::<K>(paid, omit);
    Some(
        if matches!(mode, Tail::NoticeOrder) && members == (1 << C) | (1 << D) {
            saved.finish(members, omit, suffix.rev())
        } else {
            saved.finish(members, omit, suffix)
        },
    )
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

// Count exact tape mass without replaying duplicate draws of the same word.
// The two sender draws stay independent of the uniformly sampled tail.
fn weights<const K: usize>(m: u32, schedule: Schedule<'_>, mode: Tail) -> ((usize, usize), usize) {
    let rows = notices::<K>(m);
    let scale = (1..=m as usize).product::<usize>();
    let mut words = BTreeMap::<_, Vec<usize>>::new();
    let mut refused = 0;
    for (row, &s) in rows.iter().enumerate() {
        for send in [false, true] {
            let bit = schedule.bit(s, send);
            let prefix = schedule.prefix(bit);
            let committed = Commitment::<K>::new(prefix);
            let paid = committed.paid();
            let mut hits = schedule.hits(s, bit, paid);
            assert_eq!(hits != 0, serve_rows::<K>(paid, &[s]));
            if hits == 0 {
                refused += scale;
                continue;
            }
            if matches!(mode, Tail::Fixed) {
                hits &= hits.wrapping_neg();
            }
            let choices = hits.count_ones() as usize;
            let mass = scale / choices;
            for (index, omit) in (0..K).filter(|&i| contains(hits, i)).enumerate() {
                let Some(word) = resume((STAMP, committed), schedule.late, (STAMP, s), omit, mode)
                else {
                    refused += mass;
                    continue;
                };
                if K == N {
                    assert!(completions(prefix, s).any(|order| order == word[..SUPPLY]));
                }
                let mut record = |coin, mass| {
                    words
                        .entry((bit, word, coin))
                        .or_insert_with(|| vec![0; rows.len()])[row] += mass;
                };
                match (mode, choices) {
                    (Tail::VisibleCoin, 1) => {
                        record(Some(false), mass / 2);
                        record(Some(true), mass / 2);
                    }
                    (Tail::VisibleCoin, _) => record(Some(index == 1), mass),
                    _ => record(None, mass),
                }
            }
        }
    }
    assert_eq!(
        words.values().flatten().sum::<usize>() + refused,
        rows.len() * 2 * scale
    );
    let peak = words
        .values()
        .map(|w| (*w.iter().max().unwrap(), w.iter().sum::<usize>()))
        .max_by(|&(a, b), &(c, d)| (a * d).cmp(&(c * b)))
        .unwrap_or((0, 1));
    (peak, refused)
}

fn posterior(schedule: Schedule<'_>, mode: Tail, numer: usize, denom: usize) {
    let ((top, total), refused) = weights::<N>(2, schedule, mode);
    assert_eq!(refused, 0);
    assert_eq!(top * denom, numer * total);
}

#[test]
fn preview_slots_recoding_loses_posterior_with_each_installed_unit() {
    posterior(FIRST, Tail::Private, 1, 3);
    posterior(BETWEEN, Tail::Private, 1, 2);
    assert_eq!(weights::<N>(2, AFTER, Tail::Private).1, 4);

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
        let mut unique = BTreeSet::new();
        let prefix = [first];
        for &s in live.iter().filter(|&&s| contains(s, first)) {
            let mut sets = completions(&prefix, s)
                .map(|word| word.into_iter().fold(0, |paid, i| paid | (1 << i)));
            let only = sets.next().unwrap();
            assert!(sets.all(|paid| paid == only));
            assert!(unique.insert(only));
        }
        assert_eq!(unique.len(), SUPPLY);
    }
}

#[test]
fn preview_slots_native_prefix_cannot_hide_the_triangle_without_coins() {
    posterior(NATIVE, Tail::Private, 2, 3);
    posterior(NATIVE_BETWEEN, Tail::Private, 2, 3);
    posterior(NATIVE, Tail::Fixed, 1, 1);
    posterior(NATIVE, Tail::VisibleCoin, 1, 1);
    // One installed prefix: two forced words and a notice shared by both.
    for (s, tail) in [(0b0110, &[D][..]), (0b1010, &[C]), (0b1100, &[C, D])] {
        assert!(
            completions(&[A, B], s)
                .map(|word| word[2])
                .eq(tail.iter().copied())
        );
    }
}

#[test]
fn preview_slots_deferral_spends_a_late_slot_and_reordering_discloses() {
    posterior(DEFER, Tail::Private, 1, 2);
    posterior(DEFER_BETWEEN, Tail::Private, 2, 3);
    posterior(DEFER, Tail::NoticeOrder, 1, 1);
    assert_eq!(
        weights::<N>(2, Schedule { late: 1, ..DEFER }, Tail::Private).1,
        24
    );
    let notice = (STAMP, (1 << C) | (1 << D));
    let stock = Commitment::<N>::new(DEFER.prefix(false));
    assert_eq!(stock.paid(), 1 << A);
    let saved = (STAMP, stock);
    let safe = resume(saved, DEFER.late, notice, C, Tail::Private).unwrap();
    let leaking = resume(saved, DEFER.late, notice, C, Tail::NoticeOrder).unwrap();
    assert_eq!(safe, [A, B, D, C]);
    assert_eq!(leaking, [A, D, B, C]);
    assert!(resume(saved, DEFER.late, (STAMP + 1, notice.1), C, Tail::Private).is_none());
}

fn native<const K: usize>(
    m: u32,
    early: usize,
    blind: usize,
    blind_a: bool,
) -> Option<(usize, usize)> {
    let prefixes: [[usize; K]; 2] = std::array::from_fn(|bit| {
        let at = if blind_a {
            Some(0)
        } else {
            (bit == 0 && blind < early).then_some(blind)
        };
        let mut others = 1..;
        std::array::from_fn(|i| {
            if Some(i) == at {
                A
            } else {
                others.next().unwrap()
            }
        })
    });
    let schedule = Schedule {
        encoding: Encoding::Native,
        prefixes: prefixes.each_ref().map(|p| &p[..early]),
        blind,
        late: K - 1 - early,
    };
    let (peak, refused) = weights::<K>(m, schedule, Tail::Private);
    (refused == 0).then_some(peak)
}

#[test]
fn preview_slots_native_residual_families() {
    let check = |observed: Option<(usize, usize)>, expected: Option<(usize, usize)>| match (
        observed, expected,
    ) {
        (Some((a, b)), Some((c, d))) => assert_eq!(a * d, b * c),
        _ => assert_eq!(observed, expected),
    };
    assert!(!serve_rows::<2>(0, &[0]));
    check(native::<2>(0, 0, 0, false), None);
    check(native::<4>(2, 0, 0, false), Some((1, 2)));
    check(native::<4>(2, 1, 1, true), Some((1, 1)));
    check(native::<4>(2, 1, 1, false), Some((2, 3)));
    check(native::<4>(2, 2, 2, true), None);
    check(native::<4>(2, 2, 2, false), None);
    check(native::<4>(2, 2, 1, false), Some((2, 3)));
    check(native::<5>(4, 3, 2, false), Some((1, 1)));
    check(native::<5>(4, 4, 3, false), Some((1, 1)));
    // The best first issue reverses: on 6/4, lock A, not another owner.
    check(native::<6>(4, 1, 1, true), Some((1, 4)));
    check(native::<6>(4, 1, 1, false), Some((4, 15)));
    check(native::<5>(3, 2, 1, false), Some((3, 8)));
    check(native::<5>(3, 2, 2, true), Some((1, 2)));
    check(native::<5>(3, 2, 2, false), Some((1, 2)));
}
