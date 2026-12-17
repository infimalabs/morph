//! Read opening ranks from live words after regrouping the same ordered cells.
use morph::{credit::Credit, experimental::grants::CreditRange, partition::Partition};

const HALF: u64 = 1 << 63;
type Mark = (CreditRange, Credit);

fn span(start: u64, width: u64) -> CreditRange {
    CreditRange::new(
        Credit::from_bits(start),
        Credit::from_bits(start + (width - 1)),
    )
    .unwrap()
}

fn cut((range, word): Mark, k: u64) -> (u64, Mark) {
    let share = range.share_for_cut(k).unwrap();
    let (paid, next) = word.grant(1, share);
    (paid, (range.grant(1, share).after(paid).unwrap(), next))
}

// Split L|(M,R) or (L,M)|R. The actual issuer decides which branch to take.
fn descend(mark: Mark, left: u64, middle: u64, pair_left: bool) -> Mark {
    let (paid, next) = cut(mark, if pair_left { left + middle } else { left });
    match (pair_left, paid) {
        (true, 0) => cut(next, left).1,
        (false, 1) => cut(next, middle).1,
        _ => next,
    }
}

#[test]
fn credit_range_rebase_carries_a_point_through_nested_regroupings() {
    // 37^12 fits in a word. Only materialize three ends at a time.
    let total = 37_u64.pow(12);
    for rank in [0, total / 2, total - 1] {
        let mut mark = (span(0, total), Credit::from_bits(rank));
        let (mut origin, mut width) = (0, total);
        for depth in 0..12 {
            let unit = width / 37;
            let ends = [16 * unit, 28 * unit, width];
            let row = Partition::from_ends(&ends).unwrap();
            let (cell, offset) = row.locate(rank - origin).unwrap();
            let child = row.range(cell).unwrap();
            let routes = [false, true].map(|side| descend(mark, ends[0], 12 * unit, side));
            let [(a, x), (b, y)] = routes;
            assert_eq!(a.rebase(x, b), Some(y));
            assert_eq!(b.rebase(y, a), Some(x));
            // A real common next question, not a replacement of either ledger.
            assert_eq!(cut(routes[0], 7 * unit), cut(routes[1], 7 * unit));

            mark = routes[depth % 2];
            width = child.end - child.start;
            let live = mark.1;
            let start = if live.bits() < HALF {
                0
            } else {
                width.wrapping_neg()
            };
            let local = span(start, width).rebase(live, span(0, width)).unwrap();
            assert_eq!(local.bits(), offset);
            assert_eq!(origin + row.rank((cell, local.bits())).unwrap(), rank);
            origin += child.start;
        }
    }
}

#[test]
fn credit_range_one_more_word_can_hide_the_end_of_a_whole_vector() {
    let full = CreditRange::new(Credit::from_bits(0), Credit::from_bits(u64::MAX)).unwrap();
    let top = Credit::from_bits(u64::MAX);
    assert_eq!(full.rebase(top, full), Some(top));
    assert_eq!(full.rebase(top, span(0, u64::MAX)), None);
    assert_eq!(span(0, HALF).rebase(Credit::EVEN, span(HALF, HALF)), None);
    assert_eq!(
        span(HALF, HALF).rebase(Credit::EVEN, span(0, HALF)),
        Some(Credit::from_bits(0))
    );

    // Three leaves 1 | H+1 | 1. Even marking both outer leaves doesn't help.
    let w = HALF + 1;
    let route = |rank, side| descend((span(0, w + 2), Credit::from_bits(rank)), 1, w, side);
    let a = [0, 1, 2, w + 1].map(|r| route(r, false));
    let b = [0, HALF, HALF + 1, w + 1].map(|r| route(r, true));
    assert_eq!(a.map(|m| m.1), b.map(|m| m.1));
    assert_eq!(cut(a[1], 1).0, 0);
    assert_eq!(cut(b[1], 1).0, 1);
    // Move one bottom mark down one word. Only the bottom fits now.
    let witness = route(HALF - 1, true).1;
    assert_eq!(a[1].0.rebase(witness, span(1, w)), None);
    assert_eq!(
        b[1].0.rebase(witness, span(1, w)),
        Some(Credit::from_bits(HALF - 1))
    );
}

#[test]
fn credit_range_two_ticks_can_still_leave_the_live_end_unknown() {
    // Same width and word, but different opening cells under opposite 2:3 quotes.
    let u = 13_u64 << 55;
    let initial = span(0, 37 * u);
    let y = (21 * u).wrapping_neg();
    let (_, a) = cut((initial, Credit::from_bits(0)), 21 * u);
    let (_, b) = cut((initial, Credit::from_bits(16 * u + y)), 16 * u);
    assert_eq!(a.1, b.1);
    assert_eq!(cut(a, 12 * u).0, 0);
    assert_eq!(cut(b, 12 * u).0, 1);
}

#[test]
fn credit_range_two_words_can_carry_both_end_bits() {
    // Known widths w >= v > 0, w + v <= 2^64. No need to form the sum.
    let check = |w: u64, v: u64, x: u64, y: u64| {
        assert!(x < w && y < v && v <= w && w - 1 <= u64::MAX - v);
        let tiles = [(x, y), (w + y, x), (v + x, w + y), (y, v + x)];
        let decode = |(i, j)| match () {
            _ if i < w && j < v => Some((0, i, j)),
            _ if i >= w && i - w < v && j < w => Some((1, j, i - w)),
            _ if i >= v && i - v < w && j >= w && j - w < v => Some((2, i - v, j - w)),
            _ if i < v && j >= v && j - v < w => Some((3, j - v, i)),
            _ => None,
        };
        for (ends, pair) in tiles.into_iter().enumerate() {
            assert_eq!(decode(pair), Some((ends, x, y)));
        }
        if w > v {
            assert_eq!(decode((v, v)), None);
        }
    };
    for w in 1..=8 {
        for v in 1..=w {
            for x in 0..w {
                for y in 0..v {
                    check(w, v, x, y);
                }
            }
        }
    }
    check(HALF, HALF, HALF - 1, HALF - 1);
    check(u64::MAX, 1, u64::MAX - 1, 0);
}
