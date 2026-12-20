use crate::partition::{Partition, RankSpan, SpanError};
use std::vec::Vec;

// Walk raw widths, not cumulative ends. The remainder is a local offset only
// when a cell owns it; at or past the endpoint there is no partial cell.
fn scan(widths: &[u64], mut remaining: u64) -> (usize, Option<u64>) {
    for (i, &width) in widths.iter().enumerate() {
        if remaining < width {
            return (i, Some(remaining));
        }
        remaining -= width;
    }
    (widths.len(), None)
}

#[test]
fn every_small_ordered_partition_agrees_with_the_width_walk() {
    fn visit(widths: &mut [u64; 5], ends: &mut [u64; 5], len: usize, total: u64) {
        let p = Partition::from_ends(&ends[..len]).unwrap();
        assert_eq!(p.total(), total);
        let mut start = 0;
        for (i, &width) in widths[..len].iter().enumerate() {
            assert_eq!(p.range(i), Some(start..start + width));
            for offset in 0..=width {
                assert_eq!(
                    p.rank((i, offset)),
                    (offset < width).then_some(start + offset)
                );
            }
            start += width;
        }
        assert_eq!(p.range(len), None);
        assert_eq!(p.rank((len, 0)), None);
        for r in 0..=total + 1 {
            let (i, offset) = scan(&widths[..len], r);
            assert_eq!(p.prefix_len(r), i);
            assert_eq!(p.locate(r), offset.map(|o| (i, o)));
        }
        if len < widths.len() {
            for width in 0..=5 - total {
                widths[len] = width;
                ends[len] = total + width;
                visit(widths, ends, len + 1, total + width);
            }
        }
    }
    visit(&mut [0; 5], &mut [0; 5], 0, 0);
}

#[test]
fn changed_runs_are_exact_and_maximal_for_every_small_labeled_view() {
    for n in 0..=4 {
        let layouts: Vec<_> = (0..=n)
            .flat_map(|a| (a..=n).map(move |b| [a, b, n]))
            .collect();
        let labels = |mask: u8| [mask & 1, (mask >> 1) & 1, (mask >> 2) & 1];
        for left in &layouts {
            for right in &layouts {
                let before = Partition::from_ends(left).unwrap();
                let after = Partition::from_ends(right).unwrap();
                for a in (0..8).map(labels) {
                    for b in (0..8).map(labels) {
                        let pair = |rank| {
                            (
                                a[left.iter().position(|&x| rank < x).unwrap()],
                                b[right.iter().position(|&x| rank < x).unwrap()],
                            )
                        };
                        let mut changes = before.owner_changes(&a, after, &b).unwrap();
                        let mut r = 0;
                        while r < n {
                            let (from, to) = pair(r);
                            let start = r;
                            r += 1;
                            while r < n && pair(r) == (from, to) {
                                r += 1;
                            }
                            if from != to {
                                assert_eq!(changes.next(), Some((start..r, &from, &to)));
                            }
                        }
                        assert_eq!(changes.next(), None);
                    }
                }
            }
        }
    }
}

#[test]
fn changes_require_matching_domains_and_labels_not_matching_cell_counts() {
    let empty = Partition::from_ends(&[]).unwrap();
    let zeros = Partition::from_ends(&[0, 0]).unwrap();
    assert_eq!(empty.owner_changes(&[], zeros, b"AB").unwrap().next(), None);
    let old = Partition::from_ends(&[0, 1, u64::MAX]).unwrap();
    let new = Partition::from_ends(&[u64::MAX]).unwrap();
    assert!(old.owner_changes(b"XAA", empty, b"").is_none());
    assert!(old.owner_changes(b"AA", new, b"B").is_none());
    assert!(old.owner_changes(b"XAA", new, b"BB").is_none());
    assert!(
        old.owner_changes(b"XAA", new, b"B")
            .unwrap()
            .eq([(0..u64::MAX, &b'A', &b'B')])
    );
}

#[test]
fn span_matches_every_rank_after_descent_restart_and_return() {
    for n in 1..=5 {
        for a in 0..=n {
            for b in a..=n {
                check_spans(a, b, n);
            }
        }
    }
}

fn check_spans(a: u64, b: u64, n: u64) {
    let widths = [a, b - a, n - b];
    let ends = [a, b, n];
    let view = Partition::from_ends(&ends).unwrap();
    for start in 0..n {
        for end in start + 1..=n {
            let span = RankSpan::new(n, start..end).unwrap();
            let (cell, first) = scan(&widths, start);
            let split = (start + 1..end).find(|&r| scan(&widths, r).0 != cell);
            let result = span.locate(view);
            if let Some(cut) = split {
                assert_eq!(result, Err(SpanError::Split { cut }));
                continue;
            }
            let (owner, local) = result.unwrap();
            assert_eq!(owner, cell);
            assert!(
                local
                    .ranks()
                    .eq((start..end).map(|r| scan(&widths, r).1.unwrap()))
            );
            let restored = RankSpan::new(widths[cell], local.ranks()).unwrap();
            assert_eq!(restored.lift(view, owner), Some(span));
            if start + 1 == end {
                assert_eq!(local.exact(), first);
                assert_eq!(view.point((owner, first.unwrap())), Some(span));
            } else {
                assert_eq!(local.exact(), None);
            }
            // Move the next cut independently inside this cell.
            for k in 0..=widths[cell] {
                let child = [k, widths[cell]];
                let nested = Partition::from_ends(&child).unwrap();
                let absolute = [start - first.unwrap() + k, n];
                let flat = Partition::from_ends(&absolute).unwrap();
                match (restored.locate(nested), span.locate(flat)) {
                    (Ok((i, detail)), Ok((j, _))) => {
                        assert_eq!(i, j);
                        let back = detail.lift(nested, i).unwrap();
                        assert_eq!(back.lift(view, owner), Some(span));
                    }
                    (Err(SpanError::Split { cut }), Err(SpanError::Split { cut: r })) => {
                        assert_eq!((cut, r), (k, absolute[0]));
                    }
                    _ => panic!("nested and direct decisions differ"),
                }
            }
        }
    }
}

#[test]
fn span_repacking_does_not_widen_or_invent_an_offset() {
    let a = Partition::from_ends(&[1, 3, 5]).unwrap();
    let b = Partition::from_ends(&[4, 5]).unwrap();
    let c = Partition::from_ends(&[1, 1, 5]).unwrap();
    let retained = RankSpan::new(5, a.range(1).unwrap()).unwrap();
    let (owner, offsets) = retained.locate(b).unwrap();
    let via = offsets.lift(b, owner).unwrap();
    assert_eq!(via.locate(c), retained.locate(c));
    assert_eq!(via.locate(c).unwrap().1.ranks(), 0..2);
    let forgotten = RankSpan::new(5, b.range(owner).unwrap()).unwrap();
    assert_eq!(forgotten.locate(c), Err(SpanError::Split { cut: 1 }));
    let [left, right] = [0, 1].map(|i| b.point((owner, i)).unwrap());
    assert_ne!(left.locate(c).unwrap().0, right.locate(c).unwrap().0);
}

#[test]
fn span_boundaries_include_the_last_unit_but_never_eof() {
    let max = u64::MAX;
    let empty = Partition::from_ends(&[]).unwrap();
    let view = Partition::from_ends(&[0, u64::MAX - 1, u64::MAX, u64::MAX]).unwrap();
    assert!(Partition::from_ends(&[max, 0]).is_none());
    assert_eq!(empty.point((0, 0)), None);
    assert_eq!(RankSpan::new(0, 0..0), None);
    assert_eq!(RankSpan::new(max, max..max), None);
    assert_eq!(RankSpan::new(max, max..0), None);
    assert_eq!(RankSpan::new(max - 1, max - 1..max), None);
    for bad in [
        (0, 0),
        (1, max - 1),
        (2, 1),
        (2, max),
        (3, 0),
        (usize::MAX, 0),
    ] {
        assert_eq!(view.point(bad), None);
    }
    let last = view.point((2, 0)).unwrap();
    assert_eq!(last.exact(), Some(max - 1));
    assert_eq!(last.locate(empty), Err(SpanError::UnequalTotal));
    let (_, local) = last.locate(view).unwrap();
    assert_eq!(local.lift(view, 2), Some(last));
    assert_eq!(local.lift(view, 1), None);
    assert_eq!(local.lift(view, usize::MAX), None);
    let whole = RankSpan::new(max, 0..max).unwrap();
    assert_eq!(whole.locate(view), Err(SpanError::Split { cut: max - 1 }));
    assert_eq!(whole.lift(view, 2), None);
}
