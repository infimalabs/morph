//! A corner's value from one oriented supporting plane. No constructed
//! point is fed to a membership test. Bent rows retain their source depth.

use super::{Number, Slab, Spot, Whole, Wide, asked, depth};

type Row<N> = [N; 4];

fn scalar<N: Number>(v: f64, room: N::Room) -> N {
    N::pair(v, 0., room)
}
fn sq<N: Number>(x: &N) -> N {
    x.times(x)
}

// Rows (X1,X2,y,1), scaled by a positive denominator. A pole has
// (0,0,2,k); no finite surrogate or infinity enters a determinant.
fn row<N: Number>(k: f64, a: &Option<Spot>, room: N::Room) -> Row<N> {
    let scalar = |v: f64| scalar::<N>(v, room);
    if let Some(q) = a {
        let [x, y] = [0, 1].map(|i| N::pair(q.at[i], q.tail[i], room));
        let s = sq(&x).plus(&sq(&y));
        let h = s.times(&scalar(0.5));
        let den = scalar(1.).plus(&h.times(&scalar(k)).times(&scalar(0.5)));
        [x, y, h, den]
    } else {
        [scalar(0.), scalar(0.), scalar(2.), scalar(k)]
    }
}

struct Face<N: Number> {
    k: f64,
    room: N::Room,
    d: N,
    b: N,
    h: N,
    u2: N,
    w: N,
}

impl<N: Number> Face<N> {
    fn new(k: f64, [p, q, r]: [Row<N>; 3], room: N::Room) -> Self {
        let delta = |q: &Row<N>| [0, 1, 2].map(|i| q[i].times(&p[3]).minus(&p[i].times(&q[3])));
        let (a, c) = (delta(&q), delta(&r));
        // The hull ring points outward: reverse its normal for P >= 0.
        let normal = [0, 1, 2].map(|i| {
            let (j, l) = ((i + 1) % 3, (i + 2) % 3);
            a[l].times(&c[j]).minus(&a[j].times(&c[l]))
        });
        let minus_v = normal[0]
            .times(&p[0])
            .plus(&normal[1].times(&p[1]))
            .plus(&normal[2].times(&p[2]));
        let [x, y, b] = normal.map(|n| n.times(&p[3]));
        let u2 = sq(&x).plus(&sq(&y));
        let d = sq(&b).plus(&u2.times(&scalar(k, room)));
        let h = b.minus(&minus_v.times(&scalar(k, room)));
        // D - H² = k W. Do not divide out a rounded k or subtract two
        // order-one cosines to get a small chord.
        let w = u2.plus(&b.plus(&h).times(&minus_v));
        Self {
            k,
            room,
            d,
            b,
            h,
            u2,
            w,
        }
    }

    // Compare the squared chord to s. The radial coordinate s maps to
    // s(1-ks/4); this is increasing on the near branch and decreasing on
    // the far one. h distinguishes the branches even for a great circle.
    fn compare(&self, h: &N, w: &N, s: &N) -> Option<f64> {
        let scalar = |v: f64| scalar::<N>(v, self.room);
        N::within(self.room, || {
            let n = s.times(&scalar(self.k)).times(&scalar(0.5));
            let branch = scalar(1.).minus(&n).sign()?;
            let actual = h.sign()?;
            if self.k != 0. && branch != actual {
                return Some((branch - actual).signum() * self.k.signum());
            }
            if actual == 0. {
                return Some(0.);
            }
            let target = s.times(&scalar(1.).minus(&n.times(&scalar(0.5))));
            Some(actual * w.minus(&self.d.times(&target)).sign()?)
        })
    }

    fn admitted(&self) -> Option<bool> {
        if self.d.sign()? <= 0. || (self.k <= 0. && self.b.sign()? <= 0.) {
            return Some(false);
        }
        // The chord squared to the north pole is 2y; the rim is 2y=1.
        Some(self.compare(&self.b, &self.u2, &scalar(1., self.room))? <= 0.)
    }

    fn at(&self, r: &N) -> Option<f64> {
        self.compare(&self.h, &self.w, &sq(r))
    }

    fn midpoint(&self, a: f64, b: f64) -> Option<f64> {
        let scalar = |v: f64| scalar::<N>(v, self.room);
        self.at(&scalar(a).plus(&scalar(b)).times(&scalar(0.5)))
    }

    fn rounds_to(&self, r: f64) -> Option<bool> {
        if !r.is_finite() || r < 0. {
            return Some(false);
        }
        let even = r.to_bits() & 1 == 0;
        let lo = if r == 0. {
            1.
        } else {
            self.midpoint(r.next_down(), r)?
        };
        let hi = self.midpoint(r, r.next_up())?;
        Some((lo > 0. || lo == 0. && even) && (hi < 0. || hi == 0. && even))
    }

    fn exact(&self, guess: f64) -> Option<f64> {
        if !self.admitted().unwrap() {
            return None;
        }
        if self.rounds_to(guess) == Some(true) {
            return Some(guess);
        }
        // Nonnegative binary64 encodings increase with value. The upper
        // bound is strict: input sites are on the unit disk, and even the
        // most negative finite curvature gives finite chords there.
        let (mut lo, mut hi) = (0, f64::MAX.to_bits());
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if self.at(&scalar(f64::from_bits(mid), self.room)).unwrap() >= 0. {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let side = self
            .midpoint(f64::from_bits(lo), f64::from_bits(hi))
            .unwrap();
        Some(f64::from_bits(if side > 0. || side == 0. && hi & 1 == 0 {
            hi
        } else {
            lo
        }))
    }
}

// A radical row without the affine division: (p√M, |p|²/2, 1).
// Certify the root approximation r by its residual, since
// |√M-r| = |M-r²|/(√M+r) <= |M-r²|/r for positive r.
fn bounded_row(k: f64, (p, mu): ([f64; 2], f64)) -> Option<Row<Wide>> {
    if k == 4. && mu == 0. {
        return Some(row(k, &None, ()));
    }
    let scalar = |v: f64| scalar::<Wide>(v, ());
    let [x, y] = p.map(scalar);
    let h = sq(&x).plus(&sq(&y)).times(&scalar(0.5));
    let m = scalar(1.).minus(&h.times(&scalar(k)).times(&scalar(0.5)));
    if m.sign()? <= 0. || !m.head.is_normal() {
        return None;
    }
    let [high, low] = super::root2([m.head, m.tail]);
    let mut r = Wide::pair(high, low, ());
    let rem = m.minus(&sq(&r));
    // r >= high/2. Round the positive bound outward, also at underflow.
    r.off = ((rem.head.abs() + rem.tail.abs() + rem.off) * super::UP / high * 2.).next_up();
    Some([x.times(&r), y.times(&r), h, scalar(1.)])
}

/// The squared reach `c` of a corner from each dot of its face, whose
/// circle has squared radius `circle`: a root of
/// `circle = c (1 - k c / 4)`, the chart's own law for a dot at chart
/// radius `sqrt(c)`. `turn` is `1 - k c / 2`, the cosine of the corner's
/// distance from the dots, whose square is `1 - k circle`; it is negative
/// at the far corner of a closed side, where the empty cap is the larger.
/// Neither root subtracts two near numbers. Flat, the reach is the
/// circle's radius: every reader's corner is this at its own curvature.
#[inline]
pub(in crate::experimental::fill) fn square(k: f64, circle: f64, turn: f64) -> f64 {
    if k == 0.0 {
        circle
    } else if turn >= 0.0 {
        2.0 * circle / (1.0 + turn)
    } else {
        2.0 / k * (1.0 - turn)
    }
}

fn bounded(f: Face<Wide>) -> Result<Option<f64>, f64> {
    let guess = square(f.k, f.w.head / f.d.head, f.h.head / f.d.head.sqrt()).sqrt();
    match f.admitted() {
        Some(false) => return Ok(None),
        Some(true) if guess.is_normal() => {
            // The final square root and divisions can put the candidate
            // one bin away even when the bounded plane is well resolved.
            for r in [guess, guess.next_down(), guess.next_up()] {
                if f.rounds_to(r) == Some(true) {
                    return Ok(Some(r));
                }
            }
        }
        _ => {}
    }
    Err(guess)
}

fn addressed(k: f64, sites: &[Option<Spot>; 3]) -> (Option<f64>, bool) {
    match bounded(Face::new(k, sites.each_ref().map(|p| row(k, p, ())), ())) {
        Ok(value) => (value, false),
        Err(guess) => (
            asked(|room| {
                Face::<Whole>::new(k, sites.each_ref().map(|p| row(k, p, room)), room).exact(guess)
            }),
            true,
        ),
    }
}

#[cfg(test)]
#[test]
fn published_thin_faces_keep_their_reference_chords() {
    // Exact binary coordinates, rational circumcentre from the two
    // dot-product equations, square root rounded at 250 decimal digits.
    let a = [9.999999999999998e-101, 9.999999999999997e-201];
    let b = [1.0000000000000005e-100, 1.0000000000000003e-200];
    let c = [9.999999999999999e-101, 1.0000000000000006e-200];
    let d = [0.5935682130739446, 0.6765181271985284];
    for (sites, chord) in [
        (
            [[0., 0.], [0., 2.0_f64.powi(-56)], [19. / 32., 21. / 32.]],
            0.6595394736842105,
        ),
        ([a, c, b], 5.204170427930421e-17),
        ([b, c, d], 0.59865358179996),
    ] {
        assert_eq!(reach(0., sites.map(|p| (p, 1.)), false), Some(chord));
    }
}

/// The hull switches the whole layout, not just one face, to original
/// homogeneous depths when a stretch loses its one. Pass that choice on.
pub(in crate::experimental::fill) fn reach(
    k: f64,
    sites: [([f64; 2], f64); 3],
    deep: bool,
) -> Option<f64> {
    from_sites(k, sites, deep).0
}

pub(in crate::experimental::fill) fn from_sites(
    k: f64,
    sites: [([f64; 2], f64); 3],
    deep: bool,
) -> (Option<f64>, bool) {
    if k == 0. {
        return addressed(
            k,
            &sites.map(|(p, _)| Some(Spot::new([p[0], 0.], [p[1], 0.]))),
        );
    }
    let mut guess = f64::NAN;
    if !deep && let [Some(a), Some(b), Some(c)] = sites.map(|s| bounded_row(k, s)) {
        match bounded(Face::new(k, [a, b, c], ())) {
            Ok(value) => return (value, false),
            Err(r) => guess = r,
        }
    }
    (original(k, sites, guess), true)
}

fn original(k: f64, sites: [([f64; 2], f64); 3], guess: f64) -> Option<f64> {
    asked(|room| {
        let whole = |v: f64| Whole::of(v, room);
        let p = sites.map(|(p, _)| p.map(whole));
        let s = p.each_ref().map(|[x, y]| sq(x).plus(&sq(y)));
        let roots = s
            .each_ref()
            .map(|s| whole(1.).minus(&s.times(&whole(k)).times(&whole(0.25))));
        let rows = [0, 1, 2].map(|i| {
            if k == 4. && sites[i].1 == 0. {
                return [0., 0., 2., k].map(|v| scalar(v, room));
            }
            let axis = |j: usize| {
                let mut terms = [Whole::zero(room); 8];
                terms[1 << i] = p[i][j];
                Radical {
                    roots: Some(&roots),
                    terms,
                }
            };
            [
                axis(0),
                axis(1),
                Radical::constant(s[i].times(&whole(0.5))),
                scalar(1., room),
            ]
        });
        Face::new(k, rows, room).exact(guess)
    })
}

// Multiquadratic coefficients for at most the three defining dot depths.
// The recursive exact sign also handles cancellation of dependent roots.
struct Radical<'a, 's> {
    roots: Option<&'a [Whole<'s>; 3]>,
    terms: [Whole<'s>; 8],
}
impl<'s> Radical<'_, 's> {
    fn constant(x: Whole<'s>) -> Self {
        let mut terms = [Whole::zero(x.room); 8];
        terms[0] = x;
        Self { roots: None, terms }
    }
    fn sum(&self, b: &Self, subtract: bool) -> Self {
        Self {
            roots: self.roots.or(b.roots),
            terms: core::array::from_fn(|i| self.terms[i].sum(&b.terms[i], subtract)),
        }
    }
}
impl<'s> Number for Radical<'_, 's> {
    type Room = &'s Slab<'s>;

    fn pair(a: f64, b: f64, room: Self::Room) -> Self {
        Self::constant(Whole::pair(a, b, room))
    }
    fn plus(&self, b: &Self) -> Self {
        self.sum(b, false)
    }
    fn minus(&self, b: &Self) -> Self {
        self.sum(b, true)
    }
    fn times(&self, b: &Self) -> Self {
        let roots = self.roots.or(b.roots);
        let mut terms = [Whole::zero(self.terms[0].room); 8];
        for (i, x) in self
            .terms
            .iter()
            .enumerate()
            .filter(|(_, x)| x.signum() != 0.)
        {
            for (j, y) in b.terms.iter().enumerate().filter(|(_, y)| y.signum() != 0.) {
                let mut t = x.times(y);
                let mut both = i & j;
                while both != 0 {
                    t = t.times(&roots.unwrap()[both.trailing_zeros() as usize]);
                    both &= both - 1;
                }
                terms[i ^ j] = terms[i ^ j].plus(&t);
            }
        }
        Self { roots, terms }
    }
    fn sign(&self) -> Option<f64> {
        Some(
            self.roots
                .map_or_else(|| self.terms[0].signum(), |r| depth::sign(&self.terms, r)),
        )
    }
    fn within<T: 'static>(room: Self::Room, ask: impl FnOnce() -> T) -> T {
        room.within(ask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;
    fn finite(p: [f64; 2]) -> Option<Spot> {
        Some(Spot::new([p[0], 0.], [p[1], 0.]))
    }

    #[test]
    fn both_poles_of_a_face_and_the_rim_are_read_in_every_frame() {
        for swap in [false, true] {
            for sx in [-1., 1.] {
                for sy in [-1., 1.] {
                    let frame = |points: [Option<[f64; 2]>; 3]| {
                        let mut a = points.map(|p| {
                            p.and_then(|[x, y]| {
                                finite(if swap {
                                    [sy * y, sx * x]
                                } else {
                                    [sx * x, sy * y]
                                })
                            })
                        });
                        if (sx != sy) != swap {
                            a.swap(1, 2);
                        }
                        a
                    };
                    // Horizontal lifted circles of conformal radius r:
                    // the chord to the north pole is r/sqrt(1+kr²/4).
                    for (r, north, south) in [
                        (0.5, (1. / 5_f64).sqrt(), (4. / 5_f64).sqrt()),
                        (1., 0.5_f64.sqrt(), 0.5_f64.sqrt()),
                        (2., (4. / 5_f64).sqrt(), (1. / 5_f64).sqrt()),
                    ] {
                        let mut a = frame([Some([r, 0.]), Some([0., -r]), Some([-r, 0.])]);
                        assert_eq!(addressed(4., &a).0, Some(north));
                        a.swap(1, 2);
                        assert_eq!(addressed(4., &a).0, Some(south));
                    }
                    // A meridian meets its equally distant centres on the
                    // equator. A hyperbolic meridian has no circle.
                    let a = frame([Some([0., 0.]), Some([0.5, 0.]), None]);
                    assert_eq!(addressed(4., &a).0, Some(0.5_f64.sqrt()));
                    let a = frame([Some([0., 0.]), Some([0.5, 0.]), Some([0.75, 0.])]);
                    assert_eq!(addressed(-1., &a).0, None);
                    for t in [
                        0.5,
                        2.0_f64.powi(-400),
                        2.0_f64.powi(-700),
                        f64::from_bits(1),
                    ] {
                        let a = frame([Some([0., 0.]), Some([0., t]), Some([t, 0.])]);
                        assert_eq!(addressed(0., &a).0, Some(t * 0.5_f64.sqrt()));
                    }
                    // Radius-one disk clips the circumcentre (1,0) just
                    // past, but not exactly at, closed tangency.
                    for (x, accepted) in [(1., true), (1.0_f64.next_up(), false)] {
                        let a = frame([Some([x, 0.5]), Some([x + 0.5, 0.]), Some([x, -0.5])]);
                        assert_eq!(addressed(0., &a).0, accepted.then_some(0.5));
                    }
                }
            }
        }
    }

    #[test]
    fn a_face_keeps_finite_depth_below_the_affine_chart() {
        let k = -2.0_f64.powi(1000);
        // Equal radii about the pole: every chord to it is exactly 1/2.
        // Rounded affine lifts here would instead stand on the ideal rim.
        let a = [[0.5, 0.], [0., -0.5], [-0.5, 0.]].map(|p| (p, 1.));
        assert_eq!(reach(k, a, true), Some(0.5));
        assert_eq!(reach(k, [a[0], a[2], a[1]], true), None);
        let a = [[0., 0.], [0.5, 0.], [1., 0.]].map(|p| (p, 1.));
        assert_eq!(reach(k, a, true), None);
    }

    #[test]
    fn original_sites_decide_rim_and_rounding_ties() {
        // A meridian on the hemisphere: both equidistant poles are on the rim.
        let meridian = [[0., 0.], [0.5, 0.], [0.75, 0.]].map(|p| (p, 1.));
        for a in [meridian, [meridian[0], meridian[2], meridian[1]]] {
            assert_eq!(from_sites(2., a, false).0, original(2., a, f64::NAN));
            assert!(from_sites(2., a, false).0.is_some());
        }
        // A horizontal face reaches the north pole at the exact Pythagorean
        // hypotenuse (m²+n²)/2^54. It is halfway between adjacent floats.
        let n = 1_i64 << 26;
        let m = n + 1;
        let scale = 2.0_f64.powi(-54);
        let (x, y) = (
            ((m * m - n * n) as f64) * scale,
            ((2 * m * n) as f64) * scale,
        );
        let a = [[x, y], [y, -x], [-x, -y]].map(|p| (p, 1.));
        let even = ((m * m + n * n - 1) as f64) * scale;
        for k in [-1., 1.] {
            assert_eq!(original(k, a, even), Some(even));
            assert_eq!(from_sites(k, a, false), (Some(even), true));
        }
    }

    #[test]
    #[ignore = "release price per addressed face, not a wall-clock assertion"]
    fn price_the_same_faces_with_and_without_the_filter() {
        let faces: Vec<_> = (0..1024)
            .map(|i| {
                let (s, c) = (i as f64 * 2.399963229728653).sin_cos();
                let rotate = |x: f64, y: f64| finite([c * x - s * y, s * x + c * y]);
                [rotate(0.23, 0.11), rotate(0.24, 0.12), rotate(0.26, 0.10)]
            })
            .collect();
        let t = std::time::Instant::now();
        let results: Vec<_> = faces.iter().map(|a| addressed(1., a)).collect();
        let filtered = t.elapsed();
        let t = std::time::Instant::now();
        for (a, (guess, _)) in faces.iter().zip(&results) {
            let want = asked(|room| {
                Face::<Whole>::new(1., a.each_ref().map(|p| row(1., p, room)), room)
                    .exact(guess.unwrap_or(f64::NAN))
            });
            assert_eq!(want, *guess);
        }
        let whole = t.elapsed();
        // Same conformal triples, mapped back to the chart and rounded
        // once to obtain the binary64 sites supplied by a caller.
        let source_fallbacks = faces
            .iter()
            .filter(|a| {
                let sites = a.map(|q| {
                    let [x, y] = q.unwrap().at;
                    let mu = 1. / (1. + 0.25 * (x * x + y * y)).sqrt();
                    ([x * mu, y * mu], mu)
                });
                let (value, exact) = from_sites(1., sites, false);
                assert_eq!(value, original(1., sites, value.unwrap_or(f64::NAN)));
                exact
            })
            .count();
        std::println!(
            "{} faces: {source_fallbacks} source-exact fallbacks; 4 address-exact fallbacks at 44eafa4c",
            faces.len()
        );
        std::println!(
            "{} faces, {} exact fallbacks; bounded {:?}, whole (given the winning float) {:?}",
            faces.len(),
            results.iter().filter(|r| r.1).count(),
            filtered,
            whole
        );
    }
}
