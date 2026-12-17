//! A cycle of three directed leads proposes a self-delay, not a period.
use super::{records, squared_pairs};

type Wire = Vec<Option<i64>>;

#[derive(Debug, PartialEq)]
struct Cycle {
    order: [usize; 3],
    leads: [usize; 3],
    loss: i128,
    tied: bool,
}

impl Cycle {
    fn delay(&self) -> Option<usize> {
        let sum = self.leads.iter().sum::<usize>();
        (!self.tied && sum > 0).then_some(sum)
    }
}

fn freeze(wires: &[Wire; 3], split: usize) -> Option<Cycle> {
    let cap = split / 2;
    let prefix = wires.each_ref().map(|w| &w[..split]);
    if cap == 0 || prefix.iter().any(|w| w.contains(&None)) {
        return None;
    }
    // Equal support lets the three edge sums be compared without rounding.
    // Starting at port zero discards rotations of the same cycle only.
    let fit = |order: [usize; 3]| {
        let mut loss = 0;
        let mut tied = false;
        let leads = std::array::from_fn(|i| {
            let ahead = &prefix[order[i]][..split - cap];
            let behind = prefix[order[(i + 1) % 3]];
            let mut best = i128::MAX;
            let mut lead = 0;
            let mut alias = false;
            for d in 0..=cap {
                let (sum, _) = squared_pairs(&behind[d..], ahead);
                if sum < best {
                    (best, lead, alias) = (sum, d, false);
                } else if sum == best {
                    alias = true;
                }
            }
            loss += best;
            tied |= alias;
            lead
        });
        Cycle {
            order,
            leads,
            loss,
            tied,
        }
    };
    let mut a = fit([0, 1, 2]);
    let b = fit([0, 2, 1]);
    if a.loss == b.loss {
        a.tied = true;
    }
    Some(if a.loss <= b.loss { a } else { b })
}

#[derive(Default)]
struct Comparison {
    first_row: Option<usize>,
    paired: usize,
    scores: [(u64, usize); 5],
}

// Compare on the same receipts only. A large composed delay can leave the
// first held-out rows without history; a missing receipt never closes a gap.
fn held(wire: &[Option<i64>], start: usize, delays: [usize; 3]) -> Comparison {
    let mut result = Comparison::default();
    for t in start..wire.len() {
        let past = &wire[..t];
        let lag = |d| t.checked_sub(d).and_then(|i| past[i]);
        let [Some(short), Some(linked), Some(direct)] = delays.map(lag) else {
            continue;
        };
        let (Some(actual), Some(last), Some(before)) = (wire[t], lag(1), lag(2)) else {
            continue;
        };
        let offers = [last, short, linked, direct, 2 * last - before];
        result.first_row.get_or_insert(t + 1);
        result.paired += 1;
        for ((error, hits), offer) in result.scores.iter_mut().zip(offers) {
            let gap = actual.abs_diff(offer);
            *error += gap;
            *hits += usize::from(gap == 0);
        }
    }
    result
}

#[test]
fn direction_reverses_but_not_every_row_permutation_preserves_the_cycle() {
    let mut wires = [0, 6, 13].map(|phase| {
        (0_i64..40)
            .map(|t| Some((t - phase).rem_euclid(19)))
            .collect::<Wire>()
    });
    let forward = freeze(&wires, 20).unwrap();
    assert_eq!(forward.order, [0, 1, 2]);
    assert_eq!(forward.leads, [6, 7, 6]);
    assert_eq!(forward.delay(), Some(19));
    let comparison = held(&wires[0], 20, [19; 3]);
    assert_eq!(comparison.paired, 20);
    assert_eq!(comparison.scores[1..4], [(0, 20); 3]);
    for wire in &mut wires {
        wire.reverse();
    }
    let reverse = freeze(&wires, 20).unwrap();
    assert_eq!(reverse.order, [0, 2, 1]);
    assert_eq!(reverse.delay(), Some(19));
    for wire in &mut wires {
        wire[20..].fill(None);
    }
    assert_eq!(freeze(&wires, 20), Some(reverse));
    for t in 0..20 {
        // Same three values and sum at each tick; forget the wiring.
        let mut row = wires.each_ref().map(|w| w[t]);
        row.sort_unstable();
        for (w, x) in wires.iter_mut().zip(row) {
            w[t] = x;
        }
    }
    assert!(freeze(&wires, 20).unwrap().loss > 0);
    wires[2][4] = None;
    assert_eq!(freeze(&wires, 20), None);
}

#[test]
fn aliases_and_missing_support_are_not_periods() {
    let mut wires = [0, 1, 3].map(|p| (0_i64..40).map(|t| Some((t + p) % 5)).collect::<Wire>());
    let fit = freeze(&wires, 20).unwrap();
    assert_eq!(fit.loss, 0);
    assert!(fit.tied);
    assert_eq!(fit.delay(), None);
    wires[0][0] = None;
    assert_eq!(held(&wires[0], 20, [25, 1, 1]).paired, 14);
}

#[test]
fn a_delay_can_be_known_before_its_first_source_is_available() {
    let mut wires = [0, 6, 13].map(|phase| {
        (0_i64..20)
            .map(|t| Some((t - phase).rem_euclid(19)))
            .collect::<Wire>()
    });
    let fit = freeze(&wires, 14).unwrap();
    assert_eq!(fit.leads, [6, 7, 6]);
    let delays = [1, fit.delay().unwrap(), 1];
    let wire = &mut wires[0];
    let result = held(wire, 14, delays);
    assert_eq!((result.first_row, result.paired), (Some(20), 1));
    assert_eq!(result.scores[2], (0, 1));
    assert_eq!(result.scores[4], (19, 0));
    wire[19] = Some(8);
    assert_eq!(held(wire, 14, delays).scores[2], (8, 0));
    for i in [0, 17, 18, 19] {
        let value = wire[i].take();
        assert_eq!(held(wire, 14, delays).first_row, None);
        wire[i] = value;
    }
}

// The cycle offer for a given target is independent of the issue time.
// Reuse its held loss; move only the two samples defining the local slope.
fn compare_horizons(
    wire: &[Option<i64>],
    split: usize,
    delay: usize,
    port: usize,
    held: &Comparison,
) {
    let start = wire.len() / 2;
    let last_lead = start + 1 - split;
    assert_eq!((last_lead, held.paired), (835, wire.len() - start));
    assert!(last_lead <= delay && delay <= start);
    let linked = held.scores[2].0;
    let crossing = [3, 4, 3][port];
    for h in 1..=last_lead {
        // At the first target, row 2501, even the earliest issue has
        // seen row 1666. For each target t the window ends at t - h.
        let sources = &wire[start - h - 1..wire.len() - h];
        assert_eq!(sources.len(), held.paired + 1);
        let loss: u64 = sources
            .windows(2)
            .zip(&wire[start..])
            .map(|(pair, actual)| {
                let (before, now) = (pair[0].unwrap(), pair[1].unwrap());
                actual.unwrap().abs_diff(now + h as i64 * (now - before))
            })
            .sum();
        if h == 1 {
            assert_eq!(loss, held.scores[4].0);
        }
        if h + 1 == crossing || h == crossing || h == last_lead {
            println!("V{} lead {h}: line {loss}, linked {linked}", port + 1);
        }
        let expected = if h < crossing {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        };
        assert_eq!(loss.cmp(&linked), expected, "V{} lead {h}", port + 1);
    }
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_linked_leads() {
    let rows = super::super::rennes::recording();
    let wires = [0, 1, 2].map(|i| rows.iter().map(|row| Some(row[i])).collect());
    let start = rows.len() / 2;
    for split in [start, rows.len() / 3] {
        let fit = freeze(&wires, split).expect("incomplete calibration");
        let linked = fit.delay().expect("no unique positive candidate");
        println!(
            "prefix {split}: {fit:?}, earliest linked row {}",
            split.max(linked) + 1
        );
        if split < start {
            assert_eq!((fit.order, fit.leads), ([0, 1, 2], [665, 670, 666]));
        }
        let cap = split / 2;
        for (i, wire) in wires.iter().enumerate() {
            let found = records(&wire[..split], split - 1);
            let short = found.iter().rfind(|r| r.delay <= cap).unwrap();
            let direct = found.last().unwrap();
            let delays = [short.delay, linked, direct.delay];
            let comparison = held(wire, start, delays);
            let Comparison {
                first_row,
                paired,
                scores,
            } = comparison;
            println!(
                "V{} delays {delays:?}, direct support {}, first {first_row:?}, paired {paired}, \
                 repeat/short/linked/direct/line (error,hits) {scores:?}",
                i + 1,
                direct.pairs
            );
            assert_eq!((first_row, paired), (Some(start + 1), rows.len() - start));
            assert_eq!(scores[0], scores[1]);
            assert!(scores[2].0 < scores[1].0);
            if split == start {
                assert_eq!(scores[2], scores[3]);
            } else {
                assert!(linked > split);
                assert_eq!(direct.delay, 1);
                compare_horizons(wire, split, linked, i, &comparison);
            }
        }
    }
}
