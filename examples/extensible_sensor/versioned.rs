//! LOCAL.ADDRESS.M / LOCAL.ADDRESS.G. Wire-byte accounting, not allocator size.
use super::{BANDS, Chart, Ends, HOME, N, RankSpan, Request, WINDOW};
use std::ops::Range;

// Revisions 0 and 1 retain their original integer ends.
const UNITY: u8 = 0;
const CALLER: u8 = 1;
const GOLDEN: u8 = 2;
const PLASTIC: u8 = 3;

// Independent measured widths: 127.5 and 130.5 round to the even 128 and 130.
fn walk(x: u64, version: u8) -> [u8; 3] {
    let half = x / 2048;
    let mut rest = x % 2048;
    for b in 0..BANDS {
        let w = match (half, version, b) {
            (0, 1, 0) => 130,
            (0, 1, 1) => 126,
            (_, GOLDEN, _) => [158, 98][b % 2],
            (_, PLASTIC, _) => [146, 110][b % 2],
            _ => 128,
        };
        if rest < w {
            return [half as u8, b as u8, rest as u8];
        }
        rest -= w;
    }
    unreachable!()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    // Tick (the identity of the sample), chart revision, payload length.
    header: [u8; 3],
    data: [u8; 3],
}

#[derive(Default)]
struct Meter {
    acquired: usize,
    kept: usize,
    fresh: usize,
    expired: usize,
    refused: usize,
    wrong: usize,
    read: [usize; 2], // header, payload
    written: [usize; 2],
}

fn row(tick: u8, version: u8, depth: u8, x: u64, raw: bool, charts: &[Chart<'_>]) -> Row {
    let mut data = if raw {
        let [hi, lo] = (x as u16).to_be_bytes();
        [u8::from(x >= 2048), hi, lo]
    } else {
        charts[version as usize].encode(x).unwrap()
    };
    data[usize::from(depth)..].fill(0); // absent bytes are never available to the decoder
    Row {
        header: [tick, version, depth],
        data,
    }
}

fn append(log: &mut Vec<Row>, event: Row, m: &mut Meter) {
    log.push(event);
    m.written[0] += event.header.len();
    m.written[1] += usize::from(event.header[2]);
}

fn open(
    record: Row,
    tag: [u8; 2],
    readable: u8,
    raw: bool,
    charts: &[Chart<'_>],
    m: &mut Meter,
) -> Option<Range<u64>> {
    m.read[0] += record.header.len();
    let [tick, version, depth] = record.header;
    if tag != [tick, version] || !(1..=3).contains(&depth) || !(1..=3).contains(&readable) {
        return None;
    }
    let chart = charts.get(usize::from(version))?;
    let fields = &record.data[..usize::from(depth.min(readable))];
    m.read[1] += fields.len();
    if !raw || fields.len() == 1 {
        return chart.support(fields);
    }
    let h = fields[0];
    let start = u64::from(fields[1]) << 8;
    if start >= N || u64::from(h) != start / 2048 {
        return None;
    }
    Some(if fields.len() == 2 {
        start..start + 256
    } else {
        let x = start + u64::from(fields[2]);
        x..x + 1
    })
}

fn trial(raw: bool, charts: &[Chart<'_>; 2]) {
    const TAPE: [(u64, u8, u8); 5] = [
        (1799, 0, 2),
        (1800, 0, 2),
        (128, 0, 3),
        (129, 1, 3),
        (130, 0, 1),
    ];
    let mut m = Meter::default();
    let mut log = Vec::new();
    let mut published = Vec::new();
    let mut first_full = None;
    // Two complete A -> B -> A changes. No past raw sample is visible to the reader.
    for cycle in 0..2 {
        let start = log.len();
        for (j, (x, version, depth)) in TAPE.into_iter().enumerate() {
            let tick = log.len() as u8;
            let rec = row(tick, version, depth, x, raw, charts);
            m.acquired += 1;
            append(&mut log, rec, &mut m);
            // Tick 2 asks for tick 1, AFTER it expires. The same alarms at the
            // two ends of the collision cannot identify its window membership.
            let source = if j == 1 { start } else { log.len() - 1 };
            let target = log[source];
            let request = if j < 2 { WINDOW } else { Request::Position };
            let support = open(
                target,
                [source as u8, TAPE[source % TAPE.len()].1],
                3,
                raw,
                charts,
                &mut m,
            )
            .unwrap();
            let truth = if j == 1 { 1799 } else { x }; // scorer only
            let wanted = request.answer(truth..truth + 1).unwrap();
            match request.answer(support) {
                Some(actual) => {
                    m.kept += 1;
                    m.wrong += usize::from(actual != wanted);
                }
                None if source == tick as usize => {
                    m.fresh += 1;
                    assert_eq!(request.answer(x..x + 1), Some(wanted));
                }
                None => m.expired += 1,
            }
            // The legacy payload byte is separate and has its original meaning at every tick.
            m.read[1] += 1;
            assert_eq!(u64::from(rec.data[0]), HOME.answer(x..x + 1).unwrap());
            if j == 2 {
                republish(
                    rec,
                    tick,
                    raw,
                    charts,
                    &mut m,
                    &mut published,
                    &mut first_full,
                );
                assert_eq!(log[source], rec);
            }
        }
        // Scorer checks every sealed byte after each later publication; its reads
        // do not count as service, nor is its source available to a caller.
        for (i, sealed) in log.iter().enumerate() {
            let (x, v, d) = TAPE[i % TAPE.len()];
            assert_eq!(*sealed, row(i as u8, v, d, x, raw, charts));
        }
        assert_eq!(published.len(), 2 * (cycle + 1));
    }
    print_trial(raw, &log, &published, &m, first_full.unwrap());
}

fn print_trial(raw: bool, log: &[Row], published: &[Row], m: &Meter, first_full: u8) {
    let retained = [
        3 * (log.len() + published.len()),
        log.iter()
            .chain(published)
            .map(|r| usize::from(r.header[2]))
            .sum(),
    ];
    assert_eq!(m.written, retained);
    assert_eq!(m.wrong, 0);
    println!(
        "two cycles {}: acquisitions {} legacy correct {} query kept/fresh/expired/refused/wrong {}/{}/{}/{}/{} first retained exact tick {} header/payload bytes read {:?} written {:?} retained {:?}; {} observed events, unrelated records changed 0",
        if raw { "raw" } else { "bands" },
        m.acquired,
        log.len(),
        m.kept,
        m.fresh,
        m.expired,
        m.refused,
        m.wrong,
        first_full,
        m.read,
        m.written,
        retained,
        published.len()
    );
}

fn republish(
    sealed: Row,
    tick: u8,
    raw: bool,
    charts: &[Chart<'_>; 2],
    meter: &mut Meter,
    published: &mut Vec<Row>,
    first_full: &mut Option<u8>,
) {
    for bad in [[tick, 1], [tick + 1, 0]] {
        assert!(open(sealed, bad, 3, raw, charts, meter).is_none());
        meter.refused += 1;
    }
    let span = open(sealed, [tick, 0], 3, raw, charts, meter).unwrap();
    assert_eq!(span.end - span.start, 1);
    first_full.get_or_insert(tick + 1);
    // Same retained point, no second physical observation. Discard
    // the first candidate before any external event is appended.
    let candidate = row(tick, 1, 3, span.start, raw, charts);
    let before = published.len();
    assert_eq!(
        open(candidate, [tick, 1], 3, raw, charts, meter),
        Some(span)
    );
    assert_eq!(published.len(), before);
    let source = open(sealed, [tick, 0], 3, raw, charts, meter)
        .unwrap()
        .start;
    let derived = row(tick, 1, 3, source, raw, charts);
    append(published, derived, meter);
    let seen = open(*published.last().unwrap(), [tick, 1], 3, raw, charts, meter).unwrap();
    let restored = row(tick, 0, 3, seen.start, raw, charts);
    assert_eq!(restored, sealed);
    append(published, restored, meter); // compensate; do not erase the seen event
    assert_eq!(published[before], derived);
}

// The entitlement is a maximum prefix depth, for both the input and the reply.
// Derivation has no acquisition or publication capability.
fn derive(
    source: Row,
    tag: [u8; 2],
    entitlement: u8,
    target: u8,
    depth: u8,
    charts: &[Chart<'_>],
    m: &mut Meter,
) -> Option<Row> {
    if !(1..=entitlement).contains(&depth) {
        return None;
    }
    let chart = charts.get(usize::from(target))?;
    let span = open(source, tag, entitlement, false, charts, m)?;
    let data = chart.prefix(RankSpan::new(N, span)?, depth)?;
    Some(Row {
        header: [tag[0], target, depth],
        data,
    })
}

fn named_views(charts: &[Chart<'_>]) {
    let mut m = Meter::default();
    let full = |source: Row, target, m: &mut Meter| {
        let [tick, revision, _] = source.header;
        derive(source, [tick, revision], 3, target, 3, charts, m).unwrap()
    };
    // The scorer supplies x only at acquisition and to the independent oracle.
    for x in 0..N {
        let a = row(0, GOLDEN, 3, x, false, charts);
        assert_eq!(a.data, walk(x, GOLDEN));
        let b = full(a, PLASTIC, &mut m);
        assert_eq!(b.data, walk(x, PLASTIC));
        assert_eq!(full(b, GOLDEN, &mut m), a);
        assert_eq!(full(full(a, UNITY, &mut m), PLASTIC, &mut m), b);
    }

    let mut m = Meter::default();
    let tick = 7;
    let sealed = row(tick, GOLDEN, 3, 150, false, charts);
    m.acquired += 1;
    let target = full(sealed, PLASTIC, &mut m);
    let mut direct = Vec::with_capacity(2);
    append(&mut direct, target, &mut m);
    let restored = full(direct[0], GOLDEN, &mut m);
    append(&mut direct, restored, &mut m);

    let mut via = Vec::with_capacity(3);
    let middle = full(sealed, UNITY, &mut m);
    append(&mut via, middle, &mut m);
    let after_unity = full(via[0], PLASTIC, &mut m);
    append(&mut via, after_unity, &mut m);
    let restored = full(via[1], GOLDEN, &mut m);
    append(&mut via, restored, &mut m);
    assert_eq!(direct, [target, sealed]);
    assert_eq!(via, [middle, target, sealed]);
    for (revision, event) in [
        (GOLDEN, sealed),
        (PLASTIC, target),
        (UNITY, middle),
        (CALLER, full(sealed, CALLER, &mut m)),
    ] {
        assert_eq!(event.header, [tick, revision, 3]);
        assert_eq!(event.data, walk(150, revision));
        assert_eq!(event.data[0], sealed.data[0]);
    }

    let tag = [tick, GOLDEN];
    // The expired golden band [0,158) straddles the plastic cut at 146.
    // A full record restricted to two fields must answer like a two-field row.
    let prefix = Row {
        header: [tick, GOLDEN, 2],
        data: [0; 3],
    };
    for source in [sealed, prefix] {
        let before = m.read[1];
        assert!(derive(source, tag, 2, PLASTIC, 2, charts, &mut m).is_none());
        let half = derive(source, tag, 2, PLASTIC, 1, charts, &mut m).unwrap();
        assert_eq!((half.header, half.data), ([tick, PLASTIC, 1], [0; 3]));
        assert_eq!(m.read[1] - before, 4);
    }
    // In contrast, the next golden band is wholly inside plastic band one.
    let inside = Row {
        header: prefix.header,
        data: [0, 1, 0],
    };
    let band = derive(inside, tag, 2, PLASTIC, 2, charts, &mut m).unwrap();
    assert_eq!((band.header, band.data), ([tick, PLASTIC, 2], [0, 1, 0]));
    let before = m.read[1];
    for bad in [[tick + 1, GOLDEN], [tick, UNITY]] {
        assert!(derive(sealed, bad, 3, PLASTIC, 3, charts, &mut m).is_none());
    }
    assert!(derive(sealed, tag, 1, PLASTIC, 2, charts, &mut m).is_none());
    assert_eq!(m.read[1], before);
    println!(
        "Named views: {N} codes checked both ways; cuts per 256 codes: golden 158, plastic 146, unity 128, caller 130 in first pair. Publication replay: {} acquisition; {} direct events, {} via unity (including returns); expired crossing band refused, contained band answered.",
        m.acquired,
        direct.len(),
        via.len()
    );
}

pub(super) fn run(golden: Chart<'_>, plastic: Chart<'_>) {
    let cuts = [255., 261.].map(|n| {
        let mut w = [[0.5; BANDS / 2]; 2];
        w[0][0] = n / 512.;
        Ends::new(2048, w)
    });
    let charts = cuts.each_ref().map(Ends::view);
    for x in 0..N {
        let [a, b] = [0, 1].map(|v| walk(x, v));
        assert_eq!(charts[0].encode(x), Some(a));
        assert_eq!(charts[1].encode(x), Some(b));
        assert_eq!(charts[0].reframe(&a, &charts[1]), Some(b));
        assert_eq!(charts[1].reframe(&b, &charts[0]), Some(a));
        assert!(x < 256 || a == b);
    }
    trial(false, &charts);
    trial(true, &charts);
    let [unity, caller] = charts;
    named_views(&[unity, caller, golden, plastic]);
}

#[test]
fn published_prefix_requires_agreement_over_every_retained_code() {
    // Freeze the source first. A later target can move either cut.
    let old = Ends::new(2048, [[0.5; BANDS / 2]; 2]);
    let tick = 1;
    let record = row(tick, UNITY, 3, 150, false, &[old.view()]);
    // Each half divides exactly into 16 equal bands in these held-out layouts.
    for trip in [2048, 2000, 2096, 2048] {
        let changed = Ends::new(trip, [[0.5; BANDS / 2]; 2]);
        let charts = [old.view(), changed.view()];
        let mut meter = Meter::default();
        for depth in 1..=3 {
            for entitled in depth..=3 {
                let mut expected = match entitled {
                    1 => 0..2048,
                    2 => 128..256,
                    _ => 150..151,
                };
                let before = meter.read;
                let reply = derive(
                    record,
                    [tick, UNITY],
                    entitled,
                    CALLER,
                    depth,
                    &charts,
                    &mut meter,
                );
                let n = usize::from(depth);
                let literal = |x: u64| {
                    let (half, rank, width) = if x < trip {
                        (0, x, trip / 16)
                    } else {
                        (1, x - trip, (N - trip) / 16)
                    };
                    [half, (rank / width) as u8, (rank % width) as u8]
                };
                let first = literal(expected.start);
                let agreed = expected.all(|x| literal(x)[..n] == first[..n]);
                assert_eq!(reply.is_some(), agreed);
                if let Some(answer) = reply {
                    assert_eq!(&answer.data[..n], &first[..n]);
                    assert!(answer.data[n..].iter().all(|&b| b == 0));
                }
                assert_eq!(meter.read[1] - before[1], usize::from(entitled));
            }
        }
    }
}
