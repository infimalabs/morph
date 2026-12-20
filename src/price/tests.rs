use super::{
    Alternative::{self, Disabled, Ready, Unpriced},
    Edge, Price, Refusal, Support, select, support,
};
use core::num::NonZeroU64;
use std::{vec, vec::Vec};

mod replay;

fn price(points: u64, units: u64) -> Price {
    Price {
        points,
        units: NonZeroU64::new(units).unwrap(),
    }
}

fn action(benefit: u64, units: u64) -> Alternative {
    Ready { benefit, units }
}

fn pick(menu: &[Alternative], quote: Price) -> Support {
    select(menu, quote).unwrap()
}

// Small integer lines: independently evaluate every tie and one interior
// point between successive possible crossings. No selected-line inequalities.
#[test]
fn every_crossing_and_both_neighbors() {
    let mut samples = vec![];
    for n in 0..=3 {
        for d in 1..=3 {
            samples.push(price(n, d));
        }
    }
    samples.sort();
    samples.dedup();
    let mut probes = vec![];
    for pair in samples.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        probes.push(a);
        probes.push(price(a.points + b.points, a.units.get() + b.units.get()));
    }
    probes.extend([price(3, 1), price(4, 1)]);
    for mut code in 0..16usize.pow(3) {
        let lines: [_; 3] = std::array::from_fn(|_| {
            let digit = code % 16;
            code /= 16;
            ((digit / 4) as u64, (digit % 4) as u64)
        });
        let menu = lines.map(|(v, d)| action(v, d));
        let winners: Vec<_> = probes
            .iter()
            .map(|p| {
                (0..3)
                    .min_by_key(|&i| {
                        let (v, d) = lines[i];
                        ((d * p.points) as i64 - (v * p.units.get()) as i64, i)
                    })
                    .unwrap()
            })
            .collect();
        for i in 0..3 {
            let range = support(&menu, i).unwrap();
            let mut seen = false;
            for (j, &p) in probes.iter().enumerate() {
                let scores = lines.map(|(b, s)| (b * p.units.get()) as i64 - (s * p.points) as i64);
                let tied = scores[i] == scores[winners[j]];
                let unique = tied && scores.iter().filter(|&&v| v == scores[i]).count() == 1;
                seen |= tied;
                assert_eq!(range.is_some_and(|r| r.contains(p)), tied);
                assert_eq!(range.is_some_and(|r| r.strict(p)), unique);
                assert_eq!(range.is_some_and(|r| r.wins(p)), winners[j] == i);
                if i == winners[j] {
                    assert_eq!(Some(pick(&menu, p)), range);
                }
            }
            assert_eq!(range.is_some(), seen);
            let Some(range) = range else { continue };
            for (edge, lower) in [(range.lower, true), (range.upper, false)] {
                if let Some(edge) = edge {
                    let k = probes.binary_search(&edge.price).unwrap();
                    assert_eq!(edge.owner, winners[k]);
                    let neighbor = if lower { k.checked_sub(1) } else { Some(k + 1) };
                    assert_eq!(edge.beyond, neighbor.map(|j| winners[j]));
                }
            }
        }
    }
}

#[test]
fn restart_reopens_the_source_not_the_pruned_winner() {
    let mut menu = [action(5, 4), action(2, 0), action(1, 3)];
    let edge = Edge {
        price: price(3, 4),
        owner: 0,
        beyond: Some(1),
    };
    assert_eq!(pick(&menu, price(1, 2)).upper, Some(edge));
    assert_eq!(pick(&menu, price(3, 4)).index, 0);
    assert_eq!(pick(&menu, price(1, 1)).index, 1);
    // Three smaller disruption units, hence a third the price per unit.
    let converted = [action(5, 12), action(2, 0), action(1, 9)];
    for n in 0..=8 {
        assert_eq!(
            pick(&menu, price(n, 4)).index,
            pick(&converted, price(n, 12)).index
        );
    }
    menu[0] = Disabled;
    assert_eq!(pick(&menu, price(0, 1)).index, 1);
    let triple = [action(2, 1), action(3, 2), action(1, 0)];
    let singleton = pick(&triple, price(1, 1));
    assert_eq!(singleton.index, 0);
    assert_eq!(
        singleton.lower.unwrap().price,
        singleton.upper.unwrap().price
    );
    // Fixed integer ticks on either side miss the isolated tie owner.
    assert_eq!(pick(&triple, price(0, 1)).index, 1);
    assert_eq!(pick(&triple, price(2, 1)).index, 2);
}

#[test]
fn no_hidden_wait_or_independent_rebuild_credit() {
    let lost = action(1, 2);
    let p = price(1, 1);
    let wait = action(0, 0);
    assert_eq!(pick(&[lost], p).index, 0);
    assert_eq!(pick(&[wait, lost], p).index, 0);
    assert_eq!(select(&[], p), Err(Refusal::Empty));
    assert_eq!(select(&[Disabled], p), Err(Refusal::Empty));
    assert_eq!(support(&[Disabled], 0), Ok(None));
    assert_eq!(support(&[wait], 1), Err(Refusal::OutOfRange));
    assert_eq!(select(&[wait, Unpriced], p), Err(Refusal::Unpriced(1)));
    assert_eq!(
        support(&[wait, action(2, 0), Unpriced], 0),
        Err(Refusal::Unpriced(2))
    );
    assert_eq!(
        select(&[wait, action(1, u64::MAX)], price(u64::MAX, 1)),
        Err(Refusal::Overflow(1))
    );
    let separate = [wait, action(3, 4)];
    assert_eq!(pick(&separate, p).index, 0);
    // A single shared rebuild pays for both changes, but requires two rights.
    let joint = action(6, 4);
    assert_eq!(pick(&[wait, Disabled], p).index, 0);
    assert_eq!(pick(&[wait, joint], p).index, 1);
}

#[test]
fn full_width_crossings_do_not_round_to_one() {
    let m = u64::MAX;
    let menu = [action(m, m - 1), action(0, 0)];
    let range = pick(&menu, price(1, 1));
    assert_eq!(range.upper.unwrap().price, price(m, m - 1));
    assert!(range.strict(price(1, 1)));
    assert!(!range.contains(price(m - 1, m - 2)));
    assert_eq!(select(&menu, price(1, m)), Err(Refusal::Overflow(0)));
}
