use super::*;

// Two finite continuations, supplied for the acquisition experiment, not labels
// inferred by the recurrence reader. Ask only if the proposed meter separates them.
#[derive(Clone, Copy)]
struct Request<'a> {
    meter: Meter<'a>,
    tick: usize,
    fee: u64,
    deadline: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Resolution {
    NoAdapter,
    Denied,
    Expired,
    Budget,
    Redundant,
    WrongReceipt,
    Missing,
    Outside,
    First,
    Second,
}
type Reply<'a> = (Sample<'a>, usize);
fn resolve<'a>(
    r: Request<'a>,
    alternatives: [i64; 2],
    budget: u64,
    fresh: &mut Session<'a>,
    host: Option<&dyn Fn(Request<'a>) -> Option<Reply<'a>>>,
) -> Resolution {
    use Resolution::*;
    if alternatives[0] == alternatives[1] || fresh.next > r.tick {
        return Redundant;
    }
    if r.fee > budget {
        return Budget;
    }
    let Some(host) = host else {
        return NoAdapter;
    };
    let Some((s, arrival)) = host(r) else {
        return Denied;
    };
    if arrival > r.deadline {
        return Expired;
    }
    if s.meter != r.meter || s.tick != r.tick || fresh.push(s).is_err() {
        return WrongReceipt;
    }
    match s.value {
        None => Missing,
        Some(v) if v == alternatives[0] => First,
        Some(v) if v == alternatives[1] => Second,
        Some(_) => Outside,
    }
}
fn observe<'a>(s: &mut Session<'a>, data: &[i64]) -> Vec<Forecast> {
    data.iter()
        .map(|&v| {
            let f = s.forecast();
            s.push(Sample {
                meter: s.meter,
                tick: s.next,
                value: Some(v),
            })
            .unwrap();
            f
        })
        .collect()
}
pub(super) fn replay() {
    let m = Meter {
        source: "scale",
        unit: "counts",
        cadence: "slot",
        span: 1,
    };
    compare_spans(m);
    replay_receipt(m);
}

fn compare_spans(m: Meter<'_>) {
    let wave: Vec<_> = (0..128).map(|i| if i % 2 == 0 { 3 } else { -3 }).collect();
    let flat = vec![0; 128];
    let constant = vec![5; 128];
    for width in [1, 2, 4] {
        let meter = Meter { span: width, ..m };
        let sum = |x: &[i64]| {
            x.chunks_exact(width)
                .map(|b| b.iter().sum::<i64>())
                .collect::<Vec<_>>()
        };
        let x = sum(&wave);
        let y = sum(&flat);
        let steady = sum(&constant);
        let reports = observe(&mut Session::new(meter), &x);
        let mut batch = Session::new(meter);
        let chunks: Vec<_> = x
            .chunks(7)
            .flat_map(|chunk| observe(&mut batch, chunk))
            .collect();
        assert_eq!(reports, chunks);
        assert_eq!(reports == observe(&mut Session::new(meter), &y), width > 1);
        assert_eq!(x == y, width > 1);
        assert!(steady.iter().all(|&v| v == 5 * width as i64));
        for data in [x, steady] {
            super::trial::score(
                meter,
                &data.into_iter().map(Some).collect::<Vec<_>>(),
                &[],
                true,
            );
        }
    }
}

fn replay_receipt(m: Meter<'_>) {
    // At the close of [0,4), both nested sums are zero under both worlds.
    // A host may still have the independently retained fine slot zero. Ask once;
    // arrival time is not the source tick. No modifications to the coarse history.
    let coarse = Meter { span: 2, ..m };
    let mut old = Session::new(coarse);
    observe(&mut old, &[0, 0]);
    let sealed = old.forecast();
    let r = Request {
        meter: m,
        tick: 0,
        fee: 2,
        deadline: 5,
    };
    let receipt = |value| {
        move |r: Request<'_>| {
            Some((
                Sample {
                    meter: m,
                    tick: r.tick,
                    value,
                },
                5,
            ))
        }
    };
    let fresh = receipt(Some(3));
    let mut fine = Session::new(m);
    let other = [3, 0];
    use Resolution::*;
    assert_eq!(resolve(r, other, 2, &mut fine, None), NoAdapter);
    assert_eq!(resolve(r, other, 2, &mut fine, Some(&|_| None)), Denied);
    assert_eq!(
        resolve(r, other, 1, &mut fine, Some(&|_| panic!("overspend"))),
        Budget
    );
    assert_eq!(
        resolve(
            Request { deadline: 4, ..r },
            other,
            2,
            &mut fine,
            Some(&fresh)
        ),
        Expired
    );
    refuse_aliased_or_wrong_receipts(r, coarse, &mut fine, other);
    // Same request, independent possible replies at the deadline.
    for (value, expected) in [(None, Missing), (Some(0), Second), (Some(7), Outside)] {
        let mut branch = Session::new(m);
        assert_eq!(
            resolve(r, other, 2, &mut branch, Some(&receipt(value))),
            expected
        );
        assert_eq!(&branch.history[..branch.len], value.as_slice());
    }
    assert_eq!(resolve(r, other, 2, &mut fine, Some(&fresh)), First);
    assert_eq!(
        resolve(r, other, 2, &mut fine, Some(&|_| panic!("duplicate"))),
        Redundant
    );
    assert_eq!(old.forecast(), sealed);
    assert_eq!(fine.history[0], 3);
    println!(
        "Same coarse sums at spans 2 and 4. One fine receipt (slot 0, latest arrival 5, fee 2) separates alternating from zero among the two declared continuations. Identical fine histories still alias; earlier forecasts unchanged."
    );
}

fn refuse_aliased_or_wrong_receipts<'a>(
    r: Request<'a>,
    coarse: Meter<'a>,
    fine: &mut Session<'a>,
    other: [i64; 2],
) {
    // Another total is the same under both worlds. A stronger alias has the
    // same fine values too (two latent contributors cancel vs no contributors).
    for (meter, pair) in [(coarse, [0, 0]), (r.meter, [0, 0])] {
        assert_eq!(
            resolve(
                Request { meter, ..r },
                pair,
                2,
                fine,
                Some(&|_| panic!("no gain"))
            ),
            Resolution::Redundant
        );
    }
    assert_eq!(
        resolve(
            r,
            other,
            2,
            fine,
            Some(&|_| Some((
                Sample {
                    meter: coarse,
                    tick: 0,
                    value: Some(3)
                },
                5
            )))
        ),
        Resolution::WrongReceipt
    );
    assert_eq!(fine.next, 0);
}

#[test]
fn nested_sums_and_fresh_receipts() {
    replay();
}
