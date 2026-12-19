//! A private shared schedule changes which owner can be omitted.
use super::super::literal;
use super::{Owners, install, notices, order, peak};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Trace<const D: usize> {
    symbol: usize,
    // The omitted owner is determined by the D-1 ordered issues.
    word: [usize; D],
}

type Masses<const D: usize> = BTreeMap<(usize, Trace<D>), Vec<usize>>;

fn interval(start: usize, end: usize) -> Owners {
    (1 << end) - (1 << start)
}

fn shared<const D: usize>(m: usize, b: usize) -> (Vec<Owners>, Masses<D>) {
    let h = D - m;
    let bucket = (b - 1) * h;
    let tickets: usize = (1..=h.min(m)).product();
    let notices = notices::<D>(m as u32);
    let mut paths = Masses::new();
    for (row, &s) in notices.iter().enumerate() {
        let mut mass = 0;
        // Uniform outside tickets implement the biased shared seed followed
        // by the sender's independent uniform draw within that seed's block.
        for ticket in h..D {
            let seed = (ticket - h) / bucket;
            let start = h + seed * bucket;
            let (symbol, group) = if s & (1 << ticket) == 0 {
                (0, interval(0, h))
            } else {
                let subgroup = (ticket - start) / h;
                let lo = start + subgroup * h;
                (subgroup + 1, interval(lo, (lo + h).min(D)))
            };
            let choices = s & group;
            let weight = tickets / choices.count_ones() as usize;
            for omit in (0..D).filter(|&i| choices & (1 << i) != 0) {
                let word = order::<D>(m, group, omit);
                assert!(!word[..m].iter().any(|i| group & (1 << i) != 0));
                let prefix = word[..m].iter().fold(0, |mask, i| mask | (1 << i));
                let paid = word[..D - 1].iter().fold(0, |mask, i| mask | (1 << i));
                // Enumerate literal issues from the locked prefix without
                // using the selected omission to define the obligations.
                assert!(literal::<D>(prefix, (D - 1 - m) as u32, &|result| {
                    result == paid && (0..D).all(|i| result & (1 << i) != 0 || s & (1 << i) != 0)
                }));
                install(word, s);
                paths
                    .entry((seed, Trace { symbol, word }))
                    .or_insert_with(|| vec![0; notices.len()])[row] += weight;
                mass += weight;
            }
        }
        assert_eq!(mass, m * tickets);
    }
    (notices, paths)
}

fn audit<const D: usize>(m: usize, notices: &[Owners], paths: &Masses<D>) -> (usize, usize) {
    let mut prefixes = BTreeMap::new();
    let mut public = BTreeMap::<_, Vec<usize>>::new();
    let mut revealed = (0, 1);
    for (&(seed, trace), masses) in paths {
        let prefix = &trace.word[..m];
        let stored = prefixes
            .entry((seed, trace.symbol))
            .or_insert_with(|| prefix.to_vec());
        assert_eq!(stored, prefix);
        let largest = *masses.iter().max().unwrap();
        let total = masses.iter().sum::<usize>();
        if largest * revealed.1 > total * revealed.0 {
            revealed = (largest, total);
        }
        let public_masses = public
            .entry(trace)
            .or_insert_with(|| vec![0; notices.len()]);
        for (total, path) in public_masses.iter_mut().zip(masses) {
            *total += path;
        }
    }
    let tickets: usize = (1..=(D - m).min(m)).product();
    for j in 0..D {
        let mut traces = public.iter().filter(|(tr, _)| tr.word[D - 1] == j);
        let (_, counts) = traces.next().unwrap();
        assert!(traces.next().is_none());
        for (&s, &weight) in notices.iter().zip(counts) {
            assert_eq!(weight, if s & (1 << j) != 0 { tickets } else { 0 });
        }
    }
    revealed
}

#[test]
fn shared_preview_two_biased_states_reach_the_absolute_cap() {
    let (notices, paths) = shared::<5>(3, 2);
    let avoid_fallback = notices.iter().position(|&s| s == interval(2, 5)).unwrap();
    assert!(
        paths
            .iter()
            .all(|((_, tr), mass)| tr.symbol != 0 || mass[avoid_fallback] == 0)
    );
    let has_seed = |seed| {
        (0..2).any(|symbol| {
            paths
                .keys()
                .any(|(k, tr)| *k == seed && tr.symbol == symbol)
        })
    };
    assert!(has_seed(0) && has_seed(1) && !has_seed(2));
    let shared_fallback = paths
        .keys()
        .any(|(seed, trace)| *seed == 0 && trace.symbol == 0 && paths.contains_key(&(1, *trace)));
    assert!(shared_fallback);
    let (a, b) = peak::<5>(&notices, 3, 0, 2, false);
    assert_eq!(5 * a, b);
    let (a, b) = audit::<5>(3, &notices, &paths);
    assert_eq!(2 * a, b);
}

#[test]
fn shared_preview_pads_only_the_schedule_not_the_omission_choices() {
    // Two binary-fanout blocks: four owners and three owners. The final
    // subgroup is a singleton padded with one owner for the early prefix.
    let (notices, paths) = shared::<9>(7, 3);
    for (&(seed, trace), mass) in &paths {
        assert!(seed < 2);
        if (seed, trace.symbol) == (1, 2) {
            assert_eq!(trace.word[8], 8);
            for (&s, &count) in notices.iter().zip(mass) {
                assert_eq!(count != 0, s & (1 << 8) != 0);
            }
        }
    }
    audit::<9>(7, &notices, &paths);
    // One state suffices when all outsider groups fit the alphabet.
    let (notices, paths) = shared::<6>(3, 2);
    assert!(paths.keys().all(|(seed, _)| *seed == 0));
    let (a, b) = audit::<6>(3, &notices, &paths);
    assert_eq!(10 * a, b);
}
