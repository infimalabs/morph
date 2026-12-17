//! HARM.UNITY: three distinct acquisition ports, one held state, one calibration.
use morph::experimental::bridge::Reading;

const ONE: i64 = 27; // ticks per dimensionless unit, exact at the integer charges

#[derive(Debug, PartialEq)]
enum Check {
    PredictionOnly,
    Unaligned,
    NotUnity,
    Residual(i128), // twice (observed ninth minus predicted ninth), in ticks
}

fn check(third: Reading, sixth: Reading, ninth: Option<Reading>) -> Check {
    let aligned = |r: Reading, port| r.reader == port && r.state == third.state && r.unit == 1;
    if !aligned(third, 3) || !aligned(sixth, 6) {
        return Check::Unaligned;
    }
    if third.ticks != ONE {
        return Check::NotUnity;
    }
    let Some(n) = ninth else {
        return Check::PredictionOnly;
    };
    if !aligned(n, 9) {
        return Check::Unaligned;
    }
    Check::Residual(2 * i128::from(n.ticks) - 3 * i128::from(sixth.ticks) + i128::from(ONE))
}

pub(super) fn run() {
    let r = |reader, ticks| Reading {
        state: 8,
        reader,
        unit: 1,
        ticks,
    };
    // Synthetic receipts. The ninth column is supplied, never computed by check.
    let t = r(3, 27);
    for (label, s, n, expected) in [
        ("+3, prediction only", -27, None, Check::PredictionOnly),
        ("+3, matched", -27, Some(r(9, -54)), Check::Residual(0)),
        (
            "+3, ninth off one tick",
            -27,
            Some(r(9, -53)),
            Check::Residual(2),
        ),
        (
            "+3, stale",
            -27,
            Some(Reading {
                state: 7,
                ..r(9, -54)
            }),
            Check::Unaligned,
        ),
        (
            "-3, changed coherently",
            81,
            Some(r(9, 108)),
            Check::Residual(0),
        ),
    ] {
        let result = check(t, r(6, s), n);
        assert_eq!(result, expected);
        println!(
            "{label}: {} scalar reads, {result:?}",
            2 + usize::from(n.is_some())
        );
    }
    assert_eq!(check(r(3, 26), r(6, -27), Some(r(9, -54))), Check::NotUnity);
    assert_eq!(check(t, r(6, -27), Some(r(6, -54))), Check::Unaligned);
}
