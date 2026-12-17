//! Ordinary full-budget split by the caller's weights; no demand or queue model.
use morph::split::Weights;

pub(crate) fn fill<const N: usize>(n: u64, weights: [u64; N]) -> [u64; N] {
    let weights = weights.map(|x| x as f64);
    let Some(parts) = Weights::of(&weights) else {
        return [0; N];
    };
    let mut ends = parts.ends(n);
    let mut previous = 0;
    std::array::from_fn(|_| {
        let end = ends.next().unwrap();
        let w = end - previous;
        previous = end;
        w
    })
}
