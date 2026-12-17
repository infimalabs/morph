use super::{AGENTS, Partition, Rule, UNITS, WORK, World, failure_rates, next, run, turn};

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
