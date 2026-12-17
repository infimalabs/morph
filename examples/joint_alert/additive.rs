//! What can a caller prove from binary replies, given only additivity?
use super::{Log, RECORDED_TRAIN, Table, Tape, Tree, bit, infer, parse_recorded, states, tape};

fn holes(log: &Log) -> impl Iterator<Item = usize> {
    (0..256).filter(move |&i| log[i / 16][i % 16].is_none())
}

fn close(mut log: Log) -> Log {
    let cells = log.as_flattened_mut();
    loop {
        let mut changed = false;
        for i in 0..256 {
            if cells[i].is_some() {
                continue;
            }
            for j in 0..256 {
                let Some(y) = cells[j] else { continue };
                // Move both bits of each chosen class. Complementary masks
                // just exchange the two corners of the same diagonal.
                if (1..8).any(|mask| {
                    let d = (i ^ j) & (mask * 0x11);
                    cells[i ^ d] == Some(!y) && cells[j ^ d] == Some(!y)
                }) {
                    cells[i] = Some(!y);
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            return log;
        }
    }
}

fn ask(mut log: Log, teacher: &Table, calls: &[usize]) -> Log {
    for &i in calls {
        log[i / 16][i % 16] = Some(teacher[i / 16][i % 16]);
    }
    let log = close(log);
    for i in 0..256 {
        if let Some(y) = log[i / 16][i % 16] {
            assert_eq!(y, teacher[i / 16][i % 16]);
        }
    }
    log
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn two_swaps_pass_every_representative_call() {
    let mut rows = parse_recorded();
    let original = tape(&rows);
    rows.swap(2726, 1210);
    rows.swap(226, 949);
    let rival = tape(&rows);
    assert_eq!(original.words, rival.words);
    assert_eq!(original.log, rival.log);
    assert_eq!((original.cf_margin, rival.cf_margin), (-8, 2));
    let (group, _) = infer(&original.log).unwrap();
    for a in 0..16 {
        for b in 0..16 {
            let expected = original.teacher[group[a]][group[b]];
            assert_eq!(rival.teacher[group[a]][group[b]], expected);
            assert_eq!(rival.teacher[a][b] != expected, (a, b) == (12, 15));
        }
    }
    assert_eq!(states(&rival.teacher), 9);
    assert_eq!(original.teacher[12], original.teacher[0]);
    assert_eq!(rival.teacher[12], rival.teacher[3]);
    let first = original.words.windows(2).position(|w| w == [12, 15]);
    assert_eq!(first.unwrap() + 1, 5660);

    // Save before learning which fit will answer next. The staged reader
    // reaches 4 and c together, then needs one more purchase to split them.
    let ready = |word: usize| {
        let mut reads = 0usize;
        let mut high = 0;
        let saved = super::staged(|i| {
            reads += 1;
            let value = word & (1 << i);
            high |= value;
            value != 0
        });
        let more = high == 4;
        let next = if more && word & 8 != 0 { 12 } else { saved };
        (next, reads, more)
    };
    assert_eq!(states(&original.teacher), 9);
    assert_ne!(original.teacher[12][15], original.teacher[3][15]);
    assert_ne!(rival.teacher[12][15], rival.teacher[0][15]);
    let pair = |a: usize| (&original.teacher[a], &rival.teacher[a]);
    let saved: [usize; 16] = std::array::from_fn(|a| ready(a).0);
    for a in 0..16 {
        for b in 0..16 {
            assert_eq!(saved[a] == saved[b], pair(a) == pair(b));
            for table in [&original.teacher, &rival.teacher] {
                assert_eq!(table[saved[a]][saved[b]], table[a][b]);
            }
        }
    }
    assert_eq!((0..16).filter(|&a| saved[a] == a).count(), 10);

    let mut extra = [0; 16];
    let mut base = 0;
    for &word in &original.words[RECORDED_TRAIN - 1..original.words.len() - 1] {
        let (_, reads, more) = ready(word);
        base += reads;
        extra[word] += bit(more);
    }
    assert_eq!((extra[4], extra[12]), (604, 46));
    assert_eq!((base, base + extra.iter().sum::<usize>()), (22_355, 23_005));
}

// A competing set of signed votes per row, in class order, 00/01/10/11
// within each class. These are witnesses, not parameters of the reader.
const SINGLE: [usize; 14] = [
    0x3b, 0x6e, 0x9f, 0xaf, 0xb3, 0xbb, 0xcc, 0xcd, 0xcf, 0xdc, 0xde, 0xee, 0xfb, 0xfe,
];
const RIVALS: [[i32; 16]; 15] = [
    [
        -110, -68, -107, 51, -154, -78, -87, 85, -155, -40, -159, 120, -256, 20, 4, -2,
    ],
    [
        -138, -60, -65, 29, -124, -68, -69, 27, -229, -40, -81, 116, -228, -6, 4, -4,
    ],
    [
        -140, -74, -77, 57, -142, -42, -77, 27, -239, -14, -97, 116, -230, -2, -2, 0,
    ],
    [
        -136, -36, -83, 21, -132, -80, -81, 59, -239, -22, -87, 114, -230, -2, -2, 0,
    ],
    [
        -106, -68, -109, 49, -138, -80, -101, 85, -157, -42, -159, 124, -258, 2, 24, -2,
    ],
    [
        -112, -66, -107, 51, -160, -70, -97, 93, -151, -36, -153, 106, -252, 6, 4, 8,
    ],
    [
        -90, -92, -95, 43, -84, -86, -89, 25, -237, -58, -107, 168, -236, -4, -2, 8,
    ],
    [
        -146, -54, -75, 41, -88, -92, -91, 37, -241, -42, -97, 146, -224, -4, -4, -2,
    ],
    [
        -132, -56, -73, 27, -132, -68, -73, 39, -231, -42, -87, 126, -230, -2, -2, 0,
    ],
    [
        -148, -70, -57, 41, -90, -92, -91, 39, -237, -52, -93, 148, -228, -4, -2, 0,
    ],
    [
        -132, -66, -65, 29, -132, -64, -69, 31, -235, -44, -85, 130, -228, -4, -2, 0,
    ],
    [
        -142, -58, -67, 33, -128, -70, -65, 29, -229, -38, -83, 116, -234, -2, 6, -4,
    ],
    [
        -134, -60, -75, 35, -134, -68, -77, 45, -237, -40, -79, 122, -230, -2, -2, 0,
    ],
    [
        -100, -60, -103, 29, -122, -64, -57, 9, -219, -32, -81, 98, -228, -2, 0, -4,
    ],
    [
        -104, -104, -105, 79, -4, -136, -115, 21, -95, -98, -127, 86, -256, 22, 0, 0,
    ],
];

fn check_partition(partition: &Log, g: &[usize; 16]) {
    for a in 0..16 {
        for b in 0..a {
            if g[a] == g[b] {
                assert!(partition[a].iter().all(Option::is_some));
                assert_eq!(partition[a], partition[b]);
            } else {
                assert!(
                    (0..16).any(|j| partition[a][j].is_some_and(|v| partition[b][j] == Some(!v)))
                );
            }
        }
    }
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_count_the_partition_and_the_answers_cost_different_amounts() {
    let t = tape(&parse_recorded());
    let base = ask(t.log, &t.teacher, &[]);
    assert_eq!(holes(&base).count(), 26);
    assert_eq!(&t.words[2962..=2963], &[8, 4]);
    assert_eq!(t.log[8][4], None);
    assert_eq!(base[8][4], Some(false));
    let count = ask(base, &t.teacher, &[0x3b, 0x6e, 0xcc, 0xcd]);
    let gaps: Vec<_> = holes(&count).collect();
    assert_eq!(gaps.len(), 10);
    for choice in 0..1024 {
        let mut filling = t.teacher;
        for (bit, &i) in gaps.iter().enumerate() {
            filling[i / 16][i % 16] = choice & (1 << bit) != 0;
        }
        assert_eq!(states(&filling), 9);
    }
    let partition = ask(count, &t.teacher, &[0x9f, 0xaf, 0xcf]);
    let (g, _) = infer(&t.log).unwrap();
    check_partition(&partition, &g);
    assert_eq!(partition[13][12], None); // dc can still defeat substitution.
    assert_eq!(holes(&ask(base, &t.teacher, &SINGLE)).count(), 0);

    // A single differing cell forces that specific call. The last rival
    // requires one more call outside each mandatory set below.
    for (index, votes) in RIVALS.iter().enumerate() {
        let rival: Table = std::array::from_fn(|a| {
            std::array::from_fn(|b| {
                (0..4)
                    .map(|i| votes[4 * i + 2 * (a >> i & 1) + (b >> i & 1)])
                    .sum::<i32>()
                    > 0
            })
        });
        let changed: Vec<_> = (0..256)
            .filter(|&i| rival[i / 16][i % 16] != t.teacher[i / 16][i % 16])
            .collect();
        assert!(changed.iter().all(|&i| t.log[i / 16][i % 16].is_none()));
        if index < SINGLE.len() {
            assert_eq!(changed, [SINGLE[index]]);
        } else {
            assert_eq!(changed, [0x19, 0x3b, 0xb3, 0xbb]);
        }
        let id = changed[0];
        if matches!(id, 0x19 | 0x6e | 0xcc | 0xcd) {
            assert_ne!(states(&rival), 9);
        }
        let exact = (0..16).all(|a| (0..a).all(|b| (g[a] == g[b]) == (rival[a] == rival[b])));
        let safe = (0..16).all(|a| (0..16).all(|b| rival[a][b] == rival[g[a]][g[b]]));
        match id {
            0x6e => assert!(!exact && safe),
            0xdc => assert!(exact && !safe),
            0x19 | 0x9f | 0xaf | 0xcc | 0xcd | 0xcf => assert!(!exact && !safe),
            _ => assert!(exact && safe),
        }
    }
}

// A missing answer names its raw address. Even identical partial rows
// with holes cannot share a state: their future requests would differ.
fn key(log: &Log, a: usize, b: usize) -> usize {
    log[a][b].map_or(2 + 16 * a + b, bit)
}

fn plan(log: &Log, freq: &[usize; 16], prev: Option<usize>) -> (Tree, usize) {
    let tags = std::array::from_fn(|w| {
        let reply = prev.map(|a| key(log, a, w));
        let next = (0..w)
            .find(|&a| (0..16).all(|b| key(log, a, b) == key(log, w, b)))
            .unwrap_or(w);
        (reply, next)
    });
    let mut tree = Tree::default();
    let cost = tree.price(&tags, freq, 0, 0);
    (tree, cost)
}

fn serve(t: &Tape, advance: &[usize]) -> (usize, usize) {
    let mut log = ask(t.log, &t.teacher, advance);
    let (mut reads, mut calls) = (0, advance.len());
    let mut prev = None;
    let mut cache = [const { None }; 17];
    for j in RECORDED_TRAIN - 1..t.words.len() - 1 {
        let tree = cache[prev.unwrap_or(16)].get_or_insert_with(|| plan(&log, &t.freq, prev).0);
        let saved = tree.identify(|i| {
            reads += 1;
            t.words[j] & (1 << i) != 0
        });
        // The grader sees the hidden bits, the caller gets only the leaf.
        assert_eq!(t.teacher[saved], t.teacher[t.words[j]]);
        if let Some(a) = prev {
            if log[a][saved].is_none() {
                assert_eq!((a, saved), (t.words[j - 1], t.words[j]));
                log = ask(log, &t.teacher, &[16 * a + saved]);
                calls += 1;
                cache = [const { None }; 17];
            }
            assert_eq!(log[a][saved], Some(t.teacher[t.words[j - 1]][t.words[j]]));
        }
        prev = Some(saved);
    }
    (reads, calls)
}

fn branches(log: Log, i: usize) -> [Log; 2] {
    [false, true].map(|answer| {
        let mut branch = log;
        branch[i / 16][i % 16] = Some(answer);
        close(branch)
    })
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn asking_about_an_absent_pair_shortens_later_reads() {
    let t = tape(&parse_recorded());
    let base = close(t.log);
    let first = holes(&base)
        .min_by_key(|&i| {
            let [a, b] = branches(base, i).map(|k| holes(&k).count());
            (a.max(b), a.min(b))
        })
        .unwrap();
    let log = ask(base, &t.teacher, &[first]);
    let dark = |w: usize| !log[w].contains(&Some(true));
    let pool: Vec<_> = holes(&log)
        .filter(|&i| dark(i / 16) || dark(i % 16))
        .collect();
    // Optimistic price: best reply, independent calibration marginals.
    let cost = |branch: Log| {
        (0..16)
            .map(|a| {
                let previous = t.freq[a] - bit(a == t.words[RECORDED_TRAIN - 1]);
                previous * plan(&branch, &t.freq, Some(a)).1
            })
            .sum::<usize>()
    };
    let best = *pool
        .iter()
        .min_by_key(|&&i| branches(log, i).map(cost).into_iter().min().unwrap())
        .unwrap();
    assert_eq!((first, best), (0xb3, 0xaf));
    assert_eq!(pool, [0x9f, 0xaf, 0xcc, 0xcd, 0xcf, 0xdc]);
    let one = ask(log, &t.teacher, &[best]);
    assert_ne!(log[10], log[0]);
    assert_eq!(one[10], [Some(false); 16]);
    let safe = ask(log, &t.teacher, &pool);
    let (g, _) = infer(&t.log).unwrap();
    for a in 0..16 {
        for b in 0..16 {
            assert_eq!(key(&safe, a, b), key(&safe, g[a], g[b]));
        }
    }
    assert_eq!(safe[6][14], None); // 6e can still merge two groups.
    check_partition(&ask(safe, &t.teacher, &[0x6e]), &g);
    let later = |i| {
        t.words[RECORDED_TRAIN - 1..t.words.len() - 1]
            .windows(2)
            .any(|w| 16 * w[0] + w[1] == i)
    };
    assert_eq!(SINGLE.iter().filter(|&&i| later(i)).count(), 9);
    assert!(![0xaf, 0xcc, 0xcd].into_iter().any(later));
    assert_eq!(serve(&t, &[]), (25_644, 9));
    assert_eq!(serve(&t, &[best]), (23_320, 10));
    for i in [0xcc, 0xcd] {
        assert_eq!(serve(&t, &[i]), (25_644, 10));
    }
    assert_eq!(serve(&t, &[0xcc, 0xcd]), (24_947, 11));
    let few = serve(&t, &[first]);
    let middle = serve(&t, &[first, best]);
    let mut advance = pool;
    advance.push(first);
    let all = serve(&t, &advance);
    assert_eq!(
        [few, middle, all],
        [(25_644, 9), (23_127, 10), (22_355, 12)]
    );
    // Pay for 6e before service instead of at its first miss. Five of
    // the eight calls are also mandatory on the tape, leaving four more.
    advance.push(0x6e);
    assert_eq!(advance.iter().filter(|&&i| later(i)).count(), 5);
    assert_eq!(serve(&t, &advance), all);
    for (fee, cheaper, dearer) in [(386, all, middle), (2517, middle, few)] {
        let bill = |(r, c): (usize, usize), price: usize| r + c * price;
        assert!(bill(cheaper, fee - 1) < bill(dearer, fee - 1));
        assert_eq!(bill(cheaper, fee), bill(dearer, fee));
        assert!(bill(cheaper, fee + 1) > bill(dearer, fee + 1));
    }
}
