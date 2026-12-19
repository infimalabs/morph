//! Enumeration control. It prices executable policies, not oracle actions on hidden jobs.
use super::*;

pub(super) fn tapes() -> impl Iterator<Item = [usize; PHASES]> {
    let menu = 0..TAPES.len();
    menu.clone().flat_map(move |a| {
        let last = menu.clone();
        menu.clone()
            .flat_map(move |b| last.clone().map(move |c| [a, b, c]))
    })
}

#[derive(Clone, Copy)]
struct History {
    tape: [usize; PHASES],
    treatment: Credit,
    baseline: Credit,
    excess: i64,
}

fn histories() -> impl Iterator<Item = History> {
    tapes().map(|tape| History {
        tape,
        treatment: Credit::EVEN,
        baseline: Credit::EVEN,
        excess: 0,
    })
}

fn advance(
    book: &Book,
    mut h: History,
    phase: usize,
    trial: Trial,
    cap: i64,
) -> Option<(History, &Window)> {
    let tape = h.tape[phase];
    let live = book.get(tape, trial, h.treatment);
    let baseline = book.get(tape, Trial::Never, h.baseline);
    for t in 0..END {
        let spent = live.ticks[t].bill.cost() - baseline.ticks[t].bill.cost();
        if h.excess + spent > cap {
            return None;
        }
    }
    h.excess += live.cost() - baseline.cost();
    h.treatment = live.credit();
    h.baseline = baseline.credit();
    Some((h, live))
}

pub(super) fn best_fixed(book: &Book, rights: [Option<Trial>; PHASES], cap: i64) -> (usize, i64) {
    (0..1 << PHASES)
        .filter_map(|mask| {
            let mut objective = 0;
            for mut h in histories() {
                for (i, right) in rights.into_iter().enumerate() {
                    let trial = if mask & (1 << i) == 0 {
                        Trial::Never
                    } else {
                        right?
                    };
                    h = advance(book, h, i, trial, cap)?.0;
                }
                objective += h.excess;
            }
            Some((objective, mask))
        })
        .min()
        .map(|(cost, mask)| (mask, cost))
        .expect("hold is always feasible at a nonnegative cap")
}

fn same_reply(a: &Window, b: &Window) -> bool {
    (0..END).all(|t| a.ticks[t].observed == b.ticks[t].observed)
}

fn after_ingress(
    book: &Book,
    rights: &[Option<Trial>; PHASES],
    cap: i64,
    worlds: &[History],
    phase: usize,
) -> Option<i64> {
    // All worlds in this group have the same visible history and ingress.
    // Try every legal choice once for the whole group. Distinct observations
    // permit different next choices, never different choices in this group.
    [Some(Trial::Never), rights[phase]]
        .into_iter()
        .flatten()
        .filter_map(|trial| {
            let mut branches: Vec<(&Window, Vec<History>)> = Vec::new();
            for &start in worlds {
                let (next, wire) = advance(book, start, phase, trial, cap)?;
                if let Some((_, branch)) =
                    branches.iter_mut().find(|(seen, _)| same_reply(seen, wire))
                {
                    branch.push(next);
                } else {
                    branches.push((wire, vec![next]));
                }
            }
            branches
                .iter()
                .map(|(_, next)| before_ingress(book, rights, cap, next, phase + 1))
                .sum()
        })
        .min()
}

fn before_ingress(
    book: &Book,
    rights: &[Option<Trial>; PHASES],
    cap: i64,
    worlds: &[History],
    phase: usize,
) -> Option<i64> {
    if phase == PHASES {
        return Some(worlds.iter().map(|h| h.excess).sum());
    }
    [1, 3]
        .into_iter()
        .map(|n| {
            let bucket: Vec<_> = worlds
                .iter()
                .copied()
                .filter(|h| released(h.tape[phase]) == n)
                .collect();
            if bucket.is_empty() {
                Some(0)
            } else {
                after_ingress(book, rights, cap, &bucket, phase)
            }
        })
        .sum()
}

pub(super) fn best_policy(book: &Book, rights: [Option<Trial>; PHASES], cap: i64) -> Option<i64> {
    before_ingress(book, &rights, cap, &histories().collect::<Vec<_>>(), 0)
}

#[cfg(test)]
pub(super) fn check_guard(book: &Book, rights: [Option<Trial>; PHASES], cap: i64, got: &[Phase]) {
    let mut worlds: Vec<_> = histories().collect();
    for (phase, (right, got)) in rights.into_iter().zip(got).enumerate() {
        let ingress = got.live.ticks[0].observed.released;
        worlds.retain(|h| {
            book.get(h.tape[phase], Trial::Never, h.treatment).ticks[0]
                .observed
                .released
                == ingress
        });
        assert!(!worlds.is_empty());
        let fits = |trial| {
            worlds.iter().all(|h| {
                let mut h = *h;
                h.excess += REVIEW;
                if h.excess > cap {
                    return false;
                }
                for i in phase..PHASES {
                    let action = if i == phase { trial } else { Trial::Never };
                    let Some((next, _)) = advance(book, h, i, action, cap) else {
                        return false;
                    };
                    h = next;
                }
                true
            })
        };
        let gain = |trial| {
            worlds
                .iter()
                .map(|h| {
                    let cost = |action| book.get(h.tape[phase], action, h.treatment).cost();
                    cost(Trial::Never) - cost(trial) - REVIEW
                })
                .sum::<i64>()
        };
        let (trial, effort, why) = match right {
            None => (Trial::Never, 0, "no acquisition right"),
            Some(_) if ingress == 1 => (Trial::Never, 0, "one job: no choice to improve"),
            Some(_) if !fits(Trial::Never) => (Trial::Never, 0, "no room even for review"),
            Some(trial) if gain(trial) <= 0 => (Trial::Never, REVIEW, "no priced gain"),
            Some(trial) if !fits(trial) => (Trial::Never, REVIEW, "prefix cap"),
            Some(trial) => (trial, REVIEW, "buy"),
        };
        assert_eq!(got.choice, Choice { trial, effort, why }, "phase {phase}");
        worlds.retain_mut(|h| {
            h.excess += effort;
            let (next, wire) = advance(book, *h, phase, trial, cap).unwrap();
            *h = next;
            same_reply(wire, &got.live)
        });
        assert!(!worlds.is_empty());
    }
}
