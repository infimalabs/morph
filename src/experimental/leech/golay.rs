//! Integral coordinates in the Golay frame, not Wilson's three-block energy
//! frame. [`golay_words`] lists the code, [`shortest_golay_coordinates`] the
//! shortest vectors, and a [`Trio`] splits the coordinates into three blocks
//! of eight and reads a vector's energy in each.

// Generator of the length-23 cyclic binary Golay code, low bit first:
// X^11 + X^9 + X^7 + X^6 + X^5 + X + 1. Bit 23 extends by even parity.
const GENERATOR: u32 = 0xae3;
const LOW_23: u32 = (1 << 23) - 1;

fn is_codeword(word: u32) -> bool {
    let mut remainder = word & LOW_23;
    while remainder >= 1 << 11 {
        remainder ^= GENERATOR << (remainder.ilog2() - 11);
    }
    remainder == 0 && word.count_ones().is_multiple_of(2)
}

/// The generator times the twelve bits of `message`, extended by even parity.
fn encode(message: u32) -> u32 {
    let low = (0..12)
        .filter(|i| message >> i & 1 == 1)
        .fold(0, |v, i| v ^ (GENERATOR << i));
    low | ((low.count_ones() % 2) << 23)
}

/// The 4,096 words of the extended Golay code in this frame, bit `i` for
/// coordinate `i`, in message order: word `m` is the generator polynomial
/// times the twelve bits of `m`, extended by even parity.
///
/// ```
/// use morph::experimental::leech::golay_words;
/// let octads = golay_words().filter(|word| word.count_ones() == 8).count();
/// assert_eq!((golay_words().count(), octads), (4_096, 759));
/// ```
pub fn golay_words() -> impl Iterator<Item = u32> {
    (0..1 << 12).map(encode)
}

/// The 196,560 shortest vectors of the Leech lattice, each once, as the `x`
/// of [`contains_golay_coordinates`]: `Σ x² = 32`, squared length four.
///
/// Three shapes, in this order: 1,104 with two entries `±4`; 97,152 with
/// `±2` on an octad and an even number of minus signs; 98,304 with every
/// entry `±1`, minus on a code word, and then one entry multiplied by `−3`.
/// Nothing is stored: each vector is built as it is asked for.
///
/// ```
/// use morph::experimental::leech::{contains_golay_coordinates, shortest_golay_coordinates};
/// let mut listed = shortest_golay_coordinates();
/// assert!(listed.all(|x| contains_golay_coordinates(&x)));
/// assert_eq!(shortest_golay_coordinates().count(), 196_560);
/// ```
pub fn shortest_golay_coordinates() -> impl Iterator<Item = [i32; 24]> {
    let fours = (0..24).flat_map(|i| {
        (i + 1..24).flat_map(move |j| {
            (0..4).map(move |signs| {
                let mut x = [0; 24];
                x[i] = if signs & 1 == 0 { 4 } else { -4 };
                x[j] = if signs & 2 == 0 { 4 } else { -4 };
                x
            })
        })
    });
    let twos = golay_words()
        .filter(|word| word.count_ones() == 8)
        .flat_map(|octad| {
            (0..1_u32 << 8)
                .filter(|signs| signs.count_ones().is_multiple_of(2))
                .map(move |signs| {
                    let mut x = [0; 24];
                    let mut left = octad;
                    for k in 0..8 {
                        x[left.trailing_zeros() as usize] =
                            if signs >> k & 1 == 0 { 2 } else { -2 };
                        left &= left - 1;
                    }
                    x
                })
        });
    let odd = golay_words().flat_map(|word| {
        (0..24).map(move |i| {
            let mut x = core::array::from_fn(|j| if word >> j & 1 == 0 { 1 } else { -1 });
            x[i] *= -3;
            x
        })
    });
    fours.chain(twos).chain(odd)
}

/// Three octads that share no coordinate: a split of the 24 coordinates into
/// three blocks of eight.
///
/// A signed permutation takes Wilson's three octonion blocks to the ordered
/// octads of [`Trio::first`], preserving each block's energy. See the
/// `signed_wilson_blocks_land_on_the_first_golay_trio` basis check in `pump_entry`.
/// On the shortest shell this gives the census of
/// [`shortest_completions`](super::shortest_completions) even for partial readings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trio([u32; 3]);

impl Trio {
    /// The split on three octads, bit `i` for coordinate `i`, or `None`
    /// unless each is a code word of weight eight and together they cover
    /// all 24 coordinates.
    pub fn new(octads: [u32; 3]) -> Option<Self> {
        let all = octads[0] | octads[1] | octads[2] == (1 << 24) - 1;
        let each = |&octad: &u32| octad.count_ones() == 8 && is_codeword(octad);
        (all && octads.iter().all(each)).then_some(Self(octads))
    }

    /// The first split in message order: the first octad of [`golay_words`],
    /// the first later octad that shares no coordinate with it, and the
    /// eight coordinates left, an octad because the all-ones word is in the
    /// code.
    pub fn first() -> Self {
        let mut octads = golay_words().filter(|word| word.count_ones() == 8);
        let first = octads.next().unwrap_or(0);
        let second = octads.find(|octad| octad & first == 0).unwrap_or(0);
        Self([first, second, !(first | second) & ((1 << 24) - 1)])
    }

    /// The three octads, bit `i` for coordinate `i`.
    pub fn octads(&self) -> [u32; 3] {
        self.0
    }

    /// The energy of `x / √8` in each block, `Σ x² / 8` over its octad, or
    /// `None` when one is not a whole number below 256. The three sum to the
    /// vector's squared length, four on a shortest vector.
    ///
    /// ```
    /// use morph::experimental::leech::Trio;
    /// let trio = Trio::first();
    /// let [first, second, _] = trio.octads().map(|octad| octad.trailing_zeros() as usize);
    /// let mut x = [0; 24];
    /// (x[first], x[second]) = (4, -4);
    /// assert_eq!(trio.read(&x), Some([2, 2, 0]));
    /// ```
    pub fn read(&self, x: &[i32; 24]) -> Option<[u8; 3]> {
        let mut energies = [0; 3];
        for (energy, octad) in energies.iter_mut().zip(self.0) {
            // Eight squared i32 coordinates can sum to 2^65.
            let eightfold: i128 = (0..24)
                .filter(|i| octad >> i & 1 == 1)
                .map(|i| i128::from(x[i]).pow(2))
                .sum();
            *energy = u8::try_from(eightfold / 8)
                .ok()
                .filter(|_| eightfold % 8 == 0)?;
        }
        Some(energies)
    }
}

/// Is `x / √8` in the Leech lattice, in the extended Golay coordinate frame?
/// This tests all three glue conditions, not just the coordinate parities.
/// A true result need not be a shortest vector. Coordinates 0–22 are cyclic
/// polynomial coefficients; coordinate 23 is the even-parity extension.
///
/// ```
/// use morph::experimental::leech::contains_golay_coordinates;
/// let mut x = [0; 24];
/// x[0] = 4;
/// assert!(!contains_golay_coordinates(&x));
/// x[1] = 4;
/// assert!(contains_golay_coordinates(&x));
/// ```
pub fn contains_golay_coordinates(x: &[i32; 24]) -> bool {
    let parity = x[0] & 1;
    let mut sum = 0i64;
    let mut word = 0;
    for (i, &v) in x.iter().enumerate() {
        if v & 1 != parity {
            return false;
        }
        sum += i64::from(v);
        word |= (((v as u32) >> 1) & 1) << i;
    }
    sum.rem_euclid(8) == i64::from(4 * parity) && is_codeword(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn twice_word(w: u32) -> [i32; 24] {
        std::array::from_fn(|i| 2 * ((w >> i) & 1) as i32)
    }

    #[test]
    fn leech_section_splits_at_a_third_turn_but_can_lose_index_five_at_a_quarter() {
        use std::array::from_fn;
        type Point = [i32; 24];
        // Inversion on the projective line over F_23, with infinity last.
        let inverse: [usize; 24] = from_fn(|i| match i {
            0 => 23,
            23 => 0,
            _ => (1..23).find(|j| i * j % 23 == 22).unwrap(),
        });
        let signs = (1..=11).fold(1 << 23, |mask, i| mask | (1 << (i * i % 23)));
        assert_eq!(signs, encode(0b1000_1010));
        for i in 0..12 {
            let word = encode(1 << i);
            let permuted = inverse
                .iter()
                .enumerate()
                .fold(0, |w, (j, &k)| w | (((word >> k) & 1) << j));
            assert!(is_codeword(permuted));
        }

        let quarter = |x: Point| {
            from_fn(|i| {
                let v = x[inverse[i]];
                if signs >> i & 1 == 0 { v } else { -v }
            })
        };
        // Invert after a cyclic shift: i -> -1/(i+1).
        let third = |mut x: Point| {
            x[..23].rotate_right(1);
            from_fn(|i| x[inverse[i]])
        };
        let lift = |x: Point| [-third(third(x))[0], -x[0], -third(x)[0]];
        let five_lift = |x: Point| {
            let h = 2 * x[23] - x[0];
            [h, -2 * x[0] - x[23], -h]
        };
        let step = |[a, b, c]: [i32; 3], extra| [b, c, a + b + extra];
        // A spanning set verifies the graph identities; the last point
        // witnesses all five residue classes through its multiples.
        let mut short = [0; 24];
        short[..2].fill(4);
        for x in (0..24)
            .map(|i| from_fn(|j| 8 * i32::from(i == j)))
            .chain([short])
        {
            assert!(contains_golay_coordinates(&x));
            assert!(contains_golay_coordinates(&third(x)));
            assert!(contains_golay_coordinates(&quarter(x)));
            assert_eq!(third(third(third(x))), x);
            assert_eq!(quarter(quarter(x)), x.map(|v| -v));
            assert_eq!(lift(third(x)), step(lift(x), x[0]));
            assert_eq!(five_lift(quarter(x)), step(five_lift(x), 5 * x[0]));
        }
        let mut x = short;
        for residue in [1, 2, 4, 3, 1] {
            assert_eq!(
                five_lift(x).map(|v| v.rem_euclid(5)),
                [1, 2, 4].map(|v| v * residue % 5)
            );
            x = quarter(x);
        }
    }

    #[test]
    fn four_short_contacts_split_four_null_pairs_beside_negative_eight() {
        use std::array::from_fn;
        type Point = ([i32; 24], [i32; 8]); // Leech numerator, integer part of D₈⁺
        fn pair((x, u): &Point, (y, v): &Point) -> i32 {
            let raw = x.iter().zip(y).map(|(a, b)| a * b).sum::<i32>();
            assert_eq!(raw % 8, 0);
            raw / 8 - u.iter().zip(v).map(|(a, b)| a * b).sum::<i32>()
        }

        let nulls: [Point; 4] = from_fn(|i| {
            let mut x = [0; 24];
            x[2 * i..2 * i + 2].fill(4);
            assert!(contains_golay_coordinates(&x));
            let mut u = [0; 8];
            u[i] = 2;
            (x, u)
        });
        let mates: [Point; 4] = from_fn(|i| {
            let word = golay_words().find(|w| w & 255 == 1 << (2 * i)).unwrap();
            let y = twice_word(word);
            assert!(contains_golay_coordinates(&y));
            (y, [0; 8])
        });
        // Every prefix has a right inverse over Z. The positive Gram is
        // diagonal, so each new contact multiplies the section determinant.
        let mut index = 1;
        for (i, n) in nulls.iter().enumerate() {
            let positive = (n.0, [0; 8]);
            for j in 0..4 {
                let delta = i32::from(i == j);
                assert_eq!(pair(&positive, &nulls[j]), 4 * delta);
                assert_eq!(pair(n, &nulls[j]), 0);
                assert_eq!(pair(n, &mates[j]), delta);
            }
            index *= pair(&positive, n);
            assert_eq!(
                (24 - i - 1, index),
                [(23, 4), (22, 16), (21, 64), (20, 256)][i]
            );
        }
        let mut corrected = mates;
        for (i, (x, u)) in corrected.iter_mut().enumerate() {
            for j in 0..=i {
                let g = pair(&mates[i], &mates[j]);
                let k = if i == j { g / 2 } else { g };
                for (a, b) in x.iter_mut().zip(&nulls[j].0) {
                    *a -= k * b;
                }
                u[j] -= 2 * k;
            }
            assert!(contains_golay_coordinates(x));
            assert_eq!(u.iter().sum::<i32>() % 2, 0);
        }
        for (i, m) in corrected.iter().enumerate() {
            for j in 0..4 {
                assert_eq!(pair(m, &nulls[j]), i32::from(i == j));
                assert_eq!(pair(m, &corrected[j]), 0);
            }
        }
    }

    #[test]
    fn octad_cut_has_256_glue_classes_and_no_norm_two() {
        let octad = encode(1);
        assert_eq!(octad.count_ones(), 8);
        let mut weights = [0; 25];
        let mut sections = [[0u32; 25]; 2];
        for msg in 0..4096 {
            let c = encode(msg);
            assert!(is_codeword(c));
            let weight = c.count_ones() as usize;
            weights[weight] += 1;
            if c & !octad == 0 {
                sections[0][weight] += 1;
            }
            if c & octad == 0 {
                sections[1][weight] += 1;
            }
        }
        assert_eq!(
            [
                weights[0],
                weights[8],
                weights[12],
                weights[16],
                weights[24]
            ],
            [1, 759, 2576, 759, 1]
        );
        // Nonzero Golay residue costs at least 8·2². With zero residue the
        // only norm-two candidates are isolated ±4; the sum congruence forbids them.
        for i in 0..24 {
            for sign in [-1, 1] {
                let mut lone = [0; 24];
                lone[i] = 4 * sign;
                assert!(!contains_golay_coordinates(&lone));
            }
        }
        let mut index = 1;
        for (d, row) in [8u32, 16].into_iter().zip(sections) {
            let words = row.iter().sum::<u32>();
            assert_eq!(words, if d == 8 { 2 } else { 32 });
            let covolume = (1 << (1 + d / 2)) / words;
            assert_eq!(covolume, 16);
            assert_eq!(
                2 * d * (d - 1) + row[8] * 128,
                if d == 8 { 240 } else { 4320 }
            );
            index *= covolume;
        }
        assert_eq!(index, 256);
        let mut crossed = [0; 24];
        crossed[octad.trailing_zeros() as usize] = 4;
        crossed[(!octad).trailing_zeros() as usize] = -4;
        assert!(contains_golay_coordinates(&crossed));
        assert_eq!(crossed.iter().map(|v| v * v).sum::<i32>(), 32);
    }

    #[test]
    fn glue_needs_the_code_the_shift_and_the_sum() {
        // Right sum, weight eight, but flipping a bit of the octad into its
        // complement is distance two from a codeword and not a codeword.
        let octad = encode(1);
        let wrong = octad ^ (1 << octad.trailing_zeros()) ^ (1 << (!octad).trailing_zeros());
        assert!(contains_golay_coordinates(&twice_word(octad)));
        assert!(!contains_golay_coordinates(&twice_word(wrong)));
        let mut odd = [1; 24];
        assert!(!contains_golay_coordinates(&odd));
        odd[0] = -3;
        assert!(contains_golay_coordinates(&odd));
        odd[1] = 0;
        assert!(!contains_golay_coordinates(&odd));
    }

    #[test]
    fn the_listed_shortest_vectors_are_distinct_members_of_squared_length_four() {
        let mut seen = std::collections::HashSet::new();
        let mut largest = [0; 5];
        for x in shortest_golay_coordinates() {
            assert!(contains_golay_coordinates(&x));
            assert_eq!(x.iter().map(|v| v * v).sum::<i32>(), 32);
            largest[x.iter().map(|v| v.unsigned_abs()).max().unwrap() as usize] += 1;
            assert!(seen.insert(x));
        }
        assert_eq!(seen.len(), 196_560);
        assert_eq!(largest, [0, 0, 97_152, 98_304, 1_104]);
        // The listing holds each vector's negative.
        let mut some = shortest_golay_coordinates().step_by(97);
        assert!(some.all(|x| seen.contains(&x.map(|v| -v))));
        assert_eq!(
            golay_words()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            4_096
        );
        assert!(golay_words().all(is_codeword));
    }

    #[test]
    fn octad_energy_rejects_overflow_without_losing_the_last_valid_value() {
        let trio = Trio::first();
        let first = trio.octads()[0];
        let read = |entries: &[i32]| {
            let mut x = [0; 24];
            for (i, &entry) in (0..24).filter(|i| first >> i & 1 == 1).zip(entries) {
                x[i] = entry;
            }
            trio.read(&x)
        };
        assert_eq!(read(&[i32::MIN; 4]), None);
        assert_eq!(read(&[44, 10, 2]), Some([255, 0, 0]));
        assert_eq!(read(&[44, 10, 2, 2, 2]), None);
    }

    #[test]
    fn a_trio_reads_the_census_counted_for_wilsons_blocks() {
        use crate::experimental::leech::shortest_completions;

        let trio = Trio::first();
        let [a, b, c] = trio.octads();
        assert_eq!(Trio::new([a, b, c]), Some(trio));
        assert_eq!((a & b, a & c, b & c, a | b | c), (0, 0, 0, (1 << 24) - 1));
        // An octad twice; then two blocks of eight that are not code words.
        assert_eq!(Trio::new([a, b, b]), None);
        let swap = (1 << a.trailing_zeros()) | (1 << b.trailing_zeros());
        assert_eq!(Trio::new([a ^ swap, b ^ swap, c]), None);

        // How many listed vectors read each energy triple, at `25e + 5f + g`.
        let mut census = [0_u32; 125];
        for x in shortest_golay_coordinates() {
            let [e, f, g] = trio.read(&x).unwrap().map(usize::from);
            assert_eq!(e + f + g, 4);
            census[25 * e + 5 * f + g] += 1;
        }
        // Every reading, each block unread or read as 0 to 4, counts what
        // the counter for Wilson's blocks says.
        let reads = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];
        let fits = |read: Option<u8>, energy: usize| read.is_none_or(|e| usize::from(e) == energy);
        for first in reads {
            for second in reads {
                for third in reads {
                    let listed: u32 = census
                        .iter()
                        .enumerate()
                        .filter(|(at, _)| {
                            fits(first, at / 25) && fits(second, at / 5 % 5) && fits(third, at % 5)
                        })
                        .map(|(_, count)| count)
                        .sum();
                    let reading = [first, second, third];
                    assert_eq!(listed, shortest_completions(reading), "{reading:?}");
                }
            }
        }

        // An energy that is not a whole number, or too large, is not read.
        let mut x = [0; 24];
        x[0] = 1;
        assert_eq!(trio.read(&x), None);
        x[0] = i32::MAX;
        assert_eq!(trio.read(&x), None);
        x[0] = 44;
        assert_eq!(
            trio.read(&x)
                .map(|read| read.iter().map(|&e| u32::from(e)).sum()),
            Some(242_u32)
        );
    }

    /// Coordinates 0 to 22 each moved up one place, 22 to 0; 23 stays.
    fn turned(x: &[i32; 24]) -> [i32; 24] {
        core::array::from_fn(|i| match i {
            0 => x[22],
            23 => x[23],
            _ => x[i - 1],
        })
    }

    #[test]
    fn turn_of_order_23_section_obstruction_returns_without_clearing() {
        let mut forward = [3, 0, 2];
        let mut reverse = [3, -1, 1];
        for _ in 3..=23 {
            let [a, b, c] = forward;
            forward = [b, c, a + b];
            let [a, b, c] = reverse;
            reverse = [b, c, a - c];
        }
        let modulus = forward[2] - reverse[2];
        assert_eq!(modulus, 599);
        let z = 323;
        let defect = |x: &[i32; 24]| x[..23].iter().rev().fold(0, |d, &v| (z * d + v) % modulus);
        let mut x = [0; 24];
        x[0] = 4;
        x[23] = 4;
        assert!(contains_golay_coordinates(&x));
        let initial = defect(&x);
        assert_ne!(initial, 0);
        let mut split = [-x[23]; 3];
        let mut forced = [0; 3];
        for tick in 1..=23 {
            let step = |[a, b, c]: [i32; 3], input| [b, c, a + b + input];
            split = step(split, x[23]);
            forced = step(forced, x[0]);
            let before = defect(&x);
            x = turned(&x);
            assert_eq!(split, [-x[23]; 3]);
            assert_eq!(defect(&x), z * before % modulus);
            assert_eq!(defect(&x) == initial, tick == 23);
        }
        let [a, b, c] = forced;
        assert_eq!((a + z * z * b + z * c) % modulus, initial);
    }

    #[test]
    fn turn_of_order_23_keeps_the_shortest_shell_and_fixes_two_vectors() {
        // A cyclic code word times X is a code word of the same parity.
        for word in golay_words() {
            let low = word & LOW_23;
            let moved = ((low << 1) | (low >> 22)) & LOW_23;
            assert!(is_codeword(moved | (word & (1 << 23))));
        }
        let mut u = [1; 24];
        u[23] = -3;
        // The listing holds each vector once, so two hits are ±u.
        let (mut fixed, mut orbits) = (0, 0);
        for x in shortest_golay_coordinates() {
            let mut y = turned(&x);
            assert!(contains_golay_coordinates(&y));
            assert_eq!(y.iter().map(|v| v * v).sum::<i32>(), 32);
            if y == x {
                assert!(x == u || x == u.map(|v| -v));
                fixed += 1;
                continue;
            }
            // The other 22 turns all differ from `x`, and the 23rd returns.
            // Count the orbit at its least member.
            let mut least = true;
            for _ in 1..23 {
                assert_ne!(y, x);
                least &= x < y;
                y = turned(&y);
            }
            assert_eq!(y, x);
            orbits += usize::from(least);
        }
        assert_eq!((fixed, orbits, fixed + 23 * orbits), (2, 8_546, 196_560));
    }

    #[test]
    fn turn_of_order_23_fixes_a_plane_lattice_of_discriminant_minus_23() {
        const LAST: usize = 300;
        // A fixed vector is (a, …, a, b). At squared length 2n it has
        // 23a² + b² = 16n, so n ≤ 300 needs |a| ≤ 14 and |b| ≤ 69.
        let mut fixed = [0_u32; LAST + 1];
        for a in -15_i32..=15 {
            for b in -70_i32..=70 {
                let mut x = [a; 24];
                x[23] = b;
                let on_plane = (5 * a - b) % 8 == 0;
                assert_eq!(contains_golay_coordinates(&x), on_plane, "{a}, {b}");
                if on_plane {
                    // x = s·(1, …, 1, −3) + t·(1, …, 1, 5).
                    let (s, t) = ((5 * a - b) / 8, (3 * a + b) / 8);
                    assert_eq!((s + t, 5 * t - 3 * s), (a, b));
                    let n = 2 * s * s + s * t + 3 * t * t;
                    assert_eq!(23 * a * a + b * b, 16 * n);
                    if let Some(count) = fixed.get_mut(n as usize) {
                        *count += 1;
                    }
                }
            }
        }
        // 8n = (4s + t)² + 23t² and 12n = (6t + s)² + 23s² bound s and t.
        let mut solutions = [0_u32; LAST + 1];
        for s in -13_i32..=13 {
            for t in -11_i32..=11 {
                let n = (2 * s * s + s * t + 3 * t * t) as usize;
                if let Some(count) = solutions.get_mut(n) {
                    *count += 1;
                }
            }
        }
        assert_eq!(fixed, solutions);
        assert_eq!(fixed[..7], [1, 0, 2, 2, 2, 0, 2]);

        // Modulo 23 the form is twice a square, and 2 ≡ 5² is a square, so
        // it takes no non-residue.
        for s in 0..23_i32 {
            for t in 0..23 {
                let form = 2 * s * s + s * t + 3 * t * t;
                assert_eq!((form - 2 * (s + 6 * t).pow(2)) % 23, 0);
            }
        }
        let residue = |n: usize| (0..23).any(|r| r * r % 23 == n % 23);
        assert_eq!((1..23).filter(|&n| !residue(n)).count(), 11);
        assert!((1..=LAST).all(|n| residue(n) || solutions[n] == 0));
    }

    #[test]
    fn turn_of_order_23_reads_the_roots_of_plastics_law_at_prime_lengths() {
        const LAST: usize = 400;
        // The lattice with roots: whole-number vectors whose parities form a
        // code word, as x/√2. No code word has weight four, so its vectors
        // of squared length two are ±2 in one place.
        let in_code_lattice = |x: &[i32; 24]| {
            is_codeword((0..24).fold(0, |word, i| word | (((x[i] & 1) as u32) << i)))
        };
        assert!(golay_words().all(|word| word.count_ones() != 4));
        // Fixed vectors (a, …, a, b) by squared length 2n: 23a² + b² is 16n
        // in Leech coordinates and 4n in the lattice with roots, so n ≤ 400
        // needs |a| ≤ 16 and |b| ≤ 80.
        let mut leech = [0_u32; LAST + 1];
        let mut code = [0_u32; LAST + 1];
        for a in -17_i32..=17 {
            for b in -81_i32..=81 {
                let mut x = [a; 24];
                x[23] = b;
                let sum = 23 * a * a + b * b;
                if contains_golay_coordinates(&x) {
                    assert_eq!(sum % 16, 0);
                    if let Some(count) = leech.get_mut((sum / 16) as usize) {
                        *count += 1;
                    }
                }
                assert_eq!(in_code_lattice(&x), (a - b) % 2 == 0, "{a}, {b}");
                if in_code_lattice(&x) {
                    assert_eq!(sum % 4, 0);
                    if let Some(count) = code.get_mut((sum / 4) as usize) {
                        *count += 1;
                    }
                }
            }
        }
        // Both forms are positive, and n ≤ 400 keeps |x| and |y| below 21.
        let solutions = |[p, q, r]: [i32; 3]| {
            let mut counts = [0_u32; LAST + 1];
            for x in -21_i32..=21 {
                for y in -21_i32..=21 {
                    let n = (p * x * x + q * x * y + r * y * y) as usize;
                    if let Some(count) = counts.get_mut(n) {
                        *count += 1;
                    }
                }
            }
            counts
        };
        assert_eq!(code, solutions([1, 1, 6]));
        assert_eq!(leech, solutions([2, 1, 3]));

        let prime = |p: usize| {
            (2..p)
                .take_while(|d| d * d <= p)
                .all(|d| !p.is_multiple_of(d))
        };
        let roots =
            |p: usize| (0..p).filter(move |x| (x * x * x + 2 * p - x - 1).is_multiple_of(p));
        let mut tally = [0; 4];
        for p in (2..LAST).filter(|&p| prime(p) && p != 23) {
            let fixed = match roots(p).count() {
                0 => Some((2, 0)),
                1 => Some((0, 0)),
                3 => Some((0, 4)),
                _ => None,
            };
            assert_eq!(Some((leech[p], code[p])), fixed, "prime {p}");
            tally[roots(p).count()] += 1;
        }
        assert_eq!(tally, [27, 40, 0, 10]);
        // 23 divides the discriminant of the law, which has two roots there.
        assert!(roots(23).eq([3, 10]));
        assert_eq!((leech[23], code[23]), (0, 2));
    }
}
