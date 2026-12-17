//! Example-only notice decisions and a matched comparison. The host owns delivery.
use super::balance::Balance;
use std::num::NonZeroUsize;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Schedule {
    Hold,
    Every(NonZeroUsize),
    Priced,
}

impl Schedule {
    /// A recommendation at the host's boundary; neither commits nor clears debt.
    pub(crate) fn due(self, boundary: usize, debt: &Balance, price: u128) -> bool {
        match self {
            Self::Hold => false,
            Self::Every(width) => boundary.is_multiple_of(width.get()),
            Self::Priced => debt.due(price),
        }
    }
}

/// All three inputs refer to the same service; loss and price use the same unit.
pub(crate) fn bill(loss: u128, sends: usize, price: u128) -> u128 {
    (sends as u128)
        .checked_mul(price)
        .and_then(|delivery| loss.checked_add(delivery))
        .expect("notice bill out of range")
}

/// Score a fresh run of every schedule on the same input. Holding is eligible;
/// ties favor holding, then the first listed width. The gap is signed, not a ratio.
pub(crate) fn compare(
    prices: &[u64],
    widths: impl Clone + Iterator<Item = NonZeroUsize>,
    unit: &str,
    quanta_per_unit: std::num::NonZeroU128,
    caller_settings: usize,
    mut run: impl FnMut(u64, Schedule) -> u128,
) {
    let scale = quanta_per_unit.get() as f64;
    println!(
        "Prices and bills in {unit}; caller-set numbers: {caller_settings}. Fixed comparisons use exact integers, display rounded."
    );
    println!("notice price | priced | hold | best fixed afterwards | signed gap");
    let mut worst = None;
    for &price in prices {
        let chosen = run(price, Schedule::Priced);
        let held = run(price, Schedule::Hold);
        let (mut best, mut winner) = (held, Schedule::Hold);
        for width in widths.clone() {
            let fixed = Schedule::Every(width);
            let cost = run(price, fixed);
            if cost < best {
                (best, winner) = (cost, fixed);
            }
        }
        let gap = i128::try_from(chosen).expect("signed bill range")
            - i128::try_from(best).expect("signed bill range");
        println!(
            "{price} | {:.2} | {:.2} | {:.2} {winner:?} | {:+.2}",
            chosen as f64 / scale,
            held as f64 / scale,
            best as f64 / scale,
            gap as f64 / scale
        );
        if worst.is_none_or(|(_, high)| gap > high) {
            worst = Some((price, gap));
        }
    }
    if let Some((price, gap)) = worst {
        println!(
            "Worst gap to best fixed afterwards: {:+.2} {unit} at price {price}",
            gap as f64 / scale
        );
    }
}
