use morph_control::{
    Offer, Room,
    plan::{Table, shortfall},
    preference::{
        Alternative::{self, Disabled, Ready, Unpriced},
        Edge, Price, Refusal, select,
    },
};
use std::num::NonZeroU64;

fn price(points: u64, units: u64) -> Price {
    Price {
        points,
        units: NonZeroU64::new(units).unwrap(),
    }
}

fn action(saving: u64, transition: u64) -> Alternative {
    Ready(Offer {
        saving,
        transition,
        starts: 1,
        demand: 1,
    })
}

fn pick(menu: &[Alternative], quote: Price) -> morph_control::preference::Pick {
    select(menu, quote, 1, Room::Fresh(1)).unwrap()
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
        for (j, &p) in probes.iter().enumerate() {
            let answer = pick(&menu, p);
            assert_eq!(answer.index, winners[j]);
            for (k, &q) in probes.iter().enumerate() {
                let inside = answer
                    .lower
                    .is_none_or(|e| q > e.price || q == e.price && e.owner == answer.index)
                    && answer
                        .upper
                        .is_none_or(|e| q < e.price || q == e.price && e.owner == answer.index);
                assert_eq!(inside, winners[k] == answer.index);
            }
            for (edge, lower) in [(answer.lower, true), (answer.upper, false)] {
                if let Some(edge) = edge {
                    let k = probes.binary_search(&edge.price).unwrap();
                    assert_eq!(edge.owner, winners[k]);
                    assert_eq!(
                        edge.beyond,
                        winners[if lower { k.saturating_sub(1) } else { k + 1 }]
                    );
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
        beyond: 1,
    };
    assert_eq!(pick(&menu, price(1, 2)).upper, Some(edge));
    assert_eq!(pick(&menu, price(3, 4)).index, 0);
    assert_eq!(pick(&menu, price(1, 1)).index, 1);
    let fixed = Table::<1, 1>::leaf(
        0,
        0,
        &menu.map(|a| match a {
            Ready(o) => Some(o),
            _ => None,
        }),
    )
    .unwrap();
    assert_eq!(fixed.plans()[0].selected, [Some(1)]);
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
    let wait = Ready(Offer {
        starts: 0,
        demand: 0,
        saving: 0,
        transition: 0,
    });
    assert_eq!(pick(&[lost], p).index, 0);
    assert_eq!(pick(&[wait, lost], p).index, 0);
    assert_eq!(select(&[lost], p, 0, Room::Fresh(2)), Err(Refusal::Empty));
    assert_eq!(select(&[lost], p, 1, Room::Stale), Err(Refusal::Empty));
    assert_eq!(
        select(&[wait, Unpriced], p, 1, Room::Fresh(1)),
        Err(Refusal::Unpriced(1))
    );
    assert_eq!(
        select(
            &[wait, action(1, u64::MAX)],
            price(u64::MAX, 1),
            1,
            Room::Fresh(1)
        ),
        Err(Refusal::Overflow(1))
    );
    let separate = [wait, action(3, 4)];
    assert_eq!(pick(&separate, p).index, 0);
    // A single shared rebuild pays for both changes, but requires two rights.
    let joint = Ready(Offer {
        starts: 2,
        demand: 1,
        saving: 6,
        transition: 4,
    });
    assert_eq!(pick(&[wait, joint], p).index, 0);
    assert_eq!(
        select(&[wait, joint], p, 2, Room::Fresh(1)).unwrap().index,
        1
    );
    assert_eq!(shortfall([1], [0], &[&[[0], [1]], &[[0], [1]]]), Ok([1]));
    println!(
        "source bytes {} result bytes {} scratch 0, two scans",
        std::mem::size_of_val(&separate),
        std::mem::size_of::<morph_control::preference::Pick>()
    );
}
