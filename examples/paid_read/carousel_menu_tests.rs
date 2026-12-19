use super::*;
use crate::carousel::tests::{destination, evidence};
use crate::ring_oracle::{arc, live, receive, wins};

fn literal(logs: &[&[(u8, bool)]], chutes: &[u8], left: u8) -> Command {
    crate::carousel::tests::literal(&desk(chutes), logs, left).1
}

#[test]
fn carousel_menu_public_half_counts_ranks_not_private_damage_paths() {
    let clean = [
        (0, true),
        (3, true),
        (3, true),
        (3, true),
        (0, true),
        (0, true),
    ];
    let mut damaged = clean;
    damaged[1].1 = false;
    let label = evidence(4, &[&damaged, &clean]);
    assert_eq!(label, [1, -1, -1, -1, -1, -1, -1, -1]);
    assert!(!wins(label, 3, 0, 2, &[]));
    assert!(wins(evidence(4, &[&[(0, true); 3]]), 3, 0, 2, &[]));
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
fn carousel_menu_fastest_requires_three_labels() {
    let optimum = |set| {
        let logs = members(set, &LOGS);
        let left = evidence(SPLIT.len(), &logs);
        let safe = [0, 1, 3].map(|gap| {
            [false, true].into_iter().all(|bit| {
                let next = receive(left, arc(4, 2, gap), bit);
                destination(SPLIT, live(next)) != Command::Hold
            })
        });
        (destination(SPLIT, live(left)), safe)
    };
    assert_eq!(optimum(1), (Command::Hold, [false, true, true]));
    assert_eq!(optimum(2), (Command::Hold, [true, false, false]));
    assert_eq!(optimum(3), (Command::Hold, [false; 3]));
    assert_eq!(optimum(4).0, Command::Route('A'));
    for pair in [5, 6] {
        assert_eq!(optimum(pair).0, Command::Hold);
    }
    for (state, log) in options().into_iter().zip(&LOGS) {
        for map in MAPS {
            let desk = desk(map);
            assert_eq!(
                desk.solve(state, &mut HashMap::new()).1,
                literal(&[log], map, TICKS)
            );
        }
    }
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
            if i == 2 && map == SPLIT {
                assert_eq!(stats.moves + stats.parked, stats.routed);
                assert_eq!(direct.moves + direct.parked, 0);
            }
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
    let relaxed = best_partition(&states);
    let [_, masks, _] = frame::send(&desk(OLD), TICKS, &LOGS[0]).unwrap();
    let raw = states.map(|s| (s.support.0 | (s.support.1 << 4)) as u8);
    for (classes, width) in [(&relaxed[..], 1), (&[1, 2, 4], 2)] {
        let frames = std::array::from_fn(|i| seal(classes, i, &masks));
        let packed = replay::block(&frames[0], frames.map(|f| f[5]), width);
        assert_eq!(packed.len(), 7);
        assert_eq!(packed[..6], [b'K', EPOCH, 0, TICKS, 4, 3]);
        for (i, frame) in frames.iter().enumerate() {
            let code = (packed[6] >> (i as u32 * width)) & ((1 << width) - 1);
            assert_eq!(code, frame[5]);
        }
    }
    let mut header = masks;
    header[0] = b'N';
    let unpacked = replay::block(&header, raw, 8);
    assert_eq!(unpacked.len(), 9);
    assert_eq!(unpacked[6..], raw);
}
