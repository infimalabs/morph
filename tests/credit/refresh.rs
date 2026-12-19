//! A second publication is not a second installation.
use super::preview::{group_for, install, order};
use super::{Owners, mask, notices};
use std::collections::BTreeMap;

#[path = "refresh_pair.rs"]
mod pair;
#[path = "refresh_triple.rs"]
mod triple;

// Key the symbol separately from the D-1 issues. Its position L is fixed.
type Plan<const D: usize> = [u8; D];
type Columns<const D: usize, const H: usize> = BTreeMap<[Plan<D>; H], BTreeMap<Owners, u128>>;

fn plan<const D: usize>(s: Owners, group: Owners, symbol: u8, omit: usize) -> Plan<D> {
    assert_ne!(group & (1 << omit), 0);
    let word = order::<D>(s.count_ones() as usize, group, omit);
    install(word, s);
    std::array::from_fn(|i| if i == 0 { symbol } else { word[i - 1] as u8 })
}

// Use the last h owners so the first m-1 issues can bind before the preview.
fn balanced<const D: usize>(rows: &[Owners], first: usize) -> Vec<usize> {
    let mut omit: Vec<_> = rows.iter().map(|s| s.ilog2() as usize).collect();
    let mut counts = [0; D];
    for &j in &omit {
        counts[j] += 1;
    }
    loop {
        let p = (first..D).max_by_key(|&i| counts[i]).unwrap();
        let q = (first..D).min_by_key(|&i| counts[i]).unwrap();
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
    let first = m as usize - 1;
    let eligible = mask::<D>() ^ ((1 << first) - 1);
    let mut tape = Columns::new();
    for (&s, j) in rows.iter().zip(balanced::<D>(&rows, first)) {
        let (symbol, group) = group_for(eligible, D - m as usize, j);
        tape.entry([plan(s, group, symbol as u8, j); H])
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
        let sizes = words.values().map(BTreeMap::len);
        assert_eq!(sizes.clone().min(), Some(rows / h));
        assert_eq!(sizes.max(), Some(rows.div_ceil(h)));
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
            let repeated = [saved.report(1).unwrap(); H];
            *sealed.entry(repeated).or_default().entry(s).or_default() += weight;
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
    let m = s.count_ones() as usize;
    let choices = s & eligible;
    let weight = (1..=m as u128).product::<u128>() / u128::from(choices.count_ones());
    (0..D)
        .filter(|i| choices & (1 << i) != 0)
        .map(|j| {
            let (symbol, group) = group_for(eligible, D - m, j);
            (plan(s, group, symbol as u8, j), weight)
        })
        .collect()
}

fn check_uniform<const D: usize, const H: usize>(m: u32) -> u128 {
    let rows = notices::<D>(m);
    let support = |r| rows.iter().filter(|&&s| s & r == r).count() as u128;
    let (fresh, sealed) = tapes::<D, H>(m, |s| tickets(s, mask::<D>()));
    for (word, weights) in fresh.iter().chain(&sealed) {
        let omitted = word.iter().fold(0, |out, report| {
            let issued = report[1..].iter().fold(0, |mask, &i| mask | (1 << i));
            out | (mask::<D>() ^ issued)
        });
        assert_eq!(weights.len() as u128, support(omitted));
        assert!(weights.keys().all(|s| s & omitted == omitted));
        let first = weights.values().next().unwrap();
        assert!(weights.values().all(|mass| mass == first));
    }
    let many = support((1 << H.min(m as usize)) - 1);
    ratio(worst(&fresh, |_| true), 1, many);
    ratio(worst(&sealed, |_| true), 1, support(1));
    many
}

fn worst<const D: usize, const H: usize>(
    cols: &Columns<D, H>,
    include: impl Fn(&[Plan<D>; H]) -> bool,
) -> (u128, u128) {
    cols.iter()
        .filter(|(word, _)| include(word))
        .map(|(_, row)| (*row.values().max().unwrap(), row.values().sum::<u128>()))
        .max_by(|&(n, d), &(m, e)| (n * e).cmp(&(m * d)))
        .unwrap()
}

fn ratio((numer, denom): (u128, u128), n: u128, d: u128) {
    assert_eq!(numer * d, denom * n, "{numer}/{denom} != {n}/{d}");
}
