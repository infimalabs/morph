use super::*;

pub(super) const CLEAR: Scope<'static> = Scope {
    path: PATH,
    policy: 1,
    latch: Some([false; 2]),
    committed: Some([1, 1]),
};

const TEXTS: [(&[u8], Option<Shape>); 5] = [
    (b"", Some([0, 0])),
    (b"a\r\nb\rc\nd\x0be\x0cf\x1cg\x1dh\x1e", Some([8, 17])),
    ("é\u{85}x\u{2028}y\u{2029}z".as_bytes(), Some([4, 13])),
    (b"a\0b", None),
    (b"a\xffb", None),
];

// A structured composer, unlike a generic diff, owns whole disjoint blocks.
// Valid chunks independently ending in LF cannot join distinct boundaries;
// CRLF is contained within a chunk. Therefore both coordinates add exactly.
pub(super) fn chunk(bytes: &[u8]) -> Option<Shape> {
    (bytes.is_empty() || bytes.ends_with(b"\n")).then(|| shape(bytes))?
}

fn additive(image: Shape, removed: &[u8], inserted: &[u8]) -> Option<Shape> {
    replace(image, chunk(removed)?, chunk(inserted)?)
}

pub(super) fn replace(image: Shape, [rl, rb]: Shape, [il, ib]: Shape) -> Option<Shape> {
    Some([
        image[0].checked_sub(rl)?.checked_add(il)?,
        image[1].checked_sub(rb)?.checked_add(ib)?,
    ])
}

fn contrasts(dir: &Path, mut record: impl FnMut(&[u8], Option<Shape>)) {
    for (bytes, expected) in TEXTS {
        record(bytes, expected);
    }
    let base = b"zero\none\ntwo\nthree\nfour\nfive\n";
    let left = b"zero\none expanded\ntwo\nthree\nfour\nfive\n";
    let right = b"zero\none\ntwo\nthree\nfour\nnew\nfive\n";
    let predicted = additive(shape(left).unwrap(), b"five\n", b"new\nfive\n").unwrap();
    let both = merge(dir, left, base, right).unwrap();
    assert_eq!(both, b"zero\none expanded\ntwo\nthree\nfour\nnew\nfive\n");
    record(&both, Some(predicted));

    // Even a clean duplicate insertion is not two new lines. A distinct
    // insertion at the same place conflicts. The rebased preview says neither.
    let old = b"head\ntail\n";
    let insert = b"head\nnew\ntail\n";
    let other = b"head\nalt\ntail\n";
    let quoted = Forecast::measure(CLEAR, old, insert).unwrap();
    assert_eq!(quoted.quote(CLEAR, old), Some([3, 14]));
    assert_eq!(quoted.quote(CLEAR, insert), None);
    assert_eq!(quoted.quote(CLEAR, other), None);
    let duplicate = merge(dir, insert, old, insert).unwrap();
    assert_eq!(duplicate, insert);
    record(&duplicate, Some([3, 14]));
    assert_eq!(merge(dir, other, old, insert), Err(1));

    // Independently counting the sides of a newline join overcounts by one.
    assert_eq!(additive([2, 5], b"a\n", b"a"), None);
    assert_eq!(shape(b"a\r"), Some([1, 2]));
    record(b"a\r\nb\n", Some([2, 5]));
    let pending = Forecast::measure(CLEAR, other, insert).unwrap();
    assert_eq!(shape(other), shape(insert));
    assert_eq!(pending.quote(CLEAR, insert), None); // same size, other base
    for stale in [
        Scope {
            path: "moved.rs",
            ..CLEAR
        },
        Scope { policy: 2, ..CLEAR },
        Scope {
            latch: Some([true, false]),
            ..CLEAR
        },
        Scope {
            committed: Some([1507, 1]),
            ..CLEAR
        },
        Scope {
            latch: None,
            ..CLEAR
        },
    ] {
        assert_eq!(pending.quote(stale, other), None);
    }
    assert!(
        Forecast::measure(
            Scope {
                committed: None,
                ..CLEAR
            },
            old,
            insert
        )
        .is_none()
    );
    for (bytes, _) in &TEXTS[3..] {
        assert!(Forecast::measure(CLEAR, old, bytes).is_none());
    }
}

pub(super) fn record_cases(dir: &Path, cases: &mut pinned::Cases<'_>) {
    contrasts(dir, |bytes, expected| cases.record(bytes, expected));
}

#[test]
fn disjoint_certificates_and_merge_counterexamples() {
    contrasts(&scratch("controls").0, |bytes, expected| {
        assert_eq!(shape(bytes), expected)
    });
}

#[test]
fn independent_limits_and_latch_scope() {
    for (post, expected) in [
        ([1500, 120_000], [false, false]),
        ([1501, 1], [true, false]),
        ([1, 120_001], [false, true]),
        ([1495, 60_000], [false, false]),
    ] {
        assert_eq!(CLEAR.crosses(post), Some(expected));
    }
    let latched = Scope {
        latch: Some([true, false]),
        ..CLEAR
    };
    assert_eq!(latched.crosses([1495, 60_000]), Some([true, false]));
    assert_eq!(latched.crosses([1000, 80_000]), Some([false, false]));
    let inherited = Scope {
        committed: Some([1507, 60_000]),
        ..CLEAR
    };
    assert_eq!(inherited.crosses([1495, 60_000]), Some([true, false]));
    assert_eq!(inherited.crosses([1000, 60_000]), Some([false, false]));
}

#[derive(Debug, Default)]
struct Bill {
    prepare_bytes: usize,
    identity_bytes_at_most: usize,
    merge_input_bytes: usize,
    parse_bytes: usize,
    compositions: usize,
    rebases: usize,
    checks: usize,
    invalidated: usize,
    peak_forecast_bytes: usize,
}

#[derive(Clone, Copy, Debug)]
enum Arm {
    Direct,
    ExactBase,
}

// Frozen before trying the workloads: same scan order and final file check.
// An exact-base forecast may skip a known crossing only. Unknown must compose.
// A preview that needs composition falls back to Direct, reusing that result.
fn trial(dir: &Path, arm: Arm, current: &[u8], offers: &[(&[u8], &[u8])]) -> (Option<usize>, Bill) {
    let mut bill = Bill::default();
    for (index, &(before, after)) in offers.iter().enumerate() {
        if matches!(arm, Arm::ExactBase) {
            bill.prepare_bytes += before.len() + after.len();
            bill.identity_bytes_at_most += if before.len() == current.len() {
                before.len()
            } else {
                0
            };
            bill.peak_forecast_bytes = size_of::<Forecast<'_>>();
            let quoted = Forecast::measure(CLEAR, before, after)
                .unwrap()
                .quote(CLEAR, current);
            match quoted.and_then(|reading| CLEAR.crosses(reading)) {
                Some(crossing) if crossing.into_iter().any(|crossed| crossed) => continue,
                None => bill.invalidated += 1,
                _ => {}
            }
        }
        bill.compositions += 1;
        bill.rebases += usize::from(current != before);
        bill.merge_input_bytes += current.len() + before.len() + after.len();
        let Ok(postimage) = merge(dir, current, before, after) else {
            continue;
        };
        bill.parse_bytes += postimage.len();
        let reading = shape(&postimage).unwrap();
        bill.checks += 1;
        if CLEAR.crosses(reading) == Some([false, false]) {
            return (Some(index), bill);
        }
    }
    (None, bill)
}

#[test]
fn quiet_congested_and_rebased_queue_bills() {
    let root = scratch("bills");
    let dir = &root.0;
    let base = (0..1499)
        .map(|i| format!("witness {i}\n"))
        .collect::<String>();
    let big = format!("{base}extra\nagain\n");
    let fit = format!("{base}one\n");
    let stale = base.replacen("witness 0", "changed 0", 1);
    let pair = (base.as_bytes(), fit.as_bytes());
    let quiet = [pair];
    let congested = [
        (base.as_bytes(), big.as_bytes()),
        (base.as_bytes(), big.as_bytes()),
        pair,
    ];
    for (label, current, offers, verdict, avoided) in [
        ("quiet", base.as_bytes(), &quiet[..], Some(0), 0),
        ("congested", base.as_bytes(), &congested[..], Some(2), 2),
        ("stale", stale.as_bytes(), &congested[..], Some(2), 0),
        ("all blocked", base.as_bytes(), &congested[..2], None, 2),
    ] {
        let (what, direct) = trial(dir, Arm::Direct, current, offers);
        let (preview, exact) = trial(dir, Arm::ExactBase, current, offers);
        assert_eq!([what, preview], [verdict; 2]);
        assert_eq!(direct.compositions - exact.compositions, avoided);
        assert_eq!(direct.checks - exact.checks, avoided);
        if label == "stale" {
            assert_eq!(exact.invalidated, offers.len());
            assert_eq!(exact.rebases, offers.len());
        }
        println!("{label}: direct {direct:?}; exact-base {exact:?}");
    }
}
