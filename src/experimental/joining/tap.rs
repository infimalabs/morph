//! Read one integer from two taps of the short joining law, `s[t] = s[t-2] + s[t-3]`.
//!
//! Port `i` lies `i + 1` ticks from the target. For [`Direction::Next`],
//! ports run from newest to oldest *before* the target. For [`Direction::Previous`],
//! they run from earliest to latest *after* it. Only availability is consulted
//! to pick a route; no values move and no history is stored. A private change
//! to the recurrence or a silently wrong tap is not detectable with two reads.
//!
//! ```
//! use morph::experimental::joining::tap::Direction;
//!
//! // Later values at offsets +1 through +5. The +1 tap is unavailable.
//! let later = [2, 3, 3, 5, 6];
//! let route = Direction::Previous.route(0b1_1110).unwrap();
//! assert_eq!(route.ports(), [4, 3]); // read +5 and +4, in that order
//! assert_eq!(route.read(|i| later[i]), Some(1));
//! ```

/// Which side of the five available history positions contains the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Read the next value from earlier values at distances (2,3) or (1,5).
    Next,
    /// Recover the previous value by differences at distances (3,1) or (5,4).
    Previous,
}

impl Direction {
    /// Select the shorter join if available, otherwise the alternate join.
    /// Bit `i` means port `i` is readable; bits above 4 are ignored.
    /// `None` means neither pair is ready; no payload has been requested.
    pub fn route(self, available: u8) -> Option<Route> {
        let pairs = match self {
            Self::Next => [[1, 2], [0, 4]],
            Self::Previous => [[2, 0], [4, 3]],
        };
        pairs.into_iter().find_map(|ports: [u8; 2]| {
            let required = (1 << ports[0]) | (1 << ports[1]);
            (available & required == required).then_some(Route { ports, dir: self })
        })
    }
}

/// Two selected ports, with their operation. Valid for the advertised frame only.
#[derive(Clone, Copy, Debug)]
pub struct Route {
    ports: [u8; 2],
    dir: Direction,
}

impl Route {
    /// Zero-based indices in operand order, known before requesting either value.
    pub fn ports(self) -> [usize; 2] {
        self.ports.map(usize::from)
    }

    /// Read both selected ports once from the same frame. `None` means the
    /// signed result does not fit in `i64`; no third port or fallback is read.
    pub fn read(self, mut get: impl FnMut(usize) -> i64) -> Option<i64> {
        let [a, b] = self.ports();
        let left = get(a);
        let right = get(b);
        match self.dir {
            Direction::Next => left.checked_add(right),
            Direction::Previous => left.checked_sub(right),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Direction::{Next, Previous};

    #[test]
    fn all_masks_recover_signed_targets_or_abstain_before_reading() {
        for [a, b, c] in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [-5, 2, -3]] {
            let window = [a, b, c, a + b, b + c, c + a + b];
            for dir in [Next, Previous] {
                let mut served = 0;
                for mask in 0..32 {
                    let mut reads = 0;
                    let result = dir.route(mask).and_then(|route| {
                        route.read(|i| {
                            assert_ne!(mask & (1 << i), 0);
                            reads += 1;
                            window[if dir == Next { 4 - i } else { i + 1 }]
                        })
                    });
                    if let Some(value) = result {
                        assert_eq!(value, if dir == Next { window[5] } else { window[0] });
                        assert_eq!(reads, 2);
                        served += 1;
                    } else {
                        assert_eq!(reads, 0);
                    }
                }
                assert_eq!(served, 14);
            }
        }
    }

    #[test]
    fn signed_limits_do_not_wrap_or_negate_the_right_operand() {
        let forward = Next.route(31).unwrap();
        assert_eq!(forward.read(|i| if i == 1 { i64::MAX } else { 1 }), None);
        let back = Previous.route(31).unwrap();
        assert_eq!(back.read(|i| if i == 2 { i64::MIN } else { 1 }), None);
        assert_eq!(back.read(|_| i64::MIN), Some(0));
    }

    #[test]
    fn reverse_with_terminal_payload_and_one_rotating_erasure() {
        let start = [-5, 2, -3, -3, -1];
        let mut live = start;
        for _ in 0..40 {
            let [_, b, c, d, e] = live;
            live = [b, c, d, e, c + d];
        }
        for t in 0..40 {
            let mask = 31 ^ (1 << (t % 5));
            let older = Previous.route(mask).unwrap().read(|i| live[i]).unwrap();
            let [a, b, c, d, _] = live;
            live = [older, a, b, c, d];
        }
        assert_eq!(live, start);
    }
}
