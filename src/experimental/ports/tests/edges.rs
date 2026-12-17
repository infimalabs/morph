use super::*;
use Change::{Held, Jump, Refused, Unknown};

// Distinct laws: a level, a quarter wave and a sixth wave. A new
// level on a wave changes its law without changing the old forecast.
fn step(at: [usize; 3], size: [i64; 3]) -> Edges {
    let ports = [0, 1, 2].map(|p| {
        (0..64)
            .map(|t| {
                [7, wave4(t as i64), wave6(t as i64)][p] + if t >= at[p] { size[p] } else { 0 }
            })
            .collect::<Vec<_>>()
    });
    read(
        &refs(&ports),
        Limits {
            order: 3,
            delay: 1,
            stride: 1,
            readmit: false,
        },
    )
    .unwrap()
    .edges
}

#[test]
fn one_edge_keeps_changed_and_continuing_stretches_separate() {
    let log = step([30; 3], [2, -3, 0]);
    assert!(log.clock.is_empty());
    let [edge] = log.events.as_slice() else {
        panic!("{log:?}")
    };
    assert_eq!(edge.at, 30);
    for (p, jump) in [2, -3].into_iter().enumerate() {
        assert_eq!(
            edge.ports[p],
            Boundary {
                ended: Some(0),
                started: Some(1),
                change: Jump(jump)
            }
        );
    }
    assert_eq!(
        edge.ports[2],
        Boundary {
            ended: None,
            started: None,
            change: Held(0)
        }
    );
    assert!(edge.same_shape(&step([31; 3], [-4, 6, 0]).events[0]));
    assert!(!edge.same_shape(&step([31; 3], [4, 6, 0]).events[0]));
    let all = step([30; 3], [2, -3, 4]);
    assert_eq!(all.events.len(), 1);
    assert_eq!(all.events[0].ports[2].change, Jump(4));
    assert!(!edge.same_shape(&all.events[0]));
    let staggered = step([29, 30, 31], [2, -3, 4]);
    assert_eq!(staggered.events.len(), 3);
    for (p, e) in staggered.events.iter().enumerate() {
        assert_eq!(e.at, 29 + p as i64);
        assert_eq!(e.ports[p].change, Jump([2, -3, 4][p]));
        assert_eq!(
            e.ports
                .iter()
                .filter(|p| matches!(p.change, Held(_)))
                .count(),
            2
        );
    }
}

#[test]
fn a_delayed_copy_has_one_edge_in_either_order() {
    let signal = |t: i64| wave4(t) * if t < 28 { 1 } else { 3 };
    let a = (0..64).map(signal).collect::<Vec<_>>();
    let b = (-2..62).map(signal).collect::<Vec<_>>();
    for (pair, offsets) in [([&a[..], &b[..]], [0, 2]), ([&b[..], &a[..]], [2, 0])] {
        let log = read(&pair, LIMITS).unwrap().edges;
        assert_eq!(log.delays, offsets.map(Some));
        assert_eq!(log.events.len(), 1);
        assert_eq!(log.events[0].at, 28);
        assert!(log.events[0].ports.iter().all(|p| p.change == Jump(2)));
    }
    // Without the gain change several offsets agree. Do not pick a phase.
    let tied = read(&[&a[..26], &b[..26]], LIMITS).unwrap();
    assert_eq!(tied.edges.delays, [None, None]);
}

#[test]
fn repeated_steps_teach_the_clock_without_crossing_a_reset() {
    let a = (0..240).map(|t| 1 + t / 20).collect::<Vec<_>>();
    let b = (0..240)
        .map(|t| wave4(t) - 3 * (t / 20))
        .collect::<Vec<_>>();
    let log = read(&[&a, &b], Limits { order: 3, ..LIMITS })
        .unwrap()
        .edges;
    assert_eq!(log.events.len(), 11);
    assert_eq!(log.clock.len(), 1);
    let clock = &log.clock[0];
    assert_eq!((clock.start, clock.end), (0, 11));
    assert_eq!(clock.law, [1, -2, 1]);
    for (i, event) in log.events.iter().enumerate() {
        assert_eq!(event.at, 20 * (i as i64 + 1));
        assert!(event.same_shape(&log.events[0]));
    }
}

#[test]
fn a_refused_start_is_not_a_jump_and_noise_is_not_a_hold() {
    // Constant mod PRIME; exact inference exhausts the word at tick 20.
    let mut hard = vec![7; 20];
    hard.extend(
        [-4, 0, -1, 0, 3, -1, -3, -2, 0, -4, 2, 2, 3, -1, -3, -4, -3]
            .map(|n| n * PRIME as i64 + 17),
    );
    let mut noise = vec![7; 20];
    noise.extend((0..17).map(|t| (crate::turn::golden(91 + t * t) >> 32) as i64));
    let mut rising = noise.clone();
    rising[..20].copy_from_slice(&noise[1..21]);
    rising[20..].fill(9);
    let reading = read(&[&hard, &noise, &rising], Limits { delay: 0, ..LIMITS }).unwrap();
    assert_eq!(reading.refused[0], 1);
    let edge = reading.edges.events.iter().find(|e| e.at == 20).unwrap();
    assert_eq!(edge.ports[0].change, Refused);
    assert_eq!(
        edge.ports[1],
        Boundary {
            ended: Some(0),
            started: None,
            change: Jump(i128::from(noise[20]) - 7)
        }
    );
    assert_eq!(edge.ports[2].change, Unknown);
    assert_eq!(edge.ports[2].started, Some(1));
}
