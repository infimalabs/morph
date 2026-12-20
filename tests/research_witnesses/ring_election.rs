//! A local role is a property of an opening, not of a Machine class.

use morph::machine::{Candidates, Error, Machine, Observation, Probe};
use std::{collections::HashMap, ops::RangeInclusive};

#[path = "ring_election/checks.rs"]
mod checks;

const MIN: usize = 3;
const MAX: usize = 12;
const DOMAIN: u64 = 0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Leader,
    Follower,
    NoUnique,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    Settled(Role),
    NeedBit,
    Ambiguous,
    Inconsistent,
}

#[derive(Clone, Copy)]
struct Opening {
    size: usize,
    word: u16,
    role: Role,
}

fn rotate(word: u16, size: usize) -> u16 {
    let first = word >> (size - 1);
    ((word << 1) | first) & ((1 << size) - 1)
}

fn canonical_copies(word: u16, size: usize) -> Option<usize> {
    let mut next = word;
    let mut copies = 0;
    for _ in 0..size {
        if next < word {
            return None;
        }
        copies += usize::from(next == word);
        next = rotate(next, size);
    }
    Some(copies)
}

struct Table {
    openings: Vec<Opening>,
    start: Machine<(), 0>,
    stream: Machine<bool, 1>,
}

impl Table {
    fn new(max: usize, reverse_rows: bool) -> Self {
        assert!((MIN..=MAX).contains(&max));
        let mut openings = Vec::new();
        let mut rows = Vec::new();
        for size in MIN..=max {
            for word in 0..1 << size {
                let Some(copies) = canonical_copies(word, size) else {
                    continue;
                };
                let base = openings.len();
                let mut rooted = word;
                // Include all physical roots, even when the rooted words repeat.
                for root in 0..size {
                    let role = if copies != 1 {
                        Role::NoUnique
                    } else if root == 0 {
                        Role::Leader
                    } else {
                        Role::Follower
                    };
                    openings.push(Opening {
                        size,
                        word: rooted,
                        role,
                    });
                    rows.push((rooted >> (size - 1) != 0, [Some(base + (root + 1) % size)]));
                    rooted = rotate(rooted, size);
                }
            }
        }
        if reverse_rows {
            let last = rows.len() - 1;
            openings.reverse();
            rows.reverse();
            for (_, [next]) in &mut rows {
                *next = next.map(|i| last - i);
            }
        }
        // The all-unread table and the receiving table share these exact rows.
        let start = Machine::new(DOMAIN, vec![((), []); rows.len()]).unwrap();
        let stream = Machine::new(DOMAIN, rows).unwrap();
        Self {
            openings,
            start,
            stream,
        }
    }
}

struct View<'a> {
    table: &'a Table,
    candidates: Candidates<'a, bool, 1>,
    classes: HashMap<usize, Option<Role>>,
    has_own_bit: bool,
}

impl<'a> View<'a> {
    fn restore(table: &'a Table, prefix: &[bool]) -> Result<Self, Error> {
        let mut view = Self {
            table,
            candidates: table.start.carry(0, &table.stream, table.openings.len())?,
            classes: HashMap::new(),
            has_own_bit: false,
        };
        for &bit in prefix {
            view.observe(bit)?;
        }
        Ok(view)
    }

    fn observe(&mut self, bit: bool) -> Result<(), Error> {
        let probe = if self.has_own_bit {
            Probe::Command(0)
        } else {
            Probe::Read
        };
        self.candidates.observe(probe, Observation::Read(&bit))?;
        self.has_own_bit = true;
        Ok(())
    }

    fn verdict(&mut self, sizes: RangeInclusive<usize>) -> Verdict {
        let openings = &self.table.openings;
        let roles = || {
            self.candidates
                .possibilities()
                .filter_map(|(opening, current)| {
                    let opening = openings[opening];
                    sizes
                        .contains(&opening.size)
                        .then_some((current, opening.role))
                })
        };
        let mut scan = roles();
        let Some(first) = scan.next() else {
            return Verdict::Inconsistent;
        };
        if scan.all(|(_, role)| role == first.1) {
            return Verdict::Settled(first.1);
        }
        self.classes.clear();
        for (class, role) in roles() {
            self.classes
                .entry(class)
                .and_modify(|known| {
                    if *known != Some(role) {
                        *known = None;
                    }
                })
                .or_insert(Some(role));
        }
        if self.classes.values().any(Option::is_some) {
            Verdict::NeedBit
        } else {
            Verdict::Ambiguous
        }
    }
}
