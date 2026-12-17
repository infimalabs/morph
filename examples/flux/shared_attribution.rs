use super::{Null, P, Panel, Rise, T, alignment::residuals};

type Band = [i32; 2];

fn band(delta: i32, [min_gain, max_gain]: Band, error: i32) -> Band {
    let a = delta * min_gain;
    let b = delta * max_gain;
    [a.min(b) - error, a.max(b) + error]
}

#[derive(Clone, Copy)]
struct Receipt {
    epoch: usize,
    delivered: usize,
    reading: i32,
}

#[derive(Debug, PartialEq, Eq)]
enum Cause {
    Source,
    Collector,
}

fn attribute(
    epoch: usize,
    deadline: usize,
    read: Option<Receipt>,
    source: Band,
    collector: Band,
) -> Option<Cause> {
    let r = read?;
    if r.epoch != epoch || !(epoch + 1..=deadline).contains(&r.delivered) {
        return None;
    }
    let fits = |[lo, hi]: Band| (lo..=hi).contains(&r.reading);
    match (fits(source), fits(collector)) {
        (true, false) => Some(Cause::Source),
        (false, true) => Some(Cause::Collector),
        _ => None,
    }
}

#[test]
fn independent_pool_receipt_distinguishes_the_collector_alias() {
    let quiet = Panel::new(256, Null);
    let onset = quiet.onset;
    let quiet = residuals(&quiet);
    let rise = residuals(&Panel::new(256, Rise));
    let mut bias = quiet;
    for site in &mut bias {
        for x in &mut site[onset..onset + super::DURATION] {
            *x += 1;
        }
    }
    assert_eq!(rise, bias);
    let epoch = onset + 2;
    let deadline = epoch + 2;
    let sum_at = |tape: &[[i32; T]; P]| tape.iter().map(|site| site[epoch]).sum::<i32>();
    let signature = sum_at(&rise) - sum_at(&quiet);
    assert_eq!(signature, 8);
    let receipt = |reading| {
        Some(Receipt {
            epoch,
            delivered: deadline,
            reading,
        })
    };

    // A total cut from the same reports has identical source and bias bands.
    let derived = band(signature, [1, 1], 0);
    assert_eq!(sum_at(&bias) - sum_at(&quiet), signature);
    assert_eq!(
        attribute(epoch, deadline, receipt(signature), derived, derived),
        None
    );

    // Same epoch, deadline and one paid receipt in each arm. The source-side
    // instrument sees the quiet plant in the bias world, not the reports.
    let source = band(signature, [2, 3], 3);
    let collector = band(0, [2, 3], 3);
    assert_eq!((source, collector), ([13, 27], [-3, 3]));
    for reading in source[0]..=source[1] {
        assert_eq!(
            attribute(epoch, deadline, receipt(reading), source, collector),
            Some(Cause::Source)
        );
        // Common-mode failure at the second sensor recreates the alias.
        assert_eq!(
            attribute(epoch, deadline, receipt(reading), source, source),
            None
        );
    }
    for reading in collector[0]..=collector[1] {
        assert_eq!(
            attribute(epoch, deadline, receipt(reading), source, collector),
            Some(Cause::Collector)
        );
    }
    for unusable in [
        None,
        Some(Receipt {
            epoch: epoch - 1,
            delivered: deadline,
            reading: 13,
        }),
        Some(Receipt {
            epoch,
            delivered: deadline + 1,
            reading: 13,
        }),
        Some(Receipt {
            epoch,
            delivered: epoch,
            reading: 13,
        }),
        receipt(8), // Neither band.
    ] {
        assert_eq!(
            attribute(epoch, deadline, unusable, source, collector),
            None
        );
    }
}

#[test]
fn independent_pool_receipt_needs_a_strict_separation_margin() {
    let receipt = |reading| {
        Some(Receipt {
            epoch: 4,
            delivered: 5,
            reading,
        })
    };
    // Sign of the signal is immaterial; for a negative rise the bands flip.
    for delta in [-8, 8] {
        for error in 3..=5 {
            let source = band(delta, [1, 2], error);
            let collector = band(0, [1, 2], error);
            let mut found_ambiguity = false;
            for reading in source[0]..=source[1] {
                if (collector[0]..=collector[1]).contains(&reading) {
                    found_ambiguity = true;
                    assert_eq!(attribute(4, 5, receipt(reading), source, collector), None);
                } else {
                    assert_eq!(
                        attribute(4, 5, receipt(reading), source, collector),
                        Some(Cause::Source)
                    );
                }
            }
            assert_eq!(found_ambiguity, delta.abs() <= 2 * error);
        }
    }
}
