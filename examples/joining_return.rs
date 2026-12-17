//! Run with `cargo run --locked --features experimental --example joining_return`.
use morph::experimental::joining::{tap::Direction, *};

#[path = "joining_return/counts.rs"]
mod counts;
#[path = "joining_return/history.rs"]
mod history;
#[path = "joining_return/launch_cost.rs"]
mod launch_cost;
#[path = "joining_return/order.rs"]
mod order;
#[path = "joining_return/peek.rs"]
mod peek;
#[path = "joining_return/pulse_trees.rs"]
mod pulse_trees;
#[path = "joining_return/register_walk.rs"]
mod register_walk;
#[cfg(test)]
#[path = "joining_return/rewrite.rs"]
mod rewrite;
#[cfg(test)]
#[path = "support/rewrite.rs"]
mod signed;
#[path = "joining_return/super_ratio.rs"]
mod super_ratio;

// Wire format for this example only: epoch (8), availability (1), five i64 ports (40).
// The scoring target never appears in the receiver's record.
const EPOCH: u64 = 17;

fn replay(dir: Direction, ordinary: bool, fault: bool) {
    let mut tape = [0_i64; 38];
    tape[..3].copy_from_slice(&[-5, 2, -3]);
    for t in 3..tape.len() {
        tape[t] = tape[t - 2] + tape[t - 3] + i64::from(fault && t == 21);
    }
    let next = dir == Direction::Next;
    let first_frame = if next { 5 } else { 6 }; // ticks start at one
    let (mut ok, mut wrong, mut refused) = (0, 0, first_frame - 1);
    let (mut header, mut words, mut writes, mut first_answer) = (0, 0, 0, None);
    let mut frame = [0_u8; 49]; // one record retained, overwritten on publication
    for k in 0..32 {
        let tick = first_frame + k;
        let epoch = EPOCH + u64::from(fault && k == 31);
        frame[..8].copy_from_slice(&epoch.to_le_bytes());
        frame[8] = k as u8; // all availability masks, including no ports
        for (i, port) in frame[9..].chunks_exact_mut(8).enumerate() {
            let at = if next { k + 4 - i } else { k + 1 + i };
            port.copy_from_slice(&tape[at].to_le_bytes());
        }
        writes += frame.len();
        let epoch = u64::from_le_bytes(frame[..8].try_into().unwrap());
        header += 8;
        if epoch != EPOCH {
            refused += 1;
            continue;
        }
        let mask = frame[8];
        header += 1;
        let mut seen = 0;
        let mut get = |i: usize| {
            assert!(mask & (1 << i) != 0 && seen & (1 << i) == 0);
            seen |= 1 << i;
            words += 1;
            let start = 9 + i * 8;
            i64::from_le_bytes(frame[start..start + 8].try_into().unwrap())
        };
        let value = if ordinary {
            let pairs = if next {
                [(1, 2), (0, 4)]
            } else {
                [(2, 0), (4, 3)]
            };
            pairs
                .into_iter()
                .find(|&(i, j)| mask & (1 << i) != 0 && mask & (1 << j) != 0)
                .and_then(|(i, j)| {
                    let a = get(i);
                    let b = get(j);
                    if next {
                        a.checked_add(b)
                    } else {
                        a.checked_sub(b)
                    }
                })
        } else {
            dir.route(mask).and_then(|r| r.read(get))
        };
        match value {
            None => refused += 1,
            Some(v) => {
                first_answer.get_or_insert(tick);
                if v == tape[if next { k + 5 } else { k }] {
                    ok += 1;
                } else {
                    wrong += 1;
                }
            }
        }
    }
    if !fault {
        assert_eq!((ok, wrong), (14, 0));
    }
    println!(
        "{dir:?} {} innovation/stale={fault}: correct={ok} refused={refused} wrong={wrong} first-frame/answer={first_frame}/{} header/payload-read={header}/{} frame-retained={} source-bytes-written={writes} same-frame-rereads=0 reader-writes=0",
        if ordinary { "ordinary" } else { "route" },
        first_answer.unwrap(),
        8 * words,
        frame.len()
    );
}

// Receipt is tied to a named stream generation AND its place on that stream.
fn restore_at(
    here: (u64, u64),
    entry: (u64, u64),
    live: [i64; 3],
    residue: [i64; 2],
) -> Option<[i64; 5]> {
    if here != entry {
        return None;
    }
    restore(live, residue)
}

fn detour() {
    let start = [2, 1, 2, 2, 3];
    let entry = (EPOCH, 1);
    let mut published = [0; 4]; // write each observation once; the model cannot retract it
    for events in published.chunks_exact_mut(2) {
        let (mut live, receipt) = park(start).unwrap();
        let private = short_next(live).unwrap(); // discard the candidate without publishing it
        assert_eq!((live, private), ([2, 2, 3], [2, 3, 4]));
        let mut long = start;
        for _ in 0..12 {
            live = short_next(live).unwrap();
            long = long_next(long).unwrap();
        }
        let forecast = short_next(live).unwrap()[2];
        events[0] = forecast;
        assert_eq!(restore_at((EPOCH, 13), entry, live, receipt), None);
        let switched = long_next(restore(live, receipt).unwrap()).unwrap()[4]; // new model, not undo
        let continued = long_next(long).unwrap()[4];
        assert_eq!((forecast, switched, continued), (114, 115, 129));
        for _ in 0..12 {
            live = short_prev(live).unwrap();
        }
        assert_eq!(restore_at((EPOCH + 1, 1), entry, live, receipt), None);
        assert_eq!(restore_at(entry, entry, live, receipt), Some(start));
        assert_eq!(long_prev(long_next(start).unwrap()), Some(start));
        events[1] = continued; // compensate with a second event, not an overwrite
    }
    assert_eq!(published, [114, 129, 114, 129]);
    let low = [-1, 1, 0, i64::MIN, 0];
    let high = [0, i64::MAX, -1, 0, i64::MAX];
    for w in [low, high] {
        assert_eq!(park(w).and_then(|(s, r)| restore(s, r)), Some(w));
    }
    assert_eq!(short_next([i64::MAX, 1, 0]), None);
    assert_eq!(short_prev([1, 0, i64::MIN]), None);
    println!(
        "two exact detour returns; latest-triple/continued forecasts 115/129; external words {published:?}; per receipt 24 live + 16 parked + 16 tag bytes, no unrelated record writes"
    );
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--peek") => peek::report(),
        Some("--inverse") => peek::inverse::report(),
        Some("--order") => order::report(),
        Some("--register-walk") => register_walk::report(),
        Some("--counts") => counts::report(args),
        Some("--launch-cost") => launch_cost::report(),
        Some("--split-histories") => history::report(),
        Some("--super-ratio") => super_ratio::report(),
        Some(mode) => return Err(format!("unknown joining_return mode: {mode}")),
        None => {
            detour();
            for dir in [Direction::Next, Direction::Previous] {
                for fault in [false, true] {
                    for ordinary in [false, true] {
                        replay(dir, ordinary, fault);
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod two_ports {
    /// Ports as linear forms in the seeds (a, b, c) of the six-tuple
    /// (a, b, c, a+b, b+c, a+b+c), nearest port first, with the target.
    fn ports(next: bool) -> ([[i64; 3]; 5], [i64; 3]) {
        let tuple = [
            [1, 0, 0],
            [0, 1, 0],
            [0, 0, 1],
            [1, 1, 0],
            [0, 1, 1],
            [1, 1, 1],
        ];
        if next {
            (std::array::from_fn(|i| tuple[4 - i]), tuple[5])
        } else {
            (std::array::from_fn(|i| tuple[i + 1]), tuple[0])
        }
    }

    /// Rational (α, β) with α·pᵢ + β·pⱼ equal to the target on every history.
    fn solve(p: [i64; 3], q: [i64; 3], target: [i64; 3]) -> Option<(f64, f64)> {
        let rows = [(0, 1), (0, 2), (1, 2)];
        let (r, s) = rows
            .into_iter()
            .find(|&(r, s)| p[r] * q[s] - p[s] * q[r] != 0)?;
        let det = p[r] * q[s] - p[s] * q[r];
        let alpha = target[r] * q[s] - target[s] * q[r];
        let beta = p[r] * target[s] - p[s] * target[r];
        // Accept only if the third coordinate also matches, exactly.
        (0..3)
            .all(|k| alpha * p[k] + beta * q[k] == det * target[k])
            .then(|| (alpha as f64 / det as f64, beta as f64 / det as f64))
    }

    #[test]
    fn only_the_two_documented_port_pairs_solve_each_direction() {
        for (next, expected) in [
            (true, [((0, 4), (1.0, 1.0)), ((1, 2), (1.0, 1.0))]),
            (false, [((0, 2), (-1.0, 1.0)), ((3, 4), (-1.0, 1.0))]),
        ] {
            let (p, target) = ports(next);
            let mut found = Vec::new();
            for i in 0..5 {
                for j in i + 1..5 {
                    if let Some(weights) = solve(p[i], p[j], target) {
                        found.push(((i, j), weights));
                    }
                }
            }
            assert_eq!(found, expected, "next={next}");
        }
    }
}

#[cfg(test)]
mod split_phase {
    use super::{long_next, park, restore, short_next};

    fn short_on_five([_, v, a, b, c]: [i64; 5]) -> [i64; 5] {
        let [b, c, next] = short_next([a, b, c]).unwrap();
        [v, a, b, c, next]
    }

    #[test]
    fn split_phase_switches_do_not_create_a_beat_on_compatible_history() {
        let start = [2, 1, 1, 3, 2];
        for mask in 0..64 {
            let mut mixed = start;
            let mut short = start;
            for tick in 0..6 {
                mixed = if (mask >> tick) & 1 == 0 {
                    short_on_five(mixed)
                } else {
                    long_next(mixed).unwrap()
                };
                short = short_on_five(short);
                assert_eq!(mixed, short);
            }
        }
    }

    #[test]
    fn split_phase_short_cuts_erase_only_every_third_long_gap() {
        let cut = short_on_five([0, 1, 1, 1, 3]);
        let phase = |window| park(window).unwrap().1;
        let cycle = [[1, 0], [0, -1], [-1, -1], [-1, 0], [0, 1], [1, 1]];
        let mut long = cut;
        for (k, expected) in cycle.into_iter().enumerate() {
            assert_eq!(phase(long), expected);
            let after_cut = short_on_five(long);
            let [retained, last] = phase(after_cut);
            assert_eq!(last, 0);
            assert_eq!(retained.abs(), i64::from(k % 3 != 0));
            long = long_next(long).unwrap();
        }
        assert_eq!(phase(long), [1, 0]);
    }

    #[test]
    fn split_phase_a_zero_latest_residual_does_not_hide_the_next_long_read() {
        let live = short_on_five([0, 1, 1, 1, 3]);
        let (triple, [previous, latest]) = park(live).unwrap();
        let mut published = restore(triple, [0, 0]).unwrap();
        assert_eq!((previous, latest), (1, 0));
        assert_eq!(published[4], live[4]);
        assert_eq!(park(published).unwrap().1, [0, 0]);

        let mut shadow = long_next(live).unwrap();
        assert_eq!(shadow[4], 3);
        assert_eq!(short_on_five(live)[4], 4);
        for _ in 0..6 {
            assert_ne!(park(shadow).unwrap().1, [0, 0]);
            assert_eq!(short_on_five(published), long_next(published).unwrap());
            published = short_on_five(published);
            shadow = long_next(shadow).unwrap();
        }
    }
}
