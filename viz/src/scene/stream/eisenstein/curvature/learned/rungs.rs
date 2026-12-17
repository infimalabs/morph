//! Does the Padovan ladder miss an age that the full scan finds, and can
//! one trial slot cycling through the other ages find it at the same work as
//! a last rung at the ceiling?
use super::super::{recording, split};
use super::{Learner, Run, run};

/// Ladder, ladder plus the ceiling, ladder plus one trial slot, every age.
fn grids(ceiling: usize) -> [(&'static str, Learner); 4] {
    [
        ("ladder", Learner::ladder(ceiling)),
        ("ladder+ceiling", Learner::last(ceiling)),
        ("ladder+trial", Learner::trial(ceiling, 1)),
        ("every", Learner::new(ceiling)),
    ]
}

/// Ages up to the ceiling never scored on a whole window, and the oldest
/// age off the ladder that was.
fn trials(run: &Run, ceiling: usize) -> (usize, usize) {
    let rungs = Learner::rungs(ceiling);
    let tried = |k: usize| run.tried.get(k).is_some_and(|&t| t);
    let missed = (1..=ceiling).filter(|&k| !tried(k)).count();
    let reach = (1..=ceiling)
        .filter(|&k| tried(k) && !rungs.contains(&k))
        .max();
    (missed, reach.unwrap_or(0))
}

type Grids = [(u128, usize, u128, usize); 4];

/// Squared loss and choice changes on targets 2,000 to 4,999, plain then
/// zoned, for each grid at each ceiling, and how far the trial slot got.
fn compare(z: impl Fn(usize) -> [i128; 2], ceilings: &[usize]) -> Vec<(Grids, usize)> {
    let mut found = Vec::new();
    for &ceiling in ceilings {
        let runs = grids(ceiling).map(|(grid, learner)| {
            let s = run((0..5000).map(|t| Some(z(t))), learner, 2000);
            assert_eq!((s.plain.refused, s.zone.refused), (0, 0));
            let (missed, reach) = trials(&s, ceiling);
            println!(
                "ceiling {ceiling} {grid}: {} scores, loss/changes {}/{}, zoned {}/{}, \
                 {missed} of {ceiling} ages never scored on a whole window, oldest off \
                 the ladder {reach}",
                s.work, s.plain.loss, s.plain.changes, s.zone.loss, s.zone.changes,
            );
            s
        });
        // One trial slot costs exactly what one more rung costs.
        assert_eq!(runs[1].work, runs[2].work);
        assert_eq!(trials(&runs[3], ceiling).0, 0);
        let reach = trials(&runs[2], ceiling).1;
        found.push((
            runs.map(|s| (s.plain.loss, s.plain.changes, s.zone.loss, s.zone.changes)),
            reach,
        ));
    }
    found
}

const CEILINGS: [usize; 3] = [700, 1000, 1300];

// The ceiling rung helps only when the ceiling is 1,000 itself. Every age
// keeps improving above 1,000, while the trial slot never reaches that far.
#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn trial_ages_on_rennes() {
    let rows = recording();
    let found = compare(|i| split(rows[i]).1, &CEILINGS);
    let ladder = (5_955_661_682, 447, 5_764_758_409, 16);
    let expected = [
        (
            [
                ladder,
                ladder,
                ladder,
                (6_027_289_472, 529, 5_780_494_128, 21),
            ],
            98,
        ),
        (
            [
                ladder,
                (5_707_556_934, 415, 5_632_332_789, 19),
                ladder,
                (5_721_805_463, 513, 5_614_518_088, 30),
            ],
            98,
        ),
        (
            [
                ladder,
                ladder,
                ladder,
                (5_596_039_615, 539, 5_550_651_288, 36),
            ],
            98,
        ),
    ];
    assert_eq!(found, expected);
}

/// Points of a fixed loop of `period` ticks from a small congruential
/// generator: no shorter period and no sign symmetry by construction.
fn loop_of(period: usize, seed: u64) -> Vec<[i128; 2]> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i128::from((state >> 33) % 2001) - 1000
    };
    (0..period).map(|_| [next(), next()]).collect()
}

#[test]
fn a_trial_slot_finds_an_age_between_rungs_that_the_ladder_excludes() {
    // A nine-tick loop, on a rung, then from tick 1,000 a 23-tick loop.
    // 23 lies between rungs 21 and 28, and none of its multiples up to
    // 1,000 is a rung or 1,000 itself.
    let (turn, end) = (1000, 6000);
    let nine = loop_of(9, 9);
    let odd = loop_of(23, 23);
    let z = |t: usize| if t < turn { nine[t % 9] } else { odd[t % 23] };
    // Per grid: ticks after the turn until every later forecast is exact,
    // with the age then chosen, or none; then scores beyond the ladder's
    // from the turn to that recovery or to the end.
    let fates = [
        (
            100,
            [
                (None, 0),
                (None, 9998),
                (Some((1041, 46)), 2082),
                (Some((52, 23)), 8840),
            ],
        ),
        (
            1000,
            [
                (None, 0),
                (None, 9998),
                (Some((1041, 46)), 2082),
                (Some((52, 23)), 101_608),
            ],
        ),
    ];
    for (ceiling, expected) in fates {
        assert!((1..=ceiling / 23).all(|m| !Learner::rungs(ceiling).contains(&(23 * m))));
        let runs = grids(ceiling)
            .map(|(grid, learner)| (grid, run((0..end).map(|t| Some(z(t))), learner, 0)));
        let ladder = &runs[0].1;
        let found = runs.each_ref().map(|(grid, s)| {
            let exact = |t: usize| s.choices[t].is_some_and(|(_, p)| p == z(t));
            assert!(exact(turn - 1));
            let recovery = (turn..end).rev().take_while(|&t| exact(t)).last();
            let until = recovery.unwrap_or(end - 1);
            let extra =
                (s.spent[until] - s.spent[turn]) - (ladder.spent[until] - ladder.spent[turn]);
            let recovery = recovery.map(|r| (r - turn, s.aged[r].unwrap()));
            println!(
                "ceiling {ceiling} {grid}: recovery {recovery:?}, {extra} extra scores, \
                 age 23 admitted {}",
                s.admitted.get(23).is_some_and(|&a| a),
            );
            (recovery, extra)
        });
        assert_eq!(found, expected);
        // Exclusion: neither ladder ever scores age 23. The trial slot did
        // score it on a whole window before the turn, where it lost to the
        // nine-tick rung and gave up its place.
        for (_, s) in &runs[..2] {
            assert!(!s.admitted.get(23).is_some_and(|&a| a));
        }
        let before = run((0..turn).map(|t| Some(z(t))), Learner::trial(ceiling, 1), 0);
        assert!(before.tried[23]);
        assert_eq!(before.aged[turn - 1], Some(9));
    }
}
