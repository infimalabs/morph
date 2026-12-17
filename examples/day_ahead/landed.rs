//! Cases counted by how far a pick landed above the least cost.

use super::week::Stream;

/// `cost` over `best` as tenths of a percent above it, to the nearest.
pub fn over(cost: u128, best: u128) -> u128 {
    (2_000 * (cost - best) + best) / (2 * best)
}

/// How far a cost is from the best: 0 at it, then within 5, 10 and 25
/// percent, then further.
pub fn rung(cost: u128, best: u128) -> usize {
    let within = [(1, 1), (21, 20), (11, 10), (5, 4)];
    let reached = within.iter().position(|&(up, per)| cost * per <= best * up);
    reached.unwrap_or(within.len())
}

/// One case: a stream, a warm-up and a day, with the place a pick chose,
/// its cost, and the least cost of any setting on that day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    pub stream: usize,
    pub warm: u64,
    /// Counted from one.
    pub day: usize,
    pub place: usize,
    pub cost: u128,
    pub best: u128,
}

/// Cases counted by how far they landed from the best.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// At the best, within 5, 10 and 25 percent of it, and further; each
    /// case is counted once.
    pub rungs: [usize; 5],
    /// The case furthest from its best, the first on a tie.
    pub worst: Option<Case>,
    pub cost: u128,
    pub best: u128,
}

impl Tally {
    pub fn add(&mut self, case: Case) {
        self.rungs[rung(case.cost, case.best)] += 1;
        let further = |worst: Case| case.cost * worst.best > worst.cost * case.best;
        if self.worst.is_none_or(further) {
            self.worst = Some(case);
        }
        self.cost += case.cost;
        self.best += case.best;
    }
}

pub fn tally<'a>(cases: impl IntoIterator<Item = &'a Case>) -> Tally {
    let mut tally = Tally::default();
    cases.into_iter().for_each(|&case| tally.add(case));
    tally
}

pub const COUNTS: &str = "cases  best    5%   10%   25%  further";

/// One row of counts: cases, those at the least cost, those within 5, 10
/// and 25 percent of it, each including the ones before, and those further.
pub fn print_counts(tally: &Tally) {
    let [best, five, ten, quarter, further] = tally.rungs;
    let within = [best, best + five, best + five + ten];
    print!(
        "  {:>5}  {best:>4}  {:>4}  {:>4}  {:>4}  {further:>7}",
        within[2] + quarter + further,
        within[1],
        within[2],
        within[2] + quarter
    );
}

/// The summed cost over the summed least cost, then the worst case.
pub fn print_worst(tally: &Tally, streams: &[Stream]) {
    let Some(worst) = tally.worst else {
        println!();
        return;
    };
    let (sum, far) = (over(tally.cost, tally.best), over(worst.cost, worst.best));
    println!(
        "  {:>4}.{}%  {:>5}.{}%  {}, warm-up {}, day {}",
        sum / 10,
        sum % 10,
        far / 10,
        far % 10,
        streams[worst.stream].name,
        worst.warm,
        worst.day
    );
}
