use super::exact::{Arithmetic, Q, int};

pub(super) type Point = [Q; 2];
pub(super) type Math<T> = Result<T, Arithmetic>;
pub(super) const ZERO: Point = [int(0); 2];

pub(super) fn point([x, y]: [i128; 2]) -> Point {
    [int(x), int(y)]
}

pub(super) fn add(a: Point, b: Point) -> Math<Point> {
    Ok([a[0].try_add(b[0])?, a[1].try_add(b[1])?])
}

pub(super) fn sub(a: Point, b: Point) -> Math<Point> {
    Ok([a[0].try_sub(b[0])?, a[1].try_sub(b[1])?])
}

fn scale(a: Point, k: Q) -> Math<Point> {
    Ok([a[0].try_mul(k)?, a[1].try_mul(k)?])
}

fn det(a: Point, b: Point) -> Math<Q> {
    a[0].try_mul(b[1])?.try_sub(a[1].try_mul(b[0])?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Chart {
    pub(super) origin: Point,
    pub(super) basis: [Point; 2],
    pub(super) rank: usize,
}

impl Chart {
    fn empty(origin: Point) -> Self {
        Self {
            origin,
            basis: [ZERO; 2],
            rank: 0,
        }
    }

    // Choose a nonzero pivot in rank one. Projection uses that pivot, but
    // the consumer must check the lift in both coordinates for membership.
    fn project(self, vector: Point) -> Math<Point> {
        let [a, b] = self.basis;
        Ok(match self.rank {
            0 => ZERO,
            1 => {
                let pivot = usize::from(a[0] == int(0));
                [vector[pivot].try_div(a[pivot])?, int(0)]
            }
            _ => {
                let d = det(a, b)?;
                [det(vector, b)?.try_div(d)?, det(a, vector)?.try_div(d)?]
            }
        })
    }

    fn directions(self, q: Point) -> Math<Point> {
        let mut v = ZERO;
        for (basis, coordinate) in self.basis.into_iter().zip(q).take(self.rank) {
            v = add(v, scale(basis, coordinate)?)?;
        }
        Ok(v)
    }

    pub(super) fn lift(self, q: Point) -> Math<Point> {
        add(self.origin, self.directions(q)?)
    }

    pub(super) fn read(self, p: Point) -> Math<(Point, Point)> {
        let q = self.project(sub(p, self.origin)?)?;
        Ok((q, sub(p, self.lift(q)?)?))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Model {
    pub(super) chart: Chart,
    pub(super) intercept: Point,
    pub(super) columns: [Point; 2],
    pub(super) split: bool,
}

impl Model {
    /// Use only completed pairs. The source points must span this chart;
    /// an independent destination alone cannot identify its transition.
    pub(super) fn fit(tape: &[Point], attempts: &mut usize) -> Math<Option<Self>> {
        let Some((&last, sources)) = tape.split_last() else {
            return Ok(None);
        };
        let Some(&origin) = sources.first() else {
            return Ok(None);
        };
        *attempts += 1;
        let mut chart = Chart::empty(origin);
        let mut witnesses = [0; 2];
        for (i, &source) in sources.iter().enumerate().skip(1) {
            if chart.read(source)?.1 != ZERO {
                chart.basis[chart.rank] = sub(source, origin)?;
                witnesses[chart.rank] = i;
                chart.rank += 1;
                if chart.rank == 2 {
                    break;
                }
            }
        }
        if chart.read(last)?.1 != ZERO {
            return Ok(None);
        }
        let intercept = chart.read(tape[1])?.0;
        let mut columns = [ZERO; 2];
        for k in 0..chart.rank {
            columns[k] = sub(chart.read(tape[witnesses[k] + 1])?.0, intercept)?;
        }
        let model = Self {
            chart,
            intercept,
            columns,
            split: false,
        };
        for pair in tape.windows(2) {
            if model.predict(pair[0])? != Some(pair[1]) {
                return Ok(None);
            }
        }
        Ok(Some(model))
    }

    pub(super) fn coefficients(self) -> usize {
        let rank = self.chart.rank;
        if self.split {
            2 * rank
        } else {
            rank * (rank + 1)
        }
    }

    pub(super) fn multiply_adds(self) -> usize {
        let rank = self.chart.rank;
        if self.split { rank } else { rank * rank }
    }

    pub(super) fn predict(self, p: Point) -> Math<Option<Point>> {
        let (q, residual) = self.chart.read(p)?;
        if residual != ZERO {
            return Ok(None);
        }
        let mut next = self.intercept;
        if self.split {
            for k in 0..2 {
                next[k] = next[k].try_add(self.columns[k][k].try_mul(q[k])?)?;
            }
        } else {
            for (column, value) in self.columns.into_iter().zip(q).take(self.chart.rank) {
                for (out, coefficient) in next.iter_mut().zip(column).take(self.chart.rank) {
                    *out = out.try_add(coefficient.try_mul(value)?)?;
                }
            }
        }
        Ok(Some(self.chart.lift(next)?))
    }

    /// Unique predecessor on the fitted affine support, not in a hidden
    /// ambient state. A constant observed suffix supplies no inverse evidence.
    pub(super) fn previous(self, p: Point) -> Math<Option<Point>> {
        let (q, residual) = self.chart.read(p)?;
        if residual != ZERO
            || match self.chart.rank {
                1 => self.columns[0][0] == int(0),
                2 => det(self.columns[0], self.columns[1])? == int(0),
                _ => true,
            }
        {
            return Ok(None);
        }
        let image = Chart {
            origin: self.intercept,
            basis: self.columns,
            rank: self.chart.rank,
        };
        let (prior, rest) = image.read(q)?;
        if rest != ZERO {
            return Ok(None);
        }
        Ok(Some(self.chart.lift(prior)?))
    }

    /// Two distinct rational eigenvalues certify two unique invariant lines
    /// (up to scale and order) for this *fitted* transition. A repeated mode
    /// cannot certify that split, even if any pair of lines would work.
    pub(super) fn split(self) -> Math<Result<Self, &'static str>> {
        let [a, b] = self.columns;
        let tr = a[0].try_add(b[1])?;
        let disc = tr.try_mul(tr)?.try_sub(int(4).try_mul(det(a, b)?)?)?;
        let (n, d) = disc.parts();
        if n == 0 {
            return Ok(Err("repeated/shared mode"));
        }
        if n < 0 {
            return Ok(Err("no real invariant lines"));
        }
        let ns = (n as u128).isqrt() as i128;
        let ds = (d as u128).isqrt() as i128;
        if ns * ns != n || ds * ds != d {
            return Ok(Err("directions not represented by exact rationals"));
        }
        let root = Q::try_new(ns, ds)?;
        let eigen = [
            tr.try_sub(root)?.try_div(int(2))?,
            tr.try_add(root)?.try_div(int(2))?,
        ];
        let mut vectors = [ZERO; 2];
        for (v, lambda) in vectors.iter_mut().zip(eigen) {
            // Perpendicular to a nonzero row of A - λI.
            let row = [a[0].try_sub(lambda)?, b[0]];
            let row = if row == ZERO {
                [a[1], b[1].try_sub(lambda)?]
            } else {
                row
            };
            *v = [int(0).try_sub(row[1])?, row[0]];
            let av = add(scale(a, v[0])?, scale(b, v[1])?)?;
            assert_eq!(av, scale(*v, lambda)?);
        }
        let coords = Chart {
            origin: ZERO,
            basis: vectors,
            rank: 2,
        };
        Ok(Ok(Self {
            chart: Chart {
                origin: self.chart.origin,
                basis: [
                    self.chart.directions(vectors[0])?,
                    self.chart.directions(vectors[1])?,
                ],
                rank: 2,
            },
            intercept: coords.project(self.intercept)?,
            columns: [[eigen[0], int(0)], [int(0), eigen[1]]],
            split: true,
        }))
    }
}
