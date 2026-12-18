use super::frame::{receive, reply, send};
use super::*;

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

// Recount contradictions from the entire journal at each node. No mask,
// transition table or memoization. An impossible answer needs no action.
fn literal(desk: &Desk<'_>, log: &mut Vec<(u8, bool)>, left: u8) -> (u8, Command) {
    let mut bins = (0..desk.n()).filter(|&bin| {
        log.iter()
            .filter(|&&(g, y)| ((bin + desk.n() - g) % desk.n() < desk.n() / 2) != y)
            .count()
            <= 1
    });
    let Some(bin) = bins.next() else {
        return (0, Command::Inconsistent);
    };
    let label = desk.chutes[bin as usize];
    let head = log.last().unwrap().0;
    if (desk.motion != Motion::Home || head == 0) && bins.all(|b| desk.chutes[b as usize] == label)
    {
        return (0, Command::Route(label as char));
    }
    if left == 0 {
        return (u8::MAX, Command::Hold);
    }
    let n = desk.n();
    let nearby = [head, (head + 1) % n, (head + n - 1) % n];
    (0..n)
        .filter(|g| desk.motion == Motion::Jump || nearby.contains(g))
        .filter_map(|gap| {
            let costs = [true, false].map(|yes| {
                log.push((gap, yes));
                let result = literal(desk, log, left - 1).0;
                log.pop();
                result
            });
            costs[0].max(costs[1]).checked_add(1).map(|t| (t, gap))
        })
        .min()
        .map_or((u8::MAX, Command::Hold), |(t, g)| (t, Command::Read(g)))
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
                        assert_eq!(plan, literal(&desk, &mut log, left));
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
            assert_eq!(actual, literal(desk, &mut log.to_vec(), 3));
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
        assert_eq!(literal(&four, &mut log.to_vec(), 1).1, next);
    }
    let impossible = resume(&four, &[(0, true), (0, false), (0, true), (0, false)], 3);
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
