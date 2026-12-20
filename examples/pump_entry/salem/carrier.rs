//! One marked rank-twelve register runs the rank 8, 9, 10 and 12 ticks as
//! prefix masks of E₁₂'s own simple reflections. Selecting a rank selects
//! which reflections fire; it never builds a second detector.
use super::unity_lock::quotient;
use super::{NULL_ROOT, Poly, apply, cartan, characteristic, coxeter_element, det, product};
use morph::experimental::cartan::Cartan;

#[path = "block_reads.rs"]
mod block_reads;

const RANK: usize = 12;
const BRANCH: usize = RANK - 1;
type State = [i128; RANK];

/// Rank n's node `i` on the register: the chain keeps its index and the
/// branch moves to the register's branch.
fn place(n: usize, i: usize) -> usize {
    if i == n - 1 { BRANCH } else { i }
}

fn on_face(n: usize, j: usize) -> bool {
    j < n - 1 || j == BRANCH
}

fn lift(n: usize, v: &[i128]) -> State {
    let mut x = [0; RANK];
    for (i, &c) in v.iter().enumerate() {
        x[place(n, i)] = c;
    }
    x
}

fn restrict(n: usize, x: &State) -> Poly {
    (0..n).map(|i| x[place(n, i)]).collect()
}

fn unit(n: usize, j: usize) -> Poly {
    (0..n).map(|i| i128::from(i == j)).collect()
}

fn nodes(n: usize) -> impl DoubleEndedIterator<Item = usize> {
    std::iter::once(BRANCH).chain((0..n - 1).rev())
}

fn reflect(row: &[i128], node: usize, x: &mut State) {
    x[node] -= super::dot(row, x);
}

/// One rank-n tick on the register: E₁₂'s reflections over rank n's face,
/// the branch first, then the chain from its tip inward. Returns the
/// reflections fired.
fn tick(a: &[Poly], n: usize, x: &mut State) -> usize {
    for node in nodes(n) {
        reflect(&a[node], node, x);
    }
    n
}

fn law(n: usize) -> Poly {
    Cartan::e_series(n)
        .unwrap()
        .coxeter_law()
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect()
}

/// p(M) by Horner's rule.
fn evaluate(p: &[i128], m: &[Poly]) -> Vec<Poly> {
    let n = m.len();
    p.iter().rev().fold(vec![vec![0; n]; n], |acc, &c| {
        let mut next = product(&acc, m);
        for (i, row) in next.iter_mut().enumerate() {
            row[i] += c;
        }
        next
    })
}

/// The marked E₉ null root on the register: E₁₀'s chain 0–7 and its branch.
fn delta() -> State {
    let mut x = [0; RANK];
    x[..8].copy_from_slice(&NULL_ROOT[..8]);
    x[BRANCH] = NULL_ROOT[9];
    x
}

#[test]
fn prefix_masks_reproduce_each_native_rung() {
    let a = cartan(RANK);
    for n in [8, 9, 10, 12] {
        let native = coxeter_element(&cartan(n));
        let mut m = vec![vec![0; n]; n];
        for j in 0..n {
            let mut x = lift(n, &unit(n, j));
            assert_eq!(tick(&a, n, &mut x), n);
            assert!((0..RANK).all(|k| on_face(n, k) || x[k] == 0));
            let column = restrict(n, &x);
            assert_eq!(column, apply(&native, &unit(n, j)), "rank {n}, basis {j}");
            for (row, c) in m.iter_mut().zip(column) {
                row[j] = c;
            }
        }
        assert_eq!(characteristic(&m), law(n), "rank {n}");
    }

    // Rank eight: the sign reverses at 15 ticks and returns at 30.
    for j in 0..8 {
        let start = lift(8, &unit(8, j));
        let mut x = start;
        for t in 1..=30 {
            tick(&a, 8, &mut x);
            if t == 15 {
                assert_eq!(x, start.map(|c| -c));
            }
            assert_eq!(x == start, t == 30);
        }
    }

    // Rank nine: the tick fixes δ and each lap of 30 shears by a multiple of δ.
    let d = delta();
    let mut fixed = d;
    tick(&a, 9, &mut fixed);
    assert_eq!(fixed, d);
    let mut shears = Vec::new();
    for j in 0..9 {
        let start = lift(9, &unit(9, j));
        let mut x = start;
        for _ in 0..30 {
            tick(&a, 9, &mut x);
        }
        let moved: Vec<i128> = x.iter().zip(&start).map(|(u, v)| u - v).collect();
        let m = moved[0] / d[0];
        assert!(moved.iter().zip(&d).all(|(u, v)| *u == m * v));
        shears.push(m);
    }
    assert!(shears.iter().any(|&m| m != 0));

    // Paid next-tip control: α₀ and α₀ + δ read alike under every rank-nine
    // tick; one rank-ten tick, ten reflections, separates them at node 8.
    let pairings = |x: &State| -> Vec<i128> {
        (0..RANK)
            .filter(|&k| on_face(9, k))
            .map(|k| a[k].iter().zip(x).map(|(p, v)| p * v).sum())
            .collect()
    };
    let simple = lift(9, &unit(9, 0));
    let shifted: State = std::array::from_fn(|k| simple[k] + d[k]);
    let (mut u, mut v) = (simple, shifted);
    for _ in 0..60 {
        assert_eq!(pairings(&u), pairings(&v));
        tick(&a, 9, &mut u);
        tick(&a, 9, &mut v);
    }
    assert_eq!(tick(&a, 10, &mut u), 10);
    tick(&a, 10, &mut v);
    assert_eq!(v[8] - u[8], d[7]);
    assert_eq!(d[7], 1);

    // Rank ten is Lehmer's Salem law; rank twelve is Φ₃ times a degree-ten
    // reciprocal Salem factor.
    assert_eq!(law(10), [1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1]);
    let salem = quotient(&law(12), &[1, 1, 1]).unwrap();
    assert_eq!(salem.len(), 11);
    assert!(salem.iter().eq(salem.iter().rev()));
}

/// Each golden promise has its own clock and cadence, and none is a same-tick
/// map from E₈ into native E₁₂.
#[test]
fn golden_promises_keep_their_own_clocks() {
    let a = cartan(RANK);
    let phi30 = law(8);
    let phi5 = [1, 1, 1, 1, 1];
    // E₈'s 30/15 return is Φ₃₀; E₉'s fifth clock is its Φ₅ factor.
    assert!(quotient(&law(9), &phi5).is_some());
    assert!(quotient(&phi30, &phi5).is_none());
    assert!(quotient(&law(12), &phi5).is_none());
    let c8 = coxeter_element(&cartan(8));
    assert!(evaluate(&phi30, &c8).iter().flatten().all(|&x| x == 0));
    // The ten-beat packet: C₈¹⁰ has order three, Φ₃(C₈¹⁰) = 0.
    let c10 = (1..10).fold(c8.clone(), |m, _| product(&m, &c8));
    let packet: Vec<Poly> = product(&c10, &c10)
        .iter()
        .zip(&c10)
        .enumerate()
        .map(|(i, (r, s))| {
            r.iter()
                .zip(s)
                .enumerate()
                .map(|(j, (x, y))| x + y + i128::from(i == j))
                .collect()
        })
        .collect();
    assert!(packet.iter().flatten().all(|&x| x == 0));
    // Bézout: Φ₃₀ and E₁₂'s law are coprime, so Φ₃₀(C₁₂) is invertible and
    // any one-tick intertwiner from E₈ into native E₁₂ vanishes.
    let c12 = coxeter_element(&a);
    assert_ne!(det(evaluate(&phi30, &c12)), 0);
}

/// A downstep policy for marks the lower face omits.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Omitted {
    Refuse,
    Keep,
}

#[derive(Debug, PartialEq)]
struct Refused {
    from: usize,
    to: usize,
    marks: Vec<(usize, i128)>,
}

/// The register, its active rank, and marks kept aside by a downstep.
struct Carrier {
    a: Vec<Poly>,
    x: State,
    rank: usize,
    residual: Vec<(usize, i128)>,
    reflections: usize,
    reads: usize,
    peak_words: usize,
}

impl Carrier {
    fn new(n: usize, v: &[i128]) -> Self {
        Self {
            a: cartan(RANK),
            x: lift(n, v),
            rank: n,
            residual: Vec::new(),
            reflections: 0,
            reads: 0,
            peak_words: n,
        }
    }

    /// Select another rank. Upward, kept marks on the new face come back.
    /// Downward, nonzero omitted marks are refused or kept as residual words.
    fn select(&mut self, n: usize, policy: Omitted) -> Result<(), Refused> {
        if n < self.rank {
            let marks: Vec<(usize, i128)> = (0..RANK)
                .filter(|&k| !on_face(n, k) && self.x[k] != 0)
                .map(|k| (k, self.x[k]))
                .collect();
            self.reads += RANK - n;
            if !marks.is_empty() && policy == Omitted::Refuse {
                return Err(Refused {
                    from: self.rank,
                    to: n,
                    marks,
                });
            }
            for &(k, _) in &marks {
                self.x[k] = 0;
            }
            self.residual.extend(marks);
        } else {
            let (back, kept): (Vec<_>, Vec<_>) =
                self.residual.iter().partition(|&&(k, _)| on_face(n, k));
            for (k, c) in back {
                self.x[k] += c;
            }
            self.residual = kept;
        }
        self.rank = n;
        self.peak_words = self.peak_words.max(n + self.residual.len());
        Ok(())
    }

    fn tick(&mut self) {
        self.reflections += tick(&self.a, self.rank, &mut self.x);
    }
}

#[test]
fn a_switching_tape_matches_native_execution_and_charges_its_omitted_marks() {
    let tape = [(8, 3), (9, 5), (10, 2), (12, 5), (10, 3), (12, 2), (9, 0)];
    let start = unit(8, 0);
    let mut carrier = Carrier::new(8, &start);
    // The literal register never drops a coordinate. Only the selected
    // face advances; the omitted marks stay in place until it reopens.
    let mut literal = lift(8, &start);
    let check = |carrier: &Carrier, literal: &State| {
        let mut whole = carrier.x;
        for &(k, c) in &carrier.residual {
            assert!(!on_face(carrier.rank, k));
            whole[k] += c;
        }
        assert_eq!(&whole, literal);
        assert!((0..RANK).all(|k| on_face(carrier.rank, k) || carrier.x[k] == 0));
    };
    let mut refused = None;
    for &(n, ticks) in &tape {
        if n != carrier.rank {
            let down = n < carrier.rank;
            if down {
                let mut probe = Carrier::new(carrier.rank, &restrict(carrier.rank, &carrier.x));
                if let Err(r) = probe.select(n, Omitted::Refuse) {
                    refused.get_or_insert(r);
                }
            }
            carrier.select(n, Omitted::Keep).unwrap();
        }
        check(&carrier, &literal); // includes reopening and the zero-tick handoff
        let native = coxeter_element(&cartan(n));
        for _ in 0..ticks {
            carrier.tick();
            let next = apply(&native, &restrict(n, &literal));
            for (i, c) in next.into_iter().enumerate() {
                literal[place(n, i)] = c;
            }
            check(&carrier, &literal);
        }
    }
    // 12 → 10 meets two nonzero tail marks, nodes 9 and 10.
    let refused = refused.unwrap();
    assert_eq!((refused.from, refused.to), (12, 10));
    assert_eq!(refused.marks, [(9, 2), (10, 1)]);
    let reflections = 3 * 8 + 5 * 9 + 2 * 10 + 5 * 12 + 3 * 10 + 2 * 12;
    assert_eq!(carrier.reflections, reflections);
    assert_eq!(carrier.reads, 5);
    println!(
        "switching tape: {} reflections, {} omitted-mark reads, peak logical payload {} words",
        carrier.reflections, carrier.reads, carrier.peak_words
    );
    assert_eq!(carrier.peak_words, 12);

    // Equal current read, later separation: two states agree on the rank-ten
    // face and differ only by a kept tail mark at node 9. Rank-ten ticks read
    // them alike; after reopening rank twelve the first tick absorbs the mark
    // into the tail and the second separates every rank-ten chain coordinate.
    let a = cartan(RANK);
    let (mut p, mut q) = (lift(10, &unit(10, 8)), lift(10, &unit(10, 8)));
    for _ in 0..7 {
        tick(&a, 10, &mut p);
        tick(&a, 10, &mut q);
    }
    q[9] += 1;
    let face = |x: &State| restrict(10, x);
    assert_eq!(face(&p), face(&q));
    let first = (1..=30).find(|_| {
        tick(&a, 12, &mut p);
        tick(&a, 12, &mut q);
        face(&p) != face(&q)
    });
    assert_eq!(first, Some(2));
    let (u, v) = (face(&p), face(&q));
    let moved: Vec<usize> = (0..10).filter(|&i| u[i] != v[i]).collect();
    assert_eq!(moved, (0..9).collect::<Vec<_>>());
}

#[test]
fn the_e8_return_shares_the_register_with_rank_twelve_at_one_correction_per_firing() {
    let a = cartan(RANK);
    // β: coefficient one on the chain through node 7, zero on the branch.
    let beta: State = std::array::from_fn(|k| i128::from(k < 8));
    let word = [8, 8, 12, 8, 12, 12, 8, 8, 8, 12];
    for j in 0..8 {
        let start = lift(8, &unit(8, j));
        // Corrected: a rank-twelve tick on the E₈ face is the E₈ tick plus
        // hβ, h the old tip; subtracting it is the only compulsory action.
        let mut x = start;
        let mut corrections = 0;
        let mut ticks = 0;
        while ticks < 30 {
            let n = word[ticks % word.len()];
            let h = x[6];
            let mut native = x;
            tick(&a, 8, &mut native);
            tick(&a, n, &mut x);
            if n == 12 {
                let leaked: State = std::array::from_fn(|k| native[k] + h * beta[k]);
                assert_eq!(x, leaked);
                if h != 0 {
                    corrections += 1;
                    for (c, b) in x.iter_mut().zip(beta) {
                        *c -= h * b;
                    }
                }
            }
            assert_eq!(x, native);
            ticks += 1;
        }
        assert_eq!(x, start);
        assert!(corrections > 0);

        // Uncorrected, the first firing rank-twelve tick leaves the E₈ face.
        let mut x = start;
        let first = (0..30).find(|&t| {
            let n = word[t % word.len()];
            let fired = n == 12 && x[6] != 0;
            tick(&a, n, &mut x);
            fired
        });
        let first = first.unwrap();
        assert!(word[first % word.len()] == 12);
        assert_ne!(x[7], 0);
    }
}

/// At node 8, Φ₃(C)C⁻¹ = C⁻¹ + I + C. Pull the signed inverse
/// coordinate through the simple reflections without moving the state.
fn salem_centered(a: &[Poly], c: &[Poly]) -> State {
    let mut inverse = [0; RANK];
    inverse[8] = 1;
    for node in nodes(RANK) {
        let coefficient = inverse[node];
        for (entry, &value) in inverse.iter_mut().zip(&a[node]) {
            *entry -= coefficient * value;
        }
    }
    std::array::from_fn(|j| inverse[j] + i128::from(j == 8) + c[8][j])
}

fn pull(row: &State, c: &[Poly]) -> State {
    std::array::from_fn(|j| row.iter().zip(c).map(|(&x, r)| x * r[j]).sum())
}

/// The current receipt costs one read. If it leaves both candidates, buy the
/// first offered row whose predictions differ. A receipt outside the supplied
/// pair proves neither candidate.
fn identify_salem_pair(
    current: &State,
    offered: &[&State],
    candidates: &[State; 2],
    mut read: impl FnMut(&State) -> i128,
) -> Option<usize> {
    use morph::search::{Cursor, Order, Probe, Scope, Step};

    let predictions = |row: &State| candidates.each_ref().map(|x| super::dot(row, x));
    let observed = read(current);
    match predictions(current).map(|value| value == observed) {
        [true, false] => return Some(0),
        [false, true] => return Some(1),
        [false, false] => return None,
        [true, true] => {}
    }
    let scope = Scope {
        view: 0,
        rule: 0,
        len: offered.len(),
    };
    let witness = match Cursor::<0>::new(scope, Order::First).inspect(scope, scope.len, |slot| {
        let [a, b] = predictions(offered[slot]);
        if a != b {
            Probe::Match([a, b])
        } else {
            Probe::NoMatch
        }
    }) {
        Step::Found(witness) => witness,
        Step::Absent(_) => return None,
        _ => unreachable!("each offered tap has two known predictions"),
    };
    let row = offered[witness.slot];
    let [a, b] = witness.evidence;
    match read(row) {
        value if value == a => Some(0),
        value if value == b => Some(1),
        _ => None,
    }
}

#[test]
fn one_directional_salem_tap_resolves_a_blind_match() {
    let a = cartan(RANK);
    let c = coxeter_element(&a);
    let back = salem_centered(&a, &c);
    let current = pull(&back, &c);
    let ahead = pull(&current, &c);
    let literal = |mut x: State| {
        let mut value = x[8];
        for _ in 0..2 {
            tick(&a, RANK, &mut x);
            value += x[8];
        }
        value
    };
    let mark = |j| std::array::from_fn(|k| i128::from(k == j));
    for j in 0..RANK {
        let x = mark(j);
        let mut prev = x;
        for node in nodes(RANK).rev() {
            reflect(&a[node], node, &mut prev);
        }
        let mut next = x;
        tick(&a, RANK, &mut next);
        assert_eq!(back[j], literal(prev));
        assert_eq!(current[j], literal(x));
        assert_eq!(ahead[j], literal(next));
    }

    // The degree-ten factor applied to a mark retains only the third-turn
    // sector. No Salem tap is entitled to identify that residual.
    let third = evaluate(&quotient(&law(RANK), &[1, 1, 1]).unwrap(), &c);
    let hidden = (0..RANK)
        .map(|j| std::array::from_fn(|k| third[k][j]))
        .find(|x| x != &[0; RANK])
        .unwrap();
    for (name, difference, expected, buy) in [
        ("backward only", mark(0), [-1, 0, 0], Some(&back)),
        ("forward only", mark(5), [0, 0, 1], Some(&ahead)),
        ("already distinct", mark(6), [0, 1, 1], None),
        ("third-turn residual", hidden, [0, 0, 0], None),
    ] {
        assert_eq!(
            [&back, &current, &ahead].map(|row| super::dot(row, &difference)),
            expected
        );
        let start = mark(8);
        let candidates = [start, std::array::from_fn(|j| start[j] + difference[j])];
        let mut counts = [(0, 0); 4];
        let offers: [&[&State]; 4] = [&[&ahead], &[&back], &[&ahead, &back], &[]];
        for (arm, offered) in offers.into_iter().enumerate() {
            for (truth, x) in candidates.iter().enumerate() {
                let mut reads = [None; 2];
                let mut count = 0;
                let result = identify_salem_pair(&current, offered, &candidates, |row| {
                    reads[count] = Some(*row);
                    count += 1;
                    super::dot(row, x)
                });
                let tap = buy.filter(|r| offered.contains(r));
                assert_eq!(reads, [Some(current), tap.copied()]);
                let resolved = expected[1] != 0 || tap.is_some();
                assert_eq!(result, resolved.then_some(truth));
                counts[arm].0 += usize::from(resolved);
                counts[arm].1 += count - 1;
            }
        }
        println!("{name}: (resolved, extra reads) forward/backward/either/neither {counts:?}");

        if let Some(tap) = buy {
            let invalid = 1 + super::dot(tap, &candidates[0]).max(super::dot(tap, &candidates[1]));
            let result = identify_salem_pair(&current, &[tap], &candidates, |row| {
                if row == &current {
                    super::dot(row, &start)
                } else {
                    invalid
                }
            });
            assert_eq!(result, None);
        }
    }
}

#[test]
fn live_elliptic_and_salem_reads_separate_under_staggered_ticks() {
    let a = cartan(RANK);
    let c8 = coxeter_element(&cartan(8));
    let c12 = coxeter_element(&a);
    // Kill the order-three component with one row, not two extra ticks.
    let salem_row = pull(&salem_centered(&a, &c12), &c12);
    let salem_read = |x: &[i128]| super::dot(&salem_row, x);
    let mut start = [0; RANK];
    start[6] = 1; // E₈ tip, inside E₉
    start[8] = 1; // E₁₀ tip, outside E₉
    assert_eq!(salem_read(&start), 2);

    // Independent continuations: each clock advances only on its own events.
    // The shared arm sees exactly those events, without clearing either side.
    let word = [12, 8, 8, 12, 8];
    let (mut elliptic, mut salem) = (restrict(8, &start), start.to_vec());
    let mut shared = start;
    let (mut first_elliptic, mut first_salem) = (None, None);
    for (i, n) in word.into_iter().enumerate() {
        if n == 8 {
            elliptic = apply(&c8, &elliptic);
        } else {
            salem = apply(&c12, &salem);
        }
        tick(&a, n, &mut shared);
        if first_elliptic.is_none() {
            first_elliptic = elliptic.iter().enumerate().find_map(|(j, &want)| {
                let got = shared[place(8, j)];
                (want != got).then_some((i + 1, place(8, j), want, got))
            });
        }
        if first_salem.is_none() {
            let (want, got) = (salem_read(&salem), salem_read(&shared));
            first_salem = (want != got).then_some((i + 1, want, got));
        }
    }
    let (event, node, want, got) = first_elliptic.unwrap();
    assert_eq!((event, node, want, got), (1, 6, 1, 0));
    println!(
        "E8 read first differs at event {event}, node {node}: independent {want}, shared {got}"
    );
    let (event, want, got) = first_salem.unwrap();
    assert_eq!((event, want, got), (2, 0, 1));
    println!("Salem read first differs at event {event}: independent {want}, shared {got}");

    let pair = |order: [usize; 2]| {
        let mut x = start;
        for n in order {
            tick(&a, n, &mut x);
        }
        x
    };
    let forward = pair([12, 8]);
    let swapped = pair([8, 12]);
    let first = (0..RANK)
        .find(|&k| on_face(8, k) && forward[k] != swapped[k])
        .unwrap();
    assert_eq!((first, forward[first], swapped[first]), (0, 1, -1));
    println!(
        "After [12,8] vs [8,12], first differing E8 read is node {first}: {} vs {}",
        forward[first], swapped[first]
    );
}

#[test]
fn salem_tap_keeps_supplied_order_and_stops_on_a_current_contradiction() {
    let a = cartan(RANK);
    let c = coxeter_element(&a);
    let back = salem_centered(&a, &c);
    let current = pull(&back, &c);
    let ahead = pull(&current, &c);
    let base = std::array::from_fn(|j| i128::from(j == 8));
    let other = std::array::from_fn(|j| base[j] + i128::from(j == 0 || j == 5));
    let pair = [base, other];
    assert_eq!(super::dot(&current, &base), super::dot(&current, &other));
    for offered in [[&back, &ahead], [&ahead, &back]] {
        let mut reads = Vec::new();
        let found = identify_salem_pair(&current, &offered, &pair, |tap| {
            reads.push(*tap);
            super::dot(tap, &other)
        });
        assert_eq!(reads, [current, *offered[0]]);
        assert_eq!(found, Some(1));
    }
    let invalid = identify_salem_pair(&current, &[&ahead, &back], &pair, |tap| {
        assert_eq!(*tap, current);
        super::dot(tap, &base) + 1
    });
    assert_eq!(invalid, None);
}
