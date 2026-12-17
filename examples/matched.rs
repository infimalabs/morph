//! A pool that follows its backlog against the cheapest fixed pool that
//! waits no more, on a real week, when both may hold their division within a
//! width of the checked cut.
//!
//! ```sh
//! cargo run --release --example matched
//! ```

#[allow(dead_code)]
#[path = "follow/plant.rs"]
mod plant;
#[allow(dead_code)]
#[path = "classes/pool.rs"]
mod pool;
#[allow(dead_code)]
#[path = "redivide/rules.rs"]
mod rules;
#[allow(dead_code)]
#[path = "hunt/shop.rs"]
mod shop;
#[path = "matched/soaked.rs"]
mod soaked;
#[allow(dead_code)]
#[path = "flux/soaked_branches.rs"]
mod soaked_branches;
#[cfg(test)]
#[path = "matched/tests.rs"]
mod tests;
#[allow(dead_code)]
#[path = "day_ahead/week.rs"]
mod week;

use plant::{Follow, Size};
use pool::{Divide, Outcome, Pick, completed};
use rules::{Absorb, Rule};
use week::{DAY, submits};

/// Minutes a worker new to a class takes to become ready.
const WARM: [u64; 4] = [0, 1, 3, 10];
/// The slack of the following rule carried from the week replay, whose
/// horizon is one more than the warm-up.
const SLACK: u64 = 8;
/// Every other horizon and slack run.
const HORIZONS: [u64; 5] = [1, 2, 4, 8, 16];
const SLACKS: [u64; 3] = [0, 4, 16];
/// The largest fixed pool run; every size from one worker up to it is.
const POOLS: u64 = 128;
/// The divisions kept strictly within one worker of exact share: one made
/// afresh by largest remainders, and three that hold what they have until a
/// limit forces a move, which the first class with room, the one furthest
/// behind or the one soonest at its limit then absorbs.
const STRICT: [(&str, Rule); 4] = [
    ("afresh", Rule::Remainders),
    ("held, first", Rule::Hold(Absorb::First)),
    ("held, behind", Rule::Hold(Absorb::Owed)),
    ("held, soonest", Rule::Hold(Absorb::Soonest)),
];
/// Workers each class may be from the checked cut.
const WIDTHS: [u64; 6] = [0, 1, 2, 4, 8, 16];
/// Every division has a place: the strict ones, then the widths.
const DIVISIONS: usize = STRICT.len() + WIDTHS.len();

/// The division at a place.
fn divide(place: usize) -> Divide {
    match STRICT.get(place) {
        Some(&(_, rule)) => Divide::Strict(rule),
        None => Divide::Within(WIDTHS[place - STRICT.len()], Pick::Load),
    }
}

/// A size that follows the jobs waiting at this horizon and slack.
fn follow(horizon: u64, slack: u64) -> Size {
    Size::Follow(Follow {
        slack,
        ..Follow::at(horizon)
    })
}

/// Every following rule run at a warm-up, as horizon and slack: the carried
/// rule first.
fn following(warm: u64) -> impl Iterator<Item = (u64, u64)> {
    let swept = HORIZONS.into_iter();
    let swept = swept.flat_map(|horizon| SLACKS.map(|slack| (horizon, slack)));
    [(warm + 1, SLACK)].into_iter().chain(swept)
}

/// One run: the pool's size when it is fixed, the place of its division,
/// and what it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    pool: u64,
    place: usize,
    out: Outcome,
}

/// Every run of a size that ends, one for each place in `places`.
fn runs(
    size: Size,
    warm: u64,
    places: std::ops::Range<usize>,
    arrivals: &[Vec<u64>],
) -> impl Iterator<Item = Run> {
    let pool = match size {
        Size::Fixed(pool) => pool,
        Size::Follow(_) => 0,
    };
    places.filter_map(move |place| {
        let out = completed(size, warm, divide(place), arrivals)?;
        Some(Run { pool, place, out })
    })
}

/// Every fixed pool from one worker to POOLS under every division.
fn fixed(warm: u64, arrivals: &[Vec<u64>]) -> Vec<Run> {
    let pools = (1..=POOLS).map(Size::Fixed);
    let all = pools.flat_map(|size| runs(size, warm, 0..DIVISIONS, arrivals));
    all.collect()
}

/// The fixed pools' runs at each warm-up, in WARM order, a thread for each.
fn tables(arrivals: &[Vec<u64>]) -> Vec<Vec<Run>> {
    std::thread::scope(|scope| {
        let threads = WARM.map(|warm| scope.spawn(move || fixed(warm, arrivals)));
        let tables = threads.into_iter().map(|thread| thread.join());
        tables.map(|table| table.expect("runs that end")).collect()
    })
}

/// The run of the width that waited least under a following size, the
/// narrowest on a tie. A width that never ended is passed over.
fn least(size: Size, warm: u64, arrivals: &[Vec<u64>]) -> Run {
    let widths = runs(size, warm, STRICT.len()..DIVISIONS, arrivals);
    widths
        .min_by_key(|run| (run.out.waited, run.place))
        .expect("width zero, which always ends")
}

/// The run that paid least among those at the first `places` places that
/// waited no more than `waited`; on a tie the smaller pool, then the
/// earlier place. None when none did.
fn cheapest(fixed: &[Run], places: usize, waited: u128) -> Option<Run> {
    let allowed = fixed.iter().filter(|run| run.place < places);
    let enough = allowed.filter(|run| run.out.waited <= waited);
    enough
        .min_by_key(|run| (run.out.paid, run.pool, run.place))
        .copied()
}

/// `paid` as a share of `of`, rounded in units of one tenth of a percent.
fn share(paid: u128, of: u128) -> u128 {
    (2_000 * paid + of) / (2 * of)
}

/// Identical columns for both fixed baselines, including when neither qualifies.
fn print_fixed(run: Option<Run>, following_paid: u128) {
    let Some(run) = run else {
        print!(
            "  {:>4}  {:<13}  {:>7}  {:>7}  {:>6}",
            "-", "-", "-", "-", "-"
        );
        return;
    };
    print!("  {:>4}  ", run.pool);
    if let Some(&(name, _)) = STRICT.get(run.place) {
        print!("{name:<13}");
    } else {
        print!("within {:<6}", WIDTHS[run.place - STRICT.len()]);
    }
    let tenths = share(following_paid, run.out.paid);
    print!(
        "  {:>7}  {:>7}  {:>3}.{}%",
        run.out.paid,
        run.out.waited,
        tenths / 10,
        tenths % 10
    );
}

fn yes(flag: bool) -> &'static str {
    if flag { "yes" } else { "no" }
}

/// What the choices kept from one day did on the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Kept {
    /// The width that waited least under the carried rule the day before.
    width: u64,
    /// That width's run on the judged day; None when it never ends.
    ours: Option<Outcome>,
    /// The fixed pool that paid least the day before among those that
    /// waited no more than that width did there, as it ran on the judged
    /// day; None when there was none or it never ends.
    theirs: Option<Run>,
}

/// Choose a width and a fixed pool on `before` and run both on `day`.
fn judge(warm: u64, before: &[Vec<u64>], day: &[Vec<u64>]) -> Kept {
    let size = follow(warm + 1, SLACK);
    let kept = least(size, warm, before);
    let fixed = cheapest(&fixed(warm, before), DIVISIONS, kept.out.waited);
    let again = |run: Run| {
        let out = completed(Size::Fixed(run.pool), warm, divide(run.place), day)?;
        Some(Run { out, ..run })
    };
    Kept {
        width: WIDTHS[kept.place - STRICT.len()],
        ours: completed(size, warm, divide(kept.place), day),
        theirs: fixed.and_then(again),
    }
}

/// One row for each day after the first at each warm-up: the width and the
/// fixed pool kept from the day before, then the sums and counts.
fn daily(arrivals: &[Vec<u64>]) {
    let days: Vec<&[Vec<u64>]> = arrivals.chunks(DAY).collect();
    let pairs = &days;
    let judged: Vec<Vec<Kept>> = std::thread::scope(|scope| {
        let threads = WARM.map(|warm| {
            scope.spawn(move || {
                let pairs = pairs.windows(2);
                pairs.map(|pair| judge(warm, pair[0], pair[1])).collect()
            })
        });
        let judged = threads.into_iter().map(|thread| thread.join());
        judged.map(|kept| kept.expect("runs that end")).collect()
    });
    println!(
        "\nChosen the day before. Under the carried rule the width that waited least on one day is run on"
    );
    println!(
        "the next. Beside it, run on that same next day, the fixed pool that paid least on the earlier day"
    );
    println!(
        "among those that waited no more than that width did there, of the same sizes and divisions. A"
    );
    println!(
        "day is its own {DAY} minutes of arrivals replayed alone from an empty pool until no job is left,"
    );
    println!(
        "and those minutes count. Days 2 to {} are judged.",
        days.len()
    );
    // Days the following pool paid less, waited no more, and did both.
    let (mut all, mut count) = ([0usize; 3], 0);
    let mut totals = Some([0u128; 4]);
    for (warm, kept) in WARM.into_iter().zip(judged) {
        println!(
            "\n  warm-up  day  width    paid   waited  peak  pool  division          paid   waited   share  paid less  waited no more"
        );
        // What the following pool paid and waited, then the fixed pool.
        let mut sums = Some([0u128; 4]);
        let mut won = [0usize; 3];
        for (at, kept) in kept.iter().enumerate() {
            // A day is compared when both runs end.
            let both = kept.ours.zip(kept.theirs);
            let less = both.map(|(ours, theirs)| ours.paid < theirs.out.paid);
            let no_more = both.map(|(ours, theirs)| ours.waited <= theirs.out.waited);
            print!("  {warm:>7}  {:>3}  {:>5}", at + 2, kept.width);
            match kept.ours {
                Some(out) => print!("  {:>6}  {:>7}  {:>4}", out.paid, out.waited, out.peak),
                None => print!("  {:>6}  {:>7}  {:>4}", "-", "-", "-"),
            }
            let paid = kept.ours.map_or(0, |out| out.paid);
            print_fixed(both.map(|(_, theirs)| theirs), paid);
            println!(
                "  {:>9}  {:>14}",
                less.map_or("-", yes),
                no_more.map_or("-", yes)
            );
            sums = sums.zip(both).map(|(sums, (ours, theirs))| {
                let day = [ours.paid, ours.waited, theirs.out.paid, theirs.out.waited];
                [0, 1, 2, 3].map(|at| sums[at] + day[at])
            });
            let (less, no_more) = (less == Some(true), no_more == Some(true));
            for (count, flag) in won.iter_mut().zip([less, no_more, less && no_more]) {
                *count += usize::from(flag);
            }
        }
        totals = totals
            .zip(sums)
            .map(|(all, warm)| [0, 1, 2, 3].map(|i| all[i] + warm[i]));
        print!("  {warm:>7}  {:>3}  {:>5}", "sum", "");
        // No sum when a day was not compared or none was judged.
        match sums.filter(|sums| sums[2] > 0) {
            Some([paid, waited, fixed_paid, fixed_waited]) => {
                let tenths = share(paid, fixed_paid);
                println!(
                    "  {paid:>6}  {waited:>7}  {:>4}  {:>4}  {:<13}  {fixed_paid:>7}  {fixed_waited:>7}  {:>3}.{}%",
                    "",
                    "",
                    "",
                    tenths / 10,
                    tenths % 10
                );
            }
            None => println!("  {:>6}  {:>7}", "-", "-"),
        }
        println!(
            "  warm-up {warm}: the following pool paid less on {} of {} days, waited no more on {}, and did both on {}",
            won[0],
            kept.len(),
            won[1],
            won[2]
        );
        for (all, won) in all.iter_mut().zip(won) {
            *all += won;
        }
        count += kept.len();
    }
    println!(
        "\n{} judged days at {} warm-ups: paid less in {} of {count} trials, waited no more in {}, both in {}",
        days.len().saturating_sub(1),
        WARM.len(),
        all[0],
        all[1],
        all[2]
    );
    match totals.filter(|sums| sums[2] > 0) {
        Some([paid, waited, fixed_paid, fixed_waited]) => println!(
            "Across trials (following vs fixed): {paid} vs {fixed_paid} worker-minutes paid; {waited} vs {fixed_waited} job-minutes waited."
        ),
        None => println!("Across trials: no complete comparison to sum."),
    }
}

/// One row for each following rule at each warm-up, then the counts.
fn compare(arrivals: &[Vec<u64>]) {
    // Rows paid less than the strict pool, less than the pool under any
    // division, and with no strict pool to compare.
    let (mut all, mut rows) = ([0usize; 3], 0);
    // Rows paid less than the pool under any division, and rows: first
    // where the horizon is at least the warm-up, then where it is shorter.
    let mut by_horizon = [[0usize; 2]; 2];
    for (warm, fixed) in WARM.into_iter().zip(tables(arrivals)) {
        println!(
            "\n  {:<23}  {:<28}  {:<45}  fixed, any division",
            "", "following", "fixed, strict"
        );
        println!(
            "  warm-up  horizon  slack  width    paid   waited  peak  pool  division          paid   waited   share  pool  division          paid   waited   share  less"
        );
        let (mut won, mut judged) = ([0usize; 3], 0);
        for (horizon, slack) in following(warm) {
            let ours = least(follow(horizon, slack), warm, arrivals);
            let (paid, waited) = (ours.out.paid, ours.out.waited);
            let strict = cheapest(&fixed, STRICT.len(), waited);
            let any = cheapest(&fixed, DIVISIONS, waited);
            let less = [strict, any].map(|run| run.is_some_and(|run| paid < run.out.paid));
            print!(
                "  {warm:>7}  {horizon:>7}  {slack:>5}  {:>5}  {paid:>6}  {waited:>7}  {:>4}",
                WIDTHS[ours.place - STRICT.len()],
                ours.out.peak
            );
            print_fixed(strict, paid);
            print_fixed(any, paid);
            println!("  {:>4}", if less[1] { "yes" } else { "no" });
            let counted = [less[0], less[1], strict.is_none()];
            for (count, counted) in won.iter_mut().zip(counted) {
                *count += usize::from(counted);
            }
            let side = &mut by_horizon[usize::from(horizon < warm)];
            *side = [side[0] + usize::from(less[1]), side[1] + 1];
            judged += 1;
        }
        println!(
            "  warm-up {warm}: the following pool paid less than the strict fixed pool in {} of {judged} rows, with none to compare in {}, and less than the fixed pool under any division in {} of {judged}",
            won[0], won[2], won[1]
        );
        for (all, won) in all.iter_mut().zip(won) {
            *all += won;
        }
        rows += judged;
    }
    println!(
        "\nAll warm-ups: less than the strict fixed pool in {} of {rows} rows, with none to compare in {}; less than the fixed pool under any division in {} of {rows}",
        all[0], all[2], all[1]
    );
    let [long, short] = by_horizon;
    println!(
        "Where the horizon is at least the warm-up: less than the fixed pool under any division in {} of {} rows; where it is shorter, in {} of {}",
        long[0], long[1], short[0], short[1]
    );
}

fn main() {
    let arrivals = submits();
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--soaked")) {
        soaked::print(&arrivals);
        return;
    }
    let jobs: u64 = arrivals.iter().flatten().sum();
    let classes = arrivals.first().map_or(0, Vec::len);
    println!(
        "{jobs} jobs in {classes} classes arrive minute by minute for {} minutes. A pool whose size follows the jobs",
        arrivals.len()
    );
    println!(
        "waiting holds each class within a width of the quota-checked cut: of widths 0, 1, 2, 4, 8 and 16"
    );
    println!(
        "the one that waited least on the week. Beside it the fixed pool that paid least among those that"
    );
    println!(
        "waited no more, of every size from 1 to {POOLS} workers: once divided strictly within one worker of"
    );
    println!(
        "exact share by any of four rules, and once by any of those or any of the same widths. Both fixed"
    );
    println!(
        "pools are chosen knowing the week. Every run goes on after the last arrivals until no job is left,"
    );
    println!(
        "and those minutes count; a run that never ends is passed over. A worker new to a class warms up,"
    );
    println!(
        "and a ready worker finishes one job of its class a minute; that is a model, not a measurement."
    );
    println!(
        "Paid is the pool's size summed over the minutes; waited is the jobs left when each minute ended,"
    );
    println!(
        "summed; peak is the largest size the following pool reached; share is the following pool's paid"
    );
    println!(
        "over the fixed pool's, and less says whether it paid less than the fixed pool under any division."
    );
    println!(
        "Afresh is by largest remainders; held keeps what it has until a limit forces a move, which the"
    );
    println!(
        "first class with room, the one furthest behind or the one soonest at its limit absorbs. The first"
    );
    println!(
        "row of each warm-up is the rule carried from the week replay; a dash means no fixed pool run"
    );
    println!("waited no more.");
    compare(&arrivals);
    daily(&arrivals);
}
