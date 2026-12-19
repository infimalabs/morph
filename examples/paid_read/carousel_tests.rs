use super::frame::{receive, reply, send};
use super::*;
use crate::ring_oracle::{Step, arc, first, live};

fn desk(chutes: &[u8], motion: Motion) -> Desk<'_> {
    Desk {
        epoch: 7,
        chutes,
        motion,
    }
}

fn resume(desk: &Desk<'_>, log: &[(u8, bool)], left: u8) -> State {
    let [full, masks, _] = send(desk, left, log).unwrap();
    let state = receive(desk, &masks).unwrap();
    assert_eq!(receive(desk, &full).unwrap(), state);
    state
}

// Only journals sealed under the same head, deadline and motion right can
// share a label. Count mismatches from scratch before joining their futures.
pub(super) fn evidence(n: usize, logs: &[&[(u8, bool)]]) -> [i8; 8] {
    let mut left = [-1; 8];
    for log in logs {
        for (rank, allowance) in left[..n].iter_mut().enumerate() {
            let misses = log
                .iter()
                .filter(|&&(g, bit)| ((rank + n - g as usize) % n < n / 2) != bit)
                .count();
            *allowance = (*allowance).max(1 - misses as i8);
        }
    }
    left
}

pub(super) fn destination(chutes: &[u8], ranks: u32) -> Command {
    if ranks == 0 {
        return Command::Inconsistent;
    }
    let label = chutes[ranks.trailing_zeros() as usize];
    if chutes
        .iter()
        .enumerate()
        .any(|(i, &c)| ranks & (1 << i) != 0 && c != label)
    {
        Command::Hold
    } else {
        Command::Route(label as char)
    }
}

pub(super) fn literal(desk: &Desk<'_>, logs: &[&[(u8, bool)]], ticks: u8) -> (u8, Command) {
    let n = desk.chutes.len();
    let left = evidence(n, logs);
    if live(left) == 0 {
        return (0, Command::Inconsistent);
    }
    let head = logs[0].last().unwrap().0 as usize;
    assert!(
        logs.iter()
            .all(|log| log.last().unwrap().0 as usize == head)
    );
    let mut scans = [0; 8];
    for (g, scan) in scans[..n].iter_mut().enumerate() {
        *scan = arc(n, n / 2, g);
    }
    let legal = |from: usize, to| {
        desk.motion == Motion::Jump || [from, (from + 1) % n, (from + n - 1) % n].contains(&to)
    };
    let stop = |at, ranks, _| {
        (desk.motion != Motion::Home || at == 0) && destination(desk.chutes, ranks) != Command::Hold
    };
    // Increasing horizons minimize worst time; physical menu order breaks ties.
    for t in 0..=ticks {
        match first(left, head, t.into(), &scans[..n], 1, &legal, &stop) {
            Some(Step::Stop) => return (t, destination(desk.chutes, live(left))),
            Some(Step::Read(g)) => return (t, Command::Read(g as u8)),
            None => {}
        }
    }
    (u8::MAX, Command::Hold)
}

#[test]
fn carousel_break_after_every_reply_keeps_the_next_move_and_chute() {
    for motion in [Motion::Home, Motion::Slide, Motion::Jump] {
        for labels in [b"ABCD", b"ABBA"] {
            let desk = desk(labels, motion);
            let mut memo = HashMap::new();
            let ticks = 5;
            for bin in 0..desk.n() {
                for damage in 0..=ticks {
                    let mut log = vec![(0, reply(4, bin, 0, 0, damage))];
                    loop {
                        let left = (ticks - log.len()) as u8;
                        let state = resume(&desk, &log, left);
                        let plan = desk.solve(state, &mut memo);
                        assert_eq!(plan, literal(&desk, &[&log], left));
                        match plan.1 {
                            Command::Route(label) => {
                                assert_eq!(label as u8, labels[bin as usize]);
                                assert!(motion != Motion::Home || state.gap == 0);
                                break;
                            }
                            Command::Read(g) => log.push((g, reply(4, bin, g, log.len(), damage))),
                            other => panic!("lost a feasible route: {other:?}"),
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn carousel_gap_lie_allowance_and_home_are_independent() {
    let singleton = desk(b"ABCDEF", Motion::Slide);
    let home = desk(b"ABCDEF", Motion::Home);
    let grouped = desk(b"ABBCDE", Motion::Slide);
    for (gaps, required) in [([0, 0, 1, 1], 2), ([0, 1, 1, 0], 5)] {
        let log = gaps.map(|g| (g, true));
        let state = resume(&singleton, &log, 3);
        assert_eq!(state.support, (6, 6));
        for desk in [&singleton, &home, &grouped] {
            let actual = desk.solve(state, &mut HashMap::new());
            assert_eq!(actual, literal(desk, &[&log], 3));
        }
        assert_eq!(
            singleton.solve(state, &mut HashMap::new()),
            (3, Command::Read(required))
        );
        assert_eq!(home.solve(state, &mut HashMap::new()).1, Command::Hold);
        assert_eq!(
            grouped.solve(state, &mut HashMap::new()),
            (0, Command::Route('B'))
        );
    }
    let four = desk(b"ABCD", Motion::Slide);
    for (middle, clean, next) in [(true, 3, Command::Hold), (false, 0, Command::Read(1))] {
        let log = [(0, true), (0, middle), (0, true)];
        let state = resume(&four, &log, 1);
        assert_eq!(state.support, (3, clean));
        assert_eq!(four.solve(state, &mut HashMap::new()).1, next);
        assert_eq!(literal(&four, &[&log], 1).1, next);
    }
    let log = [(0, true), (0, false), (0, true), (0, false)];
    let impossible = resume(&four, &log, 3);
    assert_eq!(literal(&four, &[&log], 3), (0, Command::Inconsistent));
    assert_eq!(
        four.solve(impossible, &mut HashMap::new()).1,
        Command::Inconsistent
    );
}

#[test]
fn carousel_prices_checkpoint_and_rejects_bad_journals() {
    let desk = desk(b"ABCDEF", Motion::Slide);
    let [short, masks, _] = send(&desk, 3, &[(0, true)]).unwrap();
    assert!(short.len() < masks.len());
    let [mut full, masks, fresh] =
        send(&desk, 3, &[(0, true), (0, true), (1, true), (1, true)]).unwrap();
    assert!(masks.len() < full.len());
    assert_eq!(
        desk.solve(receive(&desk, &fresh).unwrap(), &mut HashMap::new())
            .1,
        Command::Hold
    );
    for packet in [&full, &masks, &fresh] {
        for end in 0..packet.len() {
            assert!(receive(&desk, &packet[..end]).is_err());
        }
    }
    full[1] += 1;
    assert!(receive(&desk, &full).is_err());
    full[1] -= 1;
    full[6] = 2 * 3; // Jump from gap zero to gap three.
    assert!(receive(&desk, &full).is_err());
    assert!(send(&desk, 3, &[(0, true), (3, false)]).is_err());
}
