use super::{Point, distance};
use morph::cover;
use morph::cut::Chain;
use morph::experimental::arc::Warp;
use morph::experimental::bend::{Bend, Chart, Form};
use morph::experimental::picture::{Layout, Picture, Refusal, Source};

#[derive(Clone, Copy)]
struct Sites<'a>(&'a [Point]);

impl Source for Sites<'_> {
    fn deals(&self) -> usize {
        3
    }
    fn shares(&self, dot: u64) -> Result<Point, Refusal> {
        Ok(self.0[dot as usize])
    }
}

#[derive(Debug, Clone, Copy)]
enum Path {
    InTurn,
    Staggered,
    Toward,
    Tilt,
    Fitted,
    Straight,
}

impl Path {
    fn frame(self, sites: &[Point], from: Chart, to: Chart, t: f64) -> Vec<Point> {
        let route = from.route(to);
        let picture = |layout| {
            Picture::new(
                Sites(sites),
                Chain::new([], 1.).unwrap(),
                Warp::new(0., 0.).unwrap(),
                layout,
            )
            .unwrap()
        };
        let frame = match self {
            Self::InTurn => picture(Layout::Along(route, t)),
            Self::Tilt => picture(Layout::Together(route, t)),
            Self::Staggered => {
                // Historical four-leg baseline: one unit per leg, starts 3/8 apart.
                let form =
                    route
                        .legs()
                        .iter()
                        .enumerate()
                        .fold(Form::of(from), |full, (i, leg)| {
                            let run = (t * (17.0 / 8.0) - i as f64 * (3.0 / 8.0)).clamp(0.0, 1.0);
                            full.bent(leg.bend, if leg.back { 1.0 - run } else { run })
                        });
                let frame = form.prepare().unwrap();
                return sites.iter().map(|s| frame.lay(s).unwrap().0).collect();
            }
            Self::Toward => picture(Layout::On(from)).toward(Layout::On(to), t).unwrap(),
            Self::Fitted => {
                let a = if from == Chart::Cube { t } else { 1. - t };
                let slab = (1. - a).powi(4);
                let frame = Form::of(Chart::Cube)
                    .bent(Bend::Fan, a)
                    .bent(Bend::Cap, a * a)
                    .bent(Bend::Slab, slab)
                    .bent(Bend::Fill, a)
                    .prepare()
                    .unwrap();
                return sites.iter().map(|s| frame.lay(s).unwrap().0).collect();
            }
            Self::Straight => {
                return sites
                    .iter()
                    .map(|s| {
                        let a = from.place(s).unwrap();
                        let b = to.place(s).unwrap();
                        std::array::from_fn(|i| (1. - t) * a[i] + t * b[i])
                    })
                    .collect();
            }
        };
        (0..sites.len() as u64)
            .map(|i| frame.lay(i).unwrap().0)
            .collect()
    }
}

#[test]
fn cube_to_ball_with_the_same_addresses() {
    const N: usize = 256;
    let volumes = [0.0625, 0.5].map(|u| signed_volume([u, 0.5, 0.125]));
    assert!(volumes[0] < 0. && volumes[1] > 0., "{volumes:?}");
    println!("Straight blend signed volumes: {volumes:.6?}");
    let mut sites: Vec<_> = (0..N).map(|i| cover::plastic(i as u64, N as u64)).collect();
    for axis in 0..3 {
        for face in [0., 1.] {
            for u in 0..=8 {
                for v in 0..=8 {
                    let mut s = [0.; 3];
                    s[axis] = face;
                    s[(axis + 1) % 3] = f64::from(u) / 8.;
                    s[(axis + 2) % 3] = f64::from(v) / 8.;
                    sites.push(s);
                }
            }
        }
    }
    let pair = sites.len();
    sites.extend([[0.375, 0.625, 0.25], [0.375, 0.625, 0.75]]);
    let (a, b) = (Chart::Cube, Chart::Ball);
    let ends: Vec<_> = sites[..N]
        .iter()
        .map(|s| (a.place(s).unwrap(), b.place(s).unwrap()))
        .collect();
    for path in [
        Path::InTurn,
        Path::Staggered,
        Path::Toward,
        Path::Tilt,
        Path::Fitted,
        Path::Straight,
    ] {
        let mut previous = Vec::new();
        let mut excess = -ends.iter().map(|&(a, b)| distance(a, b)).sum::<f64>();
        let mut deviation = 0_f64;
        let mut stalls = 0;
        let mut separation = f64::INFINITY;
        let mut holes = Vec::new();
        for step in 0..=64 {
            let t = f64::from(step) / 64.;
            let frame = path.frame(&sites, a, b, t);
            let back = path.frame(&sites, b, a, 1. - t);
            assert!(frame.iter().zip(back).all(|(&p, q)| distance(p, q) < 1e-12));
            separation = separation.min(distance(frame[pair], frame[pair + 1]));
            let cloud = &frame[..N];
            for (i, (&p, &(start, end))) in cloud.iter().zip(&ends).enumerate() {
                let dir: Point = std::array::from_fn(|k| end[k] - start[k]);
                let u = ((0..3).map(|k| (p[k] - start[k]) * dir[k]).sum::<f64>()
                    / dir.iter().map(|x| x * x).sum::<f64>())
                .clamp(0., 1.);
                deviation =
                    deviation.max(distance(p, std::array::from_fn(|k| start[k] + u * dir[k])));
                if step > 0 {
                    let d = distance(p, previous[i]);
                    excess += d;
                    if d < 1e-12 {
                        stalls += 1;
                        let start = step - 1;
                        println!("{path:?}: dot {i} stalled from step {start} to {step} of 64");
                    }
                }
            }
            holes.push(
                frame[N..pair]
                    .iter()
                    .map(|&p| {
                        cloud
                            .iter()
                            .map(|&q| distance(p, q))
                            .fold(f64::INFINITY, f64::min)
                    })
                    .fold(0., f64::max),
            );
            previous = frame;
        }
        if matches!(path, Path::Tilt | Path::Toward | Path::Fitted) {
            assert!(separation > 0.15);
        }
        let corner = [[1.; 3]];
        let jump = distance(
            a.place(&corner[0]).unwrap(),
            path.frame(&corner, a, b, 1e-9)[0],
        );
        println!(
            "{path:?}: mean excess {:.6}, maximum deviation {deviation:.6}, stalls {stalls}, least depth-pair gap {separation:.6}, cube departure {jump:.6}, face-probe gap by frame {holes:.6?}",
            excess / N as f64
        );
    }
}

// A straight blend can keep the sampled depth pair apart while folding a
// neighbourhood in the interior. Read the signed volume, not just distances.
fn signed_volume(s: Point) -> f64 {
    let h = 1e-5;
    let [a, b, c]: [Point; 3] = std::array::from_fn(|axis| {
        let (mut lo, mut hi) = (s, s);
        lo[axis] -= h;
        hi[axis] += h;
        let pair = Path::Straight.frame(&[lo, hi], Chart::Cube, Chart::Ball, 0.625);
        std::array::from_fn(|i| (pair[1][i] - pair[0][i]) / (2. * h))
    });
    a[0] * (b[1] * c[2] - b[2] * c[1])
        + a[1] * (b[2] * c[0] - b[0] * c[2])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}
