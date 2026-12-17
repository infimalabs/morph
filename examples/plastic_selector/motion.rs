//! Scorer-only translations of a channel/lag grid. They never enter an address generator.
use super::{N, Point, SEED, SQRT2_RECIP, splitmix};

pub(super) const FAMILIES: [&str; 8] = [
    "static",
    "commensurate",
    "irrational",
    "superposed",
    "reversing",
    "resize",
    "rattling",
    "permuted",
];
pub(super) type Offset = (i16, i16);

pub(super) struct Motion {
    pub family: usize,
    pub a: i16,
    pub b: i16,
    pub offsets: [Offset; N],
}

impl Motion {
    pub fn floor_rates(a: i16, b: i16) -> Self {
        Self {
            family: 1,
            a,
            b,
            offsets: std::array::from_fn(|t| (t as i16 / a, t as i16 / b)),
        }
    }
}

fn walk(increments: &[Offset; N]) -> [Offset; N] {
    let mut xy = (0, 0);
    std::array::from_fn(|i| {
        xy.0 += increments[i].0;
        xy.1 += increments[i].1;
        xy
    })
}

#[cfg(test)]
#[path = "rattle_alarm.rs"]
mod rattle_alarm;

fn rattle(seed: u64) -> [Offset; N] {
    let mut sign = 1i16;
    let velocity: [i16; N + 3] = std::array::from_fn(|i| {
        if splitmix(seed ^ 0x5357_4954_4348 ^ i as u64) & 3 != 0 {
            sign = -sign;
        }
        sign
    });
    std::array::from_fn(|i| (velocity[i + 3], -velocity[i]))
}

fn shuffle(increments: &mut [Offset], seed: u64) {
    for i in (1..increments.len()).rev() {
        let j = ((u128::from(splitmix(seed ^ 0x5041_4952 ^ i as u64)) * (i + 1) as u128) >> 64)
            as usize;
        increments.swap(i, j);
    }
}

pub(super) fn motions() -> Vec<Motion> {
    let mut motions = Vec::with_capacity(71);
    motions.push(Motion {
        family: 0,
        a: 0,
        b: 0,
        offsets: [(0, 0); N],
    });
    for a in 2..=9 {
        for b in 2..=9 {
            motions.push(Motion::floor_rates(a, b));
        }
    }
    // Integer parts of t/sqrt(2), t/sqrt(3), using the nearest Q64 step.
    let irrational: Point = (SQRT2_RECIP, 0x93cd_3a2c_8198_e269);
    for family in 2..=5 {
        let offsets = std::array::from_fn(|index| {
            let t = index as i16;
            let triangle = |period: i16| {
                let u = t % (2 * period);
                u.min(2 * period - u)
            };
            match family {
                2 => (
                    ((index as u128 * u128::from(irrational.0)) >> 64) as i16,
                    ((index as u128 * u128::from(irrational.1)) >> 64) as i16,
                ),
                3 => (t / 2 - t / 13, t / 3 + t / 19),
                4 => (triangle(17) / 2, -triangle(29) / 3),
                5 => (t / 5, -t / 7),
                _ => unreachable!(),
            }
        });
        motions.push(Motion {
            family,
            a: 0,
            b: 0,
            offsets,
        });
    }
    // A shared velocity reverses with probability 3/4; lag sees the opposite
    // velocity three ticks later. Fisher-Yates moves the *pairs*, not each axis.
    let mut increments = rattle(SEED);
    motions.push(Motion {
        family: 6,
        a: 0,
        b: 0,
        offsets: walk(&increments),
    });
    shuffle(&mut increments, SEED);
    motions.push(Motion {
        family: 7,
        a: 0,
        b: 0,
        offsets: walk(&increments),
    });
    assert_eq!(
        motions[motions.len() - 2].offsets[N - 1],
        motions[motions.len() - 1].offsets[N - 1]
    );
    motions
}
