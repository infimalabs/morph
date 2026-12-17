//! A function of the actual uncut centres, before projection. Spin about Z
//! charges a point by x²+y². The Y reading is a control: the centred solid
//! is invariant under swapping y and z, but the finite deal need not be.

#[derive(Default)]
pub(super) struct Sums {
    z: f64,
    y: f64,
}

impl Sums {
    pub(super) fn paint(&mut self, x: f32, y: f32, z: f32) -> [f32; 3] {
        let [xx, yy, zz] = [x, y, z].map(|v| f64::from(v).powi(2));
        let cost = xx + yy;
        self.z += cost;
        self.y += xx + zz;
        // Fixed across frames: 2 at a side-two cube's outer edges parallel to Z.
        super::ramp_at((cost * 0.5).min(1.) as f32)
    }

    pub(super) fn read(self, count: u64, volume: Option<f64>, remapped: bool) -> Option<Spin> {
        if count == 0 {
            return None;
        }
        let mean_z = self.z / count as f64;
        Some(Spin {
            mean_z,
            mean_y: self.y / count as f64,
            volume,
            inertia_z: volume.filter(|_| !remapped).map(|v| v * mean_z),
        })
    }
}

/// Sample means of squared distance to two world axes. Only the direct
/// cube–ball sweep supplies the volume rule for the unit-density estimate.
#[derive(Debug)]
pub struct Spin {
    pub mean_z: f64,
    pub mean_y: f64,
    pub volume: Option<f64>,
    pub inertia_z: Option<f64>,
}

impl core::fmt::Display for Spin {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Mean x²+y² about Z {:.4} · about Y {:.4}",
            self.mean_z, self.mean_y
        )?;
        if let Some(estimate) = self.inertia_z {
            write!(f, " · unit-density inertia about Z ≈ {estimate:.4}")?;
        } else if self.volume.is_some() {
            f.write_str(" · sampling changed: no uniform estimate")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::scene::{STRIDE, Scene};
    use core::f64::consts::PI;

    #[test]
    fn straight_travel_measures_points_without_assigning_a_shell_volume() {
        let (params, _, _) = crate::link::lab(
            "chart=cube&to=ball&compose=straight&bend=0.5&paint=spin&source=plastic&dots=8192",
        )
        .unwrap();
        let mut scene = Scene::default();
        scene.build(&params).unwrap();
        let spin = scene.spin.unwrap();
        assert!(spin.mean_z > 0.);
        assert_eq!((spin.volume, spin.inertia_z), (None, None));
    }

    #[test]
    fn the_same_field_scales_as_length_squared_but_the_integral_as_length_to_the_fifth() {
        let (mut params, _, _) =
            crate::link::lab("chart=cube&to=ball&compose=1&paint=spin&source=plastic&dots=8192")
                .unwrap();
        let mut fixed = Scene::default();
        let mut narrow = Scene::default();
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            params.lab.share = t;
            params.lab.fixed_width = false;
            fixed.build(&params).unwrap();
            params.lab.fixed_width = true;
            narrow.build(&params).unwrap();
            let a = fixed.spin.as_ref().unwrap();
            let b = narrow.spin.as_ref().unwrap();
            // Measure scale with the nonzero dot farthest from Z, not from the volume formula.
            let radius = |s: &Scene| {
                s.points
                    .chunks_exact(STRIDE)
                    .map(|p| f64::from(p[0]).hypot(f64::from(p[1])))
                    .fold(0., f64::max)
            };
            let scale = radius(&narrow) / radius(&fixed);
            assert!((b.mean_z / a.mean_z - scale.powi(2)).abs() < 1e-6);
            assert!((b.inertia_z.unwrap() / a.inertia_z.unwrap() - scale.powi(5)).abs() < 1e-6);
            for (s, r) in [(a, (6. / PI).cbrt()), (b, 1.)] {
                let exact = if t == 0. {
                    8. * 2. / 3. // two uniform coordinates in [-1,1]
                } else if t == 1. {
                    8. * PI * r.powi(5) / 15.
                } else {
                    continue;
                };
                assert!(
                    (s.inertia_z.unwrap() - exact).abs() < 0.01,
                    "{s:?} vs {exact}"
                );
            }
        }
    }
}
