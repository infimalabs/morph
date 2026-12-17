//! How a view's slider moves under the Rate control: at a pace in the view's
//! own unit, from wherever the slider is, stopping on every whole unit it
//! reaches.

/// The Rate control's last stop: one unit a second.
pub const FULL: u32 = 6;
/// The power of two a second at the first moving stop: 1/32.
const SLOWEST: i32 = -5;

/// A moving stop of the Rate control: two to this power units a second,
/// from 1/32 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace(i32);

impl Pace {
    /// The pace at a stop; `None` at 0, which is still. A stop past
    /// [`FULL`] is [`FULL`].
    pub fn at(stop: u32) -> Option<Self> {
        (stop > 0).then(|| Self(stop.min(FULL) as i32 - 1 + SLOWEST))
    }

    /// The pace at a stop in words, in `unit`s.
    pub fn text(stop: u32, unit: &str) -> String {
        match Self::at(stop) {
            None => "still".to_string(),
            Some(Self(0)) => format!("1 {unit}/s"),
            Some(Self(power)) => format!("1/{} {unit}/s", 1 << -power),
        }
    }

    fn units_per_second(self) -> f64 {
        2f64.powi(self.0)
    }

    /// Fresh model time, not a resumed frame. Return the normalized position
    /// and the signed rate in units/s leaving it, including at a bounce.
    pub(crate) fn sample(
        self,
        start: f64,
        parts: usize,
        direction: i8,
        elapsed_ms: u32,
    ) -> (f64, f64) {
        let speed = self.units_per_second();
        // Every pace is a reciprocal power of two. Fold whole milliseconds
        // before dividing: 2.3 % 2. falls just short of a 0.3 return.
        let span_ms = (1000_u64 << -self.0) * parts as u64;
        let period = 2 * span_ms;
        let elapsed = u64::from(elapsed_ms) % period;
        // Forward travel is reverse travel through the rest of the cycle.
        // Each full span mirrors both position and outgoing direction.
        let reverse_ms = if direction > 0 && elapsed != 0 {
            period - elapsed
        } else {
            elapsed
        };
        let offset = start - (reverse_ms % span_ms) as f64 / span_ms as f64;
        let rate = if offset == 0. {
            speed
        } else if offset == 1. {
            -speed
        } else {
            offset.signum() * f64::from(direction) * speed
        };
        if reverse_ms >= span_ms {
            (1. - offset.abs(), -rate)
        } else {
            (offset.abs(), rate)
        }
    }

    /// One frame's move of a slider at `at` units, `elapsed` milliseconds
    /// after the last and `owed` travel from it: where the slider shows and
    /// the travel owed the next frame. It stops on the last whole unit it
    /// reaches, so every whole unit passed at less than one a frame is
    /// drawn.
    pub fn step(self, at: f64, owed: f64, elapsed: f64) -> (f64, f64) {
        let travel = owed + self.units_per_second() * elapsed / 1000.0;
        let target = at + travel;
        let reached = target.floor();
        if reached > at.floor() {
            (reached, target - reached)
        } else {
            (target, 0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stops_run_from_still_through_the_fractions_to_one_unit_a_second() {
        assert_eq!(Pace::at(0), None);
        assert_eq!(Pace::at(1), Some(Pace(-5)));
        assert_eq!(Pace::at(FULL), Some(Pace(0)));
        // Nothing is faster than one unit a second.
        assert_eq!(Pace::at(FULL + 1), Pace::at(FULL));
        let words: Vec<String> = (0..=FULL).map(|stop| Pace::text(stop, "tick")).collect();
        assert_eq!(
            words,
            [
                "still",
                "1/32 tick/s",
                "1/16 tick/s",
                "1/8 tick/s",
                "1/4 tick/s",
                "1/2 tick/s",
                "1 tick/s"
            ]
        );
    }

    #[test]
    fn a_full_cycle_keeps_the_outgoing_rate_at_both_ends() {
        for (stop, stages, span_ms) in [(6, 1, 1000), (6, 2, 2000), (1, 3, 96000)] {
            let pace = Pace::at(stop).unwrap();
            let speed = 1000. * stages as f64 / f64::from(span_ms);
            for (direction, first) in [(-1, 3 * span_ms / 10), (1, 17 * span_ms / 10)] {
                let sample = |ms| pace.sample(0.3, stages, direction, ms);
                for at in [first, first + 2 * span_ms] {
                    assert_eq!(sample(at - 1).1, -speed);
                    assert_eq!(sample(at), (0., speed));
                    assert_eq!(sample(at + 1).1, speed);
                    assert_eq!(sample(at + span_ms), (1., -speed));
                }
            }
        }
    }

    #[test]
    fn a_walk_keeps_its_rate_and_draws_every_whole_unit_it_reaches() {
        // 60 frames a second at each moving stop: every whole unit is shown
        // exactly, and the travel over ten seconds is the rate's, to within
        // the one frame still owed.
        for stop in 1..=FULL {
            let pace = Pace::at(stop).unwrap();
            let rate = 2f64.powi(pace.0);
            let (mut at, mut owed) = (0.3, 0.0);
            let mut wholes = 0.0;
            for _ in 0..600 {
                let before = at;
                (at, owed) = pace.step(at, owed, 1000.0 / 60.0);
                assert!(at > before && (0.0..1.0).contains(&owed));
                if at.floor() > before.floor() {
                    assert_eq!(at, before.floor() + 1.0, "stop {stop}");
                    wholes += 1.0;
                }
            }
            assert!((at + owed - 0.3 - 10.0 * rate).abs() < 1e-9, "stop {stop}");
            assert_eq!(wholes, (0.3 + 10.0 * rate).floor(), "stop {stop}");
        }
    }

    #[test]
    fn a_step_starts_from_the_place_it_is_given_and_a_late_frame_skips_no_owed_travel() {
        // Nothing but the slider's value and the travel owed decides a step:
        // the same step from a clicked place moves on from that place.
        let pace = Pace(0);
        assert_eq!(pace.step(12.5, 0.0, 250.0), (12.75, 0.0));
        assert_eq!(pace.step(3.5, 0.0, 250.0), (3.75, 0.0));
        // A frame that passes several units lands on the last and owes the
        // rest.
        let (at, owed) = pace.step(0.5, 0.0, 3200.0);
        assert_eq!(at, 3.0);
        assert!((owed - 0.7).abs() < 1e-12);
    }
}
