//! Independent calculations used in the research handbook; no archived studies or inputs.
#[path = "research_witnesses/anonymous_cycle.rs"]
mod anonymous_cycle;
#[path = "research_witnesses/arrangement.rs"]
mod arrangement;
#[path = "research_witnesses/clock_correction.rs"]
mod clock_correction;
#[path = "research_witnesses/closure_phase.rs"]
mod closure_phase;
#[path = "research_witnesses/coherent_split.rs"]
mod coherent_split;
#[path = "research_witnesses/cyclic_placement.rs"]
mod cyclic_placement;
#[path = "research_witnesses/dated_headroom.rs"]
mod dated_headroom;
#[path = "research_witnesses/deadline_headroom.rs"]
mod deadline_headroom;
#[path = "research_witnesses/detector_routing.rs"]
mod detector_routing;
#[path = "research_witnesses/digit_discard.rs"]
mod digit_discard;
#[path = "research_witnesses/emission_order.rs"]
mod emission_order;
#[path = "research_witnesses/hidden_order.rs"]
mod hidden_order;
#[path = "research_witnesses/meter_witness.rs"]
mod meter_witness;
#[path = "research_witnesses/one_bit_note.rs"]
mod one_bit_note;
#[path = "research_witnesses/ordered_convex.rs"]
mod ordered_convex;
#[path = "research_witnesses/ordered_trip.rs"]
mod ordered_trip;
#[path = "research_witnesses/overlap_cycles.rs"]
mod overlap_cycles;
#[path = "research_witnesses/overlap_population.rs"]
mod overlap_population;
#[path = "research_witnesses/pair_consensus.rs"]
mod pair_consensus;
#[path = "research_witnesses/paired_tapes.rs"]
mod paired_tapes;
#[path = "research_witnesses/paired_trajectory.rs"]
mod paired_trajectory;
#[path = "research_witnesses/parity_entropy.rs"]
mod parity_entropy;
#[path = "research_witnesses/parity_tick.rs"]
mod parity_tick;
#[path = "research_witnesses/phase_margin.rs"]
mod phase_margin;
#[path = "research_witnesses/planar_trip.rs"]
mod planar_trip;
#[path = "research_witnesses/posted_price.rs"]
mod posted_price;
#[path = "research_witnesses/pressure_shear.rs"]
mod pressure_shear;
#[path = "research_witnesses/probe_tariff.rs"]
mod probe_tariff;
#[path = "research_witnesses/pulse_balance.rs"]
mod pulse_balance;
#[path = "research_witnesses/random_cluster.rs"]
mod random_cluster;
#[path = "research_witnesses/recoupling.rs"]
mod recoupling;
#[path = "research_witnesses/reversible_movie.rs"]
mod reversible_movie;
#[cfg(feature = "std")]
#[path = "research_witnesses/ring_election.rs"]
mod ring_election;
#[path = "research_witnesses/search_horizon.rs"]
mod search_horizon;
#[path = "research_witnesses/shared_deviation.rs"]
mod shared_deviation;
#[path = "research_witnesses/spin_edge.rs"]
mod spin_edge;
#[path = "research_witnesses/swap_mean.rs"]
mod swap_mean;
#[path = "research_witnesses/traffic_pairs.rs"]
mod traffic_pairs;
#[path = "research_witnesses/traffic_shift.rs"]
mod traffic_shift;
#[path = "research_witnesses/unnamed_marks.rs"]
mod unnamed_marks;

#[test]
fn paired_losses_need_a_boundary_valid_at_every_look() {
    const ROUNDS: usize = 24;
    // Count by number of positive differences. Rejected prefixes never
    // branch again in the survivor columns, but still count in the null.
    let mut paths = [[0_u64; 3]; ROUNDS + 1];
    paths[0] = [1; 3];
    let mut final_rejections = 0;
    for t in 1..=ROUNDS {
        for k in (1..=t).rev() {
            let previous = paths[k - 1];
            for (count, extra) in paths[k].iter_mut().zip(previous) {
                *count += extra;
            }
        }
        final_rejections = 0;
        for k in 0..=t {
            let gap = (2 * k).abs_diff(t);
            let tail: u64 = (0..=t)
                .filter(|&i| (2 * i).abs_diff(t) >= gap)
                .map(|i| paths[i][0])
                .sum();
            if 20 * tail <= 1 << t {
                final_rejections += paths[k][0];
                paths[k][1] = 0;
            }
            if 5 * gap >= 75 + t {
                paths[k][2] = 0;
            }
        }
        // Replaying either sign of a single draw always hits at 19.
        assert_eq!(paths[0][2], u64::from(t < 19));
        assert_eq!(paths[t][2], u64::from(t < 19));
    }
    let hits = |j: usize| (1_u64 << ROUNDS) - paths.iter().map(|p| p[j]).sum::<u64>();
    assert_eq!(final_rejections, 380_102);
    assert_eq!(hits(1), 1_891_912);
    assert_eq!(hits(2), 672);
}

#[test]
fn three_ready_workers_can_miss_a_two_tick_finish() {
    const N: usize = 5;
    let edges = || (1..N).flat_map(|j| (0..j).map(move |i| (i, j)));
    for graph in 0..1 << edges().count() {
        let mut before = [0_usize; N];
        for (bit, (i, j)) in edges().enumerate() {
            if graph & (1 << bit) != 0 {
                before[j] |= 1 << i;
            }
        }
        // Split at the first slot. Do not unlock a successor inside that slot.
        let mut best = [(0, 0); 1 << N];
        for left in 1..best.len() {
            let mut ready = left;
            for (j, &needs) in before.iter().enumerate() {
                if left & needs != 0 {
                    ready &= !(1 << j);
                }
            }
            let mut slot = ready;
            let mut choice = (N + 1, 0);
            while slot != 0 {
                if slot.count_ones() <= 3 {
                    choice = choice.min((1 + best[left ^ slot].0, slot));
                }
                slot = (slot - 1) & ready;
            }
            best[left] = choice;
        }
        let mut left = best.len() - 1;
        let finish = best[left].0;
        let mut times = [0; N];
        for t in 1..=finish {
            let slot = best[left].1;
            for (i, at) in times.iter_mut().enumerate() {
                if slot & (1 << i) != 0 {
                    *at = t;
                }
            }
            left ^= slot;
        }

        // Independent oracle: assign each job a completion time, not a ready set.
        let valid = |at: &[usize; N]| {
            edges()
                .enumerate()
                .all(|(bit, (i, j))| graph & (1 << bit) == 0 || at[i] < at[j])
                && (1..=N).all(|t| at.iter().filter(|&&u| u == t).count() <= 3)
        };
        assert!(!times.contains(&0) && valid(&times));
        let optimum = (0..N.pow(N as u32))
            .map(|code| std::array::from_fn(|i| 1 + code / N.pow(i as u32) % N))
            .filter(valid)
            .map(|at| *at.iter().max().unwrap())
            .min();
        assert_eq!(optimum, Some(finish), "predecessors {before:?}");
    }
}

#[test]
fn a_join_deadline_changes_the_cheapest_worker_count() {
    // A, B, C are eligible at zero. D takes one tick after all three finish.
    // Price every held count in 0..=3, including the move back to zero.
    let solve = |durations: [usize; 3], cold: bool, deadline: usize| {
        let mut best = None;
        for plan in 0..4_usize.pow(deadline as u32) {
            let mut ready = [0; 5];
            let mut previous = 0_usize;
            let mut bill = 0;
            for (t, capacity) in ready[..deadline].iter_mut().enumerate() {
                let held = (plan >> (2 * t)) & 3;
                *capacity = previous.min(held);
                bill += held + held.abs_diff(previous);
                previous = held;
            }
            bill += previous;
            for starts in 0..deadline.pow(4) {
                let [a, b, c, join] = [0, 1, 2, 3].map(|i| starts / deadline.pow(i) % deadline);
                let mut busy = [0; 5];
                let mut last = 0;
                for (at, len) in [a, b, c].into_iter().zip(durations) {
                    last = last.max(at + len);
                    if last > join {
                        break;
                    }
                    for count in &mut busy[at..at + len] {
                        *count += 1;
                    }
                }
                if last > join {
                    continue;
                }
                busy[join] = 1;
                if cold && busy.iter().zip(ready).any(|(&need, have)| need > have) {
                    continue;
                }
                let cost = if cold {
                    bill + a + b + c + (join - last)
                } else {
                    join + 1
                };
                best = Some(best.map_or(cost, |old: usize| old.min(cost)));
            }
            if !cold {
                break; // Three ready workers always fit the three predecessors.
            }
        }
        best
    };
    assert_eq!(solve([1; 3], false, 2), Some(2));
    assert_eq!(solve([1; 3], true, 2), None);
    assert_eq!(solve([1; 3], true, 3), Some(16));
    assert_eq!(solve([1; 3], true, 4), Some(14));
    assert_eq!(solve([1; 3], true, 5), Some(13));
    assert_eq!(solve([2, 2, 1], true, 3), None);
    assert_eq!(solve([2, 2, 1], true, 4), Some(18));
}

#[test]
fn a_join_deadline_cannot_hide_a_reply_during_a_lull() {
    // One queued job needs both permission and a ready worker. Check the
    // event replay against the state *before* each action on the tick clock.
    for warm in 1..=5 {
        for permit in 1..=5 {
            let mut bill = 1; // start at zero
            let mut now = 0;
            let mut queued = true;
            let mut pending = Some(permit);
            let mut ready = false;
            let mut tick_bill = 1;
            let mut waiting = true;
            for t in 0.. {
                let dispatch = waiting && t >= warm && t >= permit;
                if t < now {
                    assert!(waiting && !dispatch && t != warm && t != permit);
                    tick_bill += 2;
                    continue;
                }
                ready |= t == warm;
                if pending == Some(t) {
                    pending = None;
                }
                let serve = queued && ready && pending.is_none();
                assert_eq!(queued, waiting);
                assert_eq!(pending, (t < permit).then_some(permit));
                assert_eq!(ready, t >= warm);
                assert_eq!(serve, dispatch);
                assert_eq!(bill, tick_bill);
                if !queued {
                    bill += 1; // release
                    assert_eq!(bill, 3 + 2 * warm.max(permit));
                    break;
                }
                waiting = !dispatch;
                tick_bill += 1 + i32::from(waiting);
                if serve {
                    queued = false;
                    bill += 1;
                    now += 1;
                } else {
                    let next = match (ready, pending) {
                        (false, Some(reply)) => warm.min(reply),
                        (false, None) => warm,
                        (true, Some(reply)) => reply,
                        (true, None) => unreachable!(),
                    };
                    bill += 2 * (next - now);
                    now = next;
                }
            }
        }
    }
}

#[cfg(feature = "std")]
#[test]
fn checked_arithmetic_can_refuse_before_a_fitting_result() {
    use morph::polynomial::{Error, div_rem};
    use morph::ring::Golden;

    // Fit a three-bit signed word into i128 by multiplying one input by 2^125.
    // This exercises the real checks, without a second checked implementation.
    const STEP: i128 = 1 << 125;
    let fits = |x: i128| (-4..=3).contains(&x);
    for a in -4..=3 {
        for b in -4..=3 {
            for c in -4..=3 {
                for d in -4..=3 {
                    let x = Golden([a * STEP, b * STEP]);
                    let y = Golden([c, d]);
                    // (a+b)(c+d) reads the coefficient sum before reduction.
                    let exact = [a * c + b * d, (a + b) * (c + d) - a * c];
                    let fits_schedule = [a * c, a * d, b * c, b * d, a * d + b * c]
                        .into_iter()
                        .chain(exact)
                        .all(fits);
                    assert_eq!(
                        x.checked_mul(y),
                        fits_schedule.then(|| Golden(exact.map(|z| z * STEP))),
                        "{a}, {b}, {c}, {d}"
                    );
                }
            }
        }
    }
    for a in -4..=3 {
        for b in -4..=3 {
            for c in -4..=3 {
                for lead in [-1, 1] {
                    let q = b * lead;
                    // Evaluate at the divisor's root to get the exact remainder.
                    let r = a + b * (-c * lead);
                    let actual = div_rem(&[a * STEP, b * STEP], &[c, lead]);
                    if [q, q * c, r].into_iter().all(fits) {
                        let (quotient, remainder) = actual.unwrap();
                        assert_eq!(quotient, [q * STEP][..usize::from(q != 0)]);
                        assert_eq!(remainder, [r * STEP][..usize::from(r != 0)]);
                    } else {
                        assert_eq!(actual, Err(Error::ArithmeticLimit), "{a}, {b}, {c}, {lead}");
                    }
                }
            }
        }
    }

    let (min, max) = (i128::MIN, i128::MAX);
    let one = Golden([1, 0]);
    let largest = Golden([max, 0]);
    assert_eq!(
        largest.checked_add(one).and_then(|x| x.checked_sub(one)),
        None
    );
    assert_eq!(
        largest.checked_sub(one).and_then(|x| x.checked_add(one)),
        Some(largest)
    );
    let inverse_phi = Golden([-1, 1]);
    assert_eq!(Golden([min, min]).checked_mul(inverse_phi), None);
    assert_eq!(
        Golden([min + 1, min + 1]).checked_mul(inverse_phi),
        Some(Golden([0, min + 1]))
    );
    assert_eq!(div_rem(&[0, min], &[-1, 1]), Err(Error::ArithmeticLimit));
    for k in [min + 1, max] {
        assert_eq!(div_rem(&[0, k], &[-1, 1]), Ok((vec![k], vec![k])));
    }
}

#[test]
fn copied_views_can_fit_the_wrong_latent_mixture() {
    // One fair component choice, four independent uniform draws on 0..4.
    let mut counts = [0_u32; 16];
    for cutoff in [1, 3] {
        for draws in 0..256 {
            let word = (0..4).fold(0, |word, i| {
                let bit = usize::from((draws >> (2 * i)) & 3 < cutoff);
                word | (bit << i)
            });
            counts[word] += 1;
        }
    }
    let training: [f64; 8] = core::array::from_fn(|i| f64::from(counts[i] + counts[i + 8]) / 512.0);
    for (word, &mass) in training.iter().enumerate() {
        let k = word.count_ones();
        assert_eq!(mass, f64::from(3_u32.pow(k) + 3_u32.pow(3 - k)) / 128.0);
    }

    // Fit only the prefix law. Use sum and difference axes of the pair moment.
    let fit = |joint: &[f64; 8]| {
        let sign = |bit: usize| if bit == 0 { -1.0 } else { 1.0 };
        let corr: f64 = joint
            .iter()
            .enumerate()
            .map(|(i, p)| p * sign(i & 1) * sign((i >> 1) & 1))
            .sum();
        let white = corr.sqrt().recip();
        let axes = |bit| [1.0, white * sign(bit)];
        let dot = |u: [f64; 2], v: [f64; 2]| u[0] * v[0] + u[1] * v[1];
        let contract = |v| {
            let mut out = [0.0; 2];
            for (i, p) in joint.iter().enumerate() {
                let weighted = p * dot(v, axes((i >> 1) & 1)) * dot(v, axes(i >> 2));
                let axis = axes(i & 1);
                out[0] += weighted * axis[0];
                out[1] += weighted * axis[1];
            }
            out
        };
        for row in 0..2 {
            for col in 0..2 {
                let entry: f64 = joint
                    .iter()
                    .enumerate()
                    .map(|(i, p)| p * axes(i & 1)[row] * axes((i >> 1) & 1)[col])
                    .sum();
                assert!((entry - f64::from(u8::from(row == col))).abs() < 1e-14);
            }
        }
        [-1.0, 1.0].map(|sign| {
            let mut v = [2.0, sign];
            for _ in 0..6 {
                let next = contract(v);
                let norm = next[0].hypot(next[1]);
                v = next.map(|x| x / norm);
            }
            let lambda = dot(v, contract(v));
            (
                1.0 / (lambda * lambda),
                lambda * (v[0] + v[1] / white) / 2.0,
            )
        })
    };
    let predict = |components: [(f64, f64); 2], ones| {
        let (mut good, mut total) = (0.0, 0.0);
        for (w, p) in components {
            let mass = w * p.powi(ones) * (1.0 - p).powi(3 - ones);
            total += mass;
            good += mass * p;
        }
        good / total
    };
    let recovered = fit(&training);
    for ((w, p), expected) in recovered.into_iter().zip([0.25, 0.75]) {
        assert!((w - 0.5).abs() < 1e-14);
        assert!((p - expected).abs() < 1e-14);
    }
    for word in 0_u32..8 {
        let i = word as usize;
        let expected = f64::from(counts[i + 8]) / f64::from(counts[i] + counts[i + 8]);
        let forecast = predict(recovered, word.count_ones() as i32);
        assert!((forecast - expected).abs() < 1e-14);
        assert_eq!(forecast > 0.5, word.count_ones() >= 2);
    }
    let copied = fit(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5]);
    let after_one: u32 = (0..16).filter(|i| i & 9 == 9).map(|i| counts[i]).sum();
    assert_eq!(f64::from(after_one) / 256.0, 5.0 / 8.0);
    let (copied_forecast, fresh_forecast) = (predict(copied, 3), predict(recovered, 3));
    assert!((copied_forecast - 1.0).abs() < 1e-14);
    assert!((fresh_forecast - 41.0 / 56.0).abs() < 1e-14);
    assert!(fresh_forecast < 0.75 && copied_forecast > 0.75);
}

fn shares() -> (f64, f64) {
    (
        (3.0 - 5.0_f64.sqrt()) / 2.0,
        1.0 / (1.0 + morph::ring::Plastic::RHO),
    )
}

#[cfg(feature = "std")]
#[test]
fn pairwise_odds_do_not_determine_a_simultaneous_choice() {
    use morph::{LogScale, split};

    // At these heights every crossing is a quartile boundary of the
    // logistic law. One interior point per interval gives its exact vote.
    for (weight, expected) in [(3.0_f64, 2), (1.0, 0), (1.0 / 3.0, 0)] {
        let h = weight.ln();
        let mut counts = [0; 4];
        for numerator in [1, 3, 5, 7] {
            let z = (f64::from(numerator) / f64::from(8 - numerator)).ln();
            let wins = [h > -z, h > z, -z > z, h > z.max(-z)];
            for (count, win) in counts.iter_mut().zip(wins) {
                *count += i32::from(win);
            }
        }
        let [left, right, outer, joint] = counts;
        let odds = LogScale::from_ln(h).unwrap();
        let p = split::shares(odds)[0];
        assert_eq!((right, outer, joint), (left, 2, expected));
        assert!((p - f64::from(left) / 4.0).abs() < 1e-15);
        let centre = f64::from(joint) / 4.0;
        assert!((split::margin(odds).max(0.0) - centre).abs() < 1e-15);
        let proportional = weight / (2.0 + weight);
        assert!(centre < proportional && proportional < p);
    }
}

/// A volume percentile after one more choice of the original cut. Applied to a
/// threshold, it is the posterior that the point lies below that threshold.
fn turned((u, v): (f64, f64), x: f64, left: bool) -> f64 {
    let gain = 3.0 * (v - u) * x * (1.0 - x.cbrt());
    if left {
        x + gain / v
    } else {
        x - gain / (1.0 - v)
    }
}

#[test]
fn least_slope_profile_has_positive_information_below_the_step_limit() {
    let (u, v) = shares();
    let entropy = |p: f64| -p * p.ln() - (1.0 - p) * (-p).ln_1p();
    let slope = 4.0 * (v - u);
    let (mut mean, mut conditional) = (0.0, 0.0);
    for i in 0..20_000 {
        let (lo, hi) = (f64::from(i) / 20_000.0, f64::from(i + 1) / 20_000.0);
        let mass = hi.powi(3) - lo.powi(3);
        let p = u + slope * (1.0 - (lo + hi) / 2.0);
        mean += mass * p;
        conditional += mass * entropy(p);
    }
    let rate = entropy(v) - conditional;
    let limit = entropy(v) - (1.0 - v) * entropy(u) / (1.0 - u);
    assert!((mean - v).abs() < 1e-9);
    assert!((rate - 0.002833955492).abs() < 1e-9);
    assert!((limit - 0.07019898529).abs() < 1e-10);
}

#[test]
fn four_letters_bound_the_conditional_mean_radius_error() {
    let shares @ (_, v) = shares();
    let k = 16_384;
    let mut explained = 0.0;
    for word in 0_u32..16 {
        let mut total = 0.5;
        for j in 1..k {
            let mut x = (f64::from(j) / f64::from(k)).powi(3);
            for bit in (0..4).rev() {
                x = turned(shares, x, word & (1 << bit) == 0);
            }
            total += 1.0 - x;
        }
        let right = word.count_ones() as i32;
        let p = v.powi(4 - right) * (1.0 - v).powi(right);
        explained += p * (total / f64::from(k) - 0.75).powi(2);
    }
    let h = 0.5 / f64::from(k);
    let err = 2.0 * h * explained.sqrt() + h * h;
    let mse = 3.0 / 80.0 - explained;
    assert!((mse - err).sqrt() > 0.19145 && (mse + err).sqrt() < 0.19146);
}

#[test]
fn median_decision_first_needs_order_at_seven_letters() {
    let shares @ (_, v) = shares();
    // Visit every word, independently of the adjacent-swap argument.
    for depth in 1..=12 {
        let posterior =
            |word: u32| (0..depth).fold(0.5, |x, i| turned(shares, x, word & (1 << i) != 0));
        let mut ranges = [(1.0_f64, 0.0_f64); 13];
        let (mut error, mut bits) = (0.0, 1.0);
        for word in 0_u32..1 << depth {
            let x = posterior(word);
            assert!((x - 0.5).abs() > 0.00009);
            let left = word.count_ones();
            let (lo, hi) = &mut ranges[left as usize];
            *lo = lo.min(x);
            *hi = hi.max(x);
            if depth == 12 {
                let mass = v.powi(left as i32) * (1.0 - v).powi(12 - left as i32);
                error += mass * x.min(1.0 - x);
                bits += mass * (x * x.log2() + (1.0 - x) * (1.0 - x).log2());
            }
        }
        for (left, &(lo, hi)) in ranges[..=depth].iter().enumerate() {
            // Low bits arrive first. Move all Ls from the front to the back.
            let front = (1 << left) - 1;
            let back = front << (depth - left);
            assert_eq!((hi, lo), (posterior(front), posterior(back)));
            assert_eq!(lo < 0.5 && hi > 0.5, (depth, left) == (7, 3));
            if (depth, left) == (7, 3) {
                println!("LLLRRRR {hi:.6}, RRRRLLL {lo:.6}");
                assert!((hi - 0.502176).abs() < 5e-7 && (lo - 0.499874).abs() < 5e-7);
            }
        }
        if depth == 12 {
            println!(
                "12 choices: {:.2}% error, {bits:.3} bits gained",
                100.0 * error
            );
            assert!((error - 0.4176).abs() < 5e-5 && (bits - 0.031).abs() < 5e-4);
        }
    }
}

#[test]
fn two_picked_points_give_the_latitudes_word_and_interval_the_handbook_quotes() {
    let shares @ (u, v) = shares();
    let north = |share: f64| (1.0 - 2.0 * share).asin().to_degrees();
    // A point's first 24 choices and the two ends of the latitude band they
    // leave it. Its percentile stays between 0.13 and 0.44 here, where rounding
    // grows under threefold a choice: under a millionth by the last, so a
    // choice a thousandth clear of its cut is certain.
    let trace = |radius: f64, mut y: f64| {
        let (mut x, mut low, mut width) = (radius.powi(3), 0.0, 1.0);
        let mut word = String::new();
        for _ in 0..24 {
            let cover = u + 4.0 * (v - u) * (1.0 - x.cbrt());
            assert!((0.13..0.44).contains(&x) && (y - cover).abs() > 1e-3);
            let left = y < cover;
            if left {
                (y, width) = (y / cover, width * u);
            } else {
                y = (y - cover) / (1.0 - cover);
                (low, width) = (low + width * u, width * (1.0 - u));
            }
            x = turned(shares, x, left);
            word.push(if left { 'L' } else { 'R' });
        }
        (word, [north(low), north(low + width)])
    };
    // The radii with 5%, half and 95% of a word's posterior inside them.
    let interval = |word: &str| {
        [0.05, 0.5, 0.95].map(|inside| {
            let (mut inner, mut outer) = (0.0_f64, 1.0_f64);
            for _ in 0..50 {
                let x = (inner + outer) / 2.0;
                let below = word
                    .bytes()
                    .fold(x, |x, letter| turned(shares, x, letter == b'L'));
                if below < inside {
                    inner = x;
                } else {
                    outer = x;
                }
            }
            inner.cbrt()
        })
    };
    let agree = |found: &[f64], quoted: &[f64], within: f64| {
        found
            .iter()
            .zip(quoted)
            .all(|(a, b)| (a - b).abs() < within)
    };
    let landing = |radius: f64, y: f64, ordinary: f64, address: f64| {
        let (word, band) = trace(radius, y);
        println!(
            "radius {radius}, latitude share {y}: ordinary {:.2} N, address {:.2} to {:.2} N, {word}",
            north(y),
            band[1],
            band[0],
        );
        assert!(agree(&[north(y)], &[ordinary], 0.005) && agree(&band, &[address; 2], 0.005));
        word
    };

    let prior = interval("");
    println!(
        "no choices: radius {:.4}, 90% {:.4} to {:.4}",
        prior[1], prior[0], prior[2]
    );
    assert!(agree(&prior, &[0.3684, 0.7937, 0.9830], 5e-5));
    // The first split of the first point, which the handbook reverses by hand:
    // the cut, then the point's percentile and latitude share in the child.
    let cut = u + 4.0 * (v - u) * (1.0 - 0.343_f64.cbrt());
    let split = [cut, turned(shares, 0.343, true), 0.4 / cut];
    println!(
        "first split: cut {:.10}, then {:.10} and {:.10}",
        split[0], split[1], split[2]
    );
    assert!(agree(
        &split,
        &[0.4397984486, 0.3775857461, 0.9095075285],
        5e-11
    ));
    landing(0.7, 0.4, 11.54, 20.03);
    let word = landing(0.64, 0.405, 10.95, 21.40);
    let twelve = interval(&word[..12]);
    println!(
        "twelve choices {}: radius {:.4}, 90% {:.4} to {:.4}",
        &word[..12],
        twelve[1],
        twelve[0],
        twelve[2],
    );
    assert_eq!(&word[..12], "LRRRLRRLRRRR");
    assert!(agree(&twelve, &[0.4870, 0.8525, 0.9883], 5e-5));
}

// Fixed-point endpoints; the largest intermediate is a cubic in D and fits i128.
const N: i128 = 1 << 16;
const D: i128 = 80 * N * N;
type Interval = (i128, i128);

fn isolate(sign: impl Fn(i128) -> i128) -> Interval {
    let (mut lo, mut hi) = (0, D);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if sign(mid) > 0 { lo = mid } else { hi = mid }
    }
    assert!(sign(lo) > 0 && sign(hi) < 0);
    (lo, hi)
}

fn product((a, b): Interval, (c, d): Interval) -> Interval {
    let p = [a * c, a * d, b * c, b * d];
    (
        p.iter().min().unwrap().div_euclid(D),
        -(-p.iter().max().unwrap()).div_euclid(D),
    )
}

// Add b(t^k - c t) to the affine coverage, t = 1 - r.
// The two choices of c preserve the integral against 3r².
fn area((u, upper_u): Interval, v: Interval, k: i128, b: i128) -> Interval {
    let c = match k {
        2 => 2 * D / 5,
        3 => D / 5,
        _ => unreachable!(),
    };
    let slope = (4 * (v.0 - upper_u), 4 * (v.1 - u));
    let (mut low, mut high) = (0, 0);
    for i in 0..N {
        let (r, end) = (i * (D / N), (i + 1) * (D / N));
        let t = (D - end, D - r);
        let power = if k == 2 { t } else { product(t, t) };
        let extra = product((b, b), (power.0 - c, power.1 - c));
        let f = product(t, (slope.0 + extra.0, slope.1 + extra.1));
        let (lo, hi) = (u + f.0, upper_u + f.1);
        let derivative = product((b, b), (k * power.0 - c, k * power.1 - c));
        let g = (slope.0 + derivative.0, slope.1 + derivative.1);
        assert!(0 < lo && lo <= hi && hi < D && g.0 > 0);
        let h = product((r, end), g);
        low += (2 * i + 1) * (lo * (D - hi) + h.0 * h.0).isqrt();
        high += (2 * i + 1) * ((hi * (D - lo) + h.1 * h.1).isqrt() + 1);
    }
    let den = N * N * D;
    (
        2 * low * 100_000_000 / den,
        -(-2 * high * 100_000_000).div_euclid(den),
    )
}

#[test]
fn least_slope_is_not_least_interface_area() {
    let u = isolate(|x| x * x - 3 * x * D + D * D);
    let v = isolate(|x| (D - x).pow(3) - (D - x) * x * x - x.pow(3));
    let straight = area(u, v, 2, 0);
    let bent = area(u, v, 2, D / 16);
    let cubic = area(u, v, 3, 3 * D / 64);
    assert_eq!(straight, (102679839, 102680559));
    assert_eq!(bent, (102652907, 102653762));
    assert!(bent.1 < straight.0);
    assert!(102_649_400 <= cubic.0 && cubic.1 <= 102_650_300);
    assert!(cubic.1 < bent.0);

    // Two further boundaries split the north and south children.
    // The southern boundary is 1 - (1 - x)² in each measure.
    let complement = |(lo, hi): Interval| (D - hi, D - lo);
    let square = |x| product(x, x);
    let south = |x| complement(square(complement(x)));
    let upper = area(square(u), square(v), 2, 0);
    let lower = area(south(u), south(v), 2, 0);
    let total = |(lo, hi): Interval| (upper.0 + lo + lower.0, upper.1 + hi + lower.1);
    let old = total(bent);
    let new = total(cubic);
    assert!(281_711_200 <= old.0 && old.1 <= 281_713_800);
    assert!(281_707_700 <= new.0 && new.1 <= 281_710_200);
    assert!(new.1 < old.0);
}

#[test]
fn rounded_mode_needs_more_bits_than_a_direct_index() {
    // Positive root of r³−3r−1, bracketed on the increasing branch.
    const Q: i128 = 1_000_000_000;
    let lo = 1_879_385_241_i128;
    let hi = lo + 1;
    let cubic = |x: i128| x.pow(3) - 3 * x * Q * Q - Q.pow(3);
    assert!(cubic(lo) < 0 && cubic(hi) > 0);
    let bin = |a: i128, b: i128, c: i128, bound: i128, bits: u32| {
        let linear = [b * lo * Q, b * hi * Q];
        let square = [c * lo * lo, c * hi * hi];
        let read =
            |l, s| ((a + 7 * bound) * Q * Q + l + s) * (1_i128 << bits) / (14 * bound * Q * Q);
        let lower: i128 = read(linear[0].min(linear[1]), square[0].min(square[1]));
        assert_eq!(
            lower,
            read(linear[0].max(linear[1]), square[0].max(square[1]))
        );
        lower
    };
    for (bound, bits, coarse) in [(1, 7, 23), (2, 11, 123), (4, 12, 634), (8, 16, 4805)] {
        let mut seen = std::collections::BTreeSet::new();
        for a in -bound..=bound {
            for b in -bound..=bound {
                for c in -bound..=bound {
                    assert!(seen.insert(bin(a, b, c, bound, bits)));
                }
            }
        }
        let parents: std::collections::BTreeSet<_> = seen.iter().map(|i| i / 2).collect();
        assert_eq!(parents.len(), coarse);
    }
    for ((a, b, c), changed) in [((-2, 2, -2), 121), ((2, -2, -1), 70)] {
        assert_eq!(bin(a, b, c, 2, 7), 39);
        assert_eq!(bin(c, a + 3 * c, b, 2, 7), 18);
        assert_eq!(bin(c, a - 3 * c, b, 2, 7), changed);
    }
}

#[test]
fn any_two_readers_recover_a_local_point_number() {
    for (count, short, long) in [(1, 0, 0), (2, 0, 1), (16, 2, 2), (17, 2, 3), (289, 4, 5)] {
        // Count the possible reports from each surviving pair, independently
        // of the encoding. No narrower total can serve all three pairs.
        let total = short + 2 * long;
        for a in 0..total {
            for b in 0..total - a {
                let c = total - 1 - a - b;
                let smallest_pair = (a + b).min(a + c).min(b + c);
                assert!(1 << smallest_pair < count);
            }
        }
        let mut suspects = 0;
        for index in 0..count {
            let a = index >> long;
            let b = index & ((1 << long) - 1);
            let parity = a ^ b;
            assert!(a < 1 << short && b < 1 << long && parity < 1 << long);
            if count == 17 && u8::from(a != 0) + u8::from(b != 0) + u8::from(parity != 1) == 1 {
                suspects |= 1 << index;
            }
            for (high, low) in [(a, b), (parity ^ b, b), (a, parity ^ a)] {
                assert_eq!((high << long) | low, index);
            }
        }
        if count == 17 {
            assert_eq!(suspects, (1 << 8) | (1 << 1) | 1);
        }
    }
}

#[test]
fn any_two_readers_hide_a_secret_only_with_the_right_random_shares() {
    let mut frozen_mask = [[0; 4]; 2];
    for [i, j] in [[0, 1], [0, 2], [1, 2]] {
        let mut pairs = [[0; 4]; 2];
        for a in 0..2 {
            for b in 0..2 {
                for (secret, histogram) in pairs.iter_mut().enumerate() {
                    let shares = [a, b, a ^ b ^ secret];
                    histogram[2 * shares[i] + shares[j]] += 1;
                    assert_eq!(shares.into_iter().sum::<usize>() % 2, secret);
                    if i == 1 && a == 0 {
                        frozen_mask[secret][2 * shares[i] + shares[j]] += 1;
                    }
                }
            }
        }
        assert_eq!(pairs, [[1; 4]; 2]);

        // The same even-parity triples used to store a point have a
        // different target: the pair now determines the data (a, b).
        let mut decoded = [None; 4];
        for index in 0..4 {
            let (a, b) = (index >> 1, index & 1);
            let shares = [a, b, a ^ b];
            let key = 2 * shares[i] + shares[j];
            assert_eq!(decoded[key].replace(index), None);
        }
    }
    // Fixing a to zero lets readers of b and the last share learn the bit.
    assert_eq!(frozen_mask, [[1, 0, 0, 1], [0, 1, 1, 0]]);

    for secret in 0i32..5 {
        let mut pairs = [[0; 25]; 3];
        for a in 0..5 {
            for b in 0..5 {
                let y = [1, 2, 3].map(|x| (secret + a * x + b * x * x).rem_euclid(5));
                assert_eq!((3 * y[0] - 3 * y[1] + y[2]).rem_euclid(5), secret);
                for (histogram, [i, j]) in pairs.iter_mut().zip([[0, 1], [0, 2], [1, 2]]) {
                    histogram[(5 * y[i] + y[j]) as usize] += 1;
                }
            }
        }
        assert_eq!(pairs, [[1; 25]; 3]);
    }
}

#[test]
fn reader_placement_minimizes_weighted_pair_capacity() {
    // Integer side lengths keep twice the tariff integral, including flat triangles.
    for short in 1..=4 {
        for middle in short..=4 {
            for long in middle..=short + middle {
                let perimeter = short + middle + long;
                let weights = [short, middle, long].map(|side| perimeter - 2 * side);
                for half in 0..=4u32 {
                    let bits = 2 * half;
                    let mut best = u32::MAX;
                    for a in 0..=bits {
                        for b in 0..=bits {
                            for c in 0..=bits {
                                if (a + b).min(a + c).min(b + c) >= bits {
                                    best =
                                        best.min(a * weights[0] + b * weights[1] + c * weights[2]);
                                }
                            }
                        }
                    }
                    assert_eq!(best, (half * perimeter).min(2 * bits * short));
                }
            }
        }
    }
}

#[test]
fn relay_cut_rank_matches_subgroup_projections_but_not_a_puncture() {
    fn flattening(
        n_rows: usize,
        n_cols: usize,
        entries: impl Iterator<Item = (usize, usize)>,
    ) -> (usize, usize, usize, usize) {
        let words = n_cols.div_ceil(64);
        let mut matrix = vec![0u64; n_rows * words];
        let mut cols = vec![false; n_cols];
        for (i, j) in entries {
            matrix[i * words + j / 64] |= 1 << (j % 64);
            cols[j] = true;
        }
        let rows = matrix
            .chunks_exact(words)
            .filter(|r| r.iter().any(|&v| v != 0))
            .count();
        let cols = cols.into_iter().filter(|&seen| seen).count();
        let count = matrix.iter().map(|v| v.count_ones() as usize).sum();

        // Eliminate the actual indicator matrix over F_2, without using code fibres.
        let mut rank = 0;
        for j in 0..n_cols {
            let (word, bit) = (j / 64, 1 << (j % 64));
            let Some(i) = (rank..n_rows).find(|&i| matrix[i * words + word] & bit != 0) else {
                continue;
            };
            for w in 0..words {
                matrix.swap(rank * words + w, i * words + w);
            }
            let (pivots, rest) = matrix.split_at_mut((rank + 1) * words);
            let pivot = &pivots[rank * words..];
            for row in rest.chunks_exact_mut(words).filter(|r| r[word] & bit != 0) {
                for (cell, value) in row.iter_mut().zip(pivot) {
                    *cell ^= value;
                }
            }
            rank += 1;
        }
        (rows, cols, count, rank)
    }

    for i in 0..3 {
        let entries = (0..16).map(|n| {
            let (a, b) = (n / 4, n % 4);
            let shares = [a, b, a ^ b];
            (shares[i], shares[(i + 1) % 3] * 4 + shares[(i + 2) % 3])
        });
        let (rows, cols, count, rank) = flattening(4, 16, entries);
        assert_eq!((rows, cols, count), (4, 16, 16));
        assert_eq!(rank, 4);
        assert_eq!(rank * count, rows * cols);
    }

    // The middle gap of the twelve-reading tape; zero weights are not removed.
    fn sums(weights: [i32; 6]) -> [i32; 729] {
        std::array::from_fn(|mut n| {
            weights
                .into_iter()
                .map(|w| {
                    let term = w * (n % 3) as i32;
                    n /= 3;
                    term
                })
                .sum::<i32>()
                .rem_euclid(3)
        })
    }
    let left = sums([1, -1, -1, 1, 0, -1]);
    let right = sums([0, -1, -1, 0, 0, 1]);
    for (phase, omit_zero) in [(0, false), (1, false), (0, true)] {
        let entries = (0..729).flat_map(|i| {
            let (prefix, suffixes) = (left[i], &right);
            (0..729).filter_map(move |j| {
                ((prefix + suffixes[j]) % 3 == phase && !(omit_zero && i == 0 && j == 0))
                    .then_some((i, j))
            })
        });
        let (rows, cols, count, rank) = flattening(729, 729, entries);
        assert_eq!((rows, cols), (729, 729));
        assert_eq!(count, 3usize.pow(11) - usize::from(omit_zero));
        if omit_zero {
            assert_eq!(rank, 4);
            assert_ne!(rank * count, rows * cols);
        } else {
            assert_eq!(rank, 3);
            assert_eq!(rank * count, rows * cols);
        }
    }
}

#[test]
fn cube_views_price_adaptation_and_leave_parity_unresolved() {
    fn project<const N: usize>(points: [[u8; 3]; N], [a, b]: [usize; 2]) -> [[u8; 2]; N] {
        let mut pairs = points.map(|p| [p[a], p[b]]);
        pairs.sort_unstable();
        pairs
    }

    fn classes<T: Ord>(mut records: [T; 6]) -> usize {
        records.sort_unstable();
        1 + records.windows(2).filter(|pair| pair[0] != pair[1]).count()
    }

    let [xy, xz, yz] = [[0, 1], [0, 2], [1, 2]];
    let faces = [xy, xz, yz];
    let scenes = core::array::from_fn(|i| {
        let [a, b] = faces[i / 2];
        [0, 1].map(|end| {
            let mut p = [0; 3];
            p[a] = end;
            p[b] = end ^ (i % 2) as u8;
            p
        })
    });
    let fixed = [(xy, xz), (xy, yz), (xz, yz)]
        .map(|(a, b)| classes(scenes.map(|s| (project(s, a), project(s, b)))));
    let first = classes(scenes.map(|s| project(s, xy)));
    let adaptive = classes(scenes.map(|s| {
        let p = project(s, xy);
        let follow = if p[0][0] == p[1][0] { yz } else { xz };
        (p, project(s, follow))
    }));
    assert_eq!(fixed, [5, 5, 5]);
    assert_eq!((first, adaptive), (4, 6));

    // A single fixed follow-up is enough when it reads the missing bit.
    let bits = [[0, 0], [0, 1], [1, 0], [1, 1]];
    let collisions = [0, 1].map(|follow| {
        bits.iter()
            .enumerate()
            .map(|(i, x)| {
                bits[i + 1..]
                    .iter()
                    .filter(|y| (x[0], x[follow]) == (y[0], y[follow]))
                    .count()
            })
            .sum::<usize>()
    });
    assert_eq!(collisions, [2, 0]);

    // Four equally likely arrival slots, compared to a fixed pair always on time.
    use core::cmp::Ordering::{Equal, Greater, Less};
    let timely_fixed = 4 * fixed.into_iter().max().unwrap();
    let compare = |on_time: usize| (on_time * adaptive + (4 - on_time) * first).cmp(&timely_fixed);
    assert_eq!(
        [0, 1, 2, 3, 4].map(compare),
        [Less, Less, Equal, Greater, Greater]
    );

    let parity = |tag| [[0, 0], [0, 1], [1, 0], [1, 1]].map(|[x, y]| [x, y, x ^ y ^ tag]);
    for face in faces {
        assert_eq!(project(parity(0), face), project(parity(1), face));
    }
}

// Complex linear forms, with each coefficient stored as (real, imaginary).
type PhaseForm = [(i64, i64); 3];

const EIGHT_FORMS: [PhaseForm; 8] = [
    [(1, 0), (0, 0), (1, 0)],
    [(1, 0), (0, 0), (-1, 0)],
    [(1, 0), (0, 0), (0, 1)],
    [(0, 0), (1, 0), (1, 0)],
    [(0, 0), (1, 0), (-1, 0)],
    [(0, 0), (1, 0), (0, 1)],
    [(3, 0), (4, 0), (5, 0)],
    [(3, 0), (0, 4), (5, 0)],
];

fn resilient_phase_bank() -> [PhaseForm; 10] {
    let [a, b, c, d, e, f, g, h] = EIGHT_FORMS;
    let i = [(2, 2), (0, 1), (3, 0)];
    let j = [i[1], i[0], i[2]];
    [a, b, c, d, e, f, g, h, i, j]
}

fn hermitian_row(c: PhaseForm) -> [i64; 9] {
    let cross = |i: usize, j: usize| {
        let ((a, b), (u, v)) = (c[i], c[j]);
        [2 * (a * u + b * v), 2 * (a * v - b * u)]
    };
    let [d1, d2, d3] = c.map(|(re, im)| re * re + im * im);
    let ([r12, i12], [r13, i13], [r23, i23]) = (cross(0, 1), cross(0, 2), cross(1, 2));
    [d1, d2, d3, r12, i12, r13, i13, r23, i23]
}

fn same_phase([a, b]: [i64; 2], [c, d]: [i64; 2]) -> bool {
    (a == 0 && b == 0 && c == 0 && d == 0) || (a * d == b * c && a * c + b * d > 0)
}

fn rank_mod_101<const M: usize, const N: usize>(mut a: [[i64; N]; M]) -> usize {
    let mut rank = 0;
    for j in 0..N {
        let Some(pivot) = (rank..M).find(|&i| a[i][j].rem_euclid(101) != 0) else {
            continue;
        };
        a.swap(rank, pivot);
        let (head, tail) = a.split_at_mut(rank + 1);
        let row = &head[rank];
        for target in tail {
            let (p, q) = (row[j], target[j]);
            for (t, r) in target[j..].iter_mut().zip(&row[j..]) {
                *t = (p * *t - q * r).rem_euclid(101);
            }
        }
        rank += 1;
    }
    rank
}

#[test]
fn fixed_angle_views_have_exact_certificates_and_losing_controls() {
    let four = [
        [(1, 0), (0, 0), (0, 0)],
        [(0, 0), (1, 0), (0, 0)],
        [(1, 0), (1, 0), (0, 0)],
        [(1, 0), (0, 1), (0, 0)],
    ];
    assert_eq!(rank_mod_101(four.map(hermitian_row)), 4);
    let rows = EIGHT_FORMS.map(hermitian_row);
    assert_eq!(rank_mod_101(rows), 8);
    assert!(rows.iter().all(|r| r[0] + r[1] - r[2] == 0));

    // In dimension five the Grassmannian has odd degree. With seven samples
    // all seven Wronskian coefficients are fixed (and all nine in dimension six).
    let choose_six_three = (4..=6).product::<u64>() / (1..=3).product::<u64>();
    assert_eq!(choose_six_three / 4, 5);
    fn tangent_rank<const N: usize>() -> usize {
        let evaluation: [[i64; N]; N] = std::array::from_fn(|i| {
            std::array::from_fn(|j| (i as i64 - (N / 2) as i64).pow(j as u32))
        });
        rank_mod_101(evaluation)
    }
    assert_eq!((tangent_rank::<7>(), tangent_rank::<9>()), (7, 9));

    for (i, [(a, b), (c, d), _]) in EIGHT_FORMS.into_iter().enumerate() {
        assert_eq!(same_phase([a + c, b + d], [a + 2 * c, b + 2 * d]), i < 7);
    }
    let (x, y) = ([1, 0, 1, 0, 0, 0], [1, 0, 2, 0, 0, 0]);
    let last_axis = [0, 0, 0, 0, 0, 1];
    for i in 0..6 {
        for j in i + 1..6 {
            assert_eq!(same_phase([x[i], x[j]], [y[i], y[j]]), (i, j) != (0, 2));
            assert_eq!(
                same_phase([last_axis[i], last_axis[j]], [-last_axis[i], -last_axis[j]]),
                j != 5
            );
        }
    }
}

#[test]
fn fixed_angle_views_correct_one_replaced_report() {
    let bank = resilient_phase_bank();
    let rows = bank.map(hermitian_row);
    assert!(rows.iter().all(|r| r[0] + r[1] - r[2] == 0));
    for kept in phase_margin::survivors() {
        assert_eq!(rank_mod_101(kept.map(|i| rows[i])), 8, "{kept:?}");
    }

    // The distinct rays (1,1,0) and (1,2,0) agree on the original seven.
    let [x, y] = [1, 2].map(|z2| bank.map(|[a, b, _]| [a.0 + z2 * b.0, a.1 + z2 * b.1]));
    let distance = |left: &[[i64; 2]], right: &[[i64; 2]]| {
        left.iter()
            .zip(right)
            .filter(|&(&a, &b)| !same_phase(a, b))
            .count()
    };
    assert_eq!(distance(&x[..7], &y[..7]), 0);
    assert_eq!(distance(&x, &y), 3);
    let mut received: [[i64; 2]; 9] = x[..9].try_into().unwrap();
    received[8] = y[8];
    assert_eq!([&x, &y].map(|word| distance(&word[..9], &received)), [1, 1]);
}

#[test]
fn fixed_angle_views_compare_noise_at_equal_bit_budget() {
    type Point = [f64; 6];
    let dot = |a: Point, b: Point| a.into_iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let unit = |a: Point| a.map(|v| v / dot(a, a).sqrt());
    let eight = EIGHT_FORMS.map(phase_margin::calibrated);
    let nine: [[Point; 2]; 9] = std::array::from_fn(|i| {
        let s = (i as f64 - 4.) / 4.;
        let a = unit(std::array::from_fn(|j| s.powi(j as i32)));
        let b = std::array::from_fn(|j| {
            if j == 0 {
                0.
            } else {
                j as f64 * s.powi(j as i32 - 1)
            }
        });
        let along = dot(a, b);
        [a, unit(std::array::from_fn(|j| b[j] - along * a[j]))]
    });
    let margin = |[a, b]: [Point; 2], x, y| {
        let (p, q, u, v) = (dot(a, x), dot(b, x), dot(a, y), dot(b, y));
        let (r, s) = (p.hypot(q), u.hypot(v));
        let eta = 0.1;
        (r.min(s) > 2. * eta).then(|| {
            (p * v - q * u).atan2(p * u + q * v).abs() - (eta / r).asin() - (eta / s).asin()
        })
    };
    let best = |bank: &[[Point; 2]], x, y| {
        bank.iter()
            .filter_map(|&rows| margin(rows, x, y))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let axis = |i| std::array::from_fn(|j| if i == j { 1. } else { 0. });
    let (b8, b9) = (std::f64::consts::TAU / 511., std::f64::consts::TAU / 255.);
    assert!(best(&eight, axis(0), axis(1)) > b8);
    assert!(best(&nine, axis(0), axis(1)) > b9);
    let (x, y) = (axis(2), unit([0., 0., 1., 1., 0., 0.]));
    assert!(dot(x, y) < (std::f64::consts::PI / 6.).cos());
    assert!(best(&eight, x, y) - b8 > 0.48);
    assert!(best(&nine, x, y) < 0.); // Even before charging for the phase bin.
    assert_eq!(margin(nine[4], x, y), None); // The central view is dark on both.
}

fn median_posterior(shares @ (u, v): (f64, f64), folded: bool, x: f64, left: bool) -> f64 {
    if !folded {
        return turned(shares, x, left);
    }
    let gap = (v - u) * x * (1. - x) * (2. * x - 1.);
    if left {
        x + gap / v
    } else {
        x - gap / (1. - v)
    }
}

#[test]
fn finite_camera_bit_budget_prices_the_shift_and_keeps_the_folded_tie() {
    // Accumulate whole subtrees inside the requested bin, splitting only
    // those cut by its edges. At depth 60 each remaining edge weighs < 3e-15.
    fn bin_mass(
        shares @ (u, v): (f64, f64),
        folded: bool,
        [a, b]: [f64; 2],
        [lo, hi]: [f64; 2],
        [mass, median]: [f64; 2],
        depth: usize,
    ) -> [f64; 2] {
        if b <= lo || a >= hi {
            return [0., 0.];
        }
        if a <= lo && hi <= b {
            return [mass, mass * median];
        }
        if depth == 60 {
            return [0., 0.];
        }
        let mid = lo + (hi - lo) * u;
        let left = bin_mass(
            shares,
            folded,
            [a, b],
            [lo, mid],
            [mass * v, median_posterior(shares, folded, median, true)],
            depth + 1,
        );
        let right = bin_mass(
            shares,
            folded,
            [a, b],
            [mid, hi],
            [
                mass * (1. - v),
                median_posterior(shares, folded, median, false),
            ],
            depth + 1,
        );
        [left[0] + right[0], left[1] + right[1]]
    }

    let shares @ (_, v) = shares();
    let loss = |[total, inner]: [f64; 2]| inner.min(total - inner);
    for folded in [false, true] {
        let bin = |n: u32, i: u32, shift: f64| {
            let a = f64::from(i) / f64::from(n) + shift;
            let b = a + 1. / f64::from(n);
            let part = |range| bin_mass(shares, folded, range, [0., 1.], [1., 0.5], 0);
            let [p, x] = part([a, b.min(1.)]);
            let [q, y] = part([0., (b - 1.).max(0.)]);
            [p + q, x + y]
        };
        let pixel = (0..16).map(|i| loss(bin(16, i, 0.))).sum::<f64>();
        let prefix = (0..16)
            .map(|word| {
                let (mass, median) = (0..4).rev().fold((1., 0.5), |(mass, median), bit| {
                    let left = word & (1 << bit) == 0;
                    (
                        mass * if left { v } else { 1. - v },
                        median_posterior(shares, folded, median, left),
                    )
                });
                loss([mass, mass * median])
            })
            .sum::<f64>();
        let (mut announced, mut hidden) = (0., 0.);
        for i in 0..8 {
            let a @ [p, x] = bin(8, i, 0.);
            let b @ [q, y] = bin(8, i, 1. / 16.);
            announced += (loss(a) + loss(b)) / 2.;
            hidden += loss([(p + q) / 2., (x + y) / 2.]);
        }
        let expected = if folded {
            [0.5; 4]
        } else {
            [0.449797319, 0.449853137, 0.461432758, 0.465889937]
        };
        for (actual, expected) in [pixel, prefix, announced, hidden].into_iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-9, "{actual} vs {expected}");
        }
    }
    let (lo, hi) = (0.75_f64.powi(3), (13.0_f64 / 16.).powi(3));
    assert!(lo < 0.5 && 0.5 < hi);
    assert_eq!(loss([hi - lo, 0.5 - lo]), 149. / 4096.);
}

#[test]
fn mirrored_heartbeat_separates_only_with_a_distinguishing_readout() {
    // Bracket rho by 1.324 and 1.325 in rho^3 - rho - 1. The first
    // volume cut 1/(1+rho) lies in (.430,.431); the second, 1/rho, exceeds .75.
    let (lo, hi) = (1324_i64, 1325_i64);
    let f = |r: i64| r.pow(3) - 1_000_000 * r - 1_000_000_000;
    assert!(f(lo) < 0 && f(hi) > 0);
    assert!(430 * (1000 + hi) < 1_000_000 && 431 * (1000 + lo) > 1_000_000);
    assert!(750 * hi < 1_000_000);

    // V3(n/d) > m/1000 iff 1000²(d−n)³ < (1000−m)²d³.
    let above = |n: i64, d: i64, m: i64| 1_000_000 * (d - n).pow(3) < (1000 - m).pow(2) * d.pow(3);
    let bin = |n, d| {
        if !above(n, d, 430) {
            'A'
        } else {
            assert!(above(n, d, 431) && !above(n, d, 750));
            'B'
        }
    };

    let readings = [2_i64, -2].map(|z| {
        let xy = bin(9, 25);
        let xz = bin(9 + z * z, 25);
        let oblique = bin((3 + z).pow(2), 50);
        let coarse_phase = if z < -3 {
            '-'
        } else if z >= 3 {
            '+'
        } else {
            'F'
        };
        let phase_sign = if z > 0 { '+' } else { '-' };
        [xy, xy, xz, phase_sign, oblique, coarse_phase]
    });
    assert_eq!(
        readings,
        [
            ['B', 'B', 'B', '+', 'B', 'F'],
            ['B', 'B', 'B', '-', 'A', 'F']
        ]
    );
}

#[test]
fn point_exchange_keeps_depth_and_receipt_separate() {
    use std::f64::consts::{FRAC_PI_2, TAU};

    let (g, _) = shares();
    let rho = morph::ring::Plastic::RHO;
    let p = [rho.powi(-3), rho.powi(-4), rho.powi(-5)];
    let starts = [0., p[0], p[0] + p[1]];
    let rank = |word: &[usize]| {
        word.iter()
            .rev()
            .fold(0.5, |tail, &i| starts[i] + p[i] * tail)
    };
    let [x, v] = [rank(&[1, 2]), rank(&[2, 0])];
    let y = g * (1. + (x - starts[1]) / p[1]);
    let locate = |rank| (rank >= starts[1]) as usize + (rank >= starts[2]) as usize;
    let local = |i: usize, rank: f64| (rank - starts[i]) / p[i];
    let cartesian = |half: f64, angle: f64, depth: f64| {
        let radius = (1. - half * half).sqrt();
        [radius * angle.cos(), radius * angle.sin(), half * depth]
    };
    let interval = |y: f64, angle: f64, depth: Option<f64>| {
        let h = depth?;
        if !(0. ..1.).contains(&y) || !(0. ..TAU).contains(&angle) || !(-1. ..=1.).contains(&h) {
            return None;
        }
        let cuts = [0., g, 2. * g, 1.];
        let i = cuts[1..].partition_point(|&end| end <= y);
        let x = starts[i] + p[i] * (y - cuts[i]) / (cuts[i + 1] - cuts[i]);
        Some(cartesian((1. - x).cbrt(), angle, h))
    };
    let bisect = |x: f64, angle, h| {
        let (mut lo, mut hi) = (0_f64, 1_f64);
        for _ in 0..54 {
            let mid = (lo + hi) / 2.;
            if mid.powi(3) < 1. - x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let half = (lo + hi) / 2.;
        let radius = ((1. - half) * (1. + half)).sqrt();
        let (sin, cos) = f64::sin_cos(angle);
        [radius * cos, radius * sin, h * half]
    };
    let middle = |y, h| bisect(p[0] + p[1] * (y / g - 1.), 0., h);
    let close = |a: [f64; 3], b: [f64; 3]| {
        let error_sq = a
            .into_iter()
            .zip(b)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f64>();
        assert!(error_sq < 1e-24);
    };
    let plus = interval(y, 0., Some(0.5)).unwrap();
    let minus = interval(y, 0., Some(-0.5)).unwrap();
    close(plus, middle(y, 0.5));
    close(minus, middle(y, -0.5));
    assert!((plus[0] - 0.752_998).abs() < 5e-7);
    assert!(plus[2] > 0.32 && minus[2] < -0.32);
    assert_eq!((&plus[..2], plus[2].abs()), (&minus[..2], minus[2].abs()));
    assert!(interval(y, 0., None).is_none());
    assert!(interval(1., 0., Some(0.5)).is_none());

    // The echo and reply use the same six strokes, with different core work.
    let start = [vec![1, 2], vec![0], vec![2], vec![2, 0]];
    let exchange_words = |reply| {
        let mut words = start.clone();
        let mut crossings = Vec::new();
        let mut stroke = |words: &mut [Vec<usize>; 4], from: usize, to: usize| {
            if words[from].is_empty() || words[to].len() == 3 {
                return false;
            }
            let letter = words[from].remove(0);
            words[to].insert(0, letter);
            if (from, to) == (1, 2) || (from, to) == (2, 1) {
                crossings.push((from, to, letter));
            }
            true
        };
        for (from, to) in [(0, 1), (1, 2), (2, 3)] {
            assert!(stroke(&mut words, from, to));
        }
        assert!(!stroke(&mut words, 2, 3)); // BCA is full.
        if reply {
            words[3].swap(0, 1);
        }
        for (from, to) in [(3, 2), (2, 1), (1, 0)] {
            assert!(stroke(&mut words, from, to));
        }
        (words, crossings)
    };
    let (echo, crossings) = exchange_words(false);
    assert_eq!(echo, start);
    assert_eq!(crossings, [(1, 2, 1), (2, 1, 1)]);

    let (after, crossings) = exchange_words(true);
    assert_eq!(crossings, [(1, 2, 1), (2, 1, 2)]);
    let x = 1. - (1. - plus[0].powi(2) - plus[1].powi(2)).sqrt().powi(3);
    let [i, j] = [locate(x), locate(v)];
    let next_x = starts[j] + p[j] * local(i, x);
    let next_v = starts[i] + p[i] * local(j, v);
    close(
        cartesian((1. - next_x).cbrt(), 0., 0.5),
        bisect(rank(&after[0]), 0., 0.5),
    );
    close(
        cartesian((1. - next_v).cbrt(), FRAC_PI_2, -0.5),
        bisect(rank(&after[3]), FRAC_PI_2, -0.5),
    );
}
