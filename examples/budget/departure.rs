use super::{
    BUDGET, CAP, Costs, Meter, Rule, Sharing, TASKS, WHOLE, Zero, cell, cost, ends, rules,
};

// Even at CAP on every turn this event is strictly before the budget.
const AFTER_TURNS: u64 = 15_000;
const RETIRED: usize = 3;
const STALL: u64 = 1_000;

#[derive(Clone, Copy)]
pub(super) enum Trigger {
    AfterTurns(u64),
    MostOwedAfterHalf,
}

pub(super) struct Run {
    pub meter: Meter,
    pub departed: u64, // completed turns at departure
    pub spent_at_departure: u64,
    pub idle: u64, // post-departure grants to the retired task
}

/// Task four's share goes to zero at the trigger; `zero` says what the rule
/// then does with it and its balance.
pub(super) fn replay(rule: Rule, trigger: Trigger, zero: Zero, budget: u64) -> Option<Run> {
    let mut weights = [1.0; TASKS];
    let mut cuts = ends(&weights, WHOLE)?;
    let mut sharing = Sharing::with(rule, TASKS, 1, zero);
    let mut meter = Meter::new(TASKS);
    let mut taken = [0; TASKS];
    let (mut turns, mut idle, mut consecutive) = (0, 0, 0);
    let mut departure = None;
    while meter.total < budget && consecutive < STALL {
        let task = sharing.pick(&cuts)?;
        let spent = if departure.is_some() && task == RETIRED {
            idle += 1;
            consecutive += 1;
            0
        } else {
            consecutive = 0;
            cost(Costs::Mixed, task, taken[task])
        };
        taken[task] += 1;
        turns += 1;
        sharing.charge(&cuts, task, spent)?;
        meter.count_to(&cuts, task, spent, budget);
        if departure.is_none() && meter.total < budget {
            let due = match trigger {
                Trigger::AfterTurns(at) => turns == at,
                Trigger::MostOwedAfterHalf => {
                    let lag = meter.lag(&cuts, RETIRED);
                    meter.total >= budget / 2
                        && lag > 0
                        && (0..TASKS).all(|i| meter.lag(&cuts, i) <= lag)
                }
            };
            if due {
                departure = Some((turns, meter.total));
                weights[RETIRED] = 0.0;
                cuts = ends(&weights, WHOLE)?;
                sharing.left(&cuts, RETIRED);
            }
        }
    }
    let (departed, spent_at_departure) = departure?;
    Some(Run {
        meter,
        departed,
        spent_at_departure,
        idle,
    })
}

const KEPT: (Zero, &str) = (Zero::Kept, "kept");
const HANDED_ON: (Zero, &str) = (Zero::HandedOn, "handed on");
const RANKED: (Zero, &str) = (Zero::Ranked, "ranked");

fn rows(rule: Rule, label: &str, trigger: Trigger, balances: &[(Zero, &str)]) -> Option<()> {
    for (index, &(zero, balance)) in balances.iter().enumerate() {
        let r = replay(rule, trigger, zero, BUDGET)?;
        let m = &r.meter;
        let status = if m.total == BUDGET {
            "complete"
        } else {
            "stalled"
        };
        println!(
            "  {:<16} {balance:<10} {:>8} {:>9} {} {:>6} {:>9} {:>9} {:+4}  {status}",
            if index == 0 { label } else { "" },
            r.departed,
            r.spent_at_departure,
            cell(m, WHOLE),
            r.idle,
            m.total,
            m.total + m.excess,
            m.excess
        );
    }
    Some(())
}

pub(super) fn report() -> Option<()> {
    let header = "  policy           balance    stop turn  spent then     peak behind /    ahead   idle    metered   charged over  result";
    println!("\ntask four leaves after {AFTER_TURNS} completed turns under every rule.");
    println!("  kept       it is left out of the pick and its balance stays with it");
    println!(
        "  handed on  its balance is shared out among the others in proportion to their shares"
    );
    println!("{header}");
    for (rule, label) in rules(CAP, TASKS) {
        rows(
            rule,
            label,
            Trigger::AfterTurns(AFTER_TURNS),
            &[KEPT, HANDED_ON],
        )?;
    }
    println!(
        "\nliveness control only: remove task four when owed most after half the budget.\n  ranked     its balance is untouched and the kernel is handed every balance, its own included\n{header}"
    );
    for (rule, label) in [
        (Rule::Owed(1), "charged after"),
        (Rule::Owed(CAP), "reserve, refund"),
    ] {
        rows(
            rule,
            label,
            Trigger::MostOwedAfterHalf,
            &[KEPT, HANDED_ON, RANKED],
        )?;
    }
    Some(())
}
