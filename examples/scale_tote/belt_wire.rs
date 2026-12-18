use super::{Band, Gains, MASS_MAX, Stamp};

const VERDICT: u8 = 0;
const EXTREMA: u8 = 1;
const READINGS: u8 = 2;
const EMPTY: u8 = u8::MAX;
const REFERENCE_COUNT: usize = 2;
const COUNT_BANDS: usize = REFERENCE_COUNT + 1;
const RAW_HEADER: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Load {
    Empty,
    Safe,
    Over,
    Unknown,
}

impl Load {
    fn code(self) -> u8 {
        match self {
            Self::Empty => 0,
            Self::Safe => 1,
            Self::Over => 2,
            Self::Unknown => 3,
        }
    }

    fn decode(code: u8) -> Option<Self> {
        Some(match code {
            0 => Self::Empty,
            1 => Self::Safe,
            2 => Self::Over,
            3 => Self::Unknown,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Evidence {
    Nominal(Load),
    Extrema(Option<[u8; 2]>),
}

impl Evidence {
    pub(super) fn query(self, nominal: u8, limit: u8) -> Load {
        match self {
            Self::Nominal(Load::Safe) if limit >= nominal => Load::Safe,
            Self::Nominal(Load::Over) if limit <= nominal => Load::Over,
            Self::Nominal(Load::Empty) | Self::Extrema(None) => Load::Empty,
            Self::Extrema(Some([_, hi])) if hi <= limit => Load::Safe,
            Self::Extrema(Some([lo, _])) if lo > limit => Load::Over,
            _ => Load::Unknown,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Capture {
    pub(super) gain: [u8; 2],
    pub(super) skus: u8,
    pub(super) bands: [[i16; 2]; COUNT_BANDS], // same-exposure zero, span, tote
}

impl Capture {
    pub(super) fn masses(self) -> Option<u8> {
        let [lo, hi] = self.gain.map(i32::from);
        let [zero, span, tote] = self.bands.map(|band| band.map(i32::from));
        let rows = [
            Band::new(0, zero[0], zero[1])?,
            Band::new(i32::from(MASS_MAX), span[0], span[1])?,
        ];
        let gain = Gains::new(lo, hi)?;
        let tote = Band::new(0, tote[0], tote[1])?;
        let members = gain.candidates(&rows, tote, (0..=MASS_MAX).map(i32::from));
        Some(
            members
                .into_iter()
                .flatten()
                .fold(0, |mask, mass| mask | (self.skus & (1 << mass))),
        )
    }

    pub(super) fn extrema(self) -> Option<[u8; 2]> {
        extrema(self.masses()?)
    }

    pub(super) fn nominal_frame(self, stamp: Stamp, limit: u8) -> Vec<u8> {
        let pick = Evidence::Extrema(self.extrema()).query(limit, limit);
        [stamp[0], stamp[1], VERDICT, pick.code()].into()
    }

    pub(super) fn bounds_frame(self, stamp: Stamp) -> Vec<u8> {
        let [lo, hi] = self.extrema().unwrap_or([EMPTY; 2]);
        [stamp[0], stamp[1], EXTREMA, lo, hi].into()
    }

    pub(super) fn direct_frame(self, stamp: Stamp) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(RAW_HEADER + COUNT_BANDS * 2 * size_of::<i16>());
        bytes.extend([
            stamp[0],
            stamp[1],
            READINGS,
            self.gain[0],
            self.gain[1],
            self.skus,
        ]);
        bytes.extend(self.bands.into_iter().flatten().flat_map(i16::to_le_bytes));
        bytes
    }
}

fn extrema(mask: u8) -> Option<[u8; 2]> {
    let mut members = (0..=MASS_MAX).filter(|&m| mask & (1 << m) != 0);
    let first = members.next()?;
    Some([first, members.next_back().unwrap_or(first)])
}

pub(super) fn decode(payload: &[u8]) -> Option<Evidence> {
    match *payload {
        [VERDICT, code] => Some(Evidence::Nominal(Load::decode(code)?)),
        [EXTREMA, EMPTY, EMPTY] => Some(Evidence::Extrema(None)),
        [EXTREMA, lo, hi] if lo <= hi && hi <= MASS_MAX => Some(Evidence::Extrema(Some([lo, hi]))),
        [READINGS, lo, hi, skus, ref counts @ ..] => {
            let bands = counts.as_chunks::<4>();
            let ([zero, span, tote], []) = bands else {
                return None;
            };
            let signed =
                |&[a, b, c, d]: &[u8; 4]| [i16::from_le_bytes([a, b]), i16::from_le_bytes([c, d])];
            let capture = Capture {
                gain: [lo, hi],
                skus,
                bands: [zero, span, tote].map(signed),
            };
            Some(Evidence::Extrema(extrema(capture.masses()?)))
        }
        _ => None,
    }
}
