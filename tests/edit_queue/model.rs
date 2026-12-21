#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Size(pub i32, pub i32);

impl Size {
    pub fn plus(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }

    pub fn minus(self, rhs: Self) -> Self {
        self.plus(Self(-rhs.0, -rhs.1))
    }

    pub fn excess(self, limit: Self) -> Self {
        let Self(lines, bytes) = self.minus(limit);
        Self(lines.max(0), bytes.max(0))
    }

    fn measured(fragment: &str) -> Self {
        Self(fragment.lines().count() as i32, fragment.len() as i32)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Patch {
    pub before: String,
    pub after: String,
    pub delta: Size,
    pub needs: u8,
    pub known: bool,
}

impl Patch {
    fn new(before: String, after: String, needs: u8) -> Self {
        let delta = Size::measured(&after).minus(Size::measured(&before));
        Self {
            before,
            after,
            delta,
            needs,
            known: true,
        }
    }
}

pub const COUNT: usize = 3;
pub const ALL: u8 = (1 << COUNT) - 1;
pub const ORDERS: [[usize; COUNT]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

// Each patch names a stable section and replaces only that section. Sections
// start/end at line boundaries. No claim about arbitrary hunks or Unicode Gate rulers.
#[derive(Clone, Debug)]
pub struct File(pub [String; COUNT + 1]);

impl File {
    pub fn measured(&self, edit: Option<(usize, &Patch)>) -> Size {
        self.0
            .iter()
            .enumerate()
            .fold(Size::default(), |total, (id, old)| {
                let text = match edit {
                    Some((slot, patch)) if slot == id => &patch.after,
                    _ => old,
                };
                total.plus(Size::measured(text))
            })
    }

    pub fn bytes(&self) -> String {
        self.0.concat()
    }
}

pub fn historical_sizes() -> (File, [Patch; COUNT], Size) {
    generate(
        [(1, 2), (13, 26), (1, 2)],
        [(14, 28), (1, 2), (9, 18)],
        1471,
        Size(1500, 4000),
    )
}

pub fn two_rulers() -> (File, [Patch; COUNT], Size) {
    generate(
        [(2, 30); COUNT],
        [(3, 40), (3, 10), (1, 50)],
        1,
        Size(8, 102),
    )
}

fn generate(
    before: [(usize, usize); COUNT],
    after: [(usize, usize); COUNT],
    tail: usize,
    limit: Size,
) -> (File, [Patch; COUNT], Size) {
    let chunks = std::array::from_fn(|id| {
        let (n, bytes) = before[id];
        fragment(char::from(b'a' + id as u8), n, bytes)
    });
    let patches = std::array::from_fn(|id| {
        let (n, bytes) = after[id];
        Patch::new(
            chunks[id].clone(),
            fragment(char::from(b'A' + id as u8), n, bytes),
            0,
        )
    });
    let [a, b, c] = chunks;
    (File([a, b, c, "!\n".repeat(tail)]), patches, limit)
}

fn fragment(mark: char, lines: usize, bytes: usize) -> String {
    let mut text = mark.to_string().repeat(bytes - lines);
    text.push_str(&"\n".repeat(lines));
    text
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rules {
    pub path: u64,
    pub owner: u64,
    pub epoch: u64,
    pub latched: bool,
    pub clear: Size,
    pub base: Size,
    pub allowed: u8,
}

impl Rules {
    fn limit(self) -> Size {
        if self.latched { self.base } else { self.clear }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hold {
    Permission,
    Prerequisite(u8),
    Rebase,
    Observation,
    Headroom(Size),
}

impl Hold {
    pub fn wake(self) -> &'static str {
        match self {
            Self::Permission => "current permission",
            Self::Prerequisite(_) => "prerequisite commit",
            Self::Rebase => "matching rebased preimage",
            Self::Observation => "fresh postimage observation",
            Self::Headroom(_) => "committed reduction or authoritative limit change",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    pub base: u64,
    pub rules: Rules,
    pub done: u8,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Receipt {
    pub id: usize,
    pub removed: String,
    pub needs: u8,
    pub before: Stamp,
    pub after: Stamp,
}

pub struct Host {
    pub file: File,
    pub size: Size,
    pub stamp: Stamp,
    pub receipt: Option<Receipt>,
}

impl Host {
    pub fn new(file: File, clear: Size) -> Self {
        Self {
            size: file.measured(None),
            file,
            stamp: Stamp {
                base: 0,
                rules: Rules {
                    path: 1,
                    owner: 1,
                    epoch: 0,
                    latched: false,
                    clear,
                    base: Size(clear.0 - 14, clear.1),
                    allowed: ALL,
                },
                done: 0,
            },
            receipt: None,
        }
    }

    pub fn exact_preconditions(&self, id: usize, patch: &Patch) -> Result<(), Hold> {
        if self.stamp.rules.allowed & (1 << id) == 0 {
            return Err(Hold::Permission);
        }
        let missing = patch.needs & !self.stamp.done;
        if missing != 0 {
            return Err(Hold::Prerequisite(missing));
        }
        if self.file.0[id] != patch.before {
            return Err(Hold::Rebase);
        }
        Ok(())
    }

    pub fn forecast(&self, id: usize, patch: &Patch) -> Result<(), Hold> {
        self.exact_preconditions(id, patch)?;
        if !patch.known {
            return Err(Hold::Observation);
        }
        self.fits(self.size.plus(patch.delta))
    }

    fn fits(&self, size: Size) -> Result<(), Hold> {
        let deficit = size.excess(self.stamp.rules.limit());
        if deficit == Size::default() {
            Ok(())
        } else {
            Err(Hold::Headroom(deficit))
        }
    }

    pub fn commit(&mut self, id: usize, patch: &Patch) -> Result<(), Hold> {
        self.exact_preconditions(id, patch)?;
        let size = self.file.measured(Some((id, patch)));
        self.fits(size)?;
        let before = self.stamp;
        let removed = std::mem::replace(&mut self.file.0[id], patch.after.clone());
        self.size = size;
        self.stamp.base += 1;
        self.stamp.done |= 1 << id;
        self.receipt = Some(Receipt {
            id,
            removed,
            needs: patch.needs,
            before,
            after: self.stamp,
        });
        Ok(())
    }
}
