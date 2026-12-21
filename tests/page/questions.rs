use super::forms::{Layout, PRICES, layouts};
use super::*;
use crate::evidence_policy::{self as evidence, Decision, Quote, Route};
use std::fmt::Write as _;
use wire::output::{ClippedText, clip};

// The reader, not the planner, chooses the order and the last indispensable
// words. Optional context continues to the end of the paragraph.
struct Question {
    name: &'static str,
    path: &'static str,
    ranges: [(&'static str, &'static str); 3],
}

const README: &str = "README.md";
const READY: &str = "docs/research/coordination/readiness.md";
const QUESTIONS: [Question; 5] = [
    Question {
        name: "restart",
        path: README,
        ranges: [
            ("Both histories display", "the second `BA`."),
            ("Save `bits()`", "payment went through."),
            ("for (saved, grants)", "assert_eq!([x, y], grants);"),
        ],
    },
    Question {
        name: "price",
        path: "docs/research/recursive/posted-price.md",
        ranges: [
            ("But there is no common price", "declines the single."),
            (
                "Closed endpoints matter",
                "Tie allocation cannot repair that.",
            ),
            ("**Replay:** `cargo test", "posted_price -- --nocapture`."),
        ],
    },
    // Held out from the choice of forms and charges.
    Question {
        name: "calendar",
        path: READY,
        ranges: [
            ("**The missing Tuesday.", "full three-date interval."),
            ("All interval limits agree.", "otherwise they do not."),
            (
                "Run `cargo test --locked --offline --test research_witnesses deadline_windows",
                "deadline_windows`.",
            ),
        ],
    },
    Question {
        name: "hold",
        path: READY,
        ranges: [
            ("**Keep the fixed grid", "30,866 and 27,994."),
            ("On shift-and-return, observed", "not CPU timings."),
            (
                "Run `cargo run --locked --offline --features experimental --example readiness --",
                "--gap-boundaries`.",
            ),
        ],
    },
    Question {
        name: "address",
        path: README,
        ranges: [
            ("The empty record keeps", "on the same boundaries."),
            ("Grow the first record", "now names byte 5."),
            ("let resized = Partition", "Some(5));"),
        ],
    },
];

#[derive(Default, Debug)]
struct Bill {
    scans: usize,
    source_bytes: usize,
    pages: usize,
    wire_bytes: usize,
    missing: usize,
    qualifications: usize,
    reopens: usize,
    recovered_bytes: usize,
    priced_bytes: usize,
    admission_bytes: usize,
    largest_blob: usize,
    peak_page: usize,
    planner_scratch: usize,
    widenings: usize,
}

impl Bill {
    fn measure(&mut self, value: &impl Serialize) -> usize {
        let bytes = encoded_len(value).unwrap();
        self.priced_bytes += bytes;
        bytes
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Part {
    offset: usize,
    need: usize,
    view: ClippedText,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Answer {
    snapshot: String,
    path: String,
    blob: String,
    name: String,
    parts: [Part; 3],
}

fn lookup<'a>(entries: &'a [Entry], snapshot: &str, path: &str) -> Option<&'a Entry<'a>> {
    // Git's tree traversal order isn't a lexical order on full filenames.
    if snapshot != REV {
        return None;
    }
    entries.iter().find(|e| e.path == path)
}

fn read(entry: &Entry, bill: &mut Bill) -> Option<String> {
    let data = git(&["cat-file", "blob", entry.blob])?;
    bill.scans += 1;
    bill.source_bytes += data.len();
    bill.largest_blob = bill.largest_blob.max(data.len());
    if data.len() != entry.bytes {
        return None;
    }
    String::from_utf8(data).ok()
}

fn passage<'a>(text: &'a str, (first, last): (&str, &str)) -> (usize, usize, &'a str) {
    let offset = text.find(first).unwrap();
    let tail = &text[offset..];
    let need = tail.find(last).unwrap() + last.len();
    let end = need + tail[need..].find("\n\n").unwrap_or(tail.len() - need);
    (offset, need, &tail[..end])
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Policy {
    Uniform,
    Prefix,
    Protected,
    Joint,
    Priced,
}

// Independent reference for the earlier objective: count complete fields
// ahead of encoded size. Compare it on the same legal encoded alternatives.
fn earlier_joint(options: impl Iterator<Item = Layout<3>>, room: usize) -> Option<[usize; 3]> {
    options
        .filter(|layout| layout.encoded <= room)
        .min_by_key(|layout| {
            let missing = layout.forms.iter().filter(|&&form| form == 0).count();
            (missing, layout.encoded)
        })
        .map(|layout| layout.forms)
}

fn allocation(
    sizes: [[Option<usize>; 3]; 3],
    framing: usize,
    room: usize,
    source_bytes: usize,
    policy: Policy,
    bill: &mut Bill,
) -> [usize; 3] {
    let options = layouts(sizes, [0, 0, 1], [1; 3], framing);
    let selected = if policy == Policy::Joint {
        earlier_joint(options.clone(), room)
    } else {
        bill.planner_scratch = size_of::<Decision<[usize; 3]>>() + size_of_val(&options);
        let result = evidence::select(
            room,
            &[Quote::Bytes(source_bytes.try_into().unwrap())],
            PRICES,
            options.clone().filter_map(|layout| {
                let route = if layout.encoded <= room {
                    Route::Reply
                } else if layout.visits == 0 && layout.encoded <= INTERACTIVE.maximum().bytes {
                    // Advertise, do not execute, one new bounded page. Price
                    // the extra request before observing held-out answers.
                    const CONTINUATION_PRICE: u64 = 256;
                    Route::Wider {
                        limit: layout.encoded,
                        extra: CONTINUATION_PRICE,
                    }
                } else {
                    return None;
                };
                Some(layout.offer(route))
            }),
        )
        .unwrap();
        result.pick.map(|pick| pick.form.forms)
    };
    // Return the smallest legal row to the host on a zero-row refusal.
    // It still must pass real admission before any references are paid.
    selected.unwrap_or_else(|| options.min_by_key(|layout| layout.encoded).unwrap().forms)
}

fn answer(
    entries: &[Entry],
    q: &Question,
    policy: Policy,
    budget: Budget,
    bill: &mut Bill,
) -> Answer {
    let entry = lookup(entries, REV, q.path).unwrap();
    let text = read(entry, bill).expect("unverified source");
    let ranges = q.ranges.map(|bounds| passage(&text, bounds));
    let limits = budget.limits();
    let mut row = Answer {
        snapshot: REV.into(),
        path: q.path.into(),
        blob: entry.blob.into(),
        name: q.name.into(),
        parts: ranges.map(|(offset, need, field)| Part {
            offset,
            need,
            view: match policy {
                Policy::Uniform => budget.clip(field),
                Policy::Protected => clip(field, need.min(limits.text)),
                _ => clip(field, 0),
            },
        }),
    };
    if matches!(policy, Policy::Uniform | Policy::Protected) {
        return row;
    }
    let base = bill.measure(&row);
    let refs = row.parts.each_ref().map(|p| bill.measure(&p.view));
    let framing = base - refs.iter().sum::<usize>();
    let mut room = limits.bytes.saturating_sub(framing);
    if policy == Policy::Prefix {
        for (i, (_, need, field)) in ranges.into_iter().enumerate() {
            if need > limits.text {
                break;
            }
            let view = clip(field, need);
            let charge = bill.measure(&view);
            if charge + refs[i + 1..].iter().sum::<usize>() > room {
                break;
            }
            row.parts[i].view = view;
            room -= charge;
        }
    } else {
        let sizes = std::array::from_fn(|i| {
            let (_, need, field) = ranges[i];
            [
                Some(refs[i]),
                (need <= limits.text).then(|| bill.measure(&clip(field, need))),
                (field.len() <= limits.text).then(|| bill.measure(&clip(field, field.len()))),
            ]
        });
        let selected = allocation(sizes, framing, limits.bytes, entry.bytes, policy, bill);
        for (i, form) in selected.into_iter().enumerate() {
            let (_, need, field) = ranges[i];
            row.parts[i].view = clip(field, [0, need, field.len()][form]);
        }
    }
    row
}

fn recover(entries: &[Entry], q: &Question, row: &Answer, bill: &mut Bill) -> Option<()> {
    let entry = lookup(entries, &row.snapshot, &row.path)?;
    if entry.blob != row.blob || row.name != q.name || row.path != q.path {
        return None;
    }
    let missing = row.parts.each_ref().map(|p| p.view.text.len() < p.need);
    bill.qualifications += usize::from(missing[1]);
    bill.missing += missing.iter().filter(|&&b| b).count();
    // Even a verified handle isn't an answer. Pay for one whole-blob visit
    // per incomplete answer, not one per field. Never use the scorer's copy.
    let fetched = if missing.contains(&true) {
        bill.reopens += 1;
        let data = read(entry, bill)?;
        bill.recovered_bytes += data.len();
        Some(data)
    } else {
        None
    };
    // Independent audit read is outside all four policy bills.
    let truth = read(entry, &mut Bill::default())?;
    for (part, bounds) in row.parts.iter().zip(q.ranges) {
        let (offset, need, field) = passage(&truth, bounds);
        assert_eq!((part.offset, part.need), (offset, need));
        assert_eq!(part.view, clip(field, part.view.text.len()));
        let recovered = if let Some(data) = &fetched {
            data.get(part.offset..part.offset + part.need)?
        } else {
            part.view.text.get(..part.need)?
        };
        assert_eq!(recovered, &field[..need]);
    }
    Some(())
}

fn ordered_view<'a>(policy: Policy, questions: impl IntoIterator<Item = &'a Question>) -> String {
    // Each name identifies one declared question in this replay.
    let mut view = format!("{policy:?}");
    for question in questions {
        write!(view, ":{}", question.name).unwrap();
    }
    view
}

fn ask(entries: &[Entry], questions: &[Question], policy: Policy, request: Request) -> Bill {
    let mut bill = Bill::default();
    let mut index = 0;
    let mut budget = INTERACTIVE.budget(request).unwrap();
    let policy = if request.text.is_some() {
        Policy::Uniform
    } else {
        policy
    };
    let stream = ordered_view(policy, questions);
    loop {
        let batch = page(&stream, index, questions.len(), budget, |i| {
            answer(entries, &questions[i], policy, budget, &mut bill)
        });
        let bytes = encode(&batch).unwrap();
        bill.pages += 1;
        bill.wire_bytes += bytes.len();
        bill.peak_page = bill.peak_page.max(bytes.capacity());
        let received: Bounded<Answer, Cursor> = decode(&bytes).unwrap();
        assert_eq!(received, batch);
        let charged: usize = received.rows.iter().map(|r| encoded_len(r).unwrap()).sum();
        bill.admission_bytes += charged;
        assert!(charged <= budget.limits().bytes);
        let end = index + received.rows.len();
        for (row, question) in received.rows.iter().zip(&questions[index..end]) {
            if matches!(policy, Policy::Joint | Policy::Priced) {
                let complete = |part: &Part| part.view.text.len() >= part.need;
                assert_eq!(complete(&row.parts[0]), complete(&row.parts[1]));
            }
            recover(entries, question, row, &mut bill).unwrap();
        }
        let Some(stop) = received.omission else {
            assert_eq!(end, questions.len());
            break;
        };
        bill.admission_bytes += stop.next_bytes;
        assert_eq!(stop.shown_bytes, charged);
        let new = stop.continuation.resume(&stream).unwrap();
        bill.widenings += usize::from(new.limits().bytes > budget.limits().bytes);
        assert!(!stop.continuation.export);
        assert!(stop.shown > 0 || new.limits().bytes > budget.limits().bytes);
        index = stop.continuation.index;
        assert_eq!(index, end);
        budget = new;
    }
    bill
}

fn check_ordered_continuation() {
    let [calendar, hold, address] = [&QUESTIONS[2], &QUESTIONS[3], &QUESTIONS[4]];
    let order = [calendar, hold, address];
    let view = ordered_view(Policy::Priced, order);
    let budget = INTERACTIVE
        .budget(Request {
            rows: Some(2),
            ..Request::default()
        })
        .unwrap();
    let first = page(&view, 0, order.len(), budget, |i| order[i].name);
    assert_eq!(first.rows, ["calendar", "hold"]);
    let cursor: Cursor = decode(&encode(&first.omission.unwrap().continuation).unwrap()).unwrap();
    let swapped = ordered_view(Policy::Priced, [calendar, address, hold]);
    assert!(cursor.resume(&swapped).is_none());
    let next = page(
        &view,
        cursor.index,
        order.len(),
        cursor.resume(&view).unwrap(),
        |i| order[i].name,
    );
    assert_eq!(next.rows, ["address"]);
    assert!(next.omission.is_none());
}

pub(super) fn compare(entries: &[Entry]) {
    use Policy::*;
    super::forms::independent();
    check_ordered_continuation();
    let default = Request::default();
    let mut bill = Bill::default();
    let mut stale = answer(
        entries,
        &QUESTIONS[0],
        Priced,
        INTERACTIVE.budget(default).unwrap(),
        &mut bill,
    );
    assert!(recover(&[], &QUESTIONS[0], &stale, &mut bill).is_none());
    stale.blob.clear();
    assert!(recover(entries, &QUESTIONS[0], &stale, &mut bill).is_none());
    println!(
        "one choice result {} bytes",
        size_of::<Decision<[usize; 3]>>()
    );
    for qs in [&QUESTIONS[..2], &QUESTIONS[2..]] {
        const MEDIUM: usize = 1024;
        const TIGHT: usize = 768;
        for bytes in [None, Some(MEDIUM), Some(TIGHT)] {
            let request = Request { bytes, ..default };
            let [uniform, prefix, protected, joint, priced] =
                [Uniform, Prefix, Protected, Joint, Priced].map(|policy| {
                    let cost = ask(entries, qs, policy, request);
                    println!("{} {bytes:?} {policy:?} {cost:?}", qs[0].name);
                    cost
                });
            if qs[0].name == "calendar" {
                match bytes {
                    None => {
                        assert_eq!(joint.missing, 0);
                        assert!(joint.wire_bytes < protected.wire_bytes);
                        assert!(joint.priced_bytes > prefix.priced_bytes);
                    }
                    Some(MEDIUM) => {
                        assert_eq!(joint.reopens, 0);
                        assert!(joint.pages < uniform.pages);
                    }
                    Some(TIGHT) => {
                        assert_eq!(protected.reopens, 0);
                        assert_eq!((joint.qualifications, joint.reopens), (1, 1));
                        assert!(joint.wire_bytes < protected.wire_bytes);
                        assert!(joint.source_bytes > protected.source_bytes);
                        assert_eq!(priced.reopens, 0);
                        assert!(priced.source_bytes < joint.source_bytes);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    let narrow = Request {
        text: Some(2),
        bytes: Some(1),
        rows: Some(1),
    };
    assert_eq!(
        ask(entries, &QUESTIONS, Priced, narrow).missing,
        QUESTIONS.len() * 3
    );
    let wide = Request {
        text: Some(INTERACTIVE.maximum().text),
        ..default
    };
    assert_eq!(ask(entries, &QUESTIONS, Priced, wide).missing, 0);
    let direct = ask(entries, &QUESTIONS[4..], Prefix, default);
    let planned = ask(entries, &QUESTIONS[4..], Priced, default);
    assert_eq!((direct.missing, planned.missing), (0, 0));
    assert!(direct.priced_bytes < planned.priced_bytes);
}
