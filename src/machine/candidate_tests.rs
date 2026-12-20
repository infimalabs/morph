use super::{Candidates, Error, Machine, Migration, Observation, Prediction, Probe};
use std::{vec, vec::Vec};

type Row = (u8, [Option<usize>; 3]);
// Four indistinguishable openings. The first command permutes them into
// distinct rows; the second answers successfully for openings 0 and 2 only.
const ROWS: [Row; 12] = [
    (0, [Some(6), None, None]),
    (0, [Some(4), None, None]),
    (0, [Some(7), None, None]),
    (0, [Some(5), None, None]),
    (1, [None, None, None]),
    (1, [None, None, None]),
    (1, [None, Some(8), None]),
    (1, [None, Some(9), None]),
    (2, [Some(10), None, Some(10)]),
    (2, [None, None, Some(10)]),
    (3, [Some(11), None, None]),
    (4, [None, None, None]),
];

fn literal(row: usize, probe: Probe) -> (Observation<'static, u8>, usize) {
    match probe {
        Probe::Command(i) => ROWS[row].1[i].map_or((Observation::Refused, row), |next| {
            (Observation::Read(&ROWS[next].0), next)
        }),
        Probe::Read => (Observation::Read(&ROWS[row].0), row),
    }
}

fn check(now: &Candidates<'_, u8, 3>, model: &Machine<u8, 3>, raw: &[(usize, usize)]) {
    assert!(
        now.possibilities().eq(raw
            .iter()
            .map(|&(opening, row)| (opening, model.classes()[row])))
    );
    for probe in [
        Probe::Read,
        Probe::Command(0),
        Probe::Command(1),
        Probe::Command(2),
    ] {
        let first = literal(raw[0].1, probe).0;
        let different = raw
            .iter()
            .map(|&(_, row)| literal(row, probe).0)
            .find(|other| other != &first);
        let expected = match different {
            Some(other) => Prediction::Disagreement([first, other]),
            None => Prediction::Common(first),
        };
        assert_eq!(now.predict(probe), Ok(expected));
    }
}

fn apply(
    now: &mut Candidates<'_, u8, 3>,
    raw: &mut Vec<(usize, usize)>,
    probe: Probe,
    reply: Observation<'_, u8>,
) {
    let after: Vec<_> = raw
        .iter()
        .filter_map(|&(opening, row)| {
            let (answer, next) = literal(row, probe);
            (answer == reply).then_some((opening, next))
        })
        .collect();
    if after.is_empty() {
        assert_eq!(now.observe(probe, reply), Err(Error::Contradiction));
    } else {
        now.observe(probe, reply).unwrap();
        *raw = after;
    }
}

#[test]
fn opening_identity_survives_shared_and_separating_observations() {
    let old = Machine::new(7, ROWS.map(|(label, _)| (label, [])).to_vec()).unwrap();
    let model = Machine::new(7, ROWS.to_vec()).unwrap();
    assert_eq!(old.migrate(0, &model, 0), Err(Error::Workspace));
    assert_eq!(
        old.migrate(0, &model, 16),
        Ok(Migration::Split {
            starts: [0, 1],
            word: vec![0, 1]
        })
    );
    for delayed in [false, true] {
        let mut now = old.carry(0, &model, 4).unwrap();
        let mut raw: Vec<_> = (0..4).map(|i| (i, i)).collect();
        check(&now, &model, &raw);
        for (probe, reply) in [
            (Probe::Command(0), Observation::Read(&1)), // common, unequal successors
            (Probe::Command(2), Observation::Refused),  // no change
            (Probe::Command(1), Observation::Read(&2)), // excludes only two openings
            (Probe::Command(2), Observation::Read(&1)), // contradictory, no advance
            (Probe::Read, Observation::Refused),        // not an observation a read can give
        ] {
            apply(&mut now, &mut raw, probe, reply);
            check(&now, &model, &raw);
        }
        assert_eq!(raw, [(0, 8), (2, 9)]);
        assert_eq!(now.unique_class(), None);
        assert_eq!(
            now.retain_openings(|opening| opening == 1),
            Err(Error::Contradiction)
        );
        check(&now, &model, &raw);
        if delayed {
            // The reply names opening row 2. Trying 2 against the current
            // rows loses both survivors. Choosing representative 0 predicts
            // success, whereas the correct branch refuses.
            let next = Probe::Command(0);
            assert_eq!(literal(raw[0].1, next).0, Observation::Read(&3));
            assert!(raw.iter().all(|&(_, row)| row != 2));
            now.retain_openings(|opening| opening == 2).unwrap();
            raw.retain(|&(opening, _)| opening == 2);
            check(&now, &model, &raw);
            assert_eq!(
                now.predict(next),
                Ok(Prediction::Common(Observation::Refused))
            );
        }
        apply(&mut now, &mut raw, Probe::Command(2), Observation::Read(&3));
        check(&now, &model, &raw);
        assert_eq!(now.unique_class(), Some(model.classes()[10]));
        apply(&mut now, &mut raw, Probe::Command(0), Observation::Read(&4));
        check(&now, &model, &raw);
    }
}

#[test]
fn native_read_command_order_and_admission_are_distinct() {
    let domain = 7;
    let old = Machine::new(domain, vec![(0, []); 3]).unwrap();
    let target = Machine::new(
        domain,
        vec![
            (0, [Some(2), None]),
            (0, [Some(2), None]),
            (1, [None, Some(0)]),
        ],
    )
    .unwrap();
    let reversed = Machine::new(
        domain,
        vec![
            (0, [None, Some(2)]),
            (0, [None, Some(2)]),
            (1, [Some(0), None]),
        ],
    )
    .unwrap();
    let wrong = Machine::new(domain + 1, vec![(0, []); 3]).unwrap();
    let short = Machine::new(domain, vec![(0, []); 2]).unwrap();
    assert_eq!(old.carry(0, &short, 3).unwrap_err(), Error::DomainMismatch);
    assert_eq!(old.carry(0, &wrong, 3).unwrap_err(), Error::DomainMismatch);
    assert_eq!(old.carry(1, &target, 3).unwrap_err(), Error::UnknownClass);
    assert_eq!(old.carry(0, &target, 2).unwrap_err(), Error::Workspace);
    assert_eq!(
        old.migrate(0, &target, 0),
        Ok(Migration::Split {
            starts: [0, 2],
            word: vec![]
        })
    );
    assert_eq!(old.migrate(0, &old, 0), Ok(Migration::Ready(0)));

    for (table, start) in [(&target, 0), (&reversed, 1)] {
        let mut now = old.carry(0, table, 3).unwrap();
        assert_eq!(
            now.predict(Probe::Read),
            Ok(Prediction::Disagreement([
                Observation::Read(&0),
                Observation::Read(&1)
            ]))
        );
        now.observe(Probe::Read, Observation::Read(&0)).unwrap();
        assert!(now.possibilities().eq([(0, 0), (1, 0)])); // indistinguishable, distinct openings
        assert_eq!(now.unique_class(), Some(0));
        assert_eq!(now.predict(Probe::Command(2)), Err(Error::UnknownCommand));
        assert_eq!(
            now.observe(Probe::Command(2), Observation::Refused),
            Err(Error::UnknownCommand)
        );
        assert!(now.possibilities().eq([(0, 0), (1, 0)]));
        assert_eq!(
            now.predict(Probe::Command(start ^ 1)),
            Ok(Prediction::Common(Observation::Refused))
        );
        assert_eq!(
            now.predict(Probe::Command(start)),
            Ok(Prediction::Common(Observation::Read(&1)))
        );
    }
}
