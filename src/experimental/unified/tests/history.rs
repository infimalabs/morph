use std::vec::Vec;

/// `T = y³ + A y² + B y + C` over whole `(a, b)`, as `[A, B, C]`.
pub(super) fn whole_trace(a: i128, b: i128) -> [i128; 3] {
    [
        a - b,
        -a * b - a + b - 3,
        -((a + 1) * (a + 1) + (1 - b) * (1 - b)),
    ]
}

/// `y·s` in `Z[y]/T`, coefficients on `(1, y, y²)`.
pub(super) fn times_y([s0, s1, s2]: [i128; 3], [a, b, c]: [i128; 3]) -> [i128; 3] {
    [-c * s2, s0 - b * s2, s1 - a * s2]
}

/// The two-slot history `s_{n+1} = y s_n − s_{n−1}`, from slots 0 and 1.
pub(super) fn folded_history(slots: [[i128; 3]; 2], t: [i128; 3], ticks: usize) -> Vec<[i128; 3]> {
    let mut history = slots.to_vec();
    while history.len() < ticks {
        let [before, now] = [history[history.len() - 2], history[history.len() - 1]];
        let up = times_y(now, t);
        history.push(std::array::from_fn(|i| up[i] - before[i]));
    }
    history
}

/// The algebra trace: the trace of multiplication by `s` on `(1, y, y²)`.
pub(super) fn algebra_trace(s: [i128; 3], t: [i128; 3]) -> i128 {
    let ys = times_y(s, t);
    s[0] + ys[1] + times_y(ys, t)[2]
}

/// `(r(s_n), r(y s_n), r(y² s_n))` from five reads of `r` centered on `n`.
pub(super) fn centered([m2, m1, m0, p1, p2]: [i128; 5]) -> [i128; 3] {
    [m0, m1 + p1, m2 + 2 * m0 + p2]
}

/// `G_{ij} = tr(y^{i+j})`, the trace form of `Z[y]/T` on `(1, y, y²)`.
pub(super) fn trace_gram(t: [i128; 3]) -> [[i128; 3]; 3] {
    let power = |k| (0..k).fold([1, 0, 0], |s, _| times_y(s, t));
    std::array::from_fn(|i| std::array::from_fn(|j| algebra_trace(power(i + j), t)))
}
