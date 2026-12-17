//! Which signed changes can a follow-up read actually identify?
//! All probes address the same sealed four-bin window. A mask is a set of
//! labeled bins (low bit = bin 0); readings are counts, not change labels.

#[cfg(test)]
#[path = "local_probe/footprint.rs"]
mod footprint;
#[path = "local_probe/replay.rs"]
mod replay;

const ROOT: u8 = 15;
const CAP: usize = 3;
const TREE: &[u8] = &[1, 2, 3, 4, 8, 12, ROOT];
const INTERVALS: &[u8] = &[1, 2, 3, 4, 6, 7, 8, 12, 14, ROOT];
type Delta = [i8; 4];

fn sum(values: Delta, mask: u8) -> i8 {
    values
        .iter()
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, &x)| x)
        .sum()
}

/// Instrument, built upstream before any policy receives its first reply.
/// Each selected bin contributes its count to a physical counter once per seal.
struct Store {
    counts: [Option<i8>; 16],
    additions: usize,
}

impl Store {
    fn seal(counts: Delta, rights: &[u8], complete: bool) -> Self {
        let mut store = Self {
            counts: [None; 16],
            additions: 0,
        };
        if complete {
            for &mask in rights {
                store.counts[usize::from(mask)] = Some(sum(counts, mask));
                store.additions += mask.count_ones() as usize;
            }
        }
        store
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Reply {
    mask: u8,
    count: Option<i8>,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Transcript {
    log: [Reply; CAP],
    len: usize,
}

struct Port<'a> {
    store: &'a Store,
    cap: usize,
    lost: Option<usize>, // one-based attempt, independent of the hidden counts
    trace: Transcript,
}

impl Port<'_> {
    fn residual(&mut self, mask: u8) -> Option<i8> {
        if self.trace.len == self.cap {
            return None;
        }
        let slot = self.trace.len;
        let count = if self.lost == Some(slot + 1) {
            None
        } else {
            self.store.counts[usize::from(mask)]
        };
        self.trace.log[slot] = Reply { mask, count };
        self.trace.len += 1;
        // The reference supplies one count per labeled bin. A delivered count
        // of zero is evidence for a deficit; a missing reply is not.
        count.map(|x| x - mask.count_ones() as i8)
    }
}

#[derive(Clone, Copy, Debug)]
enum Policy {
    Local,
    FlatConditional,
    Fixed(u8, u8),
    Leaves,
    RootOnly,
}

fn descend(port: &mut Port<'_>, start: usize, width: usize, parent: i8, scout: bool) {
    if width == 1 || (parent == 0 && !scout) {
        return;
    }
    let half = width / 2;
    let left = ((1 << half) - 1) << start;
    if let Some(delta) = port.residual(left) {
        // A completed split supplies the sibling residual by subtraction.
        if delta != 0 {
            descend(port, start, half, delta, scout);
        } else {
            descend(port, start + half, half, parent - delta, scout);
        }
    }
}

fn observe(
    policy: Policy,
    store: &Store,
    cap: usize,
    lost: Option<usize>,
    tick: usize,
) -> Transcript {
    let mut port = Port {
        store,
        cap,
        lost,
        trace: Transcript::default(),
    };
    let scout = tick.is_multiple_of(2);
    if let Policy::Leaves = policy {
        // Independent of the root, including when the root would be quiet.
        for i in 0..cap {
            port.residual(1 << ((tick + i) % 4));
        }
    } else if let Some(root) = port.residual(ROOT) {
        match policy {
            Policy::Local => descend(&mut port, 0, 4, root, scout),
            Policy::FlatConditional => {
                if (scout || root != 0)
                    && let Some(left) = port.residual(3)
                {
                    port.residual(if left != 0 { 1 } else { 4 });
                }
            }
            Policy::Fixed(a, b) => {
                port.residual(a);
                port.residual(b);
            }
            Policy::RootOnly => (),
            Policy::Leaves => unreachable!(),
        }
    }
    port.trace
}

// All 81 possible within-projection worlds fit in one u128. Match only
// delivered values. The scorer's case name and fault count never reach here.
const ALL: u128 = (1 << 81) - 1;
struct Worlds {
    matches: [[u128; 9]; 16], // counts 0..=8
    signs: [[u128; 3]; 4],    // -1, 0, +1 at each leaf
    single: u128,
}

impl Worlds {
    fn new() -> Self {
        let mut w = Self {
            matches: [[0; 9]; 16],
            signs: [[0; 3]; 4],
            single: 0,
        };
        for id in 0..81 {
            let mut code = id;
            let counts: Delta = std::array::from_fn(|i| {
                let x = code % 3;
                code /= 3;
                w.signs[i][x] |= 1 << id;
                x as i8
            });
            if counts.iter().filter(|&&x| x != 1).count() == 1 {
                w.single |= 1 << id;
            }
            for mask in 1..=ROOT {
                w.matches[usize::from(mask)][sum(counts, mask) as usize] |= 1 << id;
            }
        }
        w
    }

    fn narrow(&self, set: u128, reply: Reply) -> u128 {
        reply.count.map_or(set, |v| {
            set & self.matches[usize::from(reply.mask)][v as usize]
        })
    }

    /// Coverage is per leaf. Some(0) certifies no change; None cannot.
    fn decode(&self, set: u128) -> [Option<i8>; 4] {
        assert_ne!(set, 0, "observations inconsistent with declared instrument");
        self.signs.map(|signs| {
            signs
                .iter()
                .position(|&s| set & !s == 0)
                .map(|k| k as i8 - 1)
        })
    }
}

fn classes(w: &Worlds, p: Policy) -> (usize, usize) {
    let mut seen = [0; 8];
    let mut n = 0;
    let mut unique = 0;
    for leaf in 0..4 {
        for sign in [-1, 1] {
            let mut counts = [1; 4];
            counts[leaf] += sign;
            let store = Store::seal(counts, INTERVALS, true);
            let t = observe(p, &store, CAP, None, 0);
            let class = t.log[..t.len].iter().fold(w.single, |s, &r| w.narrow(s, r));
            if !seen[..n].contains(&class) {
                seen[n] = class;
                n += 1;
            }
            unique += usize::from(class.count_ones() == 1);
        }
    }
    (n, unique)
}

fn pairs(rights: &[u8]) -> impl Iterator<Item = (u8, u8)> + '_ {
    rights
        .iter()
        .take_while(|&&m| m != ROOT)
        .enumerate()
        .flat_map(move |(i, &a)| rights[i + 1..rights.len() - 1].iter().map(move |&b| (a, b)))
}

fn main() {
    replay::protocol();
    let w = Worlds::new();
    let fixed = pairs(TREE)
        .map(|(a, b)| classes(&w, Policy::Fixed(a, b)))
        .max()
        .unwrap();
    let local = classes(&w, Policy::Local);
    let twin = classes(&w, Policy::FlatConditional);
    let cross = classes(&w, Policy::Fixed(3, 6));
    println!(
        "Single-change anchor: (distinct transcripts, individually unique signed worlds) of 8"
    );
    println!(
        "best of 15 fixed aligned pairs {fixed:?}; conditional {local:?}; flat twin {twin:?}; fixed [0,2),[1,3) {cross:?}"
    );
    assert_eq!(
        [fixed, local, twin, cross],
        [(6, 4), (8, 8), (8, 8), (8, 8)]
    );
    replay::run(&w);
}
