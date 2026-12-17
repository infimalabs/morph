//! A purchase reveals the committed row's label only before the next decision.
use super::{B, Counts, Fit, Sample, Score, bin};
use std::array;

const QUOTA: usize = 16;
const BLOCK: usize = 360;
const LOSS: u64 = 10;
const ARMS: [&str; 5] = ["threshold", "never", "periodic", "uncertain", "paid-error"];

fn prior([no, yes]: Counts) -> i8 {
    (4.0 * (yes as f64 - no as f64) / (yes + no) as f64).round() as i8
}
struct Reader {
    strength: [i8; B],
    last_wrong: [bool; B],
    pending: Option<(usize, bool, bool)>, // bin, committed guess, bought truth
    spent: bool,
}
impl Reader {
    fn new(strength: [i8; B]) -> Self {
        Self {
            strength,
            last_wrong: [false; B],
            pending: None,
            spent: false,
        }
    }
    fn deliver(&mut self) -> (bool, bool) {
        let Some((b, guess, label)) = self.pending.take() else {
            return (false, false);
        };
        self.last_wrong[b] = guess != label;
        let old = self.strength[b];
        self.strength[b] = (old + if label { 2 } else { -2 }).clamp(-4, 4);
        (old != self.strength[b], (old > 0) != (self.strength[b] > 0))
    }
    // Neither the current truth nor future light readings are arguments.
    fn decide(
        &mut self,
        arm: usize,
        t: usize,
        n: usize,
        b: usize,
        threshold: bool,
    ) -> (bool, bool) {
        let slot = t % QUOTA;
        if slot == 0 {
            self.spent = false;
        }
        let guess = if arm == 0 {
            threshold
        } else {
            self.strength[b] > 0
        };
        let due = slot == QUOTA - 1 || t + 1 == n;
        let probe = slot == 0 && (t / QUOTA).is_multiple_of(4);
        let buy = !self.spent
            && match arm {
                0 | 1 => false,
                2 => due,
                3 => due || probe || self.strength[b].abs() <= 2,
                4 => due || probe || self.last_wrong[b],
                _ => unreachable!(),
            };
        self.spent |= buy;
        (guess, buy)
    }
}
#[derive(Default)]
struct Audit {
    score: Score,
    updates: u64,
    flips: u64,
    blocks: Vec<u64>,
}
fn replay(
    rows: &[Sample],
    fit: &Fit,
    strengths: [i8; B],
    scenario: usize,
    arm: usize,
    receipts: bool,
) -> Audit {
    let mut reader = Reader::new(strengths);
    let mut a = Audit {
        blocks: vec![0; rows.len().div_ceil(BLOCK)],
        ..Audit::default()
    };
    for (t, row) in rows.iter().enumerate() {
        let (update, flip) = reader.deliver();
        a.updates += u64::from(update);
        a.flips += u64::from(flip);
        let b = bin(row.sensors[0], &fit.cuts[0]);
        let cut = row.sensors[0] >= fit.light_threshold;
        let (guess, buy) = reader.decide(arm, t, rows.len(), b, cut);
        let shifted = t >= rows.len() / 2;
        let truth = match scenario {
            0 => row.occupied,
            1 => cut,
            2 => cut ^ shifted,
            3 => cut ^ (shifted && (t - rows.len() / 2) % 64 < 4),
            _ => unreachable!(),
        };
        if buy {
            reader.pending = Some((b, guess, truth));
            if receipts {
                println!(
                    "audit scenario={scenario} arm={} row={t} bin={b} guess={guess} paid_label={truth} fee=1 available_at={}",
                    ARMS[arm],
                    t + 1
                );
            }
        }
        a.score.first += 1;
        a.score.second += u64::from(buy);
        a.score.observe(truth, guess);
        a.blocks[t / BLOCK] += 1 + u64::from(buy) + LOSS * u64::from(truth != guess);
    }
    assert_eq!(
        a.score.second,
        if arm >= 2 {
            rows.len().div_ceil(QUOTA) as u64
        } else {
            0
        }
    );
    assert_eq!(
        bill(&a),
        a.score.first + a.score.second + LOSS * (a.score.fp + a.score.fn_)
    );
    a
}
fn bill(a: &Audit) -> u64 {
    a.blocks.iter().sum()
}
#[path = "../replay/paired_bill.rs"]
mod paired_bill;
pub(super) fn run(rows: &[Sample], fit: &Fit, receipts: bool) {
    let strengths = fit.joint.map(|row| {
        let c = row
            .into_iter()
            .fold([0, 0], |[a, b], [n, y]| [a + n, b + y]);
        prior(if c == [0, 0] { fit.global } else { c })
    });
    for (s, name) in [
        "forward",
        "unchanged threshold",
        "sustained inversion",
        "short inversions",
    ]
    .iter()
    .enumerate()
    {
        let arms: [Audit; 5] = array::from_fn(|arm| replay(rows, fit, strengths, s, arm, receipts));
        let best = (0..3).min_by_key(|&i| bill(&arms[i])).unwrap();
        println!(
            "{name}: n={} blocks={} best ordinary={} (hindsight comparison only)",
            rows.len(),
            arms[0].blocks.len(),
            ARMS[best]
        );
        println!(
            "arm FP FN audits updates flips bill edge-errors/changes lag-sum/found/max missed excess% +/-2SE(pp)"
        );
        for (arm, a) in arms.iter().enumerate() {
            let z = &a.score;
            let (gap, half) = paired_bill::relative(
                a.blocks
                    .iter()
                    .copied()
                    .zip(arms[best].blocks.iter().copied()),
            );
            println!(
                "{} {} {} {} {} {} {} {}/{} {}/{}/{} {} {gap:+.3} +/-{half:.3}",
                ARMS[arm],
                z.fp,
                z.fn_,
                z.second,
                a.updates,
                a.flips,
                bill(a),
                z.edge_errors,
                z.changes,
                z.lag,
                z.detected,
                z.max_lag,
                z.changes - z.detected
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn decisions(labels: &[bool], n: usize) -> Vec<(bool, bool)> {
        let mut r = Reader::new([-1; B]);
        labels
            .iter()
            .enumerate()
            .map(|(t, &y)| {
                r.deliver();
                let (g, buy) = r.decide(4, t, n, 0, false);
                if buy {
                    r.pending = Some((0, g, y));
                }
                (g, buy)
            })
            .collect()
    }
    #[test]
    fn only_paid_labels_change_later_decisions() {
        let labels = [false; 32];
        let before = decisions(&labels, 32);
        for i in [1, 7, 22] {
            let mut changed = labels;
            changed[i] = true;
            assert!(!before[i].1);
            assert_eq!(decisions(&changed, 32), before);
        }
        let mut changed = labels;
        changed[0] = true;
        let after = decisions(&changed, 32);
        assert_eq!(before[0], after[0]);
        assert_ne!(before[1].0, after[1].0);
        changed[12..].fill(true);
        assert_eq!(decisions(&changed, 32)[..12], after[..12]);
    }
    #[test]
    fn confident_changes_need_probes_but_stationary_probes_cost_money() {
        for shifted in [false, true] {
            let mut r = Reader::new([-4; B]);
            let mut errors = 0;
            let mut buys = 0;
            for t in 0..96 {
                r.deliver();
                let (g, buy) = r.decide(4, t, 96, 0, false);
                errors += usize::from(g != shifted);
                if buy {
                    buys += 1;
                    r.pending = Some((0, g, shifted));
                }
            }
            assert_eq!(buys, 6);
            if shifted {
                assert!(errors > 0 && 10 * errors + buys < 960);
            } else {
                assert_eq!(10 * errors + buys, 6);
            }
        }
    }
}
