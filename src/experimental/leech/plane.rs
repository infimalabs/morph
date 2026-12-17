//! Golden's and plastic's laws read together modulo two, counted
//! exhaustively. Six bits hold a number: bit `3i + j` is the coefficient of
//! `a^i b^j`, where `a² = a + 1` is golden's law and `b³ = b + 1` plastic's.
//! The 63 non-zero numbers turn as one clock under `a + b`. An hour of that
//! clock modulo 21 is a point: `1`, `a` and `a + 1` are one point.
//!
//! Proved here by counting every case: each statement a test asserts.
//! Cited, not proved here: that such a plane is always a clock (Singer,
//! 1938), and that the 24 points and their blocks are the only such system
//! (Witt, 1938).

use super::golay_words;
use std::vec::Vec;

const A: u8 = 1 << 3;
const B: u8 = 1 << 1;
const POINTS: u32 = (1 << 21) - 1;

/// Product of two polynomials in `b` under `b³ = b + 1`.
fn cubic(x: u8, y: u8) -> u8 {
    let mut product = (0..3)
        .filter(|i| y >> i & 1 == 1)
        .fold(0, |sum, i| sum ^ (x << i));
    for degree in [4, 3] {
        if product >> degree & 1 == 1 {
            product ^= 0b1011 << (degree - 3);
        }
    }
    product
}

/// Product of two numbers under both laws.
fn times(x: u8, y: u8) -> u8 {
    let ([x0, x1], [y0, y1]) = ([x & 7, x >> 3], [y & 7, y >> 3]);
    // `a² = a + 1` sends the top product to both places.
    let top = cubic(x1, y1);
    (cubic(x0, y0) ^ top) | ((cubic(x0, y1) ^ cubic(x1, y0) ^ top) << 3)
}

/// The least positive power of `x` that is one.
fn order(x: u8) -> u32 {
    let (mut power, mut count) = (x, 1);
    while power != 1 {
        (power, count) = (times(power, x), count + 1);
    }
    count
}

/// The powers of `a + b` in order, and the point of each non-zero number.
fn clock() -> ([u8; 63], [u32; 64]) {
    let (mut powers, mut point) = ([1; 63], [0; 64]);
    for hour in 1..63 {
        powers[hour] = times(powers[hour - 1], A ^ B);
        point[usize::from(powers[hour])] = hour as u32 % 21;
    }
    (powers, point)
}

/// The lines, each the set of its points: the points of every sum of two
/// numbers after either is multiplied by one of golden's three.
fn lines() -> Vec<u32> {
    let (powers, point) = clock();
    let mut lines = Vec::new();
    for p in 0..21 {
        for q in p + 1..21 {
            let through = [1, A, A ^ 1].iter().fold(1 << p | 1 << q, |line, &scale| {
                line | 1 << point[usize::from(powers[p] ^ times(scale, powers[q]))]
            });
            lines.push(through);
        }
    }
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// The three sets of points that multiplying by plastic's number turns in
/// itself.
fn plastic_sevens() -> [u32; 3] {
    let (powers, point) = clock();
    [0, 1, 2].map(|start| {
        let mut number = powers[start];
        (0..7).fold(0, |seven, _| {
            number = times(number, B);
            seven | 1 << point[usize::from(number)]
        })
    })
}

/// Every set of `size` points whose meeting with each line `fits`.
fn sets(size: u32, lines: &[u32], fits: impl Fn(u32) -> bool) -> Vec<u32> {
    let mut found = Vec::new();
    let mut set = (1_u32 << size) - 1;
    while set <= POINTS {
        if lines.iter().all(|line| fits((set & line).count_ones())) {
            found.push(set);
        }
        // The next set of the same size.
        let low = set & set.wrapping_neg();
        let carried = set + low;
        set = (((carried ^ set) >> 2) / low) | carried;
    }
    found
}

/// Every seven that is itself a plane: each line meets it in one point or
/// in three.
fn sevens(lines: &[u32]) -> Vec<u32> {
    sets(7, lines, |met| met == 1 || met == 3)
}

/// One seven of each kind, two sevens being of one kind when they share
/// an odd number of points.
fn kinds(sevens: &[u32]) -> Vec<u32> {
    let mut kinds: Vec<u32> = Vec::new();
    for &seven in sevens {
        if kinds
            .iter()
            .all(|kind| (seven & kind).count_ones() % 2 == 0)
        {
            kinds.push(seven);
        }
    }
    kinds
}

/// The kind of a seven, or of a six through the kind it meets evenly.
fn kind(set: u32, kinds: &[u32]) -> usize {
    let odd = set.count_ones() % 2;
    let fits = |kind: &u32| (set & kind).count_ones() % 2 == odd;
    assert_eq!(kinds.iter().filter(|kind| fits(kind)).count(), 1);
    kinds.iter().position(fits).unwrap()
}

/// The set of points one hour later.
fn later(set: u32) -> u32 {
    (set << 1 | set >> 20) & POINTS
}

/// The blocks of eight on the 21 points and one added point per kind: a
/// line with all three added points; a six with no three points on a line
/// and the two added points of the other kinds; a seven with the added
/// point of its kind; and the points on exactly one of two lines.
fn blocks() -> Vec<u32> {
    let lines = lines();
    let sevens = sevens(&lines);
    let kinds = kinds(&sevens);
    let added = |kind: usize| 1 << (21 + kind);
    let mut blocks: Vec<u32> = lines.iter().map(|line| line | 7 << 21).collect();
    blocks.extend(
        sets(6, &lines, |met| met <= 2)
            .iter()
            .map(|six| six | (7 << 21 ^ added(kind(*six, &kinds)))),
    );
    blocks.extend(
        sevens
            .iter()
            .map(|seven| seven | added(kind(*seven, &kinds))),
    );
    for (i, first) in lines.iter().enumerate() {
        blocks.extend(lines[i + 1..].iter().map(|second| first ^ second));
    }
    blocks
}

/// How many distinct sets of `size` points lie in some block.
fn covered(blocks: &[u32], size: u32) -> (usize, usize) {
    let mut inside = Vec::new();
    for &block in blocks {
        let mut part = (1_u32 << size) - 1;
        // Every choice of `size` of the block's points, by their places.
        while part < 1 << block.count_ones() {
            let (mut rest, mut chosen) = (block, 0);
            for place in 0..block.count_ones() {
                let point = rest & rest.wrapping_neg();
                rest ^= point;
                if part >> place & 1 == 1 {
                    chosen |= point;
                }
            }
            inside.push(chosen);
            let low = part & part.wrapping_neg();
            let carried = part + low;
            part = (((carried ^ part) >> 2) / low) | carried;
        }
    }
    let listed = inside.len();
    inside.sort_unstable();
    inside.dedup();
    (listed, inside.len())
}

/// How many words of each weight a list of words holds.
fn weights(words: impl Iterator<Item = u32>) -> [u32; 25] {
    let mut weights = [0; 25];
    for word in words {
        weights[word.count_ones() as usize] += 1;
    }
    weights
}

/// The sixteen words of the cyclic code of length seven that `law`
/// generates, each with a parity bit in an eighth place.
fn eight(law: u32) -> [u32; 16] {
    core::array::from_fn(|message| {
        let word = (0..4)
            .filter(|i| message >> i & 1 == 1)
            .fold(0, |word, i| word ^ (law << i));
        word | (word.count_ones() % 2) << 7
    })
}

/// Every `(a + x, b + x, a + b + x)` with `a` and `b` in `code` and `x` in
/// `glue`, as three eights side by side.
fn glued(code: [u32; 16], glue: [u32; 16]) -> impl Iterator<Item = u32> {
    code.into_iter().flat_map(move |a| {
        code.into_iter().flat_map(move |b| {
            glue.into_iter()
                .map(move |x| (a ^ x) | (b ^ x) << 8 | (a ^ b ^ x) << 16)
        })
    })
}

/// Every sum of the blocks, in rising order: the code they span.
fn code() -> Vec<u32> {
    let mut basis: Vec<u32> = Vec::new();
    for mut block in blocks() {
        for &kept in &basis {
            block = block.min(block ^ kept);
        }
        if block != 0 {
            basis.push(block);
        }
    }
    let mut code: Vec<u32> = (0..1_u32 << basis.len())
        .map(|choice| {
            (basis.iter().enumerate())
                .filter(|(at, _)| choice >> at & 1 == 1)
                .fold(0, |sum, (_, word)| sum ^ word)
        })
        .collect();
    code.sort_unstable();
    code
}

/// Is `x / √8` in the Leech lattice written on these 24 points? The rule of
/// `contains_golay_coordinates`, with `code` in place of the cyclic code.
fn in_lattice(x: &[i32; 24], code: &[u32]) -> bool {
    let parity = x[0] & 1;
    let word = (x.iter().enumerate()).fold(0, |word, (at, &v)| word | (v as u32 >> 1 & 1) << at);
    x.iter().all(|v| v & 1 == parity)
        && x.iter().sum::<i32>().rem_euclid(8) == 4 * parity
        && code.binary_search(&word).is_ok()
}

#[test]
fn golden_plus_plastic_turns_all_sixty_three_numbers() {
    assert_eq!(times(A, A), A ^ 1);
    assert_eq!(times(times(B, B), B), B ^ 1);
    assert_eq!([order(A), order(B), order(A ^ B)], [3, 7, 63]);
    // Twenty-one hours of the clock are golden's own number, seven hours
    // are a turn of nine, and plastic's number is six hours on the points.
    let (powers, point) = clock();
    assert_eq!((powers[21], order(powers[7])), (A, 9));
    assert_eq!(point[usize::from(B)], 6);
}

#[test]
fn the_twenty_one_points_are_a_plane_of_shifted_lines() {
    let lines = lines();
    assert_eq!(lines.len(), 21);
    assert!(lines.iter().all(|line| line.count_ones() == 5));
    for p in 0..21 {
        for q in p + 1..21 {
            let pair = 1 << p | 1 << q;
            assert_eq!(lines.iter().filter(|&line| line & pair == pair).count(), 1);
        }
    }
    let line = 1 | 1 << 1 | 1 << 6 | 1 << 8 | 1 << 18;
    let mut shifts: Vec<u32> = core::iter::successors(Some(line), |&line| Some(later(line)))
        .take(21)
        .collect();
    shifts.sort_unstable();
    assert_eq!(lines, shifts);
}

#[test]
fn plastic_cuts_the_plane_into_three_sevens() {
    let (lines, sevens) = (lines(), plastic_sevens());
    // They are the hours that are 0, 1 and 2 modulo 3.
    let thirds = [0, 1, 2].map(|rest| (rest..21).step_by(3).fold(0, |set, hour| set | 1 << hour));
    assert_eq!(sevens, thirds);
    for seven in sevens {
        assert_eq!(seven.count_ones(), 7);
        let met = |count| {
            (lines.iter())
                .filter(|&line| (line & seven).count_ones() == count)
                .count()
        };
        assert_eq!([met(3), met(1)], [7, 14]);
    }
}

#[test]
fn the_sevens_have_three_kinds_and_one_hour_turns_the_kinds() {
    let lines = lines();
    let sevens = sevens(&lines);
    let kinds = kinds(&sevens);
    assert_eq!((sevens.len(), kinds.len()), (360, 3));
    let mut sizes = [0; 3];
    for &seven in &sevens {
        sizes[kind(seven, &kinds)] += 1;
        for &other in &sevens {
            let odd = (seven & other).count_ones() % 2 == 1;
            assert_eq!(odd, kind(seven, &kinds) == kind(other, &kinds));
        }
    }
    assert_eq!(sizes, [120; 3]);
    // A six with no three points on a line shares an even number of
    // points with every seven of its kind and an odd number with others.
    for six in sets(6, &lines, |met| met <= 2) {
        for &seven in &sevens {
            let even = (six & seven).count_ones() % 2 == 0;
            assert_eq!(even, kind(six, &kinds) == kind(seven, &kinds));
        }
    }
    let mut plastic = plastic_sevens().map(|seven| kind(seven, &kinds));
    plastic.sort_unstable();
    assert_eq!(plastic, [0, 1, 2]);
    // One hour sends every seven of a kind to the same next kind, and the
    // three kinds go round.
    let next = [0, 1, 2].map(|at| kind(later(kinds[at]), &kinds));
    assert!((sevens.iter()).all(|&seven| kind(later(seven), &kinds) == next[kind(seven, &kinds)]));
    assert!((0..3).all(|at| next[at] != at && next[next[next[at]]] == at));
}

#[test]
fn three_added_points_put_every_five_points_in_one_block() {
    let blocks = blocks();
    assert_eq!(blocks.len(), 21 + 168 + 360 + 210);
    assert!(blocks.iter().all(|block| block.count_ones() == 8));
    for seven in plastic_sevens() {
        assert!(blocks.iter().any(|block| block & POINTS == seven));
    }
    // 42,504 is every choice of five among 24 points.
    assert_eq!(covered(&blocks, 5), (42_504, 42_504));
    // Without the last added point: 8,855 is every choice of four among 23.
    let sevens: Vec<u32> = (blocks.iter())
        .filter(|&block| block >> 23 == 1)
        .map(|block| block ^ 1 << 23)
        .collect();
    assert_eq!(sevens.len(), 253);
    assert_eq!(covered(&sevens, 4), (8_855, 8_855));
}

#[test]
fn one_hour_turns_the_added_points_and_carries_blocks_to_blocks() {
    let kinds = kinds(&sevens(&lines()));
    let next = [0, 1, 2].map(|at| kind(later(kinds[at]), &kinds));
    let mut blocks = blocks();
    // The points an hour later, each added point going with its kind.
    let mut turned: Vec<u32> = (blocks.iter())
        .map(|&block| {
            (0..3)
                .filter(|at| block >> (21 + at) & 1 == 1)
                .fold(later(block & POINTS), |moved, at| {
                    moved | 1 << (21 + next[at])
                })
        })
        .collect();
    blocks.sort_unstable();
    turned.sort_unstable();
    assert_eq!(turned, blocks);
}

#[test]
fn plastics_sevens_are_the_first_golay_trio_in_turyn_coordinates() {
    // One marking, not a unique one. Order the three octads so that
    // paired words have generator 1101 and diagonal words have 1011.
    let cyclic = [
        [0, 1, 5, 7, 6, 11, 23, 9],
        [2, 13, 3, 17, 8, 4, 14, 16],
        [19, 22, 20, 21, 15, 18, 10, 12],
    ];
    let trio = super::Trio::first();
    let mask = |row: [usize; 8]| row.into_iter().fold(0_u32, |sum, i| sum | 1 << i);
    assert_eq!(cyclic.map(mask), trio.octads());

    // Each row starts seven hours after the previous one. Multiplication
    // by b advances its first seven entries and fixes its kind point.
    let kinds = kinds(&sevens(&lines()));
    let (powers, point) = clock();
    let sevens = plastic_sevens();
    let mut plane = [[0; 8]; 3];
    for (i, row) in plane.iter_mut().enumerate() {
        for (j, hour) in row[..7].iter_mut().enumerate() {
            *hour = (7 * i + 6 * j) % 21;
        }
        row[7] = 21 + kind(sevens[i], &kinds);
        for j in 0..7 {
            let next = times(powers[row[j]], B);
            assert_eq!(point[usize::from(next)] as usize, row[(j + 1) % 7]);
        }
    }
    let eights = plane.map(mask);
    assert_eq!(eights.map(|row| row & POINTS), sevens);
    assert_eq!(eights[0] | eights[1] | eights[2], (1 << 24) - 1);

    // All 16³ words are distinct: XOR the rows to recover the glue.
    // Twice a support bit contributes 4/8 to its block's squared length.
    let code = code();
    assert_eq!(code.len(), 4096);
    for word in glued(eight(0b1101), eight(0b1011)) {
        let mut support = 0_u32;
        let mut x = [0; 24];
        for i in 0..3 {
            for j in 0..8 {
                let bit = word >> (8 * i + j) & 1;
                support |= bit << plane[i][j];
                x[cyclic[i][j]] = 2 * bit as i32;
            }
        }
        assert!(code.binary_search(&support).is_ok());
        assert!(super::contains_golay_coordinates(&x));
        let energies = eights.map(|row| (support & row).count_ones() as u8 / 2);
        assert_eq!(trio.read(&x), Some(energies));
    }
}

#[test]
fn three_eights_of_plastics_clock_glued_by_its_reversal_have_the_golay_weights() {
    // Modulo two plastic's law is x³ + x + 1. Its reversal x³ + x² + 1 is
    // also the heptagon's law modulo two.
    let (plastic, reversed) = (eight(0b1011), eight(0b1101));
    assert_eq!(weights(glued(plastic, reversed)), weights(golay_words()));
    assert_eq!(weights(glued(reversed, plastic)), weights(golay_words()));
    // Glued by its own code, words of weight four appear.
    assert_eq!(weights(glued(plastic, plastic))[4], 42);
}

#[test]
fn the_turn_of_twenty_one_fixes_a_plane_of_discriminant_minus_seven() {
    let code = code();
    for s in -15..=15_i32 {
        for t in -70..=70_i32 {
            // What one hour of the clock fixes: `s` on the 21 points and `t`
            // on the three added ones.
            let mut fixed = [s; 24];
            fixed[21..].fill(t);
            let fits = (t - 5 * s).rem_euclid(8) == 0;
            assert_eq!(in_lattice(&fixed, &code), fits);
            if fits {
                let (x, y) = ((5 * s - t) / 8, (3 * s + t) / 8);
                assert_eq!((x + y, 5 * y - 3 * x), (s, t));
                // Eight times the squared length.
                assert_eq!(21 * s * s + 3 * t * t, 8 * 6 * (x * x - x * y + 2 * y * y));
            }
        }
    }
}

#[test]
fn six_hours_fix_six_directions_and_distinguish_the_two_binary_cubics() {
    let code = code();
    let sevens = plastic_sevens();
    let turn = |w: u32| (w & !POINTS) | (0..6).fold(w & POINTS, |v, _| later(v));
    let (mut moving, mut plastic, mut reverse) = (0, 0, 0);
    for &w in &code {
        let b = turn(w);
        assert!(code.binary_search(&b).is_ok());
        if w & !POINTS == 0 {
            assert!(sevens.iter().all(|s| (w & s).count_ones() % 2 == 0));
            moving += 1;
            let b2 = turn(b);
            let b3 = turn(b2);
            plastic += i32::from(b3 ^ b == w);
            reverse += i32::from(b3 ^ b2 == w);
        }
    }
    assert_eq!([moving, plastic, reverse], [1 << 9, 1 << 6, 1 << 3]);

    // All six orbit values mod eight: one common parity, two more bits each.
    let mut fixed = 0;
    for bits in 0..1 << 13 {
        let x = core::array::from_fn(|i| {
            let orbit = if i < 21 { i % 3 } else { i - 18 };
            (bits & 1) + 2 * ((bits >> (2 * orbit + 1)) & 3)
        });
        fixed += i32::from(in_lattice(&x, &code));
    }
    assert_eq!(fixed * (1 << 9), 8_i32.pow(6));

    // A shortest pair across the cut generates each residue separately.
    for (i, seven) in sevens.into_iter().enumerate() {
        let mut x = [0; 24];
        x[i] = 4;
        x[21] = -4;
        assert!(in_lattice(&x, &code));
        let mut sum = [0; 24];
        for hour in 0..7 {
            sum[(i + 6 * hour) % 21] += 4;
            sum[21] -= 4;
        }
        assert!(in_lattice(&sum, &code));
        for (j, entry) in sum.into_iter().enumerate() {
            assert_eq!(entry % 7 != 0, seven >> j & 1 != 0);
        }
    }
}
