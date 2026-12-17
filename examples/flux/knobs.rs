//! Fix one setting or choose it each morning, without resetting the served pool.
use super::daily::{BASE, Case, history};
use super::throttle::STATIONS;
use crate::carried::cost;
use crate::plant::Ratio;
use crate::{DAY, Did, Follow, HORIZON, MOVES, Pool, Size, WARM};

#[derive(Clone, Copy)]
struct Rule {
    plant: Follow,
    gap: usize,
    memory: usize,
}

impl Rule {
    fn held(plant: Follow) -> Self {
        Self {
            plant,
            gap: 0,
            memory: 0,
        }
    }

    fn clock(gap: usize, memory: usize) -> Self {
        Self {
            plant: BASE,
            gap,
            memory,
        }
    }
}

fn drain(pool: &mut Pool, rule: Follow, warm: u64, mut t: usize, result: &mut Did) {
    while pool.waiting != 0 {
        pool.minute(Size::Follow(rule), warm, t as u64, 0, result);
        t += 1;
    }
}

impl Case<'_> {
    fn row<const N: usize>(&self, name: &str, rules: [Rule; N]) {
        let Self {
            jobs, warm, price, ..
        } = *self;
        let mut shadow = rules.map(|_| Pool::default());
        let mut targets = rules.map(|r| r.plant);
        let mut live = Pool::default();
        let (mut fixed, mut picked) = (Did::default(), Did::default());
        let (mut choice, mut changed, mut shadow_clocks, mut live_clocks) = (0, 0, 0, 0);
        for (d, day) in jobs.chunks_exact(DAY).enumerate() {
            let trains_next = (d + 1) * DAY < jobs.len();
            let mut bills = [Did::default(); N];
            for (minute, &jobs) in day.iter().enumerate() {
                let t = d * DAY + minute;
                for (i, rule) in rules.iter().enumerate() {
                    if !trains_next && i != 0 && i != choice {
                        continue;
                    }
                    if rule.gap != 0 && t != 0 && t.is_multiple_of(rule.gap) {
                        targets[i].slack = self.winner(t, rule.memory);
                        shadow_clocks += usize::from(i != 0 && trains_next);
                        live_clocks += usize::from(i == choice);
                    }
                    if trains_next || i == 0 {
                        shadow[i].minute(
                            Size::Follow(targets[i]),
                            warm,
                            t as u64,
                            jobs,
                            &mut bills[i],
                        );
                    }
                }
                if d != 0 {
                    live.minute(
                        Size::Follow(targets[choice]),
                        warm,
                        t as u64,
                        jobs,
                        &mut picked,
                    );
                }
            }
            if d == 0 {
                live = shadow[0].clone();
            } else {
                fixed = fixed.then(bills[0]);
            }
            if trains_next {
                let next = (0..N)
                    .min_by_key(|&i| cost(bills[i], price.into()))
                    .unwrap();
                changed += usize::from(next != choice);
                choice = next;
            }
        }
        drain(&mut shadow[0], targets[0], warm, jobs.len(), &mut fixed);
        drain(&mut live, targets[choice], warm, jobs.len(), &mut picked);
        let (base, picked) = (cost(fixed, price.into()), cost(picked, price.into()));
        let training_days = jobs.len() / DAY - 1;
        let extra_minutes = (N - 1) * training_days * DAY;
        let scores = training_days * N;
        println!(
            "{name} {warm} {price} {base} {picked} {changed} {extra_minutes} {scores} {shadow_clocks} {live_clocks}"
        );
    }
}

pub(crate) fn print(jobs: &[u64]) {
    assert_eq!(jobs.len(), 7 * DAY);
    println!(
        "Candidates in tie order (fixed first): horizon 2,1,4,8,16; spare 15,7,10,20,24; growth/release unlimited,1,5/4,3/2,2; gap 1,5,15,60,240; memory 240,1,5,15,60,1440. Clock control: gap 1, memory 240 minutes."
    );
    println!(
        "knob warm move fixed selected changes extra-shadow-minutes daily-scores extra-shadow-clock-polls selected-clock-polls"
    );
    let limits = [None, Some((1, 1)), Some((5, 4)), Some((3, 2)), Some((2, 1))]
        .map(|r| r.map(|(up, per)| Ratio { up, per }));
    for warm in WARM {
        let history = history(jobs, warm);
        for price in MOVES {
            let case = Case {
                jobs,
                warm,
                price,
                wait_price: 1,
                prefix: &history,
            };
            case.row(
                "horizon",
                [HORIZON, 1, 4, 8, 16].map(|horizon| Rule::held(Follow { horizon, ..BASE })),
            );
            case.row(
                "spare",
                [STATIONS[2], 7, 10, 20, 24].map(|slack| Rule::held(Follow { slack, ..BASE })),
            );
            case.row(
                "growth",
                limits.map(|grow| Rule::held(Follow { grow, ..BASE })),
            );
            case.row(
                "release",
                limits.map(|shrink| Rule::held(Follow { shrink, ..BASE })),
            );
            case.row("gap", [1, 5, 15, 60, 240].map(|g| Rule::clock(g, 240)));
            case.row(
                "memory",
                [240, 1, 5, 15, 60, 1440].map(|m| Rule::clock(1, m)),
            );
        }
    }
}
