//! Moving pickups on a periodic chamber and on a ring of binary sites.
use std::f64::consts::TAU;

const FRAMES: usize = 12;
const ONSET: usize = 2;
const SHORT: f64 = 0.4301597090019467; // rho^-3
const LONG: f64 = 0.2451223337533072; // rho^-5

#[derive(Clone, Copy)]
struct Rule {
    name: &'static str,
    cuts: [f64; 2],
    confirmations: usize, // 0 = fixed
}

#[derive(Clone, Copy, Default)]
struct Frame {
    cut: usize,
    sample: Option<[f64; 2]>,
    alarm: bool,
    moved: bool,
}

// A common front-end fault reproduces both first amplitudes; it does not change
// the field. The chooser receives only paid samples, never the case or mode.
fn replay(rule: Rule, sample: impl Fn(usize, f64) -> [f64; 2]) -> [Frame; FRAMES] {
    let (mut cut, mut streak, mut moves) = (0, 0, 0);
    let mut alarm = false;
    std::array::from_fn(|tick| {
        let moved = rule.confirmations != 0 && streak >= rule.confirmations && moves < 2;
        if moved {
            cut ^= 1;
            moves += 1;
            streak = 0;
            return Frame {
                cut,
                sample: None,
                alarm,
                moved,
            };
        }
        let split = rule.cuts[cut];
        let words = sample(tick, split);
        alarm = split * words[0].powi(2) + (1.0 - split) * words[1].powi(2) >= 0.25;
        // Confirm a hot reading on another footprint; return when it goes quiet.
        streak = if alarm == (cut == 0) { streak + 1 } else { 0 };
        Frame {
            cut,
            sample: Some(words),
            alarm,
            moved,
        }
    })
}

#[derive(Default, Debug)]
struct Score {
    worst_loss: usize,
    loss: usize,
    reads: usize,
    reassignments: usize,
    stale: usize,
    chatter: usize,
    false_moves: usize,
    recovery_wait: usize,
    unrecovered: usize,
}

fn score(rule: Rule) -> Score {
    let mut s = Score::default();
    // Fixed before scoring: no fit. Families are spatial harmonics; phases are
    // independent of the cut. Scores per family include both truths at every phase.
    for harmonic in [1, 2, 3, 5, 8] {
        let mut family_loss = 0;
        for p in 0..8 {
            let pressure = |x: f64| (TAU * (harmonic as f64 * x + (p as f64 + 0.25) / 8.0)).cos();
            let pair = [false, true].map(|field_step| {
                replay(rule, |t, split| {
                    if t == ONSET || (field_step && t > ONSET) {
                        [pressure(split / 2.0), pressure((1.0 + split) / 2.0)]
                    } else {
                        [0.0; 2]
                    }
                })
            });
            let diverge = (ONSET..FRAMES)
                .find(|&t| pair[0][t].sample != pair[1][t].sample)
                .unwrap_or(FRAMES);
            assert!(diverge > ONSET);
            for t in 0..diverge {
                assert_eq!(
                    (pair[0][t].cut, pair[0][t].alarm),
                    (pair[1][t].cut, pair[1][t].alarm)
                );
            }
            for (step, tape) in pair.iter().enumerate() {
                let mut recovered = None;
                let mut last_move = None;
                let mut moves = 0;
                for (t, f) in tape.iter().enumerate() {
                    if f.moved {
                        moves += 1;
                        s.false_moves += usize::from(step == 0);
                        s.reassignments += 2;
                        s.stale += 2; // no cells refreshed during the full remount frame
                        family_loss += 6; // two reassignments at 2, two stale cells at 1
                        if last_move.is_some_and(|m| t - m <= 2) {
                            s.chatter += 1;
                            family_loss += 1;
                        }
                        last_move = Some(t);
                    } else {
                        s.reads += 2;
                        family_loss += 2;
                    }
                    if t < ONSET {
                        continue;
                    }
                    // Predict next frame. Real step persists through the next tick
                    // beyond scoring; transient instrument fault never changed truth.
                    if t < diverge || f.alarm != (step == 1) {
                        family_loss += 8;
                    } else {
                        recovered.get_or_insert(t);
                    }
                }
                assert!(moves <= 2);
                s.unrecovered += usize::from(recovered.is_none());
                s.recovery_wait += recovered.unwrap_or(FRAMES) - diverge;
            }
        }
        s.worst_loss = s.worst_loss.max(family_loss);
        s.loss += family_loss;
    }
    s
}

#[test]
fn paid_chamber_footprints() {
    for (name, cuts, confirmations) in [
        ("fixed short", [SHORT, LONG], 0),
        ("fixed long", [LONG, SHORT], 0),
        ("fixed equal", [0.5, 0.25], 0),
        ("confirm on change", [SHORT, LONG], 1),
        ("two-frame hysteresis", [SHORT, LONG], 2),
        ("ordinary change", [0.5, 0.25], 1),
    ] {
        let rule = Rule {
            name,
            cuts,
            confirmations,
        };
        let s = score(rule);
        assert_eq!(s.reads + s.stale, 5 * 8 * 2 * FRAMES * 2);
        if confirmations == 0 {
            assert_eq!(s.false_moves, 0);
            assert_eq!(s.reassignments, 0);
        }
        println!("{}: {s:?}", rule.name);
        match confirmations {
            1 => assert!(s.false_moves > 0 && s.chatter > 0),
            2 => assert_eq!(
                s.false_moves, 0,
                "one bad frame must not remount the pickups"
            ),
            _ => {}
        }
    }
}

fn tick(p: usize, field: &mut usize, velocity: usize) {
    *field = ((*field << velocity) | (*field >> (p - velocity))) & ((1 << p) - 1);
}

// Tick t is bit t of the strip. Advance the field itself, including the
// last tick before the next pass; the receiver never sees the field.
fn scan(p: usize, field: &mut usize, velocity: usize, start: usize, speed: usize) -> usize {
    let mut strip = 0;
    for t in 0..p {
        let site = (start + speed * t) % p;
        strip |= ((*field >> site) & 1) << t;
        tick(p, field, velocity);
    }
    strip
}

// Only the pickup knows the waiting times. Keep one full strip and
// the same signed difference of bright times and scanner positions.
fn recover(
    p: usize,
    k: usize,
    steer: bool,
    mut read: impl FnMut(usize, usize) -> usize,
) -> (usize, usize) {
    let div = |a: usize, b: usize| (0..p).find(|&x| x * b % p == a % p).unwrap();
    let (mut dt, mut dx) = (0, 0);
    let mut full = None;
    let mut locked = None;
    let mut take = |a: usize, s: usize, weight: usize| {
        let bits = read(a, s);
        if bits == 0 || bits == (1 << p) - 1 {
            locked = Some(s);
        } else if weight != 0 || full.is_none() {
            // Clear the common bright count from the centroid equations.
            let t = (0..p).filter(|&i| bits & (1 << i) != 0).sum::<usize>() % p;
            let x = a * bits.count_ones() as usize + s * t;
            dt = (dt + weight * t) % p;
            dx = (dx + weight * x) % p;
            full.get_or_insert((bits, a, s, t, locked.is_some()));
        }
        dt == 0
    };

    if k >= p - 3 {
        for s in 0..p - 1 {
            take(0, s, 0);
        }
    } else if k == p - 4 {
        // (-1)^j binom(p-3,j) = binom(j+2,2) modulo p.
        for i in 1..=p - 2 {
            take(usize::from(i == p - 2), div(1, i), i * (i + 1) / 2);
        }
    } else {
        let mut weight = 1;
        let mut zero = false;
        for j in 0..=k {
            zero = take(0, 0, weight);
            weight = div((p - weight) * (k + 1 - j), j + 1);
        }
        if steer {
            take(usize::from(zero), 1, weight);
        } else {
            take(1, 0, weight);
            take(0, 1, 0);
        }
    }

    // With no lock, only the omitted speed -1 can leave both checks zero.
    let v = locked.unwrap_or_else(|| if dt == 0 { p - 1 } else { div(dx, dt) });
    let (bits, a, s, t, late) = full.unwrap();
    let step = (s + p - v) % p;
    let origin = if late && v != 0 {
        // The missing first centre has coefficient one. Translate the
        // first usable strip back to that centre, not to its launch site.
        let opening_sum = (v * dt + p - dx) % p;
        div(opening_sum + (p - step) * t, bits.count_ones() as usize)
    } else {
        a
    };
    let mut field = 0;
    for i in 0..p {
        field |= ((bits >> i) & 1) << ((origin + step * i) % p);
    }
    (field, v)
}

#[test]
fn rolling_shutter_needs_only_one_bit_of_steering() {
    fn check<const P: usize>(k: usize) {
        let mut schedules = std::collections::BTreeSet::new();
        for coefficients in 0..P.pow(k as u32) {
            // Evaluate the launch polynomial directly, then turn its residues
            // into nonnegative waits. No timing information goes to recover.
            let mut waits = [0; P];
            let mut previous = 0;
            for (j, wait) in waits.iter_mut().enumerate() {
                let mut c = coefficients;
                let mut time = 0;
                // The highest power comes first. A zero digit still multiplies by j.
                for _ in 0..k {
                    time = (time + c % P) * j % P;
                    c /= P;
                }
                *wait = (time + P - previous) % P;
                previous = time;
            }
            assert!(schedules.insert(waits), "repeated clock at {coefficients}");
            for x in 1..(1 << P) - 1 {
                for v in 0..P {
                    let run = |steer| {
                        let mut field = x;
                        let mut passes = 0;
                        let answer = recover(P, k, steer, |a, s| {
                            for _ in 0..waits[passes] {
                                tick(P, &mut field, v);
                            }
                            passes += 1;
                            scan(P, &mut field, v, a, s)
                        });
                        assert_eq!(answer, (x, v), "p={P} k={k} clock={coefficients}");
                        passes
                    };
                    if k < P - 4 {
                        assert_eq!(run(true), k + 2);
                        assert_eq!(run(false), k + 3);
                    } else {
                        assert_eq!(run(false), (k + 2).min(P - 1));
                    }
                }
            }
        }
        if k >= 2 {
            // Launch at j²: successive waits are the odd numbers, modulo P.
            let quadratic: [_; P] = std::array::from_fn(|j| (2 * j).saturating_sub(1) % P);
            assert!(schedules.contains(&quadratic));
        }
    }
    for k in 0..=2 {
        check::<5>(k);
    }
    for k in 0..=3 {
        check::<7>(k);
    }
    check::<11>(0);
}

#[test]
fn rolling_shutter_can_lose_the_opening_site_despite_two_full_views() {
    // At p=5 compare a dot at 2 with a dot at 1 running one tick ahead
    // after launch. A linear clock cannot sustain that lead; a quadratic can.
    let tape = |site: usize, wait, next_wait| {
        let mut field = 1 << site;
        let first = scan(5, &mut field, 1, 0, 1);
        for _ in 0..wait {
            tick(5, &mut field, 1);
        }
        let second = scan(5, &mut field, 1, 0, 3);
        for _ in 0..next_wait {
            tick(5, &mut field, 1);
        }
        [first, second, scan(5, &mut field, 1, 1, 2)]
    };
    assert_eq!(tape(2, 0, 0), [0, 2, 2]);
    assert_eq!(tape(1, 1, 0), tape(2, 0, 0));
    assert_eq!(tape(1, 1, 1), [0, 2, 4]);
}

#[test]
fn rolling_shutter_counts_the_largest_collision_for_each_pair() {
    // Move into the first pickup's frame. Every second line remains possible.
    for p in [3, 5, 7] {
        let mut classes = vec![0usize; 1 << (2 * p)];
        for start in 0..p {
            for speed in 0..p {
                classes.fill(0);
                for x in 1..(1 << p) - 1 {
                    for v in 0..p {
                        let mut field = x;
                        let first = scan(p, &mut field, v, 0, 0);
                        let second = scan(p, &mut field, v, start, speed);
                        classes[first | (second << p)] += 1;
                    }
                }
                let largest = match (start, speed) {
                    (_, 1..) => p - 2,
                    (0, 0) => (p - 1).max((1 << (p - 1)) - 1),
                    _ => 1 << (p - 2),
                };
                assert_eq!(classes.iter().max(), Some(&largest));
            }
        }
    }
}

#[test]
fn rolling_shutter_can_miss_a_single_dot_even_with_feedback() {
    for p in [4, 6, 8, 9] {
        for start in 0..p {
            for speed in 0..p {
                let mut seen = std::collections::BTreeSet::new();
                let collision = (0..p).any(|v| {
                    (0..p).any(|dot| {
                        let mut field = 1 << dot;
                        scan(p, &mut field, v, 0, 0) == 0
                            && !seen.insert(scan(p, &mut field, v, start, speed))
                    })
                });
                assert!(collision, "p={p}, start={start}, speed={speed}");
            }
        }
    }
}
