//! Build partition ends from exact integer weights in caller-owned storage.
//! Run `cargo run --locked --offline --example budgeted_view`.

use morph::{
    partition::Partition,
    split::{IntegerWeights, Weights},
};

fn main() {
    let a = 1u64 << 53;
    let budget = a + 1;
    let counts = [a, 1];
    let mut cuts = IntegerWeights::of(&counts).unwrap().ends(budget);
    let exact = [cuts.next().unwrap(), cuts.next().unwrap()];
    let parts = [a as f64, 1.0];
    let mut cuts = Weights::of(&parts).unwrap().ends(budget);
    let represented = [cuts.next().unwrap(), cuts.next().unwrap()];
    for (route, ends, expected) in [
        ("integer", exact, (1, 0)),
        ("binary64", represented, (0, a)),
    ] {
        let view = Partition::from_ends(&ends).unwrap();
        let widths = [ends[0], ends[1] - ends[0]];
        let owner = view.locate(budget - 1).unwrap();
        assert_eq!(view.total(), budget);
        assert_eq!(owner, expected);
        println!("{route}: widths {widths:?}; rank {a} -> (cell, offset) {owner:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partition_composition_timer_keeps_the_next_waits() {
        // Jobs take 2, 3, 4 ticks. At restart only A and C may get one
        // extra tick. Group timers by that choice, not by job.
        let ends = [2, 5, 9];
        let jobs = Partition::from_ends(&ends).unwrap();
        let timers = Partition::from_ends(&[3, 7]).unwrap();
        let save = |tick| {
            let (job, _) = jobs.locate(tick).unwrap();
            let left = ends[job] - tick;
            timers.rank(([1, 0, 1][job], left - 1)).unwrap()
        };
        let waits = |saved| {
            let (extra, offset) = timers.locate(saved).unwrap();
            let left = offset + 1;
            (left, left + extra as u64)
        };
        assert_eq!(save(0), save(7)); // A and C with two ticks left
        assert_eq!(waits(save(0)), (2, 3));
        assert_eq!(waits(save(3)), (2, 2)); // B with two ticks left
        assert_eq!(save(7) - 1, save(8)); // advance one tick within C
        assert_eq!(waits(save(8)), (1, 2));
    }

    #[test]
    fn partition_composition_block_prefix_keeps_padding_out() {
        // Read the record before the last two bits arrive: round each
        // length up to whole four-byte blocks before adding. The empty
        // record still has an index, but contributes no block.
        let bytes = Partition::from_ends(&[2, 2, 7]).unwrap();
        let mut count = 0;
        let ends = [2_u64, 0, 5].map(|len| {
            count += len.div_ceil(4);
            count
        });
        let blocks = Partition::from_ends(&ends).unwrap();
        assert_eq!(blocks.locate(1), Some((2, 0)));

        let decode = |code: u64| {
            let (record, block) = blocks.locate(code / 4)?;
            bytes.rank((record, 4 * block + code % 4))
        };
        for byte in 0..bytes.total() {
            let (record, offset) = bytes.locate(byte).unwrap();
            let prefix = blocks.rank((record, offset / 4)).unwrap();
            assert_eq!(decode(4 * prefix + offset % 4), Some(byte));
        }
        assert_eq!(decode(2), None);
        assert_eq!(decode(4), Some(2));
    }

    // Costs for S successive changes on four bins. Each run is
    // (extra toll per shift, change index, number of shifts at that price).
    struct Costs<const S: usize> {
        low: [i128; S],
        bill: i128,
        runs: Vec<(i128, usize, i128)>,
    }

    impl<const S: usize> Costs<S> {
        fn new(
            views: &[[u64; 4]],
            toll: [[u32; 4]; S],
            cap: [[u64; 4]; S],
        ) -> Result<Self, (usize, usize, usize)> {
            assert_eq!(views.len(), S + 1);
            let mut low = [0; S];
            let mut bill = 0;
            let mut runs = Vec::new();
            for (j, pair) in views.windows(2).enumerate() {
                assert_eq!(pair[0][3], pair[1][3]);
                let edges = [0, 1, 2, 3];
                let d = edges.map(|i| i128::from(pair[0][i]) - i128::from(pair[1][i]));
                let lower = |i: usize| d[i] - i128::from(cap[j][i]);
                let upper = |i: usize| d[i] + i128::from(cap[j][i]);
                let left = edges.into_iter().max_by_key(|&i| lower(i)).unwrap();
                let right = edges.into_iter().min_by_key(|&i| upper(i)).unwrap();
                let (lo, hi) = (lower(left), upper(right));
                if lo > hi {
                    return Err((j, left, right));
                }
                low[j] = lo;
                let t = toll[j].map(i128::from);
                bill += edges.map(|i| (d[i] - lo).abs() * t[i]).iter().sum::<i128>();
                let mut order = edges;
                order.sort_unstable_by_key(|&i| d[i]);
                let mut slope = -t.iter().sum::<i128>();
                let mut start = lo;
                for i in order {
                    let end = d[i].clamp(lo, hi);
                    if end > start {
                        runs.push((slope, j, end - start));
                    }
                    start = end;
                    slope += 2 * t[i];
                }
                if hi > start {
                    runs.push((slope, j, hi - start));
                }
            }
            runs.sort_unstable();
            Ok(Self { low, bill, runs })
        }

        fn at(&self, total: i128) -> Option<([i128; S], u128)> {
            let mut left = total - self.low.iter().sum::<i128>();
            if left < 0 {
                return None;
            }
            let (mut shifts, mut bill) = (self.low, self.bill);
            for &(price, j, count) in &self.runs {
                if left == 0 {
                    break;
                }
                let take = left.min(count);
                shifts[j] += take;
                bill += price * take;
                left -= take;
            }
            (left == 0).then_some((shifts, bill as u128))
        }

        // Multiples of one allow any shift; multiples of N restore slot labels.
        fn multiple(&self, period: i128) -> Option<([i128; S], u128)> {
            let mut best = self.low.iter().sum::<i128>();
            for &(price, _, count) in &self.runs {
                if price >= 0 {
                    break;
                }
                best += count;
            }
            let below = best - best.rem_euclid(period);
            if below == best {
                return self.at(best);
            }
            [below, below + period]
                .into_iter()
                .filter_map(|c| self.at(c))
                .min_by_key(|p| p.1)
        }
    }

    // Cap the last edge at zero to pin the seam.
    fn transfer(
        old: &[u64; 4],
        new: &[u64; 4],
        toll: [u32; 4],
        cap: [u64; 4],
    ) -> Result<(i128, u128), (usize, usize)> {
        let costs = Costs::new(&[*old, *new], [toll], [cap]).map_err(|(_, i, j)| (i, j))?;
        let ([shift], bill) = costs.multiple(1).unwrap();
        Ok((shift, bill))
    }

    fn ends(weights: [u64; 4], budget: u64) -> [u64; 4] {
        let mut cuts = IntegerWeights::of(&weights).unwrap().ends(budget);
        std::array::from_fn(|_| cuts.next().unwrap())
    }

    #[test]
    fn ring_capacity_can_force_every_edge_to_carry_a_unit() {
        let first = ends([1, 0, 0, 0], 2);
        let last = ends([0, 0, 0, 1], 2);
        let plan = |cap| transfer(&first, &last, [1; 4], cap);
        assert_eq!(plan([2; 4]), Ok((2, 2)));
        assert_eq!(plan([2, 2, 2, 0]), Ok((0, 6)));
        assert_eq!(plan([1; 4]), Ok((1, 4)));
        assert!(matches!(plan([1, 1, 1, 0]), Err((0..=2, 3))));

        let old = ends([2, 1, 1, 0], 4);
        let view = Partition::from_ends(&old).unwrap();
        for (weights, changed, best) in [([1; 4], 3, (1, 1)), ([1, 1, 2, 0], 2, (0, 2))] {
            let new = ends(weights, 4);
            let next = Partition::from_ends(&new).unwrap();
            let moved = (0..4).filter(|&r| view.locate(r).unwrap().0 != next.locate(r).unwrap().0);
            assert_eq!(moved.count(), changed);
            assert_eq!(transfer(&old, &new, [1; 4], [4; 4]), Ok(best));
        }
    }

    // Walk each lifted rank to its assigned bin. Never drop the lap at the seam.
    fn walk(
        old: Partition<'_>,
        new: Partition<'_>,
        shift: i128,
        toll: [u32; 4],
        cap: [u64; 4],
    ) -> Option<u128> {
        let n = i128::from(old.total());
        let mut used = [0; 4];
        let mut paid = 0;
        for r in 0..old.total() {
            let from = old.locate(r).unwrap().0 as i128;
            let target = i128::from(r) - shift;
            let slot = target.rem_euclid(n) as u64;
            let to = new.locate(slot).unwrap().0 as i128 + 4 * target.div_euclid(n);
            for edge in from.min(to)..from.max(to) {
                let i = edge.rem_euclid(4) as usize;
                used[i] += 1;
                if used[i] > cap[i] {
                    return None;
                }
                paid += u128::from(toll[i]);
            }
        }
        Some(paid)
    }

    #[test]
    fn ring_return_prices_the_lap_that_slot_labels_hide() {
        for n in 1..=4 {
            for moving in 1..=n {
                let views: [_; 5] = std::array::from_fn(|j| {
                    let mut weights = [n - moving, 0, 0, 0];
                    weights[j % 4] += moving;
                    ends(weights, n)
                });
                let forced = std::array::from_fn(|j| {
                    let mut caps = [0; 4];
                    caps[j] = moving;
                    caps
                });
                let period = i128::from(n);
                for cap in [[[n; 4]; 4], forced] {
                    for toll in [[[1; 4]; 4], [[1, 3, 2, 4]; 4]] {
                        let costs = Costs::new(&views, toll, cap).unwrap();
                        // Exhaust all lifts allowed by the seam cap. Keep the
                        // cheapest actual path to each cumulative shift.
                        let mut paths = std::collections::BTreeMap::from([(0, 0u128)]);
                        for (j, pair) in views.windows(2).enumerate() {
                            let old = Partition::from_ends(&pair[0]).unwrap();
                            let new = Partition::from_ends(&pair[1]).unwrap();
                            let mut next = std::collections::BTreeMap::new();
                            for c in -period..=period {
                                let Some(price) = walk(old, new, c, toll[j], cap[j]) else {
                                    continue;
                                };
                                for (&s, &bill) in &paths {
                                    let best = next.entry(s + c).or_insert(u128::MAX);
                                    *best = (*best).min(bill + price);
                                }
                            }
                            paths = next;
                        }
                        for s in -4 * period..=4 * period {
                            let quote = costs.at(s);
                            assert_eq!(quote.map(|p| p.1), paths.get(&s).copied());
                            if let Some((shifts, bill)) = quote {
                                assert_eq!(shifts.iter().sum::<i128>(), s);
                                let paid: u128 = views
                                    .windows(2)
                                    .enumerate()
                                    .map(|(j, pair)| {
                                        let a = Partition::from_ends(&pair[0]).unwrap();
                                        let b = Partition::from_ends(&pair[1]).unwrap();
                                        walk(a, b, shifts[j], toll[j], cap[j]).unwrap()
                                    })
                                    .sum();
                                assert_eq!(paid, bill);
                            }
                        }
                        for k in [1, period] {
                            let best = paths.iter().filter(|&(&s, _)| s % k == 0).map(|p| *p.1);
                            assert_eq!(costs.multiple(k).map(|p| p.1), best.min());
                        }
                        if n == 4 && moving == 3 && toll == [[1; 4]; 4] {
                            assert_eq!(costs.multiple(1).unwrap().1, 12);
                            if cap == forced {
                                assert_eq!(costs.multiple(period), None);
                            } else {
                                let (shifts, price) = costs.multiple(period).unwrap();
                                assert_eq!((shifts.iter().sum::<i128>(), price), (-4, 16));
                                assert_eq!(costs.at(0).unwrap().1, 18);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn ring_shift_matches_all_simple_assignments() {
        // Assign each old rank to any unfilled destination, walking either way.
        fn assign(
            old: Partition<'_>,
            mut need: [u64; 4],
            toll: [u32; 4],
            cap: [u64; 4],
        ) -> Option<u128> {
            let r = need.iter().sum::<u64>().checked_sub(1);
            let Some(rank) = r else { return Some(0) };
            let start = old.locate(rank).unwrap().0;
            let mut best = None;
            for step in [1, 3] {
                let (mut i, mut free, mut cost) = (start, cap, 0);
                for hops in 0..4 {
                    if need[i] > 0 && (hops != 0 || step == 1) {
                        need[i] -= 1;
                        if let Some(rest) = assign(old, need, toll, free) {
                            best = Some(best.unwrap_or(u128::MAX).min(cost + rest));
                        }
                        need[i] += 1;
                    }
                    let next = (i + step) % 4;
                    let edge = if step == 1 { i } else { next };
                    if free[edge] == 0 {
                        break;
                    }
                    free[edge] -= 1;
                    cost += u128::from(toll[edge]);
                    i = next;
                }
            }
            best
        }

        for n in 0..=4 {
            let views: std::collections::BTreeSet<_> = (1..81)
                .map(|mut code| {
                    let weights = std::array::from_fn(|_| {
                        let w = code % 3;
                        code /= 3;
                        w
                    });
                    ends(weights, n)
                })
                .collect();
            for a in &views {
                let old = Partition::from_ends(a).unwrap();
                for b in &views {
                    let new = Partition::from_ends(b).unwrap();
                    let need = [b[0], b[1] - b[0], b[2] - b[1], b[3] - b[2]];
                    for cap in [[n; 4], [n, n, n, 0], [1, 2, 0, 1], [1; 4]] {
                        let toll = [1, 4, 2, 3];
                        let plan = transfer(a, b, toll, cap);
                        assert_eq!(plan.ok().map(|p| p.1), assign(old, need, toll, cap));
                        let Ok((shift, bill)) = plan else {
                            let (i, j) = plan.unwrap_err();
                            let d = |k: usize| i128::from(a[k]) - i128::from(b[k]);
                            assert!(d(i) - d(j) > i128::from(cap[i] + cap[j]));
                            continue;
                        };
                        assert_eq!(walk(old, new, shift, toll, cap), Some(bill));
                    }
                }
            }
        }
    }

    #[test]
    fn every_small_end_is_the_closest_integer_with_even_ties() {
        for len in 0..=4 {
            for mut code in 0..5usize.pow(len as u32) {
                let mut weights = [0; 4];
                let weights = &mut weights[..len];
                for w in weights.iter_mut() {
                    *w = (code % 5) as u64;
                    code /= 5;
                }
                let total: u64 = weights.iter().sum();
                for budget in 0..=8 {
                    let Some(view) = IntegerWeights::of(weights) else {
                        assert_eq!(total, 0);
                        continue;
                    };
                    assert_ne!(total, 0);
                    let mut buf = [0; 4];
                    let ends = &mut buf[..len];
                    let cuts = view.ends(budget);
                    assert_eq!(cuts.len(), len);
                    for (slot, cut) in ends.iter_mut().zip(cuts) {
                        *slot = cut;
                    }
                    let mut prefix = 0;
                    for (&w, &end) in weights.iter().zip(ends.iter()) {
                        prefix += w;
                        // Compare rational distances with the common denominator
                        // removed. No division or quotient/remainder tie logic.
                        let target = prefix * budget;
                        let closest = (0..=budget)
                            .min_by_key(|&n| ((n * total).abs_diff(target), n % 2))
                            .unwrap();
                        assert_eq!(end, closest, "weights={weights:?} budget={budget}");
                    }
                    let partition = Partition::from_ends(ends).unwrap();
                    assert_eq!(partition.total(), budget);
                    for rank in 0..budget {
                        let address = partition.locate(rank).unwrap();
                        assert_eq!(partition.rank(address), Some(rank));
                    }
                }
            }
        }
    }

    #[test]
    fn grouping() {
        let weights = [125, 125, 129, 129, 129, 129, 129, 129];
        let full = IntegerWeights::of(&weights).unwrap();
        let grouped = IntegerWeights::of(&[125, 387]).unwrap();
        assert!(grouped.ends(256).eq([62, 256]));
        assert!(grouped.ends(512).eq([125, 512]));
        assert!(full.ends(512).eq([62, 125, 190, 254, 318, 383, 448, 512]));
        assert!(
            full.ends(1024)
                .eq([125, 250, 379, 508, 637, 766, 895, 1024])
        );

        let ids = [0, 1, 2, 3, 4, 5, 6, 7];
        let equal_ends = [128, 256, 384, 512, 640, 768, 896, 1024];
        let equal = Partition::from_ends(&equal_ends).unwrap();
        let mut least = u64::MAX;
        for j in 1..8 {
            for i in 0..j {
                let parts = ids.map(|k| if k == i || k == j { 125 } else { 129 });
                let mut end = 0;
                let weighted_ends = parts.map(|w| {
                    end += w;
                    end
                });
                let mut ends = [0; 8];
                let weighted = IntegerWeights::of(&parts)
                    .unwrap()
                    .partition(1024, &mut ends)
                    .unwrap();
                let moved = equal
                    .owner_changes(&ids, weighted, &ids)
                    .unwrap()
                    .map(|(range, _, _)| range.end - range.start)
                    .sum::<u64>();
                let scanned = (0..1024)
                    .filter(|&rank| {
                        weighted_ends.partition_point(|&end| end <= rank) != rank as usize / 128
                    })
                    .count() as u64;
                assert_eq!(moved, scanned, "smaller weights at {i}, {j}");
                match (i, j) {
                    (0, 1) => assert_eq!(moved, 24),
                    (1, 5) => assert_eq!(moved, 8),
                    _ => {}
                }
                least = least.min(moved);
            }
        }
        assert_eq!(least, 8);
    }

    #[test]
    fn scaling_weights_past_u64_preserves_full_width_ties_and_last_rank() {
        let max = u64::MAX;
        let wide = IntegerWeights::of(&[u64::MAX; 4]).unwrap();
        let unit = IntegerWeights::of(&[1; 4]).unwrap();
        assert!(wide.ends(max).eq(unit.ends(max)));
        assert!(
            wide.ends(max)
                .eq([1 << 62, 1 << 63, 3 * (1 << 62) - 1, max])
        );
        for counts in [[max - 1, 1], [max, 1]] {
            let mut cuts = IntegerWeights::of(&counts).unwrap().ends(max);
            let ends = [cuts.next().unwrap(), cuts.next().unwrap()];
            assert_eq!(ends, [max - 1, max]);
            assert_eq!(
                Partition::from_ends(&ends).unwrap().locate(max - 1),
                Some((1, 0))
            );
        }
    }
}
