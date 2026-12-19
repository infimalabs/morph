//! One stationary parcel, at most one false reply across both shifts.
use std::collections::HashMap;

#[path = "carousel_frame.rs"]
mod frame;
#[path = "carousel_handoff.rs"]
mod handoff;
#[path = "carousel_menu.rs"]
mod menu;
#[cfg(test)]
#[path = "residual_interval_tests.rs"]
mod residual_interval_tests;
#[cfg(test)]
#[path = "carousel_tests.rs"]
mod tests;
#[path = "carousel_two.rs"]
mod two_scan;

pub(super) type Support = (u128, u128); // Live ranks, then those still clean.

pub(super) fn update((live, clean): Support, matching: u128) -> Support {
    ((live & matching) | clean, clean & matching)
}

pub(super) fn arc_mask(n: u32, first: u32, len: u32) -> u128 {
    assert!(first < n && (1..n).contains(&len));
    let mask = (u128::MAX >> (128 - len)) << first;
    let wrap = (first + len).saturating_sub(n);
    mask | ((1 << wrap) - 1)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Motion {
    Jump,
    Slide,
    Home,
}

struct Desk<'a> {
    epoch: u8,
    chutes: &'a [u8],
    motion: Motion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct State {
    support: Support,
    gap: u8,
    left: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Command {
    Inconsistent,
    Hold,
    Route(char),
    Read(u8),
}

impl Desk<'_> {
    fn n(&self) -> u8 {
        self.chutes.len() as u8
    }

    fn all(&self) -> u128 {
        (1 << self.n()) - 1
    }

    fn legal(&self, from: u8, to: u8) -> bool {
        let step = from.abs_diff(to);
        to < self.n() && (self.motion == Motion::Jump || step <= 1 || step == self.n() - 1)
    }

    fn answer(&self, support: Support, gap: u8, yes: bool) -> Support {
        let n = u32::from(self.n());
        let arc = arc_mask(n, gap.into(), n / 2);
        update(support, if yes { arc } else { !arc })
    }

    fn step(&self, state: State, gap: u8, yes: bool) -> State {
        State {
            support: self.answer(state.support, gap, yes),
            gap,
            left: state.left - 1,
        }
    }

    fn settled(&self, state: State) -> Option<char> {
        if self.motion == Motion::Home && state.gap != 0 {
            return None;
        }
        let live = state.support.0;
        let chute = self.chutes[live.trailing_zeros() as usize];
        self.chutes
            .iter()
            .enumerate()
            .all(|(i, &c)| live & (1 << i) == 0 || c == chute)
            .then_some(chute as char)
    }

    // Shortest worst-case finish, then smallest gap. Impossible replies
    // add no obligation. A reachable hold makes this first read unsafe.
    fn solve(&self, state: State, memo: &mut HashMap<State, (u8, Command)>) -> (u8, Command) {
        if state.support.0 == 0 {
            return (0, Command::Inconsistent);
        }
        if let Some(label) = self.settled(state) {
            return (0, Command::Route(label));
        }
        if let Some(&plan) = memo.get(&state) {
            return plan;
        }
        let mut best = (u8::MAX, Command::Hold);
        if state.left > 0 {
            for gap in (0..self.n()).filter(|&g| self.legal(state.gap, g)) {
                let mut cost = 0;
                for yes in [false, true] {
                    let (ticks, _) = self.solve(self.step(state, gap, yes), memo);
                    cost = cost.max(ticks.saturating_add(1));
                    if cost >= best.0 {
                        break;
                    }
                }
                if cost < best.0 {
                    best = (cost, Command::Read(gap));
                }
            }
        }
        memo.insert(state, best);
        best
    }
}

pub(super) fn cli(args: &[String]) -> Result<(), &'static str> {
    if let [mode, rest @ ..] = args {
        match mode.as_str() {
            "menu" => return menu::run(rest),
            "late-half" => return handoff::cli(rest),
            "two-scan" => return two_scan::cli(rest),
            _ => {}
        }
    }
    let [epoch, map, motion, ticks, observations @ ..] = args else {
        return Err("expected EPOCH CHUTES jump|slide|home TICKS GAP+|- ...");
    };
    if !(2..=8).contains(&map.len())
        || map.len() % 2 != 0
        || !map.bytes().all(|c| c.is_ascii_alphanumeric())
    {
        return Err("use 2, 4, 6 or 8 alphanumeric chute labels");
    }
    let desk = Desk {
        epoch: epoch.parse().map_err(|_| "expected a byte epoch")?,
        chutes: map.as_bytes(),
        motion: match motion.as_str() {
            "jump" => Motion::Jump,
            "slide" => Motion::Slide,
            "home" => Motion::Home,
            _ => return Err("unknown motion right"),
        },
    };
    let left = ticks.parse().map_err(|_| "expected remaining ticks")?;
    if !(1..=32).contains(&observations.len()) {
        return Err("supply 1 to 32 readings");
    }
    let mut log = Vec::with_capacity(observations.len());
    for entry in observations {
        let &[gap @ b'0'..=b'7', sign @ (b'+' | b'-')] = entry.as_bytes() else {
            return Err("use a gap followed by + or -");
        };
        log.push((gap - b'0', sign == b'+'));
    }
    frame::compare(&desk, left, &log)
}
