//! Which purchases can wait for the next alert? Copy a fixed vote exactly.
use super::{RECORDED_TRAIN, Table, bit, parse_recorded, tape};
use crate::acquisition::prefix;
use std::collections::HashMap;

fn open(a: usize, b: usize) -> bool {
    b & 4 != 0 && (a & b & 7).count_ones() >= 2
}

// A set of possible words is a u16. A purchase intersects it with a bit or
// its complement. Give the reader every such split, even of yesterday's row.
const HIGH: [u16; 4] = [0xaaaa, 0xcccc, 0xf0f0, 0xff00];
const ALL: u16 = u16::MAX;

fn depth(rows: &[u16; 16], old: u16, new: u16, memo: &mut HashMap<(u16, u16), usize>) -> usize {
    if let Some(&d) = memo.get(&(old, new)) {
        return d;
    }
    let mut high = 0;
    let mut low = 0;
    for (a, &row) in rows.iter().enumerate() {
        if old >> a & 1 != 0 {
            high |= row;
            low |= !row;
        }
    }
    if high & new == 0 || low & new == 0 {
        return 0;
    }
    let mut best = 8;
    for mask in HIGH {
        for (a, b, c, d) in [
            (old & mask, new, old & !mask, new),
            (old, new & mask, old, new & !mask),
        ] {
            if a == 0 || b == 0 || c == 0 || d == 0 {
                continue;
            }
            let first = depth(rows, a, b, memo);
            if first + 1 < best {
                best = best.min(1 + first.max(depth(rows, c, d, memo)));
            }
        }
    }
    memo.insert((old, new), best);
    best
}

// Count all-high continuations with sign (-1)^(number of high bits).
fn signed(mask: u16, paths: &[i32; 16]) -> i32 {
    paths
        .iter()
        .enumerate()
        .filter(|&(w, _)| mask >> w & 1 != 0)
        .map(|(w, &n)| if w.count_ones() % 2 == 0 { n } else { -n })
        .sum()
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn one_more_minute_is_not_one_more_read() {
    let rows = tape(&parse_recorded()).teacher.map(|row| {
        row.iter()
            .rev()
            .fold(0u16, |bits, &v| bits * 2 + u16::from(v))
    });
    let mut paths = [1; 16];
    let extensions: [_; 4] = std::array::from_fn(|_| {
        paths = rows.map(|row| signed(row, &paths));
        paths
    });
    assert_eq!(extensions.map(|p| signed(0x22, &p).abs()), [0, 0, 0, 1]);

    let mut memo = HashMap::new();
    let mut unresolved = [0; 5];
    let mut choices = [0u128; 256];
    let mut classes = vec![0]; // all partial words whose next answer is always low
    for known in 0usize..16 {
        for value in 0..16 {
            if value & known != value {
                continue;
            }
            let face = (0..16)
                .filter(|w| w & known == value)
                .fold(0u16, |set, w| set | (1 << w));
            if rows
                .iter()
                .enumerate()
                .any(|(w, &row)| w & known == value && row != rows[value])
            {
                let k = extensions
                    .iter()
                    .position(|p| signed(face, p) != 0)
                    .unwrap();
                for n in &mut unresolved[..=k] {
                    *n += 1;
                }
            }
            // Today's answer must already be fixed; even just tomorrow's
            // answer must be possible from this face in five purchases.
            if depth(&rows, face, ALL, &mut memo) > 5 {
                continue;
            }
            let group = if face & 0xe8e8 == 0 {
                0
            } else {
                classes.push(face);
                classes.len() - 1
            };
            for (ab, possible) in choices.iter_mut().enumerate() {
                let high = rows[ab >> 4] & face;
                if face >> (ab & 15) & 1 != 0 && (high == 0 || high == face) {
                    *possible |= 1 << group;
                }
            }
        }
    }
    assert_eq!(unresolved, [52, 30, 9, 6, 0]);

    // The eight lists are disjoint. A tight reader gets one choice from
    // each, so any other pair can force or rule out particular choices.
    let mut covers = vec![0u128];
    let mut union = 0;
    for ab in [0xf4, 0xb3, 0xb5, 0xb6, 0xb7, 0x5d, 0x6e, 0x3f] {
        let mut list = choices[ab];
        assert_eq!(list & union, 0);
        union |= list;
        let mut next = Vec::new();
        while list != 0 {
            let pick = list & list.wrapping_neg();
            next.extend(covers.iter().map(|&mask| mask | pick));
            list ^= pick;
        }
        covers = next;
    }
    covers.retain(|mask| choices.iter().all(|list| mask & list != 0));
    assert_eq!(covers.len(), 1);
    let mut kept: Vec<_> = classes
        .into_iter()
        .enumerate()
        .filter_map(|(i, face)| (covers[0] >> i & 1 != 0).then_some(face))
        .collect();
    kept.sort_unstable();
    assert_eq!(kept, [0, 32, 64, 128, 0x808, 8192, 16384, 32768]);

    // Even with repeats no two groups can serve these nine old words.
    let core = 0x78f8;
    let mut left = core;
    loop {
        assert!(
            depth(&rows, left, ALL, &mut memo) > 5 || depth(&rows, core ^ left, ALL, &mut memo) > 5
        );
        if left == 0 {
            break;
        }
        left = (left - 1) & core;
    }
}

#[derive(Clone, Copy)]
enum Reader {
    Once(u8), // which triples may defer presence when today's answer is settled
    Repeat,
}

impl Reader {
    fn step(self, state: usize, mut read: impl FnMut(usize, usize) -> bool) -> (bool, usize) {
        let w = prefix(|i| read(0, i));
        if w == 0 {
            return (false, 0);
        }
        match self {
            Self::Once(defer) => {
                let gate = open(state, w);
                if defer >> w & 1 != 0 && (!gate || state & 8 != 0) {
                    return (gate, w | 16);
                }
                let b = w | bit(read(0, 3)) << 3;
                let high = gate && ((state | b) & 8 != 0 || state & 16 != 0 && read(1, 3));
                (high, b)
            }
            Self::Repeat => {
                let b = if w == 3 || w == 7 && state == 0 {
                    w
                } else {
                    w | bit(read(0, 3)) << 3
                };
                let high = match (state, b) {
                    (0, _) | (_, 3) => false,
                    (_, 15) => true,
                    (1, 5 | 13) => !read(1, 1),
                    (1, 6 | 14) => !read(1, 0),
                    (2, 13) => read(1, 0),
                    (2, 14) => read(1, 1),
                    _ => read(1, 3),
                };
                (high, if matches!(b, 3 | 13 | 14) { 1 } else { 2 })
            }
        }
    }
}

// Only the meter and the independent grader get the full previous word.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Meter {
    state: usize,
    old: usize,
    paid: usize,
}

impl Meter {
    fn advance(&mut self, reader: Reader, b: usize, teacher: &Table) -> [usize; 4] {
        let mut paid = [0, self.paid];
        let mut reads = 0;
        let mut repeats = 0;
        let (high, next) = reader.step(self.state, |age, i| {
            reads += 1;
            repeats += paid[age] >> i & 1;
            paid[age] |= 1 << i;
            [b, self.old][age] >> i & 1 != 0
        });
        assert_eq!(high, teacher[self.old][b]);
        assert!(reads <= 5);
        if matches!(reader, Reader::Once(_)) {
            assert_eq!(repeats, 0);
            assert!(reads <= 4 + (self.state >> 4));
            assert!(next < 16 || reads == 3);
        }
        self.state = next;
        self.old = b;
        self.paid = paid[0];
        [reads, bit(reads == 5), repeats, next >> 4]
    }
}

fn bill(reader: Reader, teacher: &Table, words: &[usize]) -> [usize; 4] {
    let mut meter = Meter::default();
    let mut cost = [0; 4];
    for &b in words {
        for (sum, n) in cost.iter_mut().zip(meter.advance(reader, b, teacher)) {
            *sum += n;
        }
    }
    cost
}

// Hold the first three questions fixed. Mark either high endpoint of
// each open edge, or both endpoints if neither has presence.
fn presence_floor(words: &[usize]) -> usize {
    let mut cost = [0, 1];
    for ab in words.windows(2) {
        let (a, b) = (ab[0], ab[1]);
        cost = [0, 1].map(|j| {
            (0..2)
                .filter(|&i| !open(a, b) || i + j == 2 || (i * a) & 8 != 0 || (j * b) & 8 != 0)
                .map(|i| cost[i] + j)
                .min()
                .unwrap_or(usize::MAX / 2)
        });
    }
    cost[0].min(cost[1])
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn a_spare_read_and_a_repeat_have_different_bills() {
    let t = tape(&parse_recorded());
    let later = &t.words[RECORDED_TRAIN - 1..t.words.len() - 1];
    for (a, row) in t.teacher.iter().enumerate() {
        for (b, &high) in row.iter().enumerate() {
            assert_eq!(high, open(a, b) && (a | b) & 8 != 0);
        }
    }
    assert_eq!(bill(Reader::Repeat, &t.teacher, &[7; 3]), [13, 2, 1, 0]);
    let prefix_reads: usize = later.iter().map(|w| 2 + bit(w & 5 != 0)).sum();
    assert_eq!(prefix_reads, 18_832);
    let all = 0xe8;
    for (reader, size, expected) in [
        (Reader::Once(0), 9, [22_355, 0, 0]),
        (Reader::Once(8), 8, [21_982, 51, 0]),
        (Reader::Once(0x68), 10, [21_317, 336, 0]),
        (Reader::Once(all), 11, [20_973, 606, 0]),
        (Reader::Repeat, 3, [23_161, 1815, 1516]),
    ] {
        let mut reached = vec![Meter::default()];
        let mut states = 0u32;
        let mut i = 0;
        while i < reached.len() {
            states |= 1 << reached[i].state;
            for b in 0..16 {
                let mut next = reached[i];
                next.advance(reader, b, &t.teacher);
                if !reached.contains(&next) {
                    reached.push(next);
                }
            }
            i += 1;
        }
        let totals = bill(reader, &t.teacher, later);
        assert_eq!(states.count_ones(), size);
        assert_eq!(totals[..3], expected);
        if size == 8 {
            assert_eq!(totals[3], 424);
        }
        println!("{size} states: [reads, fifths, repeats, deferred] {totals:?}");
    }
    let cheapest = |words: &[usize]| {
        (0..=all)
            .filter(|mask| mask & !all == 0)
            .min_by_key(|&mask| {
                let [reads, fifths, ..] = bill(Reader::Once(mask), &t.teacher, words);
                reads + 2 * fifths
            })
            .unwrap()
    };
    assert_eq!(cheapest(&t.words[..RECORDED_TRAIN]), 8);
    assert_eq!(cheapest(later), 0x68);
    assert_eq!(presence_floor(later), 2115);
    assert_eq!(presence_floor(&[0, 15, 7]), 1);
    assert_eq!(bill(Reader::Once(all), &t.teacher, &[0, 15, 7])[0], 10);
}
