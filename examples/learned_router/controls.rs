use super::{
    AGENTS, FLOOR, Partition, Rule, UNITS, WORK, World, failure_rates, next, present, run, turn,
};

const RATE_POINTS: i64 = 100;
const FLOOR_DIVISOR: i64 = (UNITS / FLOOR) as i64;
// From the fixed-total serve bound for six persistent seats, starting with zero debt.
const DEBT_LIMIT: (i64, i64) = (29, 20);
const RATE_TICKS: i64 = RATE_POINTS * FLOOR_DIVISOR * DEBT_LIMIT.1;

struct RateBaseline {
    floor_free: i64,
    with_floor: i64,
    owed_lower: i64,
}

fn rate_baseline() -> RateBaseline {
    let (mut best_total, mut excess_total, mut boundary_norm) = (0, 0, 0);
    let mut previous = [0; AGENTS];
    for unit in 0..WORK {
        let (rates, seats) = (failure_rates(unit), present(unit));
        let best = rates
            .into_iter()
            .zip(seats)
            .filter_map(|(rate, here)| here.then_some(rate))
            .min()
            .expect("the rate fixture always has an available seat");
        let excess = core::array::from_fn(|i| {
            if seats[i] {
                (rates[i] - best) as i64
            } else {
                0
            }
        });
        best_total += best as i64;
        excess_total += excess.iter().sum::<i64>();
        if unit != 0 && excess != previous {
            boundary_norm += centered_norm(core::array::from_fn(|i| excess[i] - previous[i]));
        }
        previous = excess;
    }
    boundary_norm += centered_norm(previous); // sign of the final coefficient does not affect its norm

    let floor_free = best_total * FLOOR_DIVISOR * DEBT_LIMIT.1;
    let with_floor = floor_free + excess_total * DEBT_LIMIT.1;
    RateBaseline {
        floor_free,
        with_floor,
        owed_lower: with_floor - boundary_norm * DEBT_LIMIT.0 * FLOOR_DIVISOR,
    }
}

fn centered_norm(mut rates: [i64; AGENTS]) -> i64 {
    // Subtract a median: the debt vector has zero sum.
    rates.sort_unstable();
    let median = rates[rates.len() / 2];
    rates.into_iter().map(|rate| (rate - median).abs()).sum()
}

pub(super) fn report_rate_baseline() {
    let baseline = rate_baseline();
    let score = |ticks| ticks as f64 / RATE_TICKS as f64;
    println!(
        "best seat per stretch     {:>10.0}  (rate quote, floor-free contract)",
        score(baseline.floor_free)
    );
    println!(
        "best offer quote          {:>10.4}  (rates, 1/64 offer floor)",
        score(baseline.with_floor)
    );
    println!(
        "most-owed accepted cost  >= {:>8.4}  (rate-scored, not observed failures)",
        score(baseline.owed_lower)
    );
}

// The opponent commits to a single seat, before the offer; no draw, seed, or outcome is an input.
pub(super) fn guess(
    rule: Rule,
    shares: Partition<'_>,
    owed: &[i64; AGENTS],
    calls: u64,
) -> Option<usize> {
    if let Rule::Rotation(step) = rule {
        return shares
            .locate(turn::rank(step.wrapping_mul(calls + 1), UNITS))
            .map(|p| p.0);
    }
    let (mut best, mut high) = (0, i64::MIN);
    for (i, &balance) in owed.iter().enumerate() {
        let cell = shares.range(i)?;
        let score = (cell.end - cell.start) as i64 + if rule == Rule::Owed { balance } else { 0 };
        if score > high {
            (best, high) = (i, score);
        }
    }
    Some(best) // first maximum, also for a tie in random-draw probabilities
}

fn account(owed: &mut [i64; AGENTS], shares: Partition<'_>, pick: usize) -> Option<()> {
    for (i, balance) in owed.iter_mut().enumerate() {
        let cell = shares.range(i)?;
        *balance += (cell.end - cell.start) as i64;
    }
    owed[pick] -= UNITS as i64;
    Some(())
}

pub(super) fn draw(
    position: u64,
    shares: Partition<'_>,
    owed: &mut [i64; AGENTS],
) -> Option<usize> {
    let pick = shares.locate(turn::rank(position, UNITS))?.0;
    account(owed, shares, pick)?;
    Some(pick)
}

pub(super) fn matched() -> Option<()> {
    // Score both decisions on exactly the actual learner's share snapshot and outcome variate
    // for each completed job. The alternate arm never writes back into the learner.
    let (mut state, mut random_losses) = (0x243f_6a88_85a3_08d3, 0);
    let mut balances = [[0; AGENTS]; 2];
    let mut counts = [[0u64; AGENTS]; 2];
    let mut worst = [0u64; 2];
    let learned = run(
        Rule::Owed,
        World::Shifting,
        true,
        1,
        |shares, unit, served, shock| {
            let other = draw(next(&mut state), shares, &mut balances[1])?;
            account(&mut balances[0], shares, served)?;
            random_losses += u64::from(shock < failure_rates(unit)[other]);
            for (arm, pick) in [served, other].into_iter().enumerate() {
                counts[arm][pick] += 1;
                worst[arm] = worst[arm].max(balances[arm].iter().map(|v| v.unsigned_abs()).max()?);
            }
            Some(())
        },
    )?;
    println!(
        "\nseed 1; same {WORK} learned share snapshots and same outcome variates; gap per completed job"
    );
    for (i, name, losses) in [
        (0, "most owed", learned.failures),
        (1, "random replay", random_losses),
    ] {
        println!(
            "{name}: served {:?}, failures {losses}, worst gap {:.2}",
            counts[i],
            worst[i] as f64 / UNITS as f64
        );
    }
    let tied = [UNITS / 2, UNITS, UNITS, UNITS, UNITS, UNITS];
    let shares = Partition::from_ends(&tied)?;
    let prediction = guess(Rule::Random, shares, &[0; AGENTS], 0)?;
    let picks = [
        draw(0, shares, &mut [0; AGENTS])?,
        draw(1 << 63, shares, &mut [0; AGENTS])?,
    ];
    println!(
        "two equal shares: guess {prediction}; positions 0 and 2^63 choose {} and {} (one hit, one miss)",
        picks[0], picks[1]
    );
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::serve;

    #[test]
    fn matches_the_offer_floor_before_bounding_accepted_cost() {
        let baseline = rate_baseline();
        assert_eq!(baseline.floor_free, 10_500 * RATE_TICKS);
        assert_eq!(16 * baseline.with_floor, 201_125 * RATE_TICKS);
        assert_eq!(
            baseline.with_floor - baseline.owed_lower,
            435 * (RATE_TICKS / 100)
        );
    }

    #[test]
    fn a_return_changes_the_offer_bill_but_is_not_a_completed_job() {
        let dot = |a: [i64; 3], b: [i64; 3]| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<i64>();
        let (before, after) = ([0, 1, 1], [0, 0, 1]);
        let mut debt = [0; 3];
        let (mut accepted, mut direct, mut quoted, mut at_change) = (0, 0, 0, [0; 3]);
        for (step, widths, expected) in [
            (0, [1, 1, 2], 2),
            (1, [1, 1, 2], 0),
            (2, [3, 0, 1], 1),
            (3, [3, 0, 1], 0),
        ] {
            let late = step >= 2;
            if step == 2 {
                at_change = debt;
            }
            let rates = if late { after } else { before };
            let [a, b, c] = widths;
            let ends = [a, a + b, a + b + c];
            let pick = serve(&mut debt, Partition::from_ends(&ends).unwrap()).unwrap();
            assert_eq!(pick, expected);
            quoted += dot(widths.map(|w| w as i64), rates);
            if !late || pick != 1 {
                accepted += 1;
                direct += rates[pick];
            }
        }
        let change = core::array::from_fn(|i| after[i] - before[i]);
        let correction = dot(change, at_change) - dot(after, debt);
        assert_eq!((accepted, direct, quoted, correction), (3, 1, 8, -4));
        assert_eq!(direct * 4, quoted + correction);
    }
}
