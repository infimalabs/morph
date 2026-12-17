use morph::{partition::Partition, split::Weights};
use std::ops::Range;

#[derive(Clone, Copy)]
pub(super) enum Model {
    Even,
    Global,
    Previous,
    Mix(u8), // Percent of the previous-byte model, 0..=100.
    Adaptive,
}
impl Model {
    pub fn id(self) -> u8 {
        match self {
            Self::Even => 0,
            Self::Global => 1,
            Self::Previous => 2,
            Self::Mix(p) => 3 + p,
            Self::Adaptive => 104,
        }
    }
    pub fn from_id(id: u8) -> Option<Self> {
        Some(match id {
            0 => Self::Even,
            1 => Self::Global,
            2 => Self::Previous,
            3..=103 => Self::Mix(id - 3),
            104 => Self::Adaptive,
            _ => return None,
        })
    }
}

#[derive(Clone)]
struct Counts {
    bins: [u16; 256],
    groups: [u16; 16],
    sum: u16,
}
impl Counts {
    const fn new() -> Self {
        Self {
            bins: [1; 256],
            groups: [16; 16],
            sum: 256,
        }
    }
    fn add(&mut self, byte: u8) {
        let i = usize::from(byte);
        self.bins[i] += 1;
        self.groups[i / 16] += 1;
        self.sum += 1;
        if self.sum == 4096 {
            self.sum = 0;
            for (bins, g) in self.bins.chunks_exact_mut(16).zip(&mut self.groups) {
                *g = 0;
                for b in bins {
                    *b = b.div_ceil(2);
                    *g += *b;
                }
                self.sum += *g;
            }
        }
    }
    fn before(&self, i: usize) -> u16 {
        self.groups[..i / 16].iter().sum::<u16>() + self.bins[i & !15..i].iter().sum::<u16>()
    }
}

static FLAT: Counts = Counts::new();

// Piecewise-linear log2 approximation in 1/256-bit units. Bounded integer
// arithmetic makes model choice part of the frame format, not a libm result.
fn cost(counts: &Counts, byte: usize) -> u32 {
    let ratio = (u32::from(counts.sum) << 8) / u32::from(counts.bins[byte]);
    let band = ratio.ilog2() - 8;
    (band << 8) + (ratio >> band) - 256
}

#[derive(Default)]
struct Choice {
    loss: [u32; 3],
    best: usize,
}

impl Choice {
    fn observe(&mut self, global: &Counts, context: &Counts, byte: u8) {
        let i = usize::from(byte);
        for (score, loss) in self
            .loss
            .iter_mut()
            .zip([8 << 8, cost(global, i), cost(context, i)])
        {
            // Each loss is at most 12 * 256. Decay bounds a score by
            // 32 times that, and the subtracted amount is never greater than it.
            *score = *score - score.div_ceil(32) + loss;
        }
        let [even, global, previous] = self.loss;
        self.best = if previous < even.min(global) {
            2
        } else {
            usize::from(global < even)
        };
    }
}

pub(super) struct Predictor {
    kind: Model,
    global: Counts,
    contexts: Vec<Counts>,
    previous: u8,
    choice: Choice,
}
impl Predictor {
    pub fn new(kind: Model) -> Self {
        let contexts = if matches!(kind, Model::Previous | Model::Mix(_) | Model::Adaptive) {
            vec![Counts::new(); 256]
        } else {
            Vec::new()
        };
        Self {
            kind,
            global: Counts::new(),
            contexts,
            previous: 0,
            choice: Choice::default(),
        }
    }
    pub fn learn(&mut self, byte: u8) {
        if matches!(self.kind, Model::Adaptive) {
            self.choice.observe(
                &self.global,
                &self.contexts[usize::from(self.previous)],
                byte,
            );
        }
        if matches!(self.kind, Model::Global | Model::Mix(_) | Model::Adaptive) {
            self.global.add(byte);
        }
        if !self.contexts.is_empty() {
            self.contexts[usize::from(self.previous)].add(byte);
            self.previous = byte;
        }
    }
    pub fn choice(&self) -> Option<usize> {
        matches!(self.kind, Model::Adaptive).then_some(self.choice.best)
    }

    pub fn state_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.contexts.capacity() * std::mem::size_of::<Counts>()
    }

    pub fn distribution(&self) -> Distribution<'_> {
        let a = if self.choice() == Some(0) {
            &FLAT
        } else {
            &self.global
        };
        let b = self.contexts.get(usize::from(self.previous)).unwrap_or(a);
        let (u, v) = match self.kind {
            Model::Even | Model::Global => (1, 0),
            Model::Previous => (0, 1),
            Model::Mix(p) => (
                u32::from(100 - p) * u32::from(b.sum),
                u32::from(p) * u32::from(a.sum),
            ),
            Model::Adaptive if self.choice.best == 2 => (0, 1),
            Model::Adaptive => (1, 0),
        };
        Distribution {
            a,
            b,
            u,
            v,
            total: u * u32::from(a.sum) + v * u32::from(b.sum),
        }
    }
}

pub(super) fn partition<'a>(weights: &[f64], size: u64, ends: &'a mut [u64]) -> Partition<'a> {
    assert_eq!(weights.len(), ends.len());
    for (out, e) in ends
        .iter_mut()
        .zip(Weights::of(weights).unwrap().ends(size))
    {
        *out = e;
    }
    Partition::from_ends(ends).unwrap()
}

pub(super) struct Distribution<'a> {
    a: &'a Counts,
    b: &'a Counts,
    u: u32,
    v: u32,
    total: u32,
}
impl Distribution<'_> {
    fn mass(&self, f: impl Fn(&Counts) -> u16) -> u32 {
        if self.v == 0 {
            self.u * u32::from(f(self.a))
        } else if self.u == 0 {
            self.v * u32::from(f(self.b))
        } else {
            self.u * u32::from(f(self.a)) + self.v * u32::from(f(self.b))
        }
    }
    // Exact sums below 2^53: coalescing neighbours does not move a cut.
    pub fn cell(&self, byte: u8, size: u64) -> (Range<u64>, u32, u32) {
        let i = usize::from(byte);
        let before = self.mass(|h| h.before(i));
        let w = self.mass(|h| h.bins[i]);
        let weights = [before, w, self.total - before - w].map(f64::from);
        (
            partition(&weights, size, &mut [0; 3]).range(1).unwrap(),
            w,
            self.total,
        )
    }
    pub fn locate(&self, rank: u64, size: u64) -> (u8, Range<u64>) {
        let groups: [u32; 16] = std::array::from_fn(|i| self.mass(|h| h.groups[i]));
        let (g, _) = partition(&groups.map(f64::from), size, &mut [0; 16])
            .locate(rank)
            .unwrap();
        let base = g * 16;
        // Absolute ends in the *same* range, not a second rounding inside group g.
        let before = groups[..g].iter().sum::<u32>();
        let mut row = [0.; 18];
        row[0] = f64::from(before);
        for (j, w) in row[1..17].iter_mut().enumerate() {
            *w = f64::from(self.mass(|h| h.bins[base + j]));
        }
        row[17] = f64::from(self.total - before - groups[g]);
        let mut ends = [0; 18];
        let part = partition(&row, size, &mut ends);
        let (j, _) = part.locate(rank).unwrap();
        ((base + j - 1) as u8, part.range(j).unwrap())
    }
}
