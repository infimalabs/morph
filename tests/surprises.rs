//! Run constructed controls with `cargo test --locked --offline --features experimental --test surprises`.
//! For the recorded comparisons, link the verified directories printed by `corpus sync`
//! at the paths these tests read. From the checkout root, on first preparation:
//!
//! ```sh
//! root="$PWD/target/replay"
//! trace=$(cargo run --locked --offline --example corpus -- sync "$root" trace) &&
//! nasa=$(cargo run --locked --offline --example corpus -- sync "$root" nasa) &&
//! ln -s "$trace" "$root/trace" &&
//! ln -s "$nasa" "$root/nasa" &&
//! cargo test --locked --offline --features experimental --test surprises -- --ignored --nocapture
//! ```
use morph::experimental::ports::{Limits, Residual, read};
use morph::experimental::rank::{infer, next_word};
use morph::experimental::stream::{
    Adaptive, Band, Beat, Departure::*, Method, Ranked, Reader, Surprise,
};

#[path = "surprises/displaced.rs"]
mod displaced;
#[path = "surprises/ties.rs"]
mod ties;

#[allow(dead_code)]
#[path = "../examples/day_ahead/week.rs"]
mod week;

const WINDOW: usize = 32;
fn port() -> Ranked {
    Ranked::new(Adaptive::new(1, 0, 5, WINDOW).unwrap(), WINDOW).unwrap()
}

fn push<const N: usize>(ports: &mut [Ranked; N], row: [i64; N]) -> [Option<Surprise>; N] {
    std::array::from_fn(|i| ports[i].push(row[i]))
}

#[test]
fn earlier_only_including_ties_and_full_width_misses() {
    let mut r = port();
    assert_eq!(r.push(i64::MIN), None);
    let first = r.push(i64::MAX).unwrap();
    assert_eq!(
        (first.band(), first.difference),
        (Band::Unranked, i128::from(u64::MAX))
    );
    let mut errors = vec![first.difference.abs()];
    for word in [i64::MIN, 3, 3, 4].into_iter().chain([3; 64]) {
        let issue = r.reader().forecast().unwrap();
        let beat = r.push(word).unwrap();
        let size = (i128::from(word) - i128::from(issue.value)).abs();
        let mut sorted = errors[errors.len().saturating_sub(WINDOW)..].to_vec();
        sorted.sort_unstable();
        assert_eq!(beat.history, sorted.len());
        assert_eq!(beat.smaller, sorted.partition_point(|&x| x < size));
        assert_eq!(
            beat.smaller + beat.equal,
            sorted.partition_point(|&x| x <= size)
        );
        errors.push(size);
    }
    let zero = r.push(3).unwrap();
    assert_eq!((zero.equal, zero.band()), (WINDOW, Band::Common));
    // Every error ties at one. A top rank alone would call this extreme.
    let mut r = Ranked::new(Adaptive::new(1, 0, 1, WINDOW).unwrap(), WINDOW).unwrap();
    for i in 0..64 {
        r.push(i % 2);
    }
    let tied = r.push(0).unwrap();
    assert_eq!(
        (tied.smaller, tied.equal, tied.band()),
        (0, WINDOW, Band::Middle)
    );
}

#[test]
fn unequal_ports_do_not_need_a_second_impulse() {
    // Non-collinear background; no affine copy even with an offset of one.
    let replay = |offset: usize, order: [usize; 3], repeats: bool| {
        let mut ports = std::array::from_fn(|_| port());
        let mut reports = Vec::new();
        for t in 0..72 {
            let mut row = [
                ((t * t + 5 * t) % 17) as i64,
                100 * ((t * t + 3 * t) % 23) as i64,
                0,
            ];
            if t == 64 || (repeats && t > 64) {
                row[0] += 1000;
            }
            if t == 64 + offset {
                row[1] -= 100_000;
            }
            if t == 69 {
                row[2] += 8;
            }
            let beat = push(&mut ports, order.map(|i| row[i]));
            if t >= 64 {
                reports.push(beat.map(Option::unwrap));
            }
        }
        reports
    };
    let together = replay(0, [0, 1, 2], false);
    let [a, b, c] = together[0];
    assert_eq!(
        [a, b, c].map(|s| s.band()),
        [Band::Extreme, Band::Extreme, Band::Common]
    );
    assert!(a.difference > 0 && b.difference < 0 && c.difference == 0);
    assert_eq!(together[5][2].difference, 8);
    assert_eq!(together[5][2].band(), Band::Extreme);
    assert_eq!(replay(0, [2, 0, 1], false)[0], [c, a, b]);
    assert_eq!(replay(0, [0, 1, 2], true)[0], together[0]);
    let late = replay(1, [0, 1, 2], false);
    assert_eq!(late[0][0], a);
    assert!(late[0][1].difference.abs() < 5000);
    assert_eq!(
        (late[1][1].smaller, late[1][1].band()),
        (WINDOW, Band::Extreme)
    );
    println!(
        "synchronous {a:?}, {b:?}; one tick late {:?} then {:?}",
        late[0][1], late[1][1]
    );
}

#[test]
fn matching_one_row_does_not_settle_a_return() {
    // Delay 3 and delay 5 have to survive their echoes. Require five
    // consecutive simultaneous hits, not just one lucky row.
    let row = |t: usize| [[3, 7, 11][t % 3], [10, 19, 40, 32, 15][t % 5]];
    let replay = |warm: bool, permanent: bool| {
        let mut ports = [port(), port()];
        if warm {
            for t in 0..80 {
                push(&mut ports, row(t));
            }
            assert_eq!(
                ports
                    .each_ref()
                    .map(|p| p.reader().forecast().unwrap().method),
                [Method::Repeat(3), Method::Repeat(5)]
            );
        }
        let displaced = push(&mut ports, row(79));
        if warm {
            assert_eq!(displaced.map(|r| r.unwrap().band()), [Band::Extreme; 2]);
        } else {
            assert_eq!(displaced, [None; 2]);
        }
        let mut hits = Vec::new();
        for t in 81..=120 {
            let mut sample = row(t);
            // A new level coincides once, then stays put.
            if permanent {
                sample[1] = row(81)[1];
            }
            let beat = push(&mut ports, sample);
            hits.push(beat.map(|s| s.unwrap().difference == 0));
        }
        let partial = hits.iter().position(|h| h.contains(&true)).unwrap() + 1;
        let full = hits
            .windows(5)
            .position(|w| w == [[true, true]; 5])
            .unwrap()
            + 5;
        println!(
            "warm {warm}, permanent {permanent}: first hit {partial}, five complete by {full}, early rows {:?}",
            &hits[..10]
        );
        (partial, full, hits)
    };
    let (first, full, back) = replay(true, false);
    let (cold_first, cold_full, _) = replay(false, false);
    assert!(first < cold_first && full <= cold_full);
    assert_eq!(back[0], [true, true]);
    assert_eq!(back[2], [false, true]);
    let (_, _, changed) = replay(true, true);
    assert_eq!(changed[0], back[0]);
    assert!(!changed[1][1]);
}

#[test]
#[ignore = "requires target/replay/trace/submits.tsv; see setup in tests/surprises.rs"]
fn simultaneous_cluster_minutes() {
    let mut ports = std::array::from_fn(|_| port());
    let mut silent = 0;
    let mut short = 0;
    let mut joint = [0usize; 5];
    let mut ties = [0usize; 4];
    let mut first = None;
    for (minute, jobs) in week::minutes().enumerate() {
        let observed = jobs.map(|j| i64::try_from(j).unwrap());
        let beat = push(&mut ports, observed);
        if beat.contains(&None) {
            silent += 1;
            continue;
        }
        let beat = beat.map(Option::unwrap);
        if beat.iter().any(|s| s.history < WINDOW) {
            short += 1;
            continue;
        }
        let mut count = 0;
        for (i, s) in beat.iter().enumerate() {
            ties[i] += usize::from(s.equal != 0);
            count += usize::from(s.band() == Band::Extreme);
        }
        joint[count] += 1;
        if count == 4 {
            first.get_or_insert((minute, beat, observed));
        }
    }
    assert_eq!(
        (silent, short, joint.iter().sum::<usize>()),
        (1, WINDOW, 7 * week::DAY - WINDOW - 1)
    );
    let (minute, beat, observed) = first.unwrap();
    assert!(beat.iter().all(|s| s.smaller >= 25 && s.difference != 0));
    let signed = Beat::new(&beat.map(|s| Some(s.issued.value)), &observed.map(Some));
    assert_eq!(signed.ports, beat.map(|s| Difference(s.difference)));
    assert_eq!(signed.common_factor(), Some(1));
    // Simultaneous departures on this minute, not evidence of recurrence.
    assert!(signed.support().eq([(0, 9), (1, -9), (2, 8), (3, -2)]));
    println!(
        "Google: {silent} silent rows, {short} short histories, ties {ties:?}, 0..4 extreme ports {joint:?}, first four at minute {minute}: {beat:?}"
    );
}

#[test]
fn an_absence_is_not_a_correct_zero_or_a_silent_forecast() {
    let lo = Some(i64::MIN);
    let hi = Some(i64::MAX);
    let beat = Beat::new(
        &[lo, hi, None, hi, Some(0)],
        &[hi, lo, Some(0), None, Some(0)],
    );
    let span = i128::from(u64::MAX);
    assert_eq!(
        beat.ports,
        [
            Difference(span),
            Difference(-span),
            Silent(0),
            Missing(hi),
            Difference(0)
        ]
    );
    assert!(beat.support().eq([(0, span), (1, -span)]));
    assert_eq!(beat.common_factor(), Some(span as u128));
    assert_eq!(Beat::new(&[None, lo], &[hi, None]).common_factor(), None);
    assert_eq!(Beat::new(&[lo], &[lo]).common_factor(), Some(0));
    let isolated = Beat::new(&[lo, hi, hi], &[lo, hi, lo]);
    assert!(isolated.support().eq([(2, -span)]));
}

#[test]
fn a_joint_miss_can_keep_every_link() {
    let x = [3, 7, -10, 3, 7, -10];
    let total = x.map(|v| 2 * v);
    let prefix = [&x[..], &x, &total];
    let reading = read(
        &prefix,
        Limits {
            order: 2,
            delay: 0,
            stride: 1,
            readmit: false,
        },
    )
    .unwrap();
    let mut watch = reading.watch(&prefix).unwrap();
    let issued = prefix.map(|words| {
        let mut r = Reader::new(2, 0).unwrap();
        for &word in words {
            r.push(word);
        }
        r.forecast()
    });
    let event = [Some(6), Some(6), Some(12)];
    let beat = Beat::new(&issued, &event);
    let checks = watch.push(&event).unwrap();
    assert_eq!(checks.len(), 3);
    assert!(checks.iter().all(|c| c.residual == Residual::Held));
    assert!(beat.support().eq([(0, 3), (1, 3), (2, 6)]));
    assert_eq!(beat.common_factor(), Some(3));
    let reorder = |[a, b, c]: [Option<i64>; 3]| [c, a, b];
    assert_eq!(
        Beat::new(&reorder(issued), &reorder(event)).ports,
        [Difference(6), Difference(3), Difference(3)]
    );
    let isolated = [Some(3), Some(3), Some(12)];
    assert!(Beat::new(&issued, &isolated).support().eq([(2, 6)]));
    assert_eq!(
        watch
            .push(&isolated)
            .unwrap()
            .iter()
            .filter(|c| matches!(c.residual, Residual::Miss(_)))
            .count(),
        2
    );
}

#[test]
fn a_retained_clock_can_answer_between_impulses_but_can_go_stale() {
    // Learn on real samples only. Project the last two words as a separate
    // hypothesis. Never push projected words to a reader or count them as hits.
    let prefix = [3, 7, -10, 3, 7, -10];
    let law = infer(&prefix, 2).unwrap().law;
    let replay = |repeats: bool, permanent: bool| {
        let mut tail = [7, -10];
        let mut cold = Reader::new(2, 0).unwrap();
        let mut reports = Vec::new();
        for t in 0..18 {
            let old = next_word(&law, &tail).unwrap();
            let issued = [Some(old), cold.forecast()];
            let clean = prefix[t % 3];
            let observed = if permanent {
                2 * clean
            } else if t == 0 || (repeats && t < 12 && t % 3 == 0) {
                clean + 3
            } else {
                clean
            };
            reports.push(Beat::new(&issued, &[Some(observed); 2]));
            cold.push(observed);
            tail = [tail[1], old];
        }
        reports
    };
    let once = replay(false, false);
    let repeated = replay(true, false);
    let changed = replay(false, true);
    assert_eq!(once[0], repeated[0]);
    assert_eq!(once[0], changed[0]);
    assert_eq!(once[0].ports, [Difference(3), Silent(6)]);
    let first_hit =
        |rows: &[Beat<2>], i: usize| rows.iter().position(|row| row.ports[i] == Difference(0));
    assert_eq!(first_hit(&once, 0), Some(1));
    assert_eq!(first_hit(&once, 1), Some(5));
    for (t, row) in repeated[..12].iter().enumerate() {
        assert_eq!(row.ports[0], Difference(if t % 3 == 0 { 3 } else { 0 }));
        assert!(matches!(row.ports[1], Silent(_)));
    }
    assert_eq!(first_hit(&repeated, 1), Some(14));
    assert_eq!(first_hit(&changed, 0), None);
    assert!(changed[4..].iter().all(|row| row.ports[1] == Difference(0)));
}
