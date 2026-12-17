//! Integer bounds for the ideal turns and the last count covered by a site.
//! Products are in base 2^128, most significant limb first for comparisons.
use super::WORD;
use morph::turn;

fn square(x: u128) -> (u128, u128) {
    let (lo, hi) = x.carrying_mul(x, 0);
    (hi, lo)
}

fn cube(x: u128) -> (u128, u128, u128) {
    let (hi, lo) = square(x);
    let (low, carry) = lo.carrying_mul(x, 0);
    let (middle, high) = hi.carrying_mul(x, carry);
    (high, middle, low)
}

// Each predicate is true below the desired root and false above it.
fn floor_root(bits: u32, below: impl Fn(u128) -> bool) -> u128 {
    let mut x = 0;
    for bit in (0..bits).rev() {
        let next = x | (1 << bit);
        if below(next) {
            x = next;
        }
    }
    x
}

// All three fractions x/D exceed 1/2, where D = 2^128. After quotients
// 0 and 1 the Euclidean remainders are x and D-x, both representable.
fn convergents(x: u128) -> impl Iterator<Item = (u128, u128, u128)> {
    assert!(x > 1 << 127);
    let (mut a, mut b) = (x, x.wrapping_neg());
    let (mut p, mut q, mut r, mut s) = (1, 1, 0, 1);
    std::iter::from_fn(move || {
        if b == 0 {
            return None;
        }
        let k = a / b;
        (a, b) = (b, a % b);
        (p, q, r, s) = (k * p + r, k * q + s, p, q);
        Some((k, p, q))
    })
}

pub(super) fn ideal_steps() -> [u128; 3] {
    let (longitude, height) = turn::plastic(1);
    let words = [longitude, height, turn::golden(1)];
    let common = [1_452_156_091, 2_548_356_292, 1_134_903_170];
    std::array::from_fn(|i| {
        // Compare x³ with D³-Dx² or D(D-x)², or x² with D(D-x).
        // The candidates are positive, so the complements fit in two limbs.
        let below = |x: u128| match i {
            0 => {
                let (hi, lo) = square(x);
                cube(x) < (!hi + u128::from(lo == 0), lo.wrapping_neg(), 0)
            }
            1 => {
                let (hi, lo) = square(x.wrapping_neg());
                cube(x) < (hi, lo, 0)
            }
            _ => square(x) < (x.wrapping_neg(), 0),
        };
        let lo = floor_root(128, below);
        assert!(below(lo) && !below(lo + 1));
        let word = u128::from(words[i]) << 64;
        assert!(word.abs_diff(lo) < WORD && word.abs_diff(lo + 1) <= WORD);
        let mut last = (1, 1, 1);
        for ((stored, lower), upper) in convergents(word)
            .zip(convergents(lo))
            .zip(convergents(lo + 1))
        {
            assert_eq!(lower, upper);
            if stored != lower {
                assert_eq!(last.2, common[i]);
                println!("last common {last:?}, next word {stored:?}, next ideal {lower:?}");
                return lo;
            }
            last = stored;
        }
        panic!("no first difference in the certified prefix")
    })
}

#[test]
fn ideal_heights_diverge_at_the_reported_convergents() {
    let [_, plastic, golden] = ideal_steps();
    for (step, after, expected) in [
        (plastic, 2_548_356_292, (5, 7_982_349_095, 14_008_046_151)),
        (golden, 1_134_903_170, (1, 1_134_903_170, 1_836_311_903)),
    ] {
        let next = convergents(step).find(|&(_, _, q)| q > after);
        assert_eq!(next, Some(expected));
    }
}

// Floor of cbrt(4π/3) in units of 2^-80. Machin's identity at 100
// fractional bits. After truncating a term to zero the alternating tail
// is smaller than one unit; each earlier rounding costs at most one.
pub(super) fn spacing() -> u128 {
    fn atan(q: i128) -> (i128, i128) {
        let mut power = (1 << 100) / q;
        let mut sum = 0;
        for i in 0.. {
            let term = power / (2 * i + 1);
            if term == 0 {
                return (sum - i - 1, sum + i + 1);
            }
            sum += if i % 2 == 0 { term } else { -term };
            power /= q * q;
        }
        unreachable!()
    }
    let (a, b) = atan(5);
    let (c, d) = atan(239);
    let root = |v: i128| floor_root(81, |x| cube(x) <= (0, (v as u128) << 12, 0));
    let lo = root(4 * (16 * a - 4 * d) / 3);
    assert_eq!(lo, root(4 * (16 * b - 4 * c) / 3 + 1));
    lo
}

// Floor of a product divided by 2^bits. The largest result is A² in
// units of 2^-80, below 2^110 for i < 2^44.
fn product(x: u128, y: u128, bits: u32) -> u128 {
    let (lo, hi) = x.carrying_mul(y, 0);
    assert!(hi < 1 << bits);
    (hi << (128 - bits)) | (lo >> bits)
}

/// Upper crossing A(1-2g/G) + sqrt(B²-4A²(g/G)(1-g/G)), cubed and
/// floored. Return i for an empty interval; never decide a disputed count.
pub(super) fn last_count(i: u64, g: u128, b: u128) -> u64 {
    const G: u128 = 1 << 53;
    assert!(i < 1 << 44 && g < G / 2);
    // A³ = i+1/2. Shift by 240 fractional bits, including the low limb.
    let n = 2 * u128::from(i) + 1;
    let a = floor_root(95, |x| cube(x) <= (n >> 17, n << 111, 0));
    let z = 4 * g * (G - g);
    let sq = |x| product(x, x, 80);
    let upper = sq(b + 1) + 1;
    let loss = product(sq(a), z, 106);
    if upper < loss {
        return i;
    }
    let sqrt = |v| floor_root(81, |x| square(x) <= (v >> 48, v << 80));
    let count = |x| {
        let (hi, mid, _) = cube(x);
        u64::try_from((hi << 16) | (mid >> 112)).unwrap()
    };
    let right = product(a + 1, G - 2 * g, 53) + 1 + sqrt(upper - loss) + 1;
    let end = count(right);
    if end <= i {
        return i;
    }
    let small = sq(b)
        .checked_sub(product(sq(a + 1) + 1, z, 106) + 1)
        .unwrap();
    let left = product(a, G - 2 * g, 53) + sqrt(small);
    assert_eq!(count(left), end, "ambiguous last count at site {i}");
    end
}
