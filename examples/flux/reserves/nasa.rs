//! Select one fixed reserve on July 1–7; score the four frozen arms on July 8–14.
use super::{FixedReference, Score, daily, fixed_run, integers, lookback};
use crate::trials::recording;

pub(super) mod study {
    pub(crate) const TRAIN: &str = crate::trials::recording::JULY[0];
    pub(crate) const HOLDOUT: &str = crate::trials::recording::JULY[1];
    pub(crate) const FIVE: [u64; 5] = [7, 10, 15, 20, 24];
    pub(crate) const WIDE: [u64; 97] = super::integers(0);
    pub(crate) const DELAYS: [u64; 4] = [0, 1, 3, 10];
    pub(crate) const PRICES: [u64; 4] = [0, 1, 4, 16];
}
use study::{DELAYS, FIVE, HOLDOUT, PRICES, TRAIN, WIDE};

// One reserve for all 16 cases, smaller on a tie. The selector never sees the second week.
pub(super) fn select(training: &[u64]) -> (u64, u128) {
    let mut fixed = FixedReference::new(&WIDE);
    for warm in DELAYS {
        let runs = WIDE.map(|reserve| fixed_run(training, warm, reserve));
        for price in PRICES {
            fixed.add(&runs, price);
        }
    }
    fixed.best_single()
}

fn cases(jobs: &[u64], reserve: u64) -> impl Iterator<Item = (u64, u64, [Score; 4])> {
    DELAYS.into_iter().flat_map(move |warm| {
        let fixed = fixed_run(jobs, warm, reserve);
        PRICES.map(|price| {
            let policies = [
                Score::new(fixed, price, 0),
                lookback(jobs, warm, price, &FIVE),
                daily(jobs, warm, price, &WIDE),
                lookback(jobs, warm, price, &WIDE),
            ];
            (warm, price, policies)
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Margin {
    saved: u128,
    extra: usize,
}

impl Margin {
    fn lower_rate_than(self, other: Self) -> bool {
        // The frozen week's bills and counts fit the exact cross-products.
        self.saved * (other.extra as u128) < other.saved * (self.extra as u128)
    }
}

fn margins(
    [fixed, _, daily, look]: [u128; 4],
    [fixed_steps, _, daily_steps, look_steps]: [usize; 4],
) -> [Margin; 2] {
    [
        Margin {
            saved: fixed - look,
            extra: look_steps - fixed_steps,
        },
        Margin {
            saved: daily - look,
            extra: look_steps - daily_steps,
        },
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Limit {
    delay: u64,
    price: u64,
    margin: Margin,
}

#[derive(Default)]
struct Totals {
    bills: [u128; 4],
    steps: [usize; 4],
    minimum: [Option<Limit>; 2],
}

impl Totals {
    fn add(&mut self, delay: u64, price: u64, bills: [u128; 4], steps: [usize; 4]) -> [Margin; 2] {
        for ((bill, steps), (case_bill, case_steps)) in self
            .bills
            .iter_mut()
            .zip(&mut self.steps)
            .zip(bills.into_iter().zip(steps))
        {
            *bill += case_bill;
            *steps += case_steps;
        }
        let matched = margins(bills, steps);
        for (best, margin) in self.minimum.iter_mut().zip(matched) {
            if best.is_none_or(|old| margin.lower_rate_than(old.margin)) {
                *best = Some(Limit {
                    delay,
                    price,
                    margin,
                });
            }
        }
        matched
    }
}

fn row(
    label: std::fmt::Arguments<'_>,
    [fixed, five, daily, look]: [u128; 4],
    [f_step, s_step, d_step, l_step]: [usize; 4],
    [f, d]: [Margin; 2],
) {
    println!(
        "{label} | {fixed} | {five} | {daily} | {look} | {f_step} | {s_step} | {d_step} | {l_step} | {} | {} | {} | {}",
        f.extra, f.saved, d.extra, d.saved
    );
}

pub(crate) fn print() -> Result<(), String> {
    let training = recording::counts(TRAIN)?;
    let jobs = recording::counts(HOLDOUT)?;
    let (reserve, training_bill) = select(&training);
    println!("July 1–7: one fixed reserve {reserve} selected on pooled bill {training_bill}.");
    println!("July 8–14: restart; day one at 15 spare. Score through drain, no final retirement.");
    println!(
        "delay | move price | fixed {reserve} | five lookback | wide daily | wide lookback | fixed updates | five updates | daily updates | lookback updates | extra vs fixed | saved vs fixed | extra vs daily | saved vs daily"
    );
    let mut totals = Totals::default();
    for (warm, price, scores) in cases(&jobs, reserve) {
        let bills = scores.map(|s| s.bill);
        let steps = scores.map(|s| s.shadow_steps);
        let matched = totals.add(warm, price, bills, steps);
        row(format_args!("{warm} | {price}"), bills, steps, matched);
    }
    let pooled = margins(totals.bills, totals.steps);
    row(format_args!("total"), totals.bills, totals.steps, pooled);

    println!("\nBreak-even sensitivity: modeled bill units per extra shadow update, not CPU time.");
    let comparators = ["fixed", "wide daily"];
    for ((name, limit), pooled) in comparators.into_iter().zip(totals.minimum).zip(pooled) {
        let Limit {
            delay,
            price,
            margin: Margin { saved, extra },
        } = limit.unwrap();
        println!(
            "Lookback vs {name}: all-scenario threshold {saved}/{extra} (delay {delay}, move price {price}); pooled break-even {}/{}.",
            pooled.saved, pooled.extra
        );
    }
    println!(
        "With a common price strictly below the all-scenario threshold, lookback saves in every case. Equality ties the limiting case. At the pooled rate the totals tie."
    );
    println!(
        "A common price is a sensitivity assumption, not a host adoption rule. The incremental selector cost must be below the modeled service saving. The selectors need not cost the same per update."
    );
    println!(
        "Modeled service bills exclude selector computation and final retirement. The 16 scenarios share one arrival stream."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the two prepared NASA July recordings"]
    fn july_receipts_match_the_frozen_grid_and_hold_15_control() {
        let training = recording::counts(TRAIN).unwrap();
        let holdout = recording::counts(HOLDOUT).unwrap();
        assert_eq!(
            (training.len(), training.iter().sum::<u64>()),
            (10080, 567783)
        );
        assert_eq!(
            (holdout.len(), holdout.iter().sum::<u64>()),
            (10080, 538248)
        );
        let (reserve, bill) = select(&training);
        assert_eq!((reserve, bill), (76, 13814778));

        // Columns: fixed 76, historical five lookback, wide daily, wide lookback,
        // and the independent unattended replay's hold-15 bill. Rows in (delay, price) order.
        let expected = [
            [818331, 829525, 778528, 720949, 879016],
            [822655, 852019, 801069, 724064, 907738],
            [835627, 918514, 825409, 739620, 993904],
            [887515, 1180886, 895498, 786123, 1338568],
            [829224, 867081, 806909, 726598, 928828],
            [834748, 894229, 816380, 730137, 963250],
            [851320, 975270, 842506, 748099, 1066516],
            [917608, 1294767, 923104, 805798, 1479580],
            [856467, 987983, 846181, 756432, 1072402],
            [864575, 1023705, 854713, 761831, 1116377],
            [888899, 1131021, 883490, 785925, 1248302],
            [986195, 1556148, 1000688, 873101, 1776002],
            [1017552, 1547611, 1009656, 907675, 1699306],
            [1031489, 1601897, 1019656, 915449, 1763384],
            [1073300, 1764755, 1049622, 951271, 1955618],
            [1240544, 2416187, 1209821, 1121937, 2724554],
        ];
        let held = DELAYS.map(|warm| fixed_run(&holdout, warm, 15));
        let mut replay = cases(&holdout, reserve);
        let mut totals = Totals::default();
        for (i, row) in expected.into_iter().enumerate() {
            let (warm, price, scores) = replay.next().unwrap();
            assert_eq!((warm, price), (DELAYS[i / 4], PRICES[i % 4]));
            let bills = scores.map(|s| s.bill);
            let steps = scores.map(|s| s.shadow_steps);
            let [fixed, five, daily, look] = bills;
            let start = Score::new(held[i / 4], price, 0).bill;
            assert_eq!([fixed, five, daily, look, start], row, "{warm}/{price}");
            totals.add(warm, price, bills, steps);
        }
        assert!(replay.next().is_none());
        assert_eq!(totals.steps, [0, 1_773_904, 13_409_280, 16_610_192]);
        assert_eq!(
            totals.minimum,
            [
                Some(Limit {
                    delay: 0,
                    price: 4,
                    margin: Margin {
                        saved: 96_007,
                        extra: 1_038_137,
                    },
                }),
                Some(Limit {
                    delay: 0,
                    price: 0,
                    margin: Margin {
                        saved: 57_579,
                        extra: 200_057,
                    },
                }),
            ]
        );
        assert_eq!(
            margins(totals.bills, totals.steps),
            [
                Margin {
                    saved: 1_701_040,
                    extra: 16_610_192,
                },
                Margin {
                    saved: 1_508_221,
                    extra: 3_200_912,
                },
            ]
        );
    }
}
