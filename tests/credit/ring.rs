//! Compare exit and timing records on the same fully drained ring trips.
use super::{Credit, Share, queue};
use std::collections::BTreeMap;

struct Trip {
    exit: usize,
    ticks: u64,
    next: usize,
}

// Number classes in first-opening order, so vector equality compares partitions.
fn classes<T: Ord>(keys: impl Iterator<Item = T>) -> Vec<usize> {
    let mut seen = BTreeMap::new();
    keys.map(|key| {
        let next = seen.len();
        *seen.entry(key).or_insert(next)
    })
    .collect()
}

fn refine<T: Ord>(trips: &[Trip], read: impl Fn(&Trip) -> T) -> Vec<usize> {
    let mut old = vec![0; trips.len()];
    loop {
        let next = classes(trips.iter().map(|t| (read(t), old[t.next])));
        if next == old {
            return next;
        }
        old = next;
    }
}

fn count(labels: &[usize]) -> usize {
    labels.iter().max().unwrap() + 1
}

// Each (p,d) is reduced with d a power of two. Index by mixed-radix digits.
fn ring<const N: usize>(sites: [(u64, u64); N]) -> (Vec<Trip>, Vec<usize>) {
    let digits = sites.map(|(_, d)| 64 - d.trailing_zeros());
    let shares = sites.map(|(p, d)| Share::of(p, d - p).unwrap());
    let pack = |r: [u64; N]| {
        r.into_iter()
            .zip(sites)
            .fold(0, |id, (x, (_, d))| id * d + x) as usize
    };
    let mut supply = [0; N];
    supply[0] = 1;
    let size: u64 = sites.iter().map(|&(_, d)| d).product();
    let mut trips = Vec::with_capacity(size as usize);
    let mut bottom = Vec::with_capacity(size as usize);
    for mut id in 0..size {
        let mut r = [0; N];
        for i in (0..N).rev() {
            r[i] = id % sites[i].1;
            id /= sites[i].1;
        }
        let words = std::array::from_fn(|i| Credit::from_bits(r[i] << digits[i]));
        let batch = queue(words, shares, supply, true);
        let trip = Trip {
            exit: batch.exits.iter().position(|&n| n == 1).unwrap(),
            ticks: batch.visits.iter().sum(),
            next: pack(std::array::from_fn(|i| batch.words[i].bits() >> digits[i])),
        };
        // Site i first wraps on visit floor((d-1-r)/p)+1. The earliest
        // such visit wins, independently of the literal queue above.
        let first = (0..N)
            .map(|i| {
                let (p, d) = sites[i];
                i as u64 + 1 + N as u64 * ((d - 1 - r[i]) / p)
            })
            .min()
            .unwrap();
        assert_eq!(trip.ticks, first);
        let laps = (0..N).map(|i| r[i] / sites[i].0).min().unwrap();
        let base = pack(std::array::from_fn(|i| r[i] - laps * sites[i].0));
        bottom.push(base);
        trips.push(trip);
        let t = trips.last().unwrap();
        assert_eq!(t.next, trips[base].next);
        assert_eq!(t.ticks + N as u64 * laps, trips[base].ticks);
    }
    (trips, bottom)
}

fn check<const N: usize>(sites: [(u64, u64); N]) {
    let (trips, bottom) = ring(sites);
    let hidden: u64 = sites.iter().map(|&(p, d)| d - p).product();
    let exits = classes(bottom.iter());
    assert_eq!(count(&exits), trips.len() - hidden as usize);
    let longest = trips.iter().map(|t| t.ticks).max().unwrap();
    for watched in 0..N {
        let paid = |t: &Trip| t.exit == watched;
        assert_eq!(refine(&trips, paid), exits);
        let timed = refine(&trips, |t| (paid(t), t.ticks));
        assert_eq!(count(&timed), trips.len());
        for h in 0..=longest + 1 {
            let (mut below_top, mut above_bottom) = (1, 1);
            for (i, &(p, d)) in sites.iter().enumerate() {
                let visits = h / N as u64 + u64::from((i as u64) < h % N as u64);
                let c = d.saturating_sub(visits * p);
                below_top *= c.min(d - p);
                above_bottom *= c.saturating_sub(p);
            }
            let predicted = classes(bottom.iter().zip(trips.iter().map(|t| t.ticks <= h)));
            let literal = refine(&trips, |t| (paid(t), t.ticks <= h));
            assert_eq!(literal, predicted, "{sites:?}, exit {watched}, h={h}");
            let extra = (below_top - above_bottom) as usize;
            assert_eq!(count(&literal), count(&exits) + extra);
        }
    }
}

#[test]
fn feedback_ring_deadline_partitions() {
    for a in [(1, 2), (1, 4), (3, 4), (3, 8)] {
        for b in [(1, 4), (3, 4), (1, 8)] {
            check([a, b]);
            check([a, b, (1, 2)]);
        }
    }
    check([(1, 8), (1, 8), (1, 4)]);
}

#[test]
fn feedback_ring_deadline_replacement_can_merge() {
    let (trips, _) = ring([(1, 4); 2]);
    let at = |h| refine(&trips, |t| (t.exit == 0, t.ticks <= h));
    let sizes = [0, 1, 2, 4, 6, 8].map(|h| count(&at(h)));
    assert_eq!(sizes, [7, 10, 12, 10, 8, 7]);
    let (early, late) = (at(2), at(4));
    let both = refine(&trips, |t| (t.exit == 0, t.ticks <= 2, t.ticks <= 4));
    assert_eq!(both, classes(early.iter().zip(&late)));
    assert_eq!(count(&both), 15);
    // The diagonal openings (1,1), (2,2), (3,3) take 5, 3, 1 sends.
    assert_eq!([5, 10, 15].map(|i| trips[i].ticks), [5, 3, 1]);
    assert_eq!(early[5], early[10]);
    assert_ne!(late[5], late[10]);
    assert_ne!(early[10], early[15]);
    assert_eq!(late[10], late[15]);
}
