//! Predict from past fine words, then open independent coarse measurement ports.
use super::{merge, phase, six};

// H(I+A+...+A^5) and H(A^2-A^5), where A is the golden shift.
fn issue([p, q]: [i128; 2], blocks: usize) -> [i128; 2] {
    let mut a = p + q;
    let mut b = q + a;
    let mut forecast = [0; 2];
    for _ in 0..blocks {
        forecast[0] += 8 * a + 12 * b;
        forecast[1] -= 2 * a + 4 * b;
        (a, b) = (5 * a + 8 * b, 8 * a + 13 * b);
    }
    forecast
}

#[derive(Clone, Copy, Debug)]
enum Path {
    Lawful,
    LateMeter,
    HeldStep,
    ChangedLaw,
    Hidden,
}

#[derive(Debug, PartialEq, Eq)]
struct Reading {
    sum: i128,
    mark: Option<i128>,
}

// The instrument samples the physical source on each remaining tick. It does
// not receive the predicted total or contrast. Only granted ports reach the reader.
fn measure<const BLOCKS: usize>(path: Path, seed: [i128; 2], marked: bool) -> Reading {
    let [mut previous, mut last] = seed;
    let invisible = phase(1, -1, 1);
    let mut tick = 2;
    let packets: [_; BLOCKS] = std::array::from_fn(|_| {
        let words = std::array::from_fn::<_, 6, _>(|j| {
            let next = if matches!(path, Path::HeldStep) && tick == 2 {
                last
            } else {
                let value = previous + last + i128::from(matches!(path, Path::ChangedLaw));
                (previous, last) = (last, value);
                value
            };
            tick += 1;
            match path {
                Path::LateMeter => previous,
                Path::Hidden => next + invisible[j],
                _ => next,
            }
        });
        six(&words)
    });
    let packet = merge(&packets);
    Reading {
        sum: packet.sum,
        mark: marked.then_some(packet.contrast[2]),
    }
}

fn compare<const BLOCKS: usize>() {
    let prefix = [2, 3];
    let expected = issue(prefix, BLOCKS);
    for path in [
        Path::Lawful,
        Path::LateMeter,
        Path::HeldStep,
        Path::ChangedLaw,
        Path::Hidden,
    ] {
        for marked in [false, true] {
            let receipt = measure::<BLOCKS>(path, prefix, marked);
            let delta = receipt.mark.map(|v| v - expected[1]);
            println!(
                "width={} issue=1 target=2..={} {path:?}: forecast={expected:?} observed={receipt:?} sum residual={} marked residual={delta:?} scalar reads={}",
                BLOCKS * 6,
                1 + BLOCKS * 6,
                receipt.sum - expected[0],
                3 + usize::from(marked)
            );
        }
    }
}

pub(crate) fn run() {
    println!(
        "Two paid fine samples [2,3]; commit the next block before opening its meter. Buy one integrated sum, optionally one opposite-phase contrast."
    );
    compare::<1>();
    compare::<2>();
    compare::<6>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn residual_can_detect_a_violation_without_identifying_its_cause() {
        fn check<const B: usize>(prefix: [i128; 2]) {
            let forecast = issue(prefix, B);
            let lawful = measure::<B>(Path::Lawful, prefix, true);
            assert_eq!(
                lawful,
                Reading {
                    sum: forecast[0],
                    mark: Some(forecast[1])
                }
            );
            assert_eq!(
                measure::<B>(Path::Lawful, prefix, false),
                measure::<B>(Path::Hidden, prefix, false)
            );
            let hidden = measure::<B>(Path::Hidden, prefix, true);
            assert_eq!(hidden.mark, Some(forecast[1] + 6 * B as i128));
            let late = measure::<B>(Path::LateMeter, prefix, true);
            assert_eq!(late, measure::<B>(Path::HeldStep, prefix, true));
            assert_ne!(late.sum, forecast[0]);
            assert_ne!(
                measure::<B>(Path::ChangedLaw, prefix, false).sum,
                forecast[0]
            );
        }
        for prefix in [[2, 3], [-3, 1]] {
            check::<1>(prefix);
            check::<2>(prefix);
            check::<6>(prefix);
        }
    }
}
