use super::{
    replay::{Answer, Policy, Tape, replay},
    *,
};

const SAMPLES: [u64; 4] = [1855, 1856, 1811, 1879];
const TRIP: u64 = 1856;
const LATE_SOURCE: usize = 28;
const STAMPED_SLOT: usize = 256;
const FORMAT_EPOCH: u8 = 7;

fn chart() -> Ends {
    Ends::new(2048, [[0.5; BANDS / 2]; 2])
}

fn recorded(tape: Tape, policy: Policy, len: usize) -> ([Bill; 3], Vec<Answer>) {
    let mut answers = Vec::new();
    let bills = replay(&chart().view(), tape, policy, len, |answer| {
        answers.push(answer)
    });
    (bills, answers)
}

#[test]
fn archive_tune_scores_literal_alarms_and_readable_archives() {
    for tape in [Tape::Quiet, Tape::Change] {
        for policy in [
            Policy::Held,
            Policy::Fixed(Depth::Fine),
            Policy::Last,
            Policy::Clock(4),
            Policy::Adaptive,
        ] {
            let (bills, answers) = recorded(tape, policy, RUN);
            let mut live = [None; RUN];
            let mut archive = [None; RUN];
            for a in answers {
                let rows = if a.archived { &mut archive } else { &mut live };
                assert!(
                    rows[a.source].replace(a).is_none(),
                    "decision repeated: {a:?}"
                );
            }
            let mut rows = [0; 3];
            let mut probes = [0; 3];
            let mut replies = [0; 3];
            let mut late = [0; 3];
            let mut stale = [0; 3];
            let mut silence = [0; 3];
            let mut alarm_losses = [0; 3];
            let mut archive_losses = [0; 3];
            for t in 0..RUN {
                let a = live[t].unwrap();
                let x = SAMPLES[t % SAMPLES.len()];
                let fine = tape == Tape::Change && (STEP..2 * STEP).contains(&t);
                let phase = t / STEP;
                rows[phase] += if a.depth == Depth::Fine { 6 } else { 5 };
                let expected = if !fine {
                    Some(1)
                } else if a.depth == Depth::Fine {
                    Some(u64::from(x >= TRIP))
                } else {
                    probes[phase] += 1;
                    replies[phase] += u64::from(t % 7 != 2);
                    late[phase] += u64::from(t.is_multiple_of(7));
                    stale[phase] += u64::from(t % 7 == 1);
                    silence[phase] += u64::from(t % 7 == 2);
                    (t % 7 >= 3).then_some(u64::from(x >= TRIP))
                };
                assert_eq!(a.value, expected, "{tape:?} {policy:?} live {t}");
                assert_eq!(a.due, t + LIVE_WAIT);
                alarm_losses[phase] += MISS * u64::from(expected.is_none());
                let issue = t + LOOKBACK;
                if issue >= RUN || issue % 7 == 3 {
                    assert!(archive[t].is_none());
                    continue;
                }
                let b = archive[t].unwrap();
                assert_eq!((b.epoch, b.depth, b.due), (a.epoch, a.depth, issue));
                let expected = if tape == Tape::Quiet || !(STEP..2 * STEP).contains(&issue) {
                    Some(1)
                } else {
                    (a.depth == Depth::Fine && !issue.is_multiple_of(8)).then_some(x)
                };
                assert_eq!(b.value, expected, "{tape:?} {policy:?} archive {t}");
                archive_losses[issue / STEP] += MISS * u64::from(expected.is_none());
            }
            for (p, b) in bills.into_iter().enumerate() {
                assert_eq!(
                    (b.rows, b.request, b.suffix, b.probes),
                    (rows[p], 3 * probes[p], 4 * replies[p], probes[p])
                );
                assert_eq!(
                    [b.late, b.refused, b.silent, b.live, b.archive],
                    [
                        late[p],
                        stale[p],
                        silence[p],
                        alarm_losses[p],
                        archive_losses[p]
                    ]
                );
            }
        }
    }
}

#[test]
fn archive_tune_switches_only_future_rows_and_drains_the_final_purchase() {
    for policy in [Policy::Last, Policy::Clock(4), Policy::Adaptive] {
        let (_, changed) = recorded(Tape::Change, policy, RUN);
        let (_, quiet) = recorded(Tape::Quiet, policy, RUN);
        fn prefix(answers: &[Answer]) -> impl Iterator<Item = &Answer> {
            answers.iter().filter(|a| a.due < STEP)
        }
        assert!(prefix(&changed).eq(prefix(&quiet)));
        let live = |t| {
            changed
                .iter()
                .find(|a| !a.archived && a.source == t)
                .unwrap()
        };
        assert_eq!((live(STEP).depth, live(STEP).epoch), (Depth::Band, 0));
        let first_fine = (STEP + 1..2 * STEP)
            .find(|&t| live(t).depth == Depth::Fine)
            .unwrap();
        assert_eq!(live(first_fine).epoch, 1);
        assert!((2 * STEP..RUN).any(|t| live(t).depth == Depth::Band && live(t).epoch == 2));
    }
    // Stop capture just after sending slot 28's request. Its reply arrives
    // after the deadline and after the last capture, but is still billed once.
    let (before, _) = recorded(Tape::Change, Policy::Held, LATE_SOURCE);
    let (after, answers) = recorded(Tape::Change, Policy::Held, LATE_SOURCE + 1);
    assert_eq!(after[1].suffix - before[1].suffix, 4);
    assert_eq!(after[1].probes - before[1].probes, 1);
    assert_eq!(after[1].late - before[1].late, 1);
    let final_alarm = answers
        .iter()
        .filter(|a| a.source == LATE_SOURCE && !a.archived)
        .collect::<Vec<_>>();
    assert_eq!(final_alarm.len(), 1);
    assert_eq!(final_alarm[0].value, None);
}

#[test]
fn archive_tune_packs_the_same_slot_and_respects_authority() {
    let ends = chart();
    let view = ends.view();
    let address = view.encode(TRIP).unwrap();
    let band = Row::capture(STAMPED_SLOT, FORMAT_EPOCH, Depth::Band, address);
    let fine = Row::capture(STAMPED_SLOT, FORMAT_EPOCH, Depth::Fine, address);
    assert_eq!(band.bytes(), 5);
    assert_eq!(fine.bytes(), 6);
    let p = Request::Position;
    let reply = Suffix([0, 1, FORMAT_EPOCH, address[2]]);
    assert_eq!(band.answer(&view, p, Depth::Fine, Some(reply)), Some(TRIP));
    assert_eq!(fine.answer(&view, p, Depth::Fine, None), Some(TRIP));
    assert_eq!(fine.answer(&view, p, Depth::Band, Some(reply)), None);
    assert_eq!(
        band.answer(
            &view,
            p,
            Depth::Fine,
            Some(Suffix([1, 1, FORMAT_EPOCH, address[2]]))
        ),
        None
    );
    assert_eq!(
        band.answer(
            &view,
            p,
            Depth::Fine,
            Some(Suffix([0, 1, FORMAT_EPOCH + 1, address[2]]))
        ),
        None
    );
}
