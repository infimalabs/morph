//! Run a real thread pool through a recorded week with an imposed surge.
use super::kept::THREE;
use super::live_facts::{checked, fresh, gap};
use super::live_rule::{Changes, Ladder, Measure, Menu, Span};
use super::sizes::{self, mean};
use super::thread_host::{HOUR, SESSION};
use super::throttle::STATIONS;
use crate::DAY;

fn chart_scale<const N: usize>(lines: [&[u64]; N]) -> u64 {
    lines
        .into_iter()
        .flat_map(|s| s.chunks_exact(HOUR))
        .map(|h| h.iter().sum())
        .max()
        .unwrap()
}

/// One mark per hour, common linear scale in jobs/tick or workers, not
/// a chart of the peaks within each hour.
fn chart(label: &str, series: &[u64], peak_hour_sum: u64) {
    let marks = b".:-=+*#%@";
    print!("  {label:18} |");
    for hour in series.chunks_exact(HOUR) {
        let sum: u64 = hour.iter().sum();
        let i =
            ((sum * (marks.len() as u64 - 1) + peak_hour_sum / 2) / peak_hour_sum.max(1)) as usize;
        print!("{}", marks[i] as char);
    }
    println!("|");
}

/// The 240-tick candidate from the two-level comparison, not a span
/// inferred from this run or a new default for other streams.
pub(crate) fn grow_shrink(recorded: &[u64]) {
    const SPAN: usize = 240;
    let (name, jobs) = super::shifts::busy_day(recorded);
    let measured = Changes {
        menu: Menu::Measured(
            Measure::RootMeanSquare,
            Ladder::Proportions,
            Span::Last(SPAN),
        ),
        ..THREE
    };
    let arms = [("measured", measured), ("built-in", THREE)]
        .map(|(name, change)| (name.into(), fresh(SESSION.ticks as u64, change)));
    println!("A real thread pool through a surge and recovery. {name}.");
    println!(
        "Arrivals come from one recorded week of cluster submissions. The surge is imposed, not a second recording. A ready worker hashes one job per tick; workers can start in parallel and need {} ticks. Each tick stands for one minute and ends when its work is done.",
        SESSION.ticks
    );
    println!(
        "Numbers a caller set: 0. Both governors see the current queue. One measures arrivals over the last {SPAN} delivered ticks to set how many spare workers it will keep; the other uses the built-in spare counts {STATIONS:?}. The span came from the earlier comparison; the governor does not choose it here."
    );
    let runs = checked(&jobs, 0, SESSION, &arms, |_, arm| arm());
    let lines = [
        &jobs[..],
        &runs[0].sizes[..jobs.len()],
        &runs[1].sizes[..jobs.len()],
    ];
    let scale = chart_scale(lines);
    println!(
        "\nTime runs left to right. Each mark is one hourly mean, on the same scale all week: '.' is low and '@' is {:.1} jobs per minute or workers. Numbers beside each day are its means; the charts exclude the final drain.",
        scale as f64 / HOUR as f64
    );
    for (day, arrivals) in jobs.chunks_exact(DAY).enumerate() {
        let at = day * DAY;
        let measured = &lines[1][at..at + DAY];
        let builtin = &lines[2][at..at + DAY];
        println!(
            "Day {}: {:.1} arrivals/minute; {:.1} measured workers, {:.1} built-in workers",
            day + 1,
            mean(arrivals),
            mean(measured),
            mean(builtin)
        );
        chart("arrivals", arrivals, scale);
        chart("measured workers", measured, scale);
        chart("built-in workers", builtin, scale);
    }
    let after = sizes::run(&jobs, "parallel", SESSION, 0, &[]);
    let (once, size) = after.once;
    let (spare, daily) = (after.any(), after.daily());
    let best = after.band.min(once).min(spare).min(daily);
    println!(
        "\nDay one trains. From day two through the last job, pay one per ready or starting worker and one per waiting job at each tick end. Starts and stops below count changes over that billed period."
    );
    println!(
        "Known afterwards: best fixed band {}; fixed pool of {size} workers {once}; best fixed spare allowance {spare}; best daily spare bills added {daily}. Cheapest: {best}. The daily sum takes each day from a different fixed-allowance run if that was cheaper; it is not a schedule the governor could follow.",
        after.band
    );
    for ((label, _), r) in arms.iter().zip(&runs) {
        println!(
            "{label}: {} = {} ready + {} starting + {} waiting; {} starts, {} stops; {:+.2}% against cheapest (positive costs more).",
            r.bill(),
            r.holding,
            r.growing,
            r.waiting,
            r.starts,
            r.stops,
            gap(r.bill(), best)
        );
    }
    println!(
        "Each pool finished {} jobs, checksum {:016x}; each matched its thread-free replay at every tick and in all three bill parts. A work clock and one-tick jobs do not measure production latency.",
        runs[0].served, runs[0].digest
    );
}
