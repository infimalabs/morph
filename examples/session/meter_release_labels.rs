//! A public checkpoint for one late question. Each bit is one distinct secret.

type Records = u8;
const MASKS: usize = Records::MAX as usize + 1;

#[derive(Clone, Copy)]
struct Question<'a> {
    answer: Records,
    probes: &'a [Records],
}

fn sides(records: Records, yes: Records) -> [Records; 2] {
    [records & !yes, records & yes]
}

fn least(records: Records) -> Records {
    records & records.wrapping_neg()
}

// Components of overlapping answer fibers. The caller promises that every
// nonempty fiber in the opening has exactly the required ambiguity floor.
fn components(opening: Records, menu: &[Question<'_>]) -> [Records; Records::BITS as usize] {
    let mut remaining = opening;
    let mut parts = [0; Records::BITS as usize];
    for part in &mut parts {
        if remaining == 0 {
            break;
        }
        let mut block = least(remaining);
        loop {
            let before = block;
            for q in menu {
                for fiber in sides(remaining, q.answer) {
                    if fiber & block != 0 {
                        block |= fiber;
                    }
                }
            }
            if block == before {
                break;
            }
        }
        *part = block;
        remaining &= !block;
    }
    parts
}

fn closed(block: Records, fibers: &[Records]) -> bool {
    fibers.iter().all(|&f| block & f == 0 || block & f == f)
}

fn can_answer(block: Records, q: Question<'_>, reads: usize) -> bool {
    let fibers = sides(block, q.answer);
    if fibers.contains(&0) {
        return true;
    }
    // A probe with one possible reply can be skipped. A probe with two must
    // retain each answer fiber intact, so both replies already fix the answer.
    reads != 0
        && q.probes.iter().any(|&probe| {
            sides(block, probe)
                .iter()
                .all(|&side| side != 0 && closed(side, &fibers))
        })
}

fn winning_blocks(opening: Records, menu: &[Question<'_>], reads: usize) -> [bool; MASKS] {
    let parts = components(opening, menu);
    std::array::from_fn(|b| {
        let b = b as Records;
        b != 0
            && b & !opening == 0
            && closed(b, &parts)
            && menu.iter().all(|&q| can_answer(b, q, reads))
    })
}

fn minimum_labels(opening: Records, menu: &[Question<'_>], reads: usize) -> Option<u8> {
    let winning = winning_blocks(opening, menu, reads);
    let mut cost = [None; MASKS];
    cost[0] = Some(0);
    for remaining in 1..=opening {
        let first = least(remaining);
        let mut block = remaining;
        while block != 0 {
            if block & first != 0
                && winning[usize::from(block)]
                && let Some(rest) = cost[usize::from(remaining ^ block)]
            {
                let best = &mut cost[usize::from(remaining)];
                *best = Some(best.map_or(rest + 1, |n: u8| n.min(rest + 1)));
            }
            block = (block - 1) & remaining;
        }
    }
    cost[usize::from(opening)]
}

#[derive(Clone, Copy)]
enum Program {
    Answer(bool),
    Probe(usize, [usize; 2]),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Event {
    Query(usize),
    Reply(bool),
    Answer(bool),
}

const DEPTH: usize = 2;
type Trace = [Event; 2 * DEPTH + 1];

// Enumerate syntactically possible trees, including repeated probes and public
// prefixes the component test forbids. Children index earlier entries.
fn programs(probes: usize, reads: usize) -> Vec<Program> {
    let mut trees = vec![Program::Answer(false), Program::Answer(true)];
    let mut previous = 0;
    for _ in 0..reads {
        let end = trees.len();
        for probe in 0..probes {
            for no in 0..end {
                for yes in 0..end {
                    if no >= previous || yes >= previous {
                        trees.push(Program::Probe(probe, [no, yes]));
                    }
                }
            }
        }
        previous = end;
    }
    trees
}

fn record_indices(block: Records) -> impl Iterator<Item = usize> {
    (0..Records::BITS as usize).filter(move |&i| block & (1 << i) != 0)
}

fn literal_tree(
    block: Records,
    q: Question<'_>,
    floor: usize,
    trees: &[Program],
    root: usize,
) -> bool {
    let mut traces = [([Event::Answer(false); 2 * DEPTH + 1], 0); Records::BITS as usize];
    for record in record_indices(block) {
        let (out, len): &mut (Trace, usize) = &mut traces[record];
        let mut node = root;
        loop {
            match trees[node] {
                Program::Answer(answer) => {
                    if answer != (q.answer & (1 << record) != 0) {
                        return false;
                    }
                    out[*len] = Event::Answer(answer);
                    *len += 1;
                    break;
                }
                Program::Probe(probe, next) => {
                    let reply = q.probes[probe] & (1 << record) != 0;
                    out[*len] = Event::Query(probe);
                    out[*len + 1] = Event::Reply(reply);
                    *len += 2;
                    node = next[usize::from(reply)];
                }
            }
        }
    }
    record_indices(block).all(|i| {
        let (trace, len) = &traces[i];
        (0..=*len).all(|end| {
            record_indices(block)
                .filter(|&j| traces[j].0[..traces[j].1].starts_with(&trace[..end]))
                .count()
                >= floor
        })
    })
}

fn literal_blocks(opening: Records, q: Question<'_>, reads: usize, floor: usize) -> [bool; MASKS] {
    let trees = programs(q.probes.len(), reads);
    std::array::from_fn(|b| {
        let b = b as Records;
        b != 0
            && b & !opening == 0
            && (0..trees.len()).any(|i| literal_tree(b, q, floor, &trees, i))
    })
}

fn partitions(
    remaining: Records,
    blocks: &mut [Records],
    used: usize,
    visit: &mut impl FnMut(&[Records]),
) {
    if remaining == 0 {
        visit(&blocks[..used]);
        return;
    }
    let record = least(remaining);
    for i in 0..=used {
        blocks[i] |= record;
        partitions(remaining ^ record, blocks, used.max(i + 1), visit);
        blocks[i] ^= record;
    }
}

const OPENING: Records = 0b1111;
const X: Records = 0b1100;
const Y: Records = 0b1010;
const XOR: Records = X ^ Y;
const TWO: usize = 2;

fn compare(opening: Records, menu: &[Question<'_>], reads: usize) {
    let literal: Vec<_> = menu
        .iter()
        .map(|&q| literal_blocks(opening, q, reads, TWO))
        .collect();
    let with_native: Vec<_> = menu
        .iter()
        .map(|q| {
            literal_blocks(
                opening,
                Question {
                    answer: q.answer,
                    probes: &[q.answer],
                },
                1,
                TWO,
            )
        })
        .collect();
    let expected = std::array::from_fn(|b| {
        b != 0 && b as Records & !opening == 0 && literal.iter().all(|blocks| blocks[b])
    });
    assert_eq!(winning_blocks(opening, menu, reads), expected);

    let mut forced = [opening; Records::BITS as usize];
    let mut minimum = None;
    partitions(
        opening,
        &mut [0; Records::BITS as usize],
        0,
        &mut |blocks| {
            if blocks
                .iter()
                .all(|&b| with_native.iter().all(|q| q[usize::from(b)]))
            {
                for &block in blocks {
                    for i in record_indices(block) {
                        forced[i] &= block;
                    }
                }
            }
            if blocks.iter().all(|&b| expected[usize::from(b)]) {
                let n = blocks.len() as u8;
                minimum = Some(minimum.map_or(n, |prev: u8| prev.min(n)));
            }
        },
    );
    let parts = components(opening, menu);
    for i in record_indices(opening) {
        assert!(parts.contains(&forced[i]));
    }
    assert_eq!(minimum_labels(opening, menu, reads), minimum);
}

#[test]
fn meter_release_labels_match_literal_balanced_transcripts() {
    let probe_menus: &[&[Records]] = &[&[], &[X], &[X, Y], &[X, Y, XOR]];
    let balanced = || (1..OPENING).filter(|m| m.count_ones() == TWO as u32);
    for a in balanced() {
        for b in balanced() {
            for &probes in probe_menus {
                let menu = [
                    Question { answer: a, probes },
                    Question { answer: b, probes },
                ];
                for reads in 0..=DEPTH {
                    compare(OPENING, &menu, reads);
                }
            }
        }
    }
    compare(
        0b11,
        &[Question {
            answer: 0,
            probes: &[],
        }],
        0,
    );
}

#[test]
fn meter_release_labels_distinguish_observation_rights() {
    let menu = [
        Question {
            answer: X,
            probes: &[X, Y],
        },
        Question {
            answer: XOR,
            probes: &[X, Y],
        },
    ];
    assert_eq!(components(OPENING, &menu)[0], OPENING);
    for reads in 0..=DEPTH {
        assert_eq!(minimum_labels(OPENING, &menu, reads), None);
        assert!(!literal_blocks(OPENING, menu[1], reads, TWO)[usize::from(OPENING)]);
    }
    // XOR computed privately has exactly the same public transcript support
    // as a single native XOR reading: intermediate coordinate values are absent.
    let publicly_visible = [
        menu[0],
        Question {
            answer: XOR,
            probes: &[XOR],
        },
    ];
    assert_eq!(minimum_labels(OPENING, &publicly_visible, 1), Some(1));
    assert!(literal_blocks(OPENING, publicly_visible[1], 1, TWO)[usize::from(OPENING)]);
    for q in menu {
        assert_eq!(minimum_labels(OPENING, &[q], 0), Some(2));
        compare(OPENING, &[q], 0);
    }
    let disconnected = [Question {
        answer: X,
        probes: &[Y],
    }];
    assert_eq!(minimum_labels(OPENING, &disconnected, DEPTH), Some(2));
    compare(OPENING, &disconnected, DEPTH);
    assert_eq!(
        minimum_labels(
            0b11,
            &[Question {
                answer: 0,
                probes: &[]
            }],
            0
        ),
        Some(1)
    );
}

#[test]
fn meter_release_labels_slack_fibers_and_distinct_records() {
    let opening = 0b11_1111;
    let loose = Question {
        answer: 0b11_0000,
        probes: &[0b11_0000],
    };
    let literal = literal_blocks(opening, loose, 1, TWO);
    assert!(literal[0b11_0011] && literal[0b00_1100]);
    // If the larger fiber loses one more record to the other label, the
    // next exact answer on this label isolates its remaining record.
    assert!(!literal[0b11_0001]);

    let published = [0, 0, 2]
        .into_iter()
        .fold(0, |mask, record| mask | (1 << record));
    let separates = Question {
        answer: 1 << 2,
        probes: &[1 << 2],
    };
    assert!(!literal_blocks(published, separates, 1, TWO)[usize::from(published)]);
}
