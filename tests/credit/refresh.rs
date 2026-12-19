//! A second publication is not a second installation.
use super::{Owners, booked, issue, live_records, mask, notices};
use std::collections::BTreeMap;

#[path = "refresh_pair.rs"]
mod pair;
#[path = "refresh_triple.rs"]
mod triple;

// First byte is the preview, then one byte per grant in issue order.
type Plan<const D: usize> = [u8; D];
type Columns<const D: usize, const H: usize> = BTreeMap<[Plan<D>; H], BTreeMap<Owners, u128>>;

fn plan<const D: usize>(s: Owners, group: Owners, symbol: u8, omit: usize) -> Plan<D> {
    assert_ne!(group & (1 << omit), 0);
    let m = s.count_ones() as usize;
    let mut owners = (0..D).filter(|&i| group & (1 << i) == 0);
    let mut stock = booked::<D>(0, true);
    let mut word = [0; D];
    word[0] = symbol;
    for slot in &mut word[1..=m] {
        let i = owners.next().unwrap();
        issue(&mut stock, i, true);
        *slot = i as u8;
    }
    // Only now does the issuer see S. The public suffix depends on the
    // omission and the prefix, never on the rest of the notice.
    let prefix = live_records(&stock);
    let mut suffix = word[m + 1..].iter_mut();
    for i in 0..D {
        if i != omit && prefix & (1 << i) == 0 {
            issue(&mut stock, i, true);
            *suffix.next().unwrap() = i as u8;
        }
    }
    assert_eq!(live_records(&stock), mask::<D>() ^ (1 << omit));
    assert_eq!(live_records(&stock) | s, mask::<D>());
    word
}

// Start with the first eligible owner in a minimum hitting set. Move
// one unit of load by exchanging at most two notices, not grants.
fn balanced(rows: &[Owners], h: usize) -> Vec<usize> {
    let mut omit: Vec<_> = rows.iter().map(|s| s.trailing_zeros() as usize).collect();
    let mut counts = vec![0; h];
    for &j in &omit {
        counts[j] += 1;
    }
    loop {
        let p = (0..h).max_by_key(|&i| counts[i]).unwrap();
        let q = (0..h).min_by_key(|&i| counts[i]).unwrap();
        if counts[p] <= counts[q] + 1 {
            return omit;
        }
        let mut moved = false;
        for (i, &s) in rows.iter().enumerate() {
            if omit[i] != p {
                continue;
            }
            let swapped = (s & !(1 << p)) | (1 << q);
            if s & (1 << q) != 0 {
                omit[i] = q;
            } else {
                let k = rows.binary_search(&swapped).unwrap();
                if omit[k] == q {
                    continue;
                }
                omit[i] = omit[k];
                omit[k] = q;
            }
            counts[p] -= 1;
            counts[q] += 1;
            moved = true;
            break;
        }
        assert!(moved);
    }
}

fn balanced_tape<const D: usize, const H: usize>(m: u32) -> Columns<D, H> {
    let rows = notices::<D>(m);
    let h = D + 1 - m as usize;
    let last = 1 << (h - 1);
    let mut tape = Columns::new();
    for (&s, j) in rows.iter().zip(balanced(&rows, h)) {
        let symbol = u8::from(j == h - 1);
        let group = if symbol == 0 { last - 1 } else { last };
        tape.entry([plan(s, group, symbol, j); H])
            .or_default()
            .insert(s, 1);
    }
    tape
}

fn deterministic<const D: usize>() {
    for m in 1..D as u32 {
        let h = D + 1 - m as usize;
        let words = balanced_tape::<D, 2>(m);
        let rows = notices::<D>(m).len();
        assert_eq!(words.len(), h);
        assert_eq!(words.values().map(BTreeMap::len).min(), Some(rows / h));
        assert_eq!(
            words.values().map(BTreeMap::len).max(),
            Some(rows.div_ceil(h))
        );
    }
}

#[test]
fn balanced_plans_attain_integral_and_rounded_caps() {
    deterministic::<2>();
    deterministic::<4>();
    deterministic::<5>();
    deterministic::<6>();
}

struct Saved<const D: usize> {
    epoch: u64,
    word: Plan<D>,
}

impl<const D: usize> Saved<D> {
    fn report(&self, epoch: u64) -> Option<Plan<D>> {
        (self.epoch == epoch).then_some(self.word)
    }
}

fn tapes<const D: usize, const H: usize>(
    m: u32,
    lottery: impl Fn(Owners) -> Vec<(Plan<D>, u128)>,
) -> (Columns<D, H>, Columns<D, H>) {
    let (mut fresh, mut sealed) = (Columns::new(), Columns::new());
    for s in notices::<D>(m) {
        let row = lottery(s);
        for &(word, weight) in &row {
            let saved = Saved { epoch: 1, word };
            assert_eq!(saved.report(2), None);
            *sealed
                .entry([saved.report(1).unwrap(); H])
                .or_default()
                .entry(s)
                .or_default() += weight;
        }
        for mut draw in 0..row.len().pow(H as u32) {
            let mut weight = 1;
            let word = std::array::from_fn(|_| {
                let (report, mass) = row[draw % row.len()];
                draw /= row.len();
                weight *= mass;
                report
            });
            *fresh.entry(word).or_default().entry(s).or_default() += weight;
        }
    }
    (fresh, sealed)
}

fn pairs<const D: usize>() {
    let (fresh, retained) = tapes::<D, 2>(2, |s| {
        let ends = [s.trailing_zeros() as usize, s.ilog2() as usize];
        // Enumerate independent sender and issuer coins. If the ends
        // straddle groups, only the sender's coin affects the outcome.
        ends.into_iter()
            .flat_map(|first| {
                let bit = first >= 2;
                ends.map(|second| {
                    let omit = if (second >= 2) == bit { second } else { first };
                    let group = if bit { mask::<D>() ^ 0b11 } else { 0b11 };
                    (plan::<D>(s, group, u8::from(bit), omit), 1)
                })
            })
            .collect()
    });
    assert_eq!(retained.len(), D);
    assert_eq!(fresh.len(), D * D);
    for (&[a, b], weights) in &retained {
        assert_eq!(a, b);
        assert_eq!(weights.len(), D - 1);
        assert!(weights.values().all(|&w| w == 2));
    }
    for (&[a, b], weights) in &fresh {
        assert_eq!(weights, &fresh[&[b, a]]);
        assert_eq!(weights.len(), if a == b { D - 1 } else { 1 });
        assert!(weights.values().all(|&w| w == 4));
    }
}

#[test]
fn two_distinct_omissions_identify_the_notice_only_on_refresh() {
    pairs::<4>();
    pairs::<5>();
    pairs::<6>();
}

fn tickets<const D: usize>(s: Owners, eligible: Owners) -> Vec<(Plan<D>, u128)> {
    let m = s.count_ones();
    let width = D - m as usize;
    let total = (1..=m).map(u128::from).product::<u128>();
    let weight = total / u128::from((s & eligible).count_ones());
    let (mut ungrouped, mut symbol) = (eligible, 0);
    let mut words = Vec::new();
    while ungrouped != 0 {
        let mut group = 0;
        for _ in 0..width {
            let bit = ungrouped & ungrouped.wrapping_neg();
            group |= bit;
            ungrouped ^= bit;
        }
        for j in (0..D).filter(|&j| s & group & (1 << j) != 0) {
            words.push((plan(s, group, symbol, j), weight));
        }
        symbol += 1;
    }
    words
}

fn worst<const D: usize, const H: usize>(
    cols: &Columns<D, H>,
    include: impl Fn(&[Plan<D>; H]) -> bool,
) -> (u128, u128) {
    cols.iter()
        .filter(|(word, _)| include(word))
        .map(|(_, weights)| {
            (
                *weights.values().max().unwrap(),
                weights.values().sum::<u128>(),
            )
        })
        .max_by(|&(n, d), &(m, e)| (n * e).cmp(&(m * d)))
        .unwrap()
}

fn ratio((numer, denom): (u128, u128), n: u128, d: u128) {
    assert_eq!(numer * d, denom * n, "{numer}/{denom} != {n}/{d}");
}
