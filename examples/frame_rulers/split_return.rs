//! Intervene only on the return contact; never retime the launched pulses.
use super::{Long, Short, Split, advance};
#[cfg(test)]
use super::{predict, score};

#[path = "impulse_structure.rs"]
pub(super) mod impulse_structure;

const TICKS: usize = 16;

#[derive(Clone, Copy)]
enum Drive<'a> {
    Phase,
    Fixed(Split),
    Tape(&'a [Option<Split>; TICKS]),
}

#[derive(Clone, Copy)]
enum Rearm {
    OnReturn,
    DelayFirst,
    Cut,
}
use Drive::{Fixed, Phase, Tape};
use Rearm::{Cut, DelayFirst, OnReturn};

#[derive(Debug, PartialEq)]
struct Trace {
    launches: [Option<Split>; TICKS],
    contact: [bool; TICKS],
    arrivals: [i64; TICKS],
    read: [i64; TICKS],
}

fn run(seed: i64, drive: Drive<'_>, rearm: Rearm) -> Trace {
    run_with_phase(seed, drive, rearm, 1)
}

// The first returned phase enters the selector through one calibrated gain.
// A gain of -1 flips this input without changing the receiver or the contact.
fn run_with_phase(seed: i64, drive: Drive<'_>, rearm: Rearm, first_gain: i64) -> Trace {
    let mut trace = Trace {
        launches: [None; TICKS],
        contact: [false; TICKS],
        arrivals: [0; TICKS],
        read: [0; TICKS],
    };
    let mut state = [-seed, seed, -seed]; // Three pre-enable samples of the pure alternator.
    let mut flight: Option<(usize, Split)> = None;
    let mut contact_due = None;
    let mut returned = false;
    for t in 0..TICKS {
        if let Some((launch, split)) = flight {
            let [(fast, _), (last, _)] = split.pulses();
            let age = t - launch;
            trace.arrivals[t] = i64::from(age == fast || age == last);
            if age == last {
                flight = None;
                contact_due = match rearm {
                    Cut => None,
                    DelayFirst if launch == 0 => Some(t + 1),
                    _ => Some(t),
                };
            }
        }
        let (_, r) = advance(&mut state, trace.arrivals[t]);
        trace.read[t] = r;
        trace.contact[t] = contact_due == Some(t);
        let armed = t == 0 || trace.contact[t];
        let mut phase = r;
        if trace.contact[t] && !returned {
            phase *= first_gain;
            returned = true;
        }
        let next = match drive {
            Phase => armed.then_some(if phase > 0 { Long } else { Short }),
            Fixed(split) => armed.then_some(split),
            Tape(schedule) => schedule[t], // Independent of contact, even after intervention.
        };
        if let Some(split) = next {
            assert!(flight.replace((t, split)).is_none());
            trace.launches[t] = Some(split);
        }
    }
    trace
}

#[test]
fn both_seed_traces_follow_the_completion_maps() {
    for (seed, first, first_duration) in [(-1, Short, 3), (1, Long, 5)] {
        let trace = run(seed, Phase, OnReturn);
        // Score relative to free evolution: an initial alternator is not a packet arrival.
        let contrast: [i64; TICKS] =
            std::array::from_fn(|t| trace.read[t] - if t % 2 == 0 { seed } else { -seed });
        assert_eq!(
            score(
                predict(Some(seed as i8)),
                (trace.launches[0].unwrap(), 0),
                &contrast
            ),
            (true, true, Some(true))
        );
        let mut expected = [None; TICKS];
        expected[0] = Some(first);
        for t in (first_duration..TICKS).step_by(5) {
            expected[t] = Some(Long);
        }
        assert_eq!(trace.launches, expected);
        assert_eq!(
            trace.contact,
            std::array::from_fn(|t| t > 0 && expected[t].is_some())
        );
    }
    // Independently force both packets: the same native cubic and tap must give
    // the two different maps, not just agree at the fixed point of the long map.
    for a in -2..=2 {
        assert_eq!(run(a, Fixed(Short), Cut).read[3], -a);
        assert_eq!(run(a, Fixed(Long), Cut).read[5], 2 - a);
    }
}

#[test]
fn delaying_only_contact_separates_selection_from_timing_and_replay() {
    let base = run(1, Phase, OnReturn);
    let late = run(1, Phase, DelayFirst);
    let cut = run(1, Phase, Cut);
    for trace in [&base, &late, &cut] {
        assert_eq!(trace.launches[0], Some(Long));
        assert_eq!(&trace.arrivals[..6], &[0, 1, 0, 0, 0, 1]);
        assert_eq!(&trace.read[..6], &base.read[..6]);
    }
    assert!(base.contact[5] && !late.contact[5] && late.contact[6]);
    assert_eq!((base.read[5], base.launches[5]), (1, Some(Long)));
    assert_eq!(
        (late.launches[5], late.read[6], late.launches[6]),
        (None, -1, Some(Short))
    );
    assert_eq!(cut.contact, [false; TICKS]);
    assert!(cut.launches[1..].iter().all(Option::is_none));

    let frozen = run(1, Fixed(Long), DelayFirst);
    assert_eq!(run(1, Fixed(Long), OnReturn), base);
    assert_eq!(&frozen.contact[..7], &late.contact[..7]);
    assert_eq!((frozen.launches[5], frozen.launches[6]), (None, Some(Long)));
    assert!(frozen.launches.iter().flatten().all(|&s| s == Long));

    assert_eq!(run(1, Tape(&base.launches), OnReturn), base);
    let replay = run(1, Tape(&base.launches), DelayFirst);
    assert_ne!(replay.contact, base.contact);
    assert_eq!(replay.launches, base.launches);
    assert_eq!(replay.arrivals, base.arrivals);
    assert_eq!(replay.read, base.read);
}

// Marker calibration in quarter-counts: long = +4, short = -4. No marker
// means unobserved, not zero. A decision requires both bounded-error labels.
#[cfg(test)]
fn marked_change(before: Option<i64>, after: Option<i64>, error: i64) -> Option<bool> {
    let label = |read: i64| match ((read - 4).abs() <= error, (read + 4).abs() <= error) {
        (true, false) => Some(Long),
        (false, true) => Some(Short),
        _ => None,
    };
    Some(label(before?)? != label(after?)?)
}

#[test]
fn split_return_phase_only_intervention_needs_the_launch_marker() {
    let mut scored = [0; 2]; // correctly flagged changes, false change flags
    for (seed, first, at, base_second) in [
        (1, Long, 5, Long),
        (3, Long, 5, Short),
        (-3, Short, 3, Long),
    ] {
        let base = run(seed, Phase, OnReturn);
        let flip = run_with_phase(seed, Phase, OnReturn, -1);
        let mut schedule = [None; TICKS];
        schedule[0] = Some(first);
        schedule[at] = Some(base_second);
        let frozen = run_with_phase(seed, Tape(&schedule), OnReturn, -1);
        let fixed = run_with_phase(seed, Fixed(first), OnReturn, -1);
        let other = if base_second == Long { Short } else { Long };
        for trace in [&base, &flip, &frozen, &fixed] {
            assert_eq!(trace.launches[0], Some(first));
            assert_eq!(&trace.arrivals[..=at], &base.arrivals[..=at]);
            assert_eq!(&trace.read[..=at], &base.read[..=at]);
            assert_eq!(&trace.contact[..=at], &base.contact[..=at]);
            assert!(trace.contact[at]);
        }
        assert_eq!(base.launches[at], Some(base_second));
        assert_eq!(flip.launches[at], Some(other));
        assert_eq!(frozen.launches[at], Some(base_second));

        let marker = |tag: Option<Split>| tag.map(|split| if split == Long { 4 } else { -4 });
        let tag = marker(base.launches[at]);
        let fixed_base = run(seed, Fixed(first), OnReturn);
        for (before, after, changed) in [
            (tag, marker(flip.launches[at]), true),
            (tag, marker(base.launches[at]), false), // same route and identity gain
            (tag, marker(frozen.launches[at]), false),
            (
                marker(fixed_base.launches[at]),
                marker(fixed.launches[at]),
                false,
            ),
        ] {
            for offset in [-3, 3] {
                let verdict =
                    marked_change(before.map(|n| n + offset), after.map(|n| n - offset), 3);
                assert_eq!(verdict, Some(changed));
                if verdict == Some(true) {
                    scored[usize::from(!changed)] += 1;
                }
            }
        }
        assert_eq!(marked_change(tag, None, 3), None);
        assert_eq!(marked_change(tag, Some(0), 4), None);

        if seed == 1 {
            // Observe the same preloaded long launch through a one-tick
            // longer output path, for the second packet only. Its first
            // detected arrival ties the flip without changing the launch.
            let first_new = |trace: &Trace| {
                trace.arrivals[at + 1..]
                    .iter()
                    .position(|&n| n != 0)
                    .unwrap()
                    + at
                    + 1
            };
            assert_eq!(first_new(&flip), 7);
            assert_eq!(first_new(&frozen) + 1, first_new(&flip));
            assert_eq!(
                marked_change(tag, marker(frozen.launches[at]), 3),
                Some(false)
            );
        }
    }
    assert_eq!(scored, [6, 0]);
}
