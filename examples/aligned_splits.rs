//! Read two histograms on the same ordered support. Only their cuts can be decoded.
#[path = "aligned_splits/census.rs"]
mod census;
#[path = "aligned_splits/views.rs"]
mod views;

use morph::{
    cubic::{CubicStep, Orientation},
    partition::Partition,
    split::{Weights, shares},
};

// Each reader sends one count per bin. Both use one immutable nonnegative frame;
// no access to the point data is required by the decoder below.
fn read<const B: usize>(ends: &[u64; B], points: &[u64]) -> [u64; B] {
    let ruler = Partition::from_ends(ends).unwrap();
    let mut bins = [0; B];
    for &x in points {
        bins[ruler.locate(x).unwrap().0] += 1;
    }
    bins
}

fn cumulative<'a>(ends: &'a [u64], bins: &'a [u64]) -> impl Iterator<Item = (u64, i128)> + 'a {
    ends.iter().zip(bins).scan(0, |sum, (&end, &mass)| {
        *sum += i128::from(mass);
        Some((end, *sum))
    })
}

// Visit each cell between successive measured ends, for counts or signed changes.
fn merge_prefixes(
    left: impl Iterator<Item = (u64, i128)>,
    right: impl Iterator<Item = (u64, i128)>,
    mut visit: impl FnMut(u64, u64, i128),
) -> (u64, i128) {
    let (mut left, mut right) = (left.peekable(), right.peekable());
    let (mut start, mut prior) = (0, 0);
    while let (Some(&l), Some(&r)) = (left.peek(), right.peek()) {
        let (end, sum) = l.min(r);
        if l.0 == end {
            assert_eq!(left.next(), Some((end, sum)));
        }
        if r.0 == end {
            assert_eq!(right.next(), Some((end, sum)));
        }
        visit(start, end, sum - prior);
        (start, prior) = (end, sum);
    }
    assert!(left.next().is_none() && right.next().is_none());
    (start, prior)
}

fn main() {
    // One event changes address 0 -> 8, while the event at 40 stays put.
    let a = std::array::from_fn::<_, 8, _>(|i| 9 * (1 + i as u64));
    let b = std::array::from_fn::<_, 9, _>(|i| 8 * (1 + i as u64));
    let old = [0, 40];
    let new = [8, 40];
    let (oa, na) = (read(&a, &old), read(&a, &new));
    let (ob, nb) = (read(&b, &old), read(&b, &new));
    assert_eq!(oa, na); // The first ruler alone reports no change.
    let delta = |((_, old), (end, new)): ((_, i128), (_, i128))| (end, new - old);
    let left = cumulative(&a, &oa).zip(cumulative(&a, &na)).map(delta);
    let right = cumulative(&b, &ob).zip(cumulative(&b, &nb)).map(delta);
    let last = merge_prefixes(left, right, |start, end, change| {
        if change != 0 {
            println!("[{start},{end}): {change:+} events");
        }
    });
    assert_eq!(last, (72, 0));
    let silent = (read(&a, &[0]), read(&b, &[0])) == (read(&a, &[1]), read(&b, &[1]));
    assert!(silent);
    println!("0 -> 1: both bin counts unchanged: {silent}");

    // Calibrate the physical cuts, not just the child labels. Keep the ends.
    let mut cuts = [0; 2];
    for (index, (name, charge)) in [("golden", 2.), ("plastic", 1.)].into_iter().enumerate() {
        cuts[index] = calibrated(charge, 1)[0];
        for depth in [2, 3, 5] {
            println!("{name} depth {depth}: {:?}", calibrated(charge, depth));
        }
    }
    views::witness(cuts);
    census::witness();
}

/// Bisect `[0,72)` recursively `depth` times by the larger child share of the
/// pump rest at `charge`, keeping every represented end.
fn calibrated(charge: f64, depth: u32) -> Vec<u64> {
    let step = CubicStep::new(charge, Orientation::Forward).unwrap();
    let parts = shares(step.scale());
    let weights = Weights::of(&parts).unwrap();
    let mut ends = vec![72];
    for _ in 0..depth {
        let mut start = 0;
        ends = ends
            .into_iter()
            .flat_map(|stop| {
                let cut = start + weights.ends(stop - start).next().unwrap();
                start = stop;
                [cut, stop]
            })
            .collect();
    }
    ends
}

#[cfg(test)]
mod silent {
    use super::calibrated;

    /// Nonempty cells of the union of rulers on `[0,sites)`, the widest cell,
    /// and the ordered transfers between distinct sites that no ruler sees.
    fn census(sites: u64, rulers: &[&[u64]]) -> [u64; 4] {
        let mut ends: Vec<u64> = rulers.iter().flat_map(|r| r.iter().copied()).collect();
        ends.sort_unstable();
        ends.dedup();
        assert_eq!(ends.last(), Some(&sites));
        let widths: Vec<u64> = ends
            .iter()
            .scan(0, |start, &end| Some(end - std::mem::replace(start, end)))
            .filter(|&w| w > 0)
            .collect();
        let hidden = widths.iter().map(|w| w * (w - 1)).sum();
        let singletons = widths.iter().filter(|&&w| w == 1).count() as u64;
        let widest = *widths.iter().max().unwrap();
        [widths.len() as u64, widest, hidden, singletons]
    }

    fn equal(bins: u64) -> Vec<u64> {
        (1..=bins).map(|i| i * 5040 / bins).collect()
    }

    #[test]
    fn two_equal_rulers_on_5040_sites() {
        let (e7, e8, e9, e10) = (equal(7), equal(8), equal(9), equal(10));
        assert_eq!(census(5040, &[&e8])[..3], [8, 630, 3_170_160][..]);
        assert_eq!(census(5040, &[&e9])[..3], [9, 560, 2_817_360][..]);
        assert_eq!(census(5040, &[&e8, &e9])[..3], [16, 560, 1_994_160][..]);
        assert_eq!(census(5040, &[&e7, &e10])[..3], [16, 504, 1_954_512][..]);
    }

    #[test]
    fn golden_and_plastic_calibrations_on_72_sites() {
        for (depth, golden, plastic, paired, cells, widest) in [
            (2, 1_356, 1_274, 1_028, 7, 23),
            (3, 696, 610, 374, 15, 13),
            (5, 144, 108, 62, 47, 4),
        ] {
            let (g, p) = (calibrated(2., depth), calibrated(1., depth));
            assert_eq!(census(72, &[&g])[2], golden, "depth {depth}");
            assert_eq!(census(72, &[&p])[2], plastic, "depth {depth}");
            let [n, w, hidden, singletons] = census(72, &[&g, &p]);
            assert_eq!([n, w, hidden], [cells, widest, paired], "depth {depth}");
            assert_eq!(g.len() + p.len(), 2 << depth); // paired reads per frame
            if depth == 5 {
                assert_eq!(singletons * (singletons - 1), 702);
            }
        }
    }
}
