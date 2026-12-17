use super::landed::Tally;
use super::week::{THIN, drawn, thin};
use super::*;

fn at(horizon: u64, hold: Hold) -> usize {
    place(Setting { horizon, hold }).expect("a setting that is run")
}

fn week() -> Vec<Stream> {
    streams(&week::generated())
}

#[test]
fn every_place_names_one_setting_and_no_other_setting_has_a_place() {
    for at in 0..SETTINGS {
        assert_eq!(place(setting(at)), Some(at));
    }
    let outside = [
        (3, Hold::Spare(0)),
        (1, Hold::Spare(SPARES as u64 + 1)),
        (1, Hold::Release(CHARGES.len())),
    ];
    for (horizon, hold) in outside {
        assert_eq!(place(Setting { horizon, hold }), None);
    }
}

#[test]
fn the_week_is_read_as_itself_its_thinnings_its_lots_and_its_classes() {
    let streams = week();
    assert_eq!(streams.len(), 11);
    assert!(streams.iter().all(|stream| stream.jobs.len() == 7 * DAY));
    let classes = &streams[streams.len() - 4..];
    for (minute, &whole) in streams[0].jobs.iter().enumerate() {
        let parts: u64 = classes.iter().map(|class| class.jobs[minute]).sum();
        assert_eq!(parts, whole);
    }
    assert!(
        self::streams(&[])
            .iter()
            .all(|stream| stream.jobs.is_empty())
    );
}

#[test]
fn a_thinned_stream_has_kept_every_kth_job_by_the_end_of_every_minute() {
    let whole = &week()[0].jobs;
    for every in THIN {
        let (mut arrived, mut kept) = (0, 0);
        for (jobs, thinned) in whole.iter().zip(thin(whole, every)) {
            arrived += jobs;
            kept += thinned;
            assert_eq!(kept, arrived / every);
        }
    }
    assert_eq!(thin(&[3, 0, 6], 4), [0, 0, 2]);
    assert_eq!(thin(&[], 4), []);
}

#[test]
fn a_lot_keeps_the_same_jobs_however_they_fall_into_minutes() {
    let total = |jobs: &[u64], every| drawn(jobs, every).iter().sum::<u64>();
    for every in THIN {
        assert_eq!(total(&[300, 0, 700], every), total(&[1_000], every));
        assert_eq!(total(&[1; 1_000], every), total(&[1_000], every));
        let minutes = drawn(&[5, 0, 9, 2], every);
        assert!(
            minutes
                .iter()
                .zip([5, 0, 9, 2])
                .all(|(kept, jobs)| *kept <= jobs)
        );
    }
    assert_eq!(drawn(&[7, 7], 1), [7, 7]);
    assert_eq!(drawn(&[], 4), []);
}

#[test]
fn the_station_charges_release_by_the_plastic_and_golden_ratios() {
    let near = |charge: f64, factor: f64| {
        let ratio = ratio(charge);
        (ratio.up as f64 / ratio.per as f64 - factor).abs() < 1e-6
    };
    assert!(near(1.0, 1.324_717_957));
    assert!(near(2.0, 1.618_033_989));
    let next = |hold| pool::sized(size(Setting { horizon: 1, hold }), 1_000, 0);
    assert_eq!(CHARGES[5..], [1.0, 2.0]);
    assert_eq!(next(Hold::Release(5)), Some(754));
    assert_eq!(next(Hold::Release(6)), Some(618));
    assert_eq!(next(Hold::Spare(16)), Some(16));
    assert_eq!(next(Hold::Spare(0)), Some(0));
}

#[test]
fn a_run_is_paid_and_waited_as_worked_by_hand() {
    // Three jobs, an empty minute, one job. With no warm-up three workers
    // serve the first minute and one the third: 4 paid, none waited. With
    // a spare worker one is also held through the empty minute: 5 paid.
    let rows = rows(&[3, 0, 1]);
    assert_eq!(ran(at(1, Hold::Spare(0)), 0, &rows), [4, 0]);
    assert_eq!(ran(at(1, Hold::Spare(1)), 0, &rows), [5, 0]);
    // With a minute of warm-up the three jobs wait a minute while three
    // workers warm, are served in the second, and one worker stays for the
    // last job: 3 + 3 + 1 paid, 3 waited. A spare worker adds one minute.
    assert_eq!(ran(at(1, Hold::Spare(0)), 1, &rows), [7, 3]);
    assert_eq!(ran(at(1, Hold::Spare(1)), 1, &rows), [8, 3]);
    // A horizon of two takes two workers for three jobs: 2 + 2 + 1 + 1
    // paid, and the jobs wait 3 + 1 + 1.
    assert_eq!(ran(at(2, Hold::Spare(0)), 1, &rows), [6, 5]);
    assert_eq!(cost([7, 3], (1, 4)), 31);
    assert_eq!(cost([7, 3], (1, 1)), 10);
    assert_eq!(cost([7, 3], (4, 1)), 19);
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn tied_optimal_spares_can_reach_the_grid_edge_without_being_selected() {
    let arrivals = week::submits();
    let last: Vec<_> = arrivals[DAY - 90..DAY].iter().map(|row| row[3]).collect();
    let runs = sweep(3, &last);
    let price = (4, 1);
    assert_eq!(least(&runs, price, spare), at(2, Hold::Spare(1)));
    for spare in [1, 48] {
        assert_eq!(runs[at(2, Hold::Spare(spare))], [64, 4]);
    }
    assert_eq!(spare_limits(&runs, price), [1, 48]);
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_whole_week_runs_as_the_combined_study_prints_it_undivided() {
    let rows = rows(&streams(&week::submits())[0].jobs);
    assert_eq!(ran(at(2, Hold::Spare(8)), 1, &rows), [166_092, 90_648]);
    assert_eq!(ran(at(4, Hold::Spare(8)), 3, &rows), [161_586, 308_081]);
}

#[test]
fn the_least_cost_is_taken_among_the_settings_allowed_and_a_tie_goes_to_the_first() {
    let mut runs = vec![[100, 100]; SETTINGS];
    let (first, second) = (at(2, Hold::Spare(3)), at(4, Hold::Spare(1)));
    let freed = at(1, Hold::Release(2));
    runs[first] = [7, 3];
    runs[second] = [7, 3];
    runs[freed] = [4, 5];
    assert_eq!(least(&runs, UNIT, any), freed);
    assert_eq!(least(&runs, UNIT, release), freed);
    assert_eq!(least(&runs, UNIT, spare), first);
    assert_eq!(least(&runs, (4, 1), any), first);
}

#[test]
fn a_spare_is_scaled_by_a_share_or_by_its_root_to_whole_workers() {
    assert_eq!(scaled(16, 1, 4, Round::Nearest), Some(4));
    assert_eq!(scaled(16, 1, 64, Round::Nearest), Some(0));
    assert_eq!(scaled(16, 3, 32, Round::Nearest), Some(2));
    assert_eq!(scaled(16, 1, 4, Round::Up), Some(4));
    assert_eq!(scaled(16, 1, 64, Round::Up), Some(1));
    assert_eq!(scaled(16, 1, 4, Round::Root), Some(8));
    assert_eq!(scaled(16, 1, 64, Round::Root), Some(2));
    // 10 times the root of 1/16 is 2.5, and a half goes up; 10 times the
    // root of 1/2 is 7.07 and 3 times it is 2.12.
    assert_eq!(scaled(10, 1, 16, Round::Root), Some(3));
    assert_eq!(scaled(10, 1, 2, Round::Root), Some(7));
    assert_eq!(scaled(3, 1, 2, Round::Root), Some(2));
    for round in [Round::Nearest, Round::Up, Round::Root] {
        assert_eq!(scaled(16, 5, 5, round), Some(16));
        assert_eq!(scaled(0, 1, 4, round), Some(0));
        assert_eq!(scaled(16, 0, 4, round), Some(0));
        assert_eq!(scaled(16, 0, 0, round), None);
    }
}

#[test]
fn a_case_is_placed_by_how_far_it_is_above_its_least_cost() {
    let rungs = [
        (100, 0),
        (105, 1),
        (106, 2),
        (110, 2),
        (111, 3),
        (125, 3),
        (126, 4),
    ];
    for (cost, placed) in rungs {
        assert_eq!(rung(cost, 100), placed);
    }
    assert_eq!(over(100, 100), 0);
    assert_eq!(over(105, 100), 50);
    assert_eq!(over(2_401_878, 2_374_670), 11);
    let case = |day, cost, best| Case {
        stream: 0,
        warm: 3,
        day,
        place: 0,
        cost,
        best,
    };
    // The second case is 10 above its best and the third 100 above, but
    // the second is further in proportion.
    let cases = [case(2, 100, 100), case(3, 20, 10), case(4, 1_000, 900)];
    let tally = tally(&cases);
    assert_eq!(tally.rungs, [1, 0, 0, 1, 1]);
    assert_eq!(tally.worst, Some(cases[1]));
    assert_eq!((tally.cost, tally.best), (1_120, 1_010));
    assert_eq!(self::tally(&[]), Tally::default());
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_whole_weeks_first_day_picks_for_a_quarter_of_its_jobs() {
    let streams = streams(&week::submits());
    let (whole, part) = (&streams[0], &streams[1]);
    let jobs = |stream: &Stream| {
        stream.jobs[..DAY]
            .iter()
            .map(|&jobs| u128::from(jobs))
            .sum()
    };
    let past = Past {
        own: &swept(3, &part.jobs),
        whole: &swept(3, &whole.jobs),
        day: 1,
        price: UNIT,
        jobs: [jobs(part), jobs(whole)],
    };
    let picks = |pick| setting(picked(pick, &past));
    let spare = |spare| Setting {
        horizon: 2,
        hold: Hold::Spare(spare),
    };
    assert_eq!(picks(Pick::AsIs), spare(16));
    assert_eq!(picks(Pick::BySize(Round::Nearest)), spare(4));
    assert_eq!(picks(Pick::BySize(Round::Up)), spare(4));
    assert_eq!(picks(Pick::BySize(Round::Root)), spare(8));
    let freed = Setting {
        horizon: 1,
        hold: Hold::Release(2),
    };
    assert_eq!((picks(Pick::Rate), CHARGES[2]), (freed, 0.125));
    let own = least(&past.own.days[0], UNIT, any);
    assert_eq!(picked(Pick::Own(2), &past), own);
}

#[test]
fn a_stations_spare_is_its_factor_times_the_jobs_a_minute_to_the_nearest() {
    // Ten jobs a minute times 0.453, 0.682, 1, 1.325 and 1.618.
    let spares = STATIONS.map(|charge| stationed(charge, 10, 1));
    assert_eq!(spares, [Some(5), Some(7), Some(10), Some(13), Some(16)]);
    assert_eq!(stationed(0.0, 30, 2), Some(15));
    assert_eq!(stationed(0.0, 3, 2), Some(2));
    assert_eq!(stationed(0.0, 1, 4), Some(0));
    assert_eq!(stationed(2.0, 0, 5), Some(0));
    assert_eq!(stationed(2.0, 5, 0), None);
    assert_eq!(stood(2, 0.0, 30, 2), Some(at(2, Hold::Spare(15))));
    assert_eq!(stood(2, 2.0, 1_000, 10), None);
    assert_eq!(stood(3, 0.0, 30, 2), None);
    assert_eq!(stood(2, 0.0, 30, 0), None);
}

#[test]
fn the_station_of_least_cost_is_found_among_the_station_spares_only() {
    let mut runs = vec![[100, 100]; SETTINGS];
    assert_eq!(station(&runs, UNIT, 10, 1), Some((1, -2.0)));
    runs[at(4, Hold::Spare(13))] = [7, 3];
    runs[at(2, Hold::Spare(12))] = [1, 1];
    assert_eq!(station(&runs, UNIT, 10, 1), Some((4, 1.0)));
    assert_eq!(least(&runs, UNIT, any), at(2, Hold::Spare(12)));
    // Twenty jobs a minute puts the plastic station's spare at 26.
    assert_eq!(station(&runs, UNIT, 20, 1), Some((1, -2.0)));
    assert_eq!(station(&runs, UNIT, 10, 0), None);
}

#[test]
fn a_factor_moves_with_its_charge_as_the_cubic_says() {
    // From m^3 = 1 + q m: 1/3 at the unit station, and the slope of the
    // factor everywhere.
    assert!((moved(0.0) - 1.0 / 3.0).abs() < 1e-12);
    for charge in [-1.5, -1.0, 0.0, 1.0, 1.5] {
        let slope = (factor(charge + 1e-4) - factor(charge - 1e-4)) / 2e-4;
        assert!((moved(charge) - slope).abs() < 1e-6);
    }
}

#[test]
fn the_jobs_of_earlier_days_are_those_before_the_day_picked_for() {
    let stream = Stream {
        name: String::new(),
        jobs: [vec![1; DAY], vec![3; DAY]].concat(),
    };
    assert_eq!(earlier(&stream, 0), 0);
    assert_eq!(earlier(&stream, 1), 1_440);
    assert_eq!(earlier(&stream, 2), 5_760);
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn station_and_held_picks_use_the_streams_own_jobs_a_minute() {
    let streams = streams(&week::submits());
    let (whole, part) = (&streams[0], &streams[1]);
    let past = Past {
        own: &swept(3, &part.jobs),
        whole: &swept(3, &whole.jobs),
        day: 1,
        price: UNIT,
        jobs: [earlier(part, 1), earlier(whole, 1)],
    };
    let picks = |pick| setting(picked(pick, &past));
    let picked = (
        past.jobs,
        picks(Pick::Dial(2, 4)),
        picks(Pick::Stations),
        picks(Pick::WholeStation),
    );
    let spare = |horizon, spare| Setting {
        horizon,
        hold: Hold::Spare(spare),
    };
    // 5001 jobs in 1440 minutes are 3.47 a minute, and 1.325 times that is
    // 4.6: five spare workers at the plastic station.
    let plastic = spare(2, 5);
    assert_eq!(picked, ([5_001, 20_004], plastic, plastic, plastic));
    let held = spare(8, 7);
    assert_eq!(picks(Pick::Held(held)), held);
    let alone = [
        Pick::Own(0),
        Pick::Stations,
        Pick::Dial(1, 0),
        Pick::Held(held),
    ];
    assert_eq!(alone.map(own), [true; 4]);
    assert_eq!(
        [Pick::AsIs, Pick::Rate, Pick::WholeStation].map(own),
        [false; 3]
    );
}
