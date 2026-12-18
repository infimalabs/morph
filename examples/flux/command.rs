//! The same catalog selects a replay and lists it in `--help`.
use std::ffi::{OsStr, OsString};

use crate::trials::thread_host::{Clock, TICK};
use crate::{google_minutes, read_counts, soaked_branches, trials};

#[derive(Clone, Copy)]
enum Route {
    Plain(fn()),
    Study(fn() -> Result<(), String>),
    Jobs(fn(&[u64])),
    Clocked(fn(&[u64], Clock), Clock),
    Classes(fn(&[Vec<u64>])),
    Recording(fn(&str, &[u64])),
    Reserves,
    Regroup,
    Retune,
}
use Route::*;

type Group = (&'static str, &'static [(&'static str, Route)]);
const GROUPS: &[Group] = &[
    (
        "Recordings",
        &[
            ("--changes", Jobs(crate::changes)),
            ("--unattended", Recording(trials::unattended::print)),
            ("--unattended-facts", Recording(trials::facts::print)),
            ("--reserves", Reserves),
            ("--nasa-holdout", Study(trials::reserves::nasa::print)),
            ("--reserve-reach", Study(trials::reserves::reach::print)),
            ("--derived-menus", Study(trials::reserves::derived::print)),
            (
                "--beam-menus",
                Study(trials::reserves::derived::beam::print),
            ),
            (
                "--priced-menus",
                Study(trials::reserves::derived::priced::print),
            ),
            (
                "--priced-confirmation",
                Study(trials::reserves::derived::priced::confirmation),
            ),
            (
                "--adjacent-menus",
                Study(trials::reserves::derived::adjacent::print),
            ),
            (
                "--full-grid",
                Study(trials::reserves::derived::full_grid::print),
            ),
            (
                "--matched-placement",
                Study(trials::reserves::derived::matched::print),
            ),
            ("--regroup", Regroup),
        ],
    ),
    (
        "Measurements",
        &[
            ("--hint", Plain(trials::hint::print)),
            ("--shared", Plain(trials::shared::print)),
            ("--depth", Jobs(trials::depth::print)),
            ("--shapes", Jobs(trials::shapes::print)),
            ("--history", Plain(trials::history::print)),
            ("--sensor-inputs", Plain(trials::sensors::print)),
            ("--look-when", Jobs(trials::look_when::print)),
            ("--surprise", Jobs(trials::surprise::print)),
        ],
    ),
    (
        "Arrivals and reserves",
        &[
            ("--allowance", Jobs(trials::allowance::print)),
            (
                "--adaptive-reserves",
                Study(trials::reserves::adaptive::print),
            ),
            (
                "--reserve-review-trace",
                Study(trials::reserves::adaptive::trace),
            ),
            ("--live-sizes", Classes(trials::sizes::print)),
            ("--live-measured", Classes(trials::measured::print)),
            ("--live-forget", Classes(trials::forget::print)),
            ("--live-squared", Classes(trials::squared::print)),
            ("--steady-spans", Classes(trials::measured::steady_spans)),
            ("--live-stations", Classes(trials::stations::print)),
            ("--live-clearing", Classes(trials::clearing::print)),
            ("--live-prices", Classes(trials::prices::print)),
            ("--price-reserve", Classes(trials::prices::reserve::print)),
            ("--live-shifts", Jobs(trials::shifts::print)),
            ("--generated-streams", Jobs(trials::generated::print)),
            ("--daily-knobs", Jobs(trials::knobs::print)),
            ("--set-once", Jobs(trials::set_once::print)),
            ("--lull-release", Jobs(trials::lull::print)),
        ],
    ),
    (
        "Pools and workers",
        &[
            ("--return-host", Plain(trials::return_host::print)),
            ("--hash-cap", Plain(trials::hash_cap::print)),
            ("--executor-time", Plain(trials::executor_time::print)),
            ("--grow-shrink", Jobs(trials::demo::grow_shrink)),
            ("--live", Clocked(trials::live::print, Clock::Wall(TICK))),
            ("--live-facts", Jobs(trials::live_facts::print)),
            ("--shadow-delay", Jobs(trials::live_facts::delays)),
            ("--live-restart", Jobs(trials::restarted::print)),
            ("--live-kept", Jobs(trials::kept::print)),
            ("--live-hold", Jobs(trials::hold::print)),
            ("--shadow-starts", Jobs(trials::shadow_starts::print)),
            ("--three-kept", Jobs(trials::kept::shakedown)),
            ("--live-week", Jobs(trials::kept::unbroken)),
            ("--shadow-resize", Jobs(trials::resize::print)),
            ("--correct-backlog", Jobs(trials::correct_backlog::print)),
            ("--start-drift", Jobs(trials::start_drift::print)),
            (
                "--start-limits",
                Clocked(trials::live_limits::print, trials::live_limits::WALL),
            ),
        ],
    ),
    (
        "Replay comparisons",
        &[
            ("--jitter", Jobs(trials::jitter::print)),
            ("--order-utility", Jobs(trials::order_utility::print)),
            ("--surrogate", Jobs(trials::surrogate::print)),
            ("--review-clock", Study(trials::clock::print)),
            ("--retune-spares", Retune),
            (
                "--share-transitions",
                Jobs(trials::throttle::sharing::print),
            ),
            ("--sessions", Jobs(trials::sessions::print)),
            ("--tick-time", Jobs(trials::tick_time::print)),
            ("--exchange", Jobs(trials::exchange::print)),
            (
                "--soaked",
                Classes(|arrivals| {
                    let jobs: Vec<u64> = arrivals.iter().map(|row| row.iter().sum()).collect();
                    trials::soaked::print(&jobs);
                    soaked_branches::print(arrivals, 1);
                }),
            ),
            (
                "--soaked-flows",
                Jobs(|jobs| {
                    trials::soaked::print_stock();
                    trials::lull::soaked(jobs);
                    trials::set_once::soaked(jobs);
                    trials::jitter::print_hosts(jobs, true);
                }),
            ),
        ],
    ),
];

fn help() {
    println!(
        "Usage: flux [MODE [ARGS]]\nNo arguments: run the constructed worker-history example.\nRecorded modes read prepared files under target/replay unless given a caller path.\nSee the Flux entries in docs/examples/README.md for source preparation.\n-h, --help: list modes without running a replay."
    );
    for (group, routes) in GROUPS {
        println!("\n{group}:");
        for chunk in routes.chunks(3) {
            print!("  ");
            for (i, (name, route)) in chunk.iter().enumerate() {
                if i != 0 {
                    print!("  ");
                }
                let operands = match route {
                    Clocked(..) => " [wall]",
                    Recording(_) => " [PATH]",
                    Retune => " [PATH]",
                    Reserves => " [time|lookbacks|--range LOW-HIGH] [PATH]",
                    Regroup => " {seal|show|query|audit|cost|ranges} ...",
                    _ => "",
                };
                print!("{name}{operands}");
            }
            println!();
        }
    }
}

fn clock(mode: &OsStr, word: Option<OsString>, wall: Clock) -> Result<Clock, String> {
    match word {
        None => Ok(Clock::Work),
        Some(word) if word == "wall" => Ok(wall),
        Some(word) => Err(format!(
            "unknown clock {word:?} for {mode:?}; omit it for the work clock or pass wall"
        )),
    }
}

fn recording(report: fn(&str, &[u64]), path: Option<OsString>) -> Result<(), String> {
    if let Some(path) = path {
        report(&path.to_string_lossy(), &read_counts(path.as_ref())?);
    } else {
        report("the recorded week", &google_minutes()?);
    }
    Ok(())
}

fn require_end(mode: &OsStr, extra: Option<OsString>) -> Result<(), String> {
    match extra {
        Some(word) => Err(format!(
            "unexpected argument {word:?} for {mode:?}; see flux --help"
        )),
        None => Ok(()),
    }
}

pub(super) fn run(mut args: impl Iterator<Item = OsString>) -> Result<(), String> {
    let Some(mode) = args.next() else {
        trials::history::print();
        return Ok(());
    };
    if mode == "--help" || mode == "-h" {
        require_end(&mode, args.next())?;
        help();
        return Ok(());
    }
    let route = GROUPS
        .iter()
        .flat_map(|(_, group)| *group)
        .find(|(name, _)| mode == *name)
        .ok_or_else(|| format!("unknown Flux mode {mode:?}; see flux --help"))?
        .1;
    dispatch(&mode, route, args)
}

fn dispatch(
    mode: &OsStr,
    route: Route,
    mut args: impl Iterator<Item = OsString>,
) -> Result<(), String> {
    let end = |extra| require_end(mode, extra);
    match route {
        Regroup => trials::regrouping::run(args).map_err(|e| e.to_string()),
        Reserves => trials::reserves::run(args),
        Recording(report) => {
            let path = args.next();
            end(args.next())?;
            recording(report, path)
        }
        Retune => {
            let path = args.next();
            end(args.next())?;
            trials::clock::retune::print(path.as_deref().map(std::path::Path::new))
        }
        Plain(report) => end(args.next()).map(|()| report()),
        Study(report) => end(args.next()).and_then(|()| report()),
        Jobs(report) => {
            end(args.next())?;
            google_minutes().map(|jobs| report(&jobs))
        }
        Clocked(report, wall) => {
            let clock = clock(mode, args.next(), wall)?;
            end(args.next())?;
            google_minutes().map(|jobs| report(&jobs, clock))
        }
        Classes(report) => {
            end(args.next())?;
            trials::recording::trace(|row| row.to_vec())
                .map(|classes| report(&classes))
                .map_err(|error| error.to_string())
        }
    }
}
