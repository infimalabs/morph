use morph::split::Weights;

#[derive(Clone, Copy)]
pub(super) struct Costs {
    pub(super) cheap: usize,
    pub(super) dear: usize,
}

/// Normalized branch masses from x^cheap + x^dear = 1.
pub(super) fn branch_masses(c: Costs) -> [f64; 2] {
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..64 {
        let x = (lo + hi) / 2.0;
        if x.powi(c.cheap as i32) + x.powi(c.dear as i32) > 1.0 {
            hi = x;
        } else {
            lo = x;
        }
    }
    let a = lo.powi(c.cheap as i32);
    let b = lo.powi(c.dear as i32);
    [a / (a + b), b / (a + b)]
}

/// Cut at the nearest whole number to the cheap share of the range.
pub(super) fn share_rule(parts: [f64; 2]) -> impl Fn(usize) -> usize {
    move |n| {
        let end = Weights::of(&parts).and_then(|w| w.ends(n as u64).next());
        (end.unwrap() as usize).clamp(1, n - 1)
    }
}

pub(super) fn halving(n: usize) -> usize {
    n.div_ceil(2)
}
