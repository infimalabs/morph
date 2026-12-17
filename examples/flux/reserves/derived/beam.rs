//! Moving windows select from one plastic beam. Discovery pays for a new
//! reserve's prefix; online work keeps every discovered shadow current.
use super::*;

/// One order of successive plastic powers, shared by the grid and the window.
/// The index counts powers, even when adjacent powers round to the same reserve.
pub(super) struct PowerBeam {
    ratio: f64,
    next: f64,
    values: Vec<u64>,
}

impl PowerBeam {
    pub(super) fn new() -> Self {
        let ratio = CubicStep::new(1.0, Forward)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        Self {
            ratio,
            next: 1.0,
            values: Vec::new(),
        }
    }

    fn extend_one(&mut self) {
        self.values.push(self.next.round() as u64);
        self.next *= self.ratio;
    }

    fn through(&mut self, k: usize) {
        while self.values.len() <= k {
            self.extend_one();
        }
    }

    fn cover(&mut self, reserve: u64) {
        while self.values.last().copied().unwrap_or(0) < reserve {
            self.extend_one();
        }
    }

    pub(super) fn nearest(&mut self, total: u64, minutes: u64) -> usize {
        self.through(2);
        self.cover(total.div_ceil(minutes));
        let values = &self.values[2..]; // A center must leave two powers on its left.
        let target = u128::from(total);
        let scaled = |x| u128::from(x) * u128::from(minutes);
        let hi = values.partition_point(|&x| scaled(x) < target);
        let reserve = if hi > 0 && target - scaled(values[hi - 1]) <= scaled(values[hi]) - target {
            values[hi - 1]
        } else {
            values[hi]
        };
        // Moving past a plateau to compare distinct values must not change
        // which index represents the plateau when it wins.
        2 + values.partition_point(|&x| x < reserve)
    }

    pub(super) fn window(&mut self, center: usize) -> Vec<u64> {
        self.through(center + 2);
        let mut reserves = self.values[center - 2..=center + 2].to_vec();
        reserves.dedup();
        reserves
    }

    pub(super) fn grid(mut self, peak: u64) -> Vec<u64> {
        self.cover(peak);
        self.values.dedup();
        self.values.insert(0, 0);
        self.values
    }
}

const ARMS: [(&str, Placement); 2] = [("derived", Placement::Cubic), ("beam", Placement::Beam)];

/// Beam minus derived is db + p*dw in bill units at work price p per step.
fn break_even(beam: Arm, derived: Arm) -> String {
    let steps = |arm: Arm| (arm.discovery + arm.score.shadow_steps) as i128;
    let db = beam.score.bill as i128 - derived.score.bill as i128;
    let dw = steps(beam) - steps(derived);
    if dw == 0 || (db > 0) == (dw > 0) && db != 0 {
        return match db.signum() {
            -1 => "beam cheaper for all prices",
            0 => "tie for all prices",
            _ => "derived cheaper for all prices",
        }
        .into();
    }
    if db == 0 {
        let side = if dw < 0 { "beam" } else { "derived" };
        return format!("{side} cheaper for all positive prices");
    }
    format!(
        "tie at {}/{}; beam cheaper {}",
        db.unsigned_abs(),
        dw.unsigned_abs(),
        if dw > 0 { "below" } else { "above" }
    )
}

fn compare(trace: &str, jobs: &[u64]) {
    println!(
        "{trace} | warm-up | move price | arm | bill | online steps | discovery steps | charged | reach | re-centred | rungs kept"
    );
    let mut totals = [Arm::default(); 2];
    for warm in WARM {
        for price in MOVES {
            let mut arms = [Arm::default(); 2];
            for (((name, placement), arm), total) in ARMS.iter().zip(&mut arms).zip(&mut totals) {
                let (score, rule) = run(jobs, warm, price, *placement, Moves::Edge);
                *arm = Arm {
                    score,
                    discovery: rule.discovery,
                };
                total.add(*arm);
                let (low, high) = rule.reach;
                println!(
                    "{trace} | {warm} | {price} | {name} | {} | {} | {} | {} | {low}-{high} | {} | {}",
                    score.bill,
                    score.shadow_steps,
                    rule.discovery,
                    hundredths(arm.charged()),
                    rule.recentred,
                    rule.rungs()
                );
            }
            println!(
                "{trace} | {warm} | {price} | break-even | {}",
                break_even(arms[1], arms[0])
            );
        }
    }
    for ((name, _), total) in ARMS.iter().zip(totals) {
        println!(
            "{trace} totals | {name} | bill {} | online {} | discovery {} | charged {}",
            total.score.bill,
            total.score.shadow_steps,
            total.discovery,
            hundredths(total.charged())
        );
    }
    println!(
        "{trace} totals | break-even | {}",
        break_even(totals[1], totals[0])
    );
}

pub(crate) fn print() -> Result<(), String> {
    let google = crate::google_minutes()?;
    let helios = super::super::helios()?;
    let july = recording::counts(study::HOLDOUT)?;
    let august = recording::counts(recording::AUGUST[0])?;
    println!(
        "Beam menus: five consecutive indices of round(ρ^k) on one absolute plastic beam; a winning end shifts the window two indices. Discovery opens a new shadow; every visited shadow stays current at one online step per minute. Same selector and midnights; charged adds 0.01 per shadow step. Not a promotion test."
    );
    compare("Google", &google);
    compare("Helios", &helios);
    compare("NASA July 8–14", &july);
    compare("NASA August 5–11, retrospective", &august);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reserves(rule: &Derived) -> Vec<u64> {
        rule.ladder.iter().map(|&i| rule.rungs[i].reserve).collect()
    }

    #[test]
    fn a_move_and_its_return_replay_only_unseen_reserves() {
        let mut rule = Derived::new(Placement::Beam, Moves::Edge, 1, 4);
        rule.arrivals = (0..DAY as u64).map(|t| 20 + t % 41).collect();
        rule.place_start(40 * DAY as u64);
        for _ in 0..DAY {
            rule.advance();
        }
        let before = reserves(&rule);
        assert_eq!(before, [22, 29, 39, 51, 68]);
        let seen = rule.discovery;
        rule.place(rule.shifted(rule.middle, true));
        assert_eq!(reserves(&rule), [39, 51, 68, 90, 119]);
        // Only the new upper neighbour's two top indices are unseen.
        assert_eq!(rule.discovery - seen, 2 * DAY);
        // Move far enough that 22 leaves both the acting and adjacent windows.
        rule.place(rule.shifted(rule.middle, true));
        let bottom_neighbour = rule.shifted(rule.middle, false);
        assert!(rule.window(bottom_neighbour)[0] > before[0]);
        let elapsed = [0, 90, 5, 120];
        rule.arrivals.extend(elapsed);
        for _ in elapsed {
            assert_eq!(rule.advance(), LOOKS + rule.rungs());
        }
        let up = rule.discovery;
        rule.place(rule.shifted(rule.middle, false));
        rule.place(rule.shifted(rule.middle, false));
        assert_eq!(reserves(&rule), before);
        assert_eq!(rule.discovery, up);
        // Compare the returning low shadow with a literal run, including
        // its warm-up queue and each prefix still visible to any lookback.
        let low = &rule.rungs[rule.ladder[0]];
        let mut pool = Pool::with_warmup(1);
        let mut bill = 0;
        for (t, &jobs) in rule.arrivals.iter().enumerate() {
            bill += step(&mut pool, before[0], 1, t, jobs).cost(4);
            if t + DAY + 1 >= rule.now {
                assert_eq!(low.prefix[(t + 1) % (DAY + 1)], bill);
            }
        }
        assert_eq!(low.seen, rule.now);
        assert_eq!(low.pool, pool);
    }

    #[test]
    fn repeated_small_powers_share_one_shadow_and_the_floor_holds() {
        let mut rule = Derived::new(Placement::Beam, Moves::Edge, 1, 4);
        rule.place_start(0);
        // Indices 0–4 round to 1, 1, 2, 2, 3; the upper neighbour adds 4, 5.
        assert_eq!(reserves(&rule), [1, 2, 3]);
        assert_eq!(rule.rungs(), 5);
        assert_eq!(rule.shifted(rule.middle, false), rule.middle);
    }

    #[test]
    fn first_acting_menu_uses_earliest_index_of_a_rounded_plateau() {
        for (tenths, center, expected) in [
            (21, 2, &[1, 2, 3][..]),
            (25, 2, &[1, 2, 3][..]),
            (26, 4, &[2, 3, 4, 5][..]),
        ] {
            // Distribute the integer work without rounding the warm-up mean.
            let total = tenths * DAY as u64 / 10;
            let mut rule = Derived::new(Placement::Beam, Moves::Hold, 1, 4);
            for i in 0..DAY as u64 {
                let previous = ((i + 1) * total / DAY as u64) - (i * total / DAY as u64);
                rule.choose(Some(previous));
            }
            assert!(matches!(rule.middle, Center::Index(k) if k == center));
            assert_eq!(reserves(&rule), expected);
            assert_eq!(rule.rungs(), expected.len());
        }
    }
}
