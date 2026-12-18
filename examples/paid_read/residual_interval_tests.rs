//! Two threshold probes on a line, with a carried residual lie budget.

#[derive(Clone, Copy, Debug)]
struct World {
    rank: i32,
    actions: (i32, i32),
    clean: bool,
}

#[derive(Clone, Copy)]
struct Line<'a> {
    cuts: &'a [i32],
    head: i32,
    toll: u32,
    budget: u32,
}

impl Line<'_> {
    fn after(self, cut: i32) -> Option<Self> {
        Some(Self {
            head: cut,
            budget: self
                .budget
                .checked_sub(self.head.abs_diff(cut) + self.toll)?,
            ..self
        })
    }
}

type Witness = u64; // Small replay supports only.
type Pair = (usize, usize);
type Reading = (i32, bool);

fn mask(pair: Pair) -> Witness {
    (1 << pair.0) | (1 << pair.1)
}

fn conflicts(worlds: &[World]) -> impl Iterator<Item = Pair> + '_ {
    worlds.iter().enumerate().flat_map(|(i, a)| {
        worlds
            .iter()
            .enumerate()
            .skip(i + 1)
            .filter_map(move |(j, b)| {
                (a.actions.0 > b.actions.1 || b.actions.0 > a.actions.1).then_some((i, j))
            })
    })
}

// World order is rank order. A separating cut must be in (rank(i), rank(j)].
struct Gaps {
    lower: Pair,
    upper: Pair,
}

impl Gaps {
    fn new(mut pairs: impl Iterator<Item = Pair>) -> Option<Self> {
        let first = pairs.next()?;
        Some(pairs.fold(
            Self {
                lower: first,
                upper: first,
            },
            |mut gaps, pair| {
                if pair.0 > gaps.lower.0 {
                    gaps.lower = pair;
                }
                if pair.1 < gaps.upper.1 {
                    gaps.upper = pair;
                }
                gaps
            },
        ))
    }

    fn contains(&self, worlds: &[World], cut: i32) -> bool {
        worlds[self.lower.0].rank < cut && cut <= worlds[self.upper.1].rank
    }

    fn witness(&self) -> Witness {
        mask(self.lower) | mask(self.upper)
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Plan {
    Act,
    Read {
        first: i32,
        second: [Option<i32>; 2],
    },
}

fn suffix(worlds: &[World], line: Line<'_>, right: bool) -> Result<Option<i32>, Witness> {
    let relevant = conflicts(worlds).filter(|&(i, j)| {
        let [a, b] = [worlds[i], worlds[j]];
        let on_side = |world: World| (world.rank >= line.head) == right;
        match (a.clean, b.clean) {
            (false, false) => on_side(a) && on_side(b),
            (false, true) => on_side(a),
            (true, false) => on_side(b),
            (true, true) => unreachable!("incompatible clean pair rules out the first cut"),
        }
    });
    let Some(gaps) = Gaps::new(relevant) else {
        return Ok(None);
    };
    line.cuts
        .iter()
        .copied()
        .find(|&cut| line.after(cut).is_some() && gaps.contains(worlds, cut))
        .map(Some)
        .ok_or_else(|| gaps.witness())
}

fn solve(worlds: &[World], line: Line<'_>) -> Result<Plan, Witness> {
    let Some(pair) = conflicts(worlds).next() else {
        return Ok(Plan::Act);
    };
    if let Some(clean_pair) = conflicts(worlds).find(|&(i, j)| worlds[i].clean && worlds[j].clean) {
        return Err(mask(clean_pair));
    }
    let mixed = Gaps::new(conflicts(worlds).filter(|&(i, j)| worlds[i].clean != worlds[j].clean));
    let first_blockers = || mixed.as_ref().map_or(0, Gaps::witness);
    let mut right_failure = None;
    for &first in line.cuts {
        let Some(after) = line.after(first) else {
            continue;
        };
        if mixed
            .as_ref()
            .is_some_and(|gaps| !gaps.contains(worlds, first) || after.budget < after.toll)
        {
            continue;
        }
        let left = match suffix(worlds, after, false) {
            Ok(left) => left,
            Err(tail) => return Err(tail | right_failure.unwrap_or_else(first_blockers)),
        };
        match suffix(worlds, after, true) {
            Ok(right) => {
                return Ok(Plan::Read {
                    first,
                    second: [left, right],
                });
            }
            Err(tail) => right_failure = Some(tail),
        }
    }
    Err(match right_failure {
        Some(tail) => tail | first_blockers(),
        None => mixed.as_ref().map_or_else(|| mask(pair), Gaps::witness),
    })
}

const REPLIES: [bool; 2] = [false, true];

fn compatible(world: World, journal: &[Reading]) -> bool {
    journal
        .iter()
        .filter(|&&(cut, got)| (world.rank >= cut) != got)
        .count()
        <= usize::from(world.clean)
}

// Unpruned referee: replay every literal reply, retaining an opening by the
// number of wrong reports on that concrete path. Enumerate terminal actions
// independently of the separating-pair proof.
fn literal(
    worlds: &[World],
    line: Line<'_>,
    journal: &mut Vec<Reading>,
    left: u8,
    repeats: bool,
) -> bool {
    let live = || {
        worlds
            .iter()
            .copied()
            .filter(|&world| compatible(world, journal))
    };
    let Some(first) = live().next() else {
        return true;
    };
    if (first.actions.0..=first.actions.1)
        .any(|action| live().all(|world| (world.actions.0..=world.actions.1).contains(&action)))
    {
        return true;
    }
    left > 0
        && line.cuts.iter().copied().any(|cut| {
            let Some(after) = line.after(cut) else {
                return false;
            };
            (repeats || journal.iter().all(|&(old, _)| cut != old))
                && REPLIES.into_iter().all(|bit| {
                    journal.push((cut, bit));
                    let wins = literal(worlds, after, journal, left - 1, repeats);
                    journal.pop();
                    wins
                })
        })
}

fn replay(worlds: &[World], mut line: Line<'_>, plan: &Plan, actual: World, lie: Option<usize>) {
    let mut journal = Vec::with_capacity(2);
    let mut issue = |cut| {
        assert!(line.cuts.contains(&cut));
        line = line.after(cut).expect("probe issued by its deadline");
        let reply = (actual.rank >= cut) ^ (lie == Some(journal.len()));
        journal.push((cut, reply));
        reply
    };
    if let Plan::Read { first, second } = *plan {
        let reply = issue(first);
        if let Some(cut) = second[usize::from(reply)] {
            issue(cut);
        }
    }
    let live = || {
        worlds
            .iter()
            .copied()
            .filter(|&world| compatible(world, &journal))
    };
    let action = live().map(|world| world.actions.0).max().unwrap();
    assert!((actual.actions.0..=actual.actions.1).contains(&action));
    assert!(live().all(|world| (world.actions.0..=world.actions.1).contains(&action)));
}

fn verify(worlds: &[World], line: Line<'_>) {
    let answer = solve(worlds, line);
    assert_eq!(
        answer.is_ok(),
        literal(worlds, line, &mut Vec::new(), 2, true),
        "{worlds:?}, {}",
        line.budget
    );
    match answer {
        Ok(plan) => {
            for &actual in worlds {
                replay(worlds, line, &plan, actual, None);
                if actual.clean {
                    for lie in 0..2 {
                        replay(worlds, line, &plan, actual, Some(lie));
                    }
                }
            }
        }
        Err(witness) => {
            assert!(witness.count_ones() <= 8);
            let reduced: Vec<_> = worlds
                .iter()
                .enumerate()
                .filter_map(|(i, &world)| (witness & (1 << i) != 0).then_some(world))
                .collect();
            assert!(
                !literal(&reduced, line, &mut Vec::new(), 2, true),
                "witness {reduced:?}"
            );
        }
    }
}

#[test]
fn residual_interval_matches_literal_two_probe_policies() {
    const RANKS: usize = 4;
    let actions = [(-1, -1), (-1, 0), (0, 1), (1, 1)];
    let radix = actions.len() * 2;
    for mut code in 0..radix.pow(RANKS as u32) {
        let worlds: [World; RANKS] = std::array::from_fn(|rank| {
            let world = World {
                rank: rank as i32,
                actions: actions[code % actions.len()],
                clean: code / actions.len() % 2 != 0,
            };
            code /= radix;
            world
        });
        for cuts in [&[1, 2, 3][..], &[0, 2, 4], &[]] {
            for budget in [0, 2, 3, 4, 8] {
                verify(
                    &worlds,
                    Line {
                        cuts,
                        head: 0,
                        toll: 1,
                        budget,
                    },
                );
            }
        }
    }
}

#[test]
fn residual_interval_restart_needs_the_spent_mask_and_a_repeat() {
    let mut worlds = [
        World {
            rank: 0,
            actions: (0, 0),
            clean: false,
        },
        World {
            rank: 1,
            actions: (1, 1),
            clean: false,
        },
    ];
    let line = Line {
        cuts: &[1],
        head: 0,
        toll: 1,
        budget: 3,
    };
    assert_eq!(
        solve(&worlds, line),
        Ok(Plan::Read {
            first: 1,
            second: [None, None]
        })
    );
    worlds[0].clean = true;
    assert_eq!(
        solve(&worlds, line),
        Ok(Plan::Read {
            first: 1,
            second: [None, Some(1)]
        })
    );
    verify(&worlds, line);
    assert!(!literal(&worlds, line, &mut Vec::new(), 2, false));
    let late = Line {
        budget: line.budget - 1,
        ..line
    };
    assert!(solve(&worlds, late).is_err());
    verify(&worlds, late);
    worlds[1].clean = true;
    assert!(solve(&worlds, line).is_err());
    verify(&worlds, line);
}

#[test]
fn residual_interval_eight_histories_can_be_necessary() {
    const PAIRS: usize = 4;
    let worlds: [World; 2 * PAIRS] = std::array::from_fn(|rank| {
        let k = (rank / 2) as i32;
        let low = k + (rank % 2) as i32 * 2;
        World {
            rank: rank as i32,
            actions: (low, low + 1),
            clean: false,
        }
    });
    let cuts: Vec<_> = (1..worlds.len() as i32).collect();
    let line = Line {
        cuts: &cuts,
        head: 0,
        toll: 1,
        budget: 20,
    };
    assert_eq!(solve(&worlds, line), Err((1 << worlds.len()) - 1));
    verify(&worlds, line);
    for deleted in 0..worlds.len() {
        let reduced: Vec<_> = worlds
            .iter()
            .enumerate()
            .filter_map(|(i, &world)| (i != deleted).then_some(world))
            .collect();
        assert!(solve(&reduced, line).is_ok());
        verify(&reduced, line);
    }
}
