use morph::{partition::Partition, split::IntegerWeights};

// Old IDs are 0 and 1. The new ID is 2 regardless of where its cell is inserted.
pub(super) fn refine(
    ends: [u64; 2],
    side: usize,
    weights: [u64; 2],
) -> Option<([u64; 3], [usize; 3])> {
    let parent = Partition::from_ends(&ends)?.range(side)?;
    let width = parent.end - parent.start;
    let local = IntegerWeights::of(&weights)?.ends(width).next()?;
    let cut = parent.start + local; // local <= width, even when the final end is MAX
    Some(if side == 0 {
        ([cut, ends[0], ends[1]], [0, 2, 1])
    } else {
        ([ends[0], cut, ends[1]], [0, 1, 2])
    })
}

pub(super) fn moved(before: Partition<'_>, after: Partition<'_>, owners: [usize; 3]) -> u64 {
    before
        .owner_changes(&[0, 1], after, &owners)
        .unwrap()
        .map(|(r, _, _)| r.end - r.start)
        .sum()
}

pub(super) fn run() {
    let ends = [6, 10];
    let before = Partition::from_ends(&ends).unwrap();
    let (local, ids) = refine(ends, 1, [1, 1]).unwrap();
    let mut fresh = IntegerWeights::of(&[4, 4, 2]).unwrap().ends(10);
    let fresh = core::array::from_fn::<_, 3, _>(|_| fresh.next().unwrap());
    for (name, ends) in [("local", local), ("fresh", fresh)] {
        let after = Partition::from_ends(&ends).unwrap();
        println!(
            "{name}: new owner {:?}, {} ranks change owner",
            after.range(2).unwrap(),
            moved(before, after, ids)
        );
    }

    let before = Partition::from_ends(&[2, 4, 6, 8, 10]).unwrap();
    let after = Partition::from_ends(&[1, 3, 7, 9, 10]).unwrap();
    for (r, from, to) in before.owner_changes(b"AABAB", after, b"ACCAB").unwrap() {
        println!(
            "reshape: {r:?} {} -> {}",
            char::from(*from),
            char::from(*to)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_bill_matches_individual_addresses() {
        for total in 0..=12 {
            for boundary in 0..=total {
                let ends = [boundary, total];
                let before = Partition::from_ends(&ends).unwrap();
                for side in 0..2 {
                    let weights = (0..=12).flat_map(|a| (0..=12).map(move |b| [a, b]));
                    for weights in weights.filter(|w| *w != [0, 0]) {
                        let (ends, ids) = refine(ends, side, weights).unwrap();
                        let after = Partition::from_ends(&ends).unwrap();
                        let mut changed = 0;
                        for rank in 0..total {
                            let (old, _) = before.locate(rank).unwrap();
                            let address = after.locate(rank).unwrap();
                            assert_eq!(after.rank(address), Some(rank));
                            let (cell, _) = address;
                            if old != ids[cell] {
                                assert_eq!((old, ids[cell]), (side, 2));
                                changed += 1;
                            }
                        }
                        let grant = after.range(side + 1).unwrap();
                        assert_eq!(changed, grant.end - grant.start);
                        assert_eq!(moved(before, after, ids), changed);
                    }
                }
            }
        }
    }

    #[test]
    fn recover_the_global_rank_before_relocating_an_old_address() {
        let ends = [6, 10];
        let before = Partition::from_ends(&ends).unwrap();
        let (local, ids) = refine(ends, 0, [1, 1]).unwrap();
        let after = Partition::from_ends(&local).unwrap();
        let rank = before.rank((1, 1)).unwrap(); // B, offset 1
        assert_eq!(after.rank((1, 1)), Some(4)); // still valid, now belongs to C
        assert_eq!(after.locate(rank), Some((2, 1)));
        assert_eq!(ids[2], 1); // same B, same rank 7
        let fresh = Partition::from_ends(&[4, 8, 10]).unwrap();
        let (local, ids) = refine(ends, 1, [1, 1]).unwrap();
        let local = Partition::from_ends(&local).unwrap();
        assert_eq!(local.range(2), fresh.range(2));
        assert_eq!(
            (moved(before, local, ids), moved(before, fresh, ids)),
            (2, 4)
        );
    }

    #[test]
    fn full_width_and_local_half_ties() {
        let max = u64::MAX;
        assert_eq!(
            refine([0, max], 1, [max, max]).unwrap().0,
            [0, 1 << 63, max]
        );
        assert_eq!(
            refine([max - 1, max], 1, [1, 1]).unwrap().0,
            [max - 1, max - 1, max]
        );
        assert_eq!(refine([max, max], 1, [1, 2]).unwrap().0, [max; 3]);
        assert_eq!(refine([1, 3], 0, [0, 0]), None);
    }
}
