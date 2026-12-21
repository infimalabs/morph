pub const SLOTS: usize = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Edit(pub &'static str, pub &'static str);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rules {
    pub version: u8,
    pub ceiling: usize,
    pub base_ceiling: usize,
    pub latched: bool,
    pub debt: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Input {
    pub path: &'static str,
    pub base: &'static str,
    pub ordered: [Edit; 2],
    pub post: &'static str,
    pub needs: u8,
    pub review_epoch: u8,
    pub rules: Rules,
}

impl Input {
    pub fn text_bytes(self) -> usize {
        self.path.len()
            + self.base.len()
            + self.post.len()
            + self
                .ordered
                .iter()
                .map(|Edit(a, b)| a.len() + b.len())
                .sum::<usize>()
    }

    fn logical_bytes(self) -> usize {
        // Seven length-prefixed strings, three numeric bounds and four tags.
        self.text_bytes() + (7 + 3) * 2 + 4
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Check {
    pub owner: u8,
    pub dependency: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scope {
    pub revision: u8,
    pub input: Input,
    pub checks: [Option<Check>; SLOTS],
}

impl Scope {
    pub fn mask(&self) -> u8 {
        self.checks
            .iter()
            .enumerate()
            .fold(0, |mask, (slot, check)| {
                mask | (u8::from(check.is_some()) << slot)
            })
    }

    pub fn logical_bytes(self) -> usize {
        // Revision and fixed slots: presence, owner and dependency.
        self.input.logical_bytes() + 1 + 3 * SLOTS
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Unbounded,
    Wait { missing: u8, conflicting: u8 },
    Veto(u8),
    Recommend,
}

// The claimed obligation travels in the body. Its origin is transport metadata
// set separately in the generated model, never an identity asserted by the body.
#[derive(Clone, Copy)]
pub struct Report<'a> {
    pub input: &'a Input,
    pub slot: usize,
    pub check: Check,
    pub clear: bool,
    pub final_report: bool,
}

#[derive(Clone, Copy)]
pub struct Delivery<'a> {
    pub report: Report<'a>,
    origin: u8,
}

impl<'a> Delivery<'a> {
    pub fn from_channel(origin: u8, report: Report<'a>) -> Self {
        Self { report, origin }
    }

    pub fn check(scope: &'a Scope, slot: usize, clear: bool) -> Self {
        let check = scope.checks[slot].unwrap();
        Self::from_channel(
            check.owner,
            Report {
                input: &scope.input,
                slot,
                check,
                clear,
                final_report: true,
            },
        )
    }

    pub fn wire_bytes(self) -> usize {
        // Declared bill, not a codec: origin, slot, owner, dependency and verdict tags.
        self.report.input.logical_bytes() + 6
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct View<'a> {
    scope: Option<&'a Scope>,
    marks: [u8; 2],
}

impl<'a> View<'a> {
    pub fn new(scope: Option<&'a Scope>) -> Self {
        Self {
            scope,
            marks: [0; 2],
        }
    }

    pub fn observed(self) -> u8 {
        self.marks[0] | self.marks[1]
    }

    pub fn scope(self) -> Option<&'a Scope> {
        self.scope
    }

    pub fn receive(&mut self, delivery: Delivery<'_>) -> bool {
        let Some(scope) = self.scope else {
            return false;
        };
        let Report {
            input,
            slot,
            check,
            clear,
            final_report,
        } = delivery.report;
        if !final_report
            || delivery.origin != check.owner
            || input != &scope.input
            || scope.checks.get(slot) != Some(&Some(check))
        {
            return false;
        }
        self.marks[usize::from(clear)] |= 1 << slot;
        true
    }

    pub fn decision(self) -> Decision {
        let Some(scope) = self.scope else {
            return Decision::Unbounded;
        };
        let [veto, clear] = self.marks;
        let missing = scope.mask() & !(veto | clear);
        let conflicting = veto & clear;
        if conflicting != 0 {
            Decision::Wait {
                missing,
                conflicting,
            }
        } else if veto != 0 {
            Decision::Veto(veto)
        } else if missing != 0 {
            Decision::Wait {
                missing,
                conflicting,
            }
        } else {
            Decision::Recommend
        }
    }

    pub fn keep(self, binding: Binding<'a>) -> Self {
        assert_eq!(self.scope, Some(binding.old));
        Self {
            scope: Some(binding.new),
            marks: self.marks.map(|set| set & binding.same),
        }
    }

    pub fn logical_bytes(self) -> usize {
        self.scope.map_or(0, |scope| scope.logical_bytes() + 2)
    }
}

// A trusted host's read of the current dependency revision. The revision is
// not in each report: the independent check scopes are. Transfer needs both.
pub struct Binding<'a> {
    old: &'a Scope,
    new: &'a Scope,
    same: u8,
}

impl<'a> Binding<'a> {
    pub fn current(old: &'a Scope, new: &'a Scope) -> Self {
        let same = if old.input == new.input {
            old.checks
                .iter()
                .zip(new.checks)
                .enumerate()
                .fold(0, |mask, (i, (old, new))| {
                    mask | (u8::from(old.is_some() && *old == new) << i)
                })
        } else {
            0
        };
        Self { old, new, same }
    }
}
