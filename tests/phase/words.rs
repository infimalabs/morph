/// Nearest odd turn word of the positive root at a cubic station. Locate the
/// two even grid endpoints by exact polynomial signs; unity wraps to zero.
pub(super) fn word(q: i32, reciprocal: bool) -> u64 {
    if q == 0 {
        return 0;
    }
    const PERIOD: u128 = 1 << 64;
    const BASE: i128 = 1 << 32;
    let negative = |x: u128| {
        let digits = [0, 32, 64].map(|s: u32| ((x >> s) & 0xffff_ffff) as i128);
        // P³ f(x/P), ascending limbs. P = BASE². The largest
        // intermediate is a sum of at most seven 96-bit products.
        let mut coeff = [0_i128; 7];
        coeff[6] = -1;
        for (i, a) in digits.into_iter().enumerate() {
            if !reciprocal {
                coeff[i + 4] -= i128::from(q) * a;
            }
            for (j, b) in digits.into_iter().enumerate() {
                if reciprocal {
                    coeff[i + j + 2] += i128::from(q) * a * b;
                }
                for (k, c) in digits.into_iter().enumerate() {
                    coeff[i + j + k] += a * b * c;
                }
            }
        }
        for i in 0..6 {
            coeff[i + 1] += coeff[i].div_euclid(BASE);
        }
        coeff[6] < 0
    };
    let (mut lo, mut hi) = (0, 3 * PERIOD / 2);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if negative(2 * mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (2 * lo + 1) as u64
}
