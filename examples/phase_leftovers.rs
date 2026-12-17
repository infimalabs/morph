//! What six endpoints reveal about a shared motion and its winding.
//! Coordinates are Eisenstein integers a + bω, where ω² = −1 − ω.

type Point = (i32, i32);
const HEX: [Point; 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];

fn mul((a, b): Point, (c, d): Point) -> Point {
    (a * c - b * d, a * d + b * c - b * d)
}
fn conj((a, b): Point) -> Point {
    (a - b, -b)
}
fn shortest(d: i32) -> i32 {
    (d + 3).rem_euclid(6) - 3
}

fn identities() {
    let step = HEX[1];
    for i in 0..6 {
        assert_eq!(mul(HEX[i], step), HEX[(i + 1) % 6]);
    }
    let rev = conj(step);
    assert_ne!(step, rev);
    assert_eq!((step.0 + rev.0, step.1 + rev.1), HEX[0]);
    let cube = |v| mul(mul(v, v), v);
    assert_eq!((cube(step), cube(rev)), (HEX[3], HEX[3]));
    println!(
        "z=exp(i*pi/9): z^3 and z^-3 are distinct conjugates summing to 1. For x=z+z^-1, x^3-3x=z^3+z^-3=1. +/-20 degrees give the same positive x."
    );
    println!(
        "Three hexagon steps forward or backward = (-1,0): z^9=-1, z^18=1. One endpoint, opposite paths."
    );
    let pole = HEX[3].0;
    assert_eq!((pole.pow(3) - 2 * pole, 1 + pole), (1, 0));
    println!(
        "At q=2, (-1)^3-2*(-1)=1. Both the split and the circle chart exclude m=-1; the point has norm 1. At q=3 the positive scale is not this pole."
    );
    println!(
        "1/6 and 5/6: arithmetic midpoint 1/2, circular midpoint 0. An extra whole turn leaves the same endpoint in both encodings."
    );
}

#[test]
fn hexagon_common_flip_requires_a_fixed_pickup() {
    // Twice the ordinary dot product in the Eisenstein coordinates.
    let dot = |a, b| {
        let (r, s) = mul(conj(a), b);
        2 * r - s
    };
    let shell = |mut x: [Point; 6]| {
        x.sort_unstable();
        x
    };
    let gram = |x: &[Point; 6]| x.map(|a| x.map(|b| dot(a, b)));
    let edges = |x: &[Point; 6]| [(0, 1), (1, 2), (2, 0)].map(|(a, b)| dot(x[a], x[b]));
    let fixed = |x: &[Point; 6]| dot(HEX[0], x[0]);
    let commit = |mask: usize, order: [usize; 3]| {
        let mut staged = HEX;
        for i in order {
            if mask & (1 << i) != 0 {
                (staged[i], staged[i + 3]) = (HEX[i + 3], HEX[i]);
            }
        }
        staged
    };
    let states: [[Point; 6]; 8] = std::array::from_fn(|mask| commit(mask, [0, 1, 2]));
    let relative = states.each_ref().map(edges);
    let anchors = states.each_ref().map(fixed);
    let base = relative[0];
    let whole = shell(HEX);
    let prestate = gram(&HEX);
    for (mask, state) in states.iter().enumerate() {
        assert_eq!(*state, commit(mask, [2, 1, 0]));
        assert_eq!(shell(*state), whole);
        assert_eq!(gram(state) == prestate, mask == 0 || mask == 7);
        assert_eq!(dot(state[0], state[0]), 2); // A co-moving pickup.
        for j in 0..8 {
            assert_eq!(relative[mask] == relative[j], mask == j || mask ^ j == 7);
            assert_eq!(
                (relative[mask], anchors[mask]) == (relative[j], anchors[j]),
                mask == j
            );
        }

        // Decode from measured rows only. The third edge is a parity check.
        let changed = std::array::from_fn::<_, 3, _>(|i| relative[mask][i] != base[i]);
        assert_eq!(changed[2], changed[0] ^ changed[1]);
        let a = anchors[mask] < 0;
        let b = a ^ changed[0];
        let c = b ^ changed[1];
        assert_eq!(
            usize::from(a) + 2 * usize::from(b) + 4 * usize::from(c),
            mask
        );
    }
    // Exposing the first edit of a three-writer batch is a different protocol.
    assert_eq!(relative[7], base);
    assert_eq!(
        std::array::from_fn::<_, 3, _>(|i| relative[1][i] != base[i]),
        [true, false, true]
    );

    // A torn write changes only the antipodal label, outside all three edges.
    let mut torn = HEX;
    torn[3] = HEX[0];
    assert_ne!(shell(torn), whole);
    assert_eq!(relative[0], edges(&torn));
    assert_eq!(anchors[0], fixed(&torn));
    assert_eq!([prestate[0][3], dot(torn[0], torn[3])], [-2, 2]);
}

fn trial(name: &str, starts: [i32; 2], steps: [i32; 6], ticks: usize, shared: bool) {
    let mut hits = [0; 3];
    let mut delays = [0; 3];
    let mut false_alarms = [0; 3];
    for mask in 0..64 {
        let mut last: [i32; 6] = std::array::from_fn(|i| starts[(mask >> i) & 1]);
        let mut alarmed = [false; 3];
        for t in 0..ticks {
            let mut sums = [0; 3];
            for (v, dv) in last.iter_mut().zip(steps) {
                let next = (*v + dv).rem_euclid(6);
                let diff = next - *v;
                sums[0] += diff;
                sums[1] += shortest(diff);
                sums[2] += mul(HEX[next as usize], conj(HEX[*v as usize])).1;
                *v = next;
            }
            assert_eq!(sums[1], sums[2]); // Only steps −1, 0, +1 here.
            for (i, sum) in sums.into_iter().enumerate() {
                if sum >= 6 && !alarmed[i] {
                    alarmed[i] = true;
                    if shared {
                        hits[i] += 1;
                        delays[i] += t;
                    } else {
                        false_alarms[i] += 1;
                    }
                }
            }
        }
    }
    for (i, label) in ["raw fraction", "wrapped fraction", "unit vector"]
        .into_iter()
        .enumerate()
    {
        print!("{name} | {label} | {}/64 hits | mean delay ", hits[i]);
        match (delays[i], hits[i]) {
            (_, 0) => print!("-"),
            (n, d) if n % d == 0 => print!("{}", n / d),
            (n, d) => print!("{n}/{d}"),
        }
        println!(" | {} false", false_alarms[i]);
    }
}

fn winding() {
    println!(
        "\nSigned net displacement in sixths, six sites starting at zero. A snapshot keeps every site's final endpoint; a history reads each site every tick."
    );
    println!(
        "path | actual | snapshot alone | + local counters | + shared counter | history alone"
    );
    for (name, ticks, steps) in [
        ("still", 6, [0; 6]),
        ("one lap per site", 6, [1; 6]),
        ("mixed", 7, [-2, 1, -1, 0, -1, 2]),
    ] {
        let (mut ends, mut laps) = ([0_i32; 6], [0; 6]);
        let (mut crossings, mut history) = (0, 0);
        for _ in 0..ticks {
            for i in 0..6 {
                let before = ends[i];
                let moved = before + steps[i];
                ends[i] = moved.rem_euclid(6);
                laps[i] += moved.div_euclid(6);
                crossings += moved.div_euclid(6);
                history += shortest(ends[i] - before);
            }
        }
        let actual = ticks * steps.iter().sum::<i32>();
        let local = laps
            .into_iter()
            .zip(ends)
            .map(|(k, e)| 6 * k + e)
            .sum::<i32>();
        let pooled = 6 * crossings + ends.iter().sum::<i32>();
        assert_eq!([local, pooled, history], [actual; 3]);
        println!(
            "{name} | {actual} | ambiguous (residues {ends:?}) | {local} | {pooled} | {history}"
        );
    }
    assert_eq!(shortest(3), shortest(-3));
    println!(
        "Still and one lap per site have the same final snapshot and elapsed time. Moving one whole lap from one site to another also preserves the shared counter: it cannot recover each site's turns."
    );
    println!(
        "Consecutive per-site readings: largest symmetric bound is 2/6 turn on this grid (strictly below half a turn in general). At +3 or -3 sixths one site reports 0 -> 3 either way; totals differ by a whole turn."
    );
}

#[cfg(test)]
mod torus {
    use super::{HEX, conj, mul, shortest};

    // Row-major 3×3. Cut these edges to leave a path from 0 down the
    // first column and across each row. The two seams come first.
    const CUT: [(usize, usize); 10] = [
        (2, 0),
        (5, 3),
        (8, 6),
        (6, 0),
        (7, 1),
        (8, 2),
        (1, 4),
        (2, 5),
        (4, 7),
        (5, 8),
    ];

    fn lift(phase: &[i32; 9]) -> Option<([i32; 9], [i32; 10])> {
        let step = |u: usize, v: usize| {
            let d = shortest(phase[v] - phase[u]);
            (d != -3).then_some(d)
        };
        let mut height = [0; 9];
        for v in 1..9 {
            let u = if v % 3 == 0 { v - 3 } else { v - 1 };
            height[v] = height[u] + step(u, v)?;
        }
        let mut turns = [0; 10];
        for (t, (u, v)) in turns.iter_mut().zip(CUT) {
            *t = (height[u] + step(u, v)? - height[v]) / 6;
        }
        Some((height, turns))
    }

    // Independent playback: match each relative rotor to a legal move.
    fn walk(phase: &[i32], path: &[usize]) -> i32 {
        let at = |i: usize| HEX[phase[i] as usize];
        path.windows(2)
            .map(|w| {
                let r = mul(conj(at(w[0])), at(w[1]));
                (-2..=2_i32)
                    .find(|d| HEX[d.rem_euclid(6) as usize] == r)
                    .unwrap()
            })
            .sum()
    }

    #[test]
    fn local_closure_leaves_two_periods() {
        let mut periods = std::collections::BTreeSet::new();
        for mut code in 0..3_i32.pow(8) {
            let mut phase = [0; 9];
            for p in &mut phase[1..] {
                *p = 2 * (code % 3);
                code /= 3;
            }
            let (_, jumps) = lift(&phase).unwrap();
            let right = |v| if v % 3 == 2 { v - 2 } else { v + 1 };
            let down = |v| (v + 3) % 9;
            let flat =
                (0..9).all(|v| walk(&phase, &[v, right(v), down(right(v)), down(v), v]) == 0);
            let p = walk(&phase, &[0, 1, 2, 0]) / 6;
            let q = walk(&phase, &[0, 3, 6, 0]) / 6;
            assert_eq!(flat, jumps == [p, p, p, q, q, q, 0, 0, 0, 0]);
            assert_eq!(jumps == [0; 10], flat && (p, q) == (0, 0));
            if flat {
                periods.insert((p, q));
            }
        }
        assert_eq!(periods.len(), 9); // Each component is −1, 0 or 1.
        let mut half = [0; 9];
        half[8] = 3;
        assert_eq!(lift(&half), None);
    }

    // The vertex is supplied at restart. Only the order of horizontal
    // versus vertical seam crossings needs more than the cut counts.
    #[derive(Default, Debug, PartialEq)]
    struct Record {
        cuts: [i32; 10],
        order: i32,
    }

    fn order_states(m: i32) -> i32 {
        let (mut a, mut b) = (m, 2 * 3 * 3);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        m / a
    }

    // Only a (horizontal laps mod d) comes back from a previous chunk.
    // Cut zero's slot holds the carry of all horizontal laps instead.
    fn scan(path: &[usize], mut a: i32, d: i32, mut add: impl FnMut(usize, i32)) -> i32 {
        for w in path.windows(2) {
            let Some(i) = CUT.iter().position(|&(u, v)| w == [u, v] || w == [v, u]) else {
                continue;
            };
            let sign = if w[0] == CUT[i].0 { 1 } else { -1 };
            if i < 3 {
                let next = a + sign;
                add(0, next.div_euclid(d));
                a = next.rem_euclid(d);
            } else if i < 6 {
                add(CUT.len(), sign * a);
            }
            if i != 0 {
                add(i, sign);
            }
        }
        a
    }

    impl Record {
        fn laps(&self) -> (i32, i32) {
            (self.cuts[..3].iter().sum(), self.cuts[3..6].iter().sum())
        }

        fn record<const N: usize>(chunks: [&[usize]; N], m: i32) -> Self {
            let mut r = Self::default();
            let d = order_states(m);
            let mut a = 0;
            for path in chunks {
                a = scan(path, a, d, |i, change| {
                    let (slot, period) = match i {
                        0 => (&mut r.cuts[0], m / d),
                        i if i == CUT.len() => (&mut r.order, d),
                        _ => (&mut r.cuts[i], m),
                    };
                    *slot = (*slot + change).rem_euclid(period);
                });
            }
            // First read of the counters: recover the omitted seam count.
            r.cuts[0] = (d * r.cuts[0] + a - r.cuts[1] - r.cuts[2]).rem_euclid(m);
            r
        }

        fn then(mut self, next: Self, m: i32) -> Self {
            let cross = self.laps().0 * next.laps().1;
            self.order = (self.order + next.order + cross).rem_euclid(order_states(m));
            for (a, b) in self.cuts.iter_mut().zip(next.cuts) {
                *a = (*a + b).rem_euclid(m);
            }
            self
        }

        fn area(&self, end: usize, m: i32) -> i32 {
            let (a, b) = self.laps();
            let (x, y) = ((end % 3) as i32, (end / 3) as i32);
            let loops = CUT.iter().zip(self.cuts).map(|(&(u, v), n)| {
                let x = (u % 3) as i32;
                let y = (u / 3) as i32;
                n * if u / 3 == v / 3 { -6 * y } else { 2 * x }
            });
            let seams = 9 * (2 * self.order - a * b);
            (loops.sum::<i32>() + seams + 3 * (a * y - b * x) - x * y).rem_euclid(m)
        }
    }

    fn check_record(path: &[usize], m: i32) -> Record {
        let record = Record::record([path], m);
        let end = *path.last().unwrap();
        // Shoelace on unwrapped unit steps, closing at the origin.
        let (mut x, mut y, mut area) = (0, 0, 0);
        for w in path.windows(2) {
            let [u, v] = [w[0] as i32, w[1] as i32];
            let dx = (v % 3 - u % 3 + 1).rem_euclid(3) - 1;
            let dy = (v / 3 - u / 3 + 1).rem_euclid(3) - 1;
            area += x * dy - y * dx;
            x += dx;
            y += dy;
        }
        assert_eq!(record.area(end, m), area.rem_euclid(m));
        for (a, b) in CUT {
            let mut phase = [0; 9];
            phase[a] = 2;
            phase[b] = 4;
            let (height, turns) = lift(&phase).unwrap();
            let laps: i32 = turns.iter().zip(record.cuts).map(|(t, n)| t * n).sum();
            let answer = height[end] + 6 * laps;
            assert_eq!((answer - walk(&phase, path)).rem_euclid(6 * m), 0);
        }
        record
    }

    #[test]
    fn choosing_the_phase_picture_after_restart_can_read_every_cut_bit() {
        let from_root: [&[usize]; 9] = [
            &[0],
            &[0, 1],
            &[0, 1, 2],
            &[0, 3],
            &[0, 3, 4],
            &[0, 3, 4, 5],
            &[0, 3, 6],
            &[0, 3, 6, 7],
            &[0, 3, 6, 7, 8],
        ];
        let mut path = vec![0];
        for mask in 0_u16..1 << CUT.len() {
            path.truncate(1);
            for (i, (a, b)) in CUT.into_iter().enumerate() {
                if mask & (1 << i) != 0 {
                    path.extend_from_slice(&from_root[a][1..]);
                    path.extend(from_root[b].iter().rev());
                }
            }
            let saved = Record::record([&path], 2);
            for (i, n) in saved.cuts.iter().enumerate() {
                assert_eq!(*n, i32::from((mask >> i) & 1));
            }
            let end = path.len() - 1;
            path.extend([2, 8, 7]); // Restart at 0, cross both seams backwards.
            let resumed = saved.then(Record::record([&path[end..]], 2), 2);
            assert_eq!(resumed, check_record(&path, 2));
        }
    }

    #[test]
    fn seam_order_changes_area_without_changing_any_phase_answer() {
        // One lap each way round the two axes, in opposite orders.
        let xy = [0, 1, 2, 0, 3, 6, 0];
        let yx = [0, 3, 6, 0, 1, 2, 0];
        for (m, states) in [(2, 1), (6, 1), (8, 4), (5, 5)] {
            // Restart at the common vertex between laps. A passive
            // writer sees exactly the same directed edges in either order.
            let [first, second] = [&xy, &yx].map(|path| {
                let resumed = Record::record([&path[..=3], &path[3..]], m);
                assert_eq!(resumed, check_record(path, m));
                resumed
            });
            assert_eq!(first.cuts, second.cuts);
            assert_eq!(first == second, states == 1);
            let mut path = vec![0];
            let mut areas = std::collections::BTreeSet::new();
            for _ in 0..=states {
                let r = check_record(&path, m);
                assert_eq!(r.cuts, [0; 10]);
                areas.insert(r.area(0, m));
                path.extend_from_slice(&xy[1..]);
                path.extend(yx[..6].iter().rev());
            }
            assert_eq!(areas.len(), states);
            assert_eq!(order_states(m) as usize, states);

            // Force a positive carry, then borrow across both seams
            // and finish away from the origin at vertex (2,1).
            for _ in 0..states {
                path.extend([1, 2, 0]);
            }
            path.extend([2, 8, 5, 3, 4, 7, 1, 2, 5, 3, 6, 0, 1, 4, 5]);
            let whole = check_record(&path, m);
            for i in 0..path.len() {
                let (left, right) = (&path[..=i], &path[i..]);
                // Restart with just the active digit and the same sinks,
                // or start two independent recorders and join at the end.
                assert_eq!(Record::record([left, right], m), whole);
                let prefix = Record::record([left], m);
                assert_eq!(prefix.then(Record::record([right], m), m), whole);
            }
        }
    }

    #[test]
    fn one_wrong_local_picture_on_a_closed_walk() {
        for (width, height) in [(4, 4), (6, 4), (6, 6), (8, 6)] {
            let sites = width * height;
            let right = |v| v / width * width + (v + 1) % width;
            let down = |v| (v + width) % sites;
            let edges = || {
                (0..sites).flat_map(|v| {
                    let bit = 1_u128 << (2 * v);
                    [(bit, v, right(v)), (bit << 1, v, down(v))]
                })
            };
            let mut measured = 0_u128;
            let mut cuts = [[0_u128; 3]; 2];
            for (bit, a, b) in edges() {
                let vertical = b == down(a);
                let (x, y) = (a % width, a / width);
                if vertical || (x + y) % 2 == 1 {
                    measured |= bit;
                }
                if let Some(cut) = cuts[usize::from(vertical)].get_mut(if vertical { y } else { x })
                {
                    *cut |= bit;
                }
            }
            assert_eq!(measured.count_ones() as usize, 3 * sites / 2);
            let seams = cuts.iter().flatten().fold(0_u128, |all, cut| all | cut);
            assert_eq!(seams.count_ones() as usize, 3 * (width + height));

            let pair = |v| {
                if measured & (1_u128 << (2 * v)) == 0 {
                    right(v)
                } else {
                    v
                }
            };
            let ends = |a, b| (1_u64 << pair(a)) ^ (1_u64 << pair(b));
            let decode = |mut reports: u128| {
                let odd = edges()
                    .filter(|&(bit, _, _)| reports & bit != 0)
                    .fold(0, |odd, (_, a, b)| odd ^ ends(a, b));
                if odd != 0 {
                    let mut candidates =
                        edges().filter(|&(bit, a, b)| measured & bit != 0 && ends(a, b) == odd);
                    reports ^= candidates.next()?.0;
                    if candidates.next().is_some() {
                        return None;
                    }
                }
                // Only the omitted mate can restore even traffic at a.
                let open = edges()
                    .filter(|&(bit, _, _)| reports & bit != 0)
                    .fold(0_u64, |open, (_, a, b)| open ^ (1 << a) ^ (1 << b));
                for (bit, a, _) in edges() {
                    if bit & measured == 0 && open & (1 << a) != 0 {
                        reports |= bit;
                    }
                }
                Some(reports)
            };
            let mut phase = [0; 8 * 6];
            let mut check = |path: &[usize], laps: [bool; 2]| {
                let mut replies = 0;
                let mut traffic = 0;
                for (bit, a, b) in edges() {
                    phase[a] = 2;
                    phase[b] = 4;
                    if walk(&phase, path).rem_euclid(12) == 6 {
                        replies |= bit;
                    }
                    phase[a] = 0;
                    phase[b] = 0;
                    for w in path.windows(2) {
                        if w == [a, b] || w == [b, a] {
                            traffic ^= bit;
                        }
                    }
                }
                if width == 4 {
                    // Opposite replies about a row: one flip from rest
                    // and one from the full trip, despite every square passing.
                    assert_eq!((replies & measured).count_ones(), 2);
                    let one = 1 << (replies & measured).trailing_zeros();
                    assert_eq!(decode(one), None);
                    return;
                }
                for lie in std::iter::once(0).chain(edges().map(|e| e.0)) {
                    let received = replies ^ lie;
                    assert_eq!(decode(received & measured), Some(traffic));
                    let vote = cuts.map(|axis| {
                        axis.iter()
                            .filter(|&&cut| (received & cut).count_ones() % 2 == 1)
                            .count()
                            >= 2
                    });
                    assert_eq!(vote, laps);
                }
            };
            let mut path = [0; 8 + 6 + 1];
            for (x, v) in path[..width].iter_mut().enumerate() {
                *v = x;
            }
            check(&path[..=width], [true, false]);
            if width > 4 {
                for y in 0..height {
                    path[width + y] = y * width;
                }
                check(&path[..=width + height], [true, true]);
                for v in 0..sites {
                    check(&[v, right(v), down(right(v)), down(v), v], [false; 2]);
                }
            }
        }
    }
}

fn main() {
    identities();
    println!(
        "Six local residues, one report per site per tick. Detect a common positive one-sixth move; first alarm at signed total >= one turn. Caller-set numbers: 0."
    );
    trial("interior pulse", [1, 2], [1; 6], 1, true);
    trial("wrap pulse", [5, 0], [1; 6], 1, true);
    trial("wrap lasting", [5, 0], [1; 6], 2, true);
    trial("wrap cancellation", [5, 0], [1, -1, 1, -1, 1, -1], 1, false);
    trial("wrap quiet", [5, 0], [0; 6], 1, false);
    winding();
    witting::report();
}

#[cfg(test)]
#[path = "phase_leftovers/kantor.rs"]
mod kantor;

mod witting {
    use super::{HEX, Point, conj, mul};

    type Ray = [Point; 4]; // unnormalized lifts, never a rounded 1/√3
    const ZERO: Point = (0, 0);
    const AXIS: Ray = [HEX[0], ZERO, ZERO, ZERO];
    const WITTING: [Ray; 3] = [
        [ZERO, HEX[0], ZERO, ZERO],
        [ZERO, HEX[0], HEX[3], HEX[0]],
        [ZERO, HEX[0], HEX[5], HEX[0]], // −ω in the third slot
    ];

    fn kantor_rays() -> [Ray; 4] {
        // Twice the centered representatives, padded to the Witting chart.
        let mut rays =
            [HEX[0], HEX[2], HEX[4], HEX[0]].map(|(a, b)| [(2 * a, 2 * b), (-1, 0), (-1, 0), ZERO]);
        rays[3] = [ZERO, (1, 2), (1, 2), ZERO];
        rays
    }

    fn inner(a: Ray, b: Ray) -> Point {
        a.into_iter()
            .zip(b)
            .map(|(x, y)| mul(conj(x), y))
            .fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
    }

    // Numerators share the product of the three squared lengths as denominator.
    struct Reading {
        intensities: [i32; 3],
        product: Point,
        denominator: i32,
    }
    impl Reading {
        fn gram(&self) -> i32 {
            self.denominator - self.intensities.iter().sum::<i32>() + 2 * self.product.0
                - self.product.1
        }
        fn phase(&self) -> Option<f64> {
            let (a, b) = self.product;
            ((a, b) != ZERO).then(|| {
                (f64::from(b) * 3.0_f64.sqrt())
                    .atan2(f64::from(2 * a - b))
                    .to_degrees()
            })
        }
    }
    fn read(a: Ray, b: Ray, c: Ray) -> Reading {
        let edges = [inner(a, b), inner(b, c), inner(c, a)];
        let opposite = [inner(c, c).0, inner(a, a).0, inner(b, b).0];
        Reading {
            intensities: std::array::from_fn(|i| mul(edges[i], conj(edges[i])).0 * opposite[i]),
            product: mul(mul(edges[0], edges[1]), edges[2]),
            denominator: opposite.iter().product(),
        }
    }
    pub(super) fn report() {
        let [a, b, c] = WITTING;
        let [p, q, r, _] = kantor_rays();
        println!("Three rays: pair intensities | signed loop phase | normalized Gram determinant");
        for (label, reading) in [
            ("Witting", read(a, b, c)),
            ("Witting reversed", read(a, c, b)),
            ("Möbius–Kantor", read(p, q, r)),
            ("Möbius–Kantor reversed", read(p, r, q)),
            ("Orthogonal edge", read(AXIS, b, c)),
        ] {
            let d = reading.denominator;
            let [i, j, k] = reading.intensities;
            print!("{label}: [{i}, {j}, {k}]/{d} | ");
            match reading.phase() {
                Some(angle) => print!("{angle:+.0}°"),
                None => print!("undefined (zero overlap)"),
            }
            println!(" | {}/{d}", reading.gram());
        }
    }

    #[cfg(test)]
    fn triangle(a: Ray, b: Ray, c: Ray) -> Option<(Point, i32)> {
        let reading = read(a, b, c);
        (reading.product != ZERO).then_some((reading.product, reading.denominator))
    }

    #[test]
    fn witting_triangle_retains_orientation_not_absolute_phase() {
        let [a, b, c] = WITTING;
        let reading = read(a, b, c);
        assert_eq!(reading.intensities.map(|n| 3 * n), [reading.denominator; 3]);
        assert_eq!(3 * reading.gram(), reading.denominator);
        let expected = Some(((2, 1), 9));
        assert_eq!(triangle(a, b, c), expected);
        for i in HEX {
            for j in HEX {
                for k in HEX {
                    assert_eq!(
                        triangle(
                            a.map(|x| mul(i, x)),
                            b.map(|x| mul(j, x)),
                            c.map(|x| mul(k, x))
                        ),
                        expected
                    );
                }
            }
        }
        let mirror = Some((conj((2, 1)), 9));
        assert_eq!(triangle(a, c, b), mirror);
        assert_eq!(triangle(a.map(conj), b.map(conj), c.map(conj)), mirror);
        assert_eq!(read(AXIS, b, c).phase(), None);
    }

    #[test]
    fn mobius_kantor_triangle_has_phase_without_three_vector_volume() {
        let rays = kantor_rays();
        let norm = |h| mul(h, conj(h)).0;
        for (i, &a) in rays.iter().enumerate() {
            assert_eq!(inner(a, a), (6, 0));
            for (j, &b) in rays.iter().enumerate().skip(i + 1) {
                assert_eq!(norm(inner(a, b)), 12); // 12 / 6² = 1/3
                for &c in &rays[j + 1..] {
                    let ((u, v), d) = triangle(a, b, c).unwrap();
                    assert_eq!(read(a, b, c).gram(), 0);
                    assert_eq!((2 * u - v, v.abs(), d), (0, 48, 216));
                    assert_eq!(triangle(a, c, b), Some((conj((u, v)), d)));
                }
            }
        }
        assert_eq!(triangle(rays[0], rays[1], rays[2]), Some(((-24, -48), 216)));
    }
}
