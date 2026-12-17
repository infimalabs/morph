//! A known event count and a wrapped clock report, not a log of which side moved.
use morph::experimental::frame::wrapped::plastic_gain_phase;

#[derive(Clone, Copy)]
enum View {
    Measured,
    Projective,
}
use View::{Measured, Projective};

#[derive(Debug, PartialEq, Eq)]
struct Lags {
    first: i64,
    last: i64,
}

impl Lags {
    fn from_report(base: [u8; 3], report: [u8; 3], events: u32, view: View) -> Option<Self> {
        let fit = plastic_gain_phase(base, report)?;
        let allowed = match view {
            Measured => u16::from(fit.gain) == 1 % fit.gain_modulus,
            Projective => fit.gain % 2 == 1,
        };
        if !allowed {
            return None;
        }
        let n = i64::from(events);
        let mut step = i64::from(fit.period);
        let mut first = -n + (i64::from(fit.lag) + n) % step;
        if (first + n) % 2 != 0 {
            if step % 2 == 0 {
                return None;
            }
            first += step;
        }
        if first > n {
            return None;
        }
        if step % 2 != 0 {
            step *= 2;
        }
        let last = first + (n - first) / step * step;
        Some(Self { first, last })
    }

    // Positive advances the state, negative advances the reader. Each costs one per tick.
    fn correction(&self, tolerance: u32, budget: u32) -> Option<i64> {
        let (r, b) = (i64::from(tolerance), i64::from(budget));
        let lo = (-r - self.first).max(-b);
        let hi = (r - self.last).min(b);
        (lo <= hi).then(|| 0_i64.clamp(lo, hi))
    }
}

// Pack the two low bits of each word into the high end of a wrapping byte.
fn display(w: [i64; 3]) -> [u8; 3] {
    w.map(|x| ((x & 3) << 6) as u8)
}

// At three bits an odd pivot is its own inverse.
fn chart(w: [i64; 3], pivot: usize) -> Option<[i64; 3]> {
    let p = w[pivot] & 7;
    (p % 2 == 1).then(|| w.map(|x| (p * x) & 7))
}

// One low bit per clock in each column. Neither mask selects a clock
// whose third coordinate cannot be used as a pivot.
fn normalized_probes([a, b, c]: [u64; 3]) -> [u64; 2] {
    let next_pivot = a ^ b;
    let second = c & next_pivot;
    [c ^ second, second]
}

// In this example the two lags differ by one two-bit period. Only
// the first candidate needs a forecast to label the two bit values.
fn probes(start: [i64; 3], lag: i64, report: [i64; 3]) -> [(usize, [i64; 2]); 2] {
    use super::Plastic;
    let [_, second] = normalized_probes(report.map(|x| (x & 1) as u64));
    let w = (lag..0).fold(start, |w, _| Plastic.undo_vector(w).unwrap());
    let normalized = chart(w, 2).unwrap();
    let j = second as usize;
    [(0, w[0]), (j, normalized[j])].map(|(i, word)| {
        let bit = (word >> 2) & 1;
        (i, [bit, bit ^ 1])
    })
}

pub(super) fn run(start: [i64; 3]) {
    let report = [3, 2, 1];
    let lags = Lags::from_report(display(start), display(report), 8, Measured).unwrap();
    assert_eq!(lags, Lags { first: -6, last: 8 });
    let scaled = display(report.map(|v| 3 * v));
    assert_eq!(Lags::from_report(display(start), scaled, 8, Measured), None);
    let same = Lags::from_report(display(start), scaled, 8, Projective).unwrap();
    assert_eq!(same, lags);
    let action = lags.correction(7, 1).unwrap();
    assert_eq!(action, -1);
    assert_eq!(lags.correction(0, 8), None);
    println!(
        "8 events, display {report:?}: lag {} or {}. For tolerance 7, advance reader by {}.",
        lags.first, lags.last, -action
    );
    let [(i, raw), (j, normalized)] = probes(start, lags.first, report);
    println!(
        "For an exact meeting instead, read the bit of weight 4 in raw word {} \
         or in word {} after dividing by word 3 modulo 8:",
        i + 1,
        j + 1
    );
    for (k, lag) in [lags.first, lags.last].into_iter().enumerate() {
        let side = if lag < 0 { "state" } else { "reader" };
        println!(
            "  raw {} or normalized {}: advance {side} by {}",
            raw[k],
            normalized[k],
            lag.abs()
        );
    }
    let [_, now, next] = start;
    println!("Both meet at score {now}; one more state tick reads {next}.");
}

#[cfg(test)]
mod tests {
    use super::super::{Plastic, window};
    use super::*;
    use morph::cubic::Orientation;
    use morph::experimental::{frame::FrameStep, rank::Clock};

    fn history(n: u32, state_ticks: u32) -> [i64; 3] {
        let x = (0..state_ticks).fold([1, 2, 5], |v, _| Plastic.vector(v).unwrap());
        let f = (state_ticks..n).fold([1, 0, 0], |v, _| Plastic.reader(v).unwrap());
        window(x, f)
    }

    #[test]
    fn wrapped_correction_spends_one_bit_only_for_the_stricter_goal() {
        let start = history(0, 0);
        run(start);
        let [behind, ahead] = [1, 8].map(|ticks| history(8, ticks));
        assert_eq!(display(behind), display(ahead));
        assert_eq!(display(behind), display([3, 2, 1]));
        let next = |v| display(Plastic.vector(v).unwrap());
        assert_eq!(next(behind), next(ahead));
        let lags = Lags::from_report(display(start), display(behind), 8, Measured).unwrap();
        let [raw, normalized] = probes(start, lags.first, behind.map(|x| x & 3));
        for (n, m, w) in [(1, 7, behind), (8, 0, ahead)] {
            let line = chart(w, 2).unwrap();
            for ((index, bits), observed) in [(raw, w), (normalized, line)] {
                let bit = (observed[index] >> 2) & 1;
                for (k, lag) in [lags.first, lags.last].into_iter().enumerate() {
                    let state = n + (-lag).max(0) as u32;
                    let reader = m + lag.max(0) as u32;
                    let after = history(state + reader, state);
                    // Even the wrong repair passes the coarse display check.
                    assert_eq!(display(after), display(start));
                    if bits[k] == bit {
                        assert_eq!(state, reader);
                        assert_eq!(after, start);
                        assert_eq!(history(state + reader + 1, state + 1)[1], 2);
                    } else {
                        assert_eq!(state.abs_diff(reader), 14);
                        assert_ne!(after, start);
                    }
                }
            }
        }
    }

    #[test]
    fn wrapped_correction_survives_chart_changes_and_lifts_from_the_base() {
        let pack = |v: [i64; 3]| v.map(|x| ((x & 7) << 5) as u8);
        let start = history(0, 0);
        assert_eq!(chart(start, 2), None);
        let original = chart(start, 1).unwrap();
        for step in [FrameStep::vector, FrameStep::undo_vector] {
            let (mut lifted, mut line) = (start, original);
            for _ in 0..28 {
                lifted = step(Plastic, lifted).unwrap();
                let moved = step(Plastic, line).unwrap();
                let pivot = moved.iter().position(|v| v & 1 != 0).unwrap();
                line = chart(moved, pivot).unwrap();
                assert_eq!(Some(line), chart(lifted, pivot));
                let fit = plastic_gain_phase(pack(line), pack(start)).unwrap();
                let restored = line.map(|v| (v * i64::from(fit.gain)) & 7);
                assert_eq!(restored, lifted.map(|v| v & 7));
            }
        }
    }

    #[test]
    fn wrapped_correction_calibration_also_weights_real_chart_area() {
        let step = |v| Plastic.vector(v).unwrap();
        let volume = |v @ [a, b, c]: [i64; 3]| {
            let [d, e, f] = step(v);
            let [g, h, i] = step([d, e, f]);
            a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
        };
        // Start in the last-coordinate chart; one forward image leaves it.
        for x in [[1, -1, 1], [1, 1, 1], [-3, 1, 1]] {
            for apply in [FrameStep::vector, FrameStep::undo_vector] {
                let y = apply(Plastic, x).unwrap();
                let k = if y[2] == 0 { 0 } else { 2 };
                let p = y[k];
                assert_ne!(p, 0);
                let derivative = |axis| {
                    let z = apply(Plastic, axis).unwrap();
                    [1, 2 - k].map(|i| p * z[i] - y[i] * z[k])
                };
                let [a, b] = derivative([1, 0, 0]);
                let [c, d] = derivative([0, 1, 0]);
                // Both derivative columns have denominator p². The
                // normalized volume has denominator p³. Clear fractions.
                assert_ne!(volume(x), 0);
                assert_eq!(volume(x), volume(y));
                assert_eq!((a * d - b * c).abs(), p.abs());
            }
        }
        // A nonzero dial eigenline where no signed volume can restore scale.
        let golden = Clock::station(2, Orientation::Forward).unwrap();
        for n in [1, 2] {
            let v = [n, -n, n];
            assert_eq!(golden.step(v), Some(v.map(|x| -x)));
        }
    }

    #[test]
    fn wrapped_correction_matches_enumerating_the_hidden_tick_counts() {
        // Every ordering for a fixed pair of counts gives the same relative lag.
        for n in 0..=15_u32 {
            for shift in [0, 6, 7, 8] {
                let pack = |w: [i64; 3]| w.map(|v| ((v << shift) & 255) as u8);
                let base = pack(history(0, 0));
                let mut reports = [[0; 3]; 16];
                for i in 0..=n {
                    reports[i as usize] = pack(history(n, i));
                }
                for &report in &reports[..=n as usize] {
                    let lags = Lags::from_report(base, report, n, Measured).unwrap();
                    for r in 0..=n {
                        let best = (0..=i64::from(n)).flat_map(|k| [k, -k]).find(|k| {
                            (0..=n).all(|i| {
                                reports[i as usize] != report
                                    || (i64::from(2 * i) - i64::from(n) + k).abs() <= i64::from(r)
                            })
                        });
                        assert_eq!(lags.correction(r, n), best);
                        if let Some(k) = best.filter(|&k| k != 0) {
                            assert_eq!(lags.correction(r, k.unsigned_abs() as u32 - 1), None);
                        }
                    }
                }
            }
        }
        let base = [4, 1, 2];
        assert_eq!(Lags::from_report(base, [8, 2, 4], 8, Projective), None);
        assert_eq!(Lags::from_report(base, base, 1, Measured), None);
        assert_eq!(Lags::from_report(base, [2, 5, 3], 0, Measured), None);
        assert_eq!(Lags::from_report([0; 3], base, 2, Measured), None);
        assert_eq!(Lags::from_report([0; 3], [0; 3], 0, Projective), None);
    }

    #[test]
    fn wrapped_correction_routes_aligned_readings_before_the_finer_sample() {
        // All 64 two-bit windows in one batch, including unusable pivots.
        let words: [[i64; 3]; 64] =
            std::array::from_fn(|n| [0, 2, 4].map(|shift| ((n >> shift) & 3_usize) as i64));
        let columns = [0, 1, 2].map(|i| {
            words
                .iter()
                .rev()
                .fold(0_u64, |bits, w| (bits << 1) | (w[i] & 1) as u64)
        });
        let [first, second] = normalized_probes(columns);
        assert_eq!(first & second, 0);
        for (lane, w) in words.into_iter().enumerate() {
            let mask = 1_u64 << lane;
            if w[2] % 2 == 0 {
                assert_eq!((first | second) & mask, 0);
                continue;
            }
            assert_ne!((first | second) & mask, 0);
            let j = usize::from(second & mask != 0);
            for h in 2..=7 {
                let bit = 1_i64 << h;
                let reduce = |x: i64| x & (2 * bit - 1);
                let period = 7 << (h - 1);
                let other = (0..period).fold(w, |v, _| Plastic.vector(v).unwrap().map(reduce));
                assert_eq!(other.map(|x| x % bit), w);
                assert_eq!(other[0] ^ w[0], bit);
                // Compare the two quotients by cross multiplication.
                let gap = other[j] * w[2] - w[j] * other[2];
                assert_eq!(reduce(gap), bit);
            }
        }
        // At one bit the period is odd. With a known event count the
        // two possible lags are two periods apart, so even bit 1 ties.
        let [minus, plus] = [0, 7].map(|n| history(7, n));
        assert_eq!(display(minus), display(plus));
        assert_ne!(minus.map(|x| x & 7), plus.map(|x| x & 7));
    }

    #[test]
    fn wrapped_correction_applies_the_current_pattern_to_a_finer_reading() {
        // Each of the eight parity patterns occurs with both hidden lags.
        let mut base: [[i64; 3]; 16] =
            std::array::from_fn(|n| [0, 1, 2].map(|i| ((n >> i) & 1_usize) as i64));
        let tick = |w| Plastic.vector(w).unwrap().map(|x| x & 7);
        let mut other = base.map(|w| (0..14).fold(w, |v, _| tick(v)));
        let mut columns = [0xaaaa, 0xcccc, 0xf0f0];
        for _ in 0..7 {
            let [a, b, c] = columns;
            let [first, second] = normalized_probes(columns);
            let mut changed = [0; 2];
            let mut valid = 0;
            for (lane, (&x, &y)) in base.iter().zip(&other).enumerate() {
                if let Some(reference) = chart(x, 2) {
                    valid |= 1 << lane;
                    let actual = if lane < 8 { x } else { y };
                    let observed = chart(actual, 2).unwrap();
                    for i in 0..2 {
                        let difference = observed[i] ^ reference[i];
                        changed[i] |= ((difference >> 2) as u64) << lane;
                    }
                }
            }
            let selected = (first & changed[0]) | (second & changed[1]);
            assert_eq!(first | second, valid);
            assert_eq!(selected, valid & 0xff00);
            columns = [b, c, a ^ b];
            base = base.map(tick);
            other = other.map(tick);
        }
    }

    #[test]
    fn wrapped_correction_waits_for_a_fixed_word() {
        let step = |v| Plastic.vector(v).unwrap();
        let wait = |mut w, i: usize| {
            let mut other = (0..14).fold(w, |v, _| step(v));
            for ticks in 0..7 {
                if let (Some(a), Some(b)) = (chart(w, 2), chart(other, 2))
                    && a[i] != b[i]
                {
                    return Some(ticks);
                }
                w = step(w);
                other = step(other);
            }
            None
        };
        let waits = [(0, [0, 2, 1, 0, 0, 2, 1]), (1, [2, 1, 0, 0, 5, 4, 3])];
        for (i, expected) in waits {
            let mut w = [0, 0, 1];
            for ticks in expected {
                assert_eq!(wait(w, i), Some(ticks));
                w = step(w);
            }
            assert_eq!(wait([0; 3], i), None);
        }
        // One state tick buys visibility of word one, but a positive
        // lag now costs an extra reader tick to undo it.
        for n in [1, 8] {
            let w = history(8, n);
            assert_eq!(wait(w, 0), Some(1));
            assert_eq!(wait(w, 1), Some(0));
            let later = history(9, n + 1);
            let set = chart(later, 2).unwrap()[0] & 4 != 0;
            let lag = if set { -5_i32 } else { 9 };
            assert_eq!(lag, 2 * (n as i32 + 1) - 9);
            assert_eq!(1 + lag.abs(), if n == 1 { 6 } else { 10 });
        }
    }
}
