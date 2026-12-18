//! Normalized complex projections and exact half-open phase bins.

pub(super) type Direction = [u8; 3];
pub(super) const DIRECTIONS: [Direction; 3] = [[2, 1, 0], [1, 2, 0], [1, 0, 2]];
pub(super) type Mask = u8;
pub(super) const ALL: Mask = (1 << DIRECTIONS.len()) - 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Opening,
    Precision,
    Near,
    NearFine,
    Alternate,
    Direct,
}

pub(super) const MENU: [Mode; 5] = [
    Mode::Precision,
    Mode::Near,
    Mode::NearFine,
    Mode::Alternate,
    Mode::Direct,
];
pub(super) const MODES: [Mode; 6] = [
    Mode::Opening,
    Mode::Precision,
    Mode::Near,
    Mode::NearFine,
    Mode::Alternate,
    Mode::Direct,
];

pub(super) type Ray = [i64; 2]; // positive real, then imaginary coordinate
pub(super) const COARSE: [Ray; 1] = [[1, 1]];
pub(super) const FINE: [Ray; 7] = [[4, 1], [2, 1], [64, 33], [4, 3], [1, 1], [1, 2], [1, 3]];
pub(super) const BLIND: [Ray; 3] = [[2, 1], [2, 1], [1, 3]];
pub(super) const TILTED: [Ray; 3] = [[32, 16], [32, 17], [16, 48]];
pub(super) const OTHER: [Ray; 3] = [[3, 0], [0, 4], [0, 0]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Word {
    Dark,
    Phase(u8),
    Vector(Direction),
}

impl Mode {
    pub(super) fn form(self) -> Option<[Ray; 3]> {
        match self {
            Self::Opening | Self::Precision => Some(BLIND),
            Self::Near | Self::NearFine => Some(TILTED),
            Self::Alternate => Some(OTHER),
            Self::Direct => None,
        }
    }

    pub(super) fn cuts(self) -> &'static [Ray] {
        match self {
            Self::Precision | Self::NearFine => &FINE,
            _ => &COARSE,
        }
    }

    pub(super) fn source(self) -> u8 {
        match self {
            Self::Opening | Self::Precision => 0,
            Self::Near | Self::NearFine => 1,
            Self::Alternate => 2,
            Self::Direct => 3,
        }
    }

    pub(super) fn price(self) -> (u8, u8) {
        match self {
            Self::Opening => (0, 0),
            Self::Precision => (2, 0),
            Self::Near => (1, 1),
            Self::NearFine => (4, 1),
            Self::Alternate => (2, 1),
            Self::Direct => (6, 0),
        }
    }

    pub(super) fn phase_bits(self) -> u8 {
        if self.cuts().len() == FINE.len() {
            3
        } else {
            1
        }
    }

    pub(super) fn encode(self, measured: Ray) -> Word {
        assert!(measured[0] > 0);
        Word::Phase(
            self.cuts()
                .iter()
                .take_while(|&&ray| cross(ray, measured) >= 0)
                .count() as u8,
        )
    }
}

fn cross([a, b]: Ray, [x, y]: Ray) -> i64 {
    a * y - b * x
}

pub(super) fn disk(form: [Ray; 3], direction: Direction) -> (Ray, i64) {
    let p = direction.map(i64::from);
    let norm = || p.iter().map(|x| x * x).sum::<i64>();
    let form_norm = form.iter().flatten().map(|c| c * c).sum::<i64>();
    let raw = std::array::from_fn(|j| form.iter().zip(p).map(|(c, x)| c[j] * x).sum());
    (raw, form_norm * norm())
}

// Squared error in normalized projected coordinates, not detector counts.
#[derive(Clone, Copy)]
pub(super) struct RadiusSq(pub(super) i64, pub(super) i64);
pub(super) const SMALL: RadiusSq = RadiusSq(1, 2048 * 2048);
pub(super) const TANGENCY: RadiusSq = RadiusSq(2, 125);

pub(super) fn words(mode: Mode, direction: Direction, RadiusSq(num, den): RadiusSq) -> Mask {
    let (center, scale_sq) = disk(mode.form().unwrap(), direction);
    // This finite catalog is in the right half-plane even after error.
    assert!(center[0] > 0 && center[0] * center[0] * den > num * scale_sq);
    let bound = |ray: Ray| {
        let side = cross(ray, center);
        let lhs = side * side * den;
        let rhs = num * scale_sq * ray.iter().map(|v| v * v).sum::<i64>();
        (side, lhs.cmp(&rhs))
    };
    let cuts = mode.cuts();
    (0..=cuts.len())
        .filter(|&bin| {
            // A closed disk can touch the included lower ray but not an
            // excluded upper ray. Its slope set is an interval.
            let lower = bin == 0 || {
                let (side, dist) = bound(cuts[bin - 1]);
                side >= 0 || !dist.is_gt()
            };
            let upper = bin == cuts.len() || {
                let (side, dist) = bound(cuts[bin]);
                side < 0 || dist.is_lt()
            };
            lower && upper
        })
        .fold(0, |set, bin| set | (1 << bin))
}

pub(super) fn support(mode: Mode, word: Word, radius: RadiusSq) -> Mask {
    DIRECTIONS
        .iter()
        .enumerate()
        .filter(|&(_, &p)| match word {
            Word::Dark => true, // A dark receipt conveys no direction in this model.
            Word::Phase(bin) => words(mode, p, radius) & (1 << bin) != 0,
            Word::Vector(vector) => vector == p,
        })
        .fold(0, |set, (i, _)| set | (1 << i))
}
