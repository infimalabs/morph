//! Split a byte forecast into a slower forecast and the bits needed to resume it.
//! See `docs/math/plastic/counters.md` for the count and the proof of minimality.

/// Read the oldest byte every `7 × 2^j` ticks of a known cubic clock.
/// The clock and sampling phase are shared metadata, not part of the code.
/// Arithmetic wraps modulo 256. Nothing here identifies the source law.
///
/// ```
/// use morph::experimental::frame::lap::Lap;
///
/// let fast = Lap::PLASTIC;
/// let slow = fast.doubled();
/// assert_eq!((fast.bits(), slow.bits()), (21, 18));
/// let start = fast.pack([0, 4, 8]).unwrap(); // ticks 0, 7, 14
/// let (even, detail) = fast.split(start).unwrap();
/// assert_eq!(slow.unpack(even), Some([0, 8, 176])); // ticks 0, 14, 28
/// let next = slow.advance(even).unwrap();
/// assert_eq!(slow.unpack(next), Some([8, 176, 120]));
/// // Resume from the checkpoint, not by attaching old bits to a new time.
/// let mut resumed = fast.join(even, detail).unwrap();
/// for _ in 0..2 { resumed = fast.advance(resumed).unwrap(); }
/// assert_eq!(fast.unpack(resumed), Some([8, 60, 176]));
/// assert_eq!(fast.split(resumed), Some((next, 1)));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lap {
    // Traces of the sampled step and its inverse, modulo 256.
    trace: u8,
    inverse: u8,
    shift: u32,
}

impl Lap {
    /// Seven ticks of `(a,b,c) → (b,c,a+b)`.
    pub const PLASTIC: Self = Self {
        trace: 7,
        inverse: 255,
        shift: 1,
    };

    /// Seven ticks of the heptagon clock `(a,b,c) → (b,c,a+2b−c)`.
    pub const CRYSTAL: Self = Self {
        trace: -57i32 as u8,
        inverse: -289i32 as u8,
        shift: 1,
    };

    /// Keep every other sample. At 896 ticks every byte stream is constant.
    pub fn doubled(self) -> Self {
        let square = |t: u8, s: u8| t.wrapping_mul(t).wrapping_sub(2u8.wrapping_mul(s));
        Self {
            trace: square(self.trace, self.inverse),
            inverse: square(self.inverse, self.trace),
            shift: (self.shift + 1).min(8),
        }
    }

    /// Minimum fixed bit width for all possible sampled futures, including now.
    pub fn bits(self) -> u32 {
        8 + (8 - self.shift) + 8u32.saturating_sub(2 * self.shift)
    }

    /// Three consecutive samples at this cadence, oldest first. Reject a
    /// triple outside the image of the clock. Every code below `2^bits` occurs.
    pub fn pack(self, [a, b, c]: [u8; 3]) -> Option<u32> {
        let r = self.shift;
        let d = b.wrapping_sub(a);
        let e = c.wrapping_sub(b).wrapping_sub(d);
        let (d, e) = (u32::from(d), u32::from(e));
        if d.trailing_zeros() < r || e.trailing_zeros() < 2 * r {
            return None;
        }
        Some(u32::from(a) | ((d >> r) << 8) | ((e >> (2 * r)) << (16 - r)))
    }

    /// Decode at the same cadence; the low byte is the current reading.
    pub fn unpack(self, code: u32) -> Option<[u8; 3]> {
        if code >= 1 << self.bits() {
            return None;
        }
        let r = self.shift;
        let a = code as u8;
        let d = ((code >> 8) << r) as u8;
        let e = ((code >> (16 - r)) << (2 * r)) as u8;
        let b = a.wrapping_add(d);
        Some([a, b, b.wrapping_add(d).wrapping_add(e)])
    }

    fn fourth(self, [a, b, c]: [u8; 3]) -> u8 {
        a.wrapping_add(self.trace.wrapping_mul(c))
            .wrapping_sub(self.inverse.wrapping_mul(b))
    }

    /// Advance one sampled step, without reconstructing skipped ticks.
    pub fn advance(self, code: u32) -> Option<u32> {
        let x @ [_, b, c] = self.unpack(code)?;
        self.pack([b, c, self.fourth(x)])
    }

    fn even(self, x @ [a, b, c]: [u8; 3]) -> [u8; 3] {
        [a, c, self.fourth([b, c, self.fourth(x)])]
    }

    /// Return the doubled-cadence code and the high bits of the first
    /// omitted reading. Keep the detail tied to this split's time and law.
    pub fn split(self, code: u32) -> Option<(u32, u8)> {
        let x @ [_, b, _] = self.unpack(code)?;
        let slow = self.doubled();
        let detail = u32::from(b) >> (8 - (self.bits() - slow.bits()));
        Some((slow.pack(self.even(x))?, detail as u8))
    }

    /// Invert [`Self::split`] at the original tick. Reject out-of-range codes
    /// and detail; a different in-range detail selects another valid history.
    pub fn join(self, even: u32, detail: u8) -> Option<u32> {
        let slow = self.doubled();
        let [a, c, fifth] = slow.unpack(even)?;
        let bits = self.bits() - slow.bits();
        if detail >= 1 << bits {
            return None;
        }
        let low = match bits {
            0 => a,
            // Second differences vanish, so 2b = a + c.
            1 => a.wrapping_add(c) >> 1,
            _ => {
                // fifth(b) - fifth(0) = (1 - trace * inverse)b.
                // Strip three zero bits; an odd unit mod 32 has inverse u^7.
                let zero = self.fourth([0, c, self.fourth([a, 0, c])]);
                let unit = 1u8.wrapping_sub(self.trace.wrapping_mul(self.inverse)) >> 3;
                (fifth.wrapping_sub(zero) >> 3).wrapping_mul(unit.wrapping_pow(7)) & 31
            }
        };
        let b = low | (u32::from(detail) << (8 - bits)) as u8;
        self.pack([a, b, c])
    }

    /// Fewest live bytes needed to resume this cadence from a forecast
    /// slowed by `halvings` calls to [`Self::doubled`]. See [`Self::restart`].
    pub fn restart_reads(self, halvings: u32) -> usize {
        if halvings == 0 || self.shift == 8 {
            0
        } else if halvings == 1 || 2 * self.shift >= 8 {
            1
        } else {
            2
        }
    }

    /// Start at a slow checkpoint, then observe the next [`Self::restart_reads`]
    /// consecutive bytes at this faster cadence. Return the fast code **at the
    /// last observation** (the checkpoint if none). Reject a wrong count,
    /// invalid code or observations inconsistent with the slow forecast.
    /// A different compatible history cannot be detected.
    ///
    /// ```
    /// use morph::experimental::frame::lap::Lap;
    /// let fast = Lap::PLASTIC;
    /// let slow = fast.doubled().pack([8, 176, 120]).unwrap(); // ticks 14, 28, 42
    /// assert_eq!(fast.restart_reads(1), 1);
    /// // Read tick 21 to decide whether tick 35 will reach 32.
    /// let alarm = |byte| {
    ///     let now = fast.restart(1, slow, &[byte])?;
    ///     Some(fast.unpack(now)?[2] >= 32)
    /// };
    /// assert_eq!(alarm(60), Some(false)); // 20
    /// assert_eq!(alarm(92), Some(true));  // 52
    /// assert_eq!(alarm(62), None);
    /// ```
    pub fn restart(self, halvings: u32, slow: u32, fresh: &[u8]) -> Option<u32> {
        if fresh.len() != self.restart_reads(halvings) {
            return None;
        }
        let Some(&b) = fresh.first() else {
            return self.unpack(slow).map(|_| slow);
        };
        let a = slow as u8;
        let c = if let Some(&c) = fresh.get(1) {
            c
        } else if 2 * self.shift >= 8 {
            b.wrapping_add(b).wrapping_sub(a)
        } else {
            self.doubled().unpack(slow)?[1]
        };
        let mut reports = [a, b, c];
        let start = self.pack(reports)?;
        // Check the whole slow tape, not just the shared first byte.
        let mut clock = self;
        for _ in 0..halvings.min(8 - self.shift) {
            reports = clock.even(reports);
            clock = clock.doubled();
        }
        if clock.pack(reports)? != slow {
            return None;
        }
        fresh.iter().try_fold(start, |code, _| self.advance(code))
    }
}

#[cfg(test)]
mod tests {
    use super::Lap;

    #[test]
    fn resuming_a_slow_logger_needs_the_original_detail() {
        let fast = Lap::PLASTIC;
        let slow = fast.doubled();
        let even = slow.pack([0, 8, 176]).unwrap();
        let later = slow.advance(even).unwrap();
        for detail in 0..8 {
            let start = fast.join(even, detail).unwrap();
            let mut code = start;
            let tape: [u8; 7] = std::array::from_fn(|_| {
                let byte = code as u8;
                code = fast.advance(code).unwrap();
                byte
            });
            let offset = detail * 32;
            let odd = |b: u8| b.wrapping_add(offset);
            assert_eq!(tape, [0, odd(4), 8, odd(60), 176, odd(20), 120]);
            let resume = fast.advance(fast.advance(start).unwrap()).unwrap();
            assert_eq!(fast.split(resume), Some((later, odd(60) >> 5)));
            assert_eq!(fast.restart(1, later, &[odd(60)]), fast.advance(resume));
            assert_ne!(fast.join(later, detail), Some(resume));
        }
        // Tick 28 again in place of tick 21 cannot supply the missing detail.
        assert_eq!(fast.restart(1, later, &[176]), None);
        assert_eq!(fast.join(even, 8), None);
        assert_eq!(fast.join(1 << slow.bits(), 0), None);
        assert_eq!(fast.pack([0, 1, 2]), None);
        assert_eq!(fast.pack([0, 2, 2]), None);
    }

    #[test]
    fn a_single_read_cannot_separate_two_independent_missing_bits() {
        for mut clock in [Lap::PLASTIC, Lap::CRYSTAL] {
            for r in 1..=7 {
                // This difference vanishes at every even index.
                let hidden = clock.pack([0, 128, 0]).unwrap();
                assert_eq!(clock.split(hidden).unwrap().0, 0);
                assert_eq!(clock.restart(1, 0, &[]), None);
                assert_eq!(clock.restart(1, 0, &[128]), clock.advance(hidden));
                if r <= 3 {
                    // All four tapes are zero every fourth report. At any one
                    // index we can see at most two different values.
                    for b in [0, 128] {
                        for c in [0, 128] {
                            let start = clock.pack([0, b, c]).unwrap();
                            let mut code = start;
                            for byte in [0, b, c, b ^ c] {
                                assert_eq!(code as u8, byte);
                                code = clock.advance(code).unwrap();
                            }
                            assert_eq!(code, start);
                            assert_eq!(clock.restart(2, 0, &[b]), None);
                            let now = clock.restart(2, 0, &[b, c]).unwrap();
                            assert_eq!(clock.unpack(now), Some([c, b ^ c, 0]));
                        }
                    }
                }
                clock = clock.doubled();
            }
            assert_eq!(clock.restart(u32::MAX, 42, &[]), Some(42));
            assert_eq!(clock.restart(1, 256, &[]), None);
            assert_eq!(clock.restart(1, 42, &[42]), None);
        }
    }

    #[test]
    fn each_split_and_restart_matches_individual_wrapping_ticks() {
        for clock in [Lap::PLASTIC, Lap::CRYSTAL] {
            let tick = |[a, b, c]: [u8; 3]| {
                let next = if clock == Lap::PLASTIC {
                    a.wrapping_add(b)
                } else {
                    a.wrapping_add(b).wrapping_add(b).wrapping_sub(c)
                };
                [b, c, next]
            };
            for start in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [241, 178, 255]] {
                let mut x = start;
                let tape: [u8; 896] = core::array::from_fn(|_| {
                    let old = x[0];
                    x = tick(x);
                    old
                });
                assert_eq!(x, start);
                let mut lap = clock;
                for (j, width) in [21, 18, 15, 12, 11, 10, 9, 8, 8].into_iter().enumerate() {
                    assert_eq!(lap.bits(), width);
                    let gap = 7 << j;
                    for i in 0..896 {
                        let sample = |k: usize| tape[(i + k * gap) % 896];
                        let triple = [0, 1, 2].map(sample);
                        let fast = lap.pack(triple).unwrap();
                        assert_eq!(lap.unpack(fast), Some(triple));
                        assert_eq!(lap.advance(fast), lap.pack([1, 2, 3].map(sample)));
                        let (even, detail) = lap.split(fast).unwrap();
                        assert_eq!(lap.doubled().unpack(even), Some([0, 2, 4].map(sample)));
                        assert_eq!(lap.join(even, detail), Some(fast));
                        if i == 895 {
                            // Restart across the period boundary at every rate pair.
                            let mut slow = lap;
                            for k in 0..=8 {
                                let held = slow.pack([0, 1 << k, 2 << k].map(sample)).unwrap();
                                let n = match (j, k) {
                                    (_, 0) | (7.., _) => 0,
                                    (0..=2, 2..) => 2,
                                    _ => 1,
                                };
                                let now = lap.restart(k, held, &triple[1..1 + n]).unwrap();
                                assert_eq!(lap.unpack(now), Some([n, n + 1, n + 2].map(sample)));
                                slow = slow.doubled();
                            }
                        }
                    }
                    lap = lap.doubled();
                }
            }
        }
    }
}
