//! The domain is the parity clock, not the referee's raw three residues.
use super::{Clock, Command, Phase, wire};
use morph::machine::{Machine, Migration};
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Position {
    Ready(usize),
    // Keep a target class per possible *opening* reply until one is admitted.
    Waiting([Option<usize>; PARITIES]),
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
        match old
            .migrate(saved, target, STATES * STATES)
            .expect("fixed clock domain")
        {
            Migration::Ready(class) => Some(Self::Ready(class)),
            Migration::Split { .. } => {
                let fields = wire::missing(label.phase);
                let mut options = [None; PARITIES];
                for (i, &class) in old.classes().iter().enumerate() {
                    if class == saved {
                        let bits = Clock::label(i).parities & fields;
                        let slot = &mut options[usize::from(bits)];
                        let next = target.classes()[i];
                        if slot.replace(next).is_some_and(|other| other != next) {
                            return None; // the promised fields would not suffice
                        }
                    }
                }
                Some(Self::Waiting(options))
            }
        }
    }

    pub(super) fn end(self) -> Option<Clock> {
        match self {
            Self::Ready(class) => Some(Clock::label(class)),
            Self::Waiting(_) => None,
        }
    }

    pub(super) fn accept(&mut self, bits: u8) {
        let Self::Waiting(options) = self else {
            unreachable!()
        };
        *self = Self::Ready(options[usize::from(bits)].expect("validated opening fields"));
    }

    // Speculate on a copy. Commit only when every compatible opening permits
    // the issue and agrees on its reading. A refusal consumes no transition.
    pub(super) fn issue(&mut self, command: Command, expanded: bool) -> Option<Reading> {
        let table = menu(expanded);
        let step = |class: &mut usize| {
            *class = table.step(*class, command as usize).unwrap()?;
            Some(*table.read(*class).unwrap())
        };
        match self {
            Self::Ready(class) => step(class),
            Self::Waiting(options) => {
                let mut proposed = *options;
                let mut classes = proposed.iter_mut().flatten();
                let reading = step(classes.next()?)?;
                for class in classes {
                    if step(class)? != reading {
                        return None;
                    }
                }
                *options = proposed;
                Some(reading)
            }
        }
    }
}
