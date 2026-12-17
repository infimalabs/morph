//! Crossing of the joint bill with the lower envelope of the target-only bills.
use super::{ARMS, READ_PRICE_DENOMINATOR};

#[derive(Clone, Copy)]
pub(super) struct Bill {
    pub loss: u64,
    pub reads: u64,
}

impl Bill {
    fn cost(self, num: u64, den: u64) -> u128 {
        u128::from(den) * u128::from(self.loss) + u128::from(num) * u128::from(self.reads)
    }
}

pub(super) fn report(plain: [Bill; 4], joint: Bill) -> usize {
    let fixed = (0..4)
        .min_by_key(|&i| plain[i].cost(1, READ_PRICE_DENOMINATOR))
        .unwrap();
    // On each of these tapes joint buys strictly more scalars even after initialization.
    // At equal or lower plain loss, there is no interval of strictly advantageous prices.
    let crossings = plain.map(|b| {
        assert!(joint.reads > b.reads);
        (b.loss.saturating_sub(joint.loss), joint.reads - b.reads)
    });
    let frontier = (0..4)
        .min_by(|&i, &j| {
            let (a, b) = crossings[i];
            let (c, d) = crossings[j];
            (u128::from(a) * u128::from(d)).cmp(&(u128::from(c) * u128::from(b)))
        })
        .unwrap();
    let (n, d) = crossings[frontier];
    let best_cost = |num, den| plain.iter().map(|x| x.cost(num, den)).min().unwrap();
    assert!(best_cost(n, d) <= joint.cost(n, d));
    if n > 0 {
        assert_eq!(best_cost(n, d), joint.cost(n, d));
        assert!(joint.cost(2 * n - 1, 2 * d) < best_cost(2 * n - 1, 2 * d));
    }
    assert!(joint.cost(2 * n + 1, 2 * d) > best_cost(2 * n + 1, 2 * d));
    let (a, b) = crossings[fixed];
    println!(
        "  At 1/{READ_PRICE_DENOMINATOR}: best nonjoint = {}. End of strict joint savings: pairwise {a}/{b} = {:.6}; against all nonjoint {n}/{d} = {:.6} ({}). Zero means joint does not win at zero price.",
        ARMS[fixed].name(),
        a as f64 / b as f64,
        n as f64 / d as f64,
        ARMS[frontier].name()
    );
    fixed
}
