use super::*;
use std::ops::RangeInclusive;

#[path = "loan.rs"]
pub(super) mod loan;
#[path = "undo_replay.rs"]
mod replay;
#[cfg(test)]
#[path = "undo_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Decision {
    Restored,
    Pinned([u64; 2]),
    OutsideBand(u64),
    Drain,
    Supply(u64),
    Transfer,
}

// Installed and target counts are within the fixture ceilings. A leg is
// computed from current locks only and must not be saved across an event.
fn supply_leg(
    current: [u64; 2],
    target: [u64; 2],
    locked: [u64; 2],
    band: RangeInclusive<u64>,
) -> Decision {
    let total = target.iter().sum();
    for required in [current.iter().sum(), total] {
        if !band.contains(&required) {
            return Decision::OutsideBand(required);
        }
    }
    let release = std::array::from_fn(|i| locked[i].saturating_sub(target[i]));
    if release != [0, 0] {
        return Decision::Pinned(release);
    }
    if current == target {
        return Decision::Restored;
    }
    let turn = match target[1].cmp(&current[1]) {
        std::cmp::Ordering::Greater => CEILING + target[1],
        std::cmp::Ordering::Less => locked[0] + target[1],
        std::cmp::Ordering::Equal => total,
    };
    if band.contains(&turn) {
        Decision::Supply(turn)
    } else {
        Decision::OutsideBand(turn)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Arm {
    Borrow,
    CapThree,
    Drain,
    Transfer,
}

impl Arm {
    fn choose(self, desk: &Desk, target: [u64; 2]) -> Decision {
        let have = desk.saved.installed;
        if have == target {
            return Decision::Restored;
        }
        let high = if self == Self::CapThree {
            3
        } else {
            2 * CEILING
        };
        let release = std::array::from_fn(|i| desk.busy[i].saturating_sub(target[i]));
        match self {
            Self::Transfer if release == [0, 0] => Decision::Transfer,
            Self::Drain if desk.busy != [0, 0] => Decision::Drain,
            _ => supply_leg(have, target, desk.busy, 0..=high),
        }
    }
}

fn install_transfer(desk: &mut Desk, target: [u64; 2], note: &mut impl FnMut(Note)) {
    let mut next = desk.saved.installed;
    let fixed = std::array::from_fn::<_, 2, _>(|i| Owner {
        min: target[i],
        max: target[i],
        locked: desk.busy[i],
        assigned: next[i],
    });
    let total = next.iter().sum();
    let moved = repair(&fixed, total, 1, Some(&mut next))
        .expect("one authorized transfer at the same total in this fixture");
    desk.set_installed(next, moved, note);
}

pub(super) fn run() {
    replay::run();
}
