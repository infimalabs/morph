//! One shared frame solve for a unit-duration Ball → Shadow trip.
#[path = "shadow_bounds.rs"]
mod bounds;

use super::{Bend, DISK, at, distance};
use bounds::Certificate;
use morph::experimental::bend::shadow;

const BISECTIONS: usize = 40;
const STEPS: usize = 128;
const TOLERANCE: f64 = 2e-12;

#[derive(Debug)]
enum Refusal {
    BelowChord,
    NoSeparation,
}

struct Clock {
    rank: f64,
    start: f64,
    end: f64,
    calls: usize,
}

impl Clock {
    // Only pay to change pace if the cap demonstrably separates the rules.
    fn choose(proof: &Certificate, cap: f64) -> Result<Self, Refusal> {
        if cap < proof.floor {
            return Err(Refusal::BelowChord);
        }
        if !(proof.paced_upper <= cap && cap < proof.linear_lower) {
            return Err(Refusal::NoSeparation);
        }
        let rank = proof.rank.mid();
        let mut clock = Self {
            rank,
            start: rank.cbrt(),
            end: 0.,
            calls: 0,
        };
        clock.end = clock.radius(1.);
        Ok(clock)
    }

    fn radius(&mut self, amount: f64) -> f64 {
        self.calls += 1;
        shadow(3. + amount, self.rank).unwrap().cbrt()
    }

    fn elapsed(&mut self, amount: f64) -> f64 {
        (self.start - self.radius(amount)) / (self.start - self.end)
    }

    fn frame(&mut self, elapsed: f64) -> f64 {
        if elapsed == 0. || elapsed == 1. {
            return elapsed;
        }
        let mut lo = 0_f64;
        let mut hi = 1_f64;
        for _ in 0..BISECTIONS {
            let mid = lo.midpoint(hi);
            if self.elapsed(mid) < elapsed {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo.midpoint(hi)
    }
}

// Measure actual chart positions, not changes in the cubed radial share.
fn action(frames: &[f64], rank: f64) -> f64 {
    let mut positions = frames
        .iter()
        .map(|&p| at(Bend::Shadow, [0.25, 0.5, rank], p));
    let mut last = positions.next().unwrap();
    let mut sum = 0.;
    for next in positions {
        sum += (distance(last, next) / (DISK / 2.)).powi(2);
        last = next;
    }
    sum * (frames.len() - 1) as f64
}

#[test]
fn boundary_ranks_miss_the_cost_of_linear_dimension() {
    const CAP: f64 = 1. / 129.;
    let proof = bounds::certify();
    println!(
        "rank {:?}, chord ≥ {}, paced ≤ {}, linear ≥ {}",
        proof.rank, proof.floor, proof.paced_upper, proof.linear_lower
    );
    assert!(matches!(
        Clock::choose(&proof, proof.floor.next_down()),
        Err(Refusal::BelowChord)
    ));
    assert!(matches!(
        Clock::choose(&proof, proof.linear_lower),
        Err(Refusal::NoSeparation)
    ));
    let mut clock = Clock::choose(&proof, CAP).unwrap();
    assert_eq!(clock.calls, 1);
    for (amount, range) in [0., 0.5, 1.].into_iter().zip(proof.radii) {
        let actual = clock.radius(amount);
        assert!(range.lo - TOLERANCE <= actual && actual <= range.hi + TOLERANCE);
    }
    let direct = [0., 0.5, 1.];
    for rank in [0., 1.] {
        assert_eq!(action(&direct, rank), 0.);
    }
    assert!(action(&direct, clock.rank) > CAP);

    let before = clock.calls;
    let frames: Vec<_> = (0..=STEPS)
        .map(|i| clock.frame(i as f64 / STEPS as f64))
        .collect();
    assert_eq!(clock.calls - before, BISECTIONS * (STEPS - 1));
    assert_eq!((frames[0], frames[STEPS]), (0., 1.));
    assert!(frames.windows(2).all(|pair| pair[0] < pair[1]));
    for (i, &frame) in frames.iter().enumerate() {
        assert!((clock.elapsed(frame) - i as f64 / STEPS as f64).abs() < TOLERANCE);
    }
    for rank in (0..=STEPS)
        .map(|i| i as f64 / STEPS as f64)
        .chain([clock.rank])
    {
        assert!(action(&frames, rank) < CAP, "rank {rank}");
    }
    assert!((action(&frames, clock.rank) - (clock.start - clock.end).powi(2)).abs() < TOLERANCE);

    // A saved progress address, not the previous search bracket, locates time.
    let split = STEPS / 3;
    let saved = frames[split].to_le_bytes();
    let mut restarted = Clock::choose(&proof, CAP).unwrap();
    let time = restarted.elapsed(f64::from_le_bytes(saved));
    for (i, &expected) in frames.iter().enumerate().rev() {
        let elapsed = time + (i as f64 - split as f64) / STEPS as f64;
        let resumed = restarted.frame(elapsed.clamp(0., 1.));
        assert!((expected - resumed).abs() < TOLERANCE);
    }
    println!(
        "extra radial evaluations: linear 0, paced 1 setup + {BISECTIONS} per interior frame; restart reads one more"
    );
}
