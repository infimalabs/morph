//! Price an optional offset from the same held sample, not a second sample.
use super::{Chart, HOME, N, Request};
use morph::paid_read::{ReadValue, price_read};

#[path = "refinement_audit.rs"]
pub(super) mod audit;

const BAND_LO: u64 = 1792;
const BAND_HI: u64 = 1920;
const WINDOW_LO: u64 = 1856;
const WINDOW: Request = Request::Alarm(WINDOW_LO, BAND_HI);
const ALIGNED: Request = Request::Alarm(BAND_LO, BAND_HI);
const DEADLINE: u8 = 1;
const DELAYS: [u8; 2] = [1, 2];
const FEE: u64 = 3;
const MISS: u64 = 8;
const WRONG: u64 = 24;
const TAG: [u8; 2] = [7, 0]; // epoch, chart

// Wire: [epoch, chart, half, band], then optional [epoch, chart, offset].
#[derive(Clone, Copy)]
struct Prefix([u8; 4]);

impl Prefix {
    fn support(self, chart: &Chart<'_>) -> std::ops::Range<u64> {
        chart.support(&self.0[2..]).unwrap()
    }

    fn open(self, chart: &Chart<'_>, (arrived, reply): (u8, [u8; 3])) -> Option<u64> {
        if arrived > DEADLINE || self.0[..2] != reply[..2] {
            return None;
        }
        chart
            .support(&[self.0[2], self.0[3], reply[2]])
            .map(|point| point.start)
    }
}

fn capture(chart: &Chart<'_>, x: u64, tag: [u8; 2]) -> (Prefix, [u8; 3]) {
    let [h, b, d] = chart.encode(x).unwrap();
    let [epoch, view] = tag;
    (Prefix([epoch, view, h, b]), [epoch, view, d])
}

fn price(band: std::ops::Range<u64>, query: Request, issued_at: u8, fee: u64) -> (ReadValue, u64) {
    let Request::Alarm(lo, hi) = query else {
        unreachable!("this fixture prices only binary alarms")
    };
    // Same number of worlds per code and delay. Count the two alarm
    // classes by interval overlap, without opening the source sample.
    let codes = band.end - band.start;
    let yes = band.end.min(hi).saturating_sub(band.start.max(lo));
    let no = codes - yes;
    let timely = DELAYS
        .into_iter()
        .filter(|&delay| issued_at + delay <= DEADLINE)
        .count() as u64;
    let late = DELAYS.len() as u64 - timely;
    let loss = |n, y| [(n + y) * MISS, y * WRONG, n * WRONG];
    let joint = [
        loss(late * no, late * yes),
        loss(timely * no, 0),
        loss(0, timely * yes),
    ];
    let mass = codes * DELAYS.len() as u64;
    (price_read(&joint, mass, fee).unwrap(), mass)
}

#[derive(Clone, Copy)]
enum Mode {
    Coarse,
    Full(u64),
    Staged(u64),
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    prefix: usize,
    request: usize,
    suffix: usize,
    attempts: usize,
    misses: usize,
    fees: u64,
}

fn decide(
    chart: &Chart<'_>,
    prefix: Prefix,
    query: Request,
    issued_at: u8,
    receipt: impl FnOnce([u8; 2]) -> (u8, [u8; 3]),
    mode: Mode,
    bill: &mut Bill,
) -> Option<u64> {
    bill.prefix += prefix.0.len();
    let band = prefix.support(chart);
    let held = query.answer(band.clone());
    let charge = if issued_at > DEADLINE {
        None
    } else {
        match mode {
            Mode::Coarse => None,
            Mode::Full(fee) => Some(fee),
            Mode::Staged(fee) if held.is_none() && price(band, query, issued_at, fee).0.buy => {
                Some(fee)
            }
            Mode::Staged(_) => None,
        }
    };
    let answer = if let Some(fee) = charge {
        let tag = [prefix.0[0], prefix.0[1]];
        bill.request += tag.len();
        bill.attempts += 1;
        bill.fees += fee;
        let reply = receipt(tag);
        bill.suffix += reply.1.len(); // charge even late bytes through drain
        prefix
            .open(chart, reply)
            .and_then(|x| query.answer(x..x + 1))
            .or(held)
    } else {
        held
    };
    bill.misses += usize::from(answer.is_none());
    answer
}

fn compare(chart: &Chart<'_>, fee: u64) -> [Bill; 3] {
    [Mode::Coarse, Mode::Full(fee), Mode::Staged(fee)].map(|mode| {
        let mut bill = Bill::default();
        for (query, lo) in [(ALIGNED, BAND_LO), (WINDOW, WINDOW_LO)] {
            for x in BAND_LO..BAND_HI {
                let (prefix, suffix) = capture(chart, x, TAG);
                assert_eq!(
                    HOME.answer(prefix.support(chart)),
                    Some(u64::from(x >= N / 2))
                );
                for delay in DELAYS {
                    let actual = decide(
                        chart,
                        prefix,
                        query,
                        0,
                        |tag| {
                            assert_eq!(tag, TAG);
                            (delay, suffix)
                        },
                        mode,
                        &mut bill,
                    );
                    if let Some(answer) = actual {
                        assert_eq!(answer, u64::from(x >= lo));
                    }
                }
            }
        }
        bill
    })
}

pub(super) fn run(chart: &Chart<'_>) {
    let (prefix, _) = capture(chart, WINDOW_LO - 1, TAG);
    let (valuation, mass) = price(prefix.support(chart), WINDOW, 0, FEE);
    println!(
        "Staged window: stop={}/{mass}, after offset={}/{mass}, fee={FEE}, buy={}",
        valuation.stop, valuation.informed, valuation.buy
    );
    for fee in [FEE, FEE + 1] {
        for (mode, bill) in ["coarse", "full", "staged"]
            .into_iter()
            .zip(compare(chart, fee))
        {
            println!(
                "fee={fee} {mode}: bytes prefix/request/suffix={}/{}/{}, attempts={}, misses={}, fees={}",
                bill.prefix, bill.request, bill.suffix, bill.attempts, bill.misses, bill.fees
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BANDS, Ends};

    #[test]
    fn staged_alarm_prices_the_joint_receipt_table() {
        let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
        let chart = ends.view();
        let (prefix, _) = capture(&chart, WINDOW_LO - 1, TAG);
        assert_eq!(prefix.support(&chart), BAND_LO..BAND_HI);
        // Enumerate terminal actions independently against literal worlds.
        let risk = |actions: [usize; 3]| {
            (BAND_LO..BAND_HI)
                .flat_map(|x| [(x, 1), (x, 2)])
                .map(|(x, delay)| {
                    let yes = usize::from(x >= WINDOW_LO);
                    match actions[if delay == 2 { 0 } else { yes + 1 }] {
                        0 => MISS,
                        a if a == yes + 1 => 0,
                        _ => WRONG,
                    }
                })
                .sum::<u64>()
        };
        let stop = (0..3).map(|a| risk([a; 3])).min().unwrap();
        let informed = (0..27)
            .map(|i| risk([i % 3, i / 3 % 3, i / 9]))
            .min()
            .unwrap();
        for (fee, buy) in [(3, true), (4, false), (5, false)] {
            assert_eq!(
                price(prefix.support(&chart), WINDOW, 0, fee),
                (
                    ReadValue {
                        stop,
                        informed,
                        buy
                    },
                    256
                )
            );
        }
        let [coarse, full, staged] = compare(&chart, FEE);
        assert_eq!((coarse.misses, full.misses, staged.misses), (256, 128, 128));
        assert_eq!(
            (coarse.attempts, full.attempts, staged.attempts),
            (0, 512, 256)
        );
        assert_eq!(
            (staged.prefix, staged.request, staged.suffix, staged.fees),
            (2048, 512, 768, 768)
        );
        let [coarse, full, staged] = compare(&chart, FEE + 1);
        assert_eq!(staged, coarse);
        assert!(coarse.misses as u64 * MISS < full.misses as u64 * MISS + full.fees);
    }

    #[test]
    fn staged_alarm_never_substitutes_a_fresh_sample_or_chart() {
        let ends = Ends::new(N / 2, [[0.5; BANDS / 2]; 2]);
        let chart = ends.view();
        let other = Ends::new(N / 2, [[0.6; BANDS / 2]; 2]);
        let (prefix, offset) = capture(&chart, WINDOW_LO - 1, TAG);
        let (_, fresh) = capture(&chart, WINDOW_LO, [TAG[0] + 1, TAG[1]]);
        let (_, changed) = capture(&other.view(), WINDOW_LO - 1, [TAG[0], TAG[1] + 1]);
        assert_eq!(WINDOW.answer(prefix.support(&chart)), None);
        assert!(chart.reframe(&prefix.0[2..], &other.view()).is_none());
        for (reply, expected) in [
            ((1, offset), Some(0)),
            ((2, offset), None),
            ((1, fresh), None),
            ((1, changed), None),
        ] {
            let mut bill = Bill::default();
            assert_eq!(
                decide(
                    &chart,
                    prefix,
                    WINDOW,
                    0,
                    |_| reply,
                    Mode::Staged(FEE),
                    &mut bill
                ),
                expected
            );
            assert_eq!(
                (bill.attempts, bill.misses, bill.fees),
                (1, usize::from(expected.is_none()), FEE)
            );
        }
        let mut bill = Bill::default();
        let no_read = |_| panic!("the staged reader cannot issue here");
        for issued_at in [1, 2] {
            assert_eq!(
                decide(
                    &chart,
                    prefix,
                    WINDOW,
                    issued_at,
                    no_read,
                    Mode::Staged(0),
                    &mut bill
                ),
                None
            );
        }
        assert_eq!(
            decide(
                &chart,
                prefix,
                ALIGNED,
                0,
                no_read,
                Mode::Staged(FEE),
                &mut bill
            ),
            Some(1)
        );
    }
}
