//! The receiver works on positive counts, not the planted optical direction.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Below,
    Tie,
    Above,
}

#[derive(Clone, Copy)]
pub(super) struct Counts {
    pub(super) xy: [u16; 2],
    pub(super) error: u8,
}

impl Counts {
    fn band(self) -> Option<[[i64; 2]; 2]> {
        let error = i64::from(self.error);
        let [x, y] = self.xy.map(i64::from);
        (x > error && y > error).then_some([[x - error, x + error], [y - error, y + error]])
    }
}

pub(super) const PRIOR: [[i64; 2]; 2] = [[1, 2]; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Margin(pub(super) i64, pub(super) i64);

impl Margin {
    pub(super) fn decide(self) -> Option<Side> {
        match self {
            Self(lo, _) if lo > 0 => Some(Side::Above),
            Self(_, hi) if hi < 0 => Some(Side::Below),
            Self(0, 0) => Some(Side::Tie),
            _ => None,
        }
    }
}

pub(super) fn margin(scene: Counts, pilot: Option<Counts>) -> Option<Margin> {
    let [[sx_lo, sx_hi], [sy_lo, sy_hi]] = scene.band()?;
    let [[px_lo, px_hi], [py_lo, py_hi]] = match pilot {
        Some(pilot) => pilot.band()?,
        None => PRIOR,
    };
    Some(Margin(
        sy_lo * px_lo - sx_hi * py_hi,
        sy_hi * px_hi - sx_lo * py_lo,
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stamp {
    pub(super) job: u8,
    pub(super) epoch: u8,
    pub(super) sample: u8,
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Scene = 1,
    Pilot = 2,
    Fine = 3,
    Direct = 4,
}

impl Stamp {
    fn encode(self, kind: Kind) -> [u8; 4] {
        [kind as u8, self.job, self.epoch, self.sample]
    }

    fn decode([_, job, epoch, sample]: [u8; 4]) -> Self {
        Self { job, epoch, sample }
    }
}

pub(super) fn encode(kind: Kind, stamp: Stamp, counts: Counts) -> [u8; 9] {
    let [x, y] = counts.xy.map(u16::to_be_bytes);
    let [kind, job, epoch, sample] = stamp.encode(kind);
    [
        kind,
        job,
        epoch,
        sample,
        counts.error,
        x[0],
        x[1],
        y[0],
        y[1],
    ]
}

pub(super) fn decode(bytes: &[u8], kind: Kind, expected: Stamp) -> Option<Counts> {
    let &[tag, job, epoch, sample, error, xh, xl, yh, yl] = bytes else {
        return None;
    };
    let counts = Counts {
        xy: [u16::from_be_bytes([xh, xl]), u16::from_be_bytes([yh, yl])],
        error,
    };
    (tag == kind as u8
        && Stamp::decode([tag, job, epoch, sample]) == expected
        && counts.band().is_some())
    .then_some(counts)
}

pub(super) fn encode_side(stamp: Stamp, side: Side) -> [u8; 5] {
    let code = match side {
        Side::Below => 0,
        Side::Tie => 1,
        Side::Above => 2,
    };
    let [kind, job, epoch, sample] = stamp.encode(Kind::Direct);
    [kind, job, epoch, sample, code]
}

pub(super) fn decode_side(bytes: &[u8], expected: Stamp) -> Option<Side> {
    let &[kind, job, epoch, sample, code] = bytes else {
        return None;
    };
    if kind != Kind::Direct as u8 || Stamp::decode([kind, job, epoch, sample]) != expected {
        return None;
    }
    match code {
        0 => Some(Side::Below),
        1 => Some(Side::Tie),
        2 => Some(Side::Above),
        _ => None,
    }
}
