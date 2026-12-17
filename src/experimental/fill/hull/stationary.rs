//! Stationary chord maxima on a cap beyond a hemisphere. All comparisons
//! use its defining sites; no point on an edge is constructed.

use super::{Number, Slab, Whole, asked, depth, raised};
use std::vec::Vec;

// Unit direction (√(kM) p, z), where M and z are dyadic. Absorb a pole's
// zero radical into its horizontal coefficients so sign() only sees M > 0.
struct Ray<'s> {
    pole: bool,
    p: [Whole<'s>; 2],
    m: Whole<'s>,
    z: Whole<'s>,
}

impl<'s> Ray<'s> {
    fn new(k: f64, (p, mu): ([f64; 2], f64), room: &'s Slab<'s>) -> Self {
        let of = |v: f64| Whole::of(v, room);
        let p = p.map(of);
        let h = p[0]
            .times(&p[0])
            .plus(&p[1].times(&p[1]))
            .times(&of(0.25 * k));
        let m = of(1.).minus(&h);
        if mu == 0. || m.signum() <= 0. {
            return Self {
                pole: true,
                p: [Whole::zero(room); 2],
                m: of(1.),
                z: of(-1.),
            };
        }
        Self {
            pole: false,
            p,
            m,
            z: of(1.).minus(&h.plus(&h)),
        }
    }

    // The radical coefficient of the two directions' dot product.
    fn horizontal(&self, q: &Self, k: &Whole<'s>) -> Whole<'s> {
        self.p[0]
            .times(&q.p[0])
            .plus(&self.p[1].times(&q.p[1]))
            .times(k)
    }
}

/// Squared reach. A maximum on the rim or a face corner is handled by the
/// respective candidate, including endpoints of an antipodal pair's edge.
/// A cap no larger than a hemisphere has no such interior maximum:
/// the opposite of a sum of northern directions is southern.
pub(in crate::experimental::fill) fn square(
    k: f64,
    site: ([f64; 2], f64),
    neighbours: impl Iterator<Item = ([f64; 2], f64)> + Clone,
) -> f64 {
    if k <= 2. {
        return 0.;
    }
    asked(|room| {
        let of = |v: f64| Whole::of(v, room);
        let p = Ray::new(k, site, room);
        let others: Vec<_> = (neighbours.clone())
            .filter(|&(q, _)| q != site.0)
            .map(|q| Ray::new(k, q, room))
            .filter(|q| !(p.pole && q.pole))
            .collect();
        let below = of(0.5 * k - 1.);
        if others.is_empty() {
            return if below.minus(&p.z).signum() >= 0. {
                4. / k
            } else {
                0.
            };
        }
        let curvature = of(k);
        let below2 = below.times(&below);
        let one = of(1.);
        let mut best = 0.0_f64;
        let mut all_antipodal = true;
        for (i, q) in others.iter().enumerate() {
            // T = |P+Q|² = 2(1+P·Q); only its horizontal term has a radical.
            let z = p.z.plus(&q.z);
            let zz = p.z.times(&q.z);
            let h = p.horizontal(q, &curvature);
            let m = p.m.times(&q.m);
            let a = one.plus(&zz);
            let t = [a.plus(&a), h.plus(&h)];
            if z.signum() == 0. && depth::sign(&t, &[m]) == 0. {
                continue;
            }
            all_antipodal = false;
            if z.signum() > 0.
                && depth::sign(
                    &[below2.times(&t[0]).minus(&z.times(&z)), below2.times(&t[1])],
                    &[m],
                ) < 0.
            {
                continue;
            }
            // S keeps −(P+Q)/√T iff S·(P+Q) − (1+P·Q) ≥ 0. Three pair
            // products of roots occur, selected by masks 011, 101 and 110.
            if others.iter().enumerate().all(|(j, s)| {
                if i == j {
                    return true;
                }
                let mut parts = [Whole::zero(room); 8];
                parts[0] = s.z.times(&z).minus(&a);
                parts[3] = parts[3].minus(&h);
                parts[5] = s.horizontal(&p, &curvature);
                parts[6] = s.horizontal(q, &curvature);
                depth::sign(&parts, &[p.m, q.m, s.m]) >= 0.
            }) {
                let (mantissa, power) = depth::value(&t, &[m]);
                best = best.max((2. + raised(mantissa, power).sqrt()) / k);
            }
        }
        if all_antipodal { 2. / k } else { best }
    })
}

#[test]
fn source_equator_and_closed_pole_keep_their_exact_ties() {
    // These dyadic chart sites have z=0 exactly, although their plane
    // addresses divide by √(1/2). Opposite directions have T=0.
    let mu = 0.5_f64.sqrt();
    let p = ([0.5, 0.5], mu);
    let opposite = ([-0.5, -0.5], mu);
    let adjacent = ([-0.5, 0.5], mu);
    assert_eq!(square(4., p, [opposite].into_iter()), 0.5);
    assert_eq!(square(4., p, [opposite, adjacent].into_iter()), 0.);
    let pole = ([1., 0.], 0.);
    assert_eq!(square(4., pole, [([0., 1.], 0.)].into_iter()), 1.);
}
