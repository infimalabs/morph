//! Move the same steps to different minutes, keeping the first and last fixed.
use super::change_grid::{ENDS, Sums, add, starts};
use crate::{Change, Week};

// Only the cut positions are floating point. Every realized plan and bill is integer.
const RATIOS: [(&str, f64); 4] = [
    ("5/4", 1.25),
    ("plastic", morph::ring::Plastic::RHO),
    ("3/2", 1.5),
    ("golden", morph::ring::Golden::PHI),
];

fn offsets<const N: usize>(last: usize, ratio: f64) -> [usize; N] {
    let (mut sum, mut weight) = (0.0, 1.0);
    let cumulative: [f64; N] = std::array::from_fn(|_| {
        let previous = sum;
        sum += weight;
        weight *= ratio;
        previous
    });
    let times = cumulative.map(|x| (last as f64 * x / cumulative[N - 1]).round() as usize);
    assert!(times.windows(2).all(|p| p[0] < p[1]));
    times
}

fn price<const N: usize>(weeks: &[Week], up: bool, times: [usize; N]) -> Sums {
    let from = if up { ENDS.0 } else { ENDS.1 };
    let mut sums = Sums::default();
    for at in starts() {
        let plan: [Change; N] = std::array::from_fn(|i| {
            let done = (i + 1) as u64 * ((ENDS.1 - ENDS.0) / N as u64);
            (at + times[i], if up { from + done } else { from - done })
        });
        for week in weeks {
            add(&mut sums, week.price(from, &plan));
        }
    }
    sums
}

// Counts by ratio, order, span, and comparison (even, 5/4, 3/2).
#[derive(Default)]
pub(super) struct Counts([[[[usize; 3]; 2]; 2]; RATIOS.len()]);

impl Counts {
    pub(super) fn show(&self) {
        println!("spacing wins: ratio order span under-even under-5/4 under-3/2");
        for ((name, _), orders) in RATIOS.iter().zip(&self.0) {
            for (order, spans) in ["early", "late"].into_iter().zip(orders) {
                let mut all = [0; 3];
                for (span, &[even, quarter, half]) in [64, 256].into_iter().zip(spans) {
                    println!("spacing wins {name} {order} {span} {even} {quarter} {half}");
                    for (sum, wins) in all.iter_mut().zip([even, quarter, half]) {
                        *sum += wins;
                    }
                }
                let [even, quarter, half] = all;
                println!("spacing wins {name} {order} all {even} {quarter} {half}");
            }
        }
    }
}

pub(super) fn print<const N: usize>(
    weeks: &[Week],
    up: bool,
    span: usize,
    even: Sums,
    counts: &mut Counts,
) {
    let way = if up { "up" } else { "down" };
    let last = (N - 1) * span / N;
    let row = |name: &str, order: &str, times: [usize; N], [p0, p1, p4, p16]: Sums| {
        println!("spacing {way} {span} {N} {name} {order} {p0} {p1} {p4} {p16} | {times:?}");
    };
    row("1", "even", std::array::from_fn(|i| i * span / N), even);
    let prices = RATIOS.map(|(name, ratio)| {
        let early = offsets::<N>(last, ratio);
        let late = std::array::from_fn(|i| last - early[N - 1 - i]);
        [("early", early), ("late", late)].map(|(order, times)| {
            let values = price(weeks, up, times);
            row(name, order, times, values);
            values
        })
    });
    let s = usize::from(span == 256);
    for (ratio, orders) in prices.iter().enumerate() {
        for (o, values) in orders.iter().enumerate() {
            let controls = [&even, &prices[0][o], &prices[2][o]];
            for (j, control) in controls.into_iter().enumerate() {
                counts.0[ratio][o][s][j] +=
                    values.iter().zip(control).filter(|(x, y)| x < y).count();
            }
        }
    }
}
