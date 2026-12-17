//! One quote per batch; no within-batch feedback or hindsight cap.
use super::{CLASSES, Counts, Score, score_mass};

const SPANS: [u64; 4] = [1, 2, 4, 8];

fn replay(
    tape: impl IntoIterator<Item = [u64; CLASSES]>,
    cap: u64,
) -> Result<(Score, [Score; SPANS.len()]), &'static str> {
    if cap == 0 {
        return Err("zero capacity");
    }
    let mut memories = SPANS.map(|_| Counts::default());
    let keep = SPANS.map(|w| 1.0 - 1.0 / w as f64);
    let mut experts = [Score::default(); SPANS.len()];
    let mut mixed = Score::default();
    for jobs in tape {
        let arrivals = jobs.iter().try_fold(0u64, |a, &n| a.checked_add(n));
        let arrivals = arrivals.filter(|&a| a <= cap).ok_or("batch exceeds cap")?;
        // log2 weight is -past loss / B up to an additive constant. Center at
        // the leader so at least one exp2 is one even on a long tape.
        let best = experts.iter().map(|s| s.bits).fold(f64::INFINITY, f64::min);
        let mut quote = [0.0; CLASSES];
        let mut norm = 0.0;
        for e in 0..SPANS.len() {
            let weight = ((best - experts[e].bits) / cap as f64).exp2();
            let (mass, total) = memories[e].mass();
            for (p, m) in quote.iter_mut().zip(mass) {
                *p += weight * (m / total);
            }
            norm += weight;
            experts[e].add(score_mass(&mass, total, &jobs, arrivals));
            memories[e].update(&jobs, keep[e]);
        }
        mixed.add(score_mass(&quote, norm, &jobs, arrivals));
    }
    Ok((mixed, experts))
}

pub(crate) fn print() {
    const B: u64 = 4;
    println!(
        "Cap {B} jobs/min; mixture: 4 window updates and 1 mixed quote/min; fixed: 1 update/min."
    );
    for (name, changes) in [("stationary", false), ("changing", true)] {
        let tape = (0..96).map(|t| {
            let mut jobs = [0; CLASSES];
            if t % 5 != 0 {
                let class = if changes { t / 12 % CLASSES } else { 0 };
                jobs[class] = 3;
                jobs[(class + 1) % CLASSES] = 1;
            }
            jobs
        });
        let (mix, experts) = replay(tape, B).unwrap();
        let (i, fixed) = experts
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.bits.total_cmp(&b.bits))
            .unwrap();
        println!(
            "{name}: mixed {:.3} bits / {} mistakes; best fixed by bits (span {}) {:.3} bits / {} mistakes; excess {:.3} (bound 8 bits)",
            mix.bits,
            mix.wrong,
            SPANS[i],
            fixed.bits,
            fixed.wrong,
            mix.bits - fixed.bits
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_batches_have_exact_bayesian_mix_loss() {
        for label in 0..2 {
            let mut a = [0; CLASSES];
            a[label] = 1;
            let mut b = [0; CLASSES];
            b[1 - label] = 1;
            let (m, e) = replay([a, a, a, [0; CLASSES], b, b], 1).unwrap();
            let joint: f64 = e.iter().map(|s| (-s.bits).exp2()).sum::<f64>() / e.len() as f64;
            assert!((m.bits + joint.log2()).abs() < 1e-12);
            assert!(e.iter().all(|s| m.bits <= s.bits + 2.0 + 1e-12));
        }
    }

    #[test]
    fn capped_bulk_feedback_is_not_unit_feedback() {
        for counts in [[4, 0, 0, 0], [0, 4, 0, 0]] {
            let (m, e) = replay([[0, 4, 0, 0], counts, [0; 4], [1, 0, 1, 1], counts], 4).unwrap();
            assert!(e.iter().all(|s| m.bits <= s.bits + 8.0 + 1e-12));
            let bits = |odds: [f64; 2]| {
                counts[..2]
                    .iter()
                    .zip(odds)
                    .map(|(&n, p)| -(n as f64) * p.log2())
                    .sum::<f64>()
            };
            let mixed = bits([0.5, 0.5]);
            let best = bits([0.9, 0.1]).min(bits([0.1, 0.9]));
            assert!((mixed - best - 4.0 * 1.8_f64.log2()).abs() < 1e-12);
            assert!(mixed > best + 1.0);
            assert_eq!(replay([counts], 3).err(), Some("batch exceeds cap"));
        }
    }
}
