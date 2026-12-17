//! Up to MAX scalar slots vanish at the seam while the wiring may shift by
//! any offset. The words alone never bound the gap; counter readings stamped
//! on transmitting slots, before any loss, can.
use super::frame;
use std::collections::{BTreeSet, HashMap};

const CUT: usize = 90 * 3;
const MAX: usize = 15;
const AFTER: usize = 60;

#[derive(Clone, Copy)]
struct Counter {
    modulus: usize,
    // A restart at the seam draws a fresh phase that nobody reports.
    restarted: bool,
    // Receiver indices whose reading survives; the rest are not kept.
    reads: &'static [usize],
}

const fn counter(modulus: usize, restarted: bool, reads: &'static [usize]) -> Counter {
    Counter {
        modulus,
        restarted,
        reads,
    }
}

const ALONE: [Counter; 1] = [counter(16, false, &[CUT - 1, CUT + 5])];
const SHARED: [Counter; 2] = [
    counter(4, false, &[CUT - 9, CUT - 1, CUT + 6]),
    counter(6, false, &[CUT - 4, CUT + 2, CUT + 13]),
];
const RESTARTED: [Counter; 2] = [
    counter(4, false, &[CUT - 1, CUT + 5]),
    counter(16, true, &[CUT - 3, CUT + 8]),
];

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

// Transmitting slot of receiver index i. Only the scorer knows the gap.
fn slot(i: usize, gap: usize) -> usize {
    if i < CUT { i } else { i + gap }
}

// From the seam on, transmitting slot s carries source scalar s + wiring.
fn word(i: usize, gap: usize, wiring: usize) -> i64 {
    let p = if i < CUT { i } else { i + gap + wiring };
    frame(p / 3)[p % 3]
}

fn same_words(a: (usize, usize), b: (usize, usize)) -> bool {
    (0..CUT + AFTER).all(|i| word(i, a.0, a.1) == word(i, b.0, b.1))
}

fn digits(mut n: usize, radices: impl Iterator<Item = usize>) -> Vec<usize> {
    radices
        .map(|r| {
            let d = n % r;
            n /= r;
            d
        })
        .collect()
}

// Kept readings in counter order. A phase is [before, after] the seam; only
// a restarted counter uses the second.
fn readings(counters: &[Counter], gap: usize, phases: &[[usize; 2]]) -> Vec<usize> {
    let mut residues = Vec::new();
    for (c, phase) in counters.iter().zip(phases) {
        for &i in c.reads {
            let side = usize::from(c.restarted && i >= CUT);
            residues.push((slot(i, gap) + phase[side]) % c.modulus);
        }
    }
    residues
}

// Solve the congruences the readings impose, then list the gaps in range.
fn candidates(counters: &[Counter], residues: &[usize]) -> Vec<usize> {
    let (mut class, mut range) = (0, 1);
    let mut rest = residues;
    for c in counters {
        let (own, later) = rest.split_at(c.reads.len());
        rest = later;
        let m = c.modulus;
        // On each side the reading minus the receiver index is one constant.
        let mut offset = [None; 2];
        for (&i, &r) in c.reads.iter().zip(own) {
            let o = (r + m - i % m) % m;
            if *offset[usize::from(i >= CUT)].get_or_insert(o) != o {
                return Vec::new();
            }
        }
        let [Some(before), Some(after)] = offset else {
            continue;
        };
        if c.restarted {
            continue;
        }
        let gap = (after + m - before) % m;
        let lcm = range / gcd(range, m) * m;
        let Some(joint) = (class..lcm).step_by(range).find(|x| x % m == gap) else {
            return Vec::new();
        };
        (class, range) = (joint, lcm);
    }
    (class..=MAX).step_by(range).collect()
}

// Every hidden gap, wiring and phase that reproduces the received words,
// keyed by the readings it leaves.
fn enumerate(counters: &[Counter]) -> HashMap<Vec<usize>, BTreeSet<usize>> {
    let observed = (0, MAX);
    let radices = || {
        counters
            .iter()
            .flat_map(|c| [c.modulus].repeat(1 + usize::from(c.restarted)))
    };
    let mut seen: HashMap<_, BTreeSet<_>> = HashMap::new();
    for gap in 0..=MAX {
        if !(0..=MAX).any(|wiring| same_words((gap, wiring), observed)) {
            continue;
        }
        for n in 0..radices().product() {
            let mut free = digits(n, radices()).into_iter();
            let phases: Vec<_> = counters
                .iter()
                .map(|c| {
                    let before = free.next().unwrap();
                    [
                        before,
                        if c.restarted {
                            free.next().unwrap()
                        } else {
                            before
                        },
                    ]
                })
                .collect();
            seen.entry(readings(counters, gap, &phases))
                .or_default()
                .insert(gap);
        }
    }
    seen
}

#[test]
fn counter_readings_leave_exactly_the_congruent_gaps() {
    for counters in [&ALONE[..], &SHARED, &RESTARTED] {
        let seen = enumerate(counters);
        let reached: BTreeSet<_> = seen.values().flatten().copied().collect();
        assert_eq!(reached, BTreeSet::from_iter(0..=MAX));
        let radices = || {
            counters
                .iter()
                .flat_map(|c| c.reads.iter().map(|_| c.modulus))
        };
        for n in 0..radices().product() {
            let residues = digits(n, radices());
            let expected: Vec<_> = seen.get(&residues).into_iter().flatten().copied().collect();
            assert_eq!(candidates(counters, &residues), expected, "{residues:?}");
        }
        let phases = [[3, 3], [5, 11]];
        let left: Vec<_> = (0..=MAX)
            .map(|gap| candidates(counters, &readings(counters, gap, &phases)))
            .collect();
        let moduli: Vec<_> = counters.iter().map(|c| c.modulus).collect();
        println!("moduli {moduli:?}: {left:?}");
    }
}

#[test]
fn a_shared_factor_leaves_two_losses_with_one_record() {
    let phases = [[1, 1], [5, 5]];
    assert!(same_words((0, MAX), (12, MAX - 12)));
    assert_eq!(
        readings(&SHARED, 0, &phases),
        readings(&SHARED, 12, &phases)
    );
    assert_eq!(candidates(&SHARED, &readings(&SHARED, 0, &phases)), [0, 12]);
    assert_eq!(candidates(&SHARED, &readings(&SHARED, 5, &phases)), [5]);
    // The fresh phase absorbs any gap, so only the wrapping counter speaks.
    let restarted = readings(&RESTARTED, 15, &[[2, 2], [7, 0]]);
    assert_eq!(candidates(&RESTARTED, &restarted), [3, 7, 11, 15]);
    assert_eq!(
        candidates(&RESTARTED[1..], &restarted[2..]),
        Vec::from_iter(0..=MAX)
    );
    let separates = |counters: &[Counter]| enumerate(counters).values().all(|g| g.len() == 1);
    for modulus in 1..=MAX + 1 {
        let alone = [counter(modulus, false, &[CUT - 1, CUT + 5])];
        assert_eq!(separates(&alone), modulus > MAX);
    }
    for (moduli, lcm) in [([4, 6], 12), ([6, 8], 24), ([6, 9], 18)] {
        let pair = moduli.map(|m| counter(m, false, &[CUT - 1, CUT + 5]));
        assert_eq!(separates(&pair), lcm > MAX);
    }
}
