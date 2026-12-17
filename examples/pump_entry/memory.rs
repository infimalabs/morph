//! Can one noisy reading reveal which of two pulses was written before a common drive?
use super::tick;

#[allow(dead_code)]
#[path = "../day_ahead/week.rs"]
mod week;
const DELAYS: [usize; 4] = [1, 4, 8, 16];
const ERRORS: [i64; 2] = [1, 128];
type Twins = [Option<f64>; 2];

// The meter rounds the represented state, then adds an unknown integer error.
// Leave headroom for exact integer endpoints and reject rather than saturate.
fn center(x: f64) -> Option<i64> {
    let ticks = (x * 1024.0).round_ties_even();
    (ticks.abs() < (1_u64 << 52) as f64).then_some(ticks as i64)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Read {
    Separate,
    Overlap,
    Refused,
    OutOfRange,
}

fn read(pair: Twins, error: i64) -> Read {
    let [Some(a), Some(b)] = pair else {
        return Read::Refused;
    };
    match [center(a), center(b)] {
        [Some(x), Some(y)] if x.abs_diff(y) > (2 * error) as u64 => Read::Separate,
        [Some(_), Some(_)] => Read::Overlap,
        _ => Read::OutOfRange,
    }
}

// Ordinary two-hypothesis decoder. The bit is not an input. Rebuild both predicted
// replies from the public alternatives; test every observation allowed in either world.
fn check_decoder(predicted: Twins, actual: Twins, error: i64) {
    let [Some(a), Some(b)] = predicted.map(|x| x.and_then(center)) else {
        return;
    };
    let mut always_unique = true;
    for (bit, x) in actual.into_iter().enumerate() {
        let tick = x.and_then(center).unwrap();
        for y in tick - error..=tick + error {
            let fits = [a, b].map(|v| v.abs_diff(y) <= error as u64);
            assert!(fits[bit]);
            always_unique &= !fits[1 - bit];
        }
    }
    assert_eq!(always_unique, read(actual, error) == Read::Separate);
}

#[derive(Default, Debug)]
struct Counts {
    separate: usize,
    overlap: usize,
    refused: usize,
    range: usize,
    // Nonexclusive: bit-identical finite states; separate now after earlier overlap.
    identical: usize,
    regained: usize,
    // Perfectly read last charge, same-clock parity, and separately delivered write latch.
    ordinary: [usize; 3],
}

fn replay(
    start: f64,
    writes: [f64; 2],
    suffix: &[f64],
    reverse: bool,
    counts: &mut [Counts; 2],
) -> Twins {
    let commands =
        (0..suffix.len()).map(|i| suffix[if reverse { suffix.len() - 1 - i } else { i }]);
    let mut pair = writes.map(|q| tick(start, q));
    let mut was_ambiguous = [false; 2];
    for q in commands.clone() {
        for (seen, error) in was_ambiguous.iter_mut().zip(ERRORS) {
            *seen |= read(pair, error) == Read::Overlap;
        }
        pair = pair.map(|state| state.and_then(|x| tick(x, q)));
    }
    let predicted = writes.map(|q| commands.clone().try_fold(tick(start, q)?, tick));
    assert_eq!(predicted, pair);
    let [left, right] = writes.map(|pulse| {
        commands.clone().fold(
            (pulse, false, pulse == writes[1]),
            |(_, parity, latch), q| (q, !parity, latch),
        )
    });
    for ((c, error), seen) in counts.iter_mut().zip(ERRORS).zip(was_ambiguous) {
        match read(pair, error) {
            Read::Separate => {
                c.separate += 1;
                c.regained += usize::from(seen);
            }
            Read::Overlap => c.overlap += 1,
            Read::Refused => c.refused += 1,
            Read::OutOfRange => c.range += 1,
        }
        if let [Some(x), Some(y)] = pair {
            c.identical += usize::from(x.to_bits() == y.to_bits());
        }
        for (n, differs) in
            c.ordinary
                .iter_mut()
                .zip([left.0 != right.0, left.1 != right.1, left.2 != right.2])
        {
            *n += usize::from(differs);
        }
        check_decoder(predicted, pair, error);
    }
    pair
}

fn controls() {
    let q = 2.0_f64.cbrt();
    for (name, start, writes, hold) in [
        ("basin", 0.5, [2.0, 0.0], 2.0),
        ("transient", 1.0, [0.0, 2.0], 0.0),
        ("cycle", 0.0, [q, 2.0 * q / 3.0], q),
    ] {
        for lag in [0, 1, 2, 4, 8, 16] {
            let pair = replay(
                start,
                writes,
                &[hold; 16][..lag],
                false,
                &mut Default::default(),
            );
            let result = ERRORS.map(|e| read(pair, e));
            println!("{name:9} lag={lag:2} x={pair:?} read={result:?}");
            if name == "transient" && lag == 16 {
                assert_eq!(result, [Read::Overlap; 2]);
                assert_eq!(pair.map(|x| x.and_then(center)), [Some(1024); 2]);
            } else if name != "transient" || lag == 0 {
                assert_eq!(result, [Read::Separate; 2]);
            }
        }
    }
}

pub(super) fn print(path: Option<&std::path::Path>) -> std::io::Result<()> {
    let Some(path) = path else {
        controls();
        return Ok(());
    };
    let rows = week::load(path)?;
    if rows.len() != 7 * week::DAY {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "pump memory requires seven days of one-minute counts",
        ));
    }
    controls();
    println!("Caller-supplied minute counts: {}", path.display());
    let mut rows = rows[2 * week::DAY..].iter();
    let mut totals: [[[[Counts; 2]; 2]; 4]; 5] = Default::default();
    for day in &mut totals {
        for _ in 0..1440 / 16 {
            let window: [f64; 16] = std::array::from_fn(|_| (rows.next().unwrap()[0] % 4) as f64);
            for (lag, orders) in DELAYS.into_iter().zip(day.iter_mut()) {
                for (reverse, counts) in [false, true].into_iter().zip(orders) {
                    replay(1.0, [0.0, 2.0], &window[..lag], reverse, counts);
                }
            }
        }
    }
    assert!(rows.next().is_none());
    println!(
        "90 paired windows/day; error in 1/1024 units. Identical and regained are subsets, not extra cases."
    );
    for (d, day) in totals.iter().enumerate() {
        for (lag, orders) in DELAYS.into_iter().zip(day) {
            for (order, counts) in ["time", "reverse"].into_iter().zip(orders) {
                for (e, c) in ERRORS.into_iter().zip(counts) {
                    assert_eq!(c.separate + c.overlap + c.refused + c.range, 90);
                    println!("day={} lag={lag} {order} ±{e}: {c:?}", d + 3);
                }
            }
        }
    }
    println!(
        "ordinary = certified by latest charge / clock parity / write-aware latch. Only the last stores and delivers the write bit, independently of pump survival."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touching_reply_intervals_share_the_midpoint() {
        for (distance, expected) in [
            (255, Read::Overlap),
            (256, Read::Overlap),
            (257, Read::Separate),
        ] {
            let worlds = [Some(0.0), Some(f64::from(distance) / 1024.0)];
            assert_eq!(read(worlds, 128), expected);
            check_decoder(worlds, worlds, 128);
        }
    }

    #[test]
    fn a_missing_read_is_not_a_decoded_write() {
        assert_eq!(read([tick(1.0, 3.0), Some(0.0)], 1), Read::Refused);
        assert_eq!(
            read([Some(2.0_f64.powi(42)), Some(0.0)], 1),
            Read::OutOfRange
        );
    }
}
