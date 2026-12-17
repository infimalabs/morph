//! Retell one nested address without knowing the sender's choice of cuts.
//!
//! A digit is the time to traverse a binary edge. A pulse marks its last
//! tick. At each level the sender independently chooses either column:
//!
//! ```text
//! cell      short    long    total ticks
//! A           2       11          2
//! B          33       15          6
//! C          32        5          5
//! ```
//!
//! The columns must name the same ordered pieces, including their next
//! orientation. See `docs/research/recursive/renewal.md` for the address
//! convention and the sharp delay. A shared first tick and reliable silence
//! are required. This is a sparse reader, not a validator of unsampled ticks.
//!
//! ```
//! use morph::experimental::joining::address::{Beat, Clock};
//!
//! // B sent short, then A sent long. Report both on the same delayed clock.
//! let mut clock = Clock::default();
//! let mut short = String::new();
//! let mut long = String::new();
//! let mut record = |beat: Beat| {
//!     short.push(if beat.short { '1' } else { '0' });
//!     long.push(if beat.long { '1' } else { '0' });
//! };
//! for tick in b"00100111" {
//!     if let (_, Some(beat)) = clock.tick(|| *tick == b'1') {
//!         record(beat);
//!     }
//! }
//! clock.finish().unwrap().into_iter().flatten().for_each(record);
//! assert_eq!(short, "00100101");
//! assert_eq!(long, "10000111");
//! ```

use crate::experimental::frame::{SixRegister, narrow};
use crate::ring::Plastic;

/// Two simultaneous readings. Choose one column until both pulse, then
/// choose again. Only the common pulses end complete address levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beat {
    /// Edge completion in the (2,3) tree.
    pub short: bool,
    /// Edge completion in the (1,5) tree.
    pub long: bool,
}

/// Start at a common level boundary. Save the entire clock to pause, even
/// at a boundary: up to four ticks may still be due to the receiver.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    elapsed: u8,
    pending: [Option<Beat>; 4],
}

impl Clock {
    /// Advance one tick, sampling the current pulse only at tick 2 and,
    /// if dark, tick 5 of this level. Input is available before emission.
    /// Returns the short pulse **now** and both readings **four ticks ago**
    /// (`None` during the first four ticks). No delay accumulates per level.
    pub fn tick(&mut self, sample: impl FnOnce() -> bool) -> (bool, Option<Beat>) {
        const LONG_ONLY: Option<Beat> = Some(Beat {
            short: false,
            long: true,
        });
        self.elapsed += 1;
        let end = match self.elapsed {
            2 | 5 => {
                let lit = sample();
                // A and B start long with a one-tick edge. Its slot is
                // still in the delay line, even when B is known only at 5.
                if self.elapsed == 2 && lit {
                    self.pending[3] = LONG_ONLY;
                } else if self.elapsed == 5 && !lit {
                    self.pending[0] = LONG_ONLY;
                }
                lit
            }
            6 => true,
            _ => false,
        };
        let short = end || self.elapsed == 3;
        if end {
            self.elapsed = 0;
        }
        let [due, b, c, d] = self.pending;
        self.pending = [b, c, d, Some(Beat { short, long: end })];
        (short, due)
    }

    /// Advance the receiver by the final four ticks. Keep the leading
    /// empty slots if the whole input was shorter than four ticks.
    /// Outer `None` means the sender stopped partway through a level.
    pub fn finish(self) -> Option<[Option<Beat>; 4]> {
        (self.elapsed == 0).then_some(self.pending)
    }
}

/// Recover the starting exclusive ends from the whole width and two
/// `(tick, width)` readings. Count ticks from the same origin, not gaps.
/// The first visit is at 2, 5 or 6. Use the next visit, except after
/// 2 then 5: tick 7 gives no new information, so use 9, 12 or 13.
///
/// `None` if outside this first 13-tick observation window, underdetermined,
/// or incompatible with positive integer pieces. The caller supplies the
/// visit times and checks that the intervening cuts are legal.
///
/// ```
/// use morph::experimental::joining::address::recover_ends;
///
/// // Same initial reading, different totals at the next useful visit.
/// assert_eq!(recover_ends(3329, (2, 1897), (7, 465)), None);
/// assert_eq!(recover_ends(3329, (2, 1897), (9, 265)), Some([1897, 2513, 3329]));
/// assert_eq!(recover_ends(3329, (2, 1897), (9, 267)), Some([1897, 2514, 3329]));
/// ```
pub fn recover_ends(
    total: u64,
    (first, width): (u8, u64),
    (tick, reading): (u8, u64),
) -> Option<[u64; 3]> {
    if !matches!(first, 2 | 5 | 6) || tick <= first || tick > 13 || reading == 0 {
        return None;
    }
    let Plastic([x, z, y]) = solve(first, tick, [total, width, reading].map(i128::from))?;
    (0 < x && x < y && y < z).then_some([x as u64, y as u64, total])
}

// Ends [x,y,z] give the power-basis row [x,z,y]. The last-end reader
// starts at (0,0,1) in end order; pulling it back divides by ρ.
fn solve(first: u8, last: u8, [z, p, q]: [i128; 3]) -> Option<Plastic> {
    let pull = |row, ticks| (0..ticks).try_fold(row, |r: Plastic, _| r.checked_div_rho());
    let at_first = pull(Plastic([0, 0, 1]), first)?;
    let [a, b, c] = at_first.0;
    let [d, e, f] = pull(at_first, last - first)?.0;
    let det = a * e - b * d;
    let p = p - c * z;
    let q = q - f * z;
    let x = p * e - b * q;
    let y = a * q - p * d;
    if det == 0 || x % det != 0 || y % det != 0 {
        return None;
    }
    Some(Plastic([x / det, z, y / det]))
}

/// Recover a separate payload traveling with the point. At the origin
/// and five successive level boundaries read just the coefficient of ρ
/// (`.0[0][1]`). For each elapsed tick apply [`SixRegister::undo_plastic`].
/// Use the ordinary reading at visits 0, 1, 3 and the reading after
/// [`SixRegister::golden_step`] at 2, 4, 5. Do not accumulate golden steps:
/// switch back before visit 3. No knowledge of the next gap is needed.
///
/// Supply the five measured gaps, not absolute times. Returns `None` for
/// invalid gaps, nonintegral answers or an entry outside `i64`. This does
/// not authenticate the schedule or check that a live source kept moving.
///
/// ```
/// use morph::experimental::{frame::SixRegister, joining::address::recover_register};
///
/// // Take the near piece five times. The last reading must be even
/// // when the first five vanish: an odd reply is not an integer state.
/// let gaps = [2; 5];
/// assert_eq!(recover_register(gaps, [0, 0, 0, 0, 0, 1]), None);
/// assert_eq!(recover_register(gaps, [0, 0, 0, 0, 0, 2]),
///            Some(SixRegister([[0, 0, 0], [1, 1, 0]])));
/// ```
pub fn recover_register(drops: [u8; 5], readings: [i64; 6]) -> Option<SixRegister> {
    let [x, y] = sparse_rows(drops, readings.map(i128::from))?;
    Some(SixRegister([narrow(x)?, narrow(y)?]))
}

// One row at visits 0,1,3; the other at 2,4,5. Within each triple the
// clock advances at most 18 ticks. Each pullback at most doubles a
// coefficient, so even two products and 12 rewind steps fit in i128
// for i64 inputs or their six-way traces (magnitude <= 15 * 2^63).
fn sparse_rows(drops: [u8; 5], [p, q, r, s, t, u]: [i128; 6]) -> Option<[[i128; 3]; 2]> {
    if !drops.iter().all(|&d| matches!(d, 2 | 5 | 6)) {
        return None;
    }
    let [a, b, c, d, e] = drops;
    let x = solve(a, a + b + c, [p, q, s])?;
    let y = solve(c + d, c + d + e, [r, t, u])?;
    // Rewind the second setting to the origin before narrowing either row.
    let y = (0..a + b).try_fold(y, |row, _| row.checked_mul_rho())?;
    Some([x.0, y.0])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partition::Partition;

    #[test]
    fn one_port_recovers_each_basis_element_on_every_five_gap_path() {
        for mut path in 0..3_usize.pow(5) {
            let drops = core::array::from_fn(|_| {
                let gap = [2, 5, 6][path % 3];
                path /= 3;
                gap
            });
            for axis in 0..6 {
                let mut entry = SixRegister([[0; 3]; 2]);
                entry.0[axis / 3][axis % 3] = 1;
                let mut source = entry;
                let mut taps = [0; 6];
                let mut traces = [0; 6];
                for i in 0..6 {
                    source = match i {
                        2 | 4 => source.golden_step().unwrap(),
                        3 => source.undo_golden().unwrap(),
                        _ => source,
                    };
                    taps[i] = source.0[0][1];
                    traces[i] = source.total_trace();
                    if let Some(&gap) = drops.get(i) {
                        for _ in 0..gap {
                            source = source.undo_plastic().unwrap();
                        }
                    }
                }
                assert_eq!(recover_register(drops, taps), Some(entry));
                // Trace reads 3x+2y instead of z. Undo this change of
                // cubic sensor, then use the independent golden inverse.
                let [before, after] = sparse_rows(drops, traces).unwrap().map(|[w2, w0, w1]| {
                    let z = (3 * w0 + 7 * w1 - 2 * w2) / 23;
                    let x = 3 * z - w1;
                    let y = (w0 - 3 * x) / 2;
                    assert_eq!([x + 3 * y - z, 3 * x + 2 * y, 3 * z - x], [w2, w0, w1]);
                    [x, z, y].map(|n| i64::try_from(n).unwrap())
                });
                assert_eq!(SixRegister::from_plastic_pair(before, after), Some(entry));
            }
        }
    }

    #[test]
    fn changing_the_lens_is_not_the_same_as_waiting() {
        // X + φY with 2X + Y = 0 has a silent total trace at every
        // plastic tick. A golden move reveals the hidden row.
        let mut source = SixRegister([[1, 0, 0], [-2, 0, 0]]);
        assert_eq!(source.golden_step().unwrap().total_trace(), -15);
        for _ in 0..=30 {
            assert_eq!(source.total_trace(), 0);
            source = source.undo_plastic().unwrap();
        }
    }

    #[test]
    fn the_fifth_sample_changes_the_first_deadline() {
        // B and C under the short rule. No decision, even with every
        // input tick, distinguishes them through tick 4.
        let mut clock = Clock::default();
        let mut reads = 0;
        for tick in 1..=4 {
            let (short, due) = clock.tick(|| {
                reads += 1;
                tick == 3
            });
            assert_eq!(short, tick == 3);
            assert_eq!(due, None);
        }
        assert_eq!(reads, 1);
        let mut other = clock;
        let (short_b, first_b) = clock.tick(|| false);
        let (short_c, first_c) = other.tick(|| true);
        assert!(!short_b && short_c);
        assert!(first_b.unwrap().long);
        assert!(!first_c.unwrap().long);
        assert!(clock.finish().is_none());
        assert!(other.finish().unwrap()[3].unwrap().long);
        assert!(clock.tick(|| unreachable!()).0);
        assert!(clock.finish().unwrap()[3].unwrap().short);
    }

    #[test]
    fn a_single_two_tick_level_still_owes_the_full_delay() {
        let mut clock = Clock::default();
        assert_eq!(clock.tick(|| unreachable!()), (false, None));
        assert_eq!(clock.tick(|| true), (true, None));
        let [None, None, Some(first), Some(end)] = clock.finish().unwrap() else {
            panic!("the receiver must start at tick five");
        };
        assert!(!first.short && first.long);
        assert!(end.short && end.long);
    }

    #[test]
    fn only_the_near_then_far_path_needs_one_more_width() {
        for ends in [[1897, 2513, 3329], [1897, 2514, 3329]] {
            let mut row = ends;
            let mut widths = [0; 14];
            for width in &mut widths {
                let [a, b, c] = row;
                assert!(0 < a && a < b && b < c);
                *width = c as u64;
                row = super::super::short_prev(row).unwrap();
            }
            let read = |tick: u8| (tick, widths[usize::from(tick)]);
            let expected = Some(ends.map(|x| x as u64));
            for first in [2, 5, 6] {
                for gap in [2, 5, 6] {
                    let solve = |tick| recover_ends(widths[0], read(first), read(tick));
                    if (first, gap) == (2, 5) {
                        assert_eq!((read(2), read(7)), ((2, 1897), (7, 465)));
                        assert_eq!(solve(7), None);
                        for next in [2, 5, 6] {
                            assert_eq!(solve(7 + next), expected);
                        }
                    } else {
                        assert_eq!(solve(first + gap), expected);
                    }
                }
            }
        }
        // At tick 9 the unresolved coordinate has coefficient two.
        assert_eq!(recover_ends(3329, (2, 1897), (9, 266)), None);
    }

    // Build the sender independently, locating the dot at each actual
    // binary cut. Stop when the next three positive pieces no longer fit.
    const N: usize = 30;
    type Tape = [bool; N];
    fn trace(p: &[u64; N + 1], mut rank: u64, mut right: bool, policy: u32) -> (Tape, usize, u64) {
        let mut tape = [false; N];
        let mut n = N;
        let mut level = 0;
        while n >= 6 {
            let long = policy >> level & 1 != 0;
            let drops = if long { [1, 5] } else { [2, 3] };
            let mut face = right;
            let start = n;
            for edge in 0..2 {
                let mut costs = drops;
                if face {
                    costs.reverse();
                }
                let ends = [p[n - costs[0]], p[n]];
                let (side, offset) = Partition::from_ends(&ends).unwrap().locate(rank).unwrap();
                rank = offset;
                n -= costs[side];
                tape[N - n - 1] = true;
                face = side == 1;
                if edge == 0 && (face != right) == long {
                    break; // short opens its smaller child, long its larger
                }
            }
            // Only the far outer piece faces away from the wider end.
            right ^= start - n == 5;
            level += 1;
        }
        assert!(rank < p[n]);
        (tape, N - n, rank)
    }

    fn convert(input: &[bool], policy: u32, short: &[bool]) -> Tape {
        let mut output = [false; N];
        let mut clock = Clock::default();
        let mut level = 0;
        let mut next = 0;
        let mut emit = |beat: Beat| {
            output[next] = if policy >> level & 1 == 0 {
                beat.short
            } else {
                beat.long
            };
            next += 1;
            level += usize::from(beat.short && beat.long);
        };
        for (i, &bit) in input.iter().enumerate() {
            let (now, due) = clock.tick(|| bit);
            assert_eq!(now, short[i]);
            assert_eq!(due.is_some(), i >= 4);
            if let Some(beat) = due {
                emit(beat);
            }
        }
        clock.finish().unwrap().into_iter().flatten().for_each(emit);
        assert_eq!(next, input.len());
        output
    }

    #[test]
    fn every_dot_keeps_its_address_through_mixed_clocks_and_back() {
        let mut p = [1; N + 1];
        for n in 3..=N {
            p[n] = p[n - 2] + p[n - 3];
        }
        for rank in 0..p[N] {
            for right in [false, true] {
                let (short, ticks, offset) = trace(&p, rank, right, 0);
                let from = rank as u32 ^ 0x5555;
                let to = !from;
                let (input, end, tail) = trace(&p, rank, right, from);
                assert_eq!((end, tail), (ticks, offset));
                let output = convert(&input[..ticks], to, &short);
                assert_eq!((output, ticks, offset), trace(&p, rank, right, to));
                assert_eq!(convert(&output[..ticks], from, &short), input);
            }
        }
    }
}
