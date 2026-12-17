//! The two distances for a settled disk, sphere, ball, square or cylinder,
//! measured from its drawn centres.

use super::{Chain, STRIDE, Source, bend, fill};
use core::f64::consts::TAU;
use core::fmt;

#[derive(Debug, PartialEq)]
pub(crate) struct Placement {
    pub chart: bend::Chart,
    pub aligned: bool,
    pub source: Source,
    /// Golden can reach the same resting chart by powers or by its ray deal.
    pub rays: bool,
    pub count: u64,
    pub chain: Chain,
    pub warp: f64,
}

#[derive(Debug)]
pub(crate) struct Spacing {
    pub placement: Placement,
    pub status: Status,
}

/// A new placement always starts unread. The browser keeps the cells in
/// another Wasm instance and needs only the pair while the hole is pending.
#[derive(Debug)]
pub(crate) enum Status {
    Unread,
    Local(Reading),
    #[cfg(target_arch = "wasm32")]
    Worker(Option<f64>),
    #[cfg(target_arch = "wasm32")]
    Failed,
    Done(Option<[f64; 2]>),
}

/// The cells of a settled chart, whose largest radius is the hole.
enum Cells {
    Disk(Box<fill::Radii>),
    /// The shares not yet read, and the greatest reach of those read.
    Sphere(Box<fill::SphereRadii>, f64),
    Ball(Box<fill::BallRadii>),
    /// The square's or the cylinder's largest reach, read in one call.
    Flat(f64),
}

/// The sphere's shares read between two askings to pause.
const ASKED: usize = 256;

impl Cells {
    /// `fill::Radii::largest` on the disk, `fill::BallRadii::largest` in
    /// the ball, and on the sphere the greatest reach `fill::SphereRadii`
    /// gives, a share at a time: the largest radius, or `None` where
    /// `pause` stopped it.
    fn largest(&mut self, mut pause: impl FnMut() -> bool) -> Option<f64> {
        match self {
            Self::Disk(cells) => cells.largest(pause),
            Self::Sphere(shares, largest) => {
                while let Some((_, reach)) = shares.next() {
                    *largest = largest.max(reach);
                    let left = shares.len();
                    if left != 0 && left.is_multiple_of(ASKED) && pause() {
                        return None;
                    }
                }
                Some(*largest)
            }
            Self::Ball(cells) => cells.largest(pause),
            Self::Flat(reach) => Some(*reach),
        }
    }
}

/// A dot is crowded when another is nearer than this many spacings.
pub(super) const CROWDED: f64 = 0.75;

/// The drawn centres of a resting disk, sphere or ball, in its radii, or
/// of a resting square or cylinder as drawn.
enum Centres {
    Disk(Vec<[f64; 2]>),
    Sphere(Vec<[f64; 3]>),
    Ball(Vec<[f64; 3]>),
    Flat(Vec<[f64; 3]>),
}

fn flat_spacing(chart: bend::Chart, count: usize) -> Option<f64> {
    Some((bend::Form::of(chart).measure()? / count as f64).sqrt())
}

/// The centres drawn on `chart` and one spacing there, both in its radii:
/// on the square and the cylinder, in the chart's own units.
fn centres(
    chart: bend::Chart,
    aligned: bool,
    dots: std::slice::ChunksExact<'_, f32>,
) -> Option<(Centres, f64)> {
    if matches!(chart, bend::Chart::Square | bend::Chart::Cylinder) {
        let spacing = flat_spacing(chart, dots.len())?;
        let points = dots.map(|p| [p[0], p[1], p[2]].map(f64::from)).collect();
        return Some((Centres::Flat(points), spacing));
    }
    let n = dots.len() as f64;
    let disk = chart == bend::Chart::Disk;
    let rim: &[f64] = if disk { &[0.0, 1.0] } else { &[0.0, 0.5, 1.0] };
    let [x, center, z] = chart.place(rim)?;
    let radius = x.hypot(z);
    // Straight tracks centre the sphere and ball, and put the disk in XY.
    let center = if aligned { 0. } else { center };
    // The chart's whole area or volume, by the library's own formula.
    let measure = bend::Form::of(chart).measure()?;
    Some(if disk {
        let other = if aligned { 1 } else { 2 };
        let points = dots
            .map(|p| [f64::from(p[0]) / radius, f64::from(p[other]) / radius])
            .collect();
        (Centres::Disk(points), (measure / n).sqrt() / radius)
    } else {
        let points = dots
            .map(|p| {
                [
                    f64::from(p[0]) / radius,
                    (f64::from(p[1]) - center) / radius,
                    f64::from(p[2]) / radius,
                ]
            })
            .collect();
        if chart == bend::Chart::Sphere {
            (Centres::Sphere(points), (measure / n).sqrt() / radius)
        } else {
            (Centres::Ball(points), (measure / n).cbrt() / radius)
        }
    })
}

/// Which drawn centres have another nearer than [`CROWDED`] spacings.
/// On the cylinder and sphere this is a chord, just as for the pair.
pub(super) fn crowded(chart: bend::Chart, aligned: bool, vertices: &[f32]) -> Option<Vec<bool>> {
    let dots = vertices.chunks_exact(STRIDE);
    // Check the drawn plane, including at the end of a route. Only a
    // zero difference can be omitted from every squared distance.
    if chart == bend::Chart::Square && dots.clone().all(|p| p[1] == 0.0) {
        let reach = CROWDED * flat_spacing(chart, dots.len())?;
        let points: Vec<_> = dots.map(|p| [p[0], p[2]].map(f64::from)).collect();
        return Some(fill::crowded(&points, reach));
    }
    let (centres, spacing) = centres(chart, aligned, dots)?;
    let reach = CROWDED * spacing;
    Some(match centres {
        Centres::Disk(points) => fill::crowded(&points, reach),
        Centres::Sphere(points) | Centres::Ball(points) | Centres::Flat(points) => {
            fill::crowded(&points, reach)
        }
    })
}

/// The largest hole of a resting square or cylinder, in the chart's units,
/// from the library's reader of the shares its drawn dots stand at. A dot
/// is read back to its shares through two of the chart's own places: where
/// both shares are nought, and half way round at the top. The cylinder's
/// reach runs along its surface, by `fill::cylinder_radii`. The square has
/// no such reader: `fill::cells` gives each dot's outline, and the fold
/// below takes the farthest corner of any outline from its dot. An outline
/// joins corners within 2⁻⁴⁰ units both across and up, so a corner it
/// drops can leave a reach short by up to √2 times that.
fn flat_hole(chart: bend::Chart, aligned: bool, points: Vec<[f64; 3]>) -> Option<f64> {
    let far = chart.place(&[0.0, 0.0])?;
    let top = chart.place(&[0.5, 1.0])?;
    let square = chart == bend::Chart::Square;
    // The cylinder's circle stands on `top` and passes through `far`.
    let centre = if aligned {
        0.
    } else {
        f64::midpoint(far[1], top[1])
    };
    let shares: Vec<[f64; 2]> = points
        .iter()
        .map(|&[x, y, z]| {
            let round = if square {
                (x - far[0]) / (top[0] - far[0]) / 2.0
            } else {
                0.5 + (x - top[0]).atan2(centre - y) / TAU
            };
            [round, (z - far[2]) / (top[2] - far[2])]
        })
        .collect();
    drop(points);
    if !square {
        return fill::cylinder_radii(&shares)?.into_iter().reduce(f64::max);
    }
    let found = fill::cells(&bend::Form::of(chart).prepare()?, &shares)?;
    let mut farthest = 0.0_f64;
    for (share, cell) in shares.iter().zip(found.iter()) {
        let dot = chart.place(share)?;
        for corner in cell {
            let apart: f64 = (0..3).map(|k| (corner.at[k] - dot[k]).powi(2)).sum();
            farthest = farthest.max(apart);
        }
    }
    Some(farthest.sqrt())
}

/// The dots whose neighbours [`dimension`] counts, at most.
const CENTRES: usize = 64;

/// The number of centres sampled and the exponent `log₄(far / near)`.
/// Sum neighbour counts within `reach` and a quarter of it over at most
/// [`CENTRES`] evenly indexed dots. The exponent is absent when none has
/// a neighbour within the shorter distance.
pub(super) fn dimension(vertices: &[f32], reach: f32) -> (usize, Option<f64>) {
    let dots = vertices.chunks_exact(STRIDE);
    let step = dots.len().div_ceil(CENTRES).max(1);
    let centres: Vec<[f32; 3]> = dots
        .clone()
        .step_by(step)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    let far = reach * reach;
    let near = far / 16.0;
    let mut within = [0_u64; 2];
    for p in dots {
        for c in &centres {
            let [x, y, z] = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            let squared = x * x + y * y + z * z;
            within[0] += u64::from(squared < far);
            within[1] += u64::from(squared < near);
        }
    }
    // Each centre counted itself.
    let [far, near] = within.map(|held| held - centres.len() as u64);
    let estimate = (near > 0).then(|| (far as f64 / near as f64).ln() / 4_f64.ln());
    (centres.len(), estimate)
}

/// A largest hole part read.
pub(crate) struct Reading {
    /// The closest pair, in spacings.
    pair: f64,
    /// A spacing, in the chart's radii.
    spacing: f64,
    cells: Cells,
}

impl fmt::Debug for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Reading(closest pair {})", self.pair)
    }
}

impl Spacing {
    /// Read on from where the last call stopped, until the reading is done
    /// or `pause`, asked as the library's reading goes, says to stop.
    /// Whether it is done.
    pub fn read(&mut self, vertices: &[f32], pause: impl FnMut() -> bool) -> bool {
        if matches!(self.status, Status::Unread) {
            let Some(reading) = Reading::begin(
                self.placement.chart,
                self.placement.aligned,
                vertices.chunks_exact(STRIDE),
                |_| {},
            ) else {
                self.status = Status::Done(None);
                return true;
            };
            self.status = Status::Local(reading);
        }
        let Status::Local(reading) = &mut self.status else {
            return true;
        };
        let Some(result) = reading.finish(pause) else {
            return false;
        };
        self.status = Status::Done(Some(result));
        true
    }
}

impl Reading {
    fn begin(
        chart: bend::Chart,
        aligned: bool,
        dots: std::slice::ChunksExact<'_, f32>,
        report: impl FnOnce(f64),
    ) -> Option<Self> {
        let (centres, spacing) = centres(chart, aligned, dots)?;
        let pair = match &centres {
            Centres::Disk(points) => fill::closest_pair(points),
            Centres::Sphere(points) | Centres::Ball(points) | Centres::Flat(points) => {
                fill::closest_pair(points)
            }
        } / spacing;
        report(pair);
        let cells = match centres {
            Centres::Disk(points) => Cells::Disk(Box::new(fill::Radii::new(&points)?)),
            Centres::Sphere(points) => {
                Cells::Sphere(Box::new(fill::SphereRadii::new(&points)?), 0.0)
            }
            Centres::Ball(points) => Cells::Ball(Box::new(fill::BallRadii::new(&points)?)),
            Centres::Flat(points) => Cells::Flat(flat_hole(chart, aligned, points)?),
        };
        Some(Self {
            pair,
            spacing,
            cells,
        })
    }

    fn finish(&mut self, pause: impl FnMut() -> bool) -> Option<[f64; 2]> {
        let hole = self.cells.largest(pause)?;
        Some([self.pair, hole / self.spacing])
    }
}

/// The worker receives the same vertices with their color channels omitted.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn packed(
    chart: bend::Chart,
    aligned: bool,
    xyz: &[f32],
    report: impl FnOnce(f64),
) -> Option<[f64; 2]> {
    Reading::begin(chart, aligned, xyz.chunks_exact(3), report)?.finish(|| false)
}

impl fmt::Display for Spacing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The cylinder's two figures are in different measures.
        let tail = if self.placement.chart == bend::Chart::Cylinder {
            " · pair by chord, hole along the surface"
        } else {
            ""
        };
        let pending = match &self.status {
            Status::Unread => None,
            Status::Local(reading) => Some(reading.pair),
            #[cfg(target_arch = "wasm32")]
            Status::Worker(pair) => *pair,
            #[cfg(target_arch = "wasm32")]
            Status::Failed => return f.write_str("closest pair · largest hole: worker failed"),
            Status::Done(None) => {
                return f.write_str("closest pair · largest hole: fill refused the placement");
            }
            Status::Done(Some([pair, hole])) => {
                return write!(
                    f,
                    "closest pair {pair: >5.3} · largest hole {hole: >8.3} spacings{tail}"
                );
            }
        };
        match pending {
            Some(pair) => write!(
                f,
                "closest pair {pair: >5.3} · largest hole {: >8} spacings{tail}",
                "—"
            ),
            None => write!(
                f,
                "closest pair {: >5} · largest hole {: >8} spacings{tail}",
                "—", "—"
            ),
        }
    }
}

#[cfg(test)]
mod tests;
