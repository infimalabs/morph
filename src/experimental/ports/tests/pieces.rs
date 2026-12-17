use super::{Balance, Error, Held, Limits, balances, read, refs, term};
use crate::experimental::rauzy::Cover;
use std::{ops::Range, vec, vec::Vec};

/// The weights of each balance tied at `port`.
fn weights(found: &[Result<Vec<Balance>, Error>], port: usize) -> Vec<Vec<(usize, i128)>> {
    let list = found[port].as_ref().unwrap();
    list.iter()
        .map(|b| b.terms.iter().map(|t| (t.port, t.coefficient)).collect())
        .collect()
}

// 2a − 3b sits at 7, 4, 30 and 11 within pieces, jumping between them as no
// rule predicts; c wanders.
const A: [i64; 9] = [5, 8, 100, -10, -1, 30, 33, 1000, 7];
const B: [i64; 9] = [1, 3, 0, -8, -2, 10, 12, 663, 2];
const C: [i64; 9] = [4, 9, 2, 2, 7, 1, 6, 5, 3];
const PIECES: [Range<usize>; 3] = [0..2, 3..5, 5..7];

#[test]
fn short_pieces_at_unrelated_levels_teach_one_balance_together() {
    let ports = [&A[..], &B, &C];
    // Alone, no piece has the four samples a two-port link needs.
    let line = Limits {
        order: 1,
        delay: 0,
        stride: 1,
        readmit: false,
    };
    for piece in PIECES {
        let alone: Vec<_> = ports.iter().map(|p| &p[piece.clone()]).collect();
        assert_eq!(read(&alone, line).unwrap().relations, vec![Ok(vec![]); 3]);
        let found = balances(&ports, &[piece]).unwrap();
        assert!(found.iter().all(|f| f.as_ref().unwrap().is_empty()));
    }
    let found = balances(&ports, &PIECES).unwrap();
    let balance = Balance {
        terms: vec![term(0, 0, 2), term(1, 0, -3)],
        levels: vec![-7, -4, -30],
    };
    assert_eq!(
        found,
        [Ok(vec![balance.clone()]), Ok(vec![balance]), Ok(vec![])]
    );
    // Two pieces leave two changes, one short of the three it takes.
    let found = balances(&ports, &PIECES[..2]).unwrap();
    assert_eq!(found[0], Ok(vec![]));
}

#[test]
fn a_later_piece_tests_the_weights_in_time_order_without_relearning() {
    let ports = [&A[..], &B, &C];
    let found = balances(&ports, &PIECES).unwrap();
    let balance = &found[0].as_ref().unwrap()[0];
    // Tick 7 jumps to a fresh level, which only tick 8 can test: it moves.
    assert_eq!(balance.check(&ports, 7..8), Ok(Held::Unconfirmed));
    assert_eq!(
        balance.check(&ports, 7..9),
        Ok(Held::Broken { level: -11, at: 8 })
    );
    assert_eq!(
        balance.check(&ports, 5..7),
        Ok(Held::Kept {
            level: -30,
            rows: 2
        })
    );
    assert_eq!(found, balances(&ports, &PIECES).unwrap());
    // One-row pieces add levels but no change, so the same weights.
    let rows = [0..2, 2..3, 3..5, 5..7, 8..9];
    let more = balances(&ports, &rows).unwrap();
    assert_eq!(weights(&more, 0), weights(&found, 0));
    assert_eq!(more[0].as_ref().unwrap()[0].levels, [-7, -200, -4, -30, -8]);
    let single: Vec<_> = (0..9).map(|t| t..t + 1).collect();
    let none = balances(&ports, &single).unwrap();
    assert!(none.iter().all(|f| f.as_ref().unwrap().is_empty()));
}

#[test]
fn a_change_past_i64_is_kept_whole() {
    let wide = [i64::MIN, i64::MAX].repeat(3);
    let step = [0, 1].repeat(3);
    let found = balances(&[&wide, &step], &[0..2, 2..4, 4..6]).unwrap();
    let balance = Balance {
        terms: vec![term(0, 0, 1), term(1, 0, -i128::from(u64::MAX))],
        levels: vec![1 << 63; 3],
    };
    assert_eq!(found, [Ok(vec![balance.clone()]), Ok(vec![balance])]);
    let learned = &found[0].as_ref().unwrap()[0];
    let held: [&[i64]; 2] = [&[0, 0], &[i64::MAX, i64::MIN]];
    // Each weighted sum fits i128 but their difference does not.
    assert_eq!(
        learned.check(&held, 0..2),
        Ok(Held::Broken {
            level: i128::from(u64::MAX) * i128::from(i64::MAX),
            at: 1,
        })
    );
    assert_eq!(learned.check(&held[..1], 0..1), Err(Error::Shape));
    assert_eq!(learned.check(&[&wide, &step[..1]], 0..2), Err(Error::Shape));
    assert_eq!(learned.check(&[], 2..2), Ok(Held::Unconfirmed));
}

/// Whether B, A + C and A + D all still balance the bins.
fn within_cut(found: &[Result<Vec<Balance>, Error>]) -> bool {
    let ties = |port: usize| {
        found[port]
            .as_ref()
            .map_or(vec![], |_| weights(found, port))
    };
    ties(1).contains(&vec![(1, 1)])
        && ties(0).contains(&vec![(0, 1), (2, 1)])
        && ties(0).contains(&vec![(0, 1), (3, 1)])
}

#[test]
fn the_first_short_cuts_of_the_plastic_cover_pool_to_their_balances() {
    let mut cover = Cover::default();
    let mut bins: [Vec<i64>; 4] = Default::default();
    let mut cuts = vec![0];
    // A cut ends on the split that empties the finest bin.
    while cuts.len() < 8 {
        let n = cover.dots().iter().map(|d| d.exponent).min().unwrap();
        cover.split();
        let mut row = [0_i64; 4];
        for dot in cover.dots() {
            row[(dot.exponent - n) as usize] += 1;
        }
        for (port, count) in bins.iter_mut().zip(row) {
            port.push(count);
        }
        if row[0] == 0 {
            cuts.push(bins[0].len());
        }
    }
    let ranges: Vec<_> = cuts.windows(2).map(|w| w[0]..w[1]).collect();
    assert_eq!(ranges, [0..1, 1..2, 2..3, 3..4, 4..6, 6..8, 8..11]);
    let ports = refs(&bins);
    // No cut alone holds the three changes a two-port balance needs.
    for range in &ranges {
        let alone = balances(&ports, core::slice::from_ref(range)).unwrap();
        assert_eq!(alone[0], Ok(vec![]));
    }
    let found = balances(&ports, &ranges).unwrap();
    assert!(within_cut(&found));
    assert_eq!(
        found[1].as_ref().unwrap()[0].levels,
        [0, -1, -1, -2, -2, -3, -4]
    );
    // Any one sample off by one, where a cut has a change to spoil.
    for tick in 4..11 {
        for port in 0..4 {
            let mut damaged = bins[port].clone();
            damaged[tick] += 1;
            let mut spoiled = ports.clone();
            spoiled[port] = &damaged;
            assert!(!within_cut(&balances(&spoiled, &ranges).unwrap()));
        }
    }
    // Any boundary moved one row into the next binning or back.
    for i in 4..ranges.len() {
        for shift in [-1, 1] {
            let mut moved = ranges.clone();
            let at = moved[i].start.checked_add_signed(shift).unwrap();
            (moved[i - 1].end, moved[i].start) = (at, at);
            if moved[i - 1].is_empty() || moved[i].is_empty() {
                continue;
            }
            assert!(!within_cut(&balances(&ports, &moved).unwrap()));
        }
    }
}
