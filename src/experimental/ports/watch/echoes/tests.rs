use super::{Echo::*, Residual::*, Suspect};
use crate::experimental::ports::{Error, Limits, read};
use std::vec::Vec;

const LIMITS: Limits = Limits {
    order: 2,
    delay: 1,
    stride: 1,
    readmit: false,
};

#[test]
fn one_delayed_copy_disambiguates_the_other_before_a_new_fit() {
    let x: Vec<_> = (0..30).map(|i| [3, 1, 4][i % 3]).collect();
    let y: Vec<_> = (0..30).map(|i| [1, 4, 3][i % 3]).collect();
    let prefix = [&x[..], &y[..]];
    let limits = Limits { delay: 2, ..LIMITS };
    let reading = read(&prefix, limits).unwrap();
    let mut trace = reading.watch(&prefix).unwrap().echoes();
    let event = [Some(3), Some(9)];
    let Possible {
        elapsed: 0,
        remaining: 1,
        suspects,
    } = trace.push(&event).unwrap()
    else {
        panic!()
    };
    let first = suspects.to_vec();
    let now = Suspect {
        port: 1,
        before: 0,
        difference: 8,
        unverified: false,
    };
    assert_eq!(
        first,
        [
            Suspect {
                port: 0,
                before: 2,
                difference: -8,
                unverified: false
            },
            now
        ]
    );
    let split = trace.next_split().split.unwrap();
    assert_eq!((split.after, split.check), (1, 1));
    assert_eq!(split.outcomes[&0], [first[0]]);
    assert_eq!(split.outcomes[&-8], [now]);
    assert_eq!(trace.push(&[None]), Err(Error::Shape));
    assert_eq!(
        trace.push(&[Some(1), Some(4)]).unwrap(),
        Possible {
            elapsed: 1,
            remaining: 0,
            suspects: &[now]
        }
    );
    assert_eq!(trace.checks()[1].residual, Miss(-8));
    assert_eq!(trace.push(&[Some(4), Some(3)]).unwrap(), Quiet);
    // A fresh reader has only the clean rows following the incident.
    let clean = [&[1, 4, 3, 1, 4, 3][..], &[4, 3, 1, 4, 3, 1]];
    let waits = (1..=6).find(|&n| {
        let cold = read(&clean.map(|p| &p[..n]), limits).unwrap();
        cold.relations == reading.relations
    });
    assert_eq!(waits, Some(6));
    // Now the older sample has already participated in a held check.
    assert_eq!(
        trace.push(&event).unwrap(),
        Possible {
            elapsed: 0,
            remaining: 1,
            suspects: &[now]
        }
    );
    assert_eq!(
        trace.push(&[Some(1), Some(4)]).unwrap(),
        Possible {
            elapsed: 1,
            remaining: 0,
            suspects: &[now]
        }
    );
}

#[test]
fn a_total_echo_needs_its_sign_not_just_its_time() {
    let prefix = [&[3, 1, 4, 1, 5, 9, 2, 6][..], &[3, 4, 8, 9, 14, 23, 25, 31]];
    let reading = read(&prefix, LIMITS).unwrap();
    let total = Suspect {
        port: 1,
        before: 0,
        difference: 1,
        unverified: false,
    };
    for (next, expected) in [
        (
            39,
            Possible {
                elapsed: 1,
                remaining: 0,
                suspects: &[total][..],
            },
        ),
        (38, Incompatible), // another +1 on the increments, not a return
        (41, Incompatible), // a second, different total error
    ] {
        let mut trace = reading.watch(&prefix).unwrap().echoes();
        trace.push(&[Some(5), Some(37)]).unwrap();
        let split = trace.next_split().split.unwrap();
        assert_eq!((split.after, split.check), (1, 0));
        assert_eq!(split.outcomes[&1], [total]);
        assert_eq!(split.outcomes[&0].len(), 2);
        assert_eq!(
            split.outcomes.contains_key(&(40 - i128::from(next))),
            next == 39
        );
        assert_eq!(trace.checks()[0].residual, Miss(-1));
        assert_eq!(trace.push(&[Some(3), Some(next)]).unwrap(), expected);
        assert_eq!(trace.next_split(), Default::default());
    }
    let mut trace = reading.watch(&prefix).unwrap().echoes();
    trace.push(&[Some(5), Some(37)]).unwrap();
    let Possible {
        remaining: 0,
        suspects,
        ..
    } = trace.push(&[None, Some(39)]).unwrap()
    else {
        panic!()
    };
    assert_eq!(suspects.len(), 3);
    assert!(suspects.contains(&Suspect {
        unverified: true,
        ..total
    }));
    assert_eq!(trace.checks()[0].residual, Missing);
}

#[test]
fn a_persistent_miss_is_not_an_echo_and_a_steady_sum_is_evidence() {
    let prefix = [&[3, 1, 4, 1, 5, 9, 2, 6][..], &[3, 4, 8, 9, 14, 23, 25, 31]];
    let reading = read(&prefix, LIMITS).unwrap();
    let mut trace = reading.watch(&prefix).unwrap().echoes();
    // Two increments both read one high, while the totals stay intact.
    trace.push(&[Some(6), Some(36)]).unwrap();
    assert_eq!(trace.push(&[Some(4), Some(39)]).unwrap(), Incompatible);

    let x = [3, 1, 4, 1, 5, 9, 2, 6];
    let twice = x.map(|x| x * 2);
    let ports = [&x[..], &x, &twice];
    let reading = read(&ports, Limits { delay: 0, ..LIMITS }).unwrap();
    let mut trace = reading.watch(&ports).unwrap().echoes();
    // Any coordinated (d,d,2d) is invisible.
    assert_eq!(trace.push(&[Some(9), Some(9), Some(18)]).unwrap(), Quiet);
    let error = Suspect {
        port: 2,
        before: 0,
        difference: 1,
        unverified: false,
    };
    assert_eq!(
        trace.push(&[Some(9), Some(9), Some(19)]).unwrap(),
        Possible {
            elapsed: 0,
            remaining: 0,
            suspects: &[error]
        }
    );
}

#[test]
fn no_fictional_repair_outside_the_word_or_on_refusal() {
    let a = [0, 1, 0, 1];
    let b = [1, 2, 1, 2];
    let limits = Limits { delay: 0, ..LIMITS };
    let pair = [&a[..], &b];
    let reading = read(&pair, limits).unwrap();
    let mut trace = reading.watch(&pair).unwrap().echoes();
    // Neither i64::MAX + 1 nor i64::MIN - 1 is a possible intact word.
    assert_eq!(
        trace.push(&[Some(i64::MAX), Some(i64::MIN)]).unwrap(),
        Incompatible
    );
    let m = 1 << 40;
    let wide = [
        &[0, m, 0, 0, 0, 0][..],
        &[0, 1, m, 0, 0, 0],
        &[0, 0, 1, 0, 0, 0],
    ];
    let reading = read(&wide, limits).unwrap();
    let mut trace = reading.watch(&wide).unwrap().echoes();
    assert_eq!(
        trace.push(&[Some(0), Some(0), Some(i64::MAX)]).unwrap(),
        Quiet
    );
    assert_eq!(trace.checks()[0].residual, Refused);
}

fn monitor<'a>(links: &'a crate::experimental::ports::Links, seed: &[i64]) -> super::Echoes<'a> {
    static EMPTY: crate::experimental::ports::Links = Vec::new();
    super::super::from_links(links, &EMPTY, &[seed; 3])
        .unwrap()
        .echoes()
}

// A direct equality x=y, plus specified delayed checks against z.
fn equations(delayed: &[&[(usize, usize, i128)]]) -> crate::experimental::ports::Links {
    use crate::experimental::ports::{Relation, Term};
    let equality = [(0, 0, 1), (1, 0, -1)];
    let relations = std::iter::once(&equality[..])
        .chain(delayed.iter().copied())
        .map(|terms| Relation {
            level: 0,
            terms: terms
                .iter()
                .map(|&(port, offset, coefficient)| Term {
                    port,
                    offset,
                    coefficient,
                })
                .collect(),
        })
        .collect();
    std::vec![Ok(relations), Ok(Vec::new()), Ok(Vec::new())]
}

#[test]
fn a_skipped_split_leaves_the_later_one_available() {
    let links = equations(&[&[(0, 0, 1), (2, 2, -1)], &[(0, 0, 1), (2, 4, -1)]]);
    for second in [None, Some(0)] {
        let mut trace = monitor(&links, &[0; 4]);
        let event = trace.push(&[Some(7), Some(0), Some(0)]).unwrap();
        assert!(matches!(
            event,
            Possible {
                remaining: 4,
                suspects: [_, _],
                ..
            }
        ));
        let split = trace.next_split().split.unwrap();
        assert_eq!(split.after, 2);
        assert_eq!(split.outcomes[&7][0].port, 0);
        assert_eq!(split.outcomes[&0][0].port, 1);
        assert!(
            trace.checks()[split.check]
                .taps()
                .map(|(age, t)| (age, t.port))
                .eq([(2, 0), (0, 2)])
        );
        trace.push(&[Some(0); 3]).unwrap();
        assert_eq!(trace.next_split().split.unwrap().after, 1);
        let event = trace.push(&[Some(0), Some(0), second]).unwrap();
        if second.is_some() {
            assert!(
                matches!(event, Possible { suspects, remaining: 2, .. } if suspects == split.outcomes[&7])
            );
            assert_eq!(trace.next_split(), Default::default());
        } else {
            assert!(matches!(
                event,
                Possible {
                    suspects: [_, _],
                    ..
                }
            ));
            let later = trace.next_split().split.unwrap();
            assert_eq!(later.after, 2);
            assert!(later.outcomes[&7][0].unverified);
            trace.push(&[Some(0); 3]).unwrap();
            let event = trace.push(&[Some(0); 3]).unwrap();
            assert!(
                matches!(event, Possible { suspects, remaining: 0, .. } if suspects == later.outcomes[&7])
            );
        }
    }
}

#[test]
fn two_identical_echoes_are_not_a_split() {
    let links = equations(&[&[(0, 0, 1), (1, 0, -1), (2, 1, 1)]]);
    let mut trace = monitor(&links, &[0]);
    trace.push(&[Some(7), Some(0), Some(0)]).unwrap();
    assert_eq!(trace.next_split(), Default::default());
    assert!(matches!(
        trace.push(&[Some(0); 3]).unwrap(),
        Possible {
            suspects: [_, _],
            remaining: 0,
            ..
        }
    ));
}

#[test]
fn known_gaps_and_overflows_do_not_select_a_branch() {
    let links = equations(&[
        &[(0, 0, i128::MAX), (2, 1, -1)],
        &[(0, 1, 1), (1, 0, 1), (2, 3, -1)],
        &[(0, 0, 1), (2, 4, -1)],
    ]);
    // The delay-two check also needs y from the tick before this one.
    // The delay-one check would multiply the suspect difference by MAX.
    let mut trace = monitor(&links, &[]);
    trace.push(&[Some(0), Some(-2), Some(0)]).unwrap();
    let plan = trace.next_split();
    assert_eq!((plan.missing, plan.refused), (1, 1));
    let split = plan.split.unwrap();
    assert_eq!(split.after, 3);
    assert_eq!(split.outcomes.len(), 2);

    // Same signature, but now even the recorded product is too wide.
    let mut trace = monitor(&links, &[]);
    trace.push(&[Some(2), Some(0), Some(0)]).unwrap();
    assert_eq!(
        (trace.next_split().refused, trace.next_split().missing),
        (1, 1)
    );
    assert!(matches!(
        trace.push(&[Some(0); 3]).unwrap(),
        Possible {
            suspects: [_, _],
            ..
        }
    ));
    assert!(trace.checks().iter().any(|check| check.residual == Refused));
}
