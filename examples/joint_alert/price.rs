//! Crossing of the joint bill with the lower envelope of the target-only bills.
use super::{ARMS, READ_PRICE_DENOMINATOR};
use morph::price::{Alternative, Price, select, support};
use std::num::NonZeroU64;

#[derive(Clone, Copy)]
pub(super) struct Bill {
    pub loss: u64,
    pub reads: u64,
}

impl Bill {
    fn quote(self) -> Alternative {
        Alternative::Ready {
            benefit: u64::MAX - self.loss,
            units: self.reads,
        }
    }

    fn cost(self, num: u64, den: u64) -> u128 {
        u128::from(den) * u128::from(self.loss) + u128::from(num) * u128::from(self.reads)
    }
}

pub(super) fn report(plain: [Bill; 4], joint: Bill) -> usize {
    let [a, b, c, d] = plain.map(Bill::quote);
    let menu = [a, b, c, d, joint.quote()];
    let price = Price {
        points: 1,
        units: NonZeroU64::new(READ_PRICE_DENOMINATOR).unwrap(),
    };
    let fixed = select(&menu[..4], price).unwrap().index;
    // Every rival has a shallower cost line. If joint is never optimal,
    // keep reporting the first rival that prevents strict savings at zero.
    assert!(plain.iter().all(|b| joint.reads > b.reads));
    let (n, frontier) = match support(&menu, 4).unwrap() {
        Some(range) => {
            let end = range.upper.unwrap();
            assert!(!range.strict(end.price));
            (plain[end.owner].loss - joint.loss, end.owner)
        }
        None => (0, plain.iter().position(|b| b.loss <= joint.loss).unwrap()),
    };
    let d = joint.reads - plain[frontier].reads;
    let best_cost = |num, den| plain.iter().map(|x| x.cost(num, den)).min().unwrap();
    assert!(best_cost(n, d) <= joint.cost(n, d));
    if n > 0 {
        assert_eq!(best_cost(n, d), joint.cost(n, d));
        assert!(joint.cost(2 * n - 1, 2 * d) < best_cost(2 * n - 1, 2 * d));
    }
    assert!(joint.cost(2 * n + 1, 2 * d) > best_cost(2 * n + 1, 2 * d));
    let pair = support(&[menu[fixed], menu[4]], 1).unwrap();
    let a = pair.map_or(0, |range| range.upper.unwrap().price.points);
    let b = joint.reads - plain[fixed].reads;
    println!(
        "  At 1/{READ_PRICE_DENOMINATOR}: best nonjoint = {}. End of strict joint savings: pairwise {a}/{b} = {:.6}; against all nonjoint {n}/{d} = {:.6} ({}). Zero means joint does not win at zero price.",
        ARMS[fixed].name(),
        a as f64 / b as f64,
        n as f64 / d as f64,
        ARMS[frontier].name()
    );
    fixed
}
