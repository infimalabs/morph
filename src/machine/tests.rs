use super::{Error, Machine, Migration};
use std::vec;

#[test]
fn malformed_or_foreign_evidence_is_not_a_split() {
    let old = Machine::new(3, vec![(0, []), (0, [])]).unwrap();
    let foreign = Machine::new(4, vec![(0, []), (0, [])]).unwrap();
    let short = Machine::new(3, vec![(0, [])]).unwrap();
    assert_eq!(old.migrate(0, &foreign, 4), Err(Error::DomainMismatch));
    assert_eq!(old.migrate(0, &short, 4), Err(Error::DomainMismatch));
    assert_eq!(old.migrate(1, &old, 4), Err(Error::UnknownClass));
    assert_eq!(old.read(usize::MAX), Err(Error::UnknownClass));
    assert_eq!(old.step(0, 0), Err(Error::UnknownCommand));
    assert_eq!(
        Machine::new(3, vec![(0, [Some(usize::MAX)])]).unwrap_err(),
        Error::BadTarget
    );
    let visible = Machine::new(3, vec![(1, []), (0, [])]).unwrap();
    assert_eq!(
        old.migrate(0, &visible, 0),
        Ok(Migration::Split {
            starts: [0, 1],
            word: vec![]
        })
    );
}

#[test]
fn every_split_replays_on_literal_rows_after_a_menu_change() {
    // Freeze each possible pair of indistinguishable starts before seeing
    // either of the two new partial commands or the new reading.
    let pairs = [[0, 1], [0, 2], [1, 2]].map(|pair| {
        let old = Machine::new(1, (0..3).map(|i| (pair.contains(&i), [])).collect()).unwrap();
        (pair, old)
    });
    for code in 0..1usize << 15 {
        let rows = [0, 1, 2].map(|i| {
            let column = |j| {
                let dest = (code >> (2 * (2 * i + j))) & 3usize;
                (dest < 3).then_some(dest)
            };
            ((code >> (12 + i)) & 1, [column(0), column(1)])
        });
        let target = Machine::new(1, rows.to_vec()).unwrap();
        for &(pair, ref old) in &pairs {
            let saved = old.classes()[pair[0]];
            match old.migrate(saved, &target, 9).unwrap() {
                Migration::Ready(class) => {
                    assert_eq!(pair.map(|i| target.classes()[i]), [class; 2]);
                    // The class alone must replay each branch, including a
                    // refusal followed by another attempt, after a restart.
                    for mut state in pair {
                        let mut now = class;
                        for command in [1, 0, 0, 1] {
                            assert_eq!(target.read(now), Ok(&rows[state].0));
                            let next = rows[state].1[command];
                            let actual = target.step(now, command).unwrap();
                            assert_eq!(actual, next.map(|i| target.classes()[i]));
                            state = next.unwrap_or(state);
                            now = actual.unwrap_or(now);
                        }
                        assert_eq!(target.read(now), Ok(&rows[state].0));
                    }
                }
                Migration::Split { starts, word } => {
                    assert_eq!(starts, pair);
                    let [mut a, mut b] = starts;
                    let mut separated = rows[a].0 != rows[b].0;
                    for command in word {
                        assert!(!separated);
                        match (rows[a].1[command], rows[b].1[command]) {
                            (Some(x), Some(y)) => {
                                (a, b) = (x, y);
                                separated = rows[a].0 != rows[b].0;
                            }
                            (None, None) => panic!("shared refusal cannot separate"),
                            _ => separated = true,
                        }
                    }
                    assert!(separated);
                }
            }
        }
    }
}
