#[allow(dead_code)]
#[path = "support/interference_policy.rs"]
mod interference_policy;

use crate::interference_policy::{
    Advice, Arm, Change, Error, Landing, Outcome, Pair, Prices, advise,
};
use std::{env, fs, path::PathBuf, process::Command};
mod support;

const PAIR: Pair = Pair {
    base: 1,
    edits: [2, 3],
    seam: 4,
};
const CURRENT: Arm = Arm {
    pair: PAIR,
    layout: 0,
};
const PRICES: Prices = Prices {
    retry: 4,
    byte: 1,
    unit: 2,
};

fn trial(layout: u64, outcomes: &[Outcome]) -> Landing<3> {
    let arm = Arm { layout, ..CURRENT };
    let mut trial = Landing::new(arm).unwrap();
    for (n, &outcome) in outcomes.iter().enumerate() {
        trial.record(arm, n, outcome).unwrap();
    }
    trial
}

#[test]
fn restart_during_a_retry_preserves_the_next_bill() {
    let overlap = Outcome::Overlap(5);
    let events = [overlap, overlap, Outcome::Published(3)];
    for split in 0..events.len() {
        let prefix = trial(0, &events[..split]);
        assert_eq!(prefix.measured(PRICES), Err(Error::Incomplete));
        let mut restored = trial(0, prefix.outcomes());
        for (n, &outcome) in events.iter().enumerate() {
            restored.record(CURRENT, n, outcome).unwrap();
        }
        assert_eq!(restored.measured(PRICES), Ok(24));
        assert_eq!(
            restored.record(CURRENT, 0, Outcome::Race),
            Err(Error::Sequence)
        );
        assert_eq!(restored.record(CURRENT, 3, overlap), Err(Error::Sequence));
        assert_eq!(restored.outcomes(), events);
    }
    let mut full = trial(0, &[overlap; 3]);
    assert_eq!(full.record(CURRENT, 3, events[2]), Err(Error::Full));
    assert_eq!(full.measured(PRICES), Err(Error::Incomplete));
}

#[test]
fn only_a_matching_pair_with_terminal_measurements_can_be_compared() {
    let same = Pair {
        edits: [2, 2],
        ..PAIR
    };
    assert_eq!(
        Landing::<1>::new(Arm {
            pair: same,
            ..CURRENT
        }),
        Err(Error::Attribution)
    );
    let mut stay = trial(0, &[]);
    assert_eq!(
        stay.record(CURRENT, 1, Outcome::Published(1)),
        Err(Error::Sequence)
    );
    for pair in [
        Pair { base: 2, ..PAIR },
        Pair { seam: 5, ..PAIR },
        Pair {
            edits: [3, 2],
            ..PAIR
        },
    ] {
        let stale = Arm { pair, ..CURRENT };
        assert_eq!(
            stay.record(stale, 0, Outcome::Published(1)),
            Err(Error::Attribution)
        );
        assert_eq!(
            advise(stale, &stay, &[], PRICES, 2),
            Err(Error::Attribution)
        );
    }
    stay.record(CURRENT, 0, Outcome::Published(1)).unwrap();
    for stop in [
        Outcome::Race,
        Outcome::OutsideScope,
        Outcome::Admission,
        Outcome::Unknown,
    ] {
        let refused = trial(1, &[Outcome::Overlap(1), stop]);
        let menu = [Change {
            setup: 0,
            dirty: 0,
            trial: &refused,
        }];
        assert_eq!(
            advise(CURRENT, &stay, &menu, PRICES, 2),
            Err(Error::Stopped(stop))
        );
    }
}

#[test]
fn strict_crossover_matches_direct_bills_including_the_nonuser() {
    for bytes in 0..=5 {
        let stay = trial(0, &[Outcome::Overlap(bytes), Outcome::Published(1)]);
        let moved = trial(1, &[Outcome::Overlap(1), Outcome::Published(1)]);
        let split = trial(2, &[Outcome::Published(3)]);
        for setup in 0..=4 {
            let menu = [
                Change {
                    setup,
                    dirty: 1,
                    trial: &moved,
                },
                Change {
                    setup,
                    dirty: 2,
                    trial: &split,
                },
            ];
            let bills = |n: u64| [(6 + bytes) * n, 2 + setup + 7 * n, 4 + setup + 6 * n];
            let first_win = (1..=9).find(|&n| {
                let [base, a, b] = bills(n);
                a.min(b) < base
            });
            for n in 0..=9 {
                let (index, cost) = bills(n)
                    .into_iter()
                    .enumerate()
                    .min_by_key(|&(_, cost)| cost)
                    .unwrap();
                assert_eq!(
                    advise(CURRENT, &stay, &menu, PRICES, n),
                    Ok(Advice {
                        change: index.checked_sub(1),
                        cost,
                        first_win
                    })
                );
            }
        }
    }
}

#[test]
fn no_false_savings_from_wraparound_or_zero_collisions() {
    let clean = trial(0, &[Outcome::Published(1)]);
    let other = trial(1, &[Outcome::Published(1)]);
    let menu = [Change {
        setup: 0,
        dirty: 0,
        trial: &other,
    }];
    assert_eq!(
        advise(CURRENT, &clean, &menu, PRICES, 2),
        Ok(Advice {
            change: None,
            cost: 4,
            first_win: None
        })
    );
    assert_eq!(
        advise(CURRENT, &clean, &menu, PRICES, u64::MAX),
        Err(Error::Overflow)
    );
    let huge = trial(1, &[Outcome::Overlap(u64::MAX), Outcome::Published(0)]);
    assert_eq!(huge.measured(PRICES), Err(Error::Overflow));
    let tiny = trial(0, &[Outcome::Overlap(2), Outcome::Published(0)]);
    let cheaper = trial(1, &[Outcome::Overlap(1), Outcome::Published(0)]);
    let impossible = [Change {
        setup: u64::MAX,
        dirty: 0,
        trial: &cheaper,
    }];
    assert_eq!(
        advise(CURRENT, &tiny, &impossible, PRICES, 0),
        Err(Error::Overflow)
    );
}

fn section<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    text[text.find(start).unwrap()..].split_once(end).unwrap().0
}

#[test]
#[ignore = "requires MORPH_RUNNER_SOURCE, Git and offline Cargo"]
fn competing_edits() {
    use support::{Scratch, kernel, mount, run, source};
    let host = PathBuf::from(env::var_os("MORPH_RUNNER_SOURCE").unwrap());
    let git = source(&host, "spice/src/task_git.rs");
    let footprint = source(&host, "spice/src/task_git/landing.rs");
    let command = source(&host, "spice/src/task_git/command.rs");
    let dir = env::temp_dir().join(format!("edit-trial-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let root = &scratch.0;
    fs::write(
        root.join("Cargo.toml"),
        format!(
            r#"[package]
name = "edit-trial"
version = "0.0.0"
edition = "2024"
[dependencies]
morph = {{ path = {kernel:?}, default-features = false }}
"#,
            kernel = kernel(),
        ),
    )
    .unwrap();
    let src = root.join("src");
    fs::create_dir(&src).unwrap();
    let landing = [
        section(
            &git,
            "struct GitOutput {",
            "#[derive(Clone, Debug, Deserialize",
        ),
        section(&git, "struct MergeTree {", "/// What stays fixed"),
        section(
            &command,
            "pub(super) fn required_read(",
            "pub(super) fn try_read(",
        ),
        section(
            &footprint,
            "/// Where a drifted path",
            "/// Refuse a landing whose",
        ),
        section(&footprint, "/// Every path `landing`", "fn drift_refusal("),
    ]
    .concat();
    fs::write(src.join("landing.rs"), landing).unwrap();
    let main = format!(
        "{}{}",
        include_str!("interference/runner.rs"),
        mount(&src, &["interference_policy"])
    );
    fs::write(src.join("main.rs"), main).unwrap();
    let mut cmd = Command::new(env!("CARGO"));
    for (key, _) in env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"GIT_") {
            cmd.env_remove(key);
        }
    }
    cmd.current_dir(root)
        .env("CARGO_TARGET_DIR", root.join("target"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", root.join("no-global-config"))
        .args(["run", "--offline", "--quiet"]);
    print!("{}", run(&mut cmd));
}
