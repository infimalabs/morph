use super::policy::*;
use std::collections::BinaryHeap;

pub const CAP: usize = 32;
pub const HORIZONS: [u32; 3] = [1024, 32768, 1_000_000];

// Calibration pass over metadata only. No payloads and no truncation of ties. The fixed
// dial used for this horizon is known before the corresponding arrival stream starts.
pub(super) fn calibrated(t: u32, pos: impl Fn(u32) -> u64) -> Option<(Cover, u128)> {
    let mut best = BinaryHeap::with_capacity(CAP + 1);
    for id in 0..t {
        let key = (u128::from(t - id) * u128::from(pos(id)), id);
        if best.len() < CAP + 1 {
            best.push(key);
        } else if key < *best.peek().unwrap() {
            *best.peek_mut().unwrap() = key;
        }
    }
    let next = best.pop().unwrap().0;
    let threshold = best.peek().unwrap().0;
    if threshold == next {
        return None; // No threshold retains exactly CAP items without breaking a tie.
    }
    let mut ids = best.into_vec();
    ids.sort_unstable_by_key(|&(_, id)| id);
    Some((cover(t, ids.into_iter().rev().map(|(_, id)| id)), threshold))
}

fn row(t: u32, name: &str, c: &Cover) {
    assert_eq!(c.count, CAP);
    let best = c.worst.minimum(c.oldest);
    println!(
        "  {name:14} {:2}  oldest {:7}/{t}  worst covered {:7}/{:<7} = {:8.4}  full {}  minimum {}  extra {}",
        c.count,
        c.oldest,
        c.worst.0,
        c.worst.1,
        c.worst.value(),
        if c.oldest == t { "finite" } else { "infinite" },
        best,
        c.count - best
    );
}

pub fn matched(t: u32, greedy: &Greedy) {
    println!(
        "\nEqual count at tick {t}; offline minimum for full history at factor 4/3: {}",
        Factor(4, 3).minimum(t)
    );
    for (name, pos) in [
        ("golden", golden as Position),
        ("bit reversal", reversed),
        ("seeded random", random),
    ] {
        let (c, theta) = calibrated(t, pos).expect("distinct cutoff on the matched fixture");
        row(t, name, &c);
        println!("    fixed dial {theta}/2^64 (calibrated for this snapshot, not an online cap)");
        if t == HORIZONS[0] && name == "golden" {
            let mut small = Greedy::new(28);
            for tick in 1..=t {
                small.tick(tick);
            }
            let s = small.coverage(t);
            assert!(s.worst.cmp(c.worst).is_lt());
            println!(
                "    losing case: greedy with {} checkpoints reaches {}/{}, tighter than golden with {CAP}",
                s.count, s.worst.0, s.worst.1
            );
        }
    }
    row(t, "newest", &cover(t, (t - CAP as u32..t).rev()));
    let k = (t / CAP as u32) as usize;
    row(t, "every k-th", &cover(t, (0..t).step_by(k).rev()));
    println!("    stride {k}, starting at ID zero");
    row(t, "least loss", &greedy.coverage(t));
}
