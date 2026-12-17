//! One upper word per tick. The first word after the gap is marked, its tap is not.
use std::array::from_fn;
use std::collections::{BTreeMap, BTreeSet};

#[path = "universal.rs"]
mod universal;

type State = [i64; 6];
type Matrix = [State; 6];
type Key = [u8; 6];
const TAPS: [usize; 5] = [0, 1, 0, 2, 2];

fn tick([a, b, c, d, e, f]: State) -> State {
    let ([a, b, c], [d, e, f]) = super::step(([a, b, c], [d, e, f])).unwrap();
    [a, b, c, d, e, f].map(|v| v % 23)
}

fn powers() -> Vec<Matrix> {
    let mut columns: Matrix = from_fn(|i| from_fn(|j| i64::from(i == j)));
    let identity = columns;
    let mut rows = Vec::with_capacity(506);
    for _ in 0..506 {
        rows.push(from_fn(|i| columns.map(|col| col[i])));
        columns = columns.map(tick);
    }
    assert_eq!(columns, identity);
    rows
}

fn apply(rows: &Matrix, x: State) -> State {
    rows.map(|r| r.iter().zip(x).map(|(a, b)| a * b).sum::<i64>() % 23)
}

fn read<const N: usize>(mut x: State, phase: usize, taps: &[usize]) -> [i64; N] {
    from_fn(|t| {
        let word = x[taps[(phase + t) % taps.len()]];
        x = tick(x);
        word
    })
}

// One basis vector per free column, over F_23.
fn kernel<const R: usize, const C: usize>(rows: [[i64; C]; R]) -> Vec<[i64; C]> {
    prime_kernel(rows, 23)
}

fn prime_kernel<const R: usize, const C: usize>(mut rows: [[i64; C]; R], p: i64) -> Vec<[i64; C]> {
    let mut pivot = [None; C];
    let mut rank = 0;
    for (c, slot) in pivot.iter_mut().enumerate() {
        let Some(i) = (rank..R).find(|&i| rows[i][c] % p != 0) else {
            continue;
        };
        rows.swap(rank, i);
        let inv = (1..p)
            .find(|v| (rows[rank][c] * v).rem_euclid(p) == 1)
            .unwrap();
        let unit = rows[rank].map(|a| (a * inv).rem_euclid(p));
        for r in &mut rows {
            *r = from_fn(|j| (r[j] - r[c] * unit[j]).rem_euclid(p));
        }
        rows[rank] = unit;
        *slot = Some(rank);
        rank += 1;
    }
    let mut basis = Vec::with_capacity(C - rank);
    for free in 0..C {
        if pivot[free].is_none() {
            basis.push(from_fn(|j| match pivot[j] {
                Some(i) => (-rows[i][free]).rem_euclid(p),
                None => i64::from(j == free),
            }));
        }
    }
    basis
}

fn collisions<const N: usize>(
    powers: &[Matrix],
    taps: &[usize],
    i: usize,
    j: usize,
) -> Vec<[i64; 12]> {
    let rows: [[i64; 12]; N] = from_fn(|t| {
        let a = powers[t][taps[(i + t) % taps.len()]];
        let b = powers[t][taps[(j + t) % taps.len()]];
        from_fn(|c| if c < 6 { a[c] } else { -b[c - 6] })
    });
    kernel(rows)
}

#[test]
fn outage_without_a_checkpoint() {
    let powers = powers();
    for i in 0..5 {
        let known: Matrix = from_fn(|t| powers[t][TAPS[(i + t) % 5]]);
        assert!(kernel(known).is_empty());
        assert_eq!(read::<12>([0; 6], i, &TAPS), [0; 12]);
        for j in i + 1..5 {
            assert!(collisions::<12>(&powers, &TAPS, i, j).is_empty());
        }
    }
    let a = read::<12>([8, 20, 22, 4, 7, 10], 0, &TAPS);
    let b = read::<12>([18, 8, 9, 2, 1, 0], 1, &TAPS);
    assert_eq!(a[..11], b[..11]);
    assert_eq!((a[11], b[11]), (10, 16));
}

// One set of weights for every tick after the first six. Each row of
// future[phase] predicts one tick across the runs, not one run over time.
fn check_mixer(powers: &[Matrix], prefixes: &Matrix, rank: usize) -> State {
    let mut future = [[[0; 6]; 6]; 5];
    for (run, &prefix) in prefixes.iter().enumerate() {
        for (x, phase) in candidates(powers, prefix) {
            let tail = read::<6>(apply(&powers[6], x), phase + 6, &TAPS);
            for (row, word) in future[phase].iter_mut().zip(tail) {
                row[run] = word;
            }
        }
    }
    let pairs = || (0..5).flat_map(|i| (0..i).map(move |j| (i, j)));
    let first = |i: usize, j: usize| (0..6).find(|&t| future[i][t] != future[j][t]).unwrap();
    let mut differences = [[0; 6]; 10];
    for (d, (i, j)) in differences.iter_mut().zip(pairs()) {
        let t = first(i, j);
        *d = from_fn(|k| future[i][t][k] - future[j][t][k]);
    }

    // Only the last nonzero entry of a difference can force a weight.
    let mut weights = [0; 6];
    for k in 0..6 {
        let mut forbidden = [false; 23];
        for d in &differences {
            if d[k] != 0 && d[k + 1..].iter().all(|&x| x == 0) {
                let sum = d.iter().zip(weights).map(|(a, w)| a * w).sum::<i64>();
                forbidden[(-sum * inverse(d[k])).rem_euclid(23) as usize] = true;
            }
        }
        weights[k] = (0..=10).find(|&w| !forbidden[w]).unwrap() as i64;
    }
    assert!(weights.iter().filter(|&&w| w != 0).count() <= rank.min(4));

    // Independently run one clock from the mixed prefix.
    let mixed = from_fn(|t| {
        prefixes
            .iter()
            .zip(weights)
            .map(|(y, w)| y[t] * w)
            .sum::<i64>()
            % 23
    });
    let mut starts = candidates(powers, mixed);
    let words: [[i64; 12]; 5] = from_fn(|_| {
        let (x, phase) = starts.next().unwrap();
        read(x, phase, &TAPS)
    });
    for (i, j) in pairs() {
        let split = (0..12).find(|&t| words[i][t] != words[j][t]);
        assert_eq!(split, Some(6 + first(i, j)));
    }
    mixed
}

// A basis of the intersection gives the hardest possible synchronized batch.
fn last_tie<const N: usize>(powers: &[Matrix]) {
    for i in 0..5 {
        for j in i + 1..5 {
            let pairs = collisions::<N>(powers, &TAPS, i, j);
            let rank = 12 - N;
            assert_eq!(pairs.len(), rank);
            let mut prefixes = [[0; 6]; 6];
            let mut splits = false;
            for (prefix, pair) in prefixes.iter_mut().zip(pairs) {
                let a = read::<12>(pair[..6].try_into().unwrap(), i, &TAPS);
                let b = read::<12>(pair[6..].try_into().unwrap(), j, &TAPS);
                assert_eq!(a[..N], b[..N]);
                prefix.copy_from_slice(&a[..6]);
                splits |= a[N] != b[N];
            }
            assert_eq!(6 - kernel(prefixes).len(), rank);
            assert!(splits);
            check_mixer(powers, &prefixes, rank);
            // Repeating even a nonzero record adds no independent direction.
            assert_eq!(kernel([prefixes[0]; 6]).len(), 5);
        }
    }
}

#[test]
fn outage_with_one_shared_phase() {
    let p = powers();
    last_tie::<6>(&p);
    last_tie::<7>(&p);
    last_tie::<8>(&p);
    last_tie::<9>(&p);
    last_tie::<10>(&p);
    last_tie::<11>(&p);

    // Predict word seven from the six received, subtracting phase zero.
    let contrast = |prefix: State| {
        let mut starts = candidates(&p, prefix);
        let mut next = || {
            let (x, phase) = starts.next().unwrap();
            read::<7>(x, phase, &TAPS)[6]
        };
        let base = next();
        from_fn::<_, 4, _>(|_| (next() - base).rem_euclid(23))
    };
    // Solve G y = z. The first four columns pivot, leaving two silent
    // directions for G and four runs responding to just one rival each.
    let columns = p[0].map(contrast);
    let rows: [[i64; 10]; 4] = from_fn(|i| {
        from_fn(|j| {
            if j < 6 {
                columns[j][i]
            } else {
                -i64::from(j == i + 6)
            }
        })
    });
    let basis = kernel(rows);
    let runs: Matrix = from_fn(|i| basis[i][..6].try_into().unwrap());
    assert!(kernel(runs).is_empty());
    for (i, y) in runs.iter().enumerate() {
        assert_eq!(contrast(*y), from_fn(|j| i64::from(i == j + 2)));
    }

    // One programmed channel vs four separate reads. Put the mixture
    // itself in place of run 2 and an ordinary channel is just as good.
    let mixed = check_mixer(&p, &runs, 6);
    assert_eq!(contrast(mixed), [1, 2, 3, 4]);
    let mut easy = runs;
    easy[2] = mixed;
    assert!(kernel(easy).is_empty());

    // Only run 2 slips from phase 0 to 1. Its change is the entire
    // phase-1 signature. Even all six seventh words accept the wrong
    // common phase, which predicts a wrong continuation for run 0.
    let mut starts = candidates(&p, runs[0]);
    let a = read::<12>(starts.next().unwrap().0, 0, &TAPS);
    let b = read::<12>(starts.next().unwrap().0, 1, &TAPS);
    assert_eq!(a[..7], b[..7]);
    assert_ne!(a[7..], b[7..]);
}

// Index the 23³ lower triples once. From each, record how long until its
// orbit's first listed member, then how often it returns. Only these shifts
// can minimize the upper triple at that same lower triple.
fn orbit_key(powers: &[Matrix]) -> impl Fn(State) -> [u8; 6] + '_ {
    let index = |[_, _, _, d, e, f]: State| ((d * 23 + e) * 23 + f) as usize;
    let mut shifts = vec![(0, 0); 23usize.pow(3)];
    for n in 0..shifts.len() {
        if shifts[n].1 != 0 {
            continue;
        }
        let k = n as i64;
        let x = [0, 0, 0, k / 529, k / 23 % 23, k % 23];
        let mut y = tick(x);
        let mut period = 1;
        while index(y) != n {
            y = tick(y);
            period += 1;
        }
        for t in 0..period {
            shifts[index(y)] = ((period - t) % period, period);
            y = tick(y);
        }
    }
    move |x| {
        let (start, stride) = shifts[index(x)];
        (start..506)
            .step_by(stride)
            .map(|t| apply(&powers[t], x))
            .min()
            .unwrap()
            .map(|v| v as u8)
    }
}

// The oldest word of a free triple at n is (a + nb)10^n + c3^n.
fn modes([x, y, z, u, v, w]: State) -> State {
    let coefficients = |x, y, z| {
        [
            6 * x + 22 * y + 15 * z,
            7 * x + 10 * y + z,
            18 * x + y + 8 * z,
        ]
    };
    let [a, b, c] = coefficients(x, y, z);
    let [d, e, f] = coefficients(u, v, w);
    [a, b, d, e, c, f].map(|v| v % 23)
}

fn words([a, b, d, e, c, f]: State) -> State {
    let triple = |a, b, c| [a + c, 10 * (a + b) + 3 * c, 8 * a + 16 * b + 9 * c];
    let [x, y, z] = triple(a, b, c);
    let [u, v, w] = triple(d, e, f);
    [x, y, z, u, v, w].map(|v| v % 23)
}

fn shift([a, b, d, e, c, f]: State, t: i64) -> State {
    [
        a + t * (b + d + t * e),
        b + t * e,
        d + t * e,
        e,
        c + t * f,
        f,
    ]
    .map(|v| v % 23)
}

// s^21 in F_23. A vanished slope selects the zero shift.
fn inverse(s: i64) -> i64 {
    let s = s % 23;
    (s.pow(10) % 23).pow(2) * s % 23
}

fn direct_key(x: State) -> [u8; 6] {
    let mut m = modes(x);
    (0..22)
        .map(|_| {
            let [a, b, d, e, c, f] = m;
            // Minimize lower first, then upper. Zero the first varying word.
            let (base, slope) = if e != 0 {
                (d + f, e)
            } else if (b + d + f) % 23 != 0 {
                (a + c, b + d + f)
            } else {
                (10 * (a + b) + 3 * c, 10 * (b + d) + 3 * f)
            };
            let t = (-base * inverse(slope)).rem_euclid(23);
            let candidate = words(shift(m, t)).map(|v| v as u8);
            m = [10 * a, 10 * b, 10 * d, 10 * e, 3 * c, 3 * f].map(|v| v % 23);
            candidate
        })
        .min_by_key(|&[a, b, c, d, e, f]| [d, e, f, a, b, c])
        .unwrap()
}

fn nine_word_ties(powers: &[Matrix], mut join: impl FnMut(State, State, usize, usize)) {
    for i in 0..5 {
        for j in i + 1..5 {
            let basis = collisions::<9>(powers, &TAPS, i, j);
            let [a, b, c] = basis.as_slice() else {
                panic!("expected three free columns")
            };
            for n in 1..23i64.pow(3) {
                let word =
                    |k: usize| (a[k] * (n / 529) + b[k] * (n / 23 % 23) + c[k] * (n % 23)) % 23;
                let x = from_fn(word);
                let y = from_fn(|k| word(k + 6));
                assert_eq!(read::<9>(x, i, &TAPS), read::<9>(y, j, &TAPS));
                join(x, y, i, j);
            }
        }
    }
}

fn checkpoint(powers: &[Matrix]) -> impl Fn(State) -> bool {
    let key = orbit_key(powers);
    let mut graph = BTreeMap::<_, Vec<_>>::new();
    nine_word_ties(powers, |x, y, _, _| {
        let (u, v) = (key(x), key(y));
        assert_eq!(direct_key(x), u);
        assert_eq!(direct_key(y), v);
        graph.entry(u).or_default().push(v);
        graph.entry(v).or_default().push(u);
    });
    let (bits, _) = color_components(&graph);
    assert_eq!(bits.len(), 161_279);
    move |x| bits.get(&direct_key(x)).copied().unwrap_or(false)
}

// Give the least key of each connected component bit zero.
fn color_components(graph: &BTreeMap<Key, Vec<Key>>) -> (BTreeMap<Key, bool>, usize) {
    let mut components = 0;
    let mut bits = BTreeMap::new();
    let mut stack = Vec::new();
    for &root in graph.keys() {
        if bits.contains_key(&root) {
            continue;
        }
        components += 1;
        bits.insert(root, false);
        stack.push(root);
        while let Some(u) = stack.pop() {
            let opposite = !bits[&u];
            for &v in &graph[&u] {
                let bit = bits.entry(v).or_insert_with(|| {
                    stack.push(v);
                    opposite
                });
                assert_eq!(*bit, opposite);
            }
        }
    }
    (bits, components)
}

fn aligned(x: State) -> State {
    let m @ [a, b, d, e, c, f] = modes(x);
    let t = if e != 0 {
        -b * inverse(e)
    } else if (b + d) % 23 != 0 {
        -a * inverse(b + d)
    } else {
        -c * inverse(f)
    };
    shift(m, t.rem_euclid(23))
}

// Remove the shared shift first. Only then can the two blocks be
// normalized separately. Only exceptional shapes use the second scale.
fn shape(x: State) -> (Key, i64) {
    let mut key = aligned(x);
    let normalize = |block: &mut [i64]| {
        let lead = block.iter().copied().find(|&v| v != 0).unwrap_or(0);
        let inv = inverse(lead);
        for v in block {
            *v = *v * inv % 23;
        }
        lead
    };
    normalize(&mut key[..4]);
    let r = normalize(&mut key[4..]);
    (key.map(|v| v as u8), r)
}

const CYCLE: Key = [0, 0, 1, 17, 1, 14];
const LEAF: Key = [1, 0, 1, 10, 1, 4];
const OPPOSITES: Key = [1, 0, 4, 8, 1, 17];

fn shape_checkpoint(powers: &[Matrix]) -> impl Fn(State) -> bool {
    let mut edges = BTreeSet::new();
    nine_word_ties(powers, |x, y, _, _| {
        let (u, v) = (shape(x).0, shape(y).0);
        // Check every lift before merging loops: opposite square classes
        // alone would also allow gains other than -1.
        if u == OPPOSITES && v == OPPOSITES {
            assert_eq!(direct_key(y), direct_key(x.map(|w| (23 - w) % 23)));
        }
        edges.insert((u.min(v), u.max(v)));
    });
    let mut graph = BTreeMap::<_, Vec<_>>::new();
    let mut loops = Vec::new();
    for (u, v) in edges {
        let neighbors = graph.entry(u).or_default();
        if u == v {
            loops.push(u);
        } else {
            neighbors.push(v);
            graph.entry(v).or_default().push(u);
        }
    }
    assert_eq!(loops, [CYCLE, OPPOSITES]);
    assert_eq!(graph[&CYCLE], [LEAF]);
    assert_eq!(graph[&LEAF], [CYCLE]);
    assert!(graph[&OPPOSITES].is_empty());
    let (mut bits, components) = color_components(&graph);
    let edges = graph.values().map(Vec::len).sum::<usize>() / 2;
    assert_eq!((bits.len(), edges, components), (7349, 5287, 2062));
    assert_eq!(edges + components, bits.len()); // forest after deleting loops
    assert!(bits.keys().all(|k| k[..4] != [0; 4]));
    assert_eq!(bits.keys().filter(|k| k[4..] == [0; 2]).count(), 19);
    for key in [CYCLE, LEAF, OPPOSITES] {
        bits.remove(&key);
    }
    move |x| match shape(x) {
        (CYCLE | LEAF | OPPOSITES, r) => r.pow(11) % 23 == 22,
        (key, _) => bits.get(&key).copied().unwrap_or(false),
    }
}

#[test]
fn outage_two_loops_force_gain_dependence() {
    let powers = powers();
    let mut g = 1;
    for n in 1..=22 {
        g = 17 * g % 23;
        assert_eq!(g == 1, n == 22);
    }
    for (x, key, ticks, factor, phase, next) in [
        ([7, 4, 20, 13, 9, 10], CYCLE, 459, 17, 3, [8, 18]),
        ([20, 13, 18, 4, 9, 11], OPPOSITES, 108, 22, 2, [18, 10]),
    ] {
        let y = apply(&powers[ticks], x).map(|v| factor * v % 23);
        let a = read::<10>(x, 0, &TAPS);
        let b = read::<10>(y, phase, &TAPS);
        assert_eq!(a[..9], b[..9]);
        assert_eq!([a[9], b[9]], next);
        for g in 1..23 {
            let [u, v] = [x, y].map(|s| shape(s.map(|w| g * w % 23)));
            assert_eq!((u.0, v.0), (key, key));
            assert_ne!(u.1.pow(11) % 23, v.1.pow(11) % 23);
        }
    }
}

#[test]
fn outage_key_on_fixed_and_vanishing_modes() {
    let powers = powers();
    let indexed = orbit_key(&powers);
    for m in [
        [0; 6],
        [1, 2, 0, 0, 0, 0],
        [0, 0, 0, 0, 1, 2],
        [1, 2, 21, 0, 3, 0],
        [1, 2, 20, 0, 3, 1],
    ] {
        let x = words(m);
        assert_eq!(modes(x), m);
        let expected = indexed(x);
        for p in &powers {
            assert_eq!(direct_key(apply(p, x)), expected);
        }
    }
}

type Start = (State, usize);

fn candidates<const N: usize>(powers: &[Matrix], record: [i64; N]) -> impl Iterator<Item = Start> {
    (0..5).filter_map(move |i| {
        // Solve M x = record for this phase using its first six rows.
        let rows: [[i64; 7]; 6] = from_fn(|t| {
            let row = powers[t][TAPS[(i + t) % 5]];
            from_fn(|j| if j == 6 { -record[t] } else { row[j] })
        });
        let solution = kernel(rows);
        let x = from_fn(|j| solution[0][j]);
        (read::<N>(x, i, &TAPS) == record).then_some((x, i))
    })
}

// For a nonzero record, return the unique start compatible with the evidence.
fn decode<const N: usize>(
    powers: &[Matrix],
    record: [i64; N],
    accepts: impl Fn(State) -> bool,
) -> Start {
    let mut answers = candidates(powers, record).filter(|&(x, _)| accepts(x));
    let answer = answers.next().unwrap();
    assert!(answers.next().is_none());
    answer
}

#[test]
fn outage_recovery_with_one_bit() {
    let powers = powers();
    let color = checkpoint(&powers);
    let a = [15, 11, 14, 6, 0, 4];
    let b = [0, 11, 14, 21, 0, 4];
    assert_eq!(read::<5>(a, 3, &TAPS), read::<5>(b, 3, &TAPS));
    // Keep the lower-first writer's bits with the readings. Regenerating
    // them here would hide a change that flips both writer and reader.
    let record = [10, 18, 7, 11, 2, 19, 6, 18, 14];
    for (old, saved, skipped, next) in [(a, false, 20, 3), (b, true, 23, 14)] {
        assert_eq!(color(old), saved);
        let (x, i) = decode(&powers, record, |x| color(x) == saved);
        assert_eq!(x, apply(&powers[5 + skipped], old));
        assert_eq!(i, (3 + 5 + skipped) % 5);
        assert_eq!(read::<10>(x, i, &TAPS)[9], next);
    }

    // Reversing the choice of root bit still colors every edge correctly.
    let x = [1, 1, 0, 19, 16, 1];
    let y = [15, 1, 22, 0, 0, 1];
    let record = [1, 1, 2, 18, 4, 21, 22, 6, 9];
    let reversed = |s| !color(s);
    for (state, saved, phase, next, wrong) in [(x, true, 0, 0, 12), (y, false, 1, 12, 0)] {
        assert_eq!(read::<9>(state, phase, &TAPS), record);
        assert_eq!(
            decode(&powers, record, |s| color(s) == saved),
            (state, phase)
        );
        let (other, j) = decode(&powers, record, |s| reversed(s) == saved);
        assert_eq!(read::<10>(other, j, &TAPS)[9], wrong);
        let fresh = read::<12>(state, phase, &TAPS);
        assert_eq!(fresh[9], next);
        assert_eq!(decode(&powers, fresh, |_| true), (state, phase));
    }

    // A new, matched convention. Every ambiguous pair needs opposite
    // answers; the bit must survive an unobserved tick as well.
    let compact = shape_checkpoint(&powers);
    writer_handoff(&powers, &color, &compact);
}

// Two distinct starts tied through word nine. Predict the first extra
// position at which they differ and the word expected from the first.
fn difference(powers: &[Matrix], a: Start, b: Start) -> (usize, i64) {
    let suffix = |(x, i)| read::<3>(apply(&powers[9], x), i + 9, &TAPS);
    let (u, v) = (suffix(a), suffix(b));
    let t = (0..3).find(|&k| u[k] != v[k]).unwrap();
    (t + 1, u[t])
}

// Each call to buy(i) consumes the next word of run i. None denotes
// silence: we know the zero state, but not its phase.
fn recover_batch<const N: usize>(
    powers: &[Matrix],
    writers: [&dyn Fn(State) -> bool; 2],
    records: [(bool, [i64; 9]); N],
    mut buy: impl FnMut(usize) -> i64,
) -> [Option<Start>; N] {
    let mut viable = [true; 2];
    let mut starts = [[None; N]; 2];
    for (k, (saved, record)) in records.into_iter().enumerate() {
        if record == [0; 9] {
            assert!(!saved);
            continue;
        }
        for (x, phase) in candidates(powers, record) {
            for w in 0..2 {
                if viable[w] && writers[w](x) == saved {
                    assert!(starts[w][k].replace((x, phase)).is_none());
                }
            }
        }
        for w in 0..2 {
            viable[w] &= starts[w][k].is_some();
        }
    }
    match viable {
        [true, false] => return starts[0],
        [false, true] => return starts[1],
        [false, false] => panic!("no common writer"),
        [true, true] => {}
    }
    let probe = (0..N)
        .filter(|&k| starts[0][k] != starts[1][k])
        .map(|k| {
            let (cost, word) = difference(powers, starts[0][k].unwrap(), starts[1][k].unwrap());
            (cost, k, word)
        })
        .min();
    let Some((cost, k, word)) = probe else {
        return starts[0]; // The writer is still unknown, but every answer agrees.
    };
    for _ in 1..cost {
        buy(k);
    }
    starts[usize::from(buy(k) != word)]
}

fn writer_handoff(
    powers: &[Matrix],
    color: &dyn Fn(State) -> bool,
    compact: &dyn Fn(State) -> bool,
) {
    let writers = [color, compact];
    let mut no_bit = [0; 4];
    let mut unlabelled = [0; 4];
    let mut examples = [None; 4];
    nine_word_ties(powers, |x, y, i, j| {
        let saved = compact(x);
        assert_ne!(saved, compact(y));
        assert_eq!(saved, compact(tick(x)));
        assert_eq!(!saved, compact(tick(y)));
        let (extra, _) = difference(powers, (x, i), (y, j));
        let need = if color(x) == saved { 0 } else { extra };
        no_bit[extra] += 1;
        unlabelled[need] += 1;
        examples[need].get_or_insert([(x, i), (y, j)]);
    });
    assert_eq!(no_bit, [0, 116_380, 5_060, 220]);
    println!("Ties needing 0–3 extra words: no bit {no_bit:?}, unlabelled bit {unlabelled:?}");
    let [agree, fast, _, slow] = examples.map(Option::unwrap);
    let [(x, i), (y, j)] = fast;
    let record = read::<9>(x, i, &TAPS);
    for expected in [(x, i), (y, j)] {
        let saved = compact(expected.0);
        assert_eq!(decode(powers, record, |s| compact(s) == saved), expected);
    }
    let old = color(x);
    assert_eq!(decode(powers, record, |s| compact(s) == old), (y, j));
    writer_changes(fast);

    let archive = |(x, i)| (color(x), read::<9>(x, i, &TAPS));
    let recover = |records| recover_batch(powers, writers, records, |_| unreachable!());
    let silent = archive(([0; 6], 0));
    assert_eq!(recover([archive(agree[0]), silent]), [Some(agree[0]), None]);
    // A unique start on another run can name the writer for free.
    let singleton = (0..5)
        .map(|phase| (x, phase))
        .find(|&start| candidates(powers, archive(start).1).count() == 1)
        .unwrap();
    assert_eq!(
        recover([archive(slow[0]), archive(singleton)]),
        [Some(slow[0]), Some(singleton)]
    );

    for w in 0..2 {
        // Identical records under either writer. Read word ten on the
        // second run instead of waiting for word twelve on the first.
        let mut bought = [0; 2];
        let batch = [archive(slow[0]), archive(fast[0])];
        let answer = recover_batch(powers, writers, batch, |k| {
            bought[k] += 1;
            let (x, i) = [slow[w], fast[w]][k];
            read::<12>(x, i, &TAPS)[8 + bought[k]]
        });
        assert_eq!(bought, [0, 1]);
        assert_eq!(answer, [Some(slow[w]), Some(fast[w])]);

        // If the writers can differ, the first run still needs all three.
        let (state, phase) = slow[1 - w];
        let tape = read::<12>(state, phase, &TAPS);
        let mut suffix = tape[9..].iter();
        let alone = recover_batch(powers, writers, [batch[0]], |_| *suffix.next().unwrap());
        assert_eq!(alone, [Some((state, phase))]);
        assert_eq!(suffix.len(), 0);

        // Reissue under the shape convention, then lose another eight ticks.
        let (state, phase) = answer[0].unwrap();
        let saved = compact(state);
        let next = (apply(&powers[17], state), (phase + 17) % 5);
        let fresh = read::<9>(next.0, next.1, &TAPS);
        assert_eq!(decode(powers, fresh, |s| compact(s) == saved), next);
    }
}

// Copies of one ambiguous archive: old writer on the first start,
// shape writer on the second. Only word ten can be bought.
fn writer_changes(starts: [Start; 2]) {
    let [old, new] = starts.map(|(x, i)| read::<10>(x, i, &TAPS));
    assert_eq!(old[..9], new[..9]);
    let inv = (1..23)
        .find(|k| ((new[9] - old[9]) * k).rem_euclid(23) == 1)
        .unwrap();
    let word = |changed: bool| if changed { new[9] } else { old[9] };
    let mix = |words: &[i64], power| {
        let mut sum = 0;
        for (i, &w) in words.iter().enumerate() {
            sum += (i as i64 + 1).pow(power) * (w - old[9]);
        }
        (sum * inv).rem_euclid(23) as usize
    };

    // Search for the number of old records. Commit each round's cuts
    // before using any of its replies to narrow the interval.
    for (width, worst) in [(22, 22), (4, 8), (1, 5)] {
        let mut peak = 0;
        for boundary in 0..=22 {
            let tape: [_; 22] = from_fn(|i| word(i >= boundary));
            assert_eq!(mix(&tape, 0), 22 - boundary);
            let (mut lo, mut hi, mut paid) = (0, tape.len(), 0);
            while lo < hi {
                let n = hi - lo + 1;
                let groups = n.min(width + 1);
                let first = lo;
                for j in 1..groups {
                    let cut = first + j * n / groups;
                    if tape[cut - 1] == old[9] {
                        lo = cut;
                    } else {
                        hi = hi.min(cut - 1);
                    }
                }
                paid += groups - 1;
            }
            assert_eq!(lo, boundary);
            peak = peak.max(paid);
        }
        assert_eq!(peak, worst);
    }

    // One exception: an uninspected position always fits the all-old path.
    // A mixer with limited fan-in restarts the labels on each block.
    for missing in 0..=23 {
        let tape: [_; 23] = from_fn(|i| word(i + 1 == missing));
        assert_eq!(mix(&tape, 1), missing % 23); // 23 aliases absence.
        for fan_in in 1..=22 {
            let mut found = 0;
            for (block, words) in tape.chunks(fan_in).enumerate() {
                let index = mix(words, 1);
                if index != 0 {
                    found = block * fan_in + index;
                } else {
                    assert!(words.iter().all(|&w| w == old[9]));
                }
            }
            assert_eq!(found, missing);
        }
    }

    // Up to two distinct exceptions. A zero root is padding, never a run.
    for b in 0..=22 {
        for a in 0..b.max(1) {
            let tape: [_; 22] = from_fn(|i| word(i + 1 == a || i + 1 == b));
            let (s, q) = (mix(&tape, 1), mix(&tape, 2));
            let product = (s * s + 23 - q) * 12 % 23;
            let x = (0..23)
                .find(|&i| (i * i + product) % 23 == i * s % 23)
                .unwrap();
            assert_eq!((x, (s + 23 - x) % 23), (a, b));
            if (a, b) == (1, 2) {
                assert_eq!((s, q), (3, 5)); // Run 3 alone gives (3, 9).
            }
        }
    }
}

#[path = "outage_bits.rs"]
mod erasure;

#[test]
fn outage_with_the_entire_past() {
    let powers = powers();
    let x = [14, 12, 3, 11, 4, 1];
    let a = read::<9>(x, 2, &TAPS);
    let b = read::<9>(apply(&powers[792 % 506], x), (2 + 792) % 5, &TAPS);
    assert_eq!(a[..8], b[..8]);
    assert_eq!((a[8], b[8]), (13, 8));

    let taps = [0, 0, 1, 2];
    for i in 0..4 {
        for d in 1..1012 {
            let rows: [State; 8] = from_fn(|t| {
                let a = powers[t][taps[(i + t) % 4]];
                let b = powers[(t + d) % 506][taps[(i + t + d) % 4]];
                from_fn(|j| a[j] - b[j])
            });
            for v in kernel(rows) {
                assert_eq!(d % 4, 0);
                assert_eq!(apply(&powers[d % 506], v), v);
            }
        }
    }
    let x = [5, 9, 13, 21, 3, 1];
    let a = read::<8>(x, 0, &taps);
    let b = read::<8>(apply(&powers[18], x), 2, &taps);
    assert_eq!(a[..7], b[..7]);
    assert_eq!((a[7], b[7]), (1, 10));
}
