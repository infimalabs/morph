//! Eight pins on the marked clock. A gap at tick t joins row t mod 3 to
//! column t mod 5. Heights are alternating-signed readings, so each line sums
//! to zero. Only the pins come from the source; the rest are one completion.

use std::sync::LazyLock;

use morph::experimental::icosian::{Icosian, tape};

const ALL: u16 = (1 << 15) - 1;

fn readings(mut clock: Icosian) -> [i64; 15] {
    std::array::from_fn(|_| {
        let y = clock.unit_reading();
        clock = clock.tick().unwrap();
        y
    })
}

// A small launch with both signs, observed zeros and a nonzero forced leaf.
static SOURCE: LazyLock<[i64; 15]> =
    LazyLock::new(|| readings(Icosian::from_unit_readings([1, -1, 1, -1, 1, 0, 0, 0]).unwrap()));

fn signed(t: usize, y: i64) -> i64 {
    if t.is_multiple_of(2) { y } else { -y }
}

/// The missing ticks outside a spanning forest are independent knobs. Each
/// closes exactly one loop through forest edges, never through another knob.
#[derive(Clone, Debug)]
pub struct Puzzle {
    pins: u16,
    free: u16,
    cycles: [u16; 15],
    completion: tape::Repair,
}

impl Default for Puzzle {
    fn default() -> Self {
        // A six-cycle and a leaf at 3. Trading pin 4 for 0 opens the loop.
        Self::new(ALL ^ 0b1110_1111).unwrap()
    }
}

impl Puzzle {
    // The number of free loops depends only on the proposed pin positions.
    // Preview a trade without consulting the unmeasured clock.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn freedoms(pins: u16) -> u32 {
        Self::forest(pins).0.count_ones()
    }

    fn forest(pins: u16) -> (u16, [u16; 15]) {
        let mut component: [usize; 8] = std::array::from_fn(|v| v);
        let mut path = [0u16; 8]; // edges from each vertex to its component root
        let mut free = 0;
        let mut cycles = [0; 15];
        for (t, cycle) in cycles.iter_mut().enumerate().rev() {
            let bit = 1 << t;
            if pins & bit != 0 {
                continue;
            }
            let (r, c) = (t % 3, 3 + t % 5);
            let (a, b) = (component[r], component[c]);
            let bridge = path[r] ^ bit ^ path[c];
            if a == b {
                // The common suffix to the root cancels.
                free |= bit;
                *cycle = bridge;
            } else {
                // Join the two roots, rerouting every path in b to a.
                for v in 0..8 {
                    if component[v] == b {
                        component[v] = a;
                        path[v] ^= bridge;
                    }
                }
            }
        }
        (free, cycles)
    }

    /// Bit t measures tick t. Independent heights start at zero, not at the
    /// (unknown to the decoder) source values.
    pub fn new(pins: u16) -> Option<Self> {
        if pins > ALL || pins.count_ones() != 8 {
            return None;
        }
        let (free, cycles) = Self::forest(pins);
        Some(Self {
            pins,
            free,
            cycles,
            completion: tape::restore(std::array::from_fn(|t| {
                let bit = 1 << t;
                if pins & bit != 0 {
                    Some(SOURCE[t])
                } else {
                    (free & bit != 0).then_some(0)
                }
            }))
            .unwrap(),
        })
    }

    /// Tick masks for measured, independently adjustable and forced posts.
    pub fn pins(&self) -> u16 {
        self.pins
    }

    pub fn free(&self) -> u16 {
        self.free
    }

    pub fn forced(&self) -> u16 {
        ALL & !self.pins & !self.cycles.iter().fold(0, |mask, cycle| mask | cycle)
    }

    /// Posts that change together when t is lifted; zero unless t is free.
    pub fn cycle(&self, t: usize) -> u16 {
        self.cycles[t]
    }

    pub fn height(&self, t: usize) -> i64 {
        signed(t, self.completion.readings[t])
    }

    /// A compatible launch, uniquely determined only when `free() == 0`.
    pub fn state(&self) -> Icosian {
        self.completion.state
    }

    /// A trade takes a fresh measurement, never the proposed height. The
    /// forest changes, so independent heights return to their initial zero.
    pub fn trade(&mut self, pin: usize, gap: usize) -> bool {
        if pin >= 15 || gap >= 15 || self.pins & (1 << pin) == 0 || self.pins & (1 << gap) != 0 {
            return false;
        }
        *self = Self::new(self.pins ^ (1 << pin) ^ (1 << gap)).unwrap();
        true
    }

    /// Set one free signed height, holding the other choices and pins fixed.
    /// The remaining edges form a forest, so the native decoder fills them
    /// uniquely. Even a cut sum of all 15 small words fits the state decoder.
    pub fn lift(&mut self, t: usize, height: i16) -> bool {
        if t >= 15 || self.cycles[t] == 0 {
            return false;
        }
        let mut fixed = std::array::from_fn(|i| {
            ((self.pins | self.free) & (1 << i) != 0).then_some(self.completion.readings[i])
        });
        fixed[t] = Some(signed(t, i64::from(height)));
        self.completion = tape::restore(fixed).unwrap();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquiring_a_tick_tests_the_completion_instead_of_adopting_it() {
        let mut puzzle = Puzzle::default();
        let pins = puzzle.pins();
        assert_eq!(puzzle.forced(), 1 << 3);
        assert_eq!(puzzle.height(3), 1);
        assert!(!puzzle.lift(3, 2));
        assert_eq!(puzzle.cycle(0), 0b1110_0111);
        let ring = [0, 6, 1, 7, 2, 5];
        let before = ring.map(|t| puzzle.height(t));
        assert!(puzzle.lift(0, -1));
        let delta = std::array::from_fn(|i| puzzle.height(ring[i]) - before[i]);
        assert_eq!(delta, [-1, 1, -1, 1, -1, 1]);
        let rival = puzzle.state();
        assert!(puzzle.trade(4, 0));
        assert_eq!(puzzle.free(), 0);
        assert_eq!(puzzle.height(0), 1);
        assert_ne!(puzzle.state(), rival);
        assert_eq!(readings(puzzle.state()), *SOURCE);
        assert!(puzzle.trade(0, 4));
        assert_eq!(puzzle.pins(), pins);
        assert!(puzzle.lift(0, -1));
        assert_eq!(puzzle.state(), rival);
    }

    fn check(puzzle: &Puzzle) {
        let tape = readings(puzzle.state());
        let mut sums = [0; 8];
        for (t, y) in tape.into_iter().enumerate() {
            if puzzle.pins() & (1 << t) != 0 {
                assert_eq!(y, SOURCE[t]);
            }
            let z = puzzle.height(t);
            assert_eq!(z, if t % 2 == 0 { y } else { -y });
            sums[t % 3] += z;
            sums[3 + t % 5] += z;
        }
        assert_eq!(sums, [0; 8]);
    }

    // Independent count: enumerate even subgraphs of these seven gaps.
    // Their binary cycle space has one bit per independent integer lift.
    fn even_subgraphs(gaps: u16) -> (usize, u16) {
        let (mut count, mut moving) = (1, 0); // empty subgraph
        let mut subset = gaps;
        while subset != 0 {
            let mut parity = 0u8;
            for t in 0..15 {
                if subset & (1 << t) != 0 {
                    parity ^= (1 << (t % 3)) | (1 << (3 + t % 5));
                }
            }
            if parity == 0 {
                count += 1;
                moving |= subset;
            }
            subset = (subset - 1) & gaps;
        }
        (count, moving)
    }

    #[test]
    fn every_eight_pin_mask_preserves_the_clock_and_all_free_directions() {
        let (mut masks, mut unique, mut multiple) = (0, 0, 0);
        for pins in (0..=ALL).filter(|m| m.count_ones() == 8) {
            masks += 1;
            let mut puzzle = Puzzle::new(pins).unwrap();
            check(&puzzle);
            let gaps = ALL ^ pins;
            let (count, moving) = even_subgraphs(gaps);
            assert_eq!(count, 1 << puzzle.free().count_ones());
            assert_eq!(puzzle.forced(), gaps ^ moving);
            let observed = std::array::from_fn(|t| (pins & (1 << t) != 0).then_some(SOURCE[t]));
            if puzzle.free() == 0 {
                unique += 1;
                assert_eq!(tape::restore(observed).unwrap().state, puzzle.state());
                continue;
            }
            assert_eq!(tape::restore(observed), Err(tape::Error::Ambiguous));
            multiple += usize::from(puzzle.free().count_ones() > 1);
            for t in 0..15 {
                if puzzle.free() & (1 << t) == 0 {
                    continue;
                }
                let cycle = puzzle.cycle(t);
                assert_eq!(cycle & puzzle.free(), 1 << t);
                let prior = std::array::from_fn::<_, 15, _>(|i| puzzle.height(i));
                assert!(puzzle.lift(t, 1));
                check(&puzzle);
                for (i, old) in prior.into_iter().enumerate() {
                    assert_eq!(
                        (puzzle.height(i) - old).abs(),
                        i64::from(cycle & (1 << i) != 0)
                    );
                }
            }
        }
        assert_eq!((masks, unique), (6435, 2025));
        assert!(multiple > 0);
    }
}
