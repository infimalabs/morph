//! Interval totals from two boundary triples of one known, uniformly clocked law.
use super::{Law, stride};

// Small exact fixtures. Q = (P(E) - P(s))/(E-s); the final coefficient is one.
struct Potential {
    s: i64,
    q0: i64,
    q1: i64,
    divisor: i64,
}

impl Potential {
    fn new(law: Law, s: i64) -> Self {
        let [c0, c1, c2, _] = stride::row(law, 1);
        let q1 = c2 + s;
        let q0 = c1 + s * q1;
        Self {
            s,
            q0,
            q1,
            divisor: c0 + s * q0,
        }
    }

    // Numerator of H = -s Q / P(s). A zero divisor is a resonance, not a sum.
    fn at(&self, [a, b, c]: [i64; 3]) -> i64 {
        -self.s * (self.q0 * a + self.q1 * b + c)
    }

    fn boundary(&self, left: [i64; 3], right: [i64; 3], odd_length: bool) -> i64 {
        (if odd_length { self.s } else { 1 }) * self.at(right) - self.at(left)
    }
}

pub(super) fn run() {
    // Perrin seeds. [0,5) has even mass 3+2+2 and odd mass 0+3.
    let [total, alternating] = [1, -1].map(|s| {
        let h = Potential::new(Law::new(1, false), s);
        h.boundary([3, 0, 2], [5, 5, 7], true) / h.divisor
    });
    assert_eq!([total, alternating], [10, 4]);
    println!(
        "Plastic [0,5): boundary totals {total} ordinary, {alternating} alternating; phase masses {} and {}. Known law and boundary triples, no interior reads.",
        (total + alternating) / 2,
        (total - alternating) / 2
    );
}

#[cfg(test)]
mod tests {
    use super::super::LAWS;
    use super::*;
    use morph::partition::Partition;

    fn history(law: Law, seed: [i64; 3], defects: [i64; 8]) -> [i64; 11] {
        let mut x = [0; 11];
        x[..3].copy_from_slice(&seed);
        for (i, d) in defects.into_iter().enumerate() {
            x[i + 3] = law.next([x[i], x[i + 1], x[i + 2]]) + d;
        }
        x
    }

    fn direct(s: i64, x: &[i64]) -> i64 {
        x.iter().rev().fold(0, |t, v| v + s * t)
    }

    // Actual consecutive readings, independent of the difference formula.
    fn tick<const D: usize>(mut x: [u64; D]) -> [u64; D] {
        let next = x[0] + x[1];
        x.rotate_left(1);
        x[D - 1] = next;
        x
    }

    fn totals<const D: usize>(mut x: [u64; D]) -> [u64; D] {
        std::array::from_fn(|_| {
            let sum = x.iter().sum();
            x = tick(x);
            sum
        })
    }

    fn ends<const D: usize>(s: [u64; D]) -> Option<[u64; D]> {
        let mut ends = [s[0]; D];
        for (end, &reading) in ends.iter_mut().zip(&s[1..]) {
            *end = reading.checked_sub(s[0])?;
        }
        Some(ends)
    }

    fn positive_start<const D: usize>(s: [u64; D]) -> Option<[u64; D]> {
        let ends = ends(s)?;
        let cells = Partition::from_ends(&ends)?;
        let mut x = [0; D];
        for (i, slot) in x.iter_mut().enumerate() {
            let cell = cells.range((i + D - 1) % D)?;
            if cell.is_empty() {
                return None;
            }
            *slot = cell.end - cell.start;
        }
        Some(x)
    }

    #[test]
    fn a_partition_can_undo_totals_even_when_waiting_cannot_make_them() {
        use morph::experimental::joining::short_from_totals;

        for (s, depth) in [([37, 53, 65], 1), ([37, 49, 65], 2)] {
            let mut current = s;
            for _ in 0..depth {
                let x = positive_start(current).unwrap();
                assert_eq!(totals(x), current);
                let signed = short_from_totals(current.map(i128::from)).unwrap();
                assert_eq!(signed.map(i128::from), x.map(i128::from));
                current = x;
            }
            assert_eq!(positive_start(current), None);
        }
        assert_eq!(short_from_totals([2, 3, 4]), Some([0, 1, 1]));
        assert_eq!(positive_start([3, 3, 4]), None);
        assert_eq!(positive_start([3, 2, 4]), None);
        let m = i128::from(i64::MAX);
        assert_eq!(
            short_from_totals([3 * m, 4 * m, 5 * m]),
            Some([i64::MAX; 3])
        );
        assert_eq!(short_from_totals([3 * m, 4 * m, 5 * m + 1]), None);

        let mut x = [1; 4];
        let read = totals(x);
        assert_eq!(read, [4, 5, 6, 7]);
        assert_eq!(positive_start(read), Some(x));
        while x[0] <= read[0] {
            assert_ne!(x, read);
            x = tick(x);
        }
        assert!(x.iter().all(|&v| v > read[0]));
    }

    #[test]
    fn two_partitions_and_a_phase_recover_every_surviving_dot() {
        fn follow<const D: usize>(mut s: [u64; D]) {
            let initial = ends(s).unwrap();
            let before = Partition::from_ends(&initial).unwrap();
            let mut dots: Vec<_> = (0..before.total()).map(Some).collect();
            for elapsed in 1..=2 * D {
                // Move physical labels, then compare with direct addressing from the endpoints.
                let (a, b) = (s[0], s[1]);
                dots.resize(b as usize, None);
                dots.rotate_left((b - a) as usize);
                s = tick(s);
                let current = ends(s).unwrap();
                let after = Partition::from_ends(&current).unwrap();
                for (q, &origin) in (0..after.total()).zip(&dots) {
                    let (cell, offset) = after.locate(q).unwrap();
                    assert_eq!(before.rank(((cell + elapsed) % D, offset)), origin);
                    if elapsed == 1 {
                        let p = b + q;
                        assert_eq!(origin.is_none(), (2 * a..a + b).contains(&p));
                        if let Some(old) = origin {
                            let mark = a + old;
                            assert_eq!(p, if mark < b { mark + b } else { mark });
                        }
                    }
                }
            }
        }
        follow([5, 8]);
        follow([37, 53, 65]);
        follow([4, 5, 6, 7]);
        follow(totals([1, 4, 1, 2, 8, 7, 5, 2]));

        // The same interior mark, first carried as a dot, then used as a new clock start.
        let three = tick([37, 53, 65]);
        for mark in 54..65 {
            let four = tick([37, 53, mark, 65]);
            assert_eq!(four, [three[0], mark, three[1], three[2]]);
            assert_eq!(tick(four)[0], mark);
            assert_ne!(tick(four)[0], tick(three)[0]);
        }
    }

    #[test]
    fn the_lowest_partition_selects_originals_even_after_refilling() {
        use morph::experimental::joining::Excursion;

        let grow = Excursion { down: 0, up: 1 };
        let shrink = grow.reverse();
        assert_eq!(grow.then(shrink), Some(Excursion::default()));
        assert_ne!(shrink.then(grow), Some(Excursion::default()));
        let long = Excursion {
            down: usize::MAX,
            up: 0,
        };
        assert_eq!(long.then(shrink), None);
        assert_eq!(long.reverse().then(grow), None);
        assert_eq!(grow.carry(Partition::from_ends(&[]).unwrap(), (0, 0)), None);

        fn walk<const D: usize>(grow: Excursion) {
            let mut s = totals([1; D]);
            let levels: [_; 13] = std::array::from_fn(|_| {
                let row = ends(s).unwrap();
                s = tick(s);
                row
            });
            let view = |i: usize| Partition::from_ends(&levels[i]).unwrap();
            let first = view(4);
            for choices in 0..256 {
                let mut level = 4;
                let mut lowest = level;
                let mut path = Excursion::default();
                let mut dots: Vec<_> = (0..first.total()).map(Some).collect();
                for step in 0..8 {
                    if level == 0 || choices & (1 << step) != 0 {
                        let extra = levels[level][0] as usize;
                        level += 1;
                        dots.resize(view(level).total() as usize, None);
                        dots.rotate_left(extra);
                        path = path.then(grow).unwrap();
                    } else {
                        level -= 1;
                        dots.rotate_right(levels[level][0] as usize);
                        dots.truncate(view(level).total() as usize);
                        path = path.then(grow.reverse()).unwrap();
                        lowest = lowest.min(level);
                    }
                }
                let floor = view(lowest);
                let last = view(level);
                assert_eq!((path.down, path.up), (4 - lowest, level - lowest));
                assert_eq!(dots.iter().flatten().count() as u64, floor.total());
                for (rank, &original) in (0..last.total()).zip(&dots) {
                    let here = last.locate(rank).unwrap();
                    let before = path.reverse().carry(floor, here);
                    assert_eq!(before.and_then(|a| first.rank(a)), original);
                    if let Some(old) = original {
                        assert_eq!(path.carry(floor, first.locate(old).unwrap()), Some(here));
                    }
                }
            }
        }
        walk::<2>(grow);
        walk::<3>(grow);
        walk::<4>(grow);
    }

    #[test]
    fn a_product_can_reenter_through_a_replaced_dot() {
        use morph::experimental::joining::{Excursion, positive_step, short_prev};

        let top = [9, 12, 16];
        let (bottom, shift) = positive_step(top).unwrap();
        assert_eq!((bottom, shift), ([3, 4, 5], -4));
        assert_eq!((0..4).fold(top, |s, _| short_prev(s).unwrap()), bottom);
        let high = Partition::from_ends(&[3, 7, 9]).unwrap();
        let low = Partition::from_ends(&[1, 2, 3]).unwrap();
        let refill = Excursion { down: 4, up: 4 };
        let old = |i| high.rank(refill.reverse().carry(low, high.locate(i)?)?);
        let surviving = [0, 3, 7];
        for i in 0..9 {
            for j in 0..9 {
                assert_eq!(
                    old(i).zip(old(j)),
                    (surviving.contains(&i) && surviving.contains(&j)).then_some((i, j))
                );
            }
        }
        let product = |row: [i32; 9], masked: bool| {
            (0..9)
                .filter(|&i| !masked || old(i).is_some())
                .map(|i| row[i as usize].pow(2))
                .sum::<i32>()
        };
        // Symmetric completions: entry (0,0) of the square is a row norm.
        let mut row = [1, 0, 0, 2, 0, 0, 0, 3, 0];
        assert_eq!(product(row, false), 14);
        row[1] = 5;
        assert_eq!(product(row, false), 39);
        assert_eq!(product(row, true), 14);
    }

    // Dates relative to the first read (or ages from the last overwrite).
    // Zero stands in for an absent pivot. Return the two capped loss exponents.
    fn witnesses(p: u32, w: u32, dates: &[u32]) -> ([u32; 2], [u32; 2]) {
        let order = |n: u32| {
            (0..w)
                .find(|&j| !n.is_multiple_of(p.pow(j + 1)))
                .unwrap_or(w)
        };
        let t = *dates.iter().min_by_key(|&&n| order(n)).unwrap();
        let cost = |n: u32| order(n) + order(n.abs_diff(t));
        let u = *dates.iter().min_by_key(|&&n| cost(n)).unwrap();
        let h = w.min(1 + order(t));
        let d = w.min(1 + u32::from(p == 3) + cost(u));
        (
            [if h < w { t } else { 0 }, if d < w { u } else { 0 }],
            [h, d],
        )
    }

    // All reachable (b,c) from zero. Replace a outright, never add an impulse.
    fn replay_overwrites(m: i64, ticks: u32, ages: &[u32]) -> Vec<bool> {
        use morph::experimental::joining::short_next;

        let mut seen = vec![false; (m * m) as usize];
        let mut next = vec![false; seen.len()];
        seen[0] = true;
        for gap in ages.windows(2).rev() {
            next.fill(false);
            for (i, &reachable) in seen.iter().enumerate() {
                if !reachable {
                    continue;
                }
                for a in 0..m {
                    let mut x = [a, i as i64 / m, i as i64 % m];
                    for _ in 0..ticks * (gap[1] - gap[0]) {
                        x = short_next(x).unwrap().map(|v| v % m);
                    }
                    next[(x[1] * m + x[2]) as usize] = true;
                }
            }
            std::mem::swap(&mut seen, &mut next);
        }
        seen
    }

    fn overwrite_observations(m: u64, period: u32, ticks: u32) -> (Vec<u32>, Vec<usize>) {
        // Every difference of two seeds agreeing on the initial report.
        // Record dates of *actual* zero readings, not a matrix rank.
        let mut quiet = vec![0u32; (m * m) as usize];
        for (i, mask) in quiet.iter_mut().enumerate() {
            let mut x = [0, i as u64 / m, i as u64 % m];
            for n in 0..period {
                if x[0] == 0 {
                    *mask |= 1 << n;
                }
                for _ in 0..ticks {
                    x = tick(x).map(|v| v % m);
                }
            }
        }
        let mut pulse = [1, 0, 0];
        let mut impulses = Vec::with_capacity(period as usize);
        for _ in 0..period {
            impulses.push((pulse[1] * m + pulse[2]) as usize);
            for _ in 0..ticks {
                pulse = tick(pulse).map(|v| v % m);
            }
        }
        (quiet, impulses)
    }

    fn assert_overwrite_width(p: i64, w: u32) {
        let m = p.pow(w);
        let period = (m / p) as u32;
        let ticks = if p == 2 { 7 } else { 13 };
        let pair = |b, c| if p == 2 { (b, c) } else { (c, b) };
        let (quiet, impulses) = overwrite_observations(m as u64, period, ticks);
        let (mut additive, mut labels) = (0, 0);
        for mask in (1..1 << period).step_by(2) {
            let ages: Vec<_> = (0..period).filter(|n| mask & (1 << n) != 0).collect();
            let seen = replay_overwrites(m, ticks, &ages);
            // Count cosets directly. A full additive word requires an element
            // whose multiple by m/p is still outside the reachable subgroup.
            let count = seen.iter().filter(|&&hit| hit).count() as i64;
            if !seen[period as usize] || !seen[(m * i64::from(period)) as usize] {
                additive = additive.max(ages.len());
            }
            if count <= m {
                labels = labels.max(ages.len());
            }
            let choose = |dates: &[u32]| witnesses(p as u32, w, dates);
            let ([t, u], [h, d]) = ages
                .iter()
                .fold(([0, 0], [w, w]), |([a, b], _), &n| choose(&[a, b, n]));
            let kept = 1 | (1 << t) | (1 << u);
            let mut hidden = 0;
            for &zero in &quiet {
                assert_eq!(zero & mask == mask, zero & kept == kept);
                hidden += usize::from(zero & mask == mask);
            }
            assert_eq!(hidden, (p as usize).pow(h + d));
            for (n, &index) in impulses.iter().enumerate() {
                let extended = mask | (1 << n);
                let left = quiet.iter().filter(|&&z| z & extended == extended).count();
                let (_, [i, j]) = choose(&[t, u, n as u32]);
                assert_eq!(left * (p as usize).pow(h + d - i - j), hidden);
                // The next reading is forced iff its impulse can be forged.
                assert_eq!(left == hidden, seen[index]);
            }
            let horizontal = p.pow(h);
            let vertical = p.pow(d);
            if t == 0 {
                assert_eq!(count, 1);
                continue;
            }
            // Keep guard digits for the cancellation in z_t/q_t.
            let [_, b, c] = (0..ticks * t).fold([1, 0, 0], |x, _| {
                tick(x).map(|v| v % (m * horizontal) as u64)
            });
            let (qt, zt) = pair(b as i64 / horizontal, c as i64 / horizontal);
            assert_ne!(qt % p, 0);
            for b in 0..m {
                for c in 0..m {
                    let (q, z) = pair(b, c);
                    let forged = q % horizontal == 0 && (qt * z - zt * q) % vertical == 0;
                    assert_eq!(seen[(b * m + c) as usize], forged, "{p} {w} {ages:?}");
                }
            }
        }
        if p == 2 {
            assert_eq!(additive, 1 << (w / 2));
            assert_eq!(labels, 1 << (w - w.div_ceil(3)));
        }
    }

    #[test]
    fn overwrite_dates_select_the_surviving_checksum() {
        // Three fills span the loss at a regular spacing by the cubic law.
        // Halving the spacing still leaves >=256 labels but kills all order-256 reads.
        for (spacing, classes) in [(8, 4096), (4, 512)] {
            let lost = replay_overwrites(256, 7, &[0, spacing, 2 * spacing]);
            assert_eq!(lost.iter().filter(|&&hit| hit).count() * classes, 256 * 256);
            assert_eq!(lost[128] && lost[128 * 256], spacing == 4);
        }

        // The same (0,2,2) difference can be forged on just one schedule.
        assert!(replay_overwrites(8, 7, &[0, 1, 4])[18]);
        assert!(!replay_overwrites(8, 7, &[0, 3, 4])[18]);
        assert!(
            replay_overwrites(8, 1, &[0, 1, 2])
                .into_iter()
                .all(|hit| hit)
        );

        for (p, w) in [(2i64, 1u32), (2, 2), (2, 3), (2, 4), (3, 3)] {
            assert_overwrite_width(p, w);
        }
    }

    #[test]
    fn overwrite_witnesses_resume_from_dated_bytes() {
        use morph::experimental::frame::lap::Lap;

        let mut lap = Lap::PLASTIC;
        for m in (0..8).map(|r| 1 << r) {
            let (_, [h, d]) = witnesses(2, 8, &[0, m, 2 * m]);
            assert_eq!(24 - h - d, lap.bits());
            lap = lap.doubled();
        }

        // Same bit count, different answer to the date-five query.
        for (t, gain) in [(1, 0), (3, 1)] {
            assert_eq!(witnesses(2, 4, &[t, 4]).1, [1, 3]);
            assert_eq!(witnesses(2, 4, &[t, 4, 5]).1, [1, 3 - gain]);
        }

        let advance = |mut x: [u64; 3], n: u32| {
            for _ in 0..7 * n {
                x = tick(x).map(|v| v % 256);
            }
            x
        };
        // Solve the two triangular congruences from the retained bytes only.
        // On this small alphabet try representatives in increasing order.
        let lift = |a: i64, [(t, y), (u, z)]: [(u32, i64); 2]| {
            let solve = |b: i64, r: i64| (0..256).find(|x| (b * x - r) % 256 == 0).unwrap();
            let row = |n| advance([1, 0, 0], n).map(|v| v as i64);
            let [at, bt, ct] = row(t);
            let [au, bu, cu] = row(u);
            let slope = solve(bt, ct);
            let bracket = solve(bt, y - at * a);
            let b = solve(cu - slope * bu, z - au * a - bu * bracket);
            [
                a as u64,
                b as u64,
                (bracket - slope * b).rem_euclid(256) as u64,
            ]
        };
        let seed = [37, 53, 65];
        let a = seed[0] as i64;
        let mut kept = [(0, a); 2];
        let mut loss = 16;
        for (n, bits) in [(4, 5), (8, 2), (12, 0), (2, 3), (6, 0), (1, 3), (3, 0)] {
            let forecast = advance(lift(a, kept), n)[0];
            let actual = advance(seed, n)[0];
            let candidates = [kept[0], kept[1], (n, actual as i64)];
            let (dates, [h, d]) = witnesses(2, 8, &candidates.map(|(date, _)| date));
            assert_eq!(loss - h - d, bits);
            assert_eq!((actual ^ forecast) & (255 >> bits), 0);
            loss = h + d;
            kept = dates.map(|date| {
                if date == 0 {
                    (0, a)
                } else {
                    *candidates.iter().find(|&&(i, _)| i == date).unwrap()
                }
            });
        }
        let mut restored = lift(a, kept);
        let mut live = seed;
        for _ in 0..128 {
            assert_eq!(restored[0], live[0]);
            restored = advance(restored, 1);
            live = advance(live, 1);
        }
    }

    fn pulse<const N: usize>(site: usize) -> [i64; N] {
        std::array::from_fn(|i| i64::from(i == site))
    }

    fn path_step<const N: usize>(x: [i64; N], sign: i64) -> [i64; N] {
        let mut y = [0; N];
        for i in 1..N {
            let weight = if i == N / 2 { sign } else { 1 };
            y[i] += weight * x[i - 1];
            y[i - 1] += weight * x[i];
        }
        y
    }

    fn tape<const N: usize>(site: usize, sign: i64) -> [i64; 21] {
        let mut x = pulse::<N>(site);
        std::array::from_fn(|_| {
            let reading = x[site];
            x = path_step(x, sign);
            reading
        })
    }

    fn switched<const N: usize>() {
        use morph::experimental::cartan::determinant;

        let r = N / 2;
        let start = pulse::<N>(r);
        let mut compressed = [0; N];
        compressed[0] = 1;
        let expected: [i64; 21] = std::array::from_fn(|_| {
            let reading = compressed[0];
            compressed = std::array::from_fn(|i| match i {
                0 => compressed[1],
                1 => 2 * compressed[0] + compressed[2],
                i if i <= r => compressed[i - 1] + compressed[i + 1],
                _ => 0,
            });
            reading
        });
        for sign in [1, -1] {
            assert_eq!(tape::<N>(r, sign), expected);
            assert_eq!(path_step(path_step(start, sign), sign)[r], 2);
        }
        let ab = path_step(path_step(start, 1), -1);
        let ba = path_step(path_step(start, -1), 1);
        assert_eq!([ab[r], ba[r]], [0, 0]);
        if r >= 2 {
            assert_eq!([ab[r - 2], ba[r - 2]], [1, -1]);
        }

        // Empty word, then j steps of either sign at each distance j.
        // Use switched returns directly, not inner products.
        let decode = |word: usize| {
            (
                word.div_ceil(2),
                if word.is_multiple_of(2) { -1 } else { 1 },
            )
        };
        let run = |x, (ticks, sign)| (0..ticks).fold(x, |x, _| path_step(x, sign));
        fn walks<const N: usize>(site: usize, first: (usize, i64), rest: (usize, i64)) -> i64 {
            let (ticks, sign) = first;
            if ticks == 0 {
                return if rest.0 == 0 {
                    i64::from(site == N / 2)
                } else {
                    walks::<N>(site, rest, (0, 1))
                };
            }
            let weight = |edge| if edge == N / 2 { sign } else { 1 };
            let mut sum = 0;
            if site > 0 {
                sum += weight(site) * walks::<N>(site - 1, (ticks - 1, sign), rest);
            }
            if site + 1 < N {
                sum += weight(site + 1) * walks::<N>(site + 1, (ticks - 1, sign), rest);
            }
            sum
        }
        let readings: Vec<Vec<_>> = (0..N)
            .map(|i| {
                let first = decode(i);
                let at_switch = run(start, first);
                (0..N)
                    .map(|j| {
                        let rest = decode(j);
                        let measured = run(at_switch, rest)[r];
                        assert_eq!(measured, walks::<N>(r, first, rest), "{i}, {j}");
                        measured
                    })
                    .collect()
            })
            .collect();
        assert_eq!(determinant(&readings), Some(1 << (2 * r)));
    }

    #[test]
    fn a_single_switch_reveals_the_other_half_of_the_path() {
        use morph::experimental::{
            joining::short_next,
            rank::{Certificate::AtLeast, certify},
            star::hidden_path_modes,
        };

        switched::<3>();
        switched::<5>();
        switched::<7>();
        switched::<9>();
        switched::<11>();

        for site in 1..=11 {
            let order = 11 - hidden_path_modes(11, &[site]).unwrap().count();
            let returns = tape::<11>(site as usize - 1, 1);
            assert!(matches!(
                certify(&returns[..2 * order - 1], 0),
                Ok(AtLeast { order: n, .. }) if n == order
            ));
        }
        let centre = tape::<11>(5, 1);
        let offset = tape::<11>(4, 1);
        let longer = tape::<13>(6, 1);
        assert_eq!(centre[..10], offset[..10]);
        assert_eq!(centre[10] - offset[10], 1);
        assert_eq!(centre[..12], longer[..12]);
        assert_eq!(longer[12] - centre[12], 2);

        // Zero two-step difference is not a certificate without symmetry.
        let mut x = pulse::<3>(0);
        for expected in [0, 0, 1] {
            x = short_next(x).unwrap();
            assert_eq!(x[0], expected);
        }
    }

    #[test]
    fn one_hidden_overwrite_keeps_more_messages_than_two() {
        use morph::experimental::joining::{short_next, short_prev};
        use std::collections::BTreeSet;

        // Modulus, two older ages, number of short labels H, full-domain labels HV.
        for (m, t, n, h, labels) in [
            (2i64, 1, 2, 2, 4),
            (4, 1, 2, 2, 8),
            (8, 1, 2, 2, 8),
            (16, 3, 4, 2, 16),
            (16, 2, 4, 4, 64),
            (27, 1, 2, 3, 27),
        ] {
            let ticks = if m % 2 == 0 { 7 } else { 13 };
            let order = |[a, b, c]: [i64; 3]| if ticks == 7 { [a, b, c] } else { [a, c, b] };
            let advance = |state, age| {
                (0..ticks * age).fold(state, |x, _| short_next(x).unwrap().map(|v| v % m))
            };
            // A competing write at age zero can match any final first slot.
            // Count the other two slots after one or both earlier replacements.
            let mut one = BTreeSet::new();
            let mut two = BTreeSet::new();
            for a in 0..m {
                let [_, b, c] = advance([a, 0, 0], t);
                one.insert((b, c));
                let [_, b, c] = advance([a, 0, 0], n - t);
                for replacement in 0..m {
                    let [_, b, c] = advance([replacement, b, c], t);
                    two.insert((b, c));
                }
            }
            assert_eq!(one.len() as i64 * h, m);
            assert_eq!(two.len() as i64 * labels, m * m);
            if m == 8 {
                assert!(!one.contains(&(0, 4)) && two.contains(&(0, 4)));
            }

            let ages = [0, t, n];
            let directions = ages.map(|age| {
                let v = (0..ticks * age).fold([1, 0, 0], |x, _| tick(x).map(|v| v % m as u64));
                let [a, q, z] = order(v.map(|v| v as i64));
                let inv = (1..m).find(|i| i * a % m == 1).unwrap();
                (q * inv % m, z * inv % m)
            });
            let decode = |receipt| {
                let [x, y, z] = order(receipt);
                let r = y % h;
                directions.iter().find_map(|&(q, s)| {
                    (x * q % m == y - r).then(|| (r, (z - x * s).rem_euclid(m)))
                })
            };
            for r in 0..h {
                for u in 0..m {
                    for age in ages {
                        let [_, b, c] = (0..ticks * age).fold(order([0, r, u]), |x, _| {
                            short_prev(x).unwrap().map(|v| v.rem_euclid(m))
                        });
                        for a in 0..m {
                            assert_eq!(decode(advance([a, b, c], age)), Some((r, u)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn hidden_overwrite_collision_graph_and_product() {
        fn root(parents: &[usize], mut i: usize) -> usize {
            while parents[i] != i {
                i = parents[i];
            }
            i
        }

        for (m, labels) in [(2_u64, 4), (4, 8), (8, 8)] {
            let size = m.pow(3) as usize;
            let state = |i: usize| {
                let i = i as u64;
                [i / (m * m), i / m % m, i % m]
            };
            let index = |[a, q, z]: [u64; 3]| ((a * m + q) * m + z) as usize;
            let phase = |x| (0..7).fold(x, |v, _| tick(v).map(|x| x % m));
            let key = |i, vertical| {
                let [_, q, z] = state(i);
                [q % 2, (z + m - q) % vertical]
            };
            let code = |i, vertical| {
                let [a, q, z] = state(i);
                a == 0 && q < 2 && z < vertical
            };
            for (budget, vertical) in [(1, m), (2, m.min(4))] {
                // First index by the endpoint with no write. Generate receipts
                // by replacing live registers, not by adding the predicted impulses.
                let mut reach = vec![[0_u64; 8]; size];
                for i in 0..size {
                    let launch = state(i);
                    let receipts = &mut reach[index(phase(phase(launch)))];
                    for mask in (0_u32..8).filter(|mask| mask.count_ones() <= budget) {
                        for mut words in 0..m.pow(mask.count_ones()) {
                            let mut x = launch;
                            for time in 0..3 {
                                if mask & (1 << time) != 0 {
                                    x[0] = words % m;
                                    words /= m;
                                }
                                if time < 2 {
                                    x = phase(x);
                                }
                            }
                            let r = index(x);
                            receipts[r / 64] |= 1 << (r % 64);
                        }
                    }
                }
                let mut parents: Vec<_> = (0..size).collect();
                let mut owners = vec![None; size];
                for (i, a) in reach.iter().enumerate() {
                    if code(i, vertical) {
                        for (word, mut bits) in a.iter().copied().enumerate() {
                            while bits != 0 {
                                let r = 64 * word + bits.trailing_zeros() as usize;
                                assert!(owners[r].replace(i).is_none());
                                bits &= bits - 1;
                            }
                        }
                    }
                    for (j, b) in reach[..i].iter().enumerate() {
                        let collision = a.iter().zip(b).any(|(&x, &y)| x & y != 0);
                        let same_clique = key(i, vertical) == key(j, vertical);
                        assert!(!same_clique || collision);
                        if budget == 2 {
                            assert_eq!(collision, same_clique);
                        }
                        if collision {
                            assert_eq!(key(i, m.min(4)), key(j, m.min(4)));
                            let r = root(&parents, i);
                            parents[r] = root(&parents, j);
                        }
                    }
                }
                let components = parents.iter().enumerate().filter(|&(i, r)| i == *r).count();
                assert_eq!(components, labels);

                // Product of two independent codes stays independent, and
                // the product of their clique covers gives the matching bound.
                let words = (0..size).filter(|&i| code(i, vertical)).count();
                let cover: std::collections::BTreeSet<_> =
                    (0..size).map(|i| key(i, vertical)).collect();
                assert_eq!(words, cover.len());
                let expected = match (budget, m) {
                    (_, 2) => 16,
                    (1, 8) => 256,
                    _ => 64,
                };
                assert_eq!(words * words, expected);

                if m == 8 {
                    let receipt = index([2, 4, 0]);
                    for (source, reaches) in [([0, 0, 0], budget == 2), ([0, 0, 4], true)] {
                        assert_eq!(
                            reach[index(source)][receipt / 64] >> (receipt % 64) & 1 != 0,
                            reaches
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn positive_history_bounds_every_group_share_but_not_the_next_undo() {
        fn check<const D: usize>(wait: Option<usize>) {
            let mut columns: [[u64; D]; D] =
                std::array::from_fn(|i| std::array::from_fn(|j| u64::from(i == j)));
            if let Some(n) = wait {
                assert_eq!(
                    columns.map(totals),
                    (0..n).fold(columns, |c, _| c.map(tick))
                );
            }
            let mut smallest = [1; D];
            for depth in 1..=8 {
                columns = columns.map(totals);
                smallest = totals(smallest);
                let mut x = smallest;
                for _ in 0..depth {
                    x = positive_start(x).unwrap();
                }
                assert_eq!(x, [1; D]);
                assert_eq!(positive_start(x), None);

                // Total variation bounds every subset. Cross-multiply to check it exactly.
                let sums = columns.map(|c| c.into_iter().map(u128::from).sum::<u128>());
                for (a, p) in columns.iter().zip(sums) {
                    for (b, q) in columns.iter().zip(sums) {
                        let distance: u128 = a
                            .iter()
                            .zip(b)
                            .map(|(&x, &y)| (u128::from(x) * q).abs_diff(u128::from(y) * p))
                            .sum();
                        assert!(distance << depth <= 2 * p * q);
                    }
                }
            }
        }
        check::<2>(Some(2));
        check::<3>(Some(5));
        check::<4>(None);
        check::<8>(None);
    }

    #[test]
    fn balances_every_window_and_prices_the_actual_defects() {
        for law in LAWS {
            for s in [-1, 1] {
                let h = Potential::new(law, s);
                for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                    for d in [[0; 8], [1, 0, -1, 0, 0, 0, 0, 0]] {
                        let x = history(law, seed, d);
                        let state = |i: usize| [x[i], x[i + 1], x[i + 2]];
                        let boundary =
                            |l: usize, r: usize| h.boundary(state(l), state(r), (r - l) % 2 == 1);
                        for l in 0..=8 {
                            for r in l..=8 {
                                let b = boundary(l, r);
                                assert_eq!(
                                    h.divisor * direct(s, &x[l..r]) - b,
                                    direct(s, &d[l..r])
                                );
                                let m = (l + r) / 2;
                                assert_eq!(
                                    b,
                                    boundary(l, m) + s.pow(((m - l) % 2) as u32) * boundary(m, r)
                                );
                            }
                        }
                        assert_eq!(direct(s, &d), 0); // both whole-window checks miss the fault pair
                    }
                }
            }
        }
    }

    #[test]
    fn changing_law_keeps_a_junction_and_resonance_needs_a_clock() {
        // F1 then R1 from (1,0,0): both single steps are lawful on this tape.
        let tape = [1, 0, 0, 1, -1];
        let f = Potential::new(Law::new(1, false), 1);
        let r = Potential::new(Law::new(1, true), 1);
        let value = |h: &Potential, t: usize| h.at([tape[t], tape[t + 1], tape[t + 2]]) / h.divisor;
        let ends = value(&r, 2) - value(&f, 0);
        let jump = value(&f, 1) - value(&r, 1);
        assert_eq!((ends, jump, ends + jump), (-1, 2, direct(1, &tape[..2])));
        let golden = Potential::new(Law::new(2, false), 1);
        assert_eq!((golden.at([0, 0, 1]), golden.divisor), (-1, -2));
        for (law, seed, s, n, mass) in [
            (Law::new(0, false), [1, 0, 0], 1, 6, 2),
            (Law::new(2, false), [1, -1, 1], -1, 2, 2),
        ] {
            let x = history(law, seed, [0; 8]);
            assert_eq!(&x[n..n + 3], &seed);
            assert_eq!(direct(s, &x[..n]), mass);
            assert_eq!(Potential::new(law, s).divisor, 0);
        }
    }

    #[test]
    fn stripe_indices_and_shifted_plastic_endpoints() {
        // det(T^m-I) = tr(T^m) - tr(T^-m); advance the three integer basis states.
        let traces = |law: Law| {
            let mut columns = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
            std::array::from_fn::<_, 5, _>(|_| {
                columns = columns.map(|v| [v[1], v[2], law.next(v)]);
                columns[0][0] + columns[1][1] + columns[2][2]
            })
        };
        for law in LAWS {
            let f = traces(law);
            let r = traces(Law::new(law.q, !law.reciprocal));
            let indices = std::array::from_fn(|i| (f[i] - r[i]).abs());
            let expected = [
                [2, 8, 8, 16, 62],
                [1, 3, 1, 3, 11],
                [0; 5],
                [1, 1, 1, 5, 1],
                [2, 0, 8, 0, 22],
            ];
            assert_eq!(indices, expected[(law.q + 2) as usize]);
        }
        for seed in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
            let mut x = [0; 40];
            x[..3].copy_from_slice(&seed);
            for i in 3..40 {
                x[i] = x[i - 2] + x[i - 3];
            }
            for (m, offset) in [(1usize, 4), (2, 1), (3, -1), (5, -4)] {
                for l in 4..9usize {
                    for n in 0..=5 {
                        let k = l.checked_add_signed(offset).unwrap();
                        assert_eq!(x[k + n * m] - x[k], (0..n).map(|j| x[l + j * m]).sum());
                    }
                }
            }
        }
    }
}
