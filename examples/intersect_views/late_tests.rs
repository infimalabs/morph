use super::*;

// Independent census: bitmasks with the same three counts are all the possible worlds.
fn hits(mask: u32, range: Range<usize>) -> usize {
    (mask >> range.start & ((1 << range.len()) - 1)).count_ones() as usize
}

#[test]
fn every_five_site_window_matches_all_indistinguishable_sources() {
    for a in 0..=5 {
        for b in a..=5 {
            let signature = |w| [hits(w, 0..a), hits(w, a..b), hits(w, b..5)];
            for w in 0..32 {
                let flags: [bool; 5] = core::array::from_fn(|i| (w >> i) & 1 != 0);
                let source = Source {
                    generation: 7,
                    flags: &flags,
                };
                let old = Capture::new(source, [a, b, 5]);
                for start in 0..=5 {
                    for end in start..=5 {
                        let window = start..end;
                        let (lo, hi) = (0..32)
                            .filter(|&v| signature(v) == signature(w))
                            .map(|v| hits(v, window.clone()))
                            .fold((usize::MAX, 0), |(lo, hi), n| (lo.min(n), hi.max(n)));
                        let q = old.ask(window.clone());
                        assert_eq!((q.low, q.high), (lo, hi));
                        #[cfg(feature = "experimental")]
                        {
                            let bins = [0..a, a..b, b..5].map(|bin| {
                                let selected = bin.clone().filter(|i| window.contains(i)).count();
                                (bin.len(), hits(w, bin), selected)
                            });
                            let price = morph::experimental::evidence::flag_count(bins).unwrap();
                            assert_eq!((price.low, price.high), (lo, hi));
                            assert_eq!(price.probes, q.count(Some(source)).unwrap().1);
                        }
                        let truth = hits(w, window);
                        assert_eq!(q.count(Some(source)).unwrap().0, truth);
                        assert_eq!(q.count(None), (lo == hi).then_some((truth, 0)));
                        for t in 0..=6 {
                            assert_eq!(
                                q.at_least(t, None),
                                (t <= lo || t > hi).then_some((truth >= t, 0))
                            );
                            assert_eq!(q.at_least(t, Some(source)).unwrap().0, truth >= t);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_late_threshold_needs_the_matching_generation() {
    let left = Source {
        generation: 1,
        flags: &[true, false],
    };
    let right = Source {
        generation: 2,
        flags: &[false, true],
    };
    let q = Capture::new(left, [2]).ask(0..1);
    let other = Capture::new(right, [2]).ask(0..1);
    assert_eq!((q.low, q.high), (0, 1));
    assert_eq!((q.low, q.high), (other.low, other.high));
    assert_eq!(q.at_least(1, None), None);
    assert_eq!(q.at_least(1, Some(right)), None);
    assert_eq!(q.at_least(1, Some(left)), Some((true, 1)));
    assert_eq!(other.at_least(1, Some(right)), Some((false, 1)));
    assert_eq!(q.at_least(2, Some(right)), Some((false, 0)));
}

#[test]
fn inner_window_reads_both_complement_pieces() {
    let source = Source {
        generation: 1,
        flags: &[true, true, true, false, false, true, false],
    };
    let q = Capture::new(source, [7]).ask(1..6);
    assert_eq!((q.low, q.high), (2, 4));
    assert_eq!(q.count(Some(source)), Some((3, 2)));
    assert_eq!(q.at_least(2, None), Some((true, 0)));
}

#[test]
fn unequal_boundary_bins_can_use_opposite_sides() {
    let source = Source {
        generation: 2,
        flags: &[
            true, false, true, false, true, false, false, true, false, true,
        ],
    };
    let q = Capture::new(source, [4, 10]).ask(1..6);
    // The first bin requires its one outside flag, the second its two inside flags.
    assert_eq!((q.low, q.high), (1, 4));
    assert_eq!(q.count(Some(source)), Some((2, 3)));
}

#[test]
fn plastic_cut_moves_the_blind_spot_without_adding_a_bin() {
    for rank in [27, 28] {
        let flags: [_; 37] = core::array::from_fn(|i| i == rank);
        let source = Source {
            generation: rank as u64,
            flags: &flags,
        };
        let plain = Capture::new(source, [21, 30, 37]);
        let outward = Capture::new(source, [21, 28, 37]);
        let need = plain.ask(0..28);
        assert_eq!(need.at_least(1, None), None);
        assert_eq!(need.at_least(1, Some(source)), Some((rank == 27, 2)));
        assert_eq!(outward.ask(0..28).at_least(1, None), Some((rank == 27, 0)));
        if rank == 28 {
            assert_eq!(plain.ask(0..30).count(None), Some((1, 0)));
            assert_eq!(outward.ask(0..30).count(None), None);
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn plastic_join_recovers_both_counts_but_the_middle_needs_a_facing() {
    use morph::experimental::joining::short_prev;

    // Independent construction by binary cuts. A child puts its larger
    // piece against its outside edge. No flag changes rank.
    type Piece = (usize, bool); // Padovan index, larger piece on the right
    fn cut((n, right): Piece, long: bool) -> [Piece; 2] {
        let [big, small] = if long { [n - 1, n - 5] } else { [n - 2, n - 3] };
        let [l, r] = if right { [small, big] } else { [big, small] };
        [(l, false), (r, true)]
    }
    fn join(parent: Piece, long: bool) -> [Piece; 3] {
        let [left, right] = cut(parent, long);
        if parent.1 != long {
            let [a, b] = cut(left, long);
            [a, b, right]
        } else {
            let [b, c] = cut(right, long);
            [left, b, c]
        }
    }

    let mut p = [1; 21];
    for n in 3..p.len() {
        p[n] = p[n - 2] + p[n - 3];
    }
    let widths = |row: [Piece; 3]| row.map(|(n, _)| p[n]);
    let flags: [_; 200] = core::array::from_fn(|i| i % 3 == 0);
    for n in 12..p.len() {
        let source = Source {
            generation: n as u64,
            flags: &flags[..p[n]],
        };
        for right in [false, true] {
            let root = (n, right);
            let [short, long] = [false, true].map(|law| join(root, law));
            let [x, y, z] = widths(short);
            assert_eq!(widths(long), [x, y, z]);
            let saved = Capture::new(source, [x, x + y, x + y + z]);
            for law in [false, true] {
                let end = p[cut(root, law)[0].0];
                let truth = ones(&source.flags[..end]);
                assert_eq!(saved.ask(0..end).count(None), Some((truth, 0)));
            }

            // Predict every next row from just the three old ends. Compare
            // with either route independently at each of the three children.
            let [a, b, c] = if x > z { [x, y, z] } else { [z, y, x] };
            let mut ends = [a, a + b, a + b + c].map(|e| e as i64);
            for step in 1..=6 {
                ends = short_prev(ends).unwrap();
                let i = match step {
                    2 => 0,
                    5 => 2,
                    6 => 1,
                    _ => continue,
                };
                let i = if x > z { i } else { 2 - i };
                let [u, v, w] = ends;
                let mut expected = [u, v - u, w - v].map(|s| usize::try_from(s).unwrap());
                let face_right = i == 2 || (i == 1 && z > x);
                if face_right {
                    expected.reverse();
                }
                for mut child in [short[i], long[i]] {
                    if i == 1 {
                        child.1 = z > x;
                    }
                    for law in [false, true] {
                        assert_eq!(widths(join(child, law)), expected);
                    }
                }
            }
            if n == 14 && !right {
                // Before the reset, the same 2/3 request assigns rank 24
                // to different sides of the middle seven.
                let owner = |middle| 24 < x + p[cut(middle, false)[0].0];
                assert!(owner(short[1]));
                assert!(!owner(long[1]));
            }
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn every_open_threshold_costs_the_full_recount_in_the_worst_case() {
    use morph::experimental::evidence::flag_count;

    // Each bit names one of the 64 possible six-site tapes. Try every
    // informative next site, allowing a different strategy on either reply.
    fn worlds(test: impl Fn(u32) -> bool) -> u64 {
        (0..64).filter(|&w| test(w)).fold(0, |set, w| set | 1 << w)
    }
    fn depth(possible: u64, yes: u64, sites: &[u64]) -> usize {
        if possible & yes == 0 || possible & !yes == 0 {
            return 0;
        }
        sites
            .iter()
            .map(|&site| (possible & site, possible & !site))
            .filter(|&(a, b)| a != 0 && b != 0)
            .map(|(a, b)| 1 + depth(a, yes, sites).max(depth(b, yes, sites)))
            .min()
            .unwrap()
    }

    let sites: [_; 6] = core::array::from_fn(|i| worlds(|w| w & (1 << i) != 0));
    let size = |bits: u32| bits.count_ones() as usize;
    for (bins, tape) in [
        ([0b000011, 0b001100, 0b110000], 0b010101),
        ([0b000111, 0b111000, 0], 0b011001),
        ([0b001111, 0b110000, 0], 0b110011),
        ([0b111111, 0, 0], 1),
    ] {
        let possible = worlds(|w| bins.iter().all(|&b| size(w & b) == size(tape & b)));
        for selection in 0..64 {
            let q =
                flag_count(bins.map(|b| (size(b), size(tape & b), size(selection & b)))).unwrap();
            for t in 0..=7 {
                let yes = worlds(|w| size(w & selection) >= t);
                let cost = depth(possible, yes, &sites);
                assert_eq!(q.at_least(t), (cost == 0).then_some(possible & yes != 0));
                if cost != 0 {
                    assert_eq!(q.probes, cost);
                }
            }
        }
    }
}

#[cfg(feature = "experimental")]
#[test]
fn impossible_totals_and_overflow_are_not_empty_selections() {
    use morph::experimental::evidence::flag_count;

    assert_eq!(flag_count([]).unwrap().at_least(1), Some(false));
    assert_eq!(flag_count([(2, 3, 1)]), None);
    assert_eq!(flag_count([(2, 1, 3)]), None);
    let n = usize::MAX;
    assert_eq!(flag_count([(n, n, n)]).unwrap().at_least(n), Some(true));
    assert_eq!(flag_count([(n, n, n), (1, 1, 1)]), None);
    assert_eq!(flag_count([(n, 1, n / 2); 3]), None);
}
