// One continuously renewed specialist per distinct width. An edge exists
// only for a full, aligned lifetime; stopping cannot seal a partial lifetime.
pub(super) const DYADIC: [usize; 6] = [1, 2, 4, 8, 16, 32];

const MENUS: [(&str, [usize; 6]); 3] = [
    ("dyadic", DYADIC),
    ("Fibonacci", [1, 2, 3, 5, 8, 13]),
    ("Padovan", [1, 2, 3, 4, 5, 7]),
];

pub(super) fn pieces(widths: &[usize], start: usize, stop: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; stop - start + 1];
    d[0] = 0;
    for end in start + 1..=stop {
        d[end - start] = widths
            .iter()
            .copied()
            .filter(|&w| w <= end - start && end.is_multiple_of(w))
            .map(|w| 1 + d[end - start - w])
            .min()
            .unwrap(); // the unit is always legal
    }
    d
}

// Independent oracle: try every set of interior cuts, not the DP recurrence.
fn partitions(widths: &[usize], a: usize, b: usize) -> usize {
    let mut best = b - a;
    for mask in 0..1usize << (b - a - 1) {
        let mut from = a;
        let mut count = 0;
        for to in a + 1..=b {
            if to == b || mask & (1 << (to - a - 1)) != 0 {
                let w = to - from;
                if !from.is_multiple_of(w) || !widths.contains(&w) {
                    break;
                }
                count += 1;
                from = to;
            }
        }
        if from == b {
            best = best.min(count);
        }
    }
    best
}

#[test]
fn aligned_interval_covers_at_unknown_stop() {
    for (name, widths) in MENUS {
        for stop in [7, 11, 13] {
            for a in 0..stop {
                let d = pieces(&widths, a, stop);
                for b in a + 1..=stop {
                    assert_eq!(d[b - a], partitions(&widths, a, b));
                }
            }
        }
        for stop in [31usize, 64, 129] {
            let starts: usize = widths.iter().map(|&w| stop.div_ceil(w)).sum();
            let observed: usize = (0..stop)
                .map(|t| widths.iter().filter(|&&w| t.is_multiple_of(w)).count())
                .sum();
            assert_eq!(observed, starts);
            let mut worst = (0, 0, 0);
            for a in 0..stop {
                for (n, cost) in pieces(&widths, a, stop).into_iter().enumerate().skip(1) {
                    let w = widths[5];
                    assert!(n.div_ceil(w) <= cost && cost <= n.min(n / w + 2 * (w - 1)));
                    if cost > worst.0 {
                        worst = (cost, a, a + n);
                    }
                }
            }
            println!(
                "{name} stop {stop}: {starts} initializations, {} retargets, {} updates; worst {} pieces on [{},{})",
                starts - widths.len(),
                stop * widths.len(),
                worst.0,
                worst.1,
                worst.2
            );
        }
    }
    // Same budget, different target: a named width can buy a single lookup.
    assert_eq!(MENUS.map(|(_, w)| pieces(&w, 0, 3)[3]), [2, 1, 1]);
    let [dyadic, fib, padovan] = MENUS.map(|(_, w)| pieces(&w, 0, 32)[32]);
    assert!(dyadic == 1 && fib > dyadic && padovan > dyadic);
}
