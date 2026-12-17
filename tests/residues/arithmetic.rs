/// Representation counts of `n < len` by the positive form `[a, b, c]`.
pub(super) fn theta([a, b, c]: [i64; 3], len: usize) -> Vec<i64> {
    let top = len as i64 - 1;
    let reach = (4 * a.max(c) * top / (4 * a * c - b * b)).isqrt() + 1;
    let mut counts = vec![0; len];
    for x in -reach..=reach {
        for y in -reach..=reach {
            let value = a * x * x + b * x * y + c * y * y;
            if value <= top {
                counts[value as usize] += 1;
            }
        }
    }
    counts
}

pub(super) fn is_prime(n: usize) -> bool {
    n > 1
        && (2..)
            .take_while(|d| d * d <= n)
            .all(|d| !n.is_multiple_of(d))
}
