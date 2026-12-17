//! How evenly two turn coordinates fill a flat unit sheet, and the short
//! steps that line them up in rows.
//!
//! Each source gives index `i < n` a point on the unit square, read flat:
//! opposite edges are not neighbours. `least` and `mean` are the smallest and
//! the average distance from a point to its nearest neighbour, over the
//! hexagonal packing's spacing `sqrt(2 / (sqrt 3 n))`; `hole` is the largest
//! distance from a probe grid of `16 n` cells to its nearest point, over the
//! hexagonal covering radius. 1 is ideal for all three.
//!
//! A source that steps by a fixed pair puts point `i + Δ` at the same offset
//! from point `i` whenever no coordinate wraps in between, so a short offset
//! is repeated by many pairs: those repeats are the rows. The three shortest
//! offsets are listed with their length over the spacing, direction and the
//! number of pairs on the sheet that repeat them.
//!
//! `cargo run --locked --offline --release --example turn_sheet [N ...]`
use morph::cover;
use morph::turn::{golden, plastic};

/// A turn position as a share of the whole, on `[0, 1)`.
fn share(position: u64) -> f64 {
    (position >> 11) as f64 / (1_u64 << 53) as f64
}

/// The nearest odd step to `2^64 · fraction`, rounded as the library rounds
/// its own.
fn step(fraction: f64) -> u64 {
    ((fraction * 2.0_f64.powi(63)).round() as u64) << 1 | 1
}

struct Source {
    name: &'static str,
    /// The steps of each coordinate as turn positions; `None` for arrival,
    /// `(i + 0.5) / n`, and for a source with no fixed step.
    steps: Option<[Option<u64>; 2]>,
    point: fn(u64, u64) -> [f64; 2],
}

fn sources() -> [Source; 6] {
    let (first, second) = plastic(1);
    let control = [step(2.0_f64.sqrt() - 1.0), step(3.0_f64.sqrt() - 1.0)];
    [
        Source {
            name: "plastic pair",
            steps: Some([Some(first), Some(second)]),
            point: |i, _| {
                let (a, b) = plastic(i);
                [share(a), share(b)]
            },
        },
        Source {
            name: "golden + arrival",
            steps: Some([Some(golden(1)), None]),
            point: cover::golden,
        },
        Source {
            name: "golden + plastic 1st",
            steps: Some([Some(golden(1)), Some(first)]),
            point: |i, _| [share(golden(i)), share(plastic(i).0)],
        },
        Source {
            name: "golden + plastic 2nd",
            steps: Some([Some(golden(1)), Some(second)]),
            point: |i, _| [share(golden(i)), share(plastic(i).1)],
        },
        Source {
            name: "sqrt2, sqrt3 control",
            steps: Some(control.map(Some)),
            point: |i, _| {
                let steps = [step(2.0_f64.sqrt() - 1.0), step(3.0_f64.sqrt() - 1.0)];
                steps.map(|k| share(i.wrapping_mul(k)))
            },
        },
        Source {
            name: "random control",
            steps: None,
            point: |i, _| {
                let mix = |mut z: u64| {
                    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                    z ^ (z >> 31)
                };
                let z = (2 * i + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                [share(mix(z)), share(mix(z ^ 0x6A09_E667_F3BC_C909))]
            },
        },
    ]
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Points bucketed on a `side × side` grid of the square.
struct Grid {
    side: usize,
    cells: Vec<Vec<[f64; 2]>>,
}

impl Grid {
    fn new(points: &[[f64; 2]]) -> Self {
        let side = (points.len() as f64).sqrt().ceil() as usize;
        let mut cells = vec![Vec::new(); side * side];
        for &p in points {
            cells[Self::cell(side, p[1]) * side + Self::cell(side, p[0])].push(p);
        }
        Self { side, cells }
    }

    fn cell(side: usize, share: f64) -> usize {
        ((share * side as f64) as usize).min(side - 1)
    }

    /// The distance from `at` to the nearest point other than `at` itself.
    fn nearest(&self, at: [f64; 2]) -> f64 {
        let side = self.side as isize;
        let [cx, cy] = at.map(|s| Self::cell(self.side, s) as isize);
        let mut best = f64::INFINITY;
        for ring in 0..side {
            // Every point outside the rings searched is at least `ring - 1`
            // cells away.
            if best <= (ring - 1).max(0) as f64 / side as f64 {
                break;
            }
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    let (x, y) = (cx + dx, cy + dy);
                    if dx.abs().max(dy.abs()) != ring
                        || !(0..side).contains(&x)
                        || !(0..side).contains(&y)
                    {
                        continue;
                    }
                    for &p in &self.cells[(y * side + x) as usize] {
                        let d = distance(at, p);
                        if d > 0.0 && d < best {
                            best = d;
                        }
                    }
                }
            }
        }
        best
    }
}

/// The shortest offsets `Δ` indices apart, from the steps alone: each turn
/// coordinate by its nearest wrap, arrival by `Δ / n`.
fn rows(steps: [Option<u64>; 2], points: &[[f64; 2]], spacing: f64) -> String {
    let n = points.len();
    let mut short: Vec<(f64, usize, [f64; 2])> = (1..n)
        .map(|delta| {
            let v = steps.map(|k| match k {
                Some(k) => {
                    let s = share((delta as u64).wrapping_mul(k));
                    if s < 0.5 { s } else { s - 1.0 }
                }
                None => delta as f64 / n as f64,
            });
            (v[0].hypot(v[1]), delta, v)
        })
        .collect();
    short.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut text = String::new();
    for &(len, delta, v) in short.iter().take(3) {
        let repeats = (0..n - delta)
            .filter(|&i| {
                let [p, q] = [points[i], points[i + delta]];
                (q[0] - p[0] - v[0]).abs() < 1e-9 && (q[1] - p[1] - v[1]).abs() < 1e-9
            })
            .count();
        text += &format!(
            "  Δ={delta} {:.3} at {:.0}° ×{repeats}",
            len / spacing,
            v[1].atan2(v[0]).to_degrees().rem_euclid(180.0),
        );
    }
    text
}

fn report(source: &Source, n: u64) {
    let points: Vec<[f64; 2]> = (0..n).map(|i| (source.point)(i, n)).collect();
    let grid = Grid::new(&points);
    let spacing = (2.0 / (3.0_f64.sqrt() * n as f64)).sqrt();
    let near: Vec<f64> = points.iter().map(|&p| grid.nearest(p)).collect();
    let least = near.iter().copied().fold(f64::INFINITY, f64::min);
    let mean = near.iter().sum::<f64>() / n as f64;
    let probes = (4.0 * (n as f64).sqrt()).ceil() as u64;
    let mut hole = 0.0_f64;
    for y in 0..probes {
        for x in 0..probes {
            let at = [x, y].map(|c| (c as f64 + 0.5) / probes as f64);
            hole = hole.max(grid.nearest(at));
        }
    }
    let rows = source
        .steps
        .map(|steps| rows(steps, &points, spacing))
        .unwrap_or_default();
    println!(
        "{:>20} {n:>6}  least {:.3}  mean {:.3}  hole {:.3}{rows}",
        source.name,
        least / spacing,
        mean / spacing,
        hole / (spacing / 3.0_f64.sqrt()),
    );
}

fn main() {
    let counts: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().expect("a count"))
        .collect();
    let counts = if counts.is_empty() {
        vec![1_000, 10_000, 10_946, 100_000]
    } else {
        counts
    };
    for &n in &counts {
        for source in &sources() {
            report(source, n);
        }
        println!();
    }
}
