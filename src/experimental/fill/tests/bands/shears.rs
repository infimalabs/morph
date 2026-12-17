//! Three powers clocks in one ring, alone and in fixed combinations.
//! The combinations select whole library dots, never individual shares.

use super::{Cover, Point, Reading, squared};
use crate::cover;
use std::{println, thread, vec::Vec};

#[derive(Clone, Copy, Debug)]
enum Deal {
    Seven,
    Fourteen,
    Reversed,
    Parity,
    Valuation,
    Order,
    Height,
}

impl Deal {
    /// Which indices use the 14-gon, or, for the splice, which height ranks.
    fn fourteen(self, i: usize, n: usize) -> bool {
        match self {
            Self::Seven | Self::Reversed => false,
            Self::Fourteen => true,
            Self::Parity => i % 2 == 1,
            Self::Valuation => i != 0 && i.trailing_zeros() % 2 == 1,
            Self::Order => i >= n / 2,
            Self::Height => (n / 20..n - n / 20).contains(&i),
        }
    }

    fn read(self, n: usize, clocks: [cover::Powers<3>; 3]) -> ([Reading; 3], usize, f64) {
        let [seven, fourteen, reversed] = clocks;
        let first = if matches!(self, Self::Reversed) {
            reversed
        } else {
            seven
        };
        let shares: Vec<Point> = if matches!(self, Self::Height) {
            // Rank each deal independently. The two cap counts need not
            // agree at a fixed height, but the two cuts by rank always do.
            let by_height = |clock: cover::Powers<3>| {
                let mut dots: Vec<_> = (0..n as u64).map(|i| clock.dot(i, n as u64)).collect();
                dots.sort_unstable_by(|a, b| a[1].total_cmp(&b[1]));
                dots
            };
            let mut dots = by_height(fourteen);
            let caps = by_height(seven);
            let edge = n / 20;
            dots[..edge].copy_from_slice(&caps[..edge]);
            dots[n - edge..].copy_from_slice(&caps[n - edge..]);
            dots
        } else {
            (0..n)
                .map(|i| {
                    let clock = if self.fourteen(i, n) { fourteen } else { first };
                    clock.dot(i as u64, n as u64)
                })
                .collect()
        };
        let cover = Cover::new(&shares);
        let mut mixed = 0;
        let mut least = f64::INFINITY;
        let bands = cover.measure(|i, j| {
            if self.fourteen(i, n) != self.fourteen(j, n) {
                let distance = squared(cover.points[i], cover.points[j]);
                mixed += usize::from(distance < (0.75 * cover.spacing).powi(2));
                least = least.min(distance);
            }
        });
        (bands, mixed, least.sqrt() / cover.spacing)
    }
}

#[test]
#[ignore = "measures the three shears and their alternations through a million dots"]
fn the_three_shears_alone_and_together() {
    use Deal::*;
    let clocks = [[-1, -2, 1], [1, -2, -1], [1, -1, -2]].map(|law| cover::powers(law).unwrap());
    assert!(cover::powers([-1, -1, 2]).is_none());
    println!("n deal band dots pair crowded median hole sheet");
    let deals = [Seven, Fourteen, Reversed, Parity, Valuation, Order, Height];
    for n in [4096, 100_000, 131_072, 262_144, 1_000_000] {
        // Bound the number of simultaneous million-cell reads.
        for batch in deals.chunks(3) {
            thread::scope(|scope| {
                let jobs: Vec<_> = batch
                    .iter()
                    .map(|&deal| (deal, scope.spawn(move || deal.read(n, clocks))))
                    .collect();
                for (deal, job) in jobs {
                    let (rows, mixed, least) = job.join().unwrap();
                    for (band, row) in ["whole", "body", "caps"].into_iter().zip(rows) {
                        println!(
                            "{n} {deal:?} {band} {} {:.6} {} {:.6} {:.6} {:.6}",
                            row.dots, row.pair, row.crowded, row.near, row.hole, row.sheet
                        );
                    }
                    if least.is_finite() {
                        println!("  nearest across laws: {mixed} crowded, closest {least:.6}");
                    }
                }
            });
        }
    }
}
