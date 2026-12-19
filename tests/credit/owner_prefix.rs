//! A committed prefix and a legal completion have different information.
use super::{Owner, repair};

type Owners = u16;

fn mask<const D: usize>() -> Owners {
    (1 << D) - 1
}

#[path = "owner_preview.rs"]
mod preview;

fn notices<const D: usize>(m: u32) -> Vec<Owners> {
    (0..=mask::<D>()).filter(|s| s.count_ones() == m).collect()
}

#[path = "preview_slots.rs"]
mod preview_slots;

fn omitted<const D: usize>(assigned: Owners, live: &[Owners]) -> Option<usize> {
    let allowed = live.iter().fold(mask::<D>() & !assigned, |c, &s| c & s);
    (allowed != 0).then(|| allowed.trailing_zeros() as usize)
}

fn prefix<const D: usize>(m: u32, live: &[Owners]) -> Option<Owners> {
    (0..=mask::<D>())
        .find(|&t| t.count_ones() == m && live.iter().all(|&s| omitted::<D>(t, &[s]).is_some()))
}

// Independent referee: issue an unoccupied unit at a time. At full supply,
// check demands owner by owner; never compute the intersection or omission.
fn literal<const D: usize>(assigned: Owners, left: u32, stop: &impl Fn(Owners) -> bool) -> bool {
    if left == 0 {
        return stop(assigned);
    }
    (0..D).any(|j| assigned & (1 << j) == 0 && literal::<D>(assigned | (1 << j), left - 1, stop))
}

fn serve_rows<const D: usize>(assigned: Owners, live: &[Owners]) -> bool {
    literal::<D>(
        assigned,
        D as u32 - 1 - assigned.count_ones(),
        &|final_grant| {
            live.iter()
                .all(|&s| (0..D).all(|i| s & (1 << i) != 0 || final_grant & (1 << i) != 0))
        },
    )
}

fn live_records<const D: usize>(stock: &[Owner; D]) -> Owners {
    stock.iter().enumerate().fold(0, |s, (i, owner)| {
        assert!(owner.locked <= owner.assigned && owner.assigned <= 1);
        s | ((owner.assigned as Owners) << i)
    })
}

fn booked<const D: usize>(t: Owners, locked: bool) -> [Owner; D] {
    let mut stock = [Owner {
        assigned: 0,
        locked: 0,
        min: 0,
        max: 1,
    }; D];
    for i in 0..D {
        if t & (1 << i) != 0 {
            issue(&mut stock, i, locked);
        }
    }
    stock
}

fn issue<const D: usize>(stock: &mut [Owner; D], i: usize, locked: bool) {
    let before = live_records(stock);
    assert_eq!(before & (1 << i), 0);
    let mut offer = *stock;
    offer[i].min = 1;
    let mut target = [0; D];
    let total = u64::from(before.count_ones()) + 1;
    assert_eq!(repair(&offer, total, 0, Some(&mut target)), Ok(0));
    for (owner, next) in stock.iter_mut().zip(target) {
        owner.assigned = next;
        if locked {
            owner.locked = next;
        }
    }
    assert_eq!(live_records(stock), before | (1 << i));
}

#[path = "prefix_posterior.rs"]
mod posterior;

fn complete<const D: usize>(mut stock: [Owner; D], live: &[Owners], slots: u32) -> Option<u32> {
    let start = live_records(&stock);
    let omit = omitted::<D>(start, live)?;
    let needed = D as u32 - 1 - start.count_ones();
    if slots < needed {
        return None;
    }
    for i in 0..D {
        if i != omit && start & (1 << i) == 0 {
            issue(&mut stock, i, true);
        }
    }
    let final_grant = live_records(&stock);
    assert_eq!(final_grant, mask::<D>() ^ (1 << omit));
    assert!(live.iter().all(|&s| s & (1 << omit) != 0));
    Some(needed)
}

fn deletion_witnesses<const D: usize>(m: u32) {
    let live = notices::<D>(m);
    assert!(!literal::<D>(0, m, &|t| live
        .iter()
        .all(|&s| serve_rows::<D>(t, &[s]))));
    assert!(prefix::<D>(m, &live).is_none());
    assert!(!serve_rows::<D>(0, &live));
    assert!(complete(booked::<D>(0, true), &live, D as u32 - 1).is_none());
    for (deleted, &t) in live.iter().enumerate() {
        let mut rest = live.clone();
        rest.remove(deleted);
        assert_eq!(prefix::<D>(m, &rest), Some(t));
        let opening = booked::<D>(t, true);
        assert_eq!(live_records(&opening), t);
        for &s in &rest {
            assert!(serve_rows::<D>(t, &[s]));
            assert_eq!(complete(opening, &[s], D as u32), Some(D as u32 - 1 - m));
        }
        assert!(!serve_rows::<D>(t, &[t]));
        // When the report arrives before the prefix deadline, even the
        // omitted history has a safe preinstalled route.
        let early = prefix::<D>(m, &[t]).unwrap();
        assert!(complete(booked::<D>(early, true), &[t], D as u32).is_some());
    }
}

#[test]
fn owner_prefix_every_hard_demand_is_needed() {
    for m in 1..4 {
        deletion_witnesses::<4>(m);
    }
    deletion_witnesses::<2>(1);
    deletion_witnesses::<6>(3);
}

#[test]
fn owner_prefix_matches_literal_over_small_menus() {
    const D: usize = 4;
    for m in 1..D as u32 {
        let all = notices::<D>(m);
        for choices in 0..1 << all.len() {
            let live: Vec<_> = all
                .iter()
                .enumerate()
                .filter_map(|(i, &s)| (choices & (1 << i) != 0).then_some(s))
                .collect();
            let actual = prefix::<D>(m, &live);
            assert_eq!(
                actual.is_some(),
                literal::<D>(0, m, &|t| {
                    live.iter().all(|&s| serve_rows::<D>(t, &[s]))
                })
            );
            for t in all.iter().copied() {
                assert_eq!(omitted::<D>(t, &live).is_some(), serve_rows::<D>(t, &live));
            }
            if let Some(t) = actual {
                for s in live {
                    assert!(complete(booked::<D>(t, true), &[s], D as u32 - 1 - m).is_some());
                }
            }
        }
    }
}

#[test]
fn owner_prefix_partial_notice_and_replaceable_bit() {
    const D: usize = 4;
    const M: u32 = 2;
    let prefix_ab = 0b0011;
    let partial = [0b0101, 0b1010];
    let stock = booked::<D>(prefix_ab, true);
    assert!(complete(stock, &partial, 1).is_none());
    assert!(!serve_rows::<D>(prefix_ab, &partial));
    for s in partial {
        assert_eq!(complete(stock, &[s], 1), Some(1));
    }
    let live = notices::<D>(M);
    for report in [false, true] {
        let filtered: Vec<_> = live
            .iter()
            .copied()
            .filter(|s| (s & 1 != 0) == report)
            .collect();
        let t = prefix::<D>(M, &filtered).unwrap();
        for s in filtered {
            assert_eq!(complete(booked::<D>(t, true), &[s], 1), Some(1));
        }
        // An adversary that can replace the early bit can deliver this
        // report on the notice equal to the selected prefix.
        assert!(live.contains(&t));
        assert!(complete(booked::<D>(t, true), &[t], 1).is_none());
    }
}

#[test]
fn owner_prefix_deferral_and_one_queued_move_consume_the_last_slot() {
    const D: usize = 4;
    let live = notices::<D>(2);
    let deferred = prefix::<D>(1, &live).unwrap();
    for &s in &live {
        let stock = booked::<D>(deferred, true);
        assert_eq!(complete(stock, &[s], 2), Some(2));
        assert!(complete(stock, &[s], 1).is_none());
    }
    let s = live[0];
    let donor = s.trailing_zeros() as usize;
    let recipient = (mask::<D>() ^ s).trailing_zeros() as usize;
    let mut stock = booked::<D>(s, false);
    let mut offer = stock;
    offer[donor].max = 0;
    offer[recipient].min = 1;
    let mut target = [0; D];
    assert!(repair(&offer, 2, 0, Some(&mut target)).is_err());
    assert_eq!(repair(&offer, 2, 1, Some(&mut target)), Ok(1));
    let mut spent = offer;
    spent[donor].locked = 1;
    assert!(repair(&spent, 2, 1, None).is_err());
    for (owner, next) in stock.iter_mut().zip(target) {
        owner.assigned = next;
        owner.locked = next;
    }
    assert_eq!((live_records(&stock) ^ s).count_ones(), 2);
    // The transfer already consumed the first late slot.
    assert!(complete(stock, &[s], 0).is_none());
    assert_eq!(complete(stock, &[s], 1), Some(1));
}

fn scaled_completion<const D: usize>(p: [u64; D], m: u32) -> bool {
    let unit = D as u64;
    notices::<D>(m).iter().all(|&s| {
        let offered: [Owner; D] = std::array::from_fn(|i| Owner {
            assigned: p[i],
            locked: p[i],
            min: if s & (1 << i) == 0 { unit } else { 0 },
            max: unit,
        });
        let mut target = [0; D];
        if repair(&offered, unit * (unit - 1), 0, Some(&mut target)).is_err() {
            return false;
        }
        target
            .iter()
            .enumerate()
            .all(|(i, &x)| x >= p[i] && x <= unit && (s & (1 << i) != 0 || x == unit))
    })
}

#[path = "refresh.rs"]
mod refresh;

#[test]
fn owner_prefix_divisible_threshold_is_not_whole_unit_feasibility() {
    const D: usize = 4;
    assert!(scaled_completion([2; D], 2));
    assert!(prefix::<D>(2, &notices::<D>(2)).is_none());
    for m in [1, D as u32 - 1] {
        for mut word in 0..(D + 1).pow(D as u32) {
            let p: [u64; D] = std::array::from_fn(|_| {
                let units = (word % (D + 1)) as u64;
                word /= D + 1;
                units
            });
            if p.iter().sum::<u64>() == u64::from(m) * D as u64 {
                assert!(!scaled_completion(p, m));
            }
        }
    }
}
