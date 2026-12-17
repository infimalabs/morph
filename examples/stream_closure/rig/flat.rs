//! One affine map on the whole marked world-coordinate tuple.
use super::{Math, Point};
use crate::exact::{Q, int};
use crate::runner::HISTORY;

const Z: Q = int(0);
type Marks<const M: usize> = [Point; M];

fn source<const M: usize, const H: usize>(marks: Marks<M>) -> [Q; H] {
    std::array::from_fn(|i| {
        if i == 0 {
            int(1)
        } else {
            marks[(i - 1) / 2][(i - 1) % 2]
        }
    })
}

fn flatten<const M: usize, const N: usize>(marks: Marks<M>) -> [Q; N] {
    std::array::from_fn(|i| marks[i / 2][i % 2])
}

fn unflatten<const N: usize, const M: usize>(output: [Q; N]) -> Marks<M> {
    std::array::from_fn(|i| [output[2 * i], output[2 * i + 1]])
}

#[derive(Clone, Copy)]
struct Row<const N: usize, const H: usize> {
    input: [Q; H],
    output: [Q; N],
}

struct Fit<const N: usize, const H: usize> {
    pivot: [Option<Row<N, H>>; H],
}

impl<const N: usize, const H: usize> Fit<N, H> {
    fn reduce(&self, row: &mut Row<N, H>, work: &mut usize) -> Math<()> {
        for (i, basis) in self.pivot.iter().enumerate() {
            let Some(basis) = basis else { continue };
            let k = row.input[i];
            if k == Z {
                continue;
            }
            row.input[i] = Z;
            for (a, b) in row.input[i + 1..].iter_mut().zip(&basis.input[i + 1..]) {
                *a = a.try_sub(k.try_mul(*b)?)?;
                *work += 1;
            }
            for (a, b) in row.output.iter_mut().zip(basis.output) {
                *a = a.try_sub(k.try_mul(b)?)?;
                *work += 1;
            }
        }
        Ok(())
    }

    fn train<const M: usize>(tape: &[Marks<M>], work: &mut usize) -> Math<Option<Self>> {
        let mut fit = Self { pivot: [None; H] };
        for pair in tape.windows(2) {
            let mut row = Row {
                input: source(pair[0]),
                output: flatten(pair[1]),
            };
            fit.reduce(&mut row, work)?;
            if let Some(i) = row.input.iter().position(|&x| x != Z) {
                let scale = row.input[i];
                row.input[i] = int(1);
                for x in row.input[i + 1..].iter_mut().chain(&mut row.output) {
                    *x = x.try_div(scale)?;
                    *work += 1;
                }
                fit.pivot[i] = Some(row);
            } else if row.output != [Z; N] {
                return Ok(None);
            }
        }
        // All observed destinations except the last were also sources.
        // Refuse a candidate whose last destination escaped that span.
        Ok(fit.predict(*tape.last().unwrap(), work)?.map(|_| fit))
    }

    fn predict<const M: usize>(&self, marks: Marks<M>, work: &mut usize) -> Math<Option<Marks<M>>> {
        let mut row = Row {
            input: source(marks),
            output: [Z; N],
        };
        self.reduce(&mut row, work)?;
        if row.input != [Z; H] {
            return Ok(None);
        }
        for x in &mut row.output {
            *x = Z.try_sub(*x)?;
        }
        Ok(Some(unflatten(row.output)))
    }

    fn dimension(&self) -> usize {
        self.pivot.iter().flatten().count()
    }

    fn words(&self) -> usize {
        self.pivot
            .iter()
            .enumerate()
            .filter(|(_, row)| row.is_some())
            .map(|(i, _)| N + N - i)
            .sum()
    }
}

pub(super) struct Issued<const M: usize> {
    pub(super) primary: Option<Marks<M>>,
    trial: Option<Marks<M>>,
}

pub(super) struct Flat<const M: usize, const N: usize, const H: usize> {
    window: Vec<Marks<M>>,
    active: Option<Fit<N, H>>,
    pending: Option<Fit<N, H>>,
    pub(super) fits: usize,
    pub(super) fit_work: usize,
    pub(super) issue_work: usize,
}

impl<const M: usize, const N: usize, const H: usize> Flat<M, N, H> {
    pub(super) fn new() -> Self {
        const { assert!(N == M * 2 && H == N + 1) };
        Self {
            window: Vec::with_capacity(HISTORY),
            active: None,
            pending: None,
            fits: 0,
            fit_work: 0,
            issue_work: 0,
        }
    }

    pub(super) fn issue(&mut self) -> Math<Issued<M>> {
        let mut forecast =
            |fit: &Fit<N, H>| fit.predict(*self.window.last().unwrap(), &mut self.issue_work);
        Ok(Issued {
            primary: self
                .active
                .as_ref()
                .map(&mut forecast)
                .transpose()?
                .flatten(),
            trial: self.pending.as_ref().map(forecast).transpose()?.flatten(),
        })
    }

    pub(super) fn receive(&mut self, issued: Issued<M>, marks: Option<Marks<M>>) -> Math<()> {
        let Some(marks) = marks else {
            self.window.clear();
            self.active = None;
            self.pending = None;
            return Ok(());
        };
        if issued.primary.is_some_and(|p| p != marks) {
            self.active = None;
        }
        if issued.trial == Some(marks) {
            self.active = self.pending.take();
        }
        self.pending = None;
        if self.window.len() == HISTORY {
            self.window.remove(0);
        }
        self.window.push(marks);
        if self.active.as_ref().is_none_or(|m| m.dimension() > 1) {
            for start in 0..self.window.len().saturating_sub(1) {
                self.fits += 1;
                let Some(model) = Fit::train(&self.window[start..], &mut self.fit_work)? else {
                    continue;
                };
                let dimension = model.dimension();
                if self
                    .pending
                    .as_ref()
                    .or(self.active.as_ref())
                    .is_none_or(|m| dimension < m.dimension())
                {
                    self.pending = Some(model);
                    if dimension == 1 {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    // The caller has just settled an exact prediction from the active map.
    // Drop the fitting tape and tentative coefficients; retain only the
    // confirmed map and the next input, without fitting another suffix.
    pub(super) fn carry(&mut self, marks: Marks<M>) {
        self.pending = None;
        self.window.clear();
        self.window.push(marks);
    }

    pub(super) fn live_words(&self) -> usize {
        N * self.window.len()
            + self.active.as_ref().map_or(0, Fit::words)
            + self.pending.as_ref().map_or(0, Fit::words)
    }

    pub(super) fn history_bytes(&self) -> usize {
        self.window.capacity() * std::mem::size_of::<Marks<M>>()
    }
}
