use std::cmp::Ordering;

pub(super) const GRID: u128 = 1 << 64;
pub(super) type Position = fn(u32) -> u64;

pub(super) fn golden(i: u32) -> u64 {
    morph::turn::golden(i.into())
}
pub(super) fn reversed(i: u32) -> u64 {
    u64::from(i).reverse_bits()
}
// Fixed-seed SplitMix64 permutation. Pin the origin for the same full-history contract.
pub(super) fn random(i: u32) -> u64 {
    if i == 0 {
        return 0;
    }
    let mut z = u64::from(i).wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Factor(pub u32, pub u32);
impl Factor {
    pub const ONE: Self = Self(1, 1);
    pub fn cmp(self, other: Self) -> Ordering {
        (u64::from(self.0) * u64::from(other.1)).cmp(&(u64::from(other.0) * u64::from(self.1)))
    }
    pub fn value(self) -> f64 {
        f64::from(self.0) / f64::from(self.1)
    }
    // Offline optimum: place each next checkpoint as far back as the first uncovered age allows.
    pub fn minimum(self, oldest: u32) -> usize {
        let mut end = 0u64;
        let mut count = 0;
        while end < u64::from(oldest) {
            end = (end + 1) * u64::from(self.0) / u64::from(self.1);
            count += 1;
        }
        count
    }
}

pub(super) struct Cover {
    pub count: usize,
    pub worst: Factor,
    pub oldest: u32,
}
// Supply retained IDs newest first. On the interval between two saved ages the first
// uncovered integer query has the largest ratio. Relative to age zero is never evaluated.
pub(super) fn cover(t: u32, ids: impl Iterator<Item = u32>) -> Cover {
    let (mut count, mut youngest, mut worst) = (0, 0, Factor::ONE);
    for id in ids {
        let age = t - id;
        let factor = Factor(age, youngest + 1);
        if factor.cmp(worst).is_gt() {
            worst = factor;
        }
        youngest = age;
        count += 1;
    }
    Cover {
        count,
        worst,
        oldest: youngest,
    }
}

#[derive(Clone)]
struct Record<T> {
    id: u32,
    pos: u64,
    data: T,
}
impl<T> Record<T> {
    fn score(&self, t: u32) -> u128 {
        u128::from(t - self.id) * u128::from(self.pos)
    }
}

#[derive(Clone)]
pub(super) struct Memory<T> {
    saved: Vec<Record<T>>,
    pub threshold: u128, // dial measured in 2^-64 units
    pos: Position,
}
impl<T> Memory<T> {
    pub fn new(pos: Position, threshold: u128) -> Self {
        Self {
            saved: Vec::new(),
            threshold,
            pos,
        }
    }
    pub fn tick(&mut self, t: u32, cap: Option<usize>, payload: impl FnOnce() -> T) {
        self.expire(t);
        let pos = (self.pos)(t - 1);
        if u128::from(pos) <= self.threshold {
            // The arrival is a candidate, not a retained checkpoint until admission.
            if cap == Some(self.saved.len()) {
                let max = self
                    .saved
                    .iter()
                    .map(|old| old.score(t))
                    .fold(u128::from(pos), u128::max);
                self.threshold = max - 1; // drop every tie; the origin has score zero
                self.expire(t);
            }
            if u128::from(pos) <= self.threshold {
                self.saved.push(Record {
                    id: t - 1,
                    pos,
                    data: payload(),
                });
            }
        }
    }

    fn expire(&mut self, t: u32) {
        self.saved.retain(|r| r.score(t) <= self.threshold);
    }

    // Keep the dial fixed. Refuse a new word when expiration made no room.
    pub(super) fn tick_fixed(&mut self, t: u32, cap: usize, data: T) -> u64 {
        let scanned = self.saved.len() as u64;
        self.expire(t);
        if self.saved.len() == cap {
            return scanned;
        }
        let pos = (self.pos)(t - 1);
        if u128::from(pos) <= self.threshold {
            self.saved.push(Record {
                id: t - 1,
                pos,
                data,
            });
        }
        scanned + 1
    }

    pub fn ids(&self) -> impl DoubleEndedIterator<Item = u32> + '_ {
        self.saved.iter().map(|r| r.id)
    }
    pub fn records(&self) -> impl DoubleEndedIterator<Item = (u32, &T)> {
        self.saved.iter().map(|r| (r.id, &r.data))
    }
    pub fn coverage(&self, t: u32) -> Cover {
        cover(t, self.ids().rev())
    }
}

// The incoming word can be the item rejected. The origin is never a candidate.
pub(super) fn greedy_drop(t: u32, len: usize, id: impl Fn(usize) -> u32) -> usize {
    let loss = |i| {
        Factor(
            t - id(i - 1),
            if i + 1 < len { t - id(i + 1) + 1 } else { 1 },
        )
    };
    let mut drop = 1;
    let mut best = loss(drop);
    for i in 2..len {
        let f = loss(i);
        if f.cmp(best).is_lt() {
            best = f;
            drop = i;
        }
    }
    drop
}

// Online comparator: protect the oldest; evict the checkpoint whose removal leaves the
// least local coverage ratio, breaking ties in favour of evicting the older checkpoint.
pub(super) struct Greedy {
    ids: Vec<u32>,
    cap: usize,
}
impl Greedy {
    pub fn new(cap: usize) -> Self {
        Self {
            ids: Vec::with_capacity(cap + 1),
            cap,
        }
    }
    pub fn tick(&mut self, t: u32) {
        self.ids.push(t - 1);
        if self.ids.len() <= self.cap {
            return;
        }
        let drop = greedy_drop(t, self.ids.len(), |i| self.ids[i]);
        self.ids.remove(drop);
    }
    pub fn coverage(&self, t: u32) -> Cover {
        cover(t, self.ids.iter().rev().copied())
    }
}
