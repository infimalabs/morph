//! Synthetic, read-only observations. A unit is not a grant to start a worker.
use crate::{Did, Pool, Size};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Bytes,
    Bits,
    Jobs,
}

type Check<T> = Result<T, &'static str>;

fn unit(schema: Option<Unit>, declared: Option<Unit>) -> Check<Unit> {
    match (schema, declared) {
        (Some(a), Some(b)) if a != b => Err("conflicting unit tags"),
        (Some(u), _) | (_, Some(u)) => Ok(u),
        _ => Err("unit required"),
    }
}

// Declared service contracts: one job or one 1-KiB block per ready worker-minute.
// A sub-block is not a whole service item in this fixture. Never round it away.
fn items(value: u64, unit: Unit) -> Check<u64> {
    let per = match unit {
        Unit::Bytes => 1024,
        Unit::Bits => 8192,
        Unit::Jobs => 1,
    };
    value
        .is_multiple_of(per)
        .then_some(value / per)
        .ok_or("partial service item")
}

// Pairs come from the same worker on a common clock. Error is the maximum
// error on an *elapsed* reading; intersect the possible integer delays.
fn delay(pairs: &[(u64, u64)], error: u64) -> Check<u64> {
    if pairs.is_empty() {
        return Err("no completed pairs");
    }
    let (mut lo, mut hi) = (0, u64::MAX);
    for &(start, ready) in pairs {
        let elapsed = ready.checked_sub(start).ok_or("ready before start")?;
        lo = lo.max(elapsed.saturating_sub(error));
        hi = hi.min(elapsed.saturating_add(error));
    }
    match lo.cmp(&hi) {
        std::cmp::Ordering::Less => Err("several delays fit"),
        std::cmp::Ordering::Equal => Ok(lo),
        std::cmp::Ordering::Greater => Err("no constant delay fits"),
    }
}

#[derive(Clone, Copy)]
struct Grant {
    workers: u64,
    eligible: bool,
}

// This is a replay, not a dispatch. Reject a request outside the independent
// grant rather than pretending the observed stream established its authority.
fn replay(input: &[u64], unit: Unit, warm: u64, grant: Option<Grant>) -> Check<Did> {
    let grant = grant.ok_or("grant required")?;
    if !grant.eligible {
        return Err("ineligible");
    }
    let (mut pool, mut did) = (Pool::default(), Did::default());
    for t in 0.. {
        let arriving = input.get(t);
        if arriving.is_none() && pool.waiting == 0 {
            break;
        }
        let jobs = items(arriving.copied().unwrap_or(0), unit)?;
        let request = pool.waiting.checked_add(jobs).ok_or("request too large")?;
        if request > grant.workers {
            return Err("request exceeds grant");
        }
        pool.minute(Size::Fixed(request), warm, t as u64, jobs, &mut did);
    }
    Ok(did)
}

pub(crate) fn print() {
    use Unit::{Bits, Bytes, Jobs};
    let values: [u64; 4] = [1024, 2048, 0, 1024];
    let pairs = [(4, 6), (10, 12), (15, 17)];
    let warm = delay(&pairs, 0).unwrap();
    let grant = Grant {
        workers: 4096,
        eligible: true,
    };
    let bits = values.map(|v| v.checked_mul(8).unwrap());
    assert_eq!(bits.map(|v| v / 8), values);
    let tagged = unit(Some(Bytes), None).unwrap();
    let measured = replay(&values, tagged, warm, Some(grant)).unwrap();
    let configured = replay(&values, unit(None, Some(Bytes)).unwrap(), 2, Some(grant)).unwrap();
    assert_eq!(measured, configured);
    assert_eq!(measured, replay(&bits, Bits, warm, Some(grant)).unwrap());
    let as_jobs = replay(&values, Jobs, warm, Some(grant)).unwrap();
    assert_ne!(measured, as_jobs);
    for (label, d) in [
        ("tagged bytes", measured),
        ("configured bytes", configured),
        ("same numerals as jobs", as_jobs),
    ] {
        println!(
            "{label}: paid {} waited {} moved {} bill at unit move price {}",
            d.paid,
            d.waited,
            d.moved(),
            crate::carried::cost(d, 1)
        );
    }
    println!(
        "Exact bytes→bits→bytes: {values:?} → {bits:?} → {values:?}. Three completed pairs {pairs:?}: delay {warm} minutes."
    );
    let check = |case, actual: Check<()>, expected| {
        assert_eq!(actual, Err(expected));
        println!("{case}: {expected}");
    };
    check("no source tag", unit(None, None).map(drop), "unit required");
    check(
        "bytes vs caller's jobs",
        unit(Some(Bytes), Some(Jobs)).map(drop),
        "conflicting unit tags",
    );
    check(
        "one extra bit",
        items(bits[0] + 1, Bits).map(drop),
        "partial service item",
    );
    check(
        "elapsed readings ±1 minute",
        delay(&pairs, 1).map(drop),
        "several delays fit",
    );
    check(
        "ready event one minute later",
        delay(&[(4, 6), (10, 13)], 0).map(drop),
        "no constant delay fits",
    );
    check(
        "no completed starts",
        delay(&[], 0).map(drop),
        "no completed pairs",
    );
    check(
        "typed stream without authority",
        replay(&values, tagged, warm, None).map(drop),
        "grant required",
    );
    check(
        "typed stream with cap 2",
        replay(
            &values,
            tagged,
            warm,
            Some(Grant {
                workers: 2,
                ..grant
            }),
        )
        .map(drop),
        "request exceeds grant",
    );
    check(
        "typed stream without eligibility",
        replay(
            &values,
            tagged,
            warm,
            Some(Grant {
                eligible: false,
                ..grant
            }),
        )
        .map(drop),
        "ineligible",
    );
    println!(
        "Six inputs to this decision: 2 measured (counts, delay); 2 predeclared by schema/service contract (unit, throughput); 2 still required from the authority (cap, eligibility)."
    );
}
