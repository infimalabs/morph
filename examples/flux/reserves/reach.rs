//! Retrospective controls: keep the menu fixed when changing the window, and vice versa.
use super::nasa::{
    select,
    study::{DELAYS, FIVE, HOLDOUT, PRICES, TRAIN, WIDE},
};
use super::{DAY, FIRST, LOOKS, Lookback, Score, fixed_run, helios, lookback, replay};
use crate::trials::{recording, throttle::look};

const EVEN: [u64; 5] = [0, 24, 48, 72, 96];
const LOW: [u64; 5] = [0, 1, 24, 48, 96];

// The station histories depend on arrivals, not the acting pool. Record each
// fixed window's recommendation at the same instant the daily chooser acts.
// Each policy gets its own live pool and keeps its last choice during drain.
fn matched<const N: usize>(
    jobs: &[u64],
    warm: u64,
    price: u64,
    menu: &[u64],
    rules: [usize; N],
    commands: &mut [[u64; N]],
) -> (Score, [Score; N]) {
    let mut chooser = Lookback::new(menu, warm);
    let service = replay(jobs, warm, |t, previous, _| {
        let spare = chooser.choose(menu, previous, warm, price);
        if (DAY..jobs.len()).contains(&t) {
            commands[t - DAY] = rules.map(|r| menu[chooser.shadow.favoured_for_rule(r)]);
        }
        spare
    });
    let steps = chooser.shadow.now * menu.len();
    let fixed = std::array::from_fn(|i| {
        let service = replay(jobs, warm, |t, _, _| {
            if t < DAY {
                FIRST
            } else {
                commands[t.min(jobs.len() - 1) - DAY][i]
            }
        });
        Score::new(service, price, steps)
    });
    (
        Score::new(service, price, steps + chooser.shadow.now * LOOKS),
        fixed,
    )
}

#[derive(Default, Clone, Copy)]
struct Comparison {
    sum: Score,
    outcomes: [usize; 3],
}

impl Comparison {
    fn add(&mut self, score: Score, reference: Score) {
        self.sum.add(score);
        self.outcomes[(score.bill.cmp(&reference.bill) as i8 + 1) as usize] += 1;
    }

    fn print(self, week: &str, policy: &str) {
        let Score {
            bill,
            service,
            shadow_steps,
        } = self.sum;
        let charged = 100 * bill + shadow_steps as u128;
        let [less, same, more] = self.outcomes;
        println!(
            "{week} | {policy} | {bill} | {} | {shadow_steps} | {}.{:02} | {less}/{same}/{more}",
            service.waited,
            charged / 100,
            charged % 100
        );
    }
}

// Score all six fixed windows only on July 1–7. Elsewhere keep the hour,
// even when this week's bills would favour a different choice.
fn week<const N: usize>(name: &str, jobs: &[u64], rules: [usize; N], july_fixed: Option<u64>) {
    let hour = rules.iter().position(|&r| look(r) == 60).unwrap();
    let mut fixed_bills = [0u128; N];
    let mut totals = [Comparison::default(); 5];
    let mut july = [Comparison::default(); 4];
    let mut dense = vec![[0; N]; jobs.len() - DAY];
    let mut sparse = vec![[0]; jobs.len() - DAY];
    for warm in DELAYS {
        let held = july_fixed.map(|reserve| fixed_run(jobs, warm, reserve));
        for price in PRICES {
            let (wide, fixed) = matched(jobs, warm, price, &WIDE, rules, &mut dense);
            for (sum, score) in fixed_bills.iter_mut().zip(fixed) {
                *sum += score.bill;
            }
            let (even, [even_hour]) = matched(jobs, warm, price, &EVEN, [rules[hour]], &mut sparse);
            let low = lookback(jobs, warm, price, &LOW);
            assert_eq!(even.shadow_steps, low.shadow_steps);
            for (total, score) in totals
                .iter_mut()
                .zip([wide, even, fixed[hour], even_hour, low])
            {
                total.add(score, wide);
            }
            if let Some(run) = held {
                let controls = [
                    Score::new(run, price, 0),
                    lookback(jobs, warm, price, &FIVE),
                    lookback(jobs, warm, price, &super::WIDE),
                    lookback(jobs, warm, price, &[7, 10, 15, 20, 96]),
                ];
                for (total, score) in july.iter_mut().zip(controls) {
                    total.add(score, wide);
                }
            }
        }
    }
    if N == LOOKS {
        let best = (0..N).min_by_key(|&i| fixed_bills[i]).unwrap();
        println!(
            "{name} | fixed windows {:?} minutes on 97 | {fixed_bills:?} | cheapest {} minutes",
            rules.map(look),
            look(rules[best])
        );
        assert_eq!(best, hour);
    }
    if july_fixed.is_some() {
        for (row, label) in july
            .into_iter()
            .zip(["trained fixed", "stock", "0-24", "24 to 96"])
        {
            row.print(name, label);
        }
    }
    for (row, label) in
        totals
            .into_iter()
            .zip(["wide", "even", "wide hour", "even hour", "72 to 1"])
    {
        row.print(name, label);
    }
}

pub(crate) fn print() -> Result<(), String> {
    let train = recording::counts(TRAIN)?;
    let holdout = recording::counts(HOLDOUT)?;
    let google = crate::google_minutes()?;
    let earth = helios()?;
    let [a, b, c] = recording::AUGUST.map(recording::counts);
    let august = [a?, b?, c?];
    let (reserve, bill) = select(&train);
    println!(
        "Retrospective. Fixed reserve {reserve} from July 1-7 bill {bill}. Day one at 15; score through drain."
    );
    println!(
        "Wide 0-96; even 0/24/48/72/96. Selectors rank reserves every minute. They choose a window each morning unless fixed at one hour."
    );
    println!(
        "Week | policy | service bill | waiting | shadow updates | charged at 0.01 | cheaper/tied/dearer than wide before charge"
    );
    week(
        "July 1-7",
        &train,
        std::array::from_fn::<_, LOOKS, _>(|i| i),
        None,
    );
    let hour = [(0..LOOKS).find(|&r| look(r) == 60).unwrap()];
    week("July 8-14", &holdout, hour, Some(reserve));
    for (name, jobs) in ["Aug 5-11", "Aug 12-18", "Aug 19-25"]
        .into_iter()
        .zip(august)
    {
        week(name, &jobs, hour, None);
    }
    week("Google", &google, hour, None);
    week("Helios", &earth, hour, None);
    Ok(())
}

#[test]
fn matched_hour_preserves_the_queue_and_holds_its_own_last_reserve() {
    let mut jobs = vec![0; DAY + 270];
    jobs[DAY - 1] = 90;
    jobs[DAY..].iter_mut().step_by(12).for_each(|n| *n = 40);
    *jobs.last_mut().unwrap() = 250;
    let hour = (0..LOOKS).find(|&r| look(r) == 60).unwrap();
    let (daily, [fixed]) = matched(&jobs, 3, 4, &EVEN, [hour], &mut [[0]; 270]);
    assert_eq!(daily.service, lookback(&jobs, 3, 4, &EVEN).service);
    let mut cursor = super::Cursor::with_stations(3, EVEN.len());
    let live = replay(&jobs, 3, |t, previous, _| {
        if let Some(n) = previous {
            cursor.observe_stations(&EVEN, n, 3, 4);
        }
        if t < DAY {
            FIRST
        } else {
            EVEN[cursor.favoured_for_rule(hour)]
        }
    });
    assert_eq!(fixed.service, live);
    assert_eq!(fixed.shadow_steps, (jobs.len() - 1) * EVEN.len());
    assert_eq!(
        daily.shadow_steps - fixed.shadow_steps,
        (jobs.len() - 1) * LOOKS
    );
}
