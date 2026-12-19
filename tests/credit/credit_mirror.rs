use morph::credit::{Credit, Share};

#[path = "mirror_permissions.rs"]
mod permissions;

#[derive(Clone, Copy, Debug)]
struct Offer {
    low: i128,
    share: i128,
    high: i128,
}

impl Offer {
    const fn new(low: i128, share: i128, high: i128) -> Self {
        Self { low, share, high }
    }

    fn toward(self, discrepancy: i128) -> i128 {
        (self.share - discrepancy).clamp(self.low, self.high)
    }
}

fn grant(opening: i128, share: i128, grid: i128) -> (i128, i128) {
    let sum = opening + share;
    (sum / grid, sum % grid)
}

fn mirror(a: i128, b: i128, grid: i128, menu: Offer) -> Option<i128> {
    let e = a - b;
    let share = menu.toward(e);
    let successor = (b + menu.share) % grid + e + share - menu.share;
    (0..grid).contains(&successor).then_some(share)
}

fn strings(grid: i128, old: u8, menu: Offer, paid: i128) -> u8 {
    // Extend every still-matching offer string by every authorized share.
    // Only its last word is needed for another literal extension.
    let mut next = 0;
    for a in (0..grid).filter(|&a| old & (1 << a) != 0) {
        for share in menu.low..=menu.high {
            let (win, after) = grant(a, share, grid);
            if win == paid {
                next |= 1 << after;
            }
        }
    }
    next
}

fn compare(grid: i128, a: i128, b: i128, menus: &[Offer]) {
    let opening = a - b;
    let (mut a, mut b) = (a, b);
    let mut possible = 1 << a;
    let mut slack = 0;
    let mut total_deviation = 0;
    for &menu in menus {
        let (paid, next_b) = grant(b, menu.share, grid);
        possible = strings(grid, possible, menu, paid);
        slack += if opening > 0 {
            menu.share - menu.low
        } else {
            menu.high - menu.share
        };
        let residual = opening.signum() * (opening.abs() - slack).max(0);
        let Some(share) = mirror(a, b, grid, menu) else {
            assert_eq!(possible, 0, "{grid}: {a}, {b}, {menu:?}");
            assert!(!(0..grid).contains(&(next_b + residual)));
            break;
        };
        let (win, next_a) = grant(a, share, grid);
        assert_eq!(win, paid);
        assert_eq!(next_a - next_b, residual);
        assert_ne!(possible & (1 << next_a), 0);
        assert_eq!(possible & (1 << next_b) != 0, next_a == next_b);
        total_deviation += (share - menu.share).abs();
        assert_eq!(total_deviation, opening.abs() - residual.abs());
        (a, b) = (next_a, next_b);
    }
}

#[test]
fn compares_every_small_grid_offer_string() {
    for (grid, length) in [(2, 3), (4, 2)] {
        let mut legal = Vec::new();
        for low in 0..=grid {
            for share in low..=grid {
                for high in share..=grid {
                    legal.push(Offer::new(low, share, high));
                }
            }
        }
        let mut menus = [legal[0]; 3];
        for mut code in 0..legal.len().pow(length) {
            for menu in &mut menus {
                *menu = legal[code % legal.len()];
                code /= legal.len();
            }
            for a in 0..grid {
                for b in 0..grid {
                    compare(grid, a, b, &menus[..length as usize]);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Score {
    matched: usize,
    reunion: Option<usize>,
    deviation: i128,
    changed: usize,
}

fn replay(
    grid: i128,
    mut a: i128,
    mut b: i128,
    menus: &[Offer],
    choose: impl Fn(i128, Offer) -> i128,
) -> Score {
    let mut score = Score {
        matched: 0,
        reunion: (a == b).then_some(0),
        deviation: 0,
        changed: 0,
    };
    for &menu in menus {
        let share = choose(a - b, menu);
        assert!((menu.low..=menu.high).contains(&share));
        let (paid_a, next_a) = grant(a, share, grid);
        let (paid_b, next_b) = grant(b, menu.share, grid);
        if paid_a != paid_b {
            break; // A caller matching the promise does not issue this offer.
        }
        score.matched += 1;
        if next_a == next_b && score.reunion.is_none() {
            score.reunion = Some(score.matched);
        }
        score.deviation += (share - menu.share).abs();
        score.changed += usize::from(share != menu.share);
        (a, b) = (next_a, next_b);
    }
    score
}

#[test]
fn prices_repair_against_replay_and_waiting() {
    let wait = |e, menu: Offer| {
        let correcting = menu.share - e;
        if (menu.low..=menu.high).contains(&correcting) {
            correcting
        } else {
            menu.share
        }
    };
    let ordinary = |_, menu: Offer| menu.share;
    let greedy = |e, menu: Offer| menu.toward(e);
    let narrow = [Offer::new(0, 1, 1); 2];
    assert_eq!(
        replay(4, 2, 0, &narrow, greedy),
        Score {
            matched: 2,
            reunion: Some(2),
            deviation: 2,
            changed: 2,
        }
    );
    assert_eq!(
        replay(4, 2, 0, &narrow, wait),
        Score {
            matched: 1,
            reunion: None,
            deviation: 0,
            changed: 0,
        }
    );
    assert_eq!(
        replay(8, 2, 0, &narrow, ordinary),
        Score {
            matched: 2,
            reunion: None,
            deviation: 0,
            changed: 0,
        }
    );
    let wider = [narrow[0], Offer::new(0, 2, 2)];
    assert_eq!(
        replay(8, 2, 0, &wider, wait),
        Score {
            matched: 2,
            reunion: Some(2),
            deviation: 2,
            changed: 1,
        }
    );
    assert_eq!(
        replay(8, 2, 0, &wider, greedy),
        replay(8, 2, 0, &narrow, greedy)
    );

    let too_late = [Offer::new(1, 2, 2), Offer::new(0, 8, 8)];
    assert_eq!(replay(8, 7, 0, &too_late, greedy).matched, 0);
    let inverted = too_late.map(|m| Offer::new(8 - m.high, 8 - m.share, 8 - m.low));
    assert_eq!(replay(8, 0, 7, &inverted, greedy).matched, 0);
}

const NATIVE: i128 = 1 << 64;

fn native_share(n: i128) -> Share {
    match n {
        0 => Share::NOTHING,
        NATIVE => Share::ALL,
        _ => Share::of(n as u64, (NATIVE - n) as u64).unwrap(),
    }
}

fn native_step(a: i128, share: i128) -> (i128, i128) {
    let share_native = native_share(share);
    assert_eq!(share_native.numerator(), share as u128);
    let (paid, carry) = Credit::from_bits(a as u64).grant(1, share_native);
    let got = (i128::from(paid), i128::from(carry.bits()));
    assert_eq!(got, grant(a, share, NATIVE));
    got
}

#[test]
fn mirrors_native_grants_through_restart() {
    let d = NATIVE;
    let h = d / 2;
    let half = Offer::new(0, h, d);
    let almost_all = Offer::new(d - 1, d - 1, d);
    let one = Offer::new(0, 1, 1);
    for (a, b, menu, share) in [
        (h, 0, half, 0),
        (0, h, half, d),
        (d - 1, d - 2, one, 0),
        (0, 1, almost_all, d),
    ] {
        assert_eq!(mirror(a, b, d, menu), Some(share));
        let expected = native_step(b, menu.share);
        assert_eq!(native_step(a, share), expected);
        assert_ne!(native_step(a, menu.share).0, expected.0);

        let checkpoint = (expected.1 as u64).to_le_bytes();
        let mut revived = Credit::from_bits(u64::from_le_bytes(checkpoint));
        let mut comparator = expected.1;
        for offer in [0, h, d, 1, d - 1] {
            let (paid, after) = native_step(comparator, offer);
            let (actual, next) = revived.grant(1, native_share(offer));
            assert_eq!((i128::from(actual), i128::from(next.bits())), (paid, after));
            (revived, comparator) = (next, after);
        }
    }

    let (mut a, mut b) = (d - 3, d - 5);
    for _ in 0..2 {
        let share = mirror(a, b, d, one).unwrap();
        let (paid_a, next_a) = native_step(a, share);
        let (paid_b, next_b) = native_step(b, one.share);
        assert_eq!((share, paid_a, paid_b), (0, 0, 0));
        (a, b) = (next_a, next_b);
    }
    assert_eq!((a, b), (d - 3, d - 3));
    assert_eq!(native_step(a, 3), (1, 0));
    for (a, b) in [(d - 1, 0), (0, d - 1)] {
        let locked = Offer::new(1, 1, 1);
        assert_eq!(mirror(a, b, d, locked), None);
        assert_ne!(
            native_step(a, locked.share).0,
            native_step(b, locked.share).0
        );
    }
    assert_eq!(mirror(d - 1, d - 1, d, one), Some(1));
    assert_eq!(native_step(d - 1, 1), (1, 0)); // Equality pays A.
}
