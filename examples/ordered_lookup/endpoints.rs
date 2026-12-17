//! A charged, train-then-install comparison. Future queries never vote on a cut.
use super::{BUCKETS, Directory, Stream, extended};
use morph::cubic::CubicStep;
use morph::cubic::Orientation::{self, Forward, Reciprocal};
use morph::split::shares;

// Stable tie order: keep old actions first; unity's reciprocal has the same cut.
const ACTIONS: [(&str, i8, Orientation); 13] = [
    ("0", 0, Forward),
    ("-2F", -2, Forward),
    ("-2R", -2, Reciprocal),
    ("-1F", -1, Forward),
    ("-1R", -1, Reciprocal),
    ("1F", 1, Forward),
    ("1R", 1, Reciprocal),
    ("2F", 2, Forward),
    ("2R", 2, Reciprocal),
    ("-3F", -3, Forward),
    ("-3R", -3, Reciprocal),
    ("3F", 3, Forward),
    ("3R", 3, Reciprocal),
];

fn comparisons(
    dirs: &[Directory; ACTIONS.len()],
    keys: &[u64],
    queries: &[u64],
) -> [usize; ACTIONS.len()] {
    // The reference is a correctness check, not work done by the installed index.
    let stream = Stream::new("", queries, keys);
    std::array::from_fn(|i| {
        let mut count = 0;
        for (&q, &expected) in stream.q.iter().zip(&stream.expected) {
            let got = dirs[i].rank(keys, q, |a, b| {
                count += 1;
                a < b
            });
            assert_eq!(got, expected);
        }
        count
    })
}

pub(super) fn run(keys: &[u64], train: &[u64], held: &[u64], reuse: &[u64], absent: &[u64]) {
    let dirs = ACTIONS.map(|(_, q, dir)| {
        let share = shares(extended::scale(f64::from(q), dir).unwrap())[0];
        Directory::at_share(keys, share)
    });
    // A new integer label need not introduce a new scale: Q(1/r) = -Q(r)/r.
    // This fractional control is not a candidate in any scored menu.
    let alias = -3.0 / extended::scale(3.0, Forward).unwrap().factor().unwrap();
    for ((_, q, dir), directory) in ACTIONS.iter().zip(&dirs) {
        if *q == 3 {
            let opposite = if *dir == Forward { Reciprocal } else { Forward };
            let old = CubicStep::new(alias, opposite).unwrap().scale();
            assert_eq!(Directory::at_share(keys, shares(old)[0]).end, directory.end);
        }
    }
    println!(
        "At {} keys both +3 directories equal shipped fractional q={alias:.9} with orientation reversed.",
        keys.len()
    );
    const CALIBRATION: usize = 256;
    let width = keys.len() / 64;
    let edge = |high, skip, n| {
        let start = if high { keys.len() - width } else { 0 };
        (skip..skip + n)
            .map(|i| keys[start + i % width])
            .collect::<Vec<_>>()
    };
    let count = |queries: &[u64]| comparisons(&dirs, keys, queries);
    let prose = count(&train[..CALIBRATION]);
    let low = count(&edge(false, 0, CALIBRATION));
    let high = count(&edge(true, 0, CALIBRATION));
    let high_future = count(&edge(true, CALIBRATION, held.len()));
    println!(
        "keys case menu action changed-fences build+train service delta-service total delta-total hindsight-action hindsight-service"
    );
    for (case, calibration, service) in [
        ("held", &prose, count(held)),
        ("reuse", &prose, count(reuse)),
        ("absent", &prose, count(absent)),
        (
            "low-low",
            &low,
            count(&edge(false, CALIBRATION, held.len())),
        ),
        ("high-high", &high, high_future),
        ("low-high", &low, high_future),
    ] {
        let mut old = (0, 0, 0);
        for (menu, lo, hi) in [
            ("old", -2, 2),
            ("minus", -3, 2),
            ("plus", -2, 3),
            ("both", -3, 3),
        ] {
            let eligible = (0..ACTIONS.len()).filter(|&i| (lo..=hi).contains(&ACTIONS[i].1));
            let pick = eligible.clone().min_by_key(|&i| calibration[i]).unwrap();
            let oracle = eligible.clone().min_by_key(|&i| service[i]).unwrap();
            let setup: usize = eligible.map(|i| BUCKETS - 1 + calibration[i]).sum();
            let total = setup + service[pick];
            if menu == "old" {
                old = (pick, service[pick], total);
            }
            let changed = dirs[pick]
                .fence
                .iter()
                .zip(&dirs[old.0].fence)
                .filter(|(a, b)| a != b)
                .count();
            println!(
                "{} {case} {menu} {} {changed} {setup} {} {:+} {total} {:+} {} {}",
                keys.len(),
                ACTIONS[pick].0,
                service[pick],
                service[pick] as i64 - old.1 as i64,
                total as i64 - old.2 as i64,
                ACTIONS[oracle].0,
                service[oracle]
            );
        }
    }
}
