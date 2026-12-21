//! Stops split Progress, not the deal. Every leg reads the same arrival.

use super::{Bends, Chart, Lab, Source, bend, routed};

/// One slot per leg end, including To. Even seven cylinders with separators
/// fit in a link value. No heap allocation on the animation path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Waypoints {
    ends: [Chart; 8],
    legs: u8,
    pub(super) sweep: bool,
}

impl Lab {
    pub(crate) fn via(&mut self, text: &str) -> Result<(), &'static str> {
        let (to, sweep) = match self.bends {
            Bends::Straight(to) => (to, false),
            Bends::Together(to) => (to, true),
            _ => return Err("Via needs a destination chart. Remove all stops to change modes."),
        };
        if self.source == Source::PlasticDisk {
            return Err("Waypoints need a moving source, not the fixed disk.");
        }
        let mut path = Waypoints {
            ends: [to; 8],
            legs: 1,
            sweep,
        };
        for name in text.split(' ') {
            if path.legs as usize == path.ends.len() {
                return Err("Waypoints: at most seven intermediate charts.");
            }
            path.ends[path.legs as usize - 1] =
                Chart::parse(name).ok_or("Waypoints: expected chart names separated by spaces.")?;
            path.legs += 1;
        }
        self.bends = Bends::Via(path);
        Ok(())
    }
}

impl Waypoints {
    pub(super) fn ends(&self) -> &[Chart] {
        &self.ends[..self.legs as usize]
    }

    pub(super) fn charts(&self, start: Chart) -> impl Iterator<Item = bend::Chart> {
        std::iter::once(start)
            .chain(self.ends().iter().copied())
            .map(routed)
    }

    pub(super) fn at(&self, start: Chart, progress: f64) -> (bend::Route, usize, f64) {
        let ends = self.ends();
        let mut t = progress * ends.len() as f64;
        // A slider can serialize a third as 0.333333333333333. Land on
        // the chart itself, not a tiny interpolation with its neighbor.
        if (t - t.round()).abs() <= 1e-14 {
            t = t.round();
        }
        let leg = (t as usize).min(ends.len() - 1);
        let from = if leg == 0 { start } else { ends[leg - 1] };
        (routed(from).route(routed(ends[leg])), leg, t - leg as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::bend::Chart::{self, Ball, Cube, Line, Sphere};
    use crate::link::{lab, restore};
    use crate::scene::{STRIDE, Scene};
    use morph::cover;

    fn mapped(chart: Chart, shares: &[f64; 3]) -> [f64; 3] {
        let [x, y, z] = chart.place(shares).unwrap();
        match chart {
            Sphere | Ball => [x, -z, y - 1. / std::f64::consts::PI.sqrt()],
            Cube | Line => [x, y, z],
            _ => unreachable!(),
        }
    }

    #[test]
    fn every_arrival_keeps_its_hidden_shares_across_stops_in_both_directions() {
        let mut scene = Scene::default();
        let mut bounds = None;
        for (via, charts) in [
            ("sphere", &[Ball, Sphere, Cube][..]),
            ("sphere+line", &[Ball, Sphere, Line, Cube][..]),
        ] {
            let path = format!("chart=ball&via={via}&to=cube&dots=64&neighbors=8.0.1.2.3.4.5.6.7");
            let legs = charts.len() - 1;
            for tick in 0..=4 * legs {
                let progress = tick as f64 / (4 * legs) as f64;
                let leg = (tick / 4).min(legs - 1);
                let t = (tick - 4 * leg) as f64 / 4.;
                let ms = 250 * (4 * legs - tick);
                let timed = format!("{path}&bend=1&pace=6&direction=-1&elapsed_ms={ms}");
                for address in [format!("{path}&bend={progress:.15}"), timed] {
                    let (params, _, sample) = lab(&address).unwrap();
                    if let Some(s) = sample {
                        assert_eq!(s.stages, legs);
                        assert_eq!(s.rate, if tick == 0 { 1. } else { -1. });
                    }
                    scene.build(&params).unwrap();
                    assert_eq!(*bounds.get_or_insert(scene.bounds), scene.bounds);
                    assert_eq!(scene.points.len(), 64 * STRIDE);
                    for (i, (dot, shares)) in scene
                        .points
                        .chunks_exact(STRIDE)
                        .zip(cover::crystal(64))
                        .enumerate()
                    {
                        let a = mapped(charts[leg], &shares);
                        let b = mapped(charts[leg + 1], &shares);
                        for j in 0..3 {
                            let expected = ((1. - t) * a[j] + t * b[j]) as f32;
                            assert_eq!(dot[j], expected, "{address}, arrival {i}, axis {j}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_late_cube_selects_rays_even_on_the_first_line() {
        let path = "source=golden&chart=line&via=sphere&to=cube&dots=128";
        for t in ["0", "0.25", "0.5", "0.75", "1"] {
            let (params, _, _) = lab(&format!("{path}&bend={t}")).unwrap();
            assert!(params.lab.rays());
        }
        let mut scene = Scene::default();
        scene.build(&lab(path).unwrap().0).unwrap();
        let first = scene.points.clone();
        scene
            .build(&lab("source=golden&chart=line&to=cube&dots=128").unwrap().0)
            .unwrap();
        assert_eq!(first, scene.points);
        scene
            .build(
                &lab("source=golden&chart=line&to=sphere&dots=128")
                    .unwrap()
                    .0,
            )
            .unwrap();
        assert_ne!(first, scene.points);
    }

    #[test]
    fn a_sweep_lifts_the_original_labels_after_a_flat_stop_in_either_direction() {
        let mut scene = Scene::default();
        let mut bounds = None;
        // Both solids must meet the other legs on the ordinary chart,
        // not on the separate equal-volume shell parameterization.
        for (path, reverse) in [
            ("chart=line&via=cube+ball+disk&to=sphere", false),
            ("chart=sphere&via=disk+ball+cube&to=line", true),
        ] {
            for (i, chart) in [Line, Cube, Ball, Chart::Disk, Sphere]
                .into_iter()
                .enumerate()
            {
                let stop = i as f64 / 4.;
                for t in [stop - 1e-8, stop, stop + 1e-8] {
                    if !(0.0..=1.0).contains(&t) {
                        continue;
                    }
                    let progress = if reverse { 1. - t } else { t };
                    let address = format!("{path}&compose=1&dots=64&bend={progress}");
                    scene.build(&lab(&address).unwrap().0).unwrap();
                    assert_eq!(*bounds.get_or_insert(scene.bounds), scene.bounds);
                    for (point, shares) in scene.points.chunks_exact(STRIDE).zip(cover::crystal(64))
                    {
                        let at = chart.place(&shares).unwrap().map(|x| x as f32);
                        for j in 0..3 {
                            if t == stop {
                                assert_eq!(point[j], at[j], "{address}");
                            } else {
                                assert!((point[j] - at[j]).abs() < 0.002, "{address}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn malformed_paths_cannot_become_direct_sweeps() {
        let seven = "via=cylinder+cylinder+cylinder+cylinder+cylinder+cylinder+cylinder";
        assert_eq!(lab(seven).unwrap().0.lab.parts(), (8, "leg"));
        for bad in [
            "via",
            "via=",
            "via=%ff",
            "via=ball++disk",
            "via=none",
            "via=mirrors",
            "via=sphere&via=cube",
            "via=disk&compose=0",
            "via=disk&compose=1&steady=low",
            "chart=cube&via=disk&to=ball&compose=1&hold=width",
            "chart=circle&via=disk&to=sphere&compose=1&sweep-limit=0.8",
            "via=disk&to=cantor",
            "via=disk&to=none",
            "via=disk&source=plastic-disk",
            "via=disk&hold=width",
            "via=disk&steady=low",
            "via=disk&neighbors=8.8",
            "via=disk&chart=unknown",
            "via=ball&view=stream",
            &format!("{seven}+line"),
            &format!("via={}", "a".repeat(crate::link::LONGEST + 1)),
        ] {
            assert!(lab(bad).is_err(), "{bad}");
            assert!(restore(bad).is_err(), "{bad}");
        }
    }
}
