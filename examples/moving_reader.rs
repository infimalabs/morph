//! BRIDGE.SPLIT and BRIDGE.TAGS: changing the unitless observable, not the units.
use morph::experimental::bridge::{Change, Order, Reading, Refusal, separate};
use morph::experimental::frame::{
    BallRead,
    FrameStep::{PaddedGolden, Plastic},
};

#[cfg(test)]
#[path = "moving_reader/cutover.rs"]
mod cutover;

#[cfg(test)]
#[path = "moving_reader/products.rs"]
mod products;

#[path = "moving_reader/repair.rs"]
mod repair;

fn corner(state: u64, reader: u64, ticks: i64) -> Reading {
    Reading {
        state,
        reader,
        unit: 1,
        ticks,
    }
}

// Small exact fixtures. Each corner uses the original state or reader, not a forecast.
fn score(x: [i64; 3], f: [i64; 3]) -> i64 {
    x[0] * f[0] + x[1] * f[1] + x[2] * f[2]
}

fn window(x: [i64; 3], f: [i64; 3]) -> [i64; 3] {
    [
        score(x, Plastic.reader(f).unwrap()),
        score(x, f),
        score(Plastic.vector(x).unwrap(), f),
    ]
}

fn plastic_meeting() {
    let (x, f) = ([1, 2, 5], [1, 0, 0]);
    let saved @ [reader, now, state] = window(x, f);
    let (old, new) = (corner(0, 0, now), corner(1, 1, now));
    for (order, mid, expected) in [
        (Order::ReaderFirst, corner(0, 1, reader), -3),
        (Order::StateFirst, corner(1, 0, state), 1),
    ] {
        assert_eq!(separate(old, new, None, order), Err(Refusal::Ambiguous));
        let split = separate(old, new, Some(mid), order).unwrap();
        assert_eq!(split.state, expected);
        assert_eq!(split.reader, -expected);
        println!(
            "plastic {order:?}: {now} -> {} -> {now}; {split:?}",
            mid.ticks
        );
    }

    // The middle-coordinate reader on the window agrees at every plastic lag.
    // But moving the state alone by padded golden separates these two histories.
    let middle = [0, 1, 0];
    assert_eq!(window(saved, middle), saved);
    let switched = |x, f| score(PaddedGolden.vector(x).unwrap(), f);
    let answers = [switched(x, f), switched(saved, middle)];
    assert_eq!(answers, [2, 5]);
    assert!(answers.iter().all(|&s| s >= 2));
    assert_eq!(answers.map(|s| s >= 5), [false, true]);
    assert!(!answers.iter().any(|s| (3..=4).contains(s)));
    println!("same plastic window {saved:?}; after a golden state tick: {answers:?}");
    repair::run(saved);
}

#[test]
fn plastic_window_follows_either_clock_but_not_every_switch() {
    plastic_meeting();
    // Same current and state-first scores; a reader tick distinguishes them.
    assert_eq!(window([1, 2, 0], [1, 0, 0]), [-1, 1, 2]);
    assert_eq!(window([1, 2, 5], [1, 0, 0]), [4, 1, 2]);

    // Check each intermediate corner against both original triples. The nine
    // basis pairs span all bilinear readings; include a mixed signed example.
    let inputs = [[1, 0, 0], [0, 1, 0], [0, 0, 1], [2, -3, 1]];
    for start in inputs {
        for mut f in inputs {
            let mut x = start;
            let mut saved = window(x, f);
            for (step_state, ticks) in [(false, 8), (true, 16), (false, 8)] {
                for _ in 0..ticks {
                    if step_state {
                        x = Plastic.vector(x).unwrap();
                        saved = Plastic.vector(saved).unwrap();
                    } else {
                        f = Plastic.reader(f).unwrap();
                        saved = Plastic.undo_vector(saved).unwrap();
                    }
                    assert_eq!(saved, window(x, f));
                }
            }
        }
    }
}

#[test]
fn plastic_window_cannot_certify_a_checked_coordinate_step() {
    let max = i64::MAX;
    let pair = [max, 1, 0, 1, 0, 0];
    // A common shift leaves every relative score alone, but not the headroom.
    let earlier = Plastic.undo_pair(pair).unwrap();
    let [a, b, c, u, v, w] = earlier;
    let saved = window([a, b, c], [u, v, w]);
    assert_eq!(saved, [-max, max, 1]);
    assert_eq!(Plastic.vector(saved), Some([max, 1, 0]));
    assert_eq!(Plastic.pair(earlier), Some(pair));
    assert_eq!(Plastic.pair(pair), None);
}

fn main() {
    let (old, new) = (corner(1, 10, 1), corner(2, 20, 1));
    // r0 reads x; r1 reads y. Both endpoints read 1, but the old state
    // could be (1,0) or (1,1). Buying the old y gives different splits.
    for (cross, expected) in [(0, 1), (1, 0)] {
        let mid = corner(1, 20, cross);
        let split = separate(old, new, Some(mid), Order::ReaderFirst).unwrap();
        assert_eq!(
            split,
            Change {
                state: expected,
                reader: -expected
            }
        );
        println!("endpoints 1 -> 1; old y={cross}: {split:?}");
    }
    assert_eq!(
        separate(old, new, None, Order::ReaderFirst),
        Err(Refusal::Ambiguous)
    );
    let mid = corner(1, 20, 0);
    for (bad, reason) in [
        (Reading { state: 2, ..mid }, Refusal::WrongCorner),
        (Reading { reader: 10, ..mid }, Refusal::WrongCorner),
        (Reading { unit: 2, ..mid }, Refusal::DifferentUnits),
    ] {
        assert_eq!(
            separate(old, new, Some(bad), Order::ReaderFirst),
            Err(reason)
        );
    }
    assert_eq!(
        separate(old, Reading { unit: 2, ..new }, None, Order::StateFirst),
        Err(Refusal::DifferentUnits)
    );
    assert_eq!(
        separate(old, Reading { ticks: 0, ..old }, None, Order::StateFirst),
        Err(Refusal::Inconsistent)
    );
    let read_ticks = |value| Reading::from_f64_ticks(1, 10, 1, value);
    let limit = 1_i64 << 53;
    for sign in [-1, 1] {
        let inside = sign * (limit - 1);
        assert_eq!(read_ticks(inside as f64), Ok(corner(1, 10, inside)));
        let edge = (sign * limit) as f64;
        let rounded = (sign * (limit + 1)) as f64;
        assert_eq!(rounded, edge);
        assert_eq!(read_ticks(edge), Err(Refusal::Precision));
        assert_eq!(read_ticks(rounded), Err(Refusal::Precision));
    }
    for value in [0.5, f64::NAN] {
        assert_eq!(read_ticks(value), Err(Refusal::Precision));
    }
    // With a held reader there is no extra acquisition, even for extreme signed counts.
    let held = separate(
        corner(1, 10, i64::MIN),
        corner(2, 10, i64::MAX),
        None,
        Order::StateFirst,
    )
    .unwrap();
    assert_eq!(
        held,
        Change {
            state: i128::from(u64::MAX),
            reader: 0
        }
    );

    // Nonlinear: ask for fractions of the inside, in exact sixty-fourths.
    let a = BallRead::from_disk(0.75).unwrap();
    let b = BallRead::from_disk(0.9375).unwrap();
    let read = |s, r, f| Reading::from_f64_ticks(s, r, 64, 64.0 * f).unwrap();
    let (old, new) = (read(1, 0, a.skin), read(2, 1, b.bulk));
    let under_bulk = separate(old, new, Some(read(1, 1, a.bulk)), Order::ReaderFirst).unwrap();
    let under_skin = separate(old, new, Some(read(2, 0, b.skin)), Order::StateFirst).unwrap();
    assert_eq!(
        under_bulk,
        Change {
            state: 7,
            reader: 24
        }
    );
    assert_eq!(
        under_skin,
        Change {
            state: 16,
            reader: 15
        }
    );
    println!("same change of 31/64: bulk first {under_bulk:?}, skin first {under_skin:?}");
    plastic_meeting();
}
