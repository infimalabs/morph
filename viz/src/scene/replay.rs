use crate::scene::{LIMIT, Settings, Stream, demo, describe_demo};

/// Generated feeds that can be replayed from an address.
pub enum Replay {
    Demo,
    Ports,
}

impl Replay {
    /// Neither an event stream nor a local file can be opened by this reader.
    pub fn open(key: &str) -> Option<Self> {
        match key {
            "demo" => Some(Self::Demo),
            "ports" => Some(Self::Ports),
            _ => None,
        }
    }

    pub fn configure(&self, settings: &mut Settings) {
        let width = match self {
            Self::Demo => 1,
            Self::Ports => Stream::PORT_DEMO[0].len(),
        };
        settings.aligned = (width > 1).then_some(Ok(width));
    }

    /// A stop counts individual samples, including any unfinished row.
    pub fn end(&self, stop: usize) -> usize {
        stop.min(match self {
            Self::Demo => LIMIT,
            Self::Ports => Stream::PORT_DEMO.as_flattened().len(),
        })
    }

    /// Advance from the reader's own position, which also handles a restart.
    pub fn next(&self, words: &[i64]) -> Option<i64> {
        let at = words.len();
        match self {
            Self::Demo => Some(demo(at as u64, words)),
            Self::Ports => Stream::PORT_DEMO.as_flattened().get(at).copied(),
        }
    }

    pub fn credit(&self) -> String {
        match self {
            Self::Demo => describe_demo(),
            Self::Ports => "Ports demo: two copies, a fixed count and a balance. Row 3 moves one count from port 4 to port 2.".into(),
        }
    }
}
