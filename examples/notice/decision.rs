//! Finite counterfactual service decisions, not forecasts of the next minute.
use super::{Jobs, probe::Probe};

const SLOTS: Jobs = [2; 4];
const COMPLETED: Jobs = [2, 1, 2, 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    ToA,
    ToD,
    Infeasible,
}

// Protect all offered D, then maximize completions, resolving ties toward A.
fn action(d: Jobs) -> Action {
    let mut best = None;
    for (target, choice) in [(0, Action::ToA), (3, Action::ToD)] {
        let mut grant = SLOTS;
        grant[1] -= 1;
        grant[target] += 1;
        let done: Jobs = std::array::from_fn(|i| grant[i].min(d[i]));
        let served = done.iter().sum::<u64>();
        if done[3] == d[3] && best.is_none_or(|(n, _)| served > n) {
            best = Some((served, choice));
        }
    }
    best.map_or(Action::Infeasible, |(_, choice)| choice)
}

// B is underfull, so B's observed completion equals its offer. For the
// three saturated classes, enumerate every composition of the unseen excess.
fn fiber(total: u64) -> Vec<Jobs> {
    let Some(excess) = total.checked_sub(COMPLETED.iter().sum()) else {
        return Vec::new();
    };
    (0..=excess)
        .flat_map(|a| (0..=excess - a).map(move |d| [2 + a, 1, 2 + excess - a - d, 2 + d]))
        .collect()
}

#[derive(Clone, Copy)]
enum Read {
    None,
    Bit(usize),
    Full,
}

fn certify(states: &[Jobs], actual: Jobs, minute: usize, read: Read) -> Option<Action> {
    let agrees = |candidate: &Jobs| match read {
        Read::None => true,
        Read::Full => *candidate == actual,
        Read::Bit(class) => {
            let p = Probe {
                minute,
                class,
                slots: SLOTS[class],
            };
            p.read(Some((minute, p.sample(actual[class])))) == Some(candidate[class] > p.slots)
        }
    };
    let mut choices = states
        .iter()
        .filter(|candidate| agrees(candidate))
        .copied()
        .map(action);
    let first = choices.next()?;
    choices.all(|a| a == first).then_some(first)
}

#[test]
fn protected_decision_fiber() {
    let states = fiber(8);
    let [a, c, d] = [[3, 1, 2, 2], [2, 1, 3, 2], [2, 1, 2, 3]];
    assert_eq!(states.len(), 3);
    for state in [a, c, d] {
        assert!(states.contains(&state));
    }
    assert_eq!((action(a), action(d)), (Action::ToA, Action::ToD));
    assert_eq!(certify(&states, d, 0, Read::None), None);
    for state in [a, c, d] {
        assert_eq!(
            certify(&states, state, 0, Read::Bit(3)),
            Some(action(state))
        );
    }
    // No extra read needed; no extra read can help; and an inconsistent
    // offered-work denominator is not proof that every action is infeasible.
    assert_eq!(
        certify(&fiber(7), COMPLETED, 0, Read::None),
        Some(Action::ToA)
    );
    let overloaded = [2, 1, 2, 4];
    assert_eq!(
        certify(&fiber(9), overloaded, 0, Read::Full),
        Some(Action::Infeasible)
    );
    assert!(fiber(6).is_empty());

    // Same four completed-minute questions; four prepaid class captures per
    // policy. Full counts consume the whole budget in the first minute.
    for (reads, expected) in [
        ([Read::Bit(3); 4], 4),
        ([Read::Bit(0), Read::Bit(1), Read::Bit(2), Read::Bit(3)], 2),
        ([Read::Bit(0); 4], 1),
        ([Read::Full, Read::None, Read::None, Read::None], 1),
    ] {
        let mut certified = 0;
        let mut captures = 0;
        for (minute, (read, state)) in reads.into_iter().zip([a, c, d, d]).enumerate() {
            captures += match read {
                Read::None => 0,
                Read::Bit(_) => 1,
                Read::Full => 4,
            };
            if let Some(choice) = certify(&states, state, minute, read) {
                assert_eq!(choice, action(state));
                let d_slots = 2 + u64::from(choice == Action::ToD);
                assert!(d_slots >= state[3]);
                certified += 1;
            }
        }
        assert_eq!((captures, certified), (4, expected));
    }
}
