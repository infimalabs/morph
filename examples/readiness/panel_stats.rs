//! Paired error estimates for the public hold comparison.

#[derive(Default, Copy, Clone)]
pub(super) struct Estimate {
    pub value: f64,
    pub se: f64,
}

fn moments(values: impl Iterator<Item = f64>) -> (usize, f64) {
    let (mut n, mut mean, mut ss) = (0, 0., 0.);
    for x in values {
        n += 1;
        let d = x - mean;
        mean += d / n as f64;
        ss += d * (x - mean);
    }
    (n, ss)
}
pub(super) fn jackknife(value: f64, deleted: impl Iterator<Item = f64>) -> Estimate {
    let (n, ss) = moments(deleted);
    Estimate {
        value,
        se: (ss * (n - 1) as f64 / n as f64).sqrt(),
    }
}
pub(super) fn pct(top: i64, bottom: i64) -> f64 {
    100. * top as f64 / bottom as f64
}
