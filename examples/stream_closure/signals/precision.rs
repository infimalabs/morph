//! Bounded fixture: x is exact, y is a closed calibrated interval. No motion law is assumed.
use morph::line::{Band, Support, through_bands};

fn band(x: i16, lo: i16, hi: i16) -> Band {
    Band::new(x.into(), lo.into(), hi.into()).expect("ordered fixture bounds")
}

// Use half-units only for the midpoint comparator: no rounding of odd sums.
fn doubled_midpoint(band: Band) -> Band {
    let (lo, hi) = band.bounds();
    Band::new(band.x, lo + hi, lo + hi).expect("midpoint of i16 fixture bounds")
}

#[derive(Clone, Copy)]
struct Read {
    tick: usize,
    epoch: u8,
    band: Band,
}

// An extra reading is of the SAME point, unlike observations at equal x on different ticks.
fn combine(base: Read, extra: Read) -> Option<Band> {
    let a = base.band;
    let b = extra.band;
    if base.tick != extra.tick || base.epoch != extra.epoch || a.x != b.x {
        return None;
    }
    let (lo, hi) = a.bounds();
    let (other_lo, other_hi) = b.bounds();
    Band::new(a.x, lo.max(other_lo), hi.min(other_hi))
}

#[derive(Clone, Copy, Debug)]
enum Port {
    Coarse,
    Repeat,
    SelectiveFine,
    AlwaysFine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Decision {
    // Each comparator, if used as a promotion rule: midpoint, incumbent y=0, any line.
    lift: [bool; 3],
    credits: usize,
}

fn cues(rows: &[Band], mids: &[Band]) -> [bool; 3] {
    [
        through_bands(mids) == Support::Excluded,
        rows.iter().any(|r| {
            let (lo, hi) = r.bounds();
            lo > 0 || hi < 0
        }),
        through_bands(rows) == Support::Excluded,
    ]
}

const N: usize = 3;

fn replay(tape: &[(Band, i16); N], port: Port) -> [Decision; N] {
    let mut rows = [band(0, 0, 0); N];
    let mut mids = rows;
    let mut credits = 0;
    std::array::from_fn(|t| {
        let coarse = tape[t].0;
        credits += 1;
        rows[t] = coarse;
        mids[t] = doubled_midpoint(coarse);
        let preliminary = cues(&rows[..=t], &mids[..=t]);
        let disputed = !preliminary[2] && (preliminary[0] || preliminary[1]);
        let fine =
            matches!(port, Port::AlwaysFine) || (matches!(port, Port::SelectiveFine) && disputed);
        if fine || (matches!(port, Port::Repeat) && disputed) {
            let base = Read {
                tick: t,
                epoch: 0,
                band: coarse,
            };
            // Only the granted instrument reads the latent coordinate. Repeating
            // the deterministic coarse port returns the same interval, not a vote.
            let b = if fine {
                credits += 2;
                let y = tape[t].1;
                Band::new(coarse.x, y.into(), y.into()).expect("exact point")
            } else {
                credits += 1;
                coarse
            };
            rows[t] = combine(base, Read { band: b, ..base }).expect("calibrated fixture");
            mids[t] = doubled_midpoint(rows[t]);
        }
        Decision {
            lift: cues(&rows[..=t], &mids[..=t]),
            credits,
        }
    })
}

fn fork(last_low: i16, last_true: i16) -> [(Band, i16); N] {
    [
        (band(0, -1, 1), 1),
        (band(2, -1, 1), 1),
        (band(1, last_low, last_low + 2), last_true),
    ]
}

pub(super) fn run() {
    println!(
        "Precision: exact x, closed y bands; coarse/repeat cost 1, exact same-tick reread costs 2 extra. First exclusion and false alarms ordered midpoint/incumbent(y=0)/all lines; ticks start at 0."
    );
    for (name, tape) in [
        ("below", fork(0, 1)),
        ("tie-flat", fork(1, 1)),
        ("tie-bent", fork(1, 2)),
        ("above", fork(2, 3)),
        (
            "tilted",
            [(band(0, -1, 1), 0), (band(1, 1, 3), 2), (band(2, 3, 5), 4)],
        ),
    ] {
        let truth = tape.map(|(b, y)| Band::new(b.x, y.into(), y.into()).unwrap()); // scorer only
        for port in [
            Port::Coarse,
            Port::Repeat,
            Port::SelectiveFine,
            Port::AlwaysFine,
        ] {
            let rows = replay(&tape, port);
            let first: [_; 3] = std::array::from_fn(|i| rows.iter().position(|r| r.lift[i]));
            let false_alarms: [_; 3] = std::array::from_fn(|i| {
                rows.iter()
                    .enumerate()
                    .filter(|(t, r)| r.lift[i] && through_bands(&truth[..=*t]) != Support::Excluded)
                    .count()
            });
            println!(
                "  {name} {port:?}: first={first:?}, false ticks={false_alarms:?}, credits={}",
                rows[N - 1].credits
            );
        }
    }
    let r = Read {
        tick: 2,
        epoch: 0,
        band: band(1, 1, 3),
    };
    for (label, extra) in [
        ("stale tick", Read { tick: 1, ..r }),
        ("other calibration", Read { epoch: 1, ..r }),
        (
            "disjoint reread",
            Read {
                band: band(1, 4, 4),
                ..r
            },
        ),
    ] {
        println!(
            "  {label}: reread refused={}, credits=3, no rank certificate",
            combine(r, extra).is_none()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_shared_intercept_counts_and_depends_only_on_arrived_reads() {
        let tie = fork(1, 1);
        let bent = fork(1, 2);
        let coarse = replay(&tie, Port::Coarse);
        assert_eq!(coarse, replay(&bent, Port::Coarse));
        assert_eq!(coarse[2].lift, [true, true, false]);
        let exact = replay(&bent, Port::SelectiveFine);
        assert_eq!(&exact[..2], &replay(&tie, Port::SelectiveFine)[..2]);
        assert!(exact[2].lift[2]);
        assert_eq!(exact[2].credits, 5);
        assert!(!replay(&tie, Port::SelectiveFine)[2].lift[2]);
        assert!(!replay(&bent, Port::Repeat)[2].lift[2]);
        assert!(!replay(&fork(0, 1), Port::Coarse)[2].lift[2]);
        assert!(replay(&fork(2, 3), Port::Coarse)[2].lift[2]);
    }

    #[test]
    fn repeated_abscissas_distinguish_a_vertical_line_from_no_line() {
        let a = band(4, -1, 0);
        let b = band(4, 1, 2);
        assert_eq!(through_bands(&[a, b]), Support::Vertical(4));
        assert_eq!(through_bands(&[a, b, band(5, 0, 0)]), Support::Excluded);
        assert_eq!(
            through_bands(&[a, band(4, 0, 2), band(2, 1, 1)]),
            Support::Through((2, 1), (4, 0))
        );
    }

    #[test]
    fn a_reread_requires_consistent_bounds_on_the_same_calibrated_point() {
        let r = Read {
            tick: 3,
            epoch: 1,
            band: band(1, 1, 3),
        };
        for extra in [
            Read { tick: 4, ..r },
            Read { epoch: 0, ..r },
            Read {
                band: band(2, 2, 2),
                ..r
            },
            Read {
                band: band(1, 4, 5),
                ..r
            },
        ] {
            assert!(combine(r, extra).is_none());
        }
        let overlap = combine(
            r,
            Read {
                band: band(1, 3, 5),
                ..r
            },
        )
        .unwrap();
        assert_eq!(overlap.bounds(), (3, 3));
    }
}
