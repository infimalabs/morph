// Count affordable prefixes, including the empty one, grouped by dear letters.
// Callers supply 0 < a <= b, cap > 0 and bound cap * (floor(t/a) + 1).
// For joint_cut both factors are at most n - 1; checkout witnesses using
// larger caps bound the smaller binomial tops separately.
pub(super) fn rank(t: u128, a: u128, b: u128, cap: u128) -> u128 {
    let mut count = 0;
    for j in 0..=t / b {
        let cheap = (t - j * b) / a;
        count += choose(cheap + j + 1, j + 1, cap - count);
        if count == cap {
            break;
        }
    }
    count
}

fn choose(top: u128, k: u128, cap: u128) -> u128 {
    let k = k.min(top - k);
    let mut value = 1;
    for i in 1..=k {
        // Intermediate coefficients only grow. Cap after exact division.
        value = value * (top - k + i) / i;
        if value >= cap {
            return cap;
        }
    }
    value
}
