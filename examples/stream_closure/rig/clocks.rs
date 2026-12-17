//! One paid complete pose per four physical ticks. Scheduling never sees the generator.
use super::{AXES, Marks, Math, dot, int, perpendicular, point, sub, world};

const FRAME: usize = 4;
const END: usize = 256;
const SWITCH: usize = END / 2;
const MAX_PERIOD: usize = 8;
// A bounded family: silence, then one pulse at one residue of each period.
const COUNT: usize = MAX_PERIOD * (MAX_PERIOD + 1) / 2;
const ALL: u64 = (1 << COUNT) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pulse(usize, usize);
impl Pulse {
    fn at(self, t: usize) -> bool {
        self.0 != 0 && t % self.0 == self.1
    }
}
fn laws() -> [Pulse; COUNT] {
    let mut result = [Pulse(0, 0); COUNT];
    let mut i = 1;
    for period in 2..=MAX_PERIOD {
        for phase in 0..period {
            result[i] = Pulse(period, phase);
            i += 1;
        }
    }
    result
}

#[derive(Clone, Copy)]
struct Bank {
    viable: u64,
    last: bool,
    resets: usize,
    pending: bool,
}
impl Bank {
    fn new() -> Self {
        Self {
            viable: ALL,
            last: false,
            resets: 0,
            pending: false,
        }
    }
    fn receive(&mut self, yes: u64, value: bool) {
        let compatible = if value { yes } else { ALL ^ yes };
        // A post-reset singleton cannot confirm itself on the narrowing read.
        // Check a later predicted pulse (or quiet for the silence candidate).
        if self.pending
            && self.viable.is_power_of_two()
            && self.viable & compatible != 0
            && (value || self.viable == 1)
        {
            self.pending = false;
        }
        self.viable &= compatible;
        if self.viable == 0 {
            self.resets += 1;
            self.viable = compatible;
            self.pending = true;
        }
        self.last = value;
    }
    fn prediction(self, yes: u64) -> Option<bool> {
        let pulse = self.viable & yes;
        if pulse == 0 {
            Some(false)
        } else if pulse == self.viable {
            Some(true)
        } else {
            None
        }
    }
    fn identified(self, family: &[Pulse; COUNT]) -> Option<Pulse> {
        (self.viable.count_ones() == 1).then(|| family[self.viable.trailing_zeros() as usize])
    }
    fn withheld(self, confirm: bool) -> bool {
        confirm && self.pending && self.viable.is_power_of_two()
    }
    fn priority(self, yes: u64) -> u32 {
        let positives = (self.viable & yes).count_ones();
        // Prefer a read that can reject a rival. After identification, verify the rare pulse.
        2 * positives.min(self.viable.count_ones() - positives) + u32::from(positives > 0)
    }
}

#[derive(Clone, Copy, Debug)]
enum Arm {
    One,
    Two,
    Preset,
}

fn schedule(arm: Arm, banks: [Bank; 2], masks: &[u64; FRAME], frame: usize) -> usize {
    // Fixed calendars: alternating ownership, each granted one slot every eight ticks.
    if matches!(arm, Arm::Preset) {
        return if frame.is_multiple_of(2) { 0 } else { 3 };
    }
    // The single clock is driven by the less resolved channel; rotate ties.
    let counts = banks.map(|b| b.viable.count_ones());
    let driver = if counts[0] == counts[1] {
        frame % 2
    } else {
        usize::from(counts[1] > counts[0])
    };
    // Rotate equal priorities rather than repeatedly purchasing the same residue.
    (0..FRAME)
        .map(|i| (i + frame) % FRAME)
        .max_by_key(|&i| match arm {
            Arm::One => banks[driver].priority(masks[i]),
            Arm::Two => banks.iter().map(|b| b.priority(masks[i])).sum(),
            Arm::Preset => unreachable!(),
        })
        .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Scene {
    Common,
    Independent,
    Change,
    Return,
    Intermittent,
}
impl Scene {
    fn pose(self, t: usize) -> Math<Marks> {
        let root = Pulse(5, 1).at(t);
        let child = match self {
            Self::Common => root,
            Self::Independent => Pulse(3, 2).at(t),
            Self::Change | Self::Return if t < SWITCH => Pulse(3, 2).at(t),
            Self::Return if t >= 3 * END / 4 => Pulse(3, 2).at(t),
            Self::Change | Self::Return => Pulse(7, 4).at(t),
            Self::Intermittent => Pulse(3, 2).at(t) && (t / 13).is_multiple_of(2),
        };
        pose([root, child])
    }
}
fn pose(bits: [bool; 2]) -> Math<Marks> {
    world(
        point([0, 0]),
        AXES[usize::from(bits[0])],
        point([2, i128::from(bits[1])]),
    )
}
fn measured([r, h, p]: Marks) -> Math<[bool; 2]> {
    let axis = sub(h, r)?;
    Ok([
        axis == AXES[1],
        dot(sub(p, h)?, perpendicular(axis)?)? == int(1),
    ])
}

struct Stats {
    reads: usize,
    exact: usize,
    wrong: usize,
    loss: i128,
    fallback_loss: i128,
    first_recovery: Option<usize>,
    priority_checks: usize,
    masks_evaluated: usize,
    last: [Option<Pulse>; 2],
    resets: [usize; 2],
}
#[derive(Debug, PartialEq, Eq)]
struct Issue {
    tick: usize,
    paid: bool,
    forecast: [Option<bool>; 2],
    laws: [Option<Pulse>; 2],
}

fn replay<const CONFIRM: bool>(
    arm: Arm,
    source: impl Fn(usize) -> Math<Marks>,
    mut issued: impl FnMut(&Issue),
) -> Math<Stats> {
    let family = laws();
    let mut banks = [Bank::new(); 2];
    let mut stats = Stats {
        reads: 0,
        exact: 0,
        wrong: 0,
        loss: 0,
        fallback_loss: 0,
        first_recovery: None,
        priority_checks: 0,
        masks_evaluated: 0,
        last: [None; 2],
        resets: [0; 2],
    };
    for frame in 0..END / FRAME {
        let start = frame * FRAME;
        let masks: [_; FRAME] = std::array::from_fn(|i| {
            family
                .iter()
                .enumerate()
                .fold(0, |m, (j, law)| m | (u64::from(law.at(start + i)) << j))
        });
        stats.masks_evaluated += FRAME * COUNT;
        let slot = schedule(arm, banks, &masks, frame);
        stats.priority_checks += FRAME
            * match arm {
                Arm::One => 1,
                Arm::Two => 2,
                Arm::Preset => 0,
            };
        for (i, &mask) in masks.iter().enumerate() {
            let t = start + i;
            let forecast = banks.map(|b| {
                if b.withheld(CONFIRM) {
                    None
                } else {
                    b.prediction(mask)
                }
            });
            let current = banks.map(|b| {
                if b.withheld(CONFIRM) {
                    None
                } else {
                    b.identified(&family)
                }
            });
            let paid = i == slot;
            issued(&Issue {
                tick: t,
                paid,
                forecast,
                laws: current,
            });
            let filled = pose(std::array::from_fn(|k| {
                forecast[k].unwrap_or(banks[k].last)
            }))?;
            let actual = source(t)?; // evaluator sees every pose; banks receive only the purchased one
            if forecast.iter().all(Option::is_some) {
                if filled == actual {
                    stats.exact += 1;
                } else {
                    stats.wrong += 1;
                }
            }
            let error = filled
                .into_iter()
                .flatten()
                .zip(actual.into_iter().flatten())
                .map(|(a, b)| (a.parts().0 - b.parts().0).abs())
                .sum::<i128>();
            stats.loss += error;
            if forecast.contains(&None) {
                stats.fallback_loss += error;
            }
            if t >= SWITCH && current == [Some(Pulse(5, 1)), Some(Pulse(7, 4))] {
                stats.first_recovery.get_or_insert(t - SWITCH);
            }
            if paid {
                let values = measured(actual)?;
                for (bank, v) in banks.iter_mut().zip(values) {
                    bank.receive(mask, v);
                }
                stats.reads += 1;
            }
        }
    }
    stats.last = banks.map(|b| b.identified(&family));
    stats.resets = banks.map(|b| b.resets);
    Ok(stats)
}

// Admission changes neither the viable sets nor the read priority. Run the
// same two-channel scheduler twice; only permission to issue a singleton differs.
fn after_reset<const CONFIRM: bool>(scene: Scene) -> Math<()> {
    let mut return_delay = None;
    let ret = 3 * END / 4;
    let s = replay::<CONFIRM>(
        Arm::Two,
        |t| scene.pose(t),
        |i| {
            if matches!(scene, Scene::Return)
                && i.tick >= ret
                && i.laws == [Some(Pulse(5, 1)), Some(Pulse(3, 2))]
            {
                return_delay.get_or_insert(i.tick - ret);
            }
        },
    )?;
    let changed = (!matches!(scene, Scene::Intermittent))
        .then_some(s.first_recovery)
        .flatten();
    println!(
        "Readmission {scene:?} {}: coverage={}/{END} wrong-issued={} world-L1={} (fallback ticks contribute {}) paid={} contradictions={:?} delays change/return={changed:?}/{return_delay:?}",
        if CONFIRM { "confirm" } else { "immediate" },
        s.exact + s.wrong,
        s.wrong,
        s.loss,
        s.fallback_loss,
        s.reads,
        s.resets
    );
    Ok(())
}

pub(in super::super) fn run() -> Math<()> {
    for scene in [
        Scene::Common,
        Scene::Independent,
        Scene::Change,
        Scene::Intermittent,
    ] {
        for arm in [Arm::One, Arm::Two, Arm::Preset] {
            let mut prior = [None; 2];
            let s = replay::<false>(
                arm,
                |t| scene.pose(t),
                |issue| {
                    if matches!(scene, Scene::Change) && issue.laws != prior {
                        println!(
                            "{arm:?} issue {}: parent/child period and phase {:?}",
                            issue.tick, issue.laws
                        );
                        prior = issue.laws;
                    }
                    if matches!(scene, Scene::Change)
                        && issue.paid
                        && (SWITCH - 8..SWITCH + 16).contains(&issue.tick)
                    {
                        println!("{arm:?} scheduled pose at tick {}", issue.tick);
                    }
                },
            )?;
            println!(
                "{scene:?} {arm:?}: {}/{} complete forecasts ({} wrong), filled world L1={}, paid poses={}, priority checks={}, pulse evaluations={}, final period/phase={:?}, contradictions={:?}",
                s.exact + s.wrong,
                END,
                s.wrong,
                s.loss,
                s.reads,
                s.priority_checks,
                s.masks_evaluated,
                s.last,
                s.resets
            );
            if matches!(scene, Scene::Change) {
                println!(
                    "  ticks until both new rhythms identified on issue: {:?}",
                    s.first_recovery
                );
            }
        }
    }
    let (a, b) = (Pulse(4, 0), Pulse(2, 0));
    println!(
        "Alias: periods 4 and 2 at phase zero agree on every fourth tick; at purchased tick 2 they predict {} and {}. Identification is relative to the declared pulse family.",
        a.at(2),
        b.at(2)
    );
    for scene in [Scene::Change, Scene::Return, Scene::Intermittent] {
        after_reset::<false>(scene)?;
        after_reset::<true>(scene)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn confirmation_does_not_buy_extra_or_different_poses() -> Math<()> {
        for scene in [Scene::Change, Scene::Return, Scene::Intermittent] {
            let mut paid = Vec::new();
            let mut confirmed = Vec::new();
            let a = replay::<false>(Arm::Two, |t| scene.pose(t), |i| paid.push(i.paid))?;
            let b = replay::<true>(Arm::Two, |t| scene.pose(t), |i| confirmed.push(i.paid))?;
            assert_eq!(paid, confirmed);
            assert_eq!(a.resets, b.resets);
            assert!(a.exact + a.wrong > b.exact + b.wrong);
        }
        Ok(())
    }

    #[test]
    fn the_narrowing_read_cannot_confirm_its_own_reacquisition() {
        let mut b = Bank::new();
        b.receive(2, true); // One candidate; startup does not need readmission.
        assert!(!b.withheld(true));
        b.receive(4, true); // Contradiction, immediately leaves one different candidate.
        assert!(b.withheld(true));
        b.receive(2, false); // Expected quiet is not a test of the proposed pulse.
        assert!(b.withheld(true));
        b.receive(4, true);
        assert!(!b.withheld(true));
    }
    #[test]
    fn unpublished_pose_cannot_change_a_decision() -> Math<()> {
        for arm in [Arm::One, Arm::Two, Arm::Preset] {
            let mut baseline = Vec::new();
            let s = replay::<false>(
                arm,
                |t| Scene::Change.pose(t),
                |i| baseline.push((i.paid, i.forecast, i.laws)),
            )?;
            assert_eq!(s.reads, END / FRAME);
            assert!(
                baseline
                    .chunks_exact(FRAME)
                    .all(|f| f.iter().filter(|x| x.0).count() == 1)
            );
            let mut perturbed = Vec::new();
            replay::<false>(
                arm,
                |t| {
                    if baseline[t].0 {
                        Scene::Change.pose(t)
                    } else {
                        pose([true, true])
                    }
                },
                |i| perturbed.push((i.paid, i.forecast, i.laws)),
            )?;
            assert_eq!(baseline, perturbed);
        }
        Ok(())
    }
    #[test]
    fn off_phase_purchase_separates_previously_equal_forecasts() {
        let family = laws();
        let mask = |t| {
            family
                .iter()
                .enumerate()
                .fold(0, |m, (j, p)| m | (u64::from(p.at(t)) << j))
        };
        let mut b = Bank::new();
        for t in (0..24).step_by(4) {
            b.receive(mask(t), true);
        }
        assert_eq!(b.identified(&family), None);
        assert_eq!(b.prediction(mask(26)), None);
        b.receive(mask(26), false);
        assert_eq!(b.identified(&family), Some(Pulse(4, 0)));
    }
}
