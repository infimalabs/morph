//! Integer example: actual emitted masks are the design row of each report.
use super::{Divider, Run, read};
use morph::determinant_in_place;

const TICKS: usize = 16;
const MENU: [[u64; 2]; 3] = [[3, 3], [3, 1], [2, 2]];
const GAIN_MAX: i64 = 6;
const AMBIENT_MAX: i64 = 3;
const NOISE: i64 = 1;

type Tape = [u8; TICKS];
type Counts = [i64; 3];

fn pulse(divider: &mut Divider, duty: usize) -> Tape {
    let [outer, inner] = MENU[duty];
    let mut masks = [0; TICKS];
    divider.paint(
        Run {
            ticks: TICKS,
            outer,
            inner,
        },
        &mut masks,
    );
    masks
}

fn achieved(masks: &[u8]) -> Counts {
    if masks.iter().all(|&mask| mask == 0) {
        return [0; 3];
    }
    read(masks).unwrap().on.map(|n| n as i64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plant {
    ambient: i64,
    gains: Counts,
}

impl Plant {
    fn integrate(self, masks: &[u8]) -> i64 {
        // Sensor/scorer works tick by tick, independent of the controller row.
        masks
            .iter()
            .map(|&m| {
                self.ambient
                    + if m == 0 {
                        0
                    } else {
                        self.gains[m.trailing_zeros() as usize]
                    }
            })
            .sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    shot: u64,
    end: u64,
    arrives: u64,
    ticks: i64,
    on: Counts,
    lower: i64,
    upper: i64,
    raw: i64,
    clipped: bool,
}

impl Receipt {
    fn admits(self, shot: u64, deadline: u64) -> bool {
        self.shot == shot && self.end <= self.arrives && self.arrives <= deadline && !self.clipped
    }

    fn predict(self, plant: Plant) -> i64 {
        self.ticks * plant.ambient + dot(self.on, plant.gains)
    }

    fn fits(self, plant: Plant) -> bool {
        (self.lower..=self.upper).contains(&self.predict(plant))
    }
}

fn dot(xs: Counts, ys: Counts) -> i64 {
    xs.into_iter().zip(ys).map(|(x, y)| x * y).sum()
}

#[derive(Debug, PartialEq, Eq)]
struct Verdict {
    feasible: usize,
    best: u8,
    ambient: Option<(i64, i64)>,
    contrasts: Option<[(i64, i64); 2]>,
}

impl Verdict {
    fn choice(&self, current: usize) -> Option<usize> {
        if self.best & (1 << current) != 0 {
            Some(current)
        } else if self.best == 0 {
            None
        } else {
            Some(self.best.trailing_zeros() as usize)
        }
    }
}

fn solve(readings: &[Receipt], next: [Counts; 3]) -> Verdict {
    let mut v = Verdict {
        feasible: 0,
        best: 0b111,
        ambient: None,
        contrasts: None,
    };
    for ambient in 0..=AMBIENT_MAX {
        for a in 0..=GAIN_MAX {
            for b in 0..=GAIN_MAX {
                for c in 0..=GAIN_MAX {
                    let plant = Plant {
                        ambient,
                        gains: [a, b, c],
                    };
                    if !readings.iter().all(|&r| r.fits(plant)) {
                        continue;
                    }
                    v.feasible += 1;
                    let (low, _) = v.ambient.unwrap_or((ambient, ambient));
                    v.ambient = Some((low, ambient));
                    let differences = [a - c, b - c];
                    let previous = v.contrasts.unwrap_or(differences.map(|x| (x, x)));
                    v.contrasts = Some(std::array::from_fn(|i| {
                        let (lo, hi) = previous[i];
                        (lo.min(differences[i]), hi.max(differences[i]))
                    }));
                    let values = next.map(|row| dot(row, plant.gains));
                    let peak = values.into_iter().max().unwrap();
                    let best = values
                        .iter()
                        .enumerate()
                        .fold(0, |mask, (i, &value)| mask | (u8::from(value == peak) << i));
                    v.best &= best;
                }
            }
        }
    }
    if v.feasible == 0 {
        v.best = 0;
    }
    v
}

fn determinant(rows: [Counts; 3]) -> i128 {
    determinant_in_place(&mut rows.map(|row| row.map(i128::from))).unwrap()
}

fn forecast(divider: &Divider) -> [Counts; 3] {
    std::array::from_fn(|duty| achieved(&pulse(&mut divider.clone(), duty)))
}

#[path = "pulse_meter/replay.rs"]
mod replay;
pub(crate) use replay::run;

#[cfg(test)]
#[path = "pulse_meter/tests.rs"]
mod tests;
