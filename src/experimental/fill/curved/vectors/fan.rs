//! Certify a proposed cyclic order of the supplied cuts, not the completeness
//! of the neighbour search. All enclosures start at the original disk sites.

#[derive(Clone, Copy)]
struct Range(f64, f64);

impl Range {
    fn point(v: f64) -> Self {
        Self(v, v)
    }

    fn minus(self, b: Self) -> Self {
        Self((self.0 - b.1).next_down(), (self.1 - b.0).next_up())
    }

    fn times(self, b: Self) -> Self {
        let ends = [self.0 * b.0, self.0 * b.1, self.1 * b.0, self.1 * b.1];
        if ends.iter().any(|v| !v.is_finite()) {
            return Self(f64::NEG_INFINITY, f64::INFINITY);
        }
        Self(
            ends.into_iter().fold(f64::INFINITY, f64::min).next_down(),
            ends.into_iter().fold(f64::NEG_INFINITY, f64::max).next_up(),
        )
    }

    fn plus(self, b: Self) -> Self {
        self.minus(Self(-b.1, -b.0))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Lift([Range; 3]);

impl Lift {
    pub(super) fn new(k: f64, p: [f64; 2]) -> Self {
        let [x, y] = p.map(Range::point);
        let h = x.times(x).plus(y.times(y)).times(Range::point(0.5));
        let mu2 = Range::point(1.).minus(h.times(Range::point(k)).times(Range::point(0.5)));
        let mu = Range(mu2.0.max(0.).sqrt().next_down(), mu2.1.sqrt().next_up());
        Self([x.times(mu), y.times(mu), h])
    }
}

// A strict outward hinge: the third edge points into the support plane
// oriented by the first two. In the positive section this is a planar turn.
fn outward(o: Lift, a: Lift, b: Lift, c: Lift) -> bool {
    let delta = |p: Lift| [0, 1, 2].map(|j| p.0[j].minus(o.0[j]));
    let (a, b, c) = (delta(a), delta(b), delta(c));
    let term = |i: usize, j: usize, k: usize| a[i].times(b[j].times(c[k]).minus(b[k].times(c[j])));
    term(0, 1, 2).plus(term(1, 2, 0)).plus(term(2, 0, 1)).1 < 0.
}

pub(super) fn certified(lifts: &[Lift], owner: usize, fan: &[usize]) -> bool {
    let n = fan.len();
    if n < 3 {
        return false;
    }
    let turn = |a: usize, b: usize, c: usize| {
        outward(lifts[owner], lifts[fan[a]], lifts[fan[b]], lifts[fan[c]])
    };
    if !turn(0, 1, n - 1) {
        return false;
    }
    // Seen from vertex 0, every interior ray must be in the wedge from 1
    // to n-1, and consecutive rays must advance. This excludes star polygons
    // (local turns alone do not). Strict interior turns then give convexity.
    (2..n - 1).all(|i| turn(0, 1, i) && turn(0, i, n - 1) && turn(i - 1, i, i + 1))
        && (1..n - 1).all(|i| turn(0, i, i + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curvature_hidden_by_address_rounding_does_not_certify_a_diagonal() {
        let t = 2.0_f64.powi(-400);
        for k in [-1., 1.] {
            let lifts =
                [[0., 0.], [t, 0.], [0., t], [t, t], [3. * t, 2. * t]].map(|p| Lift::new(k, p));
            for fan in [[1, 2, 3], [3, 2, 1]] {
                assert!(!certified(&lifts, 0, &fan));
            }
            let ordinary = [[0., 0.], [0., 0.5], [0.5, 0.], [-0.5, -0.5]].map(|p| Lift::new(k, p));
            assert!(certified(&ordinary, 0, &[1, 2, 3]));
            assert!(!certified(&ordinary, 0, &[3, 2, 1]));
        }
    }
}
