//! A declared launch at t fixes input arrivals strictly after t. Forecast first.
use super::{
    Cut, DelayFirst, Drive, Fixed, Long, OnReturn, Phase, Rearm, Short, Split, TICKS, Tape,
    advance, run as contact,
};

type Events = [Option<(Split, i64)>; TICKS];

fn schedule(t: usize, event: Option<(Split, i64)>, inputs: &mut [i64; TICKS]) {
    if let Some((route, sign)) = event {
        for (delay, weight) in route.pulses() {
            if let Some(u) = inputs.get_mut(t + delay) {
                *u += sign * weight;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Receiver {
    Direct,
    Golden,
}

fn recorded(rx: Receiver, events: &Events) -> [i64; TICKS] {
    let mut arrivals = [0; TICKS];
    let mut raw = [0; 3];
    std::array::from_fn(|t| {
        let input = arrivals[t];
        schedule(t, events[t], &mut arrivals);
        match rx {
            Receiver::Direct => input,
            Receiver::Golden => advance(&mut raw, input).1,
        }
    })
}

// Compare two declared models r[t] = u[t] + a*r[t-1]. Never use a truth label
// to select a. With r[t-1]=0 they make identical predictions.
fn identify(events: &Events, reads: &[i64; TICKS]) -> Option<(usize, i64)> {
    let mut pending = [0; TICKS];
    let mut previous = 0;
    let mut viable = [true; 2];
    for (t, &r) in reads.iter().enumerate() {
        for (i, &a) in [0, -1].iter().enumerate() {
            viable[i] &= r == pending[t] + a * previous;
        }
        match viable {
            [true, false] => return Some((t, 0)),
            [false, true] => return Some((t, -1)),
            [false, false] => return None,
            _ => (),
        }
        schedule(t, events[t], &mut pending);
        previous = r;
    }
    None
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Score {
    during_errors: usize,
    quiet_errors: usize,
    absolute_error: i64,
    quiet_tail: usize,
    nonzero_tail: usize,
}

fn score(a: i64, mut previous: i64, events: &Events, reads: &[i64; TICKS]) -> Score {
    let mut result = Score::default();
    let mut pending = [0; TICKS];
    for (t, &actual) in reads.iter().enumerate() {
        let u = pending[t];
        let predicted = u + a * previous; // issued without the target reading or its launch mark
        let err = (predicted - actual).abs();
        if u != 0 {
            result.during_errors += usize::from(err != 0);
            result.quiet_tail = 0;
            result.nonzero_tail = 0;
        } else {
            result.quiet_errors += usize::from(err != 0);
            result.quiet_tail += 1;
            result.nonzero_tail += usize::from(actual != 0);
        }
        result.absolute_error += err;
        previous = actual;
        schedule(t, events[t], &mut pending);
    }
    result
}

fn events(entries: &[(usize, Split, i64)]) -> Events {
    let mut events = [None; TICKS];
    for &(t, route, sign) in entries {
        events[t] = Some((route, sign));
    }
    events
}

fn compare_contact(name: &str, drive: Drive<'_>, rearm: Rearm, base: &super::Trace, law: i64) {
    let trace = contact(1, drive, rearm);
    let events = trace.launches.map(|e| e.map(|s| (s, 1)));
    let first_mark = trace
        .launches
        .iter()
        .zip(base.launches)
        .position(|(a, b)| *a != b);
    let first_tap = trace.read.iter().zip(base.read).position(|(a, b)| *a != b);
    let bill = score(law, -1, &events, &trace.read);
    println!(
        "contact {name}: first launch/tap disagreement vs uncut={first_mark:?}/{first_tap:?}, launches={} {bill:?}",
        trace.launches.iter().flatten().count()
    );
}

pub(crate) fn run() {
    let calibration = events(&[(0, Short, 1)]);
    let mut golden_law = None;
    for rx in [Receiver::Direct, Receiver::Golden] {
        let measured = recorded(rx, &calibration);
        let (t, law) =
            identify(&calibration, &measured).expect("short launch separates both receivers");
        let mut announced = [0; TICKS];
        for (tick, &event) in calibration[..=t].iter().enumerate() {
            schedule(tick, event, &mut announced);
        }
        let prediction = announced[t + 1] + law * measured[t];
        if matches!(rx, Receiver::Golden) {
            golden_law = Some(law);
        }
        println!(
            "{rx:?}: identified after reading tick {t}, first fitted forecast r[{}]={prediction} (observed {}); frozen r[n]=u[n]+({law})r[n-1]. New trials share a reset and public launch marks. Errors split by nonzero/zero arriving input; final quiet/nonzero tail counts are observed ticks, not extrapolations.",
            t + 1,
            measured[t + 1]
        );
        for (name, launches) in [
            ("silence", events(&[])),
            ("shifted short", events(&[(4, Short, 1)])),
            ("shifted long", events(&[(3, Long, 1)])),
            ("sign reversed", events(&[(3, Long, -1)])),
            (
                "opposite launch parities",
                events(&[(2, Long, 1), (3, Long, 1)]),
            ),
            (
                "paused mixed drive",
                events(&[(0, Short, 1), (8, Long, -1)]),
            ),
        ] {
            let reads = recorded(rx, &launches);
            println!(
                "  {name}: fitted={:?}, rival L1={} on {TICKS} held-out outputs",
                score(law, 0, &launches, &reads),
                score(-1 - law, 0, &launches, &reads).absolute_error
            );
        }
    }
    let law = golden_law.expect("golden calibration");
    let base = contact(1, Phase, OnReturn);
    for (name, drive, rearm) in [
        ("closed", Phase, OnReturn),
        ("cut", Phase, Cut),
        ("tape despite cut", Tape(&base.launches), Cut),
        ("closed delayed", Phase, DelayFirst),
        ("fixed long delayed", Fixed(Long), DelayFirst),
    ] {
        compare_contact(name, drive, rearm, &base, law);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_prefix_and_unexcited_port_cannot_identify_a_pole() {
        let quiet = events(&[]);
        let short = events(&[(0, Short, 1)]);
        let a = recorded(Receiver::Direct, &short);
        let b = recorded(Receiver::Golden, &short);
        assert_eq!(a[..3], b[..3]);
        assert_eq!(identify(&quiet, &recorded(Receiver::Golden, &quiet)), None);
        assert_eq!(identify(&short, &a), Some((3, 0)));
        assert_eq!(identify(&short, &b), Some((3, -1)));
    }
    #[test]
    fn signed_drive_can_cancel_or_reverse_an_unchanged_mode() {
        for (which, expected) in [
            (events(&[(3, Long, 1)]), -2),
            (events(&[(3, Long, -1)]), 2),
            (events(&[(2, Long, 1), (3, Long, 1)]), 0),
        ] {
            let reads = recorded(Receiver::Golden, &which);
            assert_eq!(reads[15], expected);
            assert_eq!(score(-1, 0, &which, &reads).absolute_error, 0);
            assert_eq!(recorded(Receiver::Direct, &which)[15], 0);
        }
    }
}
