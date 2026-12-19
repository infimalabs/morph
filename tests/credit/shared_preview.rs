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

fn balanced<const D: usize>(rows: &[Owners], paths: &Masses<D>, eligible: Owners) -> bool {
    paths.iter().all(|((_, tr), counts)| {
        let omit = 1 << tr.word[D - 1];
        let weighted = || {
            rows.iter()
                .zip(counts)
                .map(|(&s, &n)| (s, n * (s & eligible).count_ones() as usize))
        };
        let weight = weighted().map(|(_, n)| n).max().unwrap();
        weight != 0 && weighted().all(|(s, n)| n == weight * usize::from(s & omit != 0))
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
    let largest = blocks.iter().map(|b| b.len()).max().unwrap().max(h);
    let scale: usize = (1..=largest).product();
    let notices = notices::<D>(m as u32);
    let mut paths = Masses::new();
    let hits = |menu: &[usize], s: Owners| menu.iter().filter(|&&j| s & (1 << j) != 0).count();
    for (row, &s) in notices.iter().enumerate() {
        let hit_weight = coin * outsiders / (s & eligible).count_ones() as usize;
        for (seed, block) in blocks.iter().enumerate() {
            let mut mass = 0;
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
            assert_eq!(mass, block.len() * scale * coin);
        }
    }
    (notices, paths)
}

fn worst<const D: usize>(paths: &Masses<D>) -> (usize, usize) {
    paths.values().fold((0, 1), |(a, b), masses| {
        let (c, d) = (*masses.iter().max().unwrap(), masses.iter().sum());
        if (c as u128) * (b as u128) > (a as u128) * (d as u128) {
            (c, d)
        } else {
            (a, b)
        }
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
        check_words(&rows, &public, interval(blind, end), None);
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
    check_words(notices, &public, mask::<D>(), split);
    worst(paths)
}

// Summing over notices gives the omission marginals after checking each
// complete word against its required likelihood profile.
fn check_words<const D: usize>(
    rows: &[Owners],
    public: &Masses<D>,
    eligible: Owners,
    split: Option<usize>,
) {
    assert!(balanced(rows, public, eligible));
    let mut totals = [0; D];
    let mut histories = [0; D];
    for ((_, tr), counts) in public {
        let j = tr.word[D - 1];
        totals[j] += counts.iter().sum::<usize>();
        histories[j] += 1;
    }
    let weight = totals[eligible.trailing_zeros() as usize];
    for j in 0..D {
        let present = eligible & (1 << j) != 0;
        assert_eq!(
            histories[j],
            usize::from(present) + usize::from(split == Some(j))
        );
        assert_eq!(totals[j], weight * usize::from(present));
    }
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
    assert_eq!(paths.keys().map(|(seed, _)| *seed).max(), Some(1));
    assert!(
        paths
            .keys()
            .any(|&(seed, tr)| { seed == 0 && tr.symbol == 0 && paths.contains_key(&(1, tr)) })
    );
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
}

fn arms(directions: u8) -> impl Iterator<Item = [u8; 2]> + Clone {
    let end = 1 << directions;
    (1..end).flat_map(move |a| {
        (a + 1..end)
            .filter(move |b| a & b == 0)
            .map(move |b| [a, b])
    })
}

// Independent relaxation: a zero-demand direction bars its entire arm.
// Exhaust forced singleton grants before allowing free routing on the rest.
fn can_serve<const N: usize, const Q: usize>(
    arms: [[u8; 2]; Q],
    mut masses: [usize; Q],
    mut demand: [usize; N],
) -> bool {
    loop {
        let active = (0..N).fold(0, |set, i| set | (u8::from(demand[i] != 0) << i));
        let mut forced = None;
        let legal = arms.map(|pair| {
            pair.into_iter()
                .filter(|a| a & !active == 0)
                .fold(0, |a, b| a | b)
        });
        for (s, menu) in legal
            .into_iter()
            .enumerate()
            .filter(|(s, _)| masses[*s] != 0)
        {
            if menu == 0 {
                return false;
            }
            if menu.is_power_of_two() {
                forced = Some((s, menu.trailing_zeros() as usize));
            }
        }
        let Some((s, j)) = forced else {
            return demand.iter().enumerate().all(|(i, &need)| {
                need <= legal
                    .into_iter()
                    .zip(masses)
                    .filter(|(menu, _)| menu & (1 << i) != 0)
                    .map(|(_, mass)| mass)
                    .sum()
            });
        };
        let Some(left) = demand[j].checked_sub(masses[s]) else {
            return false;
        };
        demand[j] = left;
        masses[s] = 0;
    }
}

#[test]
fn shared_preview_bias_changes_which_owners_must_split_a_ticket() {
    // Weights 1:2 (the reverse endpoint is tested above), then 3:3.
    let (rows, biased) = shared::<5>(3, &[&[2], &[3, 4]]);
    audit(3, &rows, &biased, None);
    let (_, fair) = shared::<5>(3, &[&[2, 2, 3], &[3, 4, 4]]);
    // Omission 3 has two distinct public prefixes. Each must balance on
    // its own, not just after projecting both histories to the omission.
    let (num, den) = audit(3, &rows, &fair, Some(3));
    assert!(num * 6 > den); // publishing the seed loses the cap

    // Seeing a tag is not the right to swap roles. With that right the
    // more likely seed takes role 1, reusing the audited 1:2 ordered words.
    let channel = |s| [[2, 1], [1, 2]][s];
    assert!(!balanced(&rows, &project(&fair, channel), mask::<5>()));
    for row in 0..rows.len() {
        let light = seed_mass(&biased, 0, row);
        assert!(light > 0);
        for tag in 0..2 {
            let masses = [0, 1].map(|s| seed_mass(&biased, 1 ^ s ^ tag, row));
            assert_eq!(masses, [0, 1].map(|s| channel(s)[tag] * light));
        }
    }

    let (rows, paths) = shared::<6>(4, &[&[2, 3], &[4, 5]]);
    audit(4, &rows, &paths, None);

    // Beyond the ceiling: 3/4 at (d,m)=(5,3), then 5/8 at (6,4).
    assert!((0..=24).all(|split| !supports_weights(3, [108, 36], split)));
    assert!(!supports_weights(4, [120, 72], 0));
}

#[test]
fn shared_preview_short_block_uses_bias_but_full_blocks_use_equal_mass() {
    let (rows, paths) = shared::<7>(
        5,
        &[
            &[2, 2, 2, 2, 3, 3, 3, 3],
            &[4, 4, 4, 4, 5, 5, 5],
            &[5, 6, 6, 6, 6],
        ],
    );
    audit(5, &rows, &paths, Some(5));
    let (rows, paths) = shared::<8>(6, &[&[2, 3], &[4, 5], &[6, 7]]);
    audit(6, &rows, &paths, None);
}

#[test]
fn shared_preview_equal_three_states_cannot_place_the_missing_ticket() {
    for masses in [[80; 3], [90, 90, 60]] {
        assert!((0..=24).all(|split| !supports_weights(5, masses, split)));
    }
}

fn supports_weights<const Q: usize>(m: usize, masses: [usize; Q], split: usize) -> bool {
    const TICKET: usize = 48;
    // h=2: disjoint blocks, one short, or one shared ticket. The tested
    // weights give even breakpoints; odd coordinates cover the open cells.
    let all = (1 << (m + 2)) - 1;
    let supports = std::array::from_fn::<_, 4, _>(|i| {
        let start = 2 * i - usize::from(i > 0 && split > 0);
        interval(start, start + 2) & all
    });
    let demand = |s: Owners| {
        let mut row = supports.map(|t| (s & t).count_ones() as usize * TICKET);
        if split != 0 && s & 2 != 0 {
            row[0] -= TICKET - split;
            row[1] -= split;
        }
        row
    };
    let rows: Vec<_> = (0..=all)
        .filter(|s: &Owners| s.count_ones() as usize == m)
        .map(demand)
        .collect();
    let supply = demand(all);
    let full = (0..Q + 1).fold(0, |mask, i| mask | (u8::from(supply[i] == 2 * TICKET) << i));
    let saturates = |arm| arm & full != 0 || (split != 0 && arm & 3 == 3);
    let menus = masses.map(|mass| {
        arms((Q + 1) as u8)
            .filter(|&[a, b]| mass >= 2 * TICKET || !saturates(a) || !saturates(b))
            .collect::<Vec<_>>()
    });
    if masses.as_slice() == [80; 3] && split == TICKET / 3 {
        assert!(menus.iter().all(|m| !m.is_empty()));
    }
    (0..menus.iter().map(Vec::len).product::<usize>()).any(|mut k| {
        let chosen = menus.each_ref().map(|m| {
            let option = m[k % m.len()];
            k /= m.len();
            option
        });
        rows.iter().all(|&row| can_serve(chosen, masses, row))
    })
}
