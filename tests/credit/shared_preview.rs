//! A private shared schedule changes which owner can be omitted.
use super::super::{literal, mask};
use super::{Owners, install, notices, order};
use std::collections::BTreeMap;

#[path = "shared_preview_bits.rs"]
mod bits;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Trace<const D: usize> {
    symbol: usize,
    // The omitted owner is determined by the D-1 ordered issues.
    word: [usize; D],
}

type Masses<const D: usize> = BTreeMap<(usize, Trace<D>), Vec<usize>>;

fn installed<const D: usize>(
    m: usize,
    s: Owners,
    group: Owners,
    omit: usize,
    symbol: usize,
) -> Trace<D> {
    let word = order::<D>(m, group, omit);
    let owners = |issues: &[usize]| issues.iter().fold(0, |mask, i| mask | (1 << i));
    let prefix = owners(&word[..m]);
    let paid = owners(&word[..D - 1]);
    assert_eq!(prefix & group, 0);
    assert!(literal::<D>(prefix, (D - 1 - m) as u32, &|result| {
        result == paid && result | s == mask::<D>()
    }));
    install(word, s);
    Trace { symbol, word }
}

// Project only the observer's seed label; the installed word stays ordered.
fn project<const D: usize, const K: usize>(
    paths: &Masses<D>,
    tags: impl Fn(usize) -> [usize; K],
) -> Masses<D> {
    let mut public = Masses::new();
    for (&(seed, trace), counts) in paths {
        for (tag, weight) in tags(seed).into_iter().enumerate().filter(|&(_, w)| w > 0) {
            let totals = public
                .entry((tag, trace))
                .or_insert_with(|| vec![0; counts.len()]);
            for (total, count) in totals.iter_mut().zip(counts) {
                *total += count * weight;
            }
        }
    }
    public
}

fn balanced<const D: usize>(rows: &[Owners], paths: &Masses<D>) -> bool {
    paths.iter().all(|((_, tr), counts)| {
        let omit = 1 << tr.word[D - 1];
        let weight = *counts.iter().max().unwrap();
        weight != 0
            && rows
                .iter()
                .zip(counts)
                .all(|(&s, &n)| n == weight * usize::from(s & omit != 0))
    })
}

fn seed_mass<const D: usize>(paths: &Masses<D>, seed: usize, row: usize) -> usize {
    paths
        .iter()
        .filter(|((k, _), _)| *k == seed)
        .map(|(_, counts)| counts[row])
        .sum()
}

#[path = "shared_preview_tags.rs"]
mod tags;

fn interval(start: usize, end: usize) -> Owners {
    (1 << end) - (1 << start)
}

// A block lists consecutive outsiders, with repeats for fractional tickets.
// Blocks are sampled in proportion to length. Only the sender sees the draw
// within a block; the dispatcher knows the block and the public symbol.
fn shared<const D: usize>(m: usize, blocks: &[&[usize]]) -> (Vec<Owners>, Masses<D>) {
    scheduled(m, 0, D, blocks, false)
}

fn scheduled<const D: usize>(
    m: usize,
    blind: usize,
    end: usize,
    blocks: &[&[usize]],
    leak_order: bool,
) -> (Vec<Owners>, Masses<D>) {
    let h = D - m;
    let fallback: [usize; D] = std::array::from_fn(|i| blind + i);
    let eligible = interval(blind, end);
    let outsiders = end - blind - h;
    let coin: usize = if end - blind == D {
        1
    } else {
        (1..=m).product()
    };
    let total: usize = blocks.iter().map(|b| b.len()).sum();
    let largest = blocks.iter().map(|b| b.len()).max().unwrap().max(h);
    let scale: usize = (1..=largest).product();
    let notices = notices::<D>(m as u32);
    let mut paths = Masses::new();
    let hits = |menu: &[usize], s: Owners| menu.iter().filter(|&&j| s & (1 << j) != 0).count();
    for (row, &s) in notices.iter().enumerate() {
        let mut mass = 0;
        let hit_weight = coin * outsiders / (s & eligible).count_ones() as usize;
        for (seed, block) in blocks.iter().enumerate() {
            let mut record = |symbol, menu: &[usize], weight| {
                if weight == 0 {
                    return;
                }
                let group = menu.iter().fold(0, |mask, i| mask | (1 << i));
                let weight = weight * scale / hits(menu, s);
                for omit in menu.iter().copied().filter(|i| s & (1 << i) != 0) {
                    let mut trace = installed(m, s, group, omit, symbol);
                    assert!(trace.word[..blind].iter().copied().eq(0..blind));
                    if leak_order && s & 2 != 0 {
                        trace.word[m..D - 1].reverse();
                        install(trace.word, s);
                    }
                    paths
                        .entry((seed, trace))
                        .or_insert_with(|| vec![0; notices.len()])[row] += weight;
                    mass += weight;
                }
            };
            let mut rest = block.len() * coin;
            let subgroup = |j| (j - block[0]) / h;
            for (i, menu) in block
                .chunk_by(|&a, &b| subgroup(a) == subgroup(b))
                .enumerate()
            {
                let weight = hit_weight * hits(menu, s);
                record(i + 1, menu, weight);
                rest -= weight;
            }
            record(0, &fallback[..h], rest);
        }
        assert_eq!(mass, total * scale * coin);
    }
    (notices, paths)
}

fn worst<const D: usize>(paths: &Masses<D>) -> (usize, usize) {
    paths.values().fold((0, 1), |(a, b), masses| {
        let (c, d) = (*masses.iter().max().unwrap(), masses.iter().sum());
        if c * b > a * d { (c, d) } else { (a, b) }
    })
}

pub(super) fn frontier<const D: usize>(
    m: usize,
    blind: usize,
    symbols: usize,
    seeds: usize,
    leak_order: bool,
) -> (usize, usize) {
    let h = D - m;
    let block_size = (symbols - 1) * h;
    let end = D.min(blind + h + seeds * block_size);
    let tickets: Vec<_> = (blind + h..end).collect();
    let blocks: Vec<_> = tickets.chunks(block_size).collect();
    let (rows, paths) = scheduled::<D>(m, blind, end, &blocks, leak_order);
    check_prefixes(m, &paths);
    let public = project(&paths, |_| [1]);
    if !leak_order {
        let total: usize = public.values().map(|counts| counts[0]).sum();
        // One full word per eligible omission, not just the right sum
        // after an observer forgets the prefix or symbol.
        assert_eq!(public.len(), end - blind);
        let mut omissions = 0;
        for ((_, trace), counts) in &public {
            let omit = 1 << trace.word[D - 1];
            omissions |= omit;
            for (&s, &count) in rows.iter().zip(counts) {
                let hits = (s & interval(blind, end)).count_ones() as usize;
                assert_eq!(count * hits, total * usize::from(s & omit != 0));
            }
        }
        assert_eq!(omissions, interval(blind, end));
    }
    worst(&public)
}

#[test]
fn shared_preview_delay_caps_the_return_on_an_extra_seed() {
    for (blind, seeds, numerator, denominator) in
        [(1, 1, 2, 21), (1, 2, 1, 14), (1, 3, 1, 14), (0, 3, 1, 15)]
    {
        let (a, b) = frontier::<7>(5, blind, 2, seeds, false);
        assert_eq!(a * denominator, b * numerator);
    }
}

fn check_prefixes<const D: usize>(m: usize, paths: &Masses<D>) {
    let mut prefixes = BTreeMap::new();
    for (seed, trace) in paths.keys() {
        let prefix = &trace.word[..m];
        let stored = prefixes.entry((*seed, trace.symbol)).or_insert(prefix);
        assert_eq!(*stored, prefix);
    }
}

fn audit<const D: usize>(
    m: usize,
    notices: &[Owners],
    paths: &Masses<D>,
    split: Option<usize>,
) -> (usize, usize) {
    check_prefixes(m, paths);
    let public = project(paths, |_| [1]);
    assert!(balanced(notices, &public));
    let mut totals = [0; D];
    let mut histories = [0; D];
    for ((_, tr), counts) in public {
        let j = tr.word[D - 1];
        let weight = *counts.iter().max().unwrap();
        totals[j] += weight;
        histories[j] += 1;
    }
    for j in 0..D {
        assert_eq!(histories[j], 1 + usize::from(split == Some(j)));
        assert_eq!(totals[j], totals[0]);
    }
    worst(paths)
}

#[test]
fn shared_preview_two_biased_states_reach_the_absolute_cap() {
    let (notices, paths) = shared::<5>(3, &[&[2, 3], &[4]]);
    let avoid_fallback = notices.iter().position(|&s| s == interval(2, 5)).unwrap();
    assert!(
        paths
            .iter()
            .all(|((_, tr), mass)| tr.symbol != 0 || mass[avoid_fallback] == 0)
    );
    let has_seed = |seed| {
        (0..2).any(|symbol| {
            paths
                .keys()
                .any(|(k, tr)| *k == seed && tr.symbol == symbol)
        })
    };
    assert!(has_seed(0) && has_seed(1) && !has_seed(2));
    let shared_fallback = paths
        .keys()
        .any(|(seed, trace)| *seed == 0 && trace.symbol == 0 && paths.contains_key(&(1, *trace)));
    assert!(shared_fallback);
    let (a, b) = frontier::<5>(3, 0, 2, 1, false);
    assert_eq!(5 * a, b);
    let (a, b) = audit::<5>(3, &notices, &paths, None);
    assert_eq!(2 * a, b);
}

#[test]
fn shared_preview_pads_only_the_schedule_not_the_omission_choices() {
    // Two binary-fanout blocks: four owners and three owners. The final
    // subgroup is a singleton padded with one owner for the early prefix.
    let (notices, paths) = shared::<9>(7, &[&[2, 3, 4, 5], &[6, 7, 8]]);
    for (&(seed, trace), mass) in &paths {
        assert!(seed < 2);
        if (seed, trace.symbol) == (1, 2) {
            assert_eq!(trace.word[8], 8);
            for (&s, &count) in notices.iter().zip(mass) {
                assert_eq!(count != 0, s & (1 << 8) != 0);
            }
        }
    }
    audit::<9>(7, &notices, &paths, None);
    // One state suffices when all outsider groups fit the alphabet.
    let (notices, paths) = shared::<6>(3, &[&[3, 4, 5]]);
    assert!(paths.keys().all(|(seed, _)| *seed == 0));
    let (a, b) = audit::<6>(3, &notices, &paths, None);
    assert_eq!(10 * a, b);
}

// Of the three possible support directions, one symbol uses just one.
// Allow the other to mix two. Even granting free choice of omission from
// their union, that symbol is illegal if either prefix cannot finish.
// Pad any smaller support to h, which can only help.
fn state_capacity<const D: usize>(m: usize) -> usize {
    let menus = notices::<D>((D - m) as u32);
    let rows = notices::<D>(m as u32);
    let mut best = 0;
    for &single in &menus {
        for &a in &menus {
            for &b in &menus {
                let mut worst = D;
                for &s in &rows {
                    let mut available = single;
                    if s & a != 0 && s & b != 0 {
                        available |= a | b;
                    }
                    worst = worst.min((available & s).count_ones() as usize);
                }
                best = best.max(worst);
            }
        }
    }
    best
}

#[test]
fn shared_preview_bias_changes_which_owners_must_split_a_ticket() {
    // Weights 1:2 (the reverse endpoint is tested above), then 3:3.
    let (rows, paths) = shared::<5>(3, &[&[2], &[3, 4]]);
    audit(3, &rows, &paths, None);
    let (rows, paths) = shared::<5>(3, &[&[2, 2, 3], &[3, 4, 4]]);
    // Omission 3 has two distinct public prefixes. Each must balance on
    // its own, not just after projecting both histories to the omission.
    let (num, den) = audit(3, &rows, &paths, Some(3));
    assert!(num * 6 > den); // publishing the seed loses the cap
    let (rows, paths) = shared::<6>(4, &[&[2, 3], &[4, 5]]);
    audit(4, &rows, &paths, None);

    // At the cap each eligible owner can absorb only 1/m conditional
    // mass. Test the heavier state at the boundary and just beyond it.
    let fits =
        |capacity: usize, m: usize, heavy: usize, total: usize| heavy * m <= capacity * total;
    let five = state_capacity::<5>(3);
    assert!(fits(five, 3, 2, 3));
    assert!(!fits(five, 3, 3, 4));
    let six = state_capacity::<6>(4);
    assert!(fits(six, 4, 1, 2));
    assert!(!fits(six, 4, 3, 5));
}

#[test]
fn shared_preview_short_block_uses_bias_but_full_blocks_use_equal_mass() {
    fn check<const D: usize>(m: usize, blocks: &[&[usize]], posterior_denominator: usize) {
        let (rows, paths) = shared::<D>(m, blocks);
        audit(m, &rows, &paths, None);
        let total = paths.values().map(|counts| counts[0]).sum::<usize>();
        for (seed, block) in blocks.iter().enumerate() {
            assert_eq!(seed_mass(&paths, seed, 0) * m, total * block.len());
        }
        assert!(paths.keys().all(|(_, tr)| {
            rows.iter()
                .filter(|&&s| s & (1 << tr.word[D - 1]) != 0)
                .count()
                == posterior_denominator
        }));
    }

    check::<7>(5, &[&[2, 3], &[4, 5], &[6]], 15);
    check::<8>(6, &[&[2, 3], &[4, 5], &[6, 7]], 21);
}

#[test]
fn shared_preview_equal_three_states_cannot_place_the_missing_ticket() {
    const DIRECTIONS: usize = 4;
    const ALL: usize = (1 << DIRECTIONS) - 1;
    const TICKET: usize = 12;
    const STATE_MASS: usize = 5 * TICKET / 3;

    let notices = notices::<7>(5);
    for (supports, split) in [
        ([3, 12, 48, 64], None),
        ([3, 6, 24, 96], Some(2)),
        ([3, 6, 24, 96], Some(4)),
        ([3, 6, 24, 96], Some(5)),
        ([3, 6, 24, 96], Some(6)),
    ] {
        // Relabel the sole overlap onto owner 1. By symmetry its split
        // weight lies in (0, 1/2]. The arm filters and capacity comparisons
        // below change only at 1/3 (or at its reflected 2/3).
        let supply = |notice: Owners, direction: usize| {
            let members = notice & supports[direction];
            let mut mass = members.count_ones() as usize * TICKET;
            if let Some(left) = split
                && direction < 2
                && members & (1 << 1) != 0
            {
                mass -= if direction == 0 { TICKET - left } else { left };
            }
            mass
        };
        let saturates = |arm: usize| {
            let whole = if split.is_some() { 0b1100 } else { 0b0111 };
            arm & whole != 0 || (split.is_some() && arm & 3 == 3)
        };
        let fits = |arm: usize| {
            arm.count_ones() > 1 || supply(mask::<7>(), arm.trailing_zeros() as usize) >= STATE_MASS
        };
        let mut arms = Vec::new();
        for a in 1..=ALL {
            for b in a + 1..=ALL {
                // A state saturated on both sides would weigh two full
                // tickets, not 5/3. A forced singleton must have room.
                if a & b == 0 && !(saturates(a) && saturates(b)) && fits(a) && fits(b) {
                    arms.push([a, b]);
                }
            }
        }
        if split == Some(2) || split == Some(4) {
            assert!(!arms.is_empty()); // Each state can pass the local filters.
        }
        for (i, a) in arms.iter().enumerate() {
            for (j, b) in arms[i..].iter().enumerate() {
                for c in &arms[i + j..] {
                    let feasible = notices.iter().copied().all(|s| {
                        let active = supports
                            .iter()
                            .enumerate()
                            .fold(0, |bits, (i, t)| bits | (usize::from(s & t != 0) << i));
                        let legal = [a, b, c].map(|&[left, right]| {
                            [left, right].map(|arm| if arm & !active == 0 { arm } else { 0 })
                        });
                        if legal.contains(&[0, 0]) {
                            return false;
                        }
                        (0..DIRECTIONS).all(|i| {
                            let single = 1 << i;
                            let providers =
                                legal.iter().filter(|[l, r]| (l | r) & single != 0).count();
                            let forced = legal.iter().filter(|[l, r]| l | r == single).count();
                            let mass = supply(s, i);
                            forced * STATE_MASS <= mass && mass <= providers * STATE_MASS
                        })
                    });
                    assert!(!feasible, "{split:?}: {a:?} {b:?} {c:?}");
                }
            }
        }
    }
}
