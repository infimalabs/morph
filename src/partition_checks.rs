use crate::partition::Partition;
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
