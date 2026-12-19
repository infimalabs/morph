use super::{Band, Gains, MASS_MAX, NOMINAL, Policy, Stamp, input};

const VERDICT: u8 = 0;
const EXTREMA: u8 = 1;
const READINGS: u8 = 2;
const PACKED: u8 = 3;
const EMPTY: u8 = u8::MAX;
pub(super) const RAW_BYTES: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Load {
    Empty = 0,
    Safe = 1,
    Over = 2,
    Unknown = 3,
}

// Empty is a valid observation, distinct from a missing or malformed frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Evidence(Option<[u8; 2]>);

impl Evidence {
    pub(super) fn query(self, limit: u8) -> Load {
        match self.0 {
            None => Load::Empty,
            Some([_, hi]) if hi <= limit => Load::Safe,
            Some([lo, _]) if lo > limit => Load::Over,
            Some(_) => Load::Unknown,
        }
    }
}

// Empty, then the fifteen possible pairs in order of lower and upper mass.
fn codes() -> impl Iterator<Item = Option<[u8; 2]>> {
    std::iter::once(None)
        .chain((0..=MASS_MAX).flat_map(|lo| (lo..=MASS_MAX).map(move |hi| Some([lo, hi]))))
}

#[derive(Clone, Copy)]
pub(super) struct Capture {
    pub(super) gain: [u8; 2],
    pub(super) skus: u8,
    pub(super) bands: [[i16; 2]; 3], // same-exposure zero, span, tote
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
}

impl Policy {
    pub(super) fn encode(
        self,
        stamp: Stamp,
        capture: Capture,
        frame: &mut [u8; RAW_BYTES],
    ) -> &mut [u8] {
        frame[..2].copy_from_slice(&stamp);
        let [_, _, kind, data @ ..] = frame;
        let used = match self {
            Self::Hold => return &mut [],
            Self::Direct => {
                *kind = READINGS;
                data[..2].copy_from_slice(&capture.gain);
                data[2] = capture.skus;
                for (pair, count) in data[3..]
                    .chunks_exact_mut(2)
                    .zip(capture.bands.into_iter().flatten())
                {
                    pair.copy_from_slice(&count.to_le_bytes());
                }
                RAW_BYTES
            }
            Self::Bounds => {
                *kind = EXTREMA;
                data[..2].copy_from_slice(&capture.extrema().unwrap_or([EMPTY; 2]));
                5
            }
            Self::Verdict => {
                *kind = VERDICT;
                data[0] = Evidence(capture.extrema()).query(NOMINAL) as u8;
                4
            }
            Self::Packed => {
                *kind = PACKED;
                let hull = capture.extrema();
                data[0] = codes().position(|pair| pair == hull).unwrap() as u8;
                4
            }
        };
        &mut frame[..used]
    }
}

fn extrema(mask: u8) -> Option<[u8; 2]> {
    let mut members = (0..=MASS_MAX).filter(|&m| mask & (1 << m) != 0);
    let first = members.next()?;
    Some([first, members.next_back().unwrap_or(first)])
}

pub(super) fn decode(payload: &[u8]) -> Option<Evidence> {
    Some(Evidence(match *payload {
        // Tight hull of all masses consistent with the nominal verdict alone.
        [VERDICT, 0] | [EXTREMA, EMPTY, EMPTY] => None,
        [VERDICT, 1] => Some([0, NOMINAL]),
        [VERDICT, 2] => Some([NOMINAL + 1, MASS_MAX]),
        [VERDICT, 3] => Some([0, MASS_MAX]),
        [PACKED, code] => codes().nth(code.into())?,
        [EXTREMA, lo, hi] if lo <= hi && hi <= MASS_MAX => Some([lo, hi]),
        [READINGS, lo, hi, skus, ref counts @ ..]
            if hi <= input::MAX_GAIN && (1..=input::ALL_SKUS).contains(&skus) =>
        {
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
            extrema(capture.masses()?)
        }
        _ => return None,
    }))
}
