//! Fixed-site interrupted scans: separate coverage from a wave's nodal alias.
use super::{Grid, GridKind, Selector, positions, splitmix};

const SIDE: i32 = 64;
const SLOTS: usize = 64;
const STOPS: [usize; 3] = [8, 16, 32];
const GRID: Grid = Grid {
    name: "scan",
    channels: 8,
    lags: 8,
    kind: GridKind::Plain,
};
type Point = [i32; 2];

#[derive(Clone, Copy)]
enum Layout {
    Golden,
    Reverse,
    Lattice,
    Halton,
}

impl Layout {
    fn axis(self) -> Point {
        match self {
            Self::Golden => [0, 1],
            Self::Reverse => [1, 0],
            Self::Lattice => [-3, 1],
            Self::Halton => [1, 1],
        }
    }

    fn sites(self) -> [Point; SLOTS] {
        let proposal = |i: usize| match self {
            Self::Golden => GRID.map(positions(Selector::GoldenIndependent, i, GRID, 0, None), i),
            Self::Reverse => usize::from((i as u8).reverse_bits() >> 2),
            Self::Lattice => {
                let x = i % 8;
                x * 8 + (3 * x + i / 8) % 8
            }
            Self::Halton => GRID.map(positions(Selector::Halton, i, GRID, 0, None), i),
        };
        let mut seen = 0u64;
        let mut sites = (0..1024).map(proposal).filter(|&i| {
            let bit = 1u64 << i;
            let fresh = seen & bit == 0;
            seen |= bit;
            fresh
        });
        // Duplicated proposals are rejected before capture. Each accepted row
        // purchases one observation at a distinct fixed physical site.
        std::array::from_fn(|_| {
            let i = sites.next().unwrap() as i32;
            [4 + 8 * (i / 8), 4 + 8 * (i % 8)]
        })
    }
}

fn nearest2(c: Point, sites: &[Point]) -> i32 {
    sites
        .iter()
        .map(|s| {
            (0..2)
                .map(|axis| {
                    let d = (s[axis] - c[axis]).abs();
                    d.min(SIDE - d).pow(2)
                })
                .sum()
        })
        .min()
        .unwrap()
}

fn hole(sites: &[Point]) -> i32 {
    (0..SIDE)
        .flat_map(|x| (0..SIDE).map(move |y| nearest2([x, y], sites)))
        .max()
        .unwrap()
}

fn scene(i: usize) -> (Point, i32) {
    // Nothing from this scene block sets the layouts or the stop schedule.
    let k = splitmix(0xde21_a991_60ec_3f0b ^ i as u64);
    (
        [(k & 63) as i32, ((k >> 6) & 63) as i32],
        3 + ((k >> 12) % 9) as i32,
    )
}

fn dot([x, y]: Point, [a, b]: Point) -> i32 {
    x * a + y * b
}

fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

struct Wave {
    axis: Point,
    origin: i32,
    spacing: i32,
    harmonic: i32,
}

impl Wave {
    fn alias(axis: Point, sites: &[Point]) -> Self {
        let origin = dot(axis, sites[0]);
        let spacing = sites
            .iter()
            .fold(SIDE, |g, &s| gcd(g, dot(axis, s) - origin));
        // Smallest odd harmonic above spacing/4, at least 3. Along the
        // normal its wavelength is at most half the 8-unit mount pitch.
        let harmonic = ((spacing / 4) | 1).max(3);
        Self {
            axis,
            origin,
            spacing,
            harmonic,
        }
    }

    fn hits(&self, sites: &[Point], phase_quarters: i32) -> usize {
        // sin(2*pi*r/(4*spacing)) vanishes precisely where 2*r is a
        // multiple of 4*spacing. Test the rational phase, not float noise.
        sites
            .iter()
            .filter(|&&s| {
                let r = 4 * self.harmonic * (dot(self.axis, s) - self.origin)
                    + phase_quarters * self.spacing;
                r.rem_euclid(2 * self.spacing) != 0
            })
            .count()
    }
}

#[test]
fn interrupted_scan_keeps_equal_capture_counts_on_holdouts() {
    let layouts = [
        Layout::Golden,
        Layout::Reverse,
        Layout::Lattice,
        Layout::Halton,
    ];
    let layouts = layouts.map(Layout::sites);
    for (name, sites) in ["golden", "bit reversal", "lattice", "Halton"]
        .into_iter()
        .zip(layouts)
    {
        assert_eq!(hole(&sites), 32); // same full mount lattice, not just same size
        let holes = STOPS.map(|stop| hole(&sites[..stop]));
        let hits: [[usize; 3]; 2] = std::array::from_fn(|block| {
            STOPS.map(|stop| {
                (block * 64..(block + 1) * 64)
                    .filter(|&i| {
                        let (p, radius) = scene(i);
                        nearest2(p, &sites[..stop]) <= radius * radius
                    })
                    .count()
            })
        });
        println!(
            "{name}: worst hole squared {holes:?}; detections out of 64 per holdout block {hits:?}"
        );
        assert!(holes[0] > holes[2] && holes[2] >= 32);
        for h in hits {
            assert!(h[0] > 0 && h[0] < h[2] && h[2] <= 64);
        }
    }
}

#[test]
fn interrupted_scan_distinguishes_dark_alias_and_shifted_field() {
    let layouts = [
        Layout::Golden,
        Layout::Reverse,
        Layout::Lattice,
        Layout::Halton,
    ];
    let sites = layouts.map(Layout::sites);
    let early = sites.each_ref().map(|s| &s[..STOPS[0]]);
    let ordinary = Wave {
        axis: [1, 0],
        origin: 0,
        spacing: SIDE,
        harmonic: 1,
    };
    for (i, layout) in layouts.into_iter().enumerate() {
        let wave = Wave::alias(layout.axis(), early[i]);
        let hits = early.map(|s| wave.hits(s, 0));
        println!(
            "axis {:?}, spacing {}, harmonic {}: resonant detections {hits:?}",
            wave.axis, wave.spacing, wave.harmonic
        );
        assert!(wave.spacing <= 4 * wave.harmonic);
        assert_eq!(hits[i], 0);
        assert_eq!(wave.hits(early[i], 1), STOPS[0]);
        assert_eq!(ordinary.hits(early[i], 0), STOPS[0]);
        if matches!(layout, Layout::Lattice) {
            assert!(hits.iter().any(|&n| n > 0)); // not simply a common mount alias
            assert!(wave.hits(&sites[i][..STOPS[1]], 0) > 0);
        }
    }
}
