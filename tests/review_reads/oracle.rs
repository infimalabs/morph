use super::model::{Check, Move, Route, Rules, Score, View};

// Literal simultaneous cases. Input rows follow the public prior, not an
// advisor's accumulated loss table. Columns are the three posted questions.
const RESPONSES: [[usize; 3]; 8] = [
    [0, 0, 0],
    [0, 4, 0],
    [0, 1, 1],
    [0, 4, 1],
    [1, 0, 2],
    [1, 4, 2],
    [1, 1, 3],
    [1, 4, 3],
];
const TIMELY_SECOND: [usize; 8] = [0, 0, 1, 1, 0, 0, 1, 1];
const LOSSES: [[u64; 3]; 4] = [[4, 0, 8], [4, 8, 0], [4, 8, 0], [4, 0, 8]];

pub fn reply(world: usize, check: Check, rules: Rules) -> usize {
    if check == Check::Second && !rules.half_late {
        TIMELY_SECOND[world]
    } else {
        RESPONSES[world][check as usize]
    }
}

pub fn charge(world: usize, route: Route) -> u64 {
    LOSSES[RESPONSES[world][Check::Both as usize]][route as usize]
}

#[derive(Clone)]
enum Tree {
    End(Route),
    Ask(Check, Vec<(usize, Tree)>),
}

impl Tree {
    fn first(&self) -> Move {
        match self {
            Self::End(route) => Move::Stop(*route),
            Self::Ask(check, _) => Move::Buy(*check),
        }
    }

    fn run(&self, world: usize, rules: Rules) -> u64 {
        match self {
            Self::End(route) => charge(world, *route),
            Self::Ask(check, branches) => {
                let answer = reply(world, *check, rules);
                let (_, next) = branches.iter().find(|(r, _)| *r == answer).unwrap();
                rules.fees[*check as usize] + next.run(world, rules)
            }
        }
    }
}

// Enumerate the whole Cartesian product of legal continuations at each node.
// Evaluate only afterwards. A tree never gets to branch on an unread world.
fn trees(
    worlds: &[usize],
    rules: Rules,
    left: bool,
    direct_allowed: bool,
    ticks: u8,
    purse: u64,
) -> Vec<Tree> {
    let mut all = vec![Tree::End(Route::Wait), Tree::End(Route::Serial)];
    if rules.separate {
        all.push(Tree::End(Route::Separate));
    }
    if ticks == 0 {
        return all;
    }
    for (check, available) in [
        (Check::First, true),
        (Check::Second, left),
        (Check::Both, direct_allowed),
    ] {
        let fee = rules.fees[check as usize];
        if !available || purse < fee {
            continue;
        }
        let mut combinations = vec![Vec::new()];
        for r in 0..5 {
            let group: Vec<_> = worlds
                .iter()
                .copied()
                .filter(|&w| reply(w, check, rules) == r)
                .collect();
            if group.is_empty() {
                continue;
            }
            let choices = trees(
                &group,
                rules,
                left || check != Check::Second,
                false,
                ticks - 1,
                purse - fee,
            );
            combinations = combinations
                .into_iter()
                .flat_map(|prefix| {
                    choices.iter().map(move |choice| {
                        let mut extended = prefix.clone();
                        extended.push((r, choice.clone()));
                        extended
                    })
                })
                .collect();
        }
        all.extend(
            combinations
                .into_iter()
                .map(|branches| Tree::Ask(check, branches)),
        );
    }
    all
}

pub fn best(
    view: View,
    rules: Rules,
    left: bool,
    direct: bool,
    depth: u8,
) -> (Score, usize, usize) {
    let worlds: Vec<_> = view.worlds().collect();
    let trees = trees(
        &worlds,
        rules,
        left,
        direct,
        view.ticks.min(depth),
        view.purse,
    );
    let best = trees
        .iter()
        .map(|t| (worlds.iter().map(|&w| t.run(w, rules)).sum(), t.first()))
        .min()
        .unwrap();
    (best, trees.len(), trees.len() * worlds.len())
}
