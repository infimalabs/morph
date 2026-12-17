//! Copy the frozen presence rule, not the job labels it tries to predict.
use super::{DAY, RECORDED_TRAIN, bit, staged};
use crate::{Arm, Frame, fit, medians, parse_recorded, predict, quantize};

#[path = "additive.rs"]
mod additive;
#[path = "expiry.rs"]
mod expiry;

type Table = [[bool; 16]; 16];
type Log = [[Option<bool>; 16]; 16];

fn infer(log: &Log) -> Option<([usize; 16], Log)> {
    let mut group = std::array::from_fn(|i| i);
    for a in 0usize..16 {
        for b in 0..a {
            if (a ^ b).count_ones() != 1 {
                continue;
            }
            let separated = (0..16).any(|c| {
                matches!((log[a][c], log[b][c]),
                (Some(x), Some(y)) if x != y)
            });
            if !separated {
                let (from, to) = (group[a], group[b]);
                for g in &mut group {
                    if *g == from {
                        *g = to;
                    }
                }
            }
        }
    }
    // A chain of plausible links can contradict a known answer at either end.
    let mut replies = [[None; 16]; 16];
    for (a, row) in log.iter().enumerate() {
        for (b, &answer) in row.iter().enumerate() {
            if let Some(v) = answer
                && replies[group[a]][group[b]].replace(v) == Some(!v)
            {
                return None;
            }
        }
    }
    Some((group, replies))
}

// Store the cheapest next read for a partial word (known bits, observed highs).
// Stop only when every completion agrees, even ones absent in calibration.
#[derive(Default)]
struct Tree {
    ask: [[Option<usize>; 16]; 16],
}

impl Tree {
    fn price(
        &mut self,
        group: &[impl Eq; 16],
        freq: &[usize; 16],
        known: usize,
        high: usize,
    ) -> usize {
        let words = (0..16).filter(|&w| w & known == high);
        if words.clone().all(|w| group[w] == group[high]) {
            return 0;
        }
        let mass = words.map(|w| freq[w]).sum::<usize>();
        let (cost, channel) = (0..4)
            .filter(|i| known & (1 << i) == 0)
            .map(|i| {
                let mask = known | (1 << i);
                let low = self.price(group, freq, mask, high);
                let raised = self.price(group, freq, mask, high | (1 << i));
                (mass + low + raised, i)
            })
            .min()
            .unwrap();
        self.ask[known][high] = Some(channel);
        cost
    }

    fn identify(&self, mut read: impl FnMut(usize) -> bool) -> usize {
        let (mut known, mut high) = (0, 0);
        while let Some(i) = self.ask[known][high] {
            known |= 1 << i;
            high |= bit(read(i)) << i;
        }
        high
    }
}

struct Tape {
    teacher: Table,
    words: Vec<usize>,
    freq: [usize; 16],
    log: Log,
    cf_margin: i64,
}

fn tape(rows: &[[u64; 4]]) -> Tape {
    let mut cuts = medians(&rows[..RECORDED_TRAIN]);
    cuts[3] = 1;
    let calibration: Vec<_> = rows[..RECORDED_TRAIN]
        .iter()
        .map(|&row| Frame {
            channels: quantize(row, cuts),
            target: row.iter().sum::<u64>() > crate::HIGH_TOTAL,
            score: false,
            block: 0,
        })
        .collect();
    let fitted = fit(&calibration);
    assert!(!fitted.base);
    let cf_margin = [1, 1, 3, 3]
        .into_iter()
        .enumerate()
        .map(|(i, pair)| super::margin(fitted.per_channel[i][pair]))
        .sum();
    let frames: [Frame; 16] = std::array::from_fn(|w| Frame {
        channels: (0..4).map(|i| Some(w & (1 << i) != 0)).collect(),
        target: false,
        score: false,
        block: 0,
    });
    let teacher: [[bool; 16]; 16] = std::array::from_fn(|a| {
        std::array::from_fn(|b| {
            predict(Arm::PerChannel, &fitted, &frames[a], &frames[b], 0).unwrap()
        })
    });
    let words: Vec<_> = rows
        .iter()
        .map(|row| (0..4).fold(0, |w, i| w | (bit(row[i] >= cuts[i]) << i)))
        .collect();
    let mut log = [[None; 16]; 16];
    let mut freq = [0; 16];
    freq[words[0]] += 1;
    for t in 1..RECORDED_TRAIN {
        let (a, b) = (words[t - 1], words[t]);
        freq[b] += 1;
        log[a][b] = Some(teacher[a][b]);
        if t + 1 == DAY {
            assert!(infer(&log).is_none());
        }
    }
    Tape {
        teacher,
        words,
        freq,
        log,
        cf_margin,
    }
}

fn states(table: &Table) -> usize {
    (0..16).filter(|&i| !table[..i].contains(&table[i])).count()
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn a_consistent_log_does_not_certify_the_nine_states() {
    let Tape {
        teacher,
        log,
        freq,
        words,
        ..
    } = tape(&parse_recorded());
    let (group, replies) = infer(&log).unwrap();
    let known = |table: &Log| table.iter().flatten().flatten().count();
    assert_eq!((known(&log), known(&replies)), (198, 70));
    let mut tree = Tree::default();
    let cost = tree.price(&group, &freq, 0, 0);
    let mut calibration_reads = 0;
    for a in 0..16 {
        let saved = group[tree.identify(|i| {
            calibration_reads += freq[a];
            a & (1 << i) != 0
        })];
        assert_eq!(saved, group[a]);
        for b in 0..16 {
            assert_eq!(group[a] == group[b], teacher[a] == teacher[b]);
            assert_eq!(teacher[a][b], teacher[saved][group[b]]);
            if let Some(answer) = replies[saved][group[b]] {
                assert_eq!(answer, teacher[a][b]);
            }
        }
    }
    assert_eq!(cost, calibration_reads);
    assert_eq!(states(&teacher), 9);
    // Class 0 occupies the low bit. Each edit changes one unqueried call.
    for (a, b, answer, count, first) in [(6, 14, false, 8, Some(3946)), (1, 9, true, 10, None)] {
        assert_eq!(log[a][b], None);
        assert_ne!(teacher[a][b], answer);
        let mut rival = teacher;
        rival[a][b] = answer;
        assert_eq!(states(&rival), count);
        assert_eq!(
            (1..words.len()).find(|&t| (words[t - 1], words[t]) == (a, b)),
            first
        );
    }

    // Serve the same calls two ways. The raw reader keeps all four bits;
    // the staged reader can ask only about a representative of each group.
    let mut raw = log;
    let mut grouped = replies;
    let mut silent = None;
    let (mut reads, mut matched, mut unknown) = (0, 0, 0);
    let (mut previous, mut last_word) = (0, 0);
    for (t, &full) in words[RECORDED_TRAIN - 1..words.len() - 1]
        .iter()
        .enumerate()
    {
        let t = t + RECORDED_TRAIN - 1;
        let current = group[tree.identify(|i| {
            reads += 1;
            full & (1 << i) != 0
        })];
        assert_eq!(current, group[staged(|i| full & (1 << i) != 0)]);
        if t >= RECORDED_TRAIN {
            let exact = *raw[last_word][full].get_or_insert_with(|| teacher[last_word][full]);
            let copy =
                *grouped[previous][current].get_or_insert_with(|| teacher[previous][current]);
            assert_eq!(exact, teacher[last_word][full]);
            assert_eq!(copy, exact);
            if replies[previous][current].is_some() {
                matched += 1;
                if log[last_word][full].is_none() && (previous, current) != (last_word, full) {
                    silent.get_or_insert((t, last_word, full));
                }
            } else {
                unknown += 1;
            }
        }
        previous = current;
        last_word = full;
    }
    assert_eq!((reads, matched, unknown), (22_355, 7_180, 19));
    let raw_calls = known(&raw) - known(&log);
    let group_calls = known(&grouped) - known(&replies);
    let raw_reads = 4 * (matched + unknown + 1);
    let remaining = 256 - known(&raw);
    assert!(remaining > 0 && group_calls < 81 - known(&replies));
    println!(
        "first misses: raw {raw_reads} reads + {raw_calls} calls; grouped {reads} reads + {group_calls} calls; complete first {reads} reads + 58 calls. Raw ties complete at {}/{remaining} reads per call.",
        raw_reads - reads
    );

    // The eight-state rival would be caught: its changed cell is queried.
    assert!(replies[6][14].is_none() && grouped[6][14].is_some());
    assert_eq!((group[6], group[14]), (6, 14));

    // A different rival can pass every representative query. Only the raw
    // reader requests this missing cell; the inferred group already has a reply.
    let (t, a, b) = silent.unwrap();
    let mut rival = teacher;
    rival[a][b] = !rival[a][b];
    for i in 0..16 {
        for j in 0..16 {
            if log[i][j].is_some() || (group[i] == i && group[j] == j) {
                assert_eq!(teacher[i][j], rival[i][j]);
            }
        }
    }
    assert_eq!(replies[group[a]][group[b]], Some(!rival[a][b]));
    let bits = |w: usize| std::array::from_fn::<_, 4, _>(|i| (w >> i) & 1);
    println!(
        "silent error at minute {t}: flip unlogged pair {:?} -> {:?}",
        bits(a),
        bits(b)
    );
}
