use super::plant::{Follow, Plant, Size};
use super::pool::{self, Divide, End, Outcome, Pick, completed, sized, within};
use super::rules::{self, Rule, Tick};
use super::{POOLS, STRICT, WARM, WIDTHS, divisions, narrowest, run, submits, undivided};

const PICKS: [Pick; 2] = [Pick::First, Pick::Load];

/// Every way to place `pool` workers in `classes` classes.
fn placings(pool: u64, classes: usize) -> Vec<Vec<u64>> {
    if classes == 1 {
        return vec![vec![pool]];
    }
    let with = |first: u64| {
        let rest = placings(pool - first, classes - 1);
        rest.into_iter().map(move |mut tail| {
            tail.insert(0, first);
            tail
        })
    };
    (0..=pool).flat_map(with).collect()
}

fn tick(weights: &[u64], cap: u64) -> Tick {
    Tick {
        weights: weights.to_vec(),
        cap,
    }
}

/// A run of a pool of one size.
fn fixed(pool: u64, warm: u64, divide: Divide, arrivals: &[Vec<u64>]) -> Option<End> {
    pool::run(Size::Fixed(pool), warm, divide, arrivals)
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn an_undivided_pool_waits_no_more_and_ends_no_later_than_any_division() {
    let arrivals = submits();
    let one = undivided(&arrivals);
    for warm in WARM {
        for pool in POOLS {
            let floor = run(pool, warm, Divide::Strict(Rule::Remainders), &one);
            for (name, divide) in divisions() {
                // On this week the one run that never ends is the width as
                // wide as its pool.
                let frozen = divide == Divide::Within(16, Pick::Load) && pool == 16;
                let Some(out) = completed(Size::Fixed(pool), warm, divide, &arrivals) else {
                    assert!(frozen, "warm-up {warm}, pool {pool}, {name}");
                    continue;
                };
                let held = floor.waited <= out.waited && floor.ticks <= out.ticks;
                assert!(held && !frozen, "warm-up {warm}, pool {pool}, {name}");
            }
        }
    }
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn on_this_week_every_wider_width_moved_fewer_workers() {
    let arrivals = submits();
    for warm in WARM {
        for pool in POOLS {
            let widths = WIDTHS.into_iter().filter(|&width| width < pool);
            let moved = |width| run(pool, warm, Divide::Within(width, Pick::Load), &arrivals).moved;
            let moved: Vec<u128> = widths.map(moved).collect();
            let falls = moved.windows(2).all(|pair| pair[0] > pair[1]);
            assert!(falls, "warm-up {warm}, pool {pool}: {moved:?}");
        }
    }
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn with_no_warm_up_a_division_within_one_worker_waits_what_the_undivided_pool_waits() {
    let arrivals = submits();
    let one = undivided(&arrivals);
    let strict = STRICT.iter().map(|&(_, rule)| Divide::Strict(rule));
    let afresh = Divide::Within(0, Pick::Load);
    let within_one: Vec<Divide> = strict.chain([afresh]).collect();
    for pool in POOLS {
        let floor = run(pool, 0, Divide::Strict(Rule::Remainders), &one);
        for &divide in &within_one {
            let out = run(pool, 0, divide, &arrivals);
            assert_eq!(
                (out.waited, out.ticks),
                (floor.waited, floor.ticks),
                "pool {pool}, {divide:?}"
            );
        }
        // A wider dial is not promised this, and on this week does not keep it.
        let wider = run(pool, 0, Divide::Within(1, Pick::Load), &arrivals);
        assert!(wider.waited > floor.waited);
    }
}

#[test]
fn width_zero_is_the_checked_kernel_cut_made_afresh_whatever_the_pick() {
    let arrivals = [vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    for warm in WARM {
        for pool in POOLS {
            let cut = run(pool, warm, Divide::Strict(Rule::Cut), &arrivals);
            for pick in PICKS {
                let dial = Divide::Within(0, pick);
                assert_eq!(run(pool, warm, dial, &arrivals), cut);
            }
        }
    }
}

#[test]
fn a_fixed_pool_does_what_the_following_study_s_plant_does_at_a_fixed_size() {
    let day = &[vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    for warm in WARM {
        for pool in POOLS {
            for (name, rule) in STRICT {
                let plant = Plant { rate: 1, warm };
                let theirs = plant.run(Size::Fixed(pool), rule, day).unwrap();
                let ours = run(pool, warm, Divide::Strict(rule), day);
                let same = Outcome {
                    ticks: theirs.ticks(),
                    paid: theirs.paid,
                    peak: theirs.peak,
                    waited: theirs.waited(),
                    moved: theirs.moved,
                    warming: theirs.warming,
                };
                assert_eq!(ours, same, "warm-up {warm}, pool {pool}, {name}");
            }
        }
    }
}

#[test]
fn the_dial_moves_the_fewest_workers_that_bring_every_class_within_the_width() {
    let mut cases = 0;
    // Every division held of none to five workers, so the pool may also
    // grow or shrink to its new size.
    let helds: Vec<Vec<u64>> = (0..=5).flat_map(|had| placings(had, 3)).collect();
    for pool in 1..=5u64 {
        let all = placings(pool, 3);
        for weights in (1..=4).flat_map(|total| placings(total, 3)) {
            let tick = tick(&weights, pool);
            let centre = rules::divide(Rule::Cut, &[0; 3], &tick).unwrap();
            for held in &helds {
                for width in 0..=pool {
                    let inside = |counts: &&Vec<u64>| {
                        let near = |(&n, &c): (&u64, &u64)| n.abs_diff(c) <= width;
                        counts.iter().zip(&centre).all(near)
                    };
                    let least = all.iter().filter(inside).map(|to| rules::moved(held, to));
                    let least = least.min();
                    // The count the note gives: `up` workers short of the
                    // lower ends, `down` over the upper ends, and a pool
                    // that grows by `grows`.
                    let each = held.iter().zip(&centre);
                    let up: u64 = each
                        .clone()
                        .map(|(&h, &c)| c.saturating_sub(width).saturating_sub(h))
                        .sum();
                    let down: u64 = each
                        .map(|(&h, &c)| h.saturating_sub((c + width).min(pool)))
                        .sum();
                    let grows = i128::from(pool) - i128::from(held.iter().sum::<u64>());
                    let count = (2 * i128::from(up) - grows).max(2 * i128::from(down) + grows);
                    for pick in PICKS {
                        let next = within(width, pick, held, &tick).unwrap();
                        assert!(inside(&&next) && next.iter().sum::<u64>() == pool);
                        let moved = rules::moved(held, &next);
                        assert_eq!(
                            (Some(moved), i128::try_from(moved).unwrap()),
                            (least, count),
                            "{held:?} by {:?} within {width}, {pick:?}",
                            tick.weights
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 50_000);
}

#[test]
fn the_pick_decides_only_which_class_gives_or_takes() {
    // The cut is 5, 1, 0. Within two of it the first class must rise to
    // three and one worker must come from the second or the third: the
    // third has no job waiting.
    let gives = tick(&[5, 1, 0], 6);
    assert_eq!(
        within(2, Pick::Load, &[2, 2, 2], &gives),
        Some(vec![3, 2, 1])
    );
    assert_eq!(
        within(2, Pick::First, &[2, 2, 2], &gives),
        Some(vec![3, 1, 2])
    );
    // The cut is 0, 1, 5. Within two of it the first class must fall to two
    // and the third rise to three; the sixth worker goes to the second
    // class, one job to two workers, or the third, five jobs to four.
    let takes = tick(&[0, 1, 5], 6);
    assert_eq!(
        within(2, Pick::Load, &[6, 0, 0], &takes),
        Some(vec![2, 0, 4])
    );
    assert_eq!(
        within(2, Pick::First, &[6, 0, 0], &takes),
        Some(vec![2, 1, 3])
    );
}

#[test]
fn an_empty_pool_takes_the_cut_and_a_pool_of_another_size_is_brought_to_the_new_one() {
    let tick = tick(&[3, 1], 4);
    for pick in PICKS {
        assert_eq!(within(5, pick, &[0, 0], &tick), Some(vec![3, 1]));
        assert_eq!(within(0, pick, &[1, 3], &tick), Some(vec![3, 1]));
        assert_eq!(within(u64::MAX, pick, &[1, 3], &tick), Some(vec![1, 3]));
        // Two held and four to place. The cut is 3, 1: the first class must
        // reach two, and the fourth worker goes to it too under either pick.
        assert_eq!(within(1, pick, &[1, 1], &tick), Some(vec![3, 1]));
        assert_eq!(within(1, pick, &[4], &tick), None);
        assert_eq!(within(1, pick, &[u64::MAX, 1], &tick), None);
    }
    // Six held and four to place. The second class must fall to two, and one
    // more worker must go: the first class with room is the first, and the
    // one left with more workers for each job waiting is the second.
    assert_eq!(within(1, Pick::First, &[3, 3], &tick), Some(vec![2, 2]));
    assert_eq!(within(1, Pick::Load, &[3, 3], &tick), Some(vec![3, 1]));
}

#[test]
fn a_following_size_has_no_answer_only_when_none_fits() {
    let open = Size::Follow(Follow::at(1));
    let capped = Size::Follow(Follow {
        cap: Some(4),
        ..Follow::at(1)
    });
    // More jobs than there are sizes: a cap answers with the cap, and
    // without one no size fits.
    assert_eq!(sized(capped, 0, u128::MAX), Some(4));
    assert_eq!(sized(open, 0, u128::MAX), None);
    assert_eq!(sized(open, 0, u128::from(u64::MAX)), Some(u64::MAX));
    let two = Size::Follow(Follow::at(2));
    assert_eq!(sized(two, 0, u128::from(u64::MAX) + 1), Some(1 << 63));
    // Nine jobs in four minutes ask for three workers; a slack of two holds
    // five and lets six fall to five.
    let slack = Size::Follow(Follow {
        slack: 2,
        ..Follow::at(4)
    });
    assert_eq!(
        [1, 5, 6].map(|held| sized(slack, held, 9)),
        [Some(3), Some(5), Some(5)]
    );
    // A horizon of no minutes is not a rule, and a fixed size is itself.
    assert_eq!(sized(Size::Follow(Follow::at(0)), 0, 5), None);
    assert_eq!(sized(Size::Fixed(7), 3, 100), Some(7));
}

#[test]
fn a_run_that_never_ends_is_told_from_one_that_only_stalls() {
    let done = |pool: u64, ticks: u64, waited, moved, warming| {
        Some(End::Done(Outcome {
            ticks,
            paid: u128::from(pool) * u128::from(ticks),
            peak: if ticks > 0 { pool } else { 0 },
            waited,
            moved,
            warming,
        }))
    };
    let stranded = |minute, jobs| Some(End::Stranded { minute, jobs });
    // Two workers take the first two classes. The next jobs are in the last
    // two, whose centres are one worker each: every class is within one
    // worker of its centre, so nobody moves and nothing is finished again.
    let stall = [vec![1, 1, 0, 0], vec![0, 0, 1, 1]];
    // Five more jobs in the third class bring its centre to two, and one
    // worker must cross. It finishes that class, then the centre of the
    // fourth reaches two and the other crosses.
    let rescued = [stall[0].clone(), stall[1].clone(), vec![0, 0, 5, 0]];
    // A minute with no arrivals in it only delays the verdict.
    let padded = [stall[0].clone(), stall[1].clone(), vec![0; 4]];
    for pick in PICKS {
        let dial = Divide::Within(1, pick);
        assert_eq!(fixed(2, 0, dial, &stall), stranded(2, 2));
        assert_eq!(fixed(2, 0, dial, &rescued), done(2, 9, 23, 6, 0));
        assert_eq!(fixed(2, 0, dial, &padded), stranded(3, 2));
        // Workers still warming are not a stall: the first two jobs are
        // finished in minute 3, and minute 4 is the first to change nothing.
        assert_eq!(fixed(2, 3, dial, &stall), stranded(4, 2));
        // Width zero follows the centre and ends.
        let afresh = Divide::Within(0, pick);
        assert_eq!(fixed(2, 0, afresh, &stall), done(2, 2, 0, 6, 0));
    }
    // A width no less than the pool never moves a worker.
    let late = [vec![1, 0], vec![0, 1]];
    let frozen = Divide::Within(2, Pick::Load);
    assert_eq!(fixed(2, 0, frozen, &late), stranded(2, 1));
    let narrower = Divide::Within(1, Pick::Load);
    assert_eq!(fixed(2, 0, narrower, &late), done(2, 2, 0, 4, 0));
    // The same width ends when the first minute gives every class a worker.
    let even = [vec![1, 1], vec![3, 0]];
    assert_eq!(fixed(2, 0, frozen, &even), done(2, 4, 3, 2, 0));
    // An empty pool ends only if no job ever comes.
    let strict = Divide::Strict(Rule::Remainders);
    assert_eq!(fixed(0, 0, strict, &late), stranded(2, 2));
    let none = [vec![0, 0], vec![0, 0]];
    assert_eq!(fixed(0, 0, strict, &none), done(0, 2, 0, 0, 0));
    // One worker that warms for three minutes finishes its job in minute 3.
    assert_eq!(fixed(1, 3, strict, &[vec![1]]), done(1, 4, 3, 1, 3));
    // Rows of different lengths have no answer, and no rows end at once.
    assert_eq!(fixed(2, 0, strict, &[vec![1, 0], vec![1]]), None);
    assert_eq!(fixed(2, 3, strict, &[]), done(2, 0, 0, 0, 0));
}

#[test]
fn the_kept_width_is_the_narrowest_that_waited_least() {
    let day = &[vec![8, 0, 3, 0], vec![0, 8, 0, 3], vec![0; 4]];
    // With no warm-up the cut made afresh waits what the undivided pool
    // waits, so no width waits less and the narrowest is zero.
    for pool in POOLS {
        let afresh = run(pool, 0, Divide::Within(0, Pick::Load), day).waited;
        assert_eq!(narrowest(pool, 0, Pick::Load, day), (0, afresh));
    }
    let (width, waited) = narrowest(24, 3, Pick::Load, day);
    let each = |other: u64| run(24, 3, Divide::Within(other, Pick::Load), day).waited;
    assert_eq!(waited, each(width));
    assert!(WIDTHS.into_iter().all(|other| each(other) >= waited));
    let narrower = WIDTHS.into_iter().filter(|&other| other < width);
    assert!(narrower.into_iter().all(|other| each(other) > waited));
}

/// Every table of two minutes for `classes` classes with at most two jobs
/// arriving in a class in a minute.
fn tables(classes: usize) -> impl Iterator<Item = Vec<Vec<u64>>> {
    let cells = u32::try_from(2 * classes).unwrap();
    (0..3u32.pow(cells)).map(move |mut code| {
        let mut cell = || {
            let jobs = u64::from(code % 3);
            code /= 3;
            jobs
        };
        let minutes = (0..2).map(|_| (0..classes).map(|_| cell()).collect());
        minutes.collect()
    })
}

#[test]
fn every_small_run_ends_or_stays_stranded_and_a_width_under_the_pool_needs_four_classes() {
    let mut narrow = [0usize; 2];
    for (at, classes) in [3usize, 4].into_iter().enumerate() {
        for rows in tables(classes) {
            let mut idle = rows.clone();
            idle.extend(vec![vec![0; classes]; 5]);
            for (pool, warm) in [(1, 0), (1, 2), (2, 0), (2, 2), (3, 0), (3, 2)] {
                for (_, rule) in STRICT {
                    let end = fixed(pool, warm, Divide::Strict(rule), &rows);
                    assert!(matches!(end, Some(End::Done(_))), "{rows:?} {pool} {warm}");
                }
                for (pick, width) in PICKS
                    .into_iter()
                    .flat_map(|pick| (0..=3).map(move |w| (pick, w)))
                {
                    let dial = Divide::Within(width, pick);
                    let end = fixed(pool, warm, dial, &rows).unwrap();
                    let End::Stranded { minute, jobs } = end else {
                        continue;
                    };
                    assert!(width > 0 && jobs > 0, "{rows:?} {pool} {warm} {width}");
                    // Five minutes with no arrivals later the same jobs wait.
                    let later = End::Stranded {
                        minute: minute.max(7),
                        jobs,
                    };
                    assert_eq!(fixed(pool, warm, dial, &idle), Some(later));
                    narrow[at] += usize::from(width < pool);
                }
            }
        }
    }
    assert!(narrow[0] == 0 && narrow[1] > 0, "{narrow:?}");
}
