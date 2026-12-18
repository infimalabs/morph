use super::*;

fn exhaustive(entry: &Entry, suffix: &[u64], tariff: Tariff) -> u128 {
    let n = STATIONS.len();
    (0..n.pow(suffix.len() as u32))
        .map(|mut word| {
            let mut pool = entry.pool.clone();
            let mut spare = entry.spare;
            let mut did = Did::default();
            for (t, &jobs) in suffix.iter().enumerate() {
                spare = STATIONS[word % n];
                word /= n;
                pool.minute(
                    band(spare),
                    tariff.warm,
                    (entry.now + t) as u64,
                    jobs,
                    &mut did,
                );
            }
            for t in entry.now + suffix.len().. {
                if pool.waiting == 0 {
                    break;
                }
                pool.minute(band(spare), tariff.warm, t as u64, 0, &mut did);
            }
            tariff.service(did) + u128::from(tariff.moving) * u128::from(pool.held)
        })
        .min()
        .unwrap()
}

#[test]
fn retune_offline_matches_exhaustive_settings_and_terminal_bill() {
    for workload in &WORKLOADS {
        for (warm, moving) in [(0, 0), (2, 4)] {
            let tariff = Tariff { warm, moving };
            let entry = Entry::after_prefix(&workload.jobs[..TRAIN], tariff);
            let suffix = &workload.jobs[TRAIN..];
            let best = offline(suffix, tariff, entry.clone());
            assert_eq!(
                best,
                exhaustive(&entry, suffix, tariff),
                "{} {warm}",
                workload.label
            );
            for arm in Choice::ALL {
                let bill = play(&workload.jobs, tariff, arm, entry.clone());
                assert!(best <= tariff.service(bill.did));
                if workload.label == "quiet" && matches!(arm, Choice::Physical) {
                    let hold = play(&workload.jobs, tariff, Choice::Hold, entry.clone());
                    assert_eq!((bill.timely, bill.did), (hold.timely, hold.did));
                    assert!(bill.total(tariff) > hold.total(tariff));
                }
            }
        }
    }
}

#[test]
fn retune_due_dates_change_the_actual_service_bill() {
    let tariff = Tariff { warm: 2, moving: 4 };
    let mut pools = [0, 1].map(|at| {
        let mut pool = Pool::default();
        pool.minute(Size::Fixed(15), tariff.warm, at, 0, &mut Did::default());
        pool
    });
    assert_eq!(
        pools.each_ref().map(|p| (p.waiting, p.held, p.ready())),
        [(0, 15, 0); 2]
    );
    let due = pools.each_mut().map(|pool| {
        let mut did = Did::default();
        pool.minute(band(15), tariff.warm, 2, 24, &mut did);
        (pool.waiting, tariff.service(did))
    });
    assert_eq!(due, [(9, 42), (24, 87)]);
}

#[test]
fn retune_during_drawdown_keeps_the_inherited_crew_and_ignores_future_arrivals() {
    let tariff = Tariff { warm: 0, moving: 0 };
    let jobs = [64, 0, 0, 0, 0, 24, 0, 0];
    let mut live = Entry::after_prefix(&jobs[..2], tariff);
    let mut release = Did::default();
    live.advance(jobs[2], tariff, &mut release);
    assert_eq!((live.pool.held, release.stopped), (16, 15));
    // The manual advance preserves its release receipt; restore the full
    // training prefix's review boundary before comparing decisions.
    live.due = TRAIN;

    let (spare, _) = live.physical_choice(tariff);
    assert_eq!(live.pool.held, 16);
    let mut changed_future = jobs;
    changed_future[TRAIN] = MAX_ARRIVALS;
    for choice in [Choice::Physical, Choice::Shadow] {
        let first = play(&jobs, tariff, choice, live.clone())
            .first
            .expect("opening review");
        assert_eq!(first.0, TRAIN);
        let changed = play(&changed_future, tariff, choice, live.clone()).first;
        assert_eq!(changed, Some(first));
    }
    live.review(spare);
    live.advance(0, tariff, &mut release);
    assert_eq!((live.pool.held, release.stopped), (7, 24));
}

#[test]
fn retune_restart_resumes_the_first_due_review_with_pending_crew() {
    let tariff = Tariff { warm: 2, moving: 4 };
    let jobs = [0, 0, 0, 48, 48, 0, 0, 0];
    let mut live = Entry::after_prefix(&jobs[..TRAIN], tariff);
    assert_eq!(live.physical_choice(tariff).0, live.spare);
    live.review(live.spare);
    live.advance(jobs[3], tariff, &mut Did::default());
    assert_eq!(
        (live.now, live.due, live.last, live.pool.ready()),
        (4, 5, 48, 0)
    );
    assert!(live.pool.held > 0);
    let checkpoint = live.clone();

    let mut uninterrupted = Did::default();
    let mut timely = live.advance(jobs[4], tariff, &mut uninterrupted);
    assert_eq!(live.now, live.due);
    let chosen = live.physical_choice(tariff).0;
    live.review(chosen);
    for &arrivals in &jobs[5..] {
        if live.now == live.due {
            live.review(live.physical_choice(tariff).0);
        }
        timely += live.advance(arrivals, tariff, &mut uninterrupted);
    }
    finish(
        &mut live.pool,
        live.spare,
        tariff,
        live.now,
        &mut uninterrupted,
    );

    let resumed = play(&jobs, tariff, Choice::Physical, checkpoint);
    assert_eq!(resumed.first, Some((5, chosen)));
    assert_eq!((resumed.timely, resumed.did), (timely, uninterrupted));
}

#[test]
fn retune_exogenous_gap_keeps_both_absolute_terminal_bills() {
    let losses: [[i128; 2]; 5] = [[2, 0], [4, 1], [0, 7], [0, 1], [6, 0]];
    for c in [0i128, 1, 3, 9] {
        let (mut bill0, mut gap) = (0, c); // initially at setting zero
        for (t, [a, b]) in losses.into_iter().enumerate() {
            let before_move1 = gap + b;
            bill0 += a.min(before_move1 + c);
            gap = (before_move1 - a).clamp(-c, c);

            let exact = [0, 1].map(|end| {
                (0..1 << (t + 1))
                    .map(|mask| {
                        let mut prev = 0;
                        let mut bill = 0;
                        for (i, fees) in losses[..=t].iter().enumerate() {
                            let here = (mask >> i) & 1;
                            bill += fees[here] + i128::from(here != prev) * c;
                            prev = here;
                        }
                        bill + i128::from(prev != end) * c
                    })
                    .min()
                    .unwrap()
            });
            assert_eq!([bill0, bill0 + gap], exact);
        }
    }
}
