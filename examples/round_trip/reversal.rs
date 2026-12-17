use super::machine::{Symbol, step};
use std::collections::BTreeMap;

// The log mask is public and fixed. Only selected output bits are stored.
fn observation(mut state: u8, word: &[Symbol], log: u8) -> (u8, u8) {
    let mut bits = 0;
    for (t, &symbol) in word.iter().enumerate() {
        let (next, output) = step(state, symbol);
        if log & (1 << t) != 0 {
            bits = (bits << 1) | u8::from(output);
        }
        state = next;
    }
    (state, bits)
}

fn history(mut state: u8, word: &[Symbol]) -> Vec<u8> {
    let mut trace = vec![state];
    for &s in word {
        state = step(state, s).0;
        trace.push(state);
    }
    trace
}

fn check(starts: &[u8], word: &[Symbol], log: u8) -> usize {
    let mut fibers = BTreeMap::new();
    for &s in starts {
        fibers
            .entry(observation(s, word, log))
            .or_insert_with(Vec::new)
            .push(s);
    }
    let largest = fibers.values().max_by_key(|f| f.len()).unwrap();
    let m = largest.len();
    let mut shortened = BTreeMap::new();
    let mut witness = None;
    for (&seen, members) in &fibers {
        for (tag, &start) in members.iter().enumerate() {
            // Decode from (seen,tag) without the encoder's bucket table.
            let decoded = starts
                .iter()
                .copied()
                .filter(|&s| observation(s, word, log) == seen)
                .nth(tag)
                .unwrap();
            assert_eq!(decoded, start);
            assert_eq!(history(decoded, word).last(), Some(&seen.0));
            if m > 1
                && let Some(other) = shortened.insert((seen, tag % (m - 1)), start)
            {
                assert_ne!(other, start);
                witness = Some((other, start));
            }
        }
    }
    if m > 1 {
        assert!(witness.is_some());
    }
    m
}

#[test]
fn minimal_endpoint_tags() {
    use Symbol::{Decrement as D, Rotate as R};
    let all = [0, 1, 2, 3];
    for n in 1..=3 {
        let word = &[D; 3][..n];
        assert_eq!(check(&all, word, 0), n + 1);
        assert_eq!(check(&all, word, (1 << n) - 1), 1);
    }
    assert_eq!(check(&all, &[R; 3], 0), 1);
    assert_eq!(check(&all, &[], 0), 1);
    assert_eq!(check(&[1, 2, 3], &[D], 0), 1);
    assert_eq!(check(&all, &[D; 3], 0b010), 2);
    assert_eq!(history(0, &[D, R, D]), [0, 0, 1, 0]);
    assert_eq!(history(1, &[D, R, D]), [1, 0, 1, 0]);
    assert_eq!(check(&all, &[D, R, D], 0), 2);
}
