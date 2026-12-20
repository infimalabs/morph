mod host;
mod image;

use host::{paused, scope};
use morph::search::{Cursor, Order, Pause, Probe, Step, UnchangedPrefix};

const ANY: &str = "any-gap";
const DIFFERENT: &str = "any-other-gap";
const FRONT: usize = 3;
const GAPS: usize = 2;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("save") => {
            host::save();
            save_any();
        }
        Some("resume") => {
            host::resume();
            resume_any();
        }
        _ => panic!("expected save or resume"),
    }
}

fn save_any() {
    let a = scope(5, FRONT + 1);
    for (name, unknown) in [(ANY, 2), (DIFFERENT, 1)] {
        let cursor = paused(
            Cursor::<GAPS>::new(a, Order::Any).inspect::<()>(a, FRONT, |i| {
                if i < unknown {
                    Probe::Unknown
                } else {
                    Probe::NoMatch
                }
            }),
            Pause::Budget,
        );
        let cursor = paused(
            cursor.recheck::<()>(a, 1, |_| Probe::Unknown),
            Pause::Budget,
        );
        image::save(name, a, Order::Any, &cursor);
    }
}

fn resume_any() {
    let a = scope(5, FRONT + 1);
    let full = image::open::<GAPS>(ANY, a, Order::Any);
    let other = image::open::<GAPS>(DIFFERENT, a, Order::Any);
    assert_eq!(full.position(), other.position());
    assert!(full.deferred().eq([1, 0]));
    assert!(other.deferred().eq([0]));
    let zero = paused(
        full.clone().recheck::<()>(a, 0, |_| panic!("zero budget")),
        Pause::Budget,
    );
    assert!(zero.deferred().eq([1, 0]));
    let exhausted = paused(zero.inspect::<()>(a, 1, |_| Probe::Unknown), Pause::Full);
    assert_eq!(exhausted.position(), FRONT);
    let none = paused(
        Cursor::<0>::new(a, Order::Any).inspect::<()>(a, 1, |_| Probe::Unknown),
        Pause::Full,
    );
    assert_eq!(none.position(), 0);
    for bad in [
        "5 1 4 any 3 1 1",
        "5 1 4 any 3 3",
        "5 1 4 any 5",
        "5 1 4 any 3 0 1 2",
        "5 1 4 first 3 1",
        "6 1 4 any 3 1",
    ] {
        assert!(image::decode::<GAPS>(bad, a, Order::Any).is_none());
    }
    assert!(image::decode::<GAPS>("5 1 4 first 3 1", a, Order::First).is_none());
    // In the second view, slot one (an unresolved original) and the rest
    // of the suffix are replaced. Slot zero is still the same unknown.
    let b = scope(6, a.len + 1);
    let proof = UnchangedPrefix {
        from: a,
        to: b,
        order: Order::Any,
        len: 1,
    };
    let mut changed = full.clone();
    changed.transfer(proof).unwrap();
    let direct_queue: Vec<_> = full.deferred().filter(|&i| i < proof.len).collect();
    let mut visited = Vec::new();
    let step = changed.recheck(b, GAPS, |i| {
        visited.push(i);
        if i == proof.len {
            Probe::Match(91)
        } else {
            Probe::Unknown
        }
    });
    let Step::Found(w) = step else {
        panic!("legal later witness")
    };
    assert_eq!((w.scope, w.slot, w.evidence), (b, proof.len, 91));
    assert!(
        visited
            .into_iter()
            .eq(direct_queue.into_iter().chain([proof.len]))
    );
    // Identical frontiers do not make the next decision identical. Both
    // images resolve everything else to a miss; only one still owes slot one.
    let observe = |i| {
        if i == 1 {
            Probe::Unknown
        } else {
            Probe::NoMatch
        }
    };
    assert_eq!(other.recheck::<()>(a, a.len, observe), Step::Absent(a));
    let unresolved = paused(full.recheck::<()>(a, a.len, observe), Pause::Unknown);
    assert!(unresolved.deferred().eq([1]));
    assert_eq!(
        unresolved.recheck::<()>(a, 1, |i| {
            assert_eq!(i, 1);
            Probe::NoMatch
        }),
        Step::Absent(a)
    );
    println!(
        "any: rotated image {} bytes; direct repair examines {GAPS} stored gaps; transfer retains one",
        std::fs::metadata(ANY).unwrap().len()
    );
}
