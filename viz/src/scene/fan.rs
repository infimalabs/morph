//! One sector grows, curves and changes depth on the same clock. A line
//! supplies its middle parallel, not a separate sheet-opening interval.
//!
//! At fan fraction q the cap is c q², c ≤ 1. Thus cap/fan tends to zero:
//! the opening sector limits to the whole flat width. For meridian share v
//! the squared half-angle sine is c²q²(qv + (1−q)²/(4π)) ≤ q². Even with
//! both slab and fill the inward radius fraction stays below the centre:
//! q²(√π(1−q) + q) ≤ q²(2−q) ≤ 1.
//!
//! The sector spends area 4h (height h) uniformly: angle and squared
//! radius are linear in their shares; the cap preserves this by chords.
//! Layers spend the third share linearly in cubed radius. A depth d inward
//! scales area by (1−κd)². Integrating that factor gives the frame volume,
//! not a promise that the cube's 8 equals the ball's 4/(3√π).

use morph::experimental::bend::{Bend, Chart, Prepared};

fn sheet(from: Chart) -> Chart {
    match from {
        Chart::Line => Chart::Square,
        _ => from,
    }
}

/// Narrowing the second share takes a subset of the full sector at each
/// instant, so the same continuous enclosure also works from the line.
#[must_use]
pub fn bounds(from: Chart, to: Chart) -> [f64; 6] {
    sheet(from).route(to).together_bounds()
}

pub struct Frame(Prepared);

impl Frame {
    #[must_use]
    pub fn new(from: Chart, to: Chart, t: f64) -> Option<Self> {
        if !matches!(from, Chart::Line | Chart::Square | Chart::Cube)
            || !matches!(to, Chart::Disk | Chart::Bowl | Chart::Sphere | Chart::Ball)
            || !(0.0..=1.0).contains(&t)
        {
            return None;
        }
        // At a closing pole the parallel radius goes as √(1−q).
        // Arrive quadratically, evaluating the small end without subtraction.
        let s = t.min(1.0 - t);
        let end = s * s * (3.0 - 2.0 * s);
        let q = if t <= 0.5 { end } else { 1.0 - end };
        Self::sector(from, to, q)
    }

    fn sector(from: Chart, to: Chart, q: f64) -> Option<Self> {
        let mut form = sheet(from).route(to).together(q)?;
        if from == Chart::Line {
            form = form.bent(Bend::Sheet, q);
        }
        // A subnormal curvature cannot resolve depth from a radius ratio.
        // Use its flat limit, retaining the sector and all layer widths.
        if q * q < f64::MIN_POSITIVE {
            form = form.bent(Bend::Cap, 0.0);
        }
        Some(Self(form.prepare()?))
    }

    pub(super) fn measure(&self) -> (usize, f64) {
        (self.0.reads(), self.0.measure().unwrap())
    }

    #[must_use]
    pub fn place(&self, shares: [f64; 3]) -> [f64; 3] {
        self.0.lay(&shares).unwrap().0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Chart::{Ball, Bowl, Cube, Disk, Line, Sphere, Square};
    use core::f64::consts::{FRAC_1_SQRT_2, PI};

    const OPEN: [Chart; 3] = [Line, Square, Cube];
    const CAPS: [Chart; 4] = [Disk, Bowl, Sphere, Ball];
    type Point = [f64; 3];

    fn sub(a: Point, b: Point) -> Point {
        core::array::from_fn(|i| a[i] - b[i])
    }

    fn dot(a: Point, b: Point) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn norm(a: Point) -> f64 {
        dot(a, a).sqrt()
    }

    #[test]
    fn corners_and_near_seams_land_on_their_own_labels_inside_one_box() {
        let labels = [0., 1e-9, 0.5, 1. - 1e-9, 1.];
        for from in OPEN {
            for to in CAPS {
                let bounds = bounds(from, to);
                let steps = (0..=32).map(|i| f64::from(i) / 32.);
                for t in steps.chain([1e-81, 1e-7, 1. - 1e-7]) {
                    let frame = Frame::new(from, to, t).unwrap();
                    for u in labels {
                        for v in labels {
                            for w in labels {
                                let shares = [u, v, w];
                                let p = frame.place(shares);
                                assert!(
                                    (0..3).all(|i| {
                                        (bounds[i] - 1e-12..=bounds[i + 3] + 1e-12).contains(&p[i])
                                    }),
                                    "{from:?} → {to:?} at {t}: {p:?} vs {bounds:?}"
                                );
                                let dt = t.min(1. - t);
                                if dt < 1e-6 {
                                    let chart = if t < 0.5 { from } else { to };
                                    let target = chart.place(&shares).unwrap();
                                    assert!(norm(sub(p, target)) < 1e-12 + 8. * dt);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Physical area or volume per unit address, independent of Form::measure.
    fn jacobian(frame: &Frame, shares: Point, solid: bool) -> f64 {
        let partial = |i: usize| {
            let mut a = shares;
            let mut b = shares;
            let h = 1e-5;
            a[i] += h;
            b[i] -= h;
            sub(frame.place(a), frame.place(b)).map(|d| d / (2. * h))
        };
        let [x, y, z] = partial(0);
        let [a, b, c] = partial(1);
        let normal = [y * c - z * b, z * a - x * c, x * b - y * a];
        if solid {
            dot(normal, partial(2)).abs()
        } else {
            norm(normal)
        }
    }

    #[test]
    fn longitude_and_local_mass_follow_one_clock_even_when_rank_changes() {
        for from in OPEN {
            for to in CAPS {
                for t in [0.1, 0.35, 0.6, 0.9] {
                    let frame = Frame::new(from, to, t).unwrap();
                    let q = t * t * (3. - 2. * t);
                    let h = if from == Line { q } else { 1. };
                    let k = PI.sqrt()
                        * q
                        * q
                        * match to {
                            Disk => 0.,
                            Bowl => FRAC_1_SQRT_2,
                            _ => 1.,
                        };
                    let b = if from == Cube { 1. - q } else { 0. };
                    let a = b + if to == Ball { q / PI.sqrt() } else { 0. };
                    let solid = a > 0.;
                    let layer = |d: f64| d - k * d * d + k * k * d.powi(3) / 3.;
                    let depth = if solid { layer(a) - layer(-b) } else { 1. };
                    for shares @ [_, v, w] in [[0.12, 0.19, 0.24], [0.76, 0.8, 0.9]] {
                        // Chords of a parallel see the opening angle even
                        // when the whole circle is translated and tilted.
                        let chord = |u| sub(frame.place([u, v, w]), frame.place([0., v, w]));
                        let ratio = norm(chord(1.)) / norm(chord(0.5));
                        assert!((ratio - 2. * (PI * q / 2.).cos()).abs() < 1e-12);
                        let density = jacobian(&frame, shares, solid);
                        assert!((density - 4. * h * depth).abs() < 1e-7);
                    }
                }
            }
        }
    }

    #[test]
    fn rim_arrives_at_the_pole_without_a_square_root_rush() {
        let rim = [0.25, 1., 1.];
        for from in OPEN {
            for to in [Sphere, Ball] {
                let pole = to.place(&rim).unwrap();
                for dt in [1e-3, 1e-5, 1e-7] {
                    let p = Frame::new(from, to, 1. - dt).unwrap().place(rim);
                    assert!(norm(sub(p, pole)) / dt < 5.);
                    // Keep the same moving sector; change only the clock.
                    // On a staggered path the pole can close before t=1.
                    let linear = Frame::sector(from, to, 1. - dt).unwrap().place(rim);
                    assert!(norm(sub(linear, pole)) / dt > 10.);
                }
            }
        }
    }
}
