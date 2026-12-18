use super::{END, ESC};

pub(super) const STREAMS: usize = 2;
pub(super) const RELEASE_GAP: usize = 80;
const BURST: usize = 12;

#[derive(Clone, Copy)]
pub(super) struct Stamp {
    pub release: usize,
    pub due: usize,
}

#[derive(Default)]
pub(super) struct Input {
    pub bytes: Vec<u8>,
    pub stamps: Vec<Stamp>,
}

pub(super) struct Tape {
    pub cap: usize,
    pub streams: [Input; STREAMS],
}

impl Tape {
    pub fn lengths(&self) -> [usize; STREAMS] {
        self.streams.each_ref().map(|s| s.bytes.len())
    }

    pub fn training(&self) -> [usize; STREAMS] {
        // A prefix is isolated before any later release. No inspection of
        // later payloads is needed to choose the training cut.
        self.streams
            .each_ref()
            .map(|s| s.stamps.partition_point(|r| r.release < RELEASE_GAP))
    }

    fn add(
        &mut self,
        id: usize,
        release: usize,
        due: usize,
        bytes: impl IntoIterator<Item = u8>,
    ) -> Result<(), &'static str> {
        let s = self.streams.get_mut(id).ok_or("stream must be 0 or 1")?;
        if due < release
            || due > usize::from(u16::MAX)
            || s.stamps.last().is_some_and(|old| release < old.release)
        {
            return Err("need nondecreasing releases and release <= deadline <= 65535");
        }
        let start = s.bytes.len();
        s.bytes.extend(bytes);
        let end = s.bytes.len();
        if start == end || end > usize::from(u16::MAX) {
            return Err("each release needs payload; each stream fits a 16-bit offset");
        }
        s.stamps.resize(end, Stamp { release, due });
        Ok(())
    }
}

pub(super) fn generated(cap: usize, quiet: bool, reordered: bool) -> Tape {
    let mut tape = Tape {
        cap,
        streams: Default::default(),
    };
    for (phase, release) in [0, RELEASE_GAP, 2 * RELEASE_GAP].into_iter().enumerate() {
        for id in 0..STREAMS {
            let slow = !quiet && (id == phase % STREAMS);
            let mut bytes = std::array::from_fn::<_, BURST, _>(|i| {
                if quiet {
                    0
                } else if slow && i < BURST / 2 {
                    [END, ESC][i % STREAMS]
                } else {
                    b'a' + i as u8
                }
            });
            if reordered {
                bytes.reverse();
            }
            let release = release + id * (BURST / 2);
            tape.add(id, release, release + 3 * BURST, bytes).unwrap();
        }
    }
    tape
}

pub(super) fn parse(text: &str) -> Result<Tape, &'static str> {
    let mut lines = text
        .lines()
        .map(|line| line.split('#').next().unwrap().trim())
        .filter(|line| !line.is_empty());
    let cap = lines
        .next()
        .ok_or("expected a reservation limit")?
        .parse()
        .map_err(|_| "invalid reservation limit")?;
    let mut tape = Tape {
        cap,
        streams: Default::default(),
    };
    for line in lines {
        let fields = line.split_ascii_whitespace().collect::<Vec<_>>();
        let [id, release, due, hex] = fields.as_slice() else {
            return Err("expected STREAM RELEASE DEADLINE HEX");
        };
        if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected whole hexadecimal bytes");
        }
        tape.add(
            id.parse().map_err(|_| "invalid stream")?,
            release.parse().map_err(|_| "invalid release")?,
            due.parse().map_err(|_| "invalid deadline")?,
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()),
        )?;
    }
    Ok(tape)
}
