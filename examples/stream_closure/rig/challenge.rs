//! A live distal miss buys at most twelve target ticks of whole-tuple fitting.
use super::*;
use crate::rig::flat::Issued as FlatIssue;

type Whole = Flat<4, 8, 9>;

// All policies, including the always-warm control, may pay for one training
// update per tick on average. Reading a second, archived pose spends a second
// credit. One update is bounded by the same suffix window and tuple width.
const UPDATE_GRANT: usize = TICKS as usize;

pub(super) struct Settlement {
    pub(super) t: u64,
    pub(super) distal: Option<Markers>,
    pub(super) fallback: Option<Markers>,
    pub(super) raw: Pose,
    pub(super) full: Option<Markers>,
}

#[derive(Default)]
pub(super) struct Challenge {
    started: Option<u64>,
    pub(super) kept: bool,
    wins: usize,
    ties: usize,
    previous: Option<(u64, Pose)>,
    settled_distal: bool,
    refusals: usize,
}

impl Challenge {
    pub(super) fn words(&self) -> usize {
        8 * usize::from(self.previous.is_some())
    }

    pub(super) fn trying(&self) -> bool {
        self.started.is_some() && !self.kept
    }

    pub(super) fn settle(
        &mut self,
        receipt: Settlement,
        buy_on_refusal: bool,
        flat: &mut Option<Whole>,
        issued: Option<FlatIssue<4>>,
        bill: &mut Bill,
    ) -> Math<()> {
        let Settlement {
            t,
            distal,
            raw,
            full,
            ..
        } = receipt;
        let old = self.previous.take();
        if distal.is_some() && distal == full {
            self.settled_distal = true;
        }
        self.refusals = if buy_on_refusal
            && self.settled_distal
            && self.started.is_none()
            && distal.is_none()
            && full.is_some()
        {
            self.refusals + 1
        } else {
            0
        };
        if let (Some(start), Some(f), Some(i)) = (self.started, flat.as_mut(), issued) {
            if !self.settle_trial(&receipt, start, f, i, bill)? {
                *flat = None;
            }
        } else if let Some(m) = full
            && (distal.is_some_and(|prior| prior != m) || self.refusals >= QUIET)
            && bill.flat_updates < UPDATE_GRANT
        {
            *flat = Some(self.start_trial(t, m, old, bill)?);
        }
        if flat.is_none() && full.is_some() {
            self.previous = Some((t, raw));
        }
        Ok(())
    }

    fn settle_trial(
        &mut self,
        receipt: &Settlement,
        start: u64,
        f: &mut Whole,
        i: FlatIssue<4>,
        bill: &mut Bill,
    ) -> Math<bool> {
        let Settlement {
            t,
            distal,
            fallback,
            full,
            ..
        } = *receipt;
        let hit = full.is_some() && i.primary == full;
        let strict_win = hit && distal.or(fallback) != full;
        self.wins = if strict_win { self.wins + 1 } else { 0 };
        self.ties = if hit && distal == full {
            self.ties + 1
        } else {
            0
        };
        if self.kept && (!hit || self.ties >= QUIET)
            || !self.kept
                && (full.is_none()
                    || (t - start >= TRIAL || bill.flat_updates == UPDATE_GRANT) && self.wins < 2)
        {
            bill.flat_ops += f.fit_work + f.issue_work;
            bill.fits += f.fits;
            bill.drops += 1;
            self.started = None;
            self.kept = false;
            return Ok(false);
        }
        if self.kept || self.wins >= 2 {
            if !self.kept {
                // First selected issue is on the next target, not the settling receipt.
                bill.entry_lags.push(t + 1 - start);
            }
            self.kept = true;
            f.carry(full.unwrap());
        } else {
            f.receive(i, full)?;
            bill.flat_updates += 1;
        }
        Ok(true)
    }

    fn start_trial(
        &mut self,
        t: u64,
        measured: Markers,
        old: Option<(u64, Pose)>,
        bill: &mut Bill,
    ) -> Math<Whole> {
        let mut f = Whole::new();
        if let Some((k, receipt)) =
            old.filter(|(k, _)| *k + 1 == t && bill.flat_updates + 1 < UPDATE_GRANT)
        {
            let [Some(r), Some(h), Some(p), Some(q)] = calibrate(k, receipt)? else {
                unreachable!("only complete poses enter the buffer")
            };
            bill.rereads += 4;
            let i = f.issue()?;
            f.receive(i, Some([r, h, p, q]))?;
            bill.flat_updates += 1;
        }
        let i = f.issue()?;
        f.receive(i, Some(measured))?;
        bill.flat_updates += 1;
        self.refusals = 0;
        self.started = Some(t);
        self.wins = 0;
        self.ties = 0;
        bill.starts += 1;
        Ok(f)
    }
}

#[derive(Debug, Clone, Copy)]
enum Motion {
    Rigid,
    World,
    Gap,
    Return,
    UnchangedGap,
    InnovationGap,
}

impl Motion {
    fn frame(self, t: u64) -> Math<(Markers, bool)> {
        let x = [1, 0, -1, 0][(t % 4) as usize];
        let y = [0, 1, 0, -1][(t % 4) as usize];
        let changes = match self {
            Self::World | Self::Gap => t >= 24,
            Self::Return => (24..64).contains(&t),
            Self::Rigid | Self::UnchangedGap | Self::InnovationGap => false,
        };
        let r = point([x, y]);
        let h = add(r, AXES[0])?;
        let p = add(h, point([2, 0]))?;
        // An external signed innovation, not a deterministic function of the
        // measured pose: either sign is legal after any prefix. Fix one tape
        // for paired scoring; neither its bits nor the fixture label are paid.
        let displacement = if matches!(self, Self::InnovationGap) && t >= 24 {
            let bits = [0x2164_7ecb_3b85_29d1_u64, 0xbc25_364f_db1a_b627];
            if (bits[(t / 64) as usize] >> (t % 64)) & 1 == 0 {
                -1
            } else {
                1
            }
        } else if changes {
            x
        } else {
            0
        };
        let q = add(p, point([2 + displacement, 0]))?;
        Ok((
            [r, h, p, q],
            matches!(self, Self::Gap | Self::UnchangedGap | Self::InnovationGap)
                && (24..32).contains(&t),
        ))
    }
}

pub(super) fn run() -> Math<()> {
    println!(
        "Paid whole-tuple challenge: distal miss on a complete pose; one prior raw tuple, 12 target ticks, two consecutive exact wins over distal or persistence. Accepted affine coefficients freeze; first miss, gap or five exact ties retires them. All arms have the same 96 physical receipts/opportunities and 95 scored wrist targets."
    );
    for motion in [Motion::World, Motion::Rigid, Motion::Gap, Motion::Return] {
        for arm in [Arm::Deep, Arm::Warm, Arm::Challenge] {
            let b = simulate(arm, (0..TICKS).map(|t| motion.frame(t)), |_, _, _, _| {})?;
            println!(
                "{motion:?} {arm:?}: wrist exact/wrong/refused={}/{}/{} filled L1={:?}, whole L1={:?}; cold targets/wrist L1={}/{:?}; trials/drops={},{} entry lags={:?}; marks/rereads={}/{} flat ops={} fit probes={} transition/local/world={}/{}/{} peak/word-ticks={}/{}",
                b.wrist.exact,
                b.wrist.wrong,
                b.wrist.abstained,
                b.wrist.filled_error.0,
                b.score.filled_error.0,
                b.startup_ticks,
                b.cold_wrist.filled_error.0,
                b.starts,
                b.drops,
                b.entry_lags,
                b.markers,
                b.rereads,
                b.flat_ops,
                b.fits,
                b.transitions,
                b.locals,
                b.worlds,
                b.peak,
                b.word_ticks
            );
        }
    }
    refusal_replay()?;
    Ok(())
}

fn refusal_replay() -> Math<()> {
    println!(
        "Gap replay: after an established distal fit, five consecutive refusals on complete new tuples may buy the same twelve-tick trial as a miss. Missing or issued resets the count. Same {UPDATE_GRANT} flat training credits, including rereads, per arm. Scorer latency starts at first complete post-gap tuple (tick 32); a four-issue exact wrist run is not a rank certificate."
    );
    for motion in [Motion::Gap, Motion::UnchangedGap, Motion::InnovationGap] {
        let frames = (0..TICKS)
            .map(|t| motion.frame(t))
            .collect::<Math<Vec<_>>>()?;
        for arm in [Arm::Challenge, Arm::RefusalChallenge, Arm::Warm] {
            let mut run = 0;
            let mut delay = None;
            let b = simulate(arm, frames.iter().copied().map(Ok), |t, _, _, issued| {
                if t >= 32 {
                    run = if issued.is_some_and(|m| m[3] == frames[t as usize].0[3]) {
                        run + 1
                    } else {
                        0
                    };
                    if run == 4 && delay.is_none() {
                        delay = Some(t - 32);
                    }
                }
            })?;
            assert!(b.flat_updates <= UPDATE_GRANT);
            println!(
                "Refusal {motion:?} {arm:?}: wrist exact/wrong/refused={}/{}/{} filled L1={:?}; 4-hit delay={delay:?} trials/admitted={}/{}; updates={}/{} flat ops={} probes={} marks/rereads={}/{} peak/word-ticks={}/{}",
                b.wrist.exact,
                b.wrist.wrong,
                b.wrist.abstained,
                b.wrist.filled_error.0,
                b.starts,
                b.entry_lags.len(),
                b.flat_updates,
                UPDATE_GRANT,
                b.flat_ops,
                b.fits,
                b.markers,
                b.rereads,
                b.peak,
                b.word_ticks
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_tuple_breaks_an_accumulating_refusal_run() -> Math<()> {
        let mut first = None;
        simulate(
            Arm::RefusalChallenge,
            (0..TICKS).map(|t| {
                Motion::Gap
                    .frame(t)
                    .map(|(m, missing)| (m, missing || t == 36))
            }),
            |t, live, _, _| {
                if live && first.is_none() {
                    first = Some(t);
                }
            },
        )?;
        // Four complete receipts preceded the second gap. None of those
        // purchases can be carried into the new five-receipt run at 37..41.
        assert_eq!(first, Some(42));
        Ok(())
    }

    #[test]
    fn refusal_trials_require_new_complete_poses_and_can_recover_a_hidden_change() -> Math<()> {
        let mut trace = Vec::new();
        let frames = || (0..TICKS).map(|t| Motion::Gap.frame(t));
        let strict = simulate(Arm::Challenge, frames(), |_, _, _, _| {})?;
        let adaptive = simulate(Arm::RefusalChallenge, frames(), |t, live, _, _| {
            trace.push((t, live))
        })?;
        // Missing ticks 24..31 and four new complete tuples cannot open a fit.
        // The fifth complete refusal can first affect the *next* issue.
        assert!(
            trace
                .iter()
                .filter(|(t, _)| (24..=36).contains(t))
                .all(|(_, live)| !live)
        );
        assert!(!adaptive.entry_lags.is_empty());
        assert!(adaptive.wrist.filled_error.0 < strict.wrist.filled_error.0);
        Ok(())
    }

    #[test]
    fn a_learned_world_fit_relinquishes_the_wrist_on_return() -> Math<()> {
        let frames = || (0..TICKS).map(|t| Motion::Return.frame(t));
        let deep = simulate(Arm::Deep, frames(), |_, _, _, _| {})?;
        let mut selected = Vec::new();
        let paid = simulate(Arm::Challenge, frames(), |_, _, slot, _| {
            selected.push(slot)
        })?;
        assert!(selected[24..64].contains(&0));
        assert!(selected[72..].iter().all(|&s| s == 2));
        assert!(paid.wrist.filled_error.0 < deep.wrist.filled_error.0);
        assert!(paid.cold_wrist.filled_error.0 > crate::exact::int(0));
        Ok(())
    }

    #[test]
    fn a_withheld_wrist_cannot_buy_a_trial() -> Math<()> {
        let mut logs = [Vec::new(), Vec::new()];
        for (fork, log) in logs.iter_mut().enumerate() {
            let frames = (0..TICKS).map(|t| {
                let (mut m, gap) = Motion::Gap.frame(t)?;
                if gap && fork == 1 {
                    m[3] = point([83, -91]);
                }
                Ok((m, gap))
            });
            simulate(Arm::Challenge, frames, |t, live, slot, p| {
                log.push((t, live, slot, p))
            })?;
        }
        assert_eq!(logs[0], logs[1]);
        assert!(
            logs[0]
                .iter()
                .filter(|(t, ..)| (24..32).contains(t))
                .all(|(_, live, _, _)| !live)
        );
        Ok(())
    }
}
