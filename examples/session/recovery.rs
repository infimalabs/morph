//! Cost of keeping a forecast ready on exogenous, paired continuations.
#[path = "recovery/arms.rs"]
mod arms;
#[path = "recovery/tariff.rs"]
mod tariff;
use super::{Meter, Sample, Session, cost};
use arms::{Cache, Choice, Hedge, NAMES, choices};

const PHASE: usize = 24;
const HORIZON: usize = 3 * PHASE;
const GAP: usize = 38;
const LATE: usize = 54;
const PERSIST: usize = 1;
const HOT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Branch {
    Quiet,
    Switch,
    Drift,
}

impl Branch {
    // Continue the middle phase past its end only for the scorer's old-law control.
    fn middle(self, offset: usize) -> i64 {
        match self {
            Self::Quiet => 4,
            Self::Switch => {
                if offset.is_multiple_of(2) {
                    12
                } else {
                    4
                }
            }
            Self::Drift => 5 + offset as i64,
        }
    }
    fn sample(self, t: usize) -> Option<i64> {
        (t != GAP).then(|| {
            if (PHASE..2 * PHASE).contains(&t) {
                self.middle(t - PHASE)
            } else {
                4
            }
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Bill {
    error: u64,
    words: usize,
    withheld: usize,
    missing: usize,
    late: usize,
    switches: usize,
}
impl Bill {
    fn post(&mut self, choice: Choice, y: Option<i64>, late: bool) {
        self.words += choice.words;
        self.error += match y {
            None => {
                self.missing += 1;
                8
            }
            Some(_) if late => {
                self.late += 1;
                8
            }
            Some(_) if choice.point.is_none() => {
                self.withheld += 1;
                8
            }
            Some(v) => cost(choice.point, v),
        };
    }
    fn units(self, price: u32) -> i64 {
        16 * self.error as i64 + i64::from(price) * self.words as i64
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Lag {
    fresh: usize,
    streak: usize,
    // (fresh observations consumed, elapsed slots including confirmation)
    recovered: Option<(usize, usize)>,
    contradicted: Option<(usize, usize)>,
}
impl Lag {
    fn observe(
        &mut self,
        y: Option<i64>,
        old: i64,
        issued: Option<i64>,
        late: bool,
        elapsed: usize,
    ) {
        self.fresh += usize::from(y.is_some());
        if y.is_some_and(|v| v != old) {
            self.contradicted.get_or_insert((self.fresh, elapsed));
        }
        if !late && y.is_some() && issued == y {
            self.streak += 1;
        } else {
            self.streak = 0;
        }
        if self.streak == 2 {
            self.recovered.get_or_insert((self.fresh, elapsed));
        }
    }
}

#[derive(Default)]
struct Account {
    phases: [Bill; 3],
    lag: [Lag; 2],
}
impl Account {
    fn total(&self, price: u32) -> i64 {
        self.phases.iter().map(|b| b.units(price)).sum()
    }
}

// The scorer owns the branch and the deadline. Policies get only the next
// marked observation, and never see a future word or a phase transition.
fn replay(branch: Branch, mut trace: impl FnMut(usize, &[Choice; 8])) -> [Account; 8] {
    let m = Meter {
        source: "paired",
        unit: "counts",
        cadence: "slot",
        span: 1,
    };
    let mut session = Session::new(m);
    let mut hedges = [Cache::Hot, Cache::Restart, Cache::Salvage].map(Hedge::new);
    let mut book: [Account; 8] = std::array::from_fn(|_| Account::default());
    let mut prior = [None; 8];
    for t in 0..HORIZON {
        let predictions = choices(&session, &hedges);
        trace(t, &predictions);
        let y = branch.sample(t);
        let late = t == LATE;
        let phase = t / PHASE;
        for (i, c) in predictions.iter().copied().enumerate() {
            let a = &mut book[i];
            let b = &mut a.phases[phase];
            b.post(c, y, late);
            // Only changes between issued rules count. A gap clears continuity.
            if !late
                && y.is_some()
                && let Some(rule) = c.rule
                && prior[i].replace(rule).is_some_and(|p| p != rule)
            {
                b.switches += 1;
            }
            if y.is_none() {
                prior[i] = None;
            }
            if phase > 0 && branch != Branch::Quiet {
                let old = if phase == 1 {
                    4
                } else {
                    branch.middle(t - PHASE)
                };
                a.lag[phase - 1].observe(y, old, c.point, late, t % PHASE + 1);
            }
        }
        for (h, p) in hedges.iter_mut().zip(&predictions[HOT..]) {
            h.observe(y, late, *p);
        }
        session
            .push(Sample {
                meter: m,
                tick: t,
                value: y,
            })
            .unwrap();
    }
    book
}

fn boundary(q: i64, x: i64) -> String {
    // Expected hot-minus-rival bill: (1-p)q + px. No empirical estimate of p.
    match (q.signum(), x.signum()) {
        (1, -1) => format!("hot wins above {q}/{}", q - x),
        (-1, 1) => format!("hot wins below {}/{}", -q, x - q),
        (0, 0) => "tie throughout".into(),
        _ if q.max(x) <= 0 => "hot weakly dominates".into(),
        _ => "rival weakly dominates".into(),
    }
}

pub(super) fn run(price: u32) {
    tariff::check();
    println!(
        "Recovery: 72 enrolled slots. Bills in sixteenths: 16 × capped error (8 on missing/late/withheld) + {price} × retained word-slots. No extra reads. Times are fresh words/elapsed slots; censored means not confirmed by phase end."
    );
    let quiet = replay(Branch::Quiet, |_, _| {});
    for branch in [Branch::Quiet, Branch::Switch, Branch::Drift] {
        let measured;
        let book = if branch == Branch::Quiet {
            &quiet
        } else {
            measured = replay(branch, |_, _| {});
            &measured
        };
        let reference = &book[PERSIST];
        for (i, a) in book.iter().enumerate() {
            let excess: [i64; 3] = std::array::from_fn(|t| {
                a.phases[t].units(price) - reference.phases[t].units(price)
            });
            let total = a.total(price) - reference.total(price);
            assert_eq!(total, excess.iter().sum());
            let sum = |f: fn(Bill) -> usize| a.phases.iter().copied().map(f).sum::<usize>();
            print!(
                "{branch:?} {:7} bill={} error={} words={} withheld/missing/late={}/{}/{} phase excess vs persist={excess:?} end={total:+}",
                NAMES[i],
                a.total(price),
                a.phases.iter().map(|b| b.error).sum::<u64>(),
                sum(|b| b.words),
                sum(|b| b.withheld),
                sum(|b| b.missing),
                sum(|b| b.late)
            );
            if branch == Branch::Quiet {
                print!(
                    " false switches after prefix={}",
                    a.phases[1].switches + a.phases[2].switches
                );
            } else {
                for (phase, lag) in ["change", "return"].into_iter().zip(a.lag) {
                    let time = |x: Option<(usize, usize)>| {
                        x.map_or_else(|| "censored".into(), |(n, t)| format!("{n}/{t}"))
                    };
                    print!(
                        " {phase} contradiction={} useful={}",
                        time(lag.contradicted),
                        time(lag.recovered)
                    );
                }
            }
            println!();
        }
        if branch != Branch::Quiet {
            for rival in [PERSIST, HOT + 1, HOT + 2] {
                let q = quiet[HOT].total(price) - quiet[rival].total(price);
                let x = book[HOT].total(price) - book[rival].total(price);
                println!(
                    "{branch:?} vs {}: quiet difference={q:+}; changed difference={x:+}; {}",
                    NAMES[rival],
                    boundary(q, x)
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twins_issue_the_same_forecasts_through_the_first_changed_slot() {
        let mut prefix = Vec::new();
        let quiet = replay(Branch::Quiet, |t, c| {
            if t <= PHASE {
                prefix.push(*c)
            }
        });
        for b in [Branch::Switch, Branch::Drift] {
            let book = replay(b, |t, c| {
                if t <= PHASE {
                    assert_eq!(c, &prefix[t])
                }
            });
            for (i, a) in book.iter().enumerate() {
                assert_eq!(a.phases[0].units(1), quiet[i].phases[0].units(1));
                assert_eq!(a.phases[1].missing, 1);
                assert_eq!(a.phases[2].late, 1);
            }
            assert_eq!(book[0].lag[0].recovered, None);
            assert_eq!(book[PERSIST].lag[0].contradicted, Some((1, 1)));
        }
    }
    #[test]
    fn confirmation_needs_two_timely_measured_hits() {
        let mut lag = Lag::default();
        for (k, (v, p, late)) in [
            (None, None, false),
            (Some(7), None, false),
            (Some(7), Some(7), true),
            (Some(7), Some(7), false),
            (Some(7), Some(7), false),
        ]
        .into_iter()
        .enumerate()
        {
            lag.observe(v, 0, p, late, k + 1);
            if k < 4 {
                assert_eq!(lag.recovered, None);
            }
        }
        assert_eq!(lag.contradicted, Some((1, 2)));
        assert_eq!(lag.recovered, Some((4, 5)));
    }
}
