use super::exact::{PRICE, climbed, holes, waited};
use super::fickle::interval;
use super::{GOLDEN, LADDERS};

#[test]
fn acting_at_the_price_never_pays_more_than_twice_the_oracle() {
    for need in 1..=4 * PRICE {
        assert!(waited(need, PRICE) <= 2 * need.min(PRICE), "need {need}");
    }
    assert_eq!(waited(PRICE, PRICE), 2 * PRICE);
}

#[test]
fn doubling_stays_under_four_times_any_need_and_golden_does_not() {
    let worst = |at: usize| {
        let rungs = LADDERS[at].rungs(3 * 4096);
        let over = |size: u64| climbed(&rungs, size) >= 4 * size;
        (1..=4096).any(over)
    };
    assert!(!worst(4), "doubling");
    assert!(worst(GOLDEN), "golden");
}

#[test]
fn a_half_turn_revisits_two_points_forever() {
    let holes = holes((1, 2));
    assert_eq!(holes[0], 1000);
    assert_eq!(holes[999], 500 * 1000);
}

#[test]
fn slower_reviews_keep_the_reading_that_horizon_restarts_discard() {
    let replay = |end, change, next: Option<fn(usize) -> usize>, restart| {
        let (mut observed, mut published) = (false, false); // A
        let (mut boundary, mut transitions) = (2, 0);
        let mut misses = Vec::new();
        for round in 1..=end {
            if let Some(grow) = next.filter(|_| round > boundary) {
                boundary = grow(boundary);
                transitions += 1;
                if restart {
                    observed = false;
                }
                published = observed;
            }
            let prediction = if restart || next.is_none() {
                observed
            } else {
                published
            };
            let label = round < change; // B until change, then A
            if prediction != label {
                misses.push(round);
            }
            observed = label;
        }
        (misses, transitions)
    };
    let geometric = Some((|t| 2 * t) as fn(usize) -> usize);
    let faster = Some((|t| t * t) as fn(usize) -> usize);
    for (clock, restart, stationary, changed, boundaries) in [
        (geometric, true, vec![1, 3, 5, 9, 17], vec![1, 3, 5, 8], 4),
        (faster, true, vec![1, 3, 5, 17], vec![1, 3, 5, 8], 3),
        (geometric, false, vec![1, 2], vec![1, 2, 8], 4),
        (
            faster,
            false,
            vec![1, 2],
            Vec::from_iter([1, 2].into_iter().chain(8..=16)),
            3,
        ),
        (None, false, vec![1], vec![1, 8], 0),
    ] {
        assert_eq!(replay(20, 21, clock, restart), (stationary, boundaries));
        assert_eq!(replay(20, 8, clock, restart), (changed, boundaries));
    }
    assert_eq!(replay(8, 21, geometric, true), (vec![1, 3, 5], 2));
    assert_eq!(replay(9, 21, geometric, true), (vec![1, 3, 5, 9], 3));
    assert_eq!(replay(9, 9, geometric, true), (vec![1, 3, 5], 3));
    assert_eq!(replay(9, 9, geometric, false), (vec![1, 2, 9], 3));
}

fn ratio(name: &str) -> (u64, u64) {
    LADDERS.iter().find(|l| l.name == name).unwrap().ratio()
}

/// Next-size bounds at every size from the floor 16 to the ceiling `hi`.
fn moves(hi: u64, r: (u64, u64)) -> Vec<(u64, u64)> {
    (16..=hi).map(|n| interval(16, hi, n, r)).collect()
}

#[test]
fn each_recurrence_arm_moves_like_exactly_one_band_of_ratios() {
    // Bands (lower end, whether it is included, excluded upper end), then at
    // each end one size's bounds: (size, arm, end). They differ at an
    // excluded end and agree at silver's included one.
    let bands = [
        (
            "plastic",
            (37, 28),
            false,
            (4, 3),
            [(37, (27, 40), (28, 40)), (18, (16, 23), (16, 24))],
        ),
        (
            "golden",
            (29, 18),
            false,
            (34, 21),
            [(29, (17, 40), (18, 40)), (21, (16, 33), (16, 34))],
        ),
        (
            "silver",
            (19, 8),
            true,
            (39, 16),
            [(16, (16, 38), (16, 38)), (16, (16, 38), (16, 39))],
        ),
    ];
    for (name, (c, d), closed, (e, f), ends) in bands {
        let own = moves(40, ratio(name));
        // A bound switches only at n/k or k/n with denominator at most 40, so
        // every fraction with denominator at most 80 includes each switch
        // point and a mediant inside every gap between two of them.
        for b in 1..=80 {
            for a in b + 1..=3 * b {
                let inside = (a * d > c * b || closed && a * d == c * b) && a * f < e * b;
                assert_eq!(moves(40, (a, b)) == own, inside, "{name} against {a}/{b}");
            }
        }
        for ((n, arm, end), r) in ends.into_iter().zip([(c, d), (e, f)]) {
            assert_eq!(interval(16, 40, n, ratio(name)), arm, "{name} at size {n}");
            assert_eq!(interval(16, 40, n, r), end, "{r:?} at size {n}");
        }
    }
}

#[test]
fn a_larger_ceiling_first_separates_each_arm_from_its_fraction() {
    // Arm, plain fraction, first ceiling, size, reading, next sizes (arm, fraction).
    let cases = [
        ("plastic", (41, 31), 41, 41, 16, [30, 31]),
        ("golden", (21, 13), 42, 42, 16, [25, 26]),
        ("silver", (12, 5), 41, 17, 41, [41, 40]),
    ];
    for (name, plain, ceiling, n, reading, next) in cases {
        let r = ratio(name);
        for hi in 40..ceiling {
            assert_eq!(moves(hi, r), moves(hi, plain), "{name} at ceiling {hi}");
        }
        let step = |r| {
            let (min, max) = interval(16, ceiling, n, r);
            reading.clamp(min, max)
        };
        assert_eq!([step(r), step(plain)], next, "{name} at ceiling {ceiling}");
    }
}
