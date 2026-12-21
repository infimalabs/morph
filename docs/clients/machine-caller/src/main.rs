use morph::machine::{Error, Machine, Migration, Observation, Prediction, Probe};

fn main() {
    let old_rows = [("pending", [None]), ("pending", [None])];
    let new_rows = [
        ("pending", [None, Some(1)]),
        ("pending", [Some(0), Some(0)]),
    ];
    let old = Machine::new(7, old_rows.to_vec()).unwrap();
    let new = Machine::new(7, new_rows.to_vec()).unwrap();
    let saved = old.classes()[1];
    assert_eq!(old.classes()[0], saved);
    assert_eq!(old.step(saved, 0), Ok(None));
    assert_eq!(old.migrate(saved, &new, 0), Err(Error::Workspace));
    let Migration::Split { starts, word } = old.migrate(saved, &new, 1).unwrap() else {
        panic!("do not dispatch from the old class")
    };
    assert_eq!(word, [0]);
    let accepts = starts.map(|i| new_rows[i].1[0].is_some());
    assert_eq!(accepts, [false, true]); // replay the raw table, not class numbers
    for (i, admitted) in starts.into_iter().zip(accepts) {
        assert_eq!(
            new.step(new.classes()[i], word[0]).unwrap().is_some(),
            admitted
        );
    }
    let preflight = Probe::Command(0);
    let switch = Probe::Command(1);
    for (delivered, tip, expected) in [
        (&[1, 1][..], Some(1), Some(true)),
        (&[1, 2], Some(2), Some(false)),
        (&[2, 3], Some(3), None),
        (&[1, 2], Some(3), None),
        (&[1, 2], None, None),
        (&[1, 2, 3], Some(3), Some(true)),
    ] {
        // The host supplies the authoritative effect tip, not max(delivered).
        let Some(tip) = tip else {
            assert_eq!(expected, None);
            println!("preflight withheld: unknown effect tip");
            continue;
        };
        let mut possible = old.carry(saved, &new, 2).unwrap();
        assert!(matches!(
            possible.predict(preflight),
            Ok(Prediction::Disagreement(_))
        ));
        assert_eq!(
            possible.predict(switch),
            Ok(Prediction::Common(Observation::Read(&"pending")))
        );
        let mut applied = 0;
        for &position in delivered {
            // The host already verified each receipt's stream and command.
            if position <= applied {
                continue;
            }
            if position != applied + 1 || position > tip {
                break;
            }
            possible
                .observe(switch, Observation::Read(&"pending"))
                .unwrap();
            applied += 1;
        }
        if applied != tip {
            assert_eq!(expected, None);
            println!("preflight withheld: verified {applied} of {tip} effects");
            continue;
        }
        assert_eq!(possible.unique_class(), None);
        let request = 5;
        for (id, opening) in [(4, 1), (5, 0)] {
            if id != request {
                assert!(matches!(
                    possible.predict(preflight),
                    Ok(Prediction::Disagreement(_))
                ));
                continue;
            }
            possible.retain_openings(|i| i == opening).unwrap();
            let current = (0..tip).fold(opening, |row, _| new_rows[row].1[1].unwrap());
            assert_eq!(possible.unique_class(), Some(new.classes()[current]));
            let direct = new_rows[current].1[0].map_or(Observation::Refused, |row| {
                Observation::Read(&new_rows[row].0)
            });
            assert_eq!(possible.predict(preflight), Ok(Prediction::Common(direct)));
            // A table lookup is a forecast, not executing preflight.
            let after = new.step(new.classes()[current], 0).unwrap();
            assert_eq!(after, new_rows[current].1[0].map(|row| new.classes()[row]));
            assert_eq!(Some(after.is_some()), expected);
            if let Some(next) = after {
                assert_eq!(new.migrate(next, &old, 0), Ok(Migration::Ready(saved)));
            }
            let decision = if after.is_some() {
                "allowed"
            } else {
                "refused"
            };
            println!(
                "{tip} switch effect(s): opening {opening}, row {current}; preflight {decision}"
            );
        }
    }
}
