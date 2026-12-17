//! One signed input and one returned sample share a rotation with two stored amplitudes.
//! The port accounts for squared amplitudes, not counts or Newton steps.

/// Two plane rotations with fixed coefficients. Memory belongs to the caller.
#[derive(Clone, Copy, Debug)]
pub struct RotatingPort {
    r: f64,
    s: f64,
    c: f64,
    t: f64,
}

impl RotatingPort {
    /// `reflection` is the immediate returned fraction of an impulse from silence.
    /// `turn_cosine` specifies a memory turn in `[0, π]`; the sine is nonnegative.
    pub fn new(reflection: f64, turn_cosine: f64) -> Option<Self> {
        if !(0.0..=1.0).contains(&reflection) || !(-1.0..=1.0).contains(&turn_cosine) {
            return None;
        }
        let sine = |c: f64| ((1.0 - c) * (1.0 + c)).sqrt();
        Some(Self {
            r: reflection,
            s: sine(reflection),
            c: turn_cosine,
            t: sine(turn_cosine),
        })
    }

    /// Return `(output, next_memory)`. Over the reals their squared norm equals
    /// `input² + a² + b²`. Binary64 operations round and may overflow.
    pub fn exchange(self, input: f64, [a, b]: [f64; 2]) -> (f64, [f64; 2]) {
        let output = self.r * input - self.s * a;
        let h = self.s * input + self.r * a;
        (output, [self.c * h - self.t * b, self.t * h + self.c * b])
    }

    /// Recover `(input, old_memory)` using the returned sample and the same
    /// coefficients. This transposes both rotations; it is not bitwise undo.
    pub fn recover(self, output: f64, [a, b]: [f64; 2]) -> (f64, [f64; 2]) {
        let h = self.c * a + self.t * b;
        let old_b = -self.t * a + self.c * b;
        (
            self.r * output + self.s * h,
            [-self.s * output + self.r * h, old_b],
        )
    }

    /// Fill `inputs` in playback order and return the initial memory needed
    /// to reach `target` with zero output on every tick (up to rounding).
    /// The returned memory need not be zero, even for a long tape.
    pub fn silent_load(self, target: [f64; 2], inputs: &mut [f64]) -> [f64; 2] {
        let mut memory = target;
        for input in inputs.iter_mut().rev() {
            (*input, memory) = self.recover(0.0, memory);
        }
        memory
    }
}

#[cfg(test)]
mod tests {
    use super::RotatingPort;
    use crate::cubic::{CubicStep, Orientation};

    fn near(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-13, "{x} != {y}");
    }

    #[test]
    fn paid_out_energy_and_retained_samples_recover_a_tape() {
        let port = RotatingPort::new(0.6, -0.8).unwrap();
        let start = [-0.5, 0.75];
        let energy = |[a, b]: [f64; 2]| a * a + b * b;
        let mut memory = start;
        let input = [1.0, 0.0, -0.25, 2.0, -1.0];
        let output = input.map(|u| {
            let (y, next) = port.exchange(u, memory);
            memory = next;
            y
        });
        near(
            energy(start) + input.iter().map(|x| x * x).sum::<f64>(),
            energy(memory) + output.iter().map(|y| y * y).sum::<f64>(),
        );
        for (u, y) in input.into_iter().zip(output).rev() {
            let (recovered, previous) = port.recover(y, memory);
            near(u, recovered);
            memory = previous;
        }
        near(start[0], memory[0]);
        near(start[1], memory[1]);
    }

    #[test]
    fn closed_and_open_ports_separate_return_from_storage() {
        let closed = RotatingPort::new(1.0, 0.0).unwrap();
        assert_eq!(closed.exchange(2.0, [3.0, 4.0]), (2.0, [-4.0, 3.0]));
        let open = RotatingPort::new(0.0, 0.0).unwrap();
        let (y, state) = open.exchange(1.0, [0.0; 2]);
        let (y1, state) = open.exchange(0.0, state);
        assert_eq!(
            (y, y1, open.exchange(0.0, state)),
            (0.0, 0.0, (1.0, [0.0; 2]))
        );
        for (r, c) in [
            (-0.1, 0.0),
            (1.1, 0.0),
            (0.0, -1.1),
            (f64::NAN, 0.0),
            (0.0, f64::INFINITY),
        ] {
            assert!(RotatingPort::new(r, c).is_none());
        }
    }

    #[test]
    fn silent_loading_distinguishes_required_memory_from_zero() {
        for sign in [-1.0, 1.0] {
            let target = [2.0 * sign, -3.0 * sign];
            for (r, expected) in [(0.0, 0.0), (0.5, -0.5), (1.0, -1.0)] {
                let port = RotatingPort::new(r, 0.0).unwrap();
                assert_eq!(port.silent_load(target, &mut []), target);
                let mut inputs = [0.0; 2];
                let mut memory = port.silent_load(target, &mut inputs);
                // On a quarter turn (Aᵀ)² = −rI.
                assert_eq!(memory, target.map(|x| expected * x));
                if r == 1.0 {
                    assert_eq!(inputs, [0.0; 2]);
                }
                for input in inputs {
                    let (out, next) = port.exchange(input, memory);
                    near(out, 0.0);
                    memory = next;
                }
                near(memory[0], target[0]);
                near(memory[1], target[1]);
            }
        }
    }

    #[test]
    fn same_aperture_different_turn_changes_impulse_echo() {
        let r = CubicStep::new(1.0, Orientation::Reciprocal)
            .unwrap()
            .scale()
            .factor()
            .unwrap();
        let rho = 1.0 / r;
        for (c, linear) in [
            (-r, rho),
            (
                (1.0 - 13.0_f64.sqrt()) / 4.0,
                (1.0 + r) * (13.0_f64.sqrt() - 1.0) / 4.0,
            ),
            (0.0, 0.0),
        ] {
            let port = RotatingPort::new(r, c).unwrap();
            let mut memory = [0.0; 2];
            let mut past = [0.0, 0.0];
            for n in 0..12 {
                let (y, next) = port.exchange(f64::from(n == 0), memory);
                // D times the impulse response must give the reversed polynomial.
                let expected = match n {
                    0 => r,
                    1 => linear,
                    2 => 1.0,
                    _ => 0.0,
                };
                near(y + linear * past[0] + r * past[1], expected);
                past = [y, past[0]];
                memory = next;
            }
        }
    }
}
