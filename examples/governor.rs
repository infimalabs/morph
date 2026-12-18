//! An unattended capacity governor. All controllers see the same noisy, delayed output ratio.
#[path = "stations/grid.rs"]
mod grid;
#[path = "governor/polarity.rs"]
mod polarity;
#[path = "governor/relay_decision.rs"]
mod relay_decision;
use morph::{LogScale, split::Weights};

const BASE: f64 = 64.0;
const CAP: u64 = 128;
const MIN: f64 = 16.0;
const TICKS: usize = 240;
const CHANGE: usize = 40;
const GOAL: f64 = 64.0;
const DEAD: f64 = 0.03;
const NOTCH: f64 = std::f64::consts::LN_2 / 16.0;

type Cells = [u64; 3];

fn partition(level: f64) -> (u64, Cells) {
    let total = (level.round_ties_even() as u64).clamp(MIN as u64, CAP);
    let relative = LogScale::from_factor(level / BASE).unwrap();
    let squared = relative.compose(relative).unwrap();
    let weights = [
        squared.apply(2.0).unwrap(),
        1.0,
        squared.inverse().factor().unwrap(),
    ];
    let mut last = 0;
    let mut ends = Weights::of(&weights).unwrap().ends(total);
    let cells = std::array::from_fn(|_| {
        let end = ends.next().unwrap();
        let units = end - last;
        last = end;
        units
    });
    assert_eq!(cells.iter().sum::<u64>() + (CAP - total), CAP);
    (total, cells)
}

// Separate actuator: all pairs 0 <= off < on <= 14. Even saturation
// fits the pool: 16 base slots + 105 switched slots.
const TOP: u32 = 14;

fn relays(checkpoint: u16, dial: u32) -> (u16, u64) {
    // Bit k-1 stands for an enabled row of length k. A row of length
    // one is always the first removed or the first added, so omit it.
    let mut rows = checkpoint << 1;
    while rows.count_ones() > dial {
        rows &= rows - 1;
    }
    while rows.count_ones() < dial {
        rows |= rows + 1;
    }
    let next = rows >> 1;
    let mut active = MIN as u64;
    while rows != 0 {
        active += u64::from(rows.trailing_zeros() + 1);
        rows &= rows - 1;
    }
    (next, active)
}

// Only the aggregate comes back from each real command. Refuse before
// probing if the floor rules out guaranteed restoration.
fn read_back(
    top: u32,
    dial: u32,
    active: u64,
    floor: u32,
    mut issue: impl FnMut(u32) -> u64,
) -> Option<u16> {
    let mut sum = (active - MIN as u64) as u32;
    let smallest = dial * (dial + 1) / 2;
    let largest = smallest + dial * (top - dial);
    let depth = if top - dial < 2 || sum < smallest + 2 {
        0
    } else {
        (dial - 1).min((largest - sum) / 2)
    };
    let mut kept = dial - depth;
    if kept < floor {
        return None;
    }

    // Each downward step reveals the shortest surviving row.
    let mut rows = 0u16;
    let mut low = 0;
    for d in (kept..dial).rev() {
        let left = (issue(d) - MIN as u64) as u32;
        low = sum - left;
        rows |= 1 << (low - 1);
        sum = left;
    }
    // Only one completion remains. Take the largest length leaving
    // room for the others above low.
    let mut high = top;
    for size in (1..=kept).rev() {
        let reserve = (size - 1) * low + size * (size - 1) / 2;
        let length = high.min(sum - reserve);
        high = length - 1;
        rows |= 1 << high;
        sum -= length;
    }

    // Fill through each run's high end, then release everything below
    // that run before starting the next.
    let mut filling = false;
    for length in (1..=low).rev() {
        let wanted = rows & (1 << (length - 1)) != 0;
        if filling != wanted {
            issue(if wanted { kept + length } else { kept });
            filling = wanted;
        }
        kept += u32::from(wanted);
    }
    Some(rows >> 1)
}

fn relay_tape(mut args: impl ExactSizeIterator<Item = String>) -> Result<(), &'static str> {
    let mut checkpoint = args
        .next()
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&x| x < 1 << (TOP - 1))
        .ok_or("expected a relay checkpoint (0..8191; start at 0)")?;
    if args.len() == 0 {
        return Err("expected at least one dial command");
    }
    let mut last = None;
    for command in args {
        if let Some(value) = command.strip_prefix("recover:") {
            let (dial, active) = last.ok_or("need a dial reading before recovery")?;
            let floor = value.parse().map_err(|_| "expected a dial floor")?;
            let recovered = read_back(TOP, dial, active, floor, |d| {
                let (next, slots) = relays(checkpoint, d);
                checkpoint = next;
                let (_, cells) = partition(slots as f64);
                println!("probe={d} active={slots} branch slots={cells:?}");
                slots
            })
            .ok_or("cannot guarantee recovery at this floor")?;
            assert_eq!(recovered, checkpoint);
            println!("restored checkpoint={recovered}");
            continue;
        }
        let dial = command
            .parse()
            .ok()
            .filter(|&x| x <= TOP)
            .ok_or("expected a dial from 0 to 14")?;
        let (next, active) = relays(checkpoint, dial);
        let (_, cells) = partition(active as f64);
        println!("dial={dial} active={active} branch slots={cells:?} checkpoint={next}");
        checkpoint = next;
        last = Some((dial, active));
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Governor {
    k: i32,
    direction: i32,
    notch: f64,
}

impl Governor {
    fn tick(&mut self, e: f64) {
        let sign = if e > 0.0 { 1 } else { -1 };
        let threshold = if self.direction != 0 && sign != self.direction {
            2.0 * DEAD
        } else {
            DEAD
        };
        if e.abs() > threshold {
            let level = self.level();
            if self.notch == 0.0 || (sign > 0 && level >= CAP as f64) || (sign < 0 && level <= MIN)
            {
                return;
            }
            self.k += sign;
            self.direction = sign;
        }
    }

    fn level(self) -> f64 {
        LogScale::from_ln(f64::from(self.k) * self.notch)
            .unwrap()
            .apply(BASE)
            .unwrap()
            .clamp(MIN, CAP as f64)
    }
}

enum Policy {
    Notched(Governor),
    Aimd(f64),
    Proportional(f64),
}
impl Policy {
    fn level(&self) -> f64 {
        match self {
            Self::Notched(g) => g.level(),
            Self::Aimd(n) | Self::Proportional(n) => *n,
        }
    }
    fn tick(&mut self, e: f64) {
        let old = self.level();
        let desired = match self {
            Self::Notched(g) => {
                g.tick(e);
                return;
            }
            Self::Aimd(_) if e > DEAD => old + 2.0,
            Self::Aimd(_) if e < -DEAD => old * 0.9,
            Self::Aimd(_) => old,
            Self::Proportional(_) => old * (0.35 * e).exp(),
        };
        // Same physical authority: 1 notch of slew, and [16,128] active slots.
        let next = desired
            .clamp(old * (-NOTCH).exp(), old * NOTCH.exp())
            .clamp(MIN, CAP as f64);
        match self {
            Self::Aimd(n) | Self::Proportional(n) => *n = next,
            Self::Notched(_) => unreachable!(),
        }
    }
}

fn noise(t: usize) -> f64 {
    // Same exogenous, reproducible periodic sensor disturbance in all runs.
    0.025 * (0.71 * t as f64).sin() + 0.012 * (1.77 * t as f64).sin()
}

fn run(
    label: Option<&str>,
    mut policy: Policy,
    delay: usize,
    pushing: bool,
    wait_for_effect: bool,
) -> Option<usize> {
    let mut sensor = [0.0; TICKS];
    let mut service = [0.0; TICKS];
    let mut final_cells = [0; 3];
    let mut peak_active = 0;
    let mut next_action = 0;
    for t in 0..TICKS {
        let (active, cells) = partition(policy.level());
        peak_active = peak_active.max(active);
        final_cells = cells;
        let n = active as f64;
        service[t] = if t < CHANGE {
            n
        } else if pushing {
            0.75 * BASE * BASE / n
        } else {
            0.60 * n
        };
        sensor[t] = (GOAL / service[t]).ln() + noise(t);
        if t >= next_action {
            let before = match &policy {
                Policy::Notched(g) => g.k,
                _ => 0,
            };
            policy.tick(sensor[t.saturating_sub(delay)]);
            if wait_for_effect && matches!(&policy, Policy::Notched(g) if g.k != before) {
                // Command t first affects plant t+1, observed at t+1+delay.
                next_action = t + 1 + delay;
            }
        }
    }
    let after = &service[CHANGE..];
    let settled = match after.iter().rposition(|s| (s - GOAL).abs() > 0.05 * GOAL) {
        None => Some(0),
        Some(last) if after.len() - (last + 1) >= 20 => Some(last + 1),
        _ => None,
    };
    let high = after.iter().copied().fold(GOAL, f64::max);
    let tail = &service[TICKS - 40..];
    let oscillation = tail.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        - tail.iter().copied().fold(f64::INFINITY, f64::min);
    if let Some(label) = label {
        println!(
            "{label:<13} settling={settled:?}  overshoot={:5.1}%  tail swing={oscillation:5.1}  last service={:5.1}  branch slots={final_cells:?}  peak active={peak_active}",
            100.0 * (high / GOAL - 1.0),
            service[TICKS - 1]
        );
    }
    settled
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--relays") => return relay_tape(args),
        Some("--polarity") => return polarity::demo(args),
        Some("--relay-decision") if args.len() == 0 => {
            relay_decision::run();
            return Ok(());
        }
        Some("--relay-decision") => return Err("usage: governor --relay-decision"),
        _ => {}
    }
    let native = Governor {
        k: 0,
        direction: 0,
        notch: NOTCH,
    };
    if grid::run(
        "throttle settling ticks (positive plant, observe effect)",
        |x, _| {
            let g = Governor {
                notch: -x.ln() / 16.0,
                ..native
            };
            run(None, Policy::Notched(g), 2, false, true)
                .map_or_else(|| "never".into(), |t| t.to_string())
        },
    ) {
        return Ok(());
    }
    // Exact address reversal on the finite dial; no promise to undo plant effects.
    for k in -32..16 {
        let mut g = Governor { k, ..native };
        let before = partition(g.level());
        g.tick(1.0);
        g.tick(-1.0);
        assert_eq!(g.k, k);
        assert_eq!(before, partition(g.level()));
    }
    println!(
        "48 adjacent notch round trips. Global cap {CAP}; at 64 active {:?}; at 128 active {:?}.",
        partition(BASE).1,
        partition(CAP as f64).1
    );
    for (scenario, delay, pushing) in [
        ("positive response", 2, false),
        ("long delay", 18, false),
        ("response reverses", 2, true),
    ] {
        println!(
            "\n{scenario}; sensing delay {delay}, goal {GOAL:.0}, common noise, same slew limit"
        );
        for (name, p, paced) in [
            ("governor", Policy::Notched(native), false),
            ("observe effect", Policy::Notched(native), true),
            ("AIMD", Policy::Aimd(BASE), false),
            ("proportional", Policy::Proportional(BASE), false),
        ] {
            run(Some(name), p, delay, pushing, paced);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn every_relay_restart_matches_literal_thresholds() {
        // Explore the joint transition graph from saturation. The reference
        // bank stores a separate switch per threshold pair, never row lengths.
        const N: usize = 8;
        let apply = |mut live: u64, dial: usize| {
            let mut bit = 1;
            for on in 1..=N {
                for off in 0..on {
                    if dial >= on {
                        live |= bit;
                    } else if dial <= off {
                        live &= !bit;
                    }
                    bit <<= 1;
                }
            }
            live
        };
        let mut openings = BTreeMap::<_, Vec<_>>::new();
        let mut pending = vec![(0u64, 0u16)];
        let mut seen = BTreeSet::new();
        let mut menus = BTreeSet::new();
        while let Some((bank, saved)) = pending.pop() {
            if !seen.insert((bank, saved)) {
                continue;
            }
            let menu: [_; N + 1] = std::array::from_fn(|dial| {
                let live = apply(bank, dial);
                let (next, active) = relays(saved, dial as u32);
                assert_eq!(active, MIN as u64 + u64::from(live.count_ones()));
                pending.push((live, next));
                active
            });
            assert!(menu.is_sorted_by(|a, b| a < b));
            menus.insert(menu);
            let active = MIN as u64 + u64::from(bank.count_ones());
            let dial = menu.iter().position(|&x| x == active).unwrap();
            openings
                .entry((dial, active))
                .or_default()
                .push((bank, saved, menu));
        }
        assert_eq!(seen.len(), 1 << N);
        assert_eq!(menus.len(), 1 << (N - 1));

        // Independently find the shortest distinguishing downward tape.
        // A tied pair one notch higher witnesses the obstruction.
        for ((dial, active), cases) in openings {
            let floor = (0..=dial)
                .rev()
                .find(|&f| {
                    let mut tapes = BTreeSet::new();
                    cases
                        .iter()
                        .all(|(_, _, menu)| tapes.insert(&menu[f..=dial]))
                })
                .unwrap() as u32;
            let dial = dial as u32;
            if floor < dial {
                let refused = read_back(N as u32, dial, active, floor + 1, |_| panic!());
                assert_eq!(refused, None);
            }
            for (bank, saved, _) in cases {
                let mut live = bank;
                let restored = read_back(N as u32, dial, active, floor, |d| {
                    assert!((floor..=N as u32).contains(&d));
                    live = apply(live, d as usize);
                    MIN as u64 + u64::from(live.count_ones())
                });
                assert_eq!(restored, Some(saved));
                assert_eq!(live, bank);
            }
        }
    }

    #[test]
    fn a_nested_return_restores_the_next_grant_not_just_the_total() {
        let run = |commands: &[u32]| {
            commands
                .iter()
                .fold((0, MIN as u64), |(saved, _), &dial| relays(saved, dial))
        };
        let (a, slots) = run(&[5, 1, 3, 2]);
        let (b, other) = run(&[4, 3, 2]);
        assert_eq!((slots, other), (23, 23));
        assert_eq!(relays(a, 1).1, 21);
        assert_eq!(relays(b, 1).1, 20);
        assert_eq!(run(&[14, 3, 10, 5, 7, 5, 10, 3]), run(&[14, 3]));
        assert_eq!(run(&[14, 3, 10, 5, 7, 5, 10, 3, 0]), run(&[]));
    }
}
