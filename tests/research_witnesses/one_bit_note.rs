//! Four linked sites. A set bit in an outcome denotes a minus sign.

const EVEN: [usize; 8] = [0, 3, 5, 6, 9, 10, 12, 15];
const EXAMPLE: u8 = (1 << 0b0000) | (1 << 0b0011) | (1 << 0b0101) | (1 << 0b0001);
const EVEN_FRAMES: u8 = (1 << 0) | (1 << 3) | (1 << 5) | (1 << 6);
const FLAG_MASS: i32 = 256 / 8;
const CELL_MASS: i32 = 4 * FLAG_MASS;

fn sign(word: usize) -> i32 {
    1 - 2 * (word.count_ones() as i32 % 2)
}

fn flags(left: usize) -> usize {
    let right = ((left << 1) & 15) | (left >> 3);
    left ^ right
}

// Rows indexed by the even setting, columns by the four returned signs.
type Law = [[i32; 16]; 8];

fn link_laws() -> [Law; 8] {
    let mut laws = [[[0; 16]; 8]; 8];
    let signs: [i32; 16] = std::array::from_fn(sign);
    for (i, x) in EVEN.into_iter().enumerate() {
        for (outcome, &parity) in signs.iter().enumerate() {
            // Each link word has amplitude 1/4. Each product bra supplies
            // another 1/4, the outcome signs and -i per Y on a one.
            let mut amplitudes = [[0i32; 2]; 16];
            let mut measured = [0; 16];
            for left in 0..16 {
                let t = flags(left);
                let phase = (left & x).count_ones() as usize % 4;
                let a = signs[left & outcome] * [1, -1, -1, 1][phase];
                amplitudes[t][phase % 2] += a;
                measured[t] += a * a; // read both ports: add probabilities
            }
            for (t, [re, im]) in amplitudes.into_iter().enumerate() {
                assert_eq!(measured[t], 1 + signs[t]);
                let weight = re * re + im * im;
                if signs[t] < 0 {
                    assert_eq!(weight, 0);
                    continue;
                }
                // Prefix XOR reconstructs the representative with first bit 0.
                let p = (t >> 1) ^ (t >> 2) ^ (t >> 3);
                let product = signs[p & x] * [1, -1, 1][x.count_ones() as usize / 2];
                assert_eq!(weight, if parity == product { 4 } else { 0 });
                laws[p][i][outcome] = weight;
            }
        }
    }
    for law in &laws {
        for row in law {
            assert_eq!(row.iter().sum::<i32>(), FLAG_MASS);
        }
    }
    laws
}

fn table(at_x: usize, at_y: usize, setting: usize) -> usize {
    (at_x & !setting) | (at_y & setting)
}

fn check_cell(cell: u8, laws: &[Law; 8]) -> i32 {
    // Four equally likely flag words in a cell: probabilities in 128ths.
    let mut joint = [[0; 16]; 8];
    for (p, law) in laws.iter().enumerate() {
        if cell & (1 << p) != 0 {
            for (total, weight) in joint.iter_mut().flatten().zip(law.iter().flatten()) {
                *total += weight;
            }
        }
    }
    let products = joint.map(|row| {
        row.into_iter()
            .enumerate()
            .map(|(o, w)| sign(o) * w)
            .sum::<i32>()
    });
    // Average over settings, still in 128ths. No fitted coefficients.
    let walsh: [i32; 8] = std::array::from_fn(|u| {
        let sum: i32 = EVEN
            .iter()
            .zip(products)
            .map(|(&x, e)| sign(u & x) * e)
            .sum();
        assert_eq!(sum % 8, 0);
        sum / 8
    });
    let norm: i32 = walsh.iter().map(|w| w.abs()).sum();
    let score = EVEN.map(|x| {
        walsh
            .iter()
            .enumerate()
            .map(|(u, w)| w.signum() * sign(u & x))
            .sum::<i32>()
    });
    let earned: i32 = score.iter().zip(products).map(|(a, b)| a * b).sum();
    assert_eq!(earned, 8 * norm);

    // Local tables may depend on the record, so optimize each cell separately.
    let mut best = i32::MIN;
    for at_x in 0..16 {
        for at_y in 0..16 {
            let total = EVEN
                .iter()
                .zip(score)
                .map(|(&x, s)| s * sign(table(at_x, at_y, x)))
                .sum();
            best = best.max(total);
        }
    }
    assert_eq!(best, 8);
    if norm == CELL_MASS {
        // Pick a signed character, then flip a shared even mask. Check
        // all outcome probabilities, not just their four-way product.
        for (i, x) in EVEN.into_iter().enumerate() {
            let mut simulated = [0; 16];
            for (u, w) in walsh.into_iter().enumerate() {
                for mask in EVEN {
                    let at_x = mask ^ usize::from(w < 0);
                    simulated[table(at_x, at_x ^ u, x)] += w.abs();
                }
            }
            assert_eq!(simulated, joint[i].map(|w| 8 * w));
        }
    }
    norm
}

#[test]
fn one_bit_note_can_keep_or_erase_the_locality_violation() {
    let laws = link_laws();
    let mut counts = [0; 2];
    let mut parities = 0;
    let mut winners = [false; 256];
    // Name the cell containing 0000 first, so complements count only once.
    let partitions = (1..=u8::MAX).step_by(2).filter(|c| c.count_ones() == 4);
    for cell in partitions.clone() {
        let even_count = (cell & EVEN_FRAMES).count_ones();
        let violates = even_count % 2 == 1;
        let expected = CELL_MASS * if violates { 5 } else { 4 } / 4;
        let norm = check_cell(cell, &laws);
        assert_eq!(norm, expected);
        winners[usize::from(cell)] = norm > CELL_MASS;
        assert_eq!(check_cell(!cell, &laws), expected);
        if cell == EXAMPLE {
            assert!(violates);
        }
        for mask in 1..8 {
            if (0..8).all(|p| (cell & (1 << p) != 0) == (sign(flags(p) & mask) > 0)) {
                parities += 1;
                assert!(!violates);
            }
        }
        counts[usize::from(violates)] += 1;
    }
    assert_eq!(parities, 7);
    assert_eq!(counts, [19, 16]);

    // Move the cell, not the measurement axes. Compare with the laws above.
    for start in partitions {
        let mut cell = start;
        let mut hits = 0;
        let d = (0..8)
            .filter(|p| start & (1 << p) != 0)
            .fold(0, |a, p| a ^ p);
        for _ in 0..7 {
            hits += usize::from(winners[usize::from(cell)]);
            let mut next = 0;
            for p in 0..8 {
                let image = ((p << 1) & 7) | (((p >> 2) ^ (p >> 1)) & 1);
                next |= ((cell >> p) & 1) << image;
            }
            cell = next;
        }
        assert_eq!(cell, start);
        assert_eq!(hits, if d == 0 { 0 } else { 4 });
    }
}
