use morph::experimental::{frame::SixRegister, pump};
use std::collections::VecDeque;

type Pair = [i64; 2];
const ZERO: Pair = [0; 2];
const SEED: Pair = [2, 3];

fn golden([a, b]: Pair, power: usize, reverse: bool) -> Pair {
    let mut value = SixRegister([[a, 0, 0], [b, 0, 0]]);
    for _ in 0..power {
        value = if reverse {
            value.undo_golden()
        } else {
            value.golden_step()
        }
        .unwrap();
    }
    value.0.map(|row| row[0])
}

fn mirror([a, b]: Pair) -> Pair {
    [a + b, -b]
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ring<const N: usize> {
    // Link i carries station i's outgoing value to station i+1 (cyclic).
    queues: [VecDeque<Pair>; N],
    powers: [usize; N],
    twist: Option<usize>,
    cut: bool,
}

impl<const N: usize> Ring<N> {
    fn new(delays: [usize; N], powers: [usize; N]) -> Self {
        Self {
            queues: delays.map(|length| VecDeque::from(vec![ZERO; length])),
            powers,
            twist: None,
            cut: false,
        }
    }

    fn tick(&mut self, pulse: Pair) -> ([Pair; N], Pair) {
        let mut heard = [ZERO; N];
        for (j, queue) in self.queues.iter_mut().enumerate() {
            heard[(j + 1) % N] = queue.pop_front().unwrap();
        }
        let export = if self.cut {
            std::mem::replace(&mut heard[0], ZERO)
        } else {
            ZERO
        };
        for (x, u) in heard[0].iter_mut().zip(pulse) {
            *x += u;
        }
        for (j, (queue, value)) in self.queues.iter_mut().zip(heard).enumerate() {
            let mut sent = if self.cut && j + 1 == N {
                value
            } else {
                golden(value, self.powers[j], false)
            };
            if self.twist == Some(j) {
                sent = mirror(sent);
            }
            queue.push_back(sent);
        }
        (heard, export)
    }

    fn undo(&mut self, pulse: Pair, export: Pair) {
        let mut heard = [ZERO; N];
        for (j, queue) in self.queues.iter_mut().enumerate() {
            let sent = queue.pop_back().unwrap();
            let sent = if self.twist == Some(j) {
                mirror(sent)
            } else {
                sent
            };
            heard[j] = if self.cut && j + 1 == N {
                sent
            } else {
                golden(sent, self.powers[j], true)
            };
        }
        if self.cut {
            heard[0] = export;
        } else {
            for (x, u) in heard[0].iter_mut().zip(pulse) {
                *x -= u;
            }
        }
        for (j, queue) in self.queues.iter_mut().enumerate() {
            queue.push_front(heard[(j + 1) % N]);
        }
    }
}

#[test]
fn delay_ring_plain_and_twisted_laps() {
    let mut plain = Ring::new([1; 3], [2; 3]);
    plain.tick(SEED);
    for _ in 0..2 {
        plain.tick(ZERO);
    }
    assert_eq!(plain.tick(ZERO).0[0], [34, 55]);
    let norm = |[a, b]: Pair| a * a + a * b - b * b;
    assert_eq!(norm([34, 55]), norm(SEED));

    let mut twisted = Ring::new([1; 3], [2; 3]);
    twisted.twist = Some(1);
    let quiet = twisted.clone();
    twisted.tick(SEED);
    let after_launch = twisted.clone();
    for lap in [[13, -8], SEED] {
        for _ in 0..2 {
            twisted.tick(ZERO);
        }
        assert_eq!(twisted.tick(ZERO).0[0], lap);
    }
    assert_eq!(twisted, after_launch);
    for u in [ZERO; 6].into_iter().chain([SEED]) {
        twisted.undo(u, ZERO);
    }
    assert_eq!(twisted, quiet);

    // All occupied slots return, not just the sampled station.
    let mut full = Ring::new([1, 2, 3], [2; 3]);
    full.twist = Some(1);
    for (i, value) in full.queues.iter_mut().flatten().enumerate() {
        *value = [i as i64 - 2, 3 - i as i64];
    }
    let start = full.clone();
    for _ in 0..12 {
        full.tick(ZERO);
    }
    assert_eq!(full, start);
}

#[test]
fn delay_ring_cut_requires_retained_export() {
    let mut open = Ring::new([1; 3], [2; 3]);
    open.cut = true;
    let start = open.clone();
    let tape = [SEED, ZERO, ZERO, ZERO].map(|u| open.tick(u).1);
    assert_eq!(tape, [ZERO, ZERO, ZERO, [13, 21]]);
    assert_eq!(open, start);
    assert_eq!(golden(tape[3], 4, true), SEED);
    for (u, exported) in [SEED, ZERO, ZERO, ZERO].into_iter().zip(tape).rev() {
        open.undo(u, exported);
    }
    assert_eq!(open, start);

    // Even with the input known, two old fills differ only in the export.
    let mut occupied = start.clone();
    occupied.queues[2][0] = [13, 21];
    let prior = occupied.clone();
    let mut empty = start.clone();
    assert_eq!(empty.tick(ZERO).1, ZERO);
    let exported = occupied.tick(ZERO).1;
    assert_eq!(exported, [13, 21]);
    assert_eq!(occupied, start);
    occupied.undo(ZERO, exported);
    assert_eq!(occupied, prior);
    assert_eq!(empty, start);
}

#[test]
fn delay_ring_retiming_and_interleaved_phases() {
    let mut first = Ring::new([1, 2, 3], [2; 3]);
    let mut second = Ring::new([1, 3, 2], [2; 3]);
    let mut two = Ring::new([2, 4], [2, 4]);
    let mut arrivals = [None; 2];
    for t in 0..21 {
        let u = match t {
            0 => SEED,
            4 => [-2, 1],
            9 => [0, -1],
            _ => ZERO,
        };
        let a = first.tick(u).0;
        let b = second.tick(u).0;
        assert_eq!(&a[..2], &b[..2]);
        assert_eq!(a[0], two.tick(u).0[0]);
        for (sample, first_read) in [a[2], b[2]].into_iter().zip(&mut arrivals) {
            if sample != ZERO {
                first_read.get_or_insert(t);
            }
        }
    }
    assert_eq!(arrivals, [Some(3), Some(4)]);

    for k in [2, 3] {
        let mut slow = Ring::new([k, 2 * k, 3 * k], [2; 3]);
        let mut fast = Ring::new([1, 2, 3], [2; 3]);
        for t in 0..(15 * k) {
            let scaled = slow.tick(if t == 0 { SEED } else { ZERO }).0;
            let expected = if t % k == 0 {
                fast.tick(if t == 0 { SEED } else { ZERO }).0
            } else {
                [ZERO; 3]
            };
            assert_eq!(scaled, expected);
        }

        let mut slow = Ring::new([k, 2 * k, 3 * k], [2; 3]);
        let mut phases = [(); 3].map(|()| Ring::new([1, 2, 3], [2; 3]));
        for t in 0..(15 * k) {
            let phase = t % k;
            let u = if t < k || t / k == 7 {
                [[2, 3], [-1, 2], [0, -1]][phase]
            } else {
                ZERO
            };
            assert_eq!(slow.tick(u).0, phases[phase].tick(u).0);
        }
    }
}

#[test]
fn delay_ring_ratio_is_not_the_newton_tick() {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let psi = 1.0 - phi;
    let w = |q| (q - phi) / (q - psi);
    let (a, b) = (2.0, 3.0);
    let q = b / a;
    let [a, b] = golden(SEED, 6, false);
    let ratio = b as f64 / a as f64;
    let next = pump::tick(q, 2.0).unwrap();
    assert_eq!([a, b], [34, 55]);
    assert!((next - 31.0 / 19.0).abs() < 1e-15);
    assert!((w(ratio) - phi.powi(-12) * w(q)).abs() < 1e-15);
    assert!((w(next) - w(q).powi(2) * (2.0 * q + 1.0 - psi) / (2.0 * q + 1.0 - phi)).abs() < 1e-15);
}
