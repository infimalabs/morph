//! Seal only enough evidence for the declared late chute menu.
use super::*;

#[path = "carousel_menu_replay.rs"]
mod replay;
pub(super) use replay::run;
#[cfg(test)]
#[path = "carousel_menu_tests.rs"]
mod tests;

const EPOCH: u8 = 7;
const TICKS: u8 = 1;
const OLD: &[u8] = b"AAAA";
const SPLIT: &[u8] = b"ABCD";
const JOIN: &[u8] = b"ABBA";
const MAPS: [&[u8]; 3] = [OLD, SPLIT, JOIN];
const LOGS: [[(u8, bool); 4]; 3] = [
    [(0, true), (0, false), (0, true), (0, true)],
    [(0, true), (1, true), (1, true), (0, false)],
    [(0, true), (0, false), (3, true), (0, true)],
];
#[cfg(test)]
const MEMBERS: usize = 1 << LOGS.len();

fn desk(chutes: &[u8]) -> Desk<'_> {
    Desk {
        epoch: EPOCH,
        chutes,
        motion: Motion::Slide,
    }
}

fn options() -> [State; LOGS.len()] {
    let desk = desk(OLD);
    LOGS.map(|log| {
        let [_, masks, _] = frame::send(&desk, TICKS, &log).unwrap();
        frame::receive(&desk, &masks).unwrap()
    })
}

fn join(states: &[State], group: usize) -> State {
    let mut union = State {
        support: (0, 0),
        ..states[0]
    };
    for (i, state) in states.iter().enumerate() {
        assert_eq!((state.gap, state.left), (union.gap, union.left));
        if group & (1 << i) != 0 {
            union.support.0 |= state.support.0;
            union.support.1 |= state.support.1;
        }
    }
    union
}

fn can_finish(state: State) -> bool {
    MAPS.into_iter()
        .all(|map| desk(map).solve(state, &mut HashMap::new()).0 != u8::MAX)
}

fn best_partition(states: &[State]) -> Vec<usize> {
    let size = 1 << states.len();
    let admissible: Vec<_> = (0..size).map(|set| can_finish(join(states, set))).collect();
    let mut best = vec![(usize::MAX - 1, 0); size];
    best[0] = (0, 0);
    for left in 1..size {
        let first = 1 << left.trailing_zeros();
        let mut pick = left;
        while pick != 0 {
            if pick & first != 0 && admissible[pick] {
                best[left] = best[left].min((1 + best[left ^ pick].0, pick));
            }
            pick = (pick - 1) & left;
        }
    }
    let mut left = size - 1;
    let mut classes = Vec::new();
    while left != 0 {
        let pick = best[left].1;
        assert_ne!(pick, 0, "fixture must admit safe routing for each history");
        classes.push(pick);
        left ^= pick;
    }
    classes
}

fn from_label(
    states: &[State],
    classes: &[usize],
    bytes: &[u8],
    epoch: u8,
) -> Result<State, &'static str> {
    let [b'K', named, gap, ticks, count, label] = bytes else {
        return Err("invalid menu frame");
    };
    if (*named, *gap, *ticks, *count) != (epoch, states[0].gap, states[0].left, LOGS[0].len() as u8)
    {
        return Err("stale or incompatible menu frame");
    }
    let &set = classes
        .get(usize::from(*label))
        .ok_or("unassigned menu label")?;
    Ok(join(states, set))
}

fn seal(classes: &[usize], index: usize, header: &[u8]) -> [u8; 6] {
    let label = classes
        .iter()
        .position(|set| set & (1 << index) != 0)
        .unwrap() as u8;
    [b'K', header[1], header[2], header[3], header[4], label]
}

fn map(id: &str) -> Result<&'static [u8], &'static str> {
    match id {
        "old" => Ok(OLD),
        "split" => Ok(SPLIT),
        "join" => Ok(JOIN),
        _ => Err("destination outside the sealed menu"),
    }
}
