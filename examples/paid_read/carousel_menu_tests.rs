use super::*;

fn literal_reply(bin: u8, gap: u8, n: u8) -> bool {
    (0..n / 2).any(|offset| (gap + offset) % n == bin)
}

fn mismatch(bin: u8, log: &[(u8, bool)], n: u8) -> usize {
    log.iter()
        .filter(|&&(g, yes)| literal_reply(bin, g, n) != yes)
        .count()
}

fn literal(logs: &[&[(u8, bool)]], chutes: &[u8], left: u8) -> Command {
    let n = chutes.len() as u8;
    let route = |extra: Option<(u8, bool)>| {
        let mut bins = (0..n).filter(|&bin| {
            logs.iter().any(|log| {
                mismatch(bin, log, n)
                    + extra.map_or(0, |(gap, yes)| {
                        usize::from(literal_reply(bin, gap, n) != yes)
                    })
                    <= 1
            })
        });
        let Some(first) = bins.next() else {
            return Command::Inconsistent;
        };
        let destination = chutes[usize::from(first)];
        if bins.all(|b| chutes[usize::from(b)] == destination) {
            Command::Route(destination as char)
        } else {
            Command::Hold
        }
    };
    let zero = route(None);
    if zero != Command::Hold || left == 0 {
        return zero;
    }
    [0, 1, n - 1]
        .into_iter()
        .find(|&gap| {
            [false, true]
                .into_iter()
                .all(|answer| route(Some((gap, answer))) != Command::Hold)
        })
        .map_or(Command::Hold, Command::Read)
}

fn members(set: usize, logs: &[[(u8, bool); 4]]) -> Vec<&[(u8, bool)]> {
    logs.iter()
        .enumerate()
        .filter_map(|(i, log)| (set & (1 << i) != 0).then_some(log.as_slice()))
        .collect()
}

fn feasible(set: usize) -> bool {
    let logs = members(set, &LOGS);
    MAPS.iter()
        .all(|map| literal(&logs, map, TICKS) != Command::Hold)
}

#[test]
fn carousel_menu_partition_is_minimal_and_not_a_pairwise_test() {
    let states = options();
    let best = best_partition(&states);
    assert_eq!(best.len(), 2);
    let bound = (1usize..=LOGS.len()).find(|&labels| {
        (0..labels.pow(LOGS.len() as u32)).any(|mut decoder| {
            let mut groups = [0; LOGS.len()];
            for i in 0..LOGS.len() {
                groups[decoder % labels] |= 1 << i;
                decoder /= labels;
            }
            groups.into_iter().all(feasible)
        })
    });
    assert_eq!(bound, Some(best.len()));
    for set in 1..MEMBERS {
        assert_eq!(can_finish(join(&states, set)), feasible(set));
    }
    assert!(
        best_partition(&states[..2])
            .iter()
            .all(|s| s.count_ones() == 1)
    );

    let logs = [
        LOGS[2],
        [(0, true), (0, false), (1, true), (0, true)],
        [(0, false), (0, true), (1, true), (0, false)],
    ];
    let singleton = logs.each_ref().map(|l| literal(&[l], SPLIT, 1));
    assert_eq!(
        singleton,
        [
            Command::Route('A'),
            Command::Route('B'),
            Command::Route('C')
        ]
    );
    for pair in [3, 5, 6] {
        assert!(matches!(
            literal(&members(pair, &logs), SPLIT, 1),
            Command::Read(_)
        ));
    }
    assert_eq!(literal(&members(7, &logs), SPLIT, 1), Command::Hold);
}

#[test]
fn carousel_menu_restarts_before_receiving_the_destination() {
    let starts = options();
    let classes = best_partition(&starts);
    let old = desk(OLD);
    assert_eq!(
        starts.map(|s| old.solve(s, &mut HashMap::new()).1),
        [Command::Route('A'); 3]
    );
    assert_eq!(
        starts.map(|s| desk(SPLIT).solve(s, &mut HashMap::new()).1),
        [Command::Read(1), Command::Read(0), Command::Route('A')]
    );
    for (i, log) in LOGS.iter().enumerate() {
        let [journal, masks, _] = frame::send(&old, TICKS, log).unwrap();
        let packet = seal(&classes, i, &masks);
        let restarted = from_label(&starts, &classes, &packet, EPOCH).unwrap();
        assert_eq!(frame::receive(&old, &journal).unwrap(), starts[i]);
        let selected = members(classes[usize::from(packet[5])], &LOGS);
        for map in MAPS {
            let desk = desk(map);
            assert_eq!(
                desk.solve(restarted, &mut HashMap::new()).1,
                literal(&selected, map, TICKS)
            );
            let stats = replay::replay(&desk, Some(restarted), log, false);
            let direct = replay::replay(&desk, Some(starts[i]), log, false);
            assert_eq!(stats.routed, direct.routed);
            assert_eq!(stats.held, 0);
            let refused = replay::replay(&desk, None, log, false);
            if map != OLD {
                assert_eq!(refused.held, stats.routed);
                assert_eq!((refused.routed, refused.moves, refused.parked), (0, 0, 0));
            } else {
                assert_eq!(refused.routed, stats.routed);
            }
        }
        assert!(from_label(&starts, &classes, &packet, EPOCH + 1).is_err());
        for field in 2..5 {
            let mut wrong = packet;
            wrong[field] += 1;
            assert!(from_label(&starts, &classes, &wrong, EPOCH).is_err());
        }
    }
    assert!(map("new map").is_err());
}

#[test]
fn carousel_menu_payload_saving_can_disappear_in_link_bytes() {
    let states = options();
    let classes = best_partition(&states);
    let frames = LOGS.map(|log| frame::send(&desk(OLD), TICKS, &log).unwrap());
    let labels = std::array::from_fn(|i| {
        let old = &frames[i][1];
        let label = seal(&classes, i, old);
        assert_eq!(label.len(), old[..5].len() + 1);
        label[5]
    });
    let raw = states.map(|s| (s.support.0 | (s.support.1 << 4)) as u8);
    let mut header = frames[0][1][..5].to_vec();
    header[0] = b'K';
    let packed = replay::block(&header, labels, 1);
    header[0] = b'N';
    let unpacked = replay::block(&header, raw, 8);
    assert_eq!(packed.len(), 7);
    assert_eq!(unpacked.len(), 9);
    for (i, label) in labels.into_iter().enumerate() {
        assert_eq!((packed[6] >> i) & 1, label);
        assert_eq!(unpacked[6 + i], raw[i]);
    }
}
