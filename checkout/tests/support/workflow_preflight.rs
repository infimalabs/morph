// Copied into a disposable std consumer of the library archive. This is a
// generated phase preflight, not a Spice command or a possession check.
use morph::machine::{Candidates, Machine, Observation, Prediction, Probe};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Phase {
    Draft,
    Work,
    Review,
    Archive,
    Done,
}

use Phase::{Archive, Done, Draft, Review, Work};
const FLOWS: [&[Phase]; 3] = [
    &[Draft, Work, Review],
    &[Draft, Work, Review, Archive],
    &[Draft, Work, Archive],
];

#[derive(Clone, Copy)]
enum Command {
    Advance(Phase),
    Complete,
}

use Command::{Advance, Complete};
const MENU: [Command; 4] = [Advance(Work), Advance(Review), Advance(Archive), Complete];
const START: Probe = Probe::Command(0);
const REVIEW: Probe = Probe::Command(1);
const ARCHIVE: Probe = Probe::Command(2);
const FINISH: Probe = Probe::Command(3);
const DOMAIN: u64 = 7;

fn compile<const C: usize>(menu: [Command; C]) -> Machine<Phase, C> {
    let mut rows = Vec::new();
    for flow in FLOWS {
        let start = rows.len();
        for (i, &phase) in flow.iter().enumerate() {
            let steps = menu.map(|command| {
                let next = flow.get(i + 1);
                let allowed = match command {
                    Advance(target) => next == Some(&target),
                    Complete => next.is_none(),
                };
                allowed.then_some(start + i + 1)
            });
            rows.push((phase, steps));
        }
        rows.push((Done, [None; C]));
    }
    Machine::new(DOMAIN, rows).unwrap()
}

// Direct exact-state rival: check the literal adjacent phases, without
// loading a table or replaying when the exact flow and phase are already known.
fn direct(flow: &[Phase], at: Phase, command: Command) -> Observation<'_, Phase> {
    match command {
        Advance(target) if flow.windows(2).any(|edge| edge == [at, target]) => {
            Observation::Read(&flow[flow.iter().position(|&p| p == target).unwrap()])
        }
        Complete if flow.last() == Some(&at) => Observation::Read(&Done),
        _ => Observation::Refused,
    }
}

fn issue(
    choices: &mut Candidates<'_, Phase, 4>,
    probe: Probe,
    verify: impl FnOnce() -> Observation<'static, Phase>,
) -> bool {
    let Prediction::Common(Observation::Read(expected)) = choices.predict(probe).unwrap() else {
        return false; // withholding is not an attempted command or a refusal receipt
    };
    let actual = verify(); // simulate an already authorized command in the fixture
    assert_eq!(actual, Observation::Read(expected));
    choices.observe(probe, actual).unwrap();
    true
}

// The fixture has one trusted source and one outstanding opening request;
// its epoch identifies that request independently of the machine.
fn receive_opening(
    choices: &mut Candidates<'_, Phase, 4>,
    expected: u8,
    (epoch, opening): (u8, usize),
) -> bool {
    epoch == expected && choices.retain_openings(|i| i == opening).is_ok()
}

#[test]
fn workflow_preflight() {
    let old = compile([Advance(Work)]);
    let new = compile(MENU);
    let openings = [0, 4, 9];
    // Direct comparison for every generated exact state and command, including
    // completion and refusal. A known state needs no candidate set.
    let mut row = 0;
    for flow in FLOWS {
        for &phase in flow.iter().chain([&Done]) {
            for (i, command) in MENU.into_iter().enumerate() {
                let class = new.classes()[row];
                let after = new.step(class, i).unwrap();
                let answer = after.map_or(Observation::Refused, |j| {
                    Observation::Read(new.read(j).unwrap())
                });
                assert_eq!(answer, direct(flow, phase, command));
            }
            row += 1;
        }
    }
    assert_eq!(row, 13);

    for (flow, model) in FLOWS.into_iter().enumerate() {
        let mut possible = old.carry(0, &new, FLOWS.len()).unwrap();
        assert!(possible.possibilities().map(|(i, _)| i).eq(openings));
        assert!(issue(&mut possible, START, || direct(
            model, Draft, MENU[0]
        )));
        assert!(!issue(&mut possible, REVIEW, || panic!(
            "mixed review must not run locally"
        )));
        let reply = direct(model, Work, MENU[1]); // verified external event, not a local diagnostic
        let at = if reply == Observation::Refused {
            Work
        } else {
            Review
        };
        possible.observe(REVIEW, reply).unwrap();
        let before = possible.possibilities().count();
        assert_eq!(before, if flow == 2 { 1 } else { 2 });

        // The reply belongs to the opening request. A stale epoch is not
        // a contradictory model observation and is never passed to Morph.
        let surviving = possible.possibilities().collect::<Vec<_>>();
        assert!(!receive_opening(
            &mut possible,
            19,
            (18, openings[(flow + 1) % FLOWS.len()]),
        ));
        assert!(possible.possibilities().eq(surviving));
        assert!(receive_opening(&mut possible, 19, (19, openings[flow])));
        // Replaying START then REVIEW from the now-known opening gives `at`.
        // No such replay was needed to choose the next action from the pairs.
        assert_eq!(new.read(possible.unique_class().unwrap()), Ok(&at));
        if flow != 0 {
            assert!(!issue(&mut possible, FINISH, || panic!(
                "not the final phase"
            )));
            assert!(issue(&mut possible, ARCHIVE, || direct(model, at, MENU[2])));
        }
        let final_phase = *model.last().unwrap();
        assert!(issue(&mut possible, FINISH, || direct(
            model,
            final_phase,
            MENU[3]
        )));
        assert_eq!(
            possible.predict(Probe::Read),
            Ok(Prediction::Common(Observation::Read(&Done)))
        );
    }

    // Deliberately persist only the restricted class at Review. Expanding it
    // cannot recreate the exact flow, even though the reading stayed Review.
    let exact = new.classes()[2];
    let restricted = new.carry(exact, &old, 1).unwrap().unique_class().unwrap();
    let mut reopened = old.carry(restricted, &new, 2).unwrap();
    assert!(!issue(&mut reopened, FINISH, || panic!(
        "review is not always final"
    )));
    reopened.retain_openings(|i| i == 2).unwrap();
    assert!(issue(&mut reopened, FINISH, || direct(
        FLOWS[0], Review, MENU[3]
    )));
}
