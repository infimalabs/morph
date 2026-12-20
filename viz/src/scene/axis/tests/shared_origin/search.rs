// Bounded replay on exact binary64 input histories. Intervals enclose arithmetic
// on those inputs, not errors in the placement or in replacing arcs by chords.
const MASS: u32 = 1 << 24;

#[derive(Clone, Copy)]
struct Span(f64, f64);

impl Span {
    const ZERO: Self = Self(0., 0.);

    fn exact(x: f64) -> Self {
        Self(x, x)
    }

    fn add(self, other: Self) -> Self {
        Self((self.0 + other.0).next_down(), (self.1 + other.1).next_up())
    }

    fn sub(self, other: Self) -> Self {
        Self((self.0 - other.1).next_down(), (self.1 - other.0).next_up())
    }

    fn scale(self, weight: f64) -> Self {
        Self((self.0 * weight).next_down(), (self.1 * weight).next_up())
    }

    fn square(self) -> Self {
        let low = if self.0 <= 0. && self.1 >= 0. {
            0.
        } else {
            self.0.abs().min(self.1.abs())
        };
        let high = self.0.abs().max(self.1.abs());
        Self((low * low).next_down(), (high * high).next_up())
    }
}

pub(super) type Point<const D: usize> = [f64; D];
pub(super) type Weights = Vec<(usize, u32)>;

pub(super) fn distance<const D: usize>(a: &Point<D>, b: &Point<D>) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum()
}

fn enclosed<const D: usize>(a: &Point<D>, b: &Point<D>) -> Span {
    a.iter().zip(b).fold(Span::ZERO, |sum, (&x, &y)| {
        sum.add(Span::exact(x).sub(Span::exact(y)).square())
    })
}

#[derive(Debug, Default)]
pub(super) struct Bill {
    pub probes: usize,
    pub distances: usize,
    pub witnesses: usize,
    pub active_reads: usize,
}

#[derive(Debug)]
pub(super) enum Decision<const D: usize> {
    Fits(Point<D>, f64),
    Refused(f64), // Result::weights is the witness on original histories.
    Unresolved { low: f64, high: f64 },
}

pub(super) struct Result<const D: usize> {
    pub verdict: Decision<D>,
    pub weights: Weights,
    pub bill: Bill,
}

fn mass(units: u32) -> f64 {
    f64::from(units) / f64::from(MASS)
}

// Dense stable label IDs are distinct from group membership. Groups
// partition the IDs, and `labels[id]` is the current original.
pub(super) fn decide<const D: usize>(
    labels: &[Point<D>],
    owners: &[Vec<usize>],
    seed: Option<Weights>,
    limit2: f64,
    rounds: usize,
) -> Result<D> {
    // Fixtures bound all coordinates by 8, so interval operations cannot
    // overflow. There is no public interface for arbitrary external inputs.
    debug_assert!(labels.iter().flatten().all(|x| x.abs() <= 8.));
    let mut weights = seed.unwrap_or_else(|| vec![(0, MASS)]);
    let mut bill = Bill::default();
    let mut low: f64 = 0.;
    let mut high = f64::INFINITY;
    for _ in 0..rounds {
        bill.active_reads += weights.len();
        let mut center = [0.; D];
        for &(id, units) in &weights {
            for (c, &x) in center.iter_mut().zip(&labels[id]) {
                *c += mass(units) * x;
            }
        }
        // Each child proposes an original farthest ID and its lower score
        // plus an upper enclosure for the entire child. Overlapping scores
        // need not resolve the farthest identity to certify the limit.
        let (mut far, mut upper) = ((0, f64::NEG_INFINITY), 0_f64);
        for group in owners.iter().filter(|g| !g.is_empty()) {
            bill.probes += 1;
            let mut winner = (0, f64::NEG_INFINITY);
            let mut child_upper: f64 = 0.;
            for &id in group {
                bill.distances += 1;
                let bound = enclosed(&labels[id], &center);
                choose_far(&mut winner, id, bound.0);
                child_upper = child_upper.max(bound.1);
            }
            bill.witnesses += 1;
            choose_far(&mut far, winner.0, winner.1);
            upper = upper.max(child_upper);
        }
        high = high.min(upper);
        if upper <= limit2 {
            return Result {
                verdict: Decision::Fits(center, upper),
                weights,
                bill,
            };
        }
        bill.active_reads += weights.len();
        let lower = dual(labels, &weights, &center);
        low = low.max(lower);
        if lower > limit2 {
            return Result {
                verdict: Decision::Refused(lower),
                weights,
                bill,
            };
        }
        bill.active_reads += weights.len() + 1;
        if !advance(labels, &mut weights, &center, far) {
            break;
        }
    }
    Result {
        verdict: Decision::Unresolved { low, high },
        weights,
        bill,
    }
}

fn choose_far(winner: &mut (usize, f64), id: usize, score: f64) {
    if score > winner.1 || (score == winner.1 && id < winner.0) {
        *winner = (id, score);
    }
}

fn dual<const D: usize>(labels: &[Point<D>], weights: &Weights, c: &Point<D>) -> f64 {
    let mut sum = Span::ZERO;
    let mut offset = [Span::ZERO; D];
    for &(id, units) in weights {
        let w = mass(units);
        let q = &labels[id];
        sum = sum.add(enclosed(q, c).scale(w));
        for ((m, &x), &y) in offset.iter_mut().zip(q).zip(c) {
            *m = m.add(Span::exact(x).sub(Span::exact(y)).scale(w));
        }
    }
    sum.sub(
        offset
            .into_iter()
            .fold(Span::ZERO, |s, d| s.add(d.square())),
    )
    .0
}

// Pairwise ascent: transfer mass from the cheapest active label to the
// farthest original. Round the suggested step onto an exact simplex grid.
fn advance<const D: usize>(
    labels: &[Point<D>],
    weights: &mut Weights,
    center: &Point<D>,
    (to, far): (usize, f64),
) -> bool {
    let (at, near) = weights
        .iter()
        .enumerate()
        .map(|(i, &(id, _))| (i, distance(&labels[id], center)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let (from, available) = weights[at];
    let span = distance(&labels[to], &labels[from]);
    if span == 0. {
        return false;
    }
    let moved = ((far - near) / (2. * span) * f64::from(MASS)).round() as u32;
    let moved = moved.min(available);
    if moved == 0 {
        return false;
    }
    if moved == available {
        weights.remove(at);
    } else {
        weights[at].1 -= moved;
    }
    if let Some(existing) = weights.iter_mut().find(|(id, _)| *id == to) {
        existing.1 += moved;
    } else {
        weights.push((to, moved));
    }
    true
}
