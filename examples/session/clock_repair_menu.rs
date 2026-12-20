//! The domain is the parity clock, not the referee's raw three residues.
use super::{Clock, Command, Phase, wire};
use morph::machine::{Candidates, Machine, Observation, Prediction, Probe};
use std::sync::LazyLock;

type Reading = (Phase, u8);
type Menu = Machine<Reading, 2>;
const PARITIES: usize = 4;
const PER_PHASE: usize = 4 * PARITIES;
const STATES: usize = 2 * PER_PHASE;
const DOMAIN: u64 = 1; // same row numbering in both menus

impl Clock {
    // Order the parity bits last, so the least member of an old class is
    // its wire label. Absent bits in that label aren't observations.
    fn index(self) -> usize {
        usize::from(self.phase == Phase::Q) * PER_PHASE
            + usize::from(self.x) * PARITIES
            + usize::from(self.parities)
    }

    fn label(index: usize) -> Self {
        Self {
            phase: if index < PER_PHASE {
                Phase::P
            } else {
                Phase::Q
            },
            x: ((index % PER_PHASE) / PARITIES) as u8,
            parities: (index % PARITIES) as u8,
        }
    }
}

pub(super) fn menu(expanded: bool) -> &'static Menu {
    static MENUS: LazyLock<[Menu; 2]> = LazyLock::new(|| {
        [false, true].map(|expanded| {
            let rows = (0..STATES).map(|i| {
                let clock = Clock::label(i);
                let steps = [Command::A, Command::B].map(|command| {
                    let mut next = clock;
                    next.tick(command, expanded).then(|| next.index())
                });
                ((clock.phase, clock.x), steps)
            });
            Machine::new(DOMAIN, rows.collect()).unwrap()
        })
    });
    &MENUS[usize::from(expanded)]
}

#[derive(Debug)]
pub(super) enum Position {
    Ready(usize),
    // Keep a target class per possible *opening* reply until one is admitted.
    Waiting {
        openings: Candidates<'static, Reading, 2>,
        fields: u8,
    },
}

impl Position {
    pub(super) fn open(label: Clock, complete: bool, expanded: bool) -> Option<Self> {
        let old = menu(complete);
        let target = menu(expanded);
        let saved = label.index();
        if complete == expanded {
            old.read(saved).ok()?;
            return Some(Self::Ready(saved));
        }
        let openings = old.carry(saved, target, PARITIES).ok()?;
        if let Some(class) = openings.unique_class() {
            return Some(Self::Ready(class));
        }
        Some(Self::Waiting {
            openings,
            fields: wire::missing(label.phase),
        })
    }

    pub(super) fn end(&self) -> Option<Clock> {
        match self {
            Self::Ready(class) => Some(Clock::label(*class)),
            Self::Waiting { .. } => None,
        }
    }

    pub(super) fn accept(&mut self, bits: u8) {
        let Self::Waiting { openings, fields } = self else {
            unreachable!()
        };
        let fields = *fields;
        openings
            .retain_openings(|i| Clock::label(i).parities & fields == bits)
            .expect("validated opening fields");
        *self = Self::Ready(openings.unique_class().expect("complete repair"));
    }

    // Issue only a common success. In this deterministic replay the host
    // commits that result synchronously; an external reply would be admitted
    // separately before updating the set.
    pub(super) fn issue(&mut self, command: Command, expanded: bool) -> Option<Reading> {
        match self {
            Self::Ready(class) => {
                let table = menu(expanded);
                *class = table.step(*class, command as usize).unwrap()?;
                Some(*table.read(*class).unwrap())
            }
            Self::Waiting { openings, .. } => {
                let probe = Probe::Command(command as usize);
                let Prediction::Common(Observation::Read(reading)) =
                    openings.predict(probe).unwrap()
                else {
                    return None;
                };
                openings.observe(probe, Observation::Read(reading)).unwrap();
                Some(*reading)
            }
        }
    }
}
