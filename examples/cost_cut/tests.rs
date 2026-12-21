use super::*;

fn pair(cheap: usize, dear: usize) -> Costs {
    Costs { cheap, dear }
}

fn share(c: Costs) -> f64 {
    branch_masses(c)[0]
}

#[test]
fn trying_every_cut_agrees_with_capacity_and_cheapest_leaf() {
    for (cheap, dear) in [
        (1, 1),
        (1, 2),
        (2, 3),
        (1, 3),
        (2, 5),
        (3, 4),
        (1, 7),
        (5, 5),
    ] {
        let c = pair(cheap, dear);
        let (all, proved) = (tried(c, 600), best(c, 600));
        let full = capacity(c, 600);
        let joint = bill(c, 600, |n| joint_cut(c, &full, n));
        assert_eq!(joint.worst, all.worst, "{cheap}:{dear}");
        assert_eq!(joint.sum, all.sum, "{cheap}:{dear}");
        assert_eq!(all.worst, proved.worst, "{cheap}:{dear}");
        assert_eq!(all.sum, proved.sum, "{cheap}:{dear}");
    }
}

#[test]
fn filling_to_capacity_can_waste_a_cheaper_split() {
    let c = pair(1, 2);
    let full = capacity(c, 6);
    let fill = |n: usize| {
        let t = full.partition_point(|&count| count < n as u128);
        (full[t - c.cheap] as usize).min(n - 1)
    };
    let joint = |n| joint_cut(c, &full, n);
    let (a, b) = (bill(c, 6, fill), bill(c, 6, joint));
    assert_eq!((fill(6), joint(6)), (5, 4));
    assert_eq!((a.worst[6], b.worst[6]), (5, 5));
    assert_eq!((a.sum[6], b.sum[6]), (24, 23));
}

#[test]
fn repeated_setup_reverses_the_frozen_golden_advantage() {
    const N: usize = 1024;
    let golden = share_rule(branch_masses(pair(1, 2)));
    let totals = |c| {
        let (g, h) = (bill(c, N, &golden), bill(c, N, halving));
        (g.sum[N], h.sum[N], g.worst[N], h.worst[N])
    };
    let (g, h, gw, hw) = totals(pair(1, 2));
    let (g_tests, h_tests, _, _) = totals(pair(1, 1));
    assert_eq!((h - g, g_tests - h_tests), (536, 461));
    assert_eq!((gw, hw), (16, 20));

    let c = pair(6, 7);
    assert_eq!(totals(c), (68_329, 66_560, 86, 70));
    let full = capacity(c, N as u128);
    let repriced = bill(c, N, |n| joint_cut(c, &full, n));
    assert_eq!(repriced.worst[N], 68);
    let optimum = tried(c, N);
    assert_eq!(repriced.worst, optimum.worst);
    assert_eq!(repriced.sum, optimum.sum);
}

#[test]
fn reversing_prices_changes_the_useful_side_not_the_minimax_cost() {
    const TOP: usize = 64;
    let half = share_rule([0.5; 2]);
    let golden = branch_masses(pair(1, 2));
    let rules = [
        share_rule([0.5; 2]),
        share_rule(golden),
        share_rule([golden[1], golden[0]]),
    ];
    // First cut differing from half (size, half cut, new cut), then the
    // first excess bill (size, optimum, bill), then the bill at 64.
    for (left, right, expected) in [
        (
            1,
            2,
            [
                (None, Some((5, 4, 5)), 12),
                (Some((5, 2, 3)), None, 10),
                (Some((3, 2, 1)), Some((3, 3, 4)), 16),
            ],
        ),
        (
            2,
            1,
            [
                (None, Some((3, 3, 4)), 12),
                (Some((5, 2, 3)), Some((3, 3, 4)), 16),
                (Some((3, 2, 1)), None, 10),
            ],
        ),
        (
            1,
            1,
            [
                (None, None, 6),
                (Some((5, 2, 3)), Some((8, 3, 4)), 8),
                (Some((3, 2, 1)), Some((8, 3, 4)), 8),
            ],
        ),
    ] {
        // `tried` and `bill` apply the given costs in field order.
        let costs = pair(left, right);
        let optimal = tried(costs, TOP).worst;
        assert_eq!(optimal, tried(pair(right, left), TOP).worst);
        for (rule, expected) in rules.iter().zip(expected) {
            let paid = bill(costs, TOP, rule).worst;
            let first_cut = (2..=TOP)
                .map(|n| (n, half(n), rule(n)))
                .find(|&(_, a, b)| a != b);
            let first_loss = (2..=TOP)
                .map(|n| (n, optimal[n], paid[n]))
                .find(|&(_, best, bill)| bill != best);
            assert_eq!(
                (first_cut, first_loss, paid[TOP]),
                expected,
                "{left}:{right}"
            );
        }
    }
}

#[test]
fn whole_plastic_leaves_can_match_a_mass_without_matching_the_cut() {
    use morph::ring::Plastic;

    // Coefficients in (ρ², ρ, 1). Multiplication by t = 1/ρ.
    type Mass = [i32; 3];
    fn t([a, b, c]: Mass) -> Mass {
        [c, a, b - c]
    }
    fn split(h: usize, mass: Mass, leaves: &mut Vec<Mass>) {
        if h < 3 {
            leaves.push(mass);
        } else {
            let right = t(t(mass));
            split(h - 3, t(right), leaves);
            split(h - 2, right, leaves);
        }
    }

    let one = [0, 0, 1];
    for (h, count) in capacity(pair(2, 3), 12).into_iter().enumerate() {
        let mut leaves = Vec::with_capacity(count as usize);
        split(h, one, &mut leaves);
        assert_eq!(leaves.len() as u128, count);

        // Add each leaf to every previous subset. The last sum is the entire prefix.
        let mut sums = Vec::with_capacity(1 << leaves.len());
        sums.push([0; 3]);
        for leaf in leaves {
            for i in 0..sums.len() {
                sums.push(std::array::from_fn(|j| sums[i][j] + leaf[j]));
            }
            assert_ne!(sums.last(), Some(&t(one)));
        }
        // In sums, bit i of the index marks leaf i. A disk mask must
        // contain a bulk mask and fit inside a skin mask to keep every yes.
        let skin = t(one);
        let disk = t(skin);
        let bulk = t(disk);
        let separate = [bulk, disk, skin].map(|mass| sums.contains(&mass));
        assert_eq!(separate, [h >= 3, h >= 3, h >= 5], "tick {h}");
        let masks = |target| {
            sums.iter()
                .enumerate()
                .filter_map(move |(mask, &mass)| (mass == target).then_some(mask))
        };
        let nested = masks(disk).any(|d| {
            let contains_bulk = masks(bulk).any(|b| b & d == b);
            contains_bulk && masks(skin).any(|s| s & d == d)
        });
        assert_eq!(nested, h >= 7, "nested readings at tick {h}");

        // Rebase each mass on the deadline. Plastic stores ascending powers:
        // these are counts at costs h, h−1, h−2, in that order.
        let inventory = |[c, b, a]: Mass| {
            let mass = Plastic([a, b, c].map(i128::from));
            (0..h)
                .try_fold(mass, |x, _| x.checked_mul_rho())
                .expect("small inventories fit i128")
                .0
        };
        let fits = |need: [i128; 3], have: [i128; 3]| {
            need.into_iter()
                .zip(have)
                .all(|(n, m)| (0..=m).contains(&n))
        };
        // Every increase and the unmarked remainder must have nonnegative counts.
        let [b, d, s, supply] = [bulk, disk, skin, one].map(inventory);
        assert_eq!(
            nested,
            fits(b, d) && fits(d, s) && fits(s, supply),
            "tick {h}"
        );

        let mut target = one;
        for _ in 0..=11 {
            let available = fits(inventory(target), supply);
            assert_eq!(sums.contains(&target), available, "{target:?} by tick {h}");
            target = t(target);
        }
    }
}

#[test]
fn moving_cut_carries_the_turns_not_the_endpoint_average() {
    use morph::cut::transport;

    let pale = branch_masses(pair(2, 3))[1];
    let orange = share(pair(1, 5));
    let power = LogScale::from_factor(5.0 / 2.0).unwrap();
    let half = power.fraction(0.5).unwrap();
    let middle = transport(pale, half).unwrap();
    let point = |c: f64| c / (1.0 - c * (1.0 - c));
    let [start, now, end] = [pale, middle, orange].map(point);
    let blend = (start + end) / 2.0;
    println!("area: {start:.6} → {now:.6} → {end:.6}; gate {orange:.6}, blend {blend:.6}");
    assert!(blend < orange && orange < now);
    assert!((start - orange * orange).abs() < 1e-14);

    // Independently keep the actual interval, outside in, one turn at a time.
    let interval = |cut: f64, turns: usize| {
        let (mut lo, mut hi) = (0.0, 1.0);
        for i in 0..turns {
            let boundary = lo + cut * (hi - lo);
            if i % 2 == 0 {
                lo = boundary;
            } else {
                hi = boundary;
            }
        }
        (lo, hi)
    };
    assert!(interval(0.60, 4).0 < 0.754);
    assert!(interval(0.58, 4).1 > 0.755);
    assert!(interval(0.58, 6).0 > 0.755);
    for turns in [4, 6] {
        let (lo, hi) = interval(middle, turns);
        println!("{turns} turns: [{lo:.6}, {hi:.6})");
    }

    let finish = transport(middle, half).unwrap();
    assert!((finish - orange).abs() < 1e-14);
    let back = transport(finish, half.inverse()).unwrap();
    assert!((transport(back, half.inverse()).unwrap() - pale).abs() < 1e-14);
    for i in 0..=32 {
        let s = f64::from(i) / 32.0;
        let forward = transport(pale, power.fraction(s).unwrap()).unwrap();
        let undo = power.inverse().fraction(1.0 - s).unwrap();
        let backward = transport(orange, undo).unwrap();
        let (lo, hi) = interval(forward, 48);
        assert!((lo - point(backward)).abs() < 1e-14 && hi - lo < 1e-14);
    }
}

#[test]
fn moving_cut_distinguishes_ownership_from_uncertainty() {
    // On the hundredths grid, the shared end is a possible sample only
    // when the reported range includes it.
    let cells = Partition::from_ends(&[75, 100]).unwrap();
    let owners = |ranks: std::ops::RangeInclusive<u64>| {
        ranks.fold([false; 2], |mut seen, rank| {
            seen[cells.locate(rank).unwrap().0] = true;
            seen
        })
    };
    assert_eq!(owners(73..=74), [true, false]);
    assert_eq!(owners(73..=75), [true, true]);
    assert_eq!(owners(73..=76), [true, true]);
    assert_eq!(owners(75..=76), [false, true]);
    assert_eq!(cells.locate(100), None);

    // Enclose a complex address, using independent cuts on the two axes.
    let t = share(pair(1, 5));
    let z = [-0.25_f64, t];
    let mut lower = z.map(f64::floor);
    let mut upper = lower.map(|x| x + 1.0);
    for n in 1..=32 {
        for (axis, cut) in [t.powi(3), t].into_iter().enumerate() {
            let mid = lower[axis] + cut * (upper[axis] - lower[axis]);
            if z[axis] < mid {
                upper[axis] = mid;
            } else {
                lower[axis] = mid;
            }
            assert!((lower[axis]..upper[axis]).contains(&z[axis]));
        }
        let [dx, dy] = [0, 1].map(|i| upper[i] - lower[i]);
        assert!(dx.hypot(dy) <= std::f64::consts::SQRT_2 * t.powi(n) + 1e-14);
    }
}

#[test]
fn moving_cut_reads_the_intermediate_child() {
    use morph::ring::Plastic;

    let one = Plastic([1, 0, 0]);
    let t = |n| (0..n).fold(one, |x, _| x.checked_div_rho().unwrap());
    let read = |Plastic([_, j, l]): Plastic, m| [j, l].map(|v| v.rem_euclid(m));
    let enter = |x: Plastic, origin, cost| {
        (0..cost).fold(x.checked_sub(origin).unwrap(), |y, _| {
            y.checked_mul_rho().unwrap()
        })
    };
    let marks = [t(6), t(6).checked_add(t(14)).unwrap()];
    let in_a = marks.map(|x| enter(x, Plastic::default(), 3));
    let in_ab = in_a.map(|x| enter(x, t(3), 4));
    assert_eq!(in_ab, [Plastic::default(), t(7)]);
    let parity = |x| read(x, 2);
    assert_eq!(parity(marks[0]), parity(marks[1]));
    assert_ne!(parity(in_a[0]), parity(in_a[1]));
    assert_eq!(parity(in_ab[0]), parity(in_ab[1]));
    for (x, local) in marks.into_iter().zip(in_ab) {
        let back = t(6).checked_add(t(7).checked_mul(local).unwrap()).unwrap();
        assert_eq!(back, x);
    }

    // Count actual ties with the same two reported coefficients.
    for m in 2..=16 {
        for cost in 3..=7 {
            let observe = |i| read(enter(Plastic([i, -3, 2]), t(6), cost), m);
            let baseline = observe(0);
            let ties = (0..m).filter(|&i| observe(i) == baseline).count();
            assert_eq!(ties, if cost == 7 && m % 2 == 0 { 2 } else { 1 });
        }
    }
}

#[test]
fn moving_cut_passes_local_time_into_each_child() {
    // Endpoints computed from the leaf back out, with no blend clock.
    let place = |cuts: &[f64], path: usize, offset: f64| {
        cuts.iter().enumerate().rev().fold(offset, |x, (i, &c)| {
            if path >> i & 1 == 0 {
                c * x
            } else {
                c + (1.0 - c) * x
            }
        })
    };
    // Read the address back from a position, assigning a seam to the right.
    let read = |cuts: &[f64], x: f64| {
        let (mut lo, mut hi, mut path) = (0.0, 1.0, 0_usize);
        for (i, &c) in cuts.iter().enumerate() {
            let mid = lo + c * (hi - lo);
            if x < mid {
                hi = mid;
            } else {
                path |= 1 << i;
                lo = mid;
            }
        }
        (path, (x - lo) / (hi - lo))
    };
    // Walk the same path from the root, using only this fork and the carried odds.
    let travel = |from: &[f64], to: &[f64], path: usize, offset: f64, time: f64| {
        let mut odds = split::from_weights(time, 1.0 - time).unwrap();
        let (mut lo, mut width) = (0.0, 1.0);
        for (i, (&a, &b)) in from.iter().zip(to).enumerate() {
            let [s, rest] = split::shares(odds);
            let cut = rest * a + s * b;
            let (p, q) = if path >> i & 1 == 0 {
                width *= cut;
                (a, b)
            } else {
                lo += width * cut;
                width *= 1.0 - cut;
                (1.0 - a, 1.0 - b)
            };
            odds = odds.compose(split::from_weights(q, p).unwrap()).unwrap();
        }
        lo + width * offset
    };
    let first = [0.5, 0.5];
    let last = [0.75, 0.75];
    // Right cell at the second seam, versus resetting both clocks.
    let carried = travel(&first, &last, 2, 0.0, 0.5);
    let reset = place(&[0.625; 2], 2, 0.0);
    assert!((carried - 26.0 / 64.0).abs() < 1e-14);
    assert!(reset < 0.4 && 0.4 < carried);

    let a = [0.5, 0.75, 0.25, 0.5, 0.625, 0.375];
    let b = [0.75, 0.25, 0.625, 0.375, 0.5, 0.5];
    let halves = [0.5; 6];
    for path in 0..1 << a.len() {
        for offset in [0.0, 0.375] {
            let start = place(&a, path, offset);
            let end = place(&b, path, offset);
            let (word, fraction) = read(&a, start);
            let middle = place(&halves, word, fraction);
            let (word, fraction) = read(&halves, middle);
            assert_eq!(place(&b, word, fraction), end);
            let (word, fraction) = read(&b, end);
            assert_eq!((word, fraction), (path, offset));
            assert_eq!(place(&a, word, fraction), start);
            for s in [0.25, 0.5, 0.75] {
                let now = travel(&a, &b, path, offset, s);
                assert!((now - ((1.0 - s) * start + s * end)).abs() < 1e-14);
                assert!((now - travel(&b, &a, path, offset, 1.0 - s)).abs() < 1e-14);
            }
        }
    }
}

#[test]
fn moving_cut_returns_the_width_but_translates_the_mark() {
    use morph::ring::Plastic;

    let one = Plastic([1, 0, 0]);
    let power = |n| (0..n).fold(one, |x, _| x.checked_div_rho().unwrap());
    // Carry the actual left end and width through each fork, not the net exponent.
    let cell = |left: Plastic, turns: &str| {
        let (mut origin, mut width) = (Plastic::default(), one);
        for turn in turns.bytes() {
            let first = width.checked_mul(left).unwrap();
            if turn == b'L' {
                width = first;
            } else {
                origin = origin.checked_add(first).unwrap();
                width = width.checked_sub(first).unwrap();
            }
        }
        (origin, width)
    };
    let shifts = ["LLR", "RLL"].map(|turns| {
        let (a, p) = cell(power(2), turns);
        let (b, q) = cell(power(1), turns);
        assert_eq!((p, q), (power(7), power(7)));
        b.checked_sub(a).unwrap()
    });
    assert_eq!(shifts, [power(5), power(6)]);
    let difference = shifts[0].checked_sub(shifts[1]).unwrap();
    assert_eq!(difference, power(10));
    assert_eq!(difference.norm(), Some(1));

    let (a, p) = cell(power(2), "RR");
    let (b, q) = cell(power(1), "RR");
    let gain = power(4);
    assert_eq!(p.checked_mul(gain), Some(q));
    let shift = one.checked_sub(gain).unwrap();
    assert_eq!(gain.checked_mul(a).unwrap().checked_add(shift), Some(b));

    let readings = |x: Plastic| {
        let y = x.checked_mul(gain).unwrap();
        let z = y.checked_mul(gain).unwrap();
        [x.0[0], y.0[0], z.0[0]]
    };
    let parity = shifts.map(|x| readings(x).map(|n| n.rem_euclid(2)));
    assert_eq!(parity, [[0, 1, 0], [0, 0, 1]]);
    let filled = shifts.map(|x| Plastic([x.0[0], 0, 0]));
    assert_eq!(filled.map(|x| readings(x)[1].rem_euclid(2)), [0, 0]);
    for m in 2_i128..=8 {
        for n in 0..m.pow(3) {
            let x = [n % m, n / m % m, n / (m * m)];
            let [a, b, c] = readings(Plastic(x)).map(|v| v.rem_euclid(m));
            assert_eq!([a, a + 2 * b + c, a + b].map(|v| v.rem_euclid(m)), x);
        }
    }
}

#[test]
fn moving_cut_switches_to_plastic_after_three_levels() {
    let cycle = [share(pair(2, 3)), share(pair(1, 5))];
    let mut long: f64 = 0.5;
    let live: [f64; 12] = std::array::from_fn(|_| {
        let short = 1.0 - long;
        let outside = long * if long * long < short { short } else { long };
        let current = long;
        long = outside.max(1.0 - outside);
        current
    });
    assert_eq!(&live[..4], &[0.5, 0.75, 9.0 / 16.0, 193.0 / 256.0]);

    // Independently subdivide corresponding intervals. A right turn puts
    // the longer child on the right at the next fork in both trees.
    let width = |path: usize, keep: usize| {
        let (mut lo, mut hi) = (0.0, 1.0);
        let mut face_right = false;
        for (i, &a) in live.iter().enumerate() {
            let long = if i < keep { a } else { cycle[i % 2] };
            let left = if face_right { 1.0 - long } else { long };
            let mid = lo + left * (hi - lo);
            face_right = path >> i & 1 != 0;
            if face_right {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        hi - lo
    };
    let mut worst = [1.0_f64; 4];
    for path in 0..1 << live.len() {
        let original = width(path, live.len());
        for (keep, factor) in worst.iter_mut().enumerate() {
            let changed = width(path, keep);
            *factor = factor.max(original / changed).max(changed / original);
        }
    }
    assert!(worst[..3].iter().all(|&k| k > 1.01));
    assert!(worst[3] < 1.01);
    let axis = (1.0 - live[3]) / (1.0 - cycle[1]);
    assert!(axis < 1.01 && axis.powi(3) > 1.01);

    // A mismatch going to zero can still double that factor again and again.
    let mut stretch = 1.0;
    for j in 1..=64 {
        let growing = 0.5 * (1.0 + 1.0 / f64::from(j + 1));
        stretch *= growing / 0.5;
        assert!((stretch - f64::from(j + 2) / 2.0).abs() < 1e-12);
    }
}

#[test]
fn collective_cut_speed_from_the_same_address_at_every_depth() {
    let metric = |c: f64| {
        let q = c * (1.0 - c);
        (3.0 + 2.0 * q + 4.0 * q * q) / (1.0 + 2.0 * q).powi(3)
    };
    let pale = branch_masses(pair(2, 3))[1];
    let orange = share(pair(1, 5));
    for c in [pale, 0.5, 0.6, 0.7, orange] {
        const DEPTH: usize = 14;
        let widths: [f64; DEPTH + 1] =
            std::array::from_fn(|j| c.powi(j as i32) * (1.0 - c).powi((DEPTH - j) as i32));
        let mut end = 0.0;
        let mut energy = 0.0;
        let (mut mean, mut relative) = (0.0, 0.0);
        for word in 0_usize..1 << DEPTH {
            // Read the innermost turn first, differentiating each child map.
            let (mut x, mut speed) = (0.0, 0.0);
            for bit in 0..DEPTH {
                (x, speed) = if word & (1 << bit) == 0 {
                    (c * x, x + c * speed)
                } else {
                    (c + (1.0 - c) * x, 1.0 - x + (1.0 - c) * speed)
                };
            }
            assert!((end - x).abs() < 1e-12);
            let right = word.count_ones() as usize;
            let width = widths[DEPTH - right];
            end += width;
            // Use the mean tail c inside this cell, not its left edge:
            // differentiate x + width*c to include the unseen turns.
            let slope = (DEPTH - right) as f64 / c - right as f64 / (1.0 - c);
            let v = speed + width * (1.0 + c * slope);
            energy += v * v;
            // Variance equals half the mean squared pair difference, even
            // measured from a frame moving eight units per unit cut.
            let shifted = v - 8.0;
            let delta = shifted - mean;
            mean += delta / (word + 1) as f64;
            relative += delta * (shifted - mean);
        }
        assert!((end - 1.0).abs() < 1e-12);
        let count = (1 << DEPTH) as f64;
        assert!((energy / count - metric(c)).abs() < 1e-4);
        assert!((relative / count - (metric(c) - 1.0)).abs() < 1e-4);
    }

    // Midpoint quadrature: distance, and energy for unit cut speed.
    let leg = |a: f64, b: f64, drift_cost: f64| {
        let step = (b - a) / 1024.0;
        let (mut length, mut cost) = (0.0, 0.0);
        for i in 0..1024 {
            let g = metric(a + (f64::from(i) + 0.5) * step) - drift_cost;
            length += g.sqrt() * step.abs();
            cost += g * step.abs();
        }
        (length, cost)
    };
    for (b, e) in [(0.5, orange), (orange, 0.5)] {
        let arrivals = [0.0, 1.0].map(|discount| {
            let (first, left) = leg(pale, b, discount);
            let (last, right) = leg(b, e, discount);
            let arrival = first / (first + last);
            let best = (first + last).powi(2);
            let even = ((b - pale).abs() + (e - b).abs()) * (left + right);
            println!("via {b:.6} at {arrival:.6}: cost {best:.8}, even cut {even:.8}");
            assert!(best < even);
            for i in 1..100 {
                let time = f64::from(i) / 100.0;
                assert!(first * first / time + last * last / (1.0 - time) >= best);
            }
            arrival
        });
        assert!(arrivals[1] < arrivals[0]);
    }

    let gap = |c: f64| {
        let [x, y, z] = [c * c, c, c + (1.0 - c) * c];
        assert!(((y - x) - (z - y)).abs() < 1e-14);
        y - x
    };
    let double = LogScale::from_factor(2.0).unwrap();
    for c in [pale, 0.5, 1.0 - pale] {
        let q = gap(c);
        assert!((q - gap(1.0 - c)).abs() < 1e-14);
        let inner = c * (c + (1.0 - c) * c);
        assert!(((inner - c * c) / q - c).abs() < 1e-14);
        let ratio = gap(morph::cut::transport(c, double).unwrap()) / q;
        assert!(((3.0 - (1.0 + 4.0 * ratio).sqrt()) / 2.0 - c).abs() < 1e-14);
    }

    for discount in [0.0, 1.0] {
        // Read only gaps, always choosing the smaller root.
        let h = |q: f64| {
            let lower = 0.5 - (0.25 - q).sqrt();
            leg(0.5, lower, discount).0.powi(2)
        };
        let delta = leg(pale, 0.5, discount).0;
        let next = |old, now| 2.0 * now - old + 2.0 * delta * delta;
        let [a, b, c] = [pale, 0.5, 1.0 - pale].map(|cut| h(gap(cut)));
        assert!((next(a, b) - c).abs() < 1e-14);
        assert!((next(c, b) - a).abs() < 1e-14);
        // From the middle, a reversal at c returns to b, not four times c.
        assert!((next(b, c) - 4.0 * c).abs() < 1e-14);
        assert!(next(b, c) > b);
    }
}

fn leg_gains() -> [[LogScale; 2]; 5] {
    [-2., -1., 0., 1., 2.].map(|charge| {
        [Orientation::Forward, Orientation::Reciprocal]
            .map(|way| CubicStep::new(charge, way).unwrap().scale())
    })
}

fn gap(odds: LogScale) -> f64 {
    let [c, d] = split::shares(odds);
    c * d
}

#[test]
fn collective_cut_uses_the_rounded_contrast_to_aim_a_second_read() {
    let gain = |q| CubicStep::new(q, Orientation::Forward).unwrap().scale();
    let (golden, plastic) = (gain(2.0), gain(1.0));
    let dot = |a: &[f64; 16], b: &[f64; 16]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let norm = |v: &[f64; 16]| dot(v, v).sqrt();
    let read = |x: f64| (x + 0.5).floor();
    for start in [golden, golden.inverse()] {
        let span = 46.0 * gap(start.compose(plastic).unwrap());
        let shortest = (span * span - 16.0).sqrt();
        if start == golden {
            assert!(9.0 < shortest && span < 10.0);
        } else {
            assert!(10.5 < shortest && span < 11.5);
        }
        // On the 144-dimensional diagonal every component reads zero.
        let diagonal = [0.0, 0.5, 1.0].map(|t| read(-0.49 + t * span / 12.0));
        assert_eq!(diagonal, [0.; 3]);

        let check = |a: &[f64; 16], b: &[f64; 16]| {
            let raw = std::array::from_fn(|i| b[i] - a[i]);
            assert_eq!(dot(&raw, &raw) < 100.0, start == golden);
            let contrast = std::array::from_fn(|i| read(b[i]) - read(a[i]));
            let size = norm(&contrast);
            let row = contrast.map(|x| x / size);
            // A sensor that can round the contrast once needs no second pass.
            assert_eq!(read(dot(&row, &raw)) <= 10.0, start == golden);

            let (x, y) = (dot(&row, a), dot(&row, b));
            let span = read(y) - read(x);
            let first = match span {
                9.0 => Some(golden.inverse()),
                10.0 => None,
                11.0 | 12.0 => Some(golden),
                _ => panic!("span outside the calibrated trial"),
            };
            let action = first.unwrap_or_else(|| {
                let shifted = read(y - 0.5) - read(x - 0.5);
                if span + shifted <= 20.0 {
                    golden.inverse()
                } else {
                    golden
                }
            });
            assert_eq!(gap(start.compose(action).unwrap()), 0.25);
            first
        };

        // Two histories with the same full rounded triple and learned reread.
        let (origin, tail) = if start == golden {
            (0., 0.)
        } else {
            (-0.48, 0.95)
        };
        let mut displacement = [tail; 16];
        displacement[0] = (span * span - 15. * tail * tail).sqrt();
        let [a, mid, b] = [0., 0.5, 1.].map(|t| displacement.map(|x| origin + t * x));
        for (mark, position) in [(&a, 0.), (&mid, 5.), (&b, 10.)] {
            assert_eq!(read(mark[0]), position);
            assert!(mark[1..].iter().all(|&x| read(x) == 0.));
        }
        assert_eq!(check(&a, &b), None);

        for axes in 1..=16 {
            let direction = std::array::from_fn(|i| {
                if i < axes {
                    (-1.0_f64).powi(i as i32) * (i + 1) as f64
                } else {
                    0.0
                }
            });
            let length = norm(&direction);
            let displacement = direction.map(|x| x * span / length);
            for phase in 0..16 {
                let a = std::array::from_fn(|i| ((i + phase) % 16) as f64 / 16.0);
                let b = std::array::from_fn(|i| a[i] + displacement[i]);
                let _ = check(&a, &b);
            }
        }
    }
}

#[test]
fn collective_cut_reads_the_action_at_23_pixels_but_not_at_24() {
    let gain = |q| CubicStep::new(q, Orientation::Forward).unwrap().scale();
    let (golden, plastic) = (gain(2.0), gain(1.0));
    let [small, large] = [golden, golden.inverse()].map(|start| {
        let [c, d] = split::shares(start.compose(plastic).unwrap());
        // Locate the actual cuts without the folded forecast.
        [c * c, c, c + d * c]
    });
    let image = |[x, y, z]: [f64; 3], n: f64, offset: f64| {
        [x, y, z].map(|p| (offset + n * (p - x) + 0.5).floor() as i32)
    };
    for marks in [small, large] {
        assert_eq!(image(marks, 23., -0.3)[1], 5);
    }
    assert_eq!(image(small, 24., 0.15), [0, 5, 11]);
    assert_eq!(image(large, 24., -0.47), [0, 5, 11]);
    // All component readings collide. Project the unrounded vectors
    // onto the unit edge direction instead, at the same grid pitch.
    for (marks, start) in [(small, golden), (large, golden.inverse())] {
        let vectors = |offset| marks.map(|p| [offset + (p - marks[0]) * 23.0 / 4.0; 16]);
        let middle = if start == golden { 1.0 } else { 2.0 };
        assert_eq!(vectors(0.10)[1].map(f64::round), [middle; 16]);
        let vectors = vectors(0.05);
        let rounded = vectors.map(|v| v.map(f64::round));
        assert_eq!(rounded, [[0.; 16], [1.; 16], [3.; 16]]);
        let along = |v: &[f64; 16]| (v.iter().sum::<f64>() / 4.0).round() as i32;
        let action = match along(&vectors[2]) - along(&vectors[0]) {
            9 | 10 => golden.inverse(),
            11 | 12 => golden,
            _ => panic!("span outside the calibrated trial"),
        };
        assert_eq!(gap(start.compose(action).unwrap()), 0.25);
    }

    for pixels in 1..=24 {
        let n = f64::from(pixels);
        let [lo, hi] = [small, large].map(|p| n * (p[2] - p[0]));
        if pixels == 23 {
            assert_eq!([lo.floor(), lo.ceil()], [9., 10.]);
            assert_eq!([hi.floor(), hi.ceil()], [11., 12.]);
        } else {
            // Exhibit identical triples at every smaller scale. Nudge
            // the midpoint off any half-pixel tie, keeping both ends.
            let j = lo.ceil();
            let shared = |marks, span: f64| {
                let slack = 1.0 - (j - span).abs();
                assert!(slack > 0.0);
                image(marks, n, (j - span) / 2.0 + slack / 4.0)
            };
            assert_eq!(shared(small, lo), shared(large, hi));
        }
    }
    assert!(33.0 * ((large[2] - large[0]) - (small[2] - small[0])) > 2.0);
}

#[test]
fn collective_cut_one_gap_prices_a_reversible_trial_after_a_gain_change() {
    let gains = leg_gains();
    let forecast = |q: f64, step| {
        let a = (1.0 - 4.0 * q).sqrt();
        let b = split::margin(step).abs();
        [1.0 + a * b, 1.0 - a * b].map(|den| q * (1.0 - b * b) / (den * den))
    };
    let reliable = |[lo, hi]: [f64; 2], floor, error| lo >= floor && hi - lo > 2.0 * error;
    for &start in gains.iter().flatten() {
        for &step in gains.iter().flatten() {
            let [lo, hi] = forecast(gap(start), step);
            let separation = hi - lo;
            assert!(!reliable([lo, hi], lo, separation / 2.0));
            assert_eq!(reliable([lo, hi], lo, 0.0), start.ln() * step.ln() != 0.0);
            for odds in [start, start.inverse()] {
                let end = odds.compose(step).unwrap();
                let predicted = if odds.ln() * step.ln() > 0.0 { lo } else { hi };
                assert!((gap(end) - predicted).abs() < 1e-14);
                let halfway = odds.compose(step.fraction(0.5).unwrap()).unwrap();
                assert!(gap(halfway) >= lo - 1e-14);
                let back = end.compose(step.inverse()).unwrap();
                assert!((back.ln() - odds.ln()).abs() < 1e-14);
            }
        }
    }

    let gain = |q| CubicStep::new(q, Orientation::Forward).unwrap().scale();
    let golden = gain(2.0);
    let plastic = gain(1.0);
    let choose = |floor, error| {
        gains
            .iter()
            .flatten()
            .copied()
            .filter(|&step| reliable(forecast(gap(golden), step), floor, error))
            .map(|step| 2.0 * step.ln().abs())
            .min_by(f64::total_cmp)
    };
    assert_eq!(choose(0.21, 0.01), Some(2.0 * plastic.ln()));
    assert_eq!(choose(0.21, 0.016), None);
    assert_eq!(choose(0.205, 0.016), Some(-2.0 * gain(-1.0).ln()));
    for start in [golden, golden.inverse()] {
        let trial = start.compose(plastic).unwrap();
        let measured = gap(trial);
        assert!(measured >= 0.21);
        for &step in gains.iter().flatten() {
            assert_eq!(
                reliable(forecast(gap(start), step), 0.21, 0.01),
                step == plastic || step == plastic.inverse()
            );
        }
        let [lo, hi] = forecast(gap(start), plastic);
        assert!(lo + 0.01 < 0.23 && 0.23 < hi - 0.01);
        let decode = |report| {
            if (lo - 0.01..=lo + 0.01).contains(&report) {
                Some(true)
            } else if (hi - 0.01..=hi + 0.01).contains(&report) {
                Some(false)
            } else {
                None
            }
        };
        assert_eq!(decode(0.23), None);
        let expected = if start == golden { lo } else { hi };
        assert!((measured - expected).abs() < 1e-14);
        for report in [expected - 0.01, expected + 0.01] {
            let left_heavier = decode(report).unwrap();
            assert_eq!(left_heavier, start == golden);
            let back = trial.compose(plastic.inverse()).unwrap();
            let action = if left_heavier {
                golden.inverse()
            } else {
                golden
            };
            assert!((gap(back.compose(action).unwrap()) - 0.25).abs() < 1e-14);
        }
        println!("plastic trial gap {measured:.6}; undo, then restore even odds");
    }
}

#[test]
fn collective_cut_projective_ticks_preserve_log_intervals_not_absolute_grants() {
    let cut = |u, v| split::shares(split::from_weights(u, v).unwrap())[0];
    assert_eq!(cut(1., 1.), cut(2., 2.));
    assert_ne!(cut(2., 1.), cut(3., 2.));
    for pair in [[0., 0.], [1., -1.], [1., 0.], [0., 1.]] {
        assert!(split::from_weights(pair[0], pair[1]).is_none());
    }
    for step in leg_gains().into_iter().flatten() {
        let k = step.factor().unwrap();
        let log_odds = |c| split::from_weights(c, 1.0 - c).unwrap().ln();
        let endpoints = [0.25, 0.5];
        let moved = endpoints.map(|c| cut(k * c, 1.0 - c));
        for (c, after) in endpoints.into_iter().zip(moved) {
            let odds = split::from_weights(c, 1.0 - c).unwrap();
            let [u, v] = split::shares(odds.compose(step).unwrap());
            assert!((u - after).abs() < 1e-14);
            assert!((cut(3.0 * u, 3.0 * v) - after).abs() < 1e-14);
        }
        let length = |[a, b]: [f64; 2]| log_odds(b) - log_odds(a);
        assert!((length(moved) - length(endpoints)).abs() < 1e-14);

        // In the chart [U : U−V] equal legs land at infinity.
        let points = [0, 1, 2, 3].map(|n| {
            let u = k.powi(n);
            [u, u - 1.0]
        });
        let det = |[x, y]: [f64; 2], [u, v]: [f64; 2]| x * v - y * u;
        let [a, b, c, d] = points;
        let denominator = det(a, b) * det(c, d);
        if k == 1.0 {
            assert_eq!(denominator, 0.0);
        } else {
            let trace = det(a, c) * det(b, d) / denominator;
            assert!((trace - 2.0 - k - k.recip()).abs() < 1e-13);
        }
    }
}

#[test]
fn collective_cut_prices_switching_without_rebuilding_the_legs() {
    use morph::paid_read::price_read;

    let gains = leg_gains();
    for &left in gains.iter().flatten() {
        for &right in gains.iter().flatten() {
            let start = left.compose(right.inverse()).unwrap();
            let old = gap(start);
            for &step in gains.iter().flatten() {
                let k = step.factor().unwrap();
                for change in [step, step.inverse()] {
                    let now = start.compose(change).unwrap();
                    let y = 1.0 / gap(now) - 2.0;
                    let repeat = 1.0 / (2.0 + (k + k.recip()) * y - (1.0 / old - 2.0));
                    let again = gap(now.compose(change).unwrap());
                    let other = gap(now.compose(change.inverse()).unwrap());
                    assert!((repeat - again).abs() < 1e-14);
                    assert!((old - other).abs() < 1e-14);

                    // A finer split names the better leg without the action log.
                    let inner = split::shares(now)[0] * gap(now);
                    let move_left = (2.0 * inner < gap(now)) == (k > 1.0);
                    let action = if move_left { step } else { step.inverse() };
                    let chosen = gap(now.compose(action).unwrap());
                    assert!((chosen - repeat.max(old)).abs() < 1e-14);
                }
            }
        }
    }

    // The two possible widths are exactly 20 and 25 hundredths by φ² + φ⁻² = 3.
    let golden = CubicStep::new(2., Orientation::Forward).unwrap().scale();
    let moves = [golden, golden.inverse()];
    let widths = moves.map(|first| {
        moves.map(|second| {
            let width = 100.0 * gap(first.compose(second).unwrap());
            let exact = if first == second { 20 } else { 25 };
            assert!((width - f64::from(exact)).abs() < 1e-12);
            exact
        })
    });
    for (minimum, stop, informed) in [(20, 0, 0), (21, 4, 0), (25, 4, 0), (26, 8, 8)] {
        let rows = widths.map(|row| row.map(|w| if w < minimum { 4 } else { 0 }));
        let quote = price_read(&rows, 2, 1).unwrap();
        assert_eq!((quote.stop, quote.informed), (stop, informed));
        assert_eq!(quote.buy, stop != informed);
        assert!(!price_read(&rows, 2, 2).unwrap().buy);
        let same_gap = [0, 1].map(|i| rows[0][i] + rows[1][i]);
        assert!(!price_read(&[same_gap], 2, 0).unwrap().buy);
        println!("minimum {minimum}/100: buy side at fee 1? {}", quote.buy);
    }
}

#[test]
fn collective_cut_crossing_and_bounce_have_the_same_gap_record() {
    let gains = leg_gains();
    for &left in gains.iter().flatten() {
        for &right in gains.iter().flatten() {
            let odds = left.compose(right.inverse()).unwrap();
            let reversed = left.inverse().compose(right).unwrap();
            let cut = |ratio: LogScale| split::shares(ratio)[0];
            let gaps = |c: f64| {
                let first = c * c;
                let last = c + c * (1.0 - c);
                [c - first, last - c, last - first]
            };
            let gain = odds.fraction(0.125).unwrap().factor().unwrap();
            let mut previous = None;
            let mut forecast: Option<f64> = None;
            // Start and end together. One track crosses at each visit to
            // unity, the other stays on the original side throughout.
            for i in -16_i32..=16 {
                let phase = 8 - i.abs();
                let power = f64::from(phase.abs()) / 8.0;
                let side = if phase > 0 { reversed } else { odds };
                let through = cut(side.fraction(power).unwrap());
                let bounce = cut(odds.fraction(power).unwrap());
                for (a, b) in gaps(through).into_iter().zip(gaps(bounce)) {
                    assert!((a - b).abs() < 1e-14);
                }
                let reading = 1.0 / gaps(bounce)[0] - 2.0;
                if let Some(expected) = forecast {
                    // The visible turnaround is at i = 0. The two hidden
                    // ones, at ±8, must not interrupt the forecast.
                    let miss = (expected - reading).abs() > 1e-12;
                    assert_eq!(miss, i == 1 && left != right);
                }
                forecast = previous.map(|old| (gain + gain.recip()) * reading - old);
                previous = Some(reading);
                let distinct = phase > 0 && left != right;
                // Split the first gap once more, or install unity odds
                // inside the left child instead of repeating the root.
                let finer = |c| c * gaps(c)[0];
                assert_eq!((finer(through) - finer(bounce)).abs() > 1e-14, distinct);
                assert_eq!((through / 2.0 - bounce / 2.0).abs() > 1e-14, distinct);
            }
        }
    }
}

#[test]
fn golden_remainder_is_a_pure_shrinking_power() {
    let phi = (1.0 + 5f64.sqrt()) / 2.0;
    // Below budget 41 the binary64 product is still exact to about 1e-8.
    let early = remainder(pair(1, 2), share(pair(1, 2))).into_iter();
    for (t, _, d) in early.take_while(|r| r.0 <= 40) {
        let power = phi.powi(-(t as i32 + 1));
        assert!((d.abs() - power).abs() < 1e-7 && d.abs() < 0.24, "{t} {d}");
    }
}

/// The note's envelope: the form below is divided by the growth factor at
/// every budget, and it bounds the remainder from the first budget on.
#[test]
fn plastic_and_supergolden_remainders_stay_under_a_shrinking_envelope() {
    for (cheap, dear, root_sum) in [(2, 3, 0.0), (1, 3, 1.0)] {
        let c = pair(cheap, dear);
        let growth = share(c).powf(-1.0 / cheap as f64);
        let (s, m) = (root_sum - growth, 1.0 / growth);
        let d: Vec<f64> = remainder(c, share(c)).iter().map(|r| r.2).collect();
        let form = |t: usize| d[t + 1] * d[t + 1] - s * d[t + 1] * d[t] + m * d[t] * d[t];
        let envelope = (form(0) / (m - s * s / 4.0)).sqrt();
        assert!(envelope < 0.44, "{cheap}:{dear} {envelope}");
        for (t, value) in d[..40].iter().enumerate() {
            assert!(
                (form(t + 1) - m * form(t)).abs() < 1e-9,
                "{cheap}:{dear} {t}"
            );
            assert!(value.abs() <= envelope);
        }
    }
}

#[test]
fn rounded_cuts_at_the_six_ratios_match_both_optima_to_fifty_thousand() {
    for (cheap, dear) in [(1, 1), (1, 2), (2, 3), (1, 3), (1, 4), (1, 5)] {
        let c = pair(cheap, dear);
        let (rule, proved) = (
            bill(c, 50_000, share_rule(branch_masses(c))),
            best(c, 50_000),
        );
        assert_eq!(rule.worst, proved.worst);
        assert_eq!(rule.sum, proved.sum);
    }
}

#[test]
fn rounding_the_golden_share_down_or_up_instead_of_nearest_misses_early() {
    let c = pair(1, 2);
    let (kept, proved) = (share(c), best(c, 100));
    let first_miss = |round: fn(f64) -> f64| {
        let rule = bill(c, 100, |n| {
            (round(n as f64 * kept) as usize).clamp(1, n - 1)
        });
        (2..=100).find(|&n| rule.worst[n] != proved.worst[n])
    };
    assert_eq!(first_miss(f64::floor), Some(3));
    assert_eq!(first_miss(f64::ceil), Some(5));
}

#[test]
fn a_growing_remainder_misses_at_the_first_full_size_half_a_unit_off() {
    for (cheap, dear, miss) in [(2, 5, 120), (3, 4, 32)] {
        let c = pair(cheap, dear);
        let first = remainder(c, share(c))
            .into_iter()
            .find(|r| r.2.abs() >= 0.5);
        assert_eq!(first.map(|r| r.1), Some(miss));
        let (rule, proved) = (bill(c, 200, share_rule(branch_masses(c))), best(c, 200));
        let wrong = (2..=200).find(|&n| rule.worst[n] != proved.worst[n]);
        assert_eq!(wrong, Some(miss as usize));
        let mean_miss = (2..=200).find(|&n| rule.sum[n] != proved.sum[n]);
        assert_eq!(mean_miss, wrong);
        assert_eq!(rule.sum[miss as usize] - proved.sum[miss as usize], 1);
    }
}

#[test]
fn full_size_census_stops_before_its_limit() {
    // Equal costs hit the limit exactly; 3:4 crosses it between two budgets.
    for (c, last_budget) in [(pair(1, 1), 39), (pair(3, 4), 140)] {
        let full = remainder(c, share(c));
        let &(t, size, _) = full.last().unwrap();
        assert_eq!(t, last_budget);
        assert!(size < 1 << 40);
    }
}

#[test]
fn smallest_ranges_and_bad_arguments() {
    let c = pair(1, 2);
    assert_eq!(capacity(c, 1), [1]);
    assert_eq!(best(c, 1).worst, [0, 0]);
    assert_eq!(bill(c, 2, share_rule(branch_masses(c))).worst, [0, 0, 2]);
    assert_eq!(
        bill(pair(1, 64), 3, share_rule(branch_masses(pair(1, 64)))).worst[3],
        65
    );
    let text = |s: &str| Some(s.to_string());
    assert!(costs(None, None).is_ok());
    assert!(costs(text("64"), text("64")).is_ok());
    assert!(costs(text("1"), None).is_err());
    assert!(costs(text("0"), text("2")).is_err());
    assert!(costs(text("3"), text("2")).is_err());
    assert!(costs(text("1"), text("65")).is_err());
    assert!(costs(text("x"), text("2")).is_err());
    assert!(find("Cargo.toml", "", c).is_err());
    assert!(find("Cargo.toml", "no such text anywhere", c).is_err());
    assert!(find("no/such/file", "x", c).is_err());
}
