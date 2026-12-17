//! What bounding a pool's single step costs when its band of spare workers
//! is kept, on one stream.

use super::charge::{factor, ratio};
use super::landed::{COUNTS, Case, Tally, print_counts};
use super::plant::{Follow, Ratio, Size};
use super::{CHARGES, DAY, Did, HORIZONS, Held, MOVES, SPARES, WARM, apart, best, cost, replay};

/// The bands: at every horizon, every spare from none to the most run.
const BANDS: usize = HORIZONS.len() * (SPARES + 1);
/// No limit, then a limit both ways at each charge's factor.
const LIMITS: usize = CHARGES.len() + 1;

/// The horizon and the spare of a band.
fn band(at: usize) -> (u64, u64) {
    (HORIZONS[at / (SPARES + 1)], (at % (SPARES + 1)) as u64)
}

/// The size of a band that may also change by no more than the factor of a
/// charge in CHARGES a minute, either way.
pub(super) fn sized(horizon: u64, spare: u64, limit: Option<usize>) -> Size {
    let limit = limit.map(|charge| ratio(CHARGES[charge]));
    paired(horizon, spare, limit, limit)
}

fn paired(horizon: u64, spare: u64, grow: Option<Ratio>, shrink: Option<Ratio>) -> Size {
    Size::Follow(Follow {
        slack: spare,
        grow,
        shrink,
        ..Follow::at(horizon)
    })
}

/// Every band held all week under every limit at every warm-up: by warm-up,
/// by limit, by band and then by day. A thread for each warm-up and limit.
fn tables(jobs: &[u64]) -> Vec<Vec<Held>> {
    let swept = |warm: u64, limit: usize| {
        let run = |at: usize| {
            let (horizon, spare) = band(at);
            let size = sized(horizon, spare, limit.checked_sub(1));
            replay(|_| size, warm, jobs)
        };
        (0..BANDS).map(run).collect::<Held>()
    };
    std::thread::scope(|scope| {
        let warms = WARM.map(|warm| {
            let limits = (0..LIMITS).map(|limit| scope.spawn(move || swept(warm, limit)));
            limits.collect::<Vec<_>>()
        });
        let join = |threads: Vec<std::thread::ScopedJoinHandle<Held>>| {
            let helds = threads.into_iter().map(|thread| thread.join());
            helds.map(|held| held.expect("runs that end")).collect()
        };
        warms.into_iter().map(join).collect()
    })
}

/// The band of least cost, the first on a tie: the shorter horizon, then
/// the fewer spare.
fn least(costed: impl Fn(usize) -> u128) -> usize {
    (0..BANDS)
        .min_by_key(|&at| costed(at))
        .expect("at least one band")
}

fn print_limit(limit: usize) {
    match limit.checked_sub(1) {
        None => print!("   none"),
        Some(charge) => print!("  {:.3}", factor(CHARGES[charge])),
    }
}

/// The band of least cost over the week under each limit, at each price
/// and warm-up.
fn print_week(tables: &[Vec<Held>]) {
    println!(
        "
Chosen in hindsight over the week: at each price and warm-up, the band of least cost
under each limit, the first on a tie; `tied` counts the bands under that limit at that
cost. `over` is its cost above the least-cost band with no limit, and is below zero
when it costs less. `largest` is the most workers started or stopped in one minute.\n"
    );
    println!(
        "  price  warm-up  limit  horizon  spare       cost     over  started  stopped  largest  tied"
    );
    for moving in MOVES {
        for (warm, limits) in WARM.into_iter().zip(tables) {
            let weeks = |held: &Held| -> Vec<Did> {
                let week = |days: &Vec<Did>| days.iter().copied().reduce(Did::then);
                held.iter()
                    .map(|days| week(days).unwrap_or_default())
                    .collect()
            };
            let weeks: Vec<Vec<Did>> = limits.iter().map(weeks).collect();
            let costed = |limit: usize, at: usize| cost(weeks[limit][at], moving);
            let open = costed(0, least(|at| costed(0, at)));
            for (limit, week) in weeks.iter().enumerate() {
                let found = least(|at| costed(limit, at));
                let tied = (0..BANDS).filter(|&at| costed(limit, at) == costed(limit, found));
                let ((horizon, spare), did) = (band(found), week[found]);
                print!("  {moving:>5}  {warm:>7}");
                print_limit(limit);
                println!(
                    "  {horizon:>7}  {spare:>5}  {:>9}  {:>+6.1}%  {:>7}  {:>7}  {:>7}  {:>4}",
                    costed(limit, found),
                    apart(costed(limit, found), open) as f64 / 10.0,
                    did.started,
                    did.stopped,
                    did.jump,
                    tied.count()
                );
            }
        }
    }
}

/// Bands picked the day before under each limit, judged against the least
/// cost of any setting run on the day.
fn print_picked(tables: &[Vec<Held>], family: &[Held]) {
    println!(
        "
Picked the day before under each limit. A case is one of days 2 to 7 at one warm-up; the
pick is the band of least cost on the day before under that limit, the first on a tie,
each band held all week. It is judged on the day against the least cost of any setting
run: the settings above and every band under every limit. `largest` is the most workers
started or stopped in one minute on the judged days under the picks. The limit named
closest at each price has the least summed cost, compared before rounding.\n"
    );
    println!("  price  limit  {COUNTS}     over     worst  at                  largest");
    for moving in MOVES {
        let mut sums = [0; LIMITS];
        for (limit, sum) in sums.iter_mut().enumerate() {
            let (mut tally, mut largest) = (Tally::default(), 0);
            for ((warm, limits), family) in WARM.into_iter().zip(tables).zip(family) {
                let costed =
                    |limit: usize, at: usize, day: usize| cost(limits[limit][at][day], moving);
                let days = limits[limit].first().map_or(0, Vec::len);
                for day in 1..days {
                    let place = least(|at| costed(limit, at, day - 1));
                    let banded = (0..limits.len())
                        .map(|limit| costed(limit, least(|at| costed(limit, at, day)), day));
                    let run = banded.min().unwrap_or(u128::MAX);
                    tally.add(Case {
                        stream: 0,
                        warm,
                        day: day + 1,
                        place,
                        cost: costed(limit, place, day),
                        best: run.min(best(family, day, moving)),
                    });
                    largest = largest.max(limits[limit][place][day].jump);
                }
            }
            *sum = tally.cost;
            print!("  {moving:>5}");
            print_limit(limit);
            print_counts(&tally);
            let Some(worst) = tally.worst else {
                println!();
                continue;
            };
            println!(
                "  {:>+6.1}%  {:>+7.1}%  warm-up {:>2}, day {}  {largest:>7}",
                apart(tally.cost, tally.best) as f64 / 10.0,
                apart(worst.cost, worst.best) as f64 / 10.0,
                worst.warm,
                worst.day
            );
        }
        let least = sums.into_iter().min().unwrap_or(0);
        let closest = sums.iter().position(|&sum| sum == least).unwrap_or(0);
        print!("  closest at a price of {moving}:");
        print_limit(closest);
        let tied = sums.iter().filter(|&&sum| sum == least).count();
        println!(", the first named of the {tied} at that sum");
    }
}

/// The step-bound study of one stream; `family` is every other setting run
/// on it, by warm-up.
pub(super) fn print(jobs: &[u64], family: &[Held]) {
    println!(
        "
Bounding a single step while the band is kept, on the whole week as one stream. Each
band, a horizon and 0 to {SPARES} spare workers, is run with no limit and with a limit both
ways at each factor: the pool goes no lower in a minute than the whole part of its size
divided by the factor, and no higher than its size times the factor rounded up, or one
worker more than its size when that is greater. That is {BANDS} bands under {LIMITS} limits."
    );
    let tables = tables(jobs);
    print_week(&tables);
    print_picked(&tables, family);
}

/// Score a band once per warm-up and rate pair. Movement price affects
/// scoring, not the trajectory. Keep only the best band for each price.
pub(super) fn directional(jobs: &[u64]) {
    let (p, g) = (Some(ratio(1.0)), Some(ratio(2.0)));
    let arms = [
        ("none", None, None),
        ("P/P", p, p),
        ("G/G", g, g),
        ("P/G", p, g),
        ("G/P", g, p),
    ];
    println!(
        "Whole week, hindsight over {BANDS} bands per row; growth multiplier / release divisor."
    );
    println!("warm price pair horizon spare paid waited moved jump bill tied");
    for warm in WARM {
        for (name, grow, shrink) in arms {
            let mut winners = [(u128::MAX, 0usize, Did::default(), 0usize); MOVES.len()];
            for at in 0..BANDS {
                let (h, s) = band(at);
                let size = paired(h, s, grow, shrink);
                let mut total = Did::default();
                super::visit_days(|_| size, warm, jobs, |day| total = total.then(day));
                for (price, winner) in MOVES.into_iter().zip(&mut winners) {
                    let bill = cost(total, price);
                    if bill < winner.0 {
                        *winner = (bill, at, total, 1);
                    } else if bill == winner.0 {
                        winner.3 += 1;
                    }
                }
            }
            for (price, (bill, at, did, tied)) in MOVES.into_iter().zip(winners) {
                let (h, s) = band(at);
                println!(
                    "{warm:4} {price:5} {name:>4} {h:7} {s:5} {:6} {:6} {:5} {:4} {bill:7} {tied:4}",
                    did.paid,
                    did.waited,
                    did.moved(),
                    did.jump
                );
            }
        }
    }
}

/// The limits swept each way: none, seven ordinary factors, and the plastic
/// and golden factors, named P and G.
const SWEPT: usize = 10;

fn swept() -> [(&'static str, Option<Ratio>); SWEPT] {
    let exact = |up, per| Some(Ratio { up, per });
    [
        ("none", None),
        ("1.010", Some(ratio(CHARGES[0]))),
        ("1.125", exact(9, 8)),
        ("1.250", exact(5, 4)),
        ("P", Some(ratio(1.0))),
        ("1.500", exact(3, 2)),
        ("G", Some(ratio(2.0))),
        ("1.750", exact(7, 4)),
        ("2.000", exact(2, 1)),
        ("3.000", exact(3, 1)),
    ]
}

/// At each price, the cost on every day after the first of the band picked
/// the day before, summed: the band of least cost on the day before, the
/// first on a tie. `table` holds the days of each band in turn.
fn picked_sums(table: &[Did], days: usize) -> [u128; MOVES.len()] {
    MOVES.map(|moving| {
        let costed = |at: usize, day: usize| cost(table[at * days + day], moving);
        let pick = |day: usize| (0..table.len() / days).min_by_key(|&at| costed(at, day));
        let judged = (1..days).filter_map(|day| Some(costed(pick(day - 1)?, day)));
        judged.sum()
    })
}

/// By growth limit, by release limit and then by price: the summed cost of
/// the bands picked the day before.
type Grid = [[[u128; MOVES.len()]; SWEPT]; SWEPT];

/// The grid at one warm-up, and the summed cost when the pairing is picked
/// the day before along with the band: the least cost on the day before
/// among every band under every pairing, the first on a tie.
fn grid(warm: u64, jobs: &[u64]) -> (Grid, [u128; MOVES.len()]) {
    let (limits, days) = (swept(), jobs.len().div_ceil(DAY));
    let mut table = Vec::with_capacity(SWEPT * SWEPT * BANDS * days);
    let mut grid = [[[0; MOVES.len()]; SWEPT]; SWEPT];
    for (grow, row) in grid.iter_mut().enumerate() {
        for (shrink, cell) in row.iter_mut().enumerate() {
            let from = table.len();
            for at in 0..BANDS {
                let (horizon, spare) = band(at);
                let size = paired(horizon, spare, limits[grow].1, limits[shrink].1);
                super::visit_days(|_| size, warm, jobs, |did| table.push(did));
            }
            *cell = picked_sums(&table[from..], days);
        }
    }
    (grid, picked_sums(&table, days))
}

/// A cost's rank among the costs, counted from one, and how many are at it.
fn standing(costs: impl Iterator<Item = u128> + Clone, cost: u128) -> (usize, usize) {
    let below = costs.clone().filter(|&other| other < cost).count();
    (below + 1, costs.filter(|&other| other == cost).count())
}

/// The least cost among the four pairings of two limits.
fn family(grid: &Grid, price: usize, a: usize, b: usize) -> u128 {
    let pairings = [(a, a), (a, b), (b, a), (b, b)];
    let costs = pairings.map(|(grow, shrink)| grid[grow][shrink][price]);
    costs.into_iter().min().unwrap_or(u128::MAX)
}

/// A cost beside its rank among the pairings at a price, the pairings at
/// it, and how far it is above the least. Returns the rank.
fn print_standing(grid: &Grid, price: usize, cost: u128, least: u128) -> usize {
    let costs = grid.iter().flatten().map(|cell| cell[price]);
    let (rank, tied) = standing(costs, cost);
    println!(
        "  {cost:>8}  rank {rank:>3}  tied {tied:>2}  above {:>6}  {:>+5.1}%",
        cost as i128 - least as i128,
        apart(cost, least) as f64 / 10.0
    );
    rank
}

fn print_pairing(kind: &str, grid: &Grid, price: usize, pairing: (usize, usize), least: u128) {
    let (limits, (grow, shrink)) = (swept(), pairing);
    let named = (limits[grow].0, limits[shrink].0);
    print!("  {kind:<8}  grow {:<5}  release {:<5}", named.0, named.1);
    print_standing(grid, price, grid[grow][shrink][price], least);
}

/// Every pairing of a growth and a release limit, each judged on the days
/// after the ones its bands were picked from.
pub(super) fn picked(jobs: &[u64]) {
    let limits = swept();
    println!(
        "Every pairing of a limit on growth with a limit on release, on the whole week as one
stream. A cell is the summed cost on days 2 to 7 of the band picked the day before under
that pairing: the band of least cost on the day before among the {BANDS}, the first on a
tie, each band held all week. Rows are the growth limit and columns the release limit.
P is the plastic factor {:.3} and G the golden factor {:.3}; the four cells with both
limits from P and G end in `*`; `none` is no limit that way and 1.010 is the factor
{:.3} of the least charge in the step-bound study. `rank` counts from one the pairings
that cost less among the {}, `tied` is the pairings at that cost, and `above` is the
cost above the least, then as a percentage of it. `chosen` picks the pairing the day
before along with the band, among every band under every pairing. A family is two
limits and its cost the least of its four pairings; there are {} families.",
        factor(1.0),
        factor(2.0),
        factor(CHARGES[0]),
        SWEPT * SWEPT,
        SWEPT * (SWEPT - 1) / 2
    );
    let grids = std::thread::scope(|scope| {
        let threads = WARM.map(|warm| scope.spawn(move || grid(warm, jobs)));
        threads.map(|thread| thread.join().expect("runs that end"))
    });
    let at = |name| limits.iter().position(|limit| limit.0 == name);
    let [p, g] = ["P", "G"].map(|name| at(name).expect("a limit swept"));
    let (mut first, mut alone, mut beaten) = (0, 0, 0);
    let (mut ranks, mut families_ranks, mut chosen_ranks) = (0, 0, 0);
    // The pairing chosen with the band beside no limit: less, the same, more.
    let mut beside = [0; 3];
    for price in 0..MOVES.len() {
        for (warm, (grid, chosen)) in WARM.into_iter().zip(&grids) {
            println!("\nprice {}, warm-up {warm}", MOVES[price]);
            print!("  grow \\ release");
            limits.iter().for_each(|(name, _)| print!("{name:>9} "));
            println!();
            for (grow, row) in grid.iter().enumerate() {
                print!("  {:<14}", limits[grow].0);
                for (shrink, cell) in row.iter().enumerate() {
                    let member = [p, g].contains(&grow) && [p, g].contains(&shrink);
                    print!("{:>9}{}", cell[price], if member { '*' } else { ' ' });
                }
                println!();
            }
            let cells = (0..SWEPT * SWEPT).map(|at| (at / SWEPT, at % SWEPT));
            let costed = |&(grow, shrink): &(usize, usize)| grid[grow][shrink][price];
            let cheapest = cells.clone().min_by_key(costed).expect("a pairing");
            let least = costed(&cheapest);
            print_pairing("least", grid, price, cheapest, least);
            // The first of the dearest, as the least is the first of the cheapest.
            let dearest = cells.rev().max_by_key(costed).expect("a pairing");
            print_pairing("most", grid, price, dearest, least);
            for pairing in [(p, p), (p, g), (g, p), (g, g)] {
                print_pairing("P and G", grid, price, pairing, least);
            }
            print_pairing("no limit", grid, price, (0, 0), least);
            print!("  {:<8}  {:<25}", "chosen", "with the band");
            chosen_ranks += print_standing(grid, price, chosen[price], least);
            beside[(chosen[price].cmp(&grid[0][0][price]) as i8 + 1) as usize] += 1;
            let pairs = (0..SWEPT).flat_map(|a| (a + 1..SWEPT).map(move |b| (a, b)));
            let families = pairs.map(|(a, b)| family(grid, price, a, b));
            let ours = family(grid, price, p, g);
            let (rank, tied) = standing(families, ours);
            println!("  family P and G  rank {rank:>2} of the families, tied {tied}");
            let all = grid.iter().flatten().map(|cell| cell[price]);
            ranks += standing(all.clone(), ours).0;
            families_ranks += rank;
            match (ours == least, standing(all, least).1) {
                (true, 1) => alone += 1,
                (true, _) => first += 1,
                (false, _) => beaten += 1,
            }
        }
    }
    println!(
        "\nOf the {} cases a pairing of P and G alone has the least cost in {alone}, shares it
with another pairing in {first}, and costs more than another pairing in {beaten}. Over
the cases the rank of the best pairing of P and G sums to {ranks}, the rank of the
family to {families_ranks} and the rank of the pairing chosen with the band to {chosen_ranks}.
The pairing chosen with the band costs less than no limit in {}, the same in {} and
more in {}.",
        MOVES.len() * WARM.len(),
        beside[0],
        beside[1],
        beside[2]
    );
}

pub(super) fn soaked(jobs: &[u64]) {
    super::soaked::print_stock(jobs.len());
    let limits = swept();
    let grants = super::soaked::grants(jobs);
    println!(
        "100 pairs of growth and release limits. For each pair score yesterday's cheapest held band today, as in --picked. Also score whole-week hindsight bands. Count ties as ties."
    );
    let index = |name| limits.iter().position(|p| p.0 == name).unwrap();
    let (p, g) = (index("P"), index("G"));
    for warm in WARM {
        let (finite, _) = grid(warm, jobs);
        let mut open = [[[0u128; MOVES.len()]; SWEPT]; SWEPT];
        let mut whole = open;
        for (g, &(_, grow)) in limits.iter().enumerate() {
            for (s, &(_, shrink)) in limits.iter().enumerate() {
                // The request replaces queue/horizon and no legal interval
                // exceeds width two. Larger spares repeat the last path.
                let bands = [0, 1, 2].map(|slack| {
                    super::soaked::simulate(jobs, &grants, warm, paired(1, slack, grow, shrink))
                });
                for (i, price) in MOVES.into_iter().enumerate() {
                    let cost =
                        |[base, moves]: [u64; 2]| u128::from(base) + price * u128::from(moves);
                    whole[g][s][i] = bands
                        .iter()
                        .map(|b| b.iter().copied().map(cost).sum())
                        .min()
                        .unwrap();
                    for d in 1..bands[0].len() {
                        let winner = bands.iter().min_by_key(|b| cost(b[d - 1])).unwrap();
                        open[g][s][i] += cost(winner[d]);
                    }
                }
            }
        }
        for (i, price) in MOVES.into_iter().enumerate() {
            for (name, table) in [
                ("finite picked", &finite),
                ("open picked", &open),
                ("open whole", &whole),
            ] {
                let least = table.iter().flatten().map(|cell| cell[i]).min().unwrap();
                let wins = table
                    .iter()
                    .flatten()
                    .filter(|cell| cell[i] == least)
                    .count();
                println!(
                    "{name} warm {warm} price {price}: min {least}, {wins} least; none {}, PP {}, PG {}, GP {}, GG {}",
                    table[0][0][i], table[p][p][i], table[p][g][i], table[g][p][i], table[g][g][i]
                );
            }
        }
    }
}

#[cfg(test)]
mod picked_tests {
    use super::*;

    #[test]
    fn a_day_is_billed_under_the_band_that_cost_least_the_day_before() {
        let paid = |paid| Did {
            paid,
            ..Did::default()
        };
        let moved = Did {
            started: 1,
            ..paid(5)
        };
        // Two bands on three days. On day 1 the first costs 5 and one worker moved, the
        // second 6: the first is picked at a price of 0 and, first on a tie, at 1, so day
        // 2 is billed its 9; dearer moves pick the second and bill its 2. On day 2 the
        // second costs less, 2 against 9, so day 3 is billed its 7.
        let table = [moved, paid(9), paid(1), paid(6), paid(2), paid(7)];
        assert_eq!(picked_sums(&table, 3), [16, 16, 9, 9]);
        assert_eq!(picked_sums(&[], 0), [0; MOVES.len()]);
    }
}

#[cfg(test)]
mod directional_tests {
    use super::*;

    #[test]
    fn reciprocal_is_a_release_floor_not_a_second_growth_ceiling() {
        let limits = [Some(ratio(1.0)), Some(ratio(2.0))];
        for (i, grow) in limits.into_iter().enumerate() {
            for (j, shrink) in limits.into_iter().enumerate() {
                let Size::Follow(rule) = paired(1, 0, grow, shrink) else {
                    unreachable!()
                };
                assert_eq!(rule.size(0, 100), Some(1));
                // From ten, ceil(10P)=14, ceil(10G)=17; floor(10/P)=7, floor(10/G)=6.
                assert_eq!(rule.size(10, 100), Some([14, 17][i]));
                assert_eq!(rule.size(10, 0), Some([7, 6][j]));
                if i == j {
                    let index = CHARGES.iter().position(|&q| q == [1.0, 2.0][i]).unwrap();
                    assert_eq!(Size::Follow(rule), sized(1, 0, Some(index)));
                }
            }
        }
    }
}
