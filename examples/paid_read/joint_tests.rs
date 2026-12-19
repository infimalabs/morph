use super::*;

#[path = "joint_margin_tests.rs"]
mod margin_tests;

fn eligible_worlds(case: &Case, count: usize) -> Vec<&Shadow> {
    case.training.iter().filter(|w| w.count == count).collect()
}

fn cases() -> Vec<Case> {
    input::read(&input::demo_text()).unwrap()
}

#[derive(Clone)]
enum Tail {
    Stop(bool),
    Buy(Tap, Vec<(Reply, bool)>),
}

fn options(desk: &Desk, prefix: Tap, reply: Reply, worlds: &[&Shadow]) -> Vec<Tail> {
    let mut list = vec![Tail::Stop(false), Tail::Stop(true)];
    let at = reply.time(desk.clock.deadline);
    if at == desk.clock.deadline {
        return list;
    }
    for tap in Tap::ALL {
        if tap == prefix || desk.fees[tap as usize].is_none() {
            continue;
        }
        let mut distinct: Vec<_> = worlds.iter().map(|w| desk.observe(w, at, tap)).collect();
        distinct.sort_unstable();
        distinct.dedup();
        for behavior in 0..(1 << distinct.len()) {
            list.push(Tail::Buy(
                tap,
                distinct
                    .iter()
                    .enumerate()
                    .map(|(i, &r)| (r, behavior & (1 << i) != 0))
                    .collect(),
            ));
        }
    }
    list
}

fn error(answer: bool, w: &Shadow) -> u64 {
    if answer == w.truth { 0 } else { MISTAKE }
}

// Enumerate complete legal maps (including dominated terminal guesses).
// Score each policy by following the observations on each physical snapshot.
// In particular this does not minimize or sum branch quotes recursively.
fn oracle(desk: &Desk, worlds: &[&Shadow]) -> u64 {
    let mut best = [false, true]
        .map(|a| {
            worlds
                .iter()
                .map(|w| u64::from(w.mass) * error(a, w))
                .sum::<u64>()
        })
        .into_iter()
        .min()
        .unwrap();
    let start = desk.clock.epoch;
    if start == desk.clock.deadline {
        return best;
    }
    for tap in Tap::ALL {
        let Some(fee) = desk.fees[tap as usize] else {
            continue;
        };
        let first: Vec<_> = worlds.iter().map(|w| desk.observe(w, start, tap)).collect();
        let mut distinct = first.clone();
        distinct.sort_unstable();
        distinct.dedup();
        let branches: Vec<_> = distinct
            .iter()
            .map(|&reply| {
                let matching: Vec<_> = worlds
                    .iter()
                    .copied()
                    .zip(&first)
                    .filter_map(|(w, &r)| (r == reply).then_some(w))
                    .collect();
                options(desk, tap, reply, &matching)
            })
            .collect();
        for mut policy in 0..branches.iter().map(Vec::len).product::<usize>() {
            let choices: Vec<_> = branches
                .iter()
                .map(|arms| {
                    let ix = policy % arms.len();
                    policy /= arms.len();
                    &arms[ix]
                })
                .collect();
            let mut total = 0;
            for (w, reply) in worlds.iter().zip(&first) {
                let tail = choices[distinct.binary_search(reply).unwrap()];
                let cost = match tail {
                    Tail::Stop(action) => error(*action, w),
                    Tail::Buy(next, ends) => {
                        let r = desk.observe(w, reply.time(desk.clock.deadline), *next);
                        let answer = ends.iter().find(|(got, _)| *got == r).unwrap().1;
                        error(answer, w) + u64::from(desk.fees[*next as usize].unwrap())
                    }
                };
                total += u64::from(w.mass) * (cost + u64::from(fee));
            }
            best = best.min(total);
        }
    }
    best
}

#[test]
fn joint_quote_matches_exhaustive_legal_policies_with_integer_masses() {
    for case in cases() {
        let desk = &case.desk;
        for (_, trial) in case.trials {
            let worlds: Vec<_> = case
                .training
                .iter()
                .filter(|w| w.count == trial.jobs.len())
                .collect();
            let plan = desk
                .quote(&worlds, desk.clock.epoch, desk.fees, ATTEMPTS)
                .unwrap();
            assert_eq!(plan.cost, oracle(desk, &worlds), "{}", case.name);
        }
    }
    let text = "\
desk biased 20 3 1 2 5
train 6 1 2 - 16:urgent 20:normal
train 2 1 1 1 16:normal 20:urgent
train 3 1 1@19 1 20:urgent 16:normal
train 1 2 1 2 20:normal 16:urgent
train 2 1@19 1 2 20:normal 20:urgent
";
    let case = &input::read(text).unwrap()[0];
    let worlds = eligible_worlds(case, 2);
    let desk = &case.desk;
    let quote = desk
        .quote(&worlds, desk.clock.epoch, desk.fees, ATTEMPTS)
        .unwrap();
    assert_eq!(quote.cost, oracle(desk, &worlds));
}

#[test]
fn complementary_fields_need_joint_delivery_and_a_common_deadline() {
    let fixtures = cases();
    let quote = |name, left| {
        let case = fixtures.iter().find(|c| c.name == name).unwrap();
        let worlds = eligible_worlds(case, 2);
        case.desk
            .quote(&worlds, case.desk.clock.epoch, case.desk.fees, left)
            .unwrap()
    };
    assert_eq!(
        quote("uniform", 0),
        Quote {
            cost: 16,
            action: Action::Stop(false)
        }
    );
    let uniform = &fixtures[0];
    let worlds = eligible_worlds(uniform, 2);
    for tap in [Tap::Age, Tap::Priority] {
        assert_eq!(
            uniform
                .desk
                .last_read(&worlds, uniform.desk.clock.epoch, tap, 4, 0),
            16
        );
        assert_eq!(
            uniform
                .desk
                .last_read(&worlds, uniform.desk.clock.epoch, tap, 4, 1),
            20
        );
    }
    assert_eq!(quote("uniform", 1), quote("uniform", 0));
    assert_eq!(
        quote("uniform", ATTEMPTS),
        Quote {
            cost: 8,
            action: Action::Buy(Tap::Age)
        }
    );
    for (name, cost, action) in [
        ("together", 28, Action::Buy(Tap::Age)),
        ("apart", 32, Action::Stop(false)),
    ] {
        let case = fixtures.iter().find(|c| c.name == name).unwrap();
        for tap in [Tap::Age, Tap::Priority] {
            let arrive: u64 = case
                .training
                .iter()
                .filter(|w| {
                    matches!(
                        case.desk.observe(w, case.desk.clock.epoch, tap),
                        Reply::Fresh(..)
                    )
                })
                .map(|w| u64::from(w.mass))
                .sum();
            assert_eq!(arrive, 4);
        }
        assert_eq!(quote(name, ATTEMPTS), Quote { cost, action });
    }
    for name in ["short", "tie"] {
        assert_eq!(quote(name, ATTEMPTS), quote("uniform", 0));
    }
    assert_eq!(
        quote("direct", ATTEMPTS),
        Quote {
            cost: 4,
            action: Action::Buy(Tap::Direct)
        }
    );
}

#[test]
fn joint_replay_rejects_old_epoch_and_bills_the_delivered_path() {
    let mut out = Vec::new();
    let bill = run(&input::demo_text(), &mut out).unwrap();
    assert_eq!(bill, 51);
    let out = String::from_utf8(out).unwrap();
    let block = |id: &str| {
        out.split_once(id)
            .unwrap()
            .1
            .split_once("\n  at")
            .unwrap()
            .0
    };
    assert!(
        block("uniform/match").contains("ask priority at 21 fee=1 -> Fresh(22, Slot(Some(0)))")
    );
    assert!(block("early/empty-age").contains("Slot(None)"));
    assert!(!block("early/empty-age").contains("ask priority"));
    assert!(!block("early/one-job").contains("ask "));
    assert!(block("together/late").contains("ask age at 20 fee=1 -> Missing"));
    assert!(!block("together/late").contains("ask priority"));
    assert!(block("stale/mixed").contains("Stale { arrival: 22, sampled: 19 }"));
    assert!(
        out.contains("at 22: choice=None evidence=Insufficient direct=true fees=2 loss=8 bill=10")
    );
    assert!(out.contains("choice=Some(false) evidence=Insufficient direct=true fees=0 loss=8"));
}
