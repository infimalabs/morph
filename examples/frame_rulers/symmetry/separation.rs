use super::super::erasure::{Diagnosis, Reading, diagnose, recover};
use super::{
    BINARY, CHECK, DRIFT, LADDER_BLIND, LADDER_READINGS, Law, Matrix, PASSED, QUARTET_READINGS,
    QUARTIC_SEEDS, QUARTICS, TONE_SEEDS, TONES, coupling, degree, determinant, get, history, index,
    multiply, resultant, stencil, window,
};

/// The product of the laws: it kills every one of their histories.
fn combined<'a>(laws: impl IntoIterator<Item = &'a Law>) -> Vec<i64> {
    laws.into_iter()
        .fold(vec![1], |p, law| multiply(&p, law.poly))
}

/// The product of every other member's law: it kills them and reads `target`.
pub(super) fn others(set: &[Law], target: Law) -> Vec<i64> {
    combined(set.iter().filter(|&&law| law != target))
}

/// xⁿ − x − 1 and xⁿ − xⁿ⁻¹ − 1, leading coefficient first; equal at n = 2.
fn rungs(n: usize) -> [Vec<i64>; 2] {
    let rung = |j: usize| {
        let mut p = vec![0; n + 1];
        (p[0], p[n]) = (1, -1);
        p[j] -= 1;
        p
    };
    [rung(n - 1), rung(1)]
}

/// Whether the window refills its word at `hole` from the others; the stored
/// value there is disturbed first, so it cannot be read back.
fn refills(check: &[i64], words: &[i64], hole: usize) -> bool {
    let mut erased = words.to_vec();
    erased[hole] += 1;
    match recover(check, &erased, hole) {
        Reading::One(x) => {
            assert_eq!(x, words[hole]);
            true
        }
        Reading::Any => false,
        Reading::None => panic!("a lawful window refused"),
    }
}

/// For proportional nonzero columns u,v, pick j with u[j],v[j] nonzero.
/// The faults v[j] and u[j] already collide: v[j]·u = u[j]·v. Thus the
/// largest check weight suffices to exhibit any ambiguity on this bounded tape;
/// a zero column is blind even to a unit fault.
fn fixes(check: &[i64], words: &[i64], unit_only: bool) -> bool {
    let bound = if unit_only {
        1
    } else {
        check.iter().map(|c| c.abs()).max().unwrap()
    };
    (-bound..=bound).filter(|&e| e != 0).all(|e| {
        (0..words.len()).all(|tick| {
            let mut faulty = words.to_vec();
            faulty[tick] += e;
            diagnose(check, &faulty, unit_only) == Diagnosis::Replace(tick, words[tick])
        })
    })
}

/// On windows of a lawful `tape` with one to four check rows: the fewest words
/// meeting each of the three repairs, and the holes each window cannot refill.
fn readings(check: &[i64], tape: &[i64]) -> ([usize; 3], Vec<Vec<usize>>) {
    let mut first = [usize::MAX; 3];
    let mut blind = Vec::new();
    for len in check.len()..check.len() + 4 {
        let words = &tape[..len];
        let missed: Vec<usize> = (0..len).filter(|&h| !refills(check, words, h)).collect();
        let met = [
            missed.is_empty(),
            fixes(check, words, true),
            fixes(check, words, false),
        ];
        for (f, m) in first.iter_mut().zip(met) {
            if m && *f == usize::MAX {
                *f = len;
            }
        }
        blind.push(missed);
    }
    (first, blind)
}

/// No reversible law of degree at most 3 joins the quartet: modulo 2 it already
/// holds every binary factor such a law can have. Quartics extend it to a ladder.
/// `sum` is a lawful quartet tape.
pub(super) fn ladder(quartet: &[Law], sum: &[i64]) {
    coupling::run(sum);
    let product = combined(quartet);
    assert!(product.iter().rev().eq(&CHECK));
    let binary = BINARY.into_iter().fold(vec![1], |p, f| multiply(&p, f));
    assert!(product.iter().zip(&binary).all(|(a, b)| (a - b) % 2 == 0));
    let drift = get(DRIFT);
    assert_eq!(
        [resultant(&[1, -1], drift), resultant(&[1, 1], drift)],
        [0, 8]
    );
    println!(
        "quartet check row, oldest first: {CHECK:?}; modulo 2 it is (x+1)(x³+1)(x⁷+1), and \
         x ± 1 meets the drift station at 0 and 8"
    );
    let (first, blind) = readings(&CHECK, sum);
    assert_eq!(first, QUARTET_READINGS);
    assert!(blind.iter().all(Vec::is_empty));
    // A weight of −2 at tick 2 makes its refill a division that tests the data;
    // the weight 1 at tick 0 accepts a disturbed neighbour silently.
    let mut disturbed = sum[..CHECK.len()].to_vec();
    disturbed[0] += 1;
    assert_eq!(recover(&CHECK, &disturbed, 2), Reading::None);
    disturbed = sum[..CHECK.len()].to_vec();
    disturbed[2] += 1;
    assert_eq!(recover(&CHECK, &disturbed, 0), Reading::One(sum[0] + 2));
    // From 13 words, +1 at tick 6 has the column of +4 at tick 1.
    let mut faulty = sum[..QUARTET_READINGS[1]].to_vec();
    faulty[6] += 1;
    assert_eq!(diagnose(&CHECK, &faulty, false), Diagnosis::Ambiguous);
    assert_eq!(
        diagnose(&CHECK, &faulty, true),
        Diagnosis::Replace(6, sum[6])
    );
    println!(
        "quartet repairs: {} words refill any named hole, {} fix one ±1 fault, {} one fault \
         of any size; at 13, +1 at tick 6 reads as +4 at tick 1",
        first[0], first[1], first[2]
    );
    let ladder: Vec<Law> = quartet.iter().copied().chain(QUARTICS).collect();
    let trinomials: Vec<Vec<i64>> = (2..=4).flat_map(rungs).collect();
    for law in &ladder {
        assert!(law.name == DRIFT || trinomials.iter().any(|p| p == law.poly));
    }
    assert_eq!(index(&ladder), 1);
    assert_eq!(determinant(&window(&ladder)).abs(), 1);
    let [fifth, twisted] = rungs(5);
    let [golden, supergolden, plastic] = ["golden", "supergolden", "plastic"].map(get);
    assert_eq!(
        [resultant(&fifth, golden), resultant(&fifth, supergolden)],
        [4, 8]
    );
    assert_eq!(twisted, multiply(&[1, -1, 1], plastic.poly));
    println!(
        "ladder x^n-x-1, x^n-x^(n-1)-1 for n = 2..=4 with the drift station: any {} words split; \
         at n = 5 golden meets 4, supergolden 8, and x^5-x^4-1 = (x²-x+1)·plastic",
        window(&ladder).len()
    );
    let tape: Vec<i64> = QUARTICS
        .into_iter()
        .map(|q| history(q, &QUARTIC_SEEDS, sum.len()))
        .fold(sum.to_vec(), |t, h| {
            t.iter().zip(h).map(|(a, b)| a + b).collect()
        });
    let check: Vec<i64> = combined(&ladder).into_iter().rev().collect();
    let (first, blind) = readings(&check, &tape);
    assert_eq!(first, LADDER_READINGS);
    assert!(
        blind
            .iter()
            .map(Vec::as_slice)
            .eq(LADDER_BLIND.into_iter().chain([&[][..]; 2]))
    );
    println!(
        "ladder repairs: holes at ticks {:?} stay blind from 20 words and {:?} from 21; {} words \
         refill every hole and fix one ±1 fault, {} one fault of any size",
        LADDER_BLIND[0], LADDER_BLIND[1], first[0], first[2]
    );
}

/// Quotient and remainder of `p` by the monic `d`, leading coefficients first.
pub(super) fn divide(p: &[i64], d: &[i64]) -> (Vec<i64>, Vec<i64>) {
    assert_eq!(d[0], 1);
    let (mut q, mut r) = (Vec::new(), p.to_vec());
    while r.len() >= d.len() {
        let c = r[0];
        r.iter_mut().zip(d).for_each(|(v, &x)| *v -= c * x);
        r.remove(0);
        q.push(c);
    }
    (q, r)
}

/// Φ₁ … Φ_`up_to`, indexed by order: xⁿ − 1 divided by every Φ_d with d | n, d < n.
fn cyclotomics(up_to: usize) -> Vec<Vec<i64>> {
    let mut table = vec![Vec::new()];
    for n in 1..=up_to {
        let mut p = vec![0; n + 1];
        (p[0], p[n]) = (1, -1);
        for d in (1..n).filter(|d| n % d == 0) {
            let (q, r) = divide(&p, &table[d]);
            assert!(r.iter().all(|&c| c == 0));
            p = q;
        }
        table.push(p);
    }
    table
}

/// The seeds of every law in `set` whose sum begins with `words`, by Cramer's
/// rule: integral when the window is unimodular.
fn split(set: &[Law], words: &[i64]) -> Vec<i64> {
    let w = window(set);
    let det = determinant(&w);
    assert_eq!(det.abs(), 1);
    (0..w.len())
        .map(|j| {
            let replaced: Matrix = w
                .iter()
                .zip(words)
                .map(|(row, &x)| {
                    let mut row = row.clone();
                    row[j] = x;
                    row
                })
                .collect();
            i64::try_from(determinant(&replaced) / det).unwrap()
        })
        .collect()
}

/// A bounded trajectory of a reversible integer law is periodic: its minimal
/// polynomial divides xᴺ − 1 for some period N. Of its distinct cyclotomic
/// factors, only x − 1 can occur in the quartet. The four tones below instead
/// give a bounded integer sum with a unimodular 15-word window.
pub(super) fn tones(quartet: &[Law]) {
    let (rest, zero) = divide(&combined(quartet), get(DRIFT).poly);
    assert!(zero.iter().all(|&c| c == 0));
    // φ(n) ≥ √(n/2), so a cyclotomic factor of degree at most d has n ≤ 2d².
    let d = rest.len() - 1;
    let table = cyclotomics(2 * d * d);
    for phi in table.iter().skip(1).filter(|phi| phi.len() <= rest.len()) {
        assert!(divide(&rest, phi).1.iter().any(|&c| c != 0));
    }
    for (n, tone) in TONES.into_iter().chain(PASSED) {
        assert_eq!(tone.poly, table[n]);
    }
    let set = TONES.map(|(_, tone)| tone);
    assert_eq!(index(&set), 1);
    let [phi2, phi3] = [PASSED[0].1, PASSED[1].1];
    assert_eq!(
        [resultant(phi3.poly, set[1]), resultant(phi2.poly, set[1])],
        [4, 3]
    );
    let words = window(&set).len();
    let sum: Vec<i64> = set
        .iter()
        .zip(TONE_SEEDS)
        .map(|(&tone, seeds)| history(tone, seeds, words))
        .fold(vec![0; words], |s, h| {
            s.iter().zip(h).map(|(a, b)| a + b).collect()
        });
    assert_eq!(split(&set, &sum), TONE_SEEDS.concat());

    let check = combined(&set);
    let mut comb = vec![0; 31];
    (comb[0], comb[30]) = (1, -1);
    let l1 = |f: &[i64]| f.iter().map(|c| c.abs()).sum::<i64>();
    assert_eq!([check.len(), comb.len()], [16, 31]);
    assert_eq!([l1(&check), l1(&comb)], [102, 2]);
    // The impulse history of each tone: seeds 1, 0, …, 0.
    let unit = |tone: Law| {
        let mut seeds = vec![0; degree(tone)];
        seeds[0] = 1;
        history(tone, &seeds, 90)
    };
    let quiet = |f: &[i64], s: &[i64]| stencil(f, s).iter().all(|&v| v == 0);
    for (_, tone) in TONES {
        assert!(quiet(&check, &unit(tone)) && quiet(&comb, &unit(tone)));
    }
    for (_, tone) in PASSED {
        assert!(!quiet(&check, &unit(tone)) && quiet(&comb, &unit(tone)));
    }
    let alternating = unit(phi2);
    for (out, x) in stencil(&check, &alternating).into_iter().zip(alternating) {
        assert_eq!(out, -30 * x);
    }
    println!(
        "bounded quartet trajectories are constants; tones of periods 1, 6, 10, 15: any {words} \
         words split (common period 30); check {} taps, L1 {}, alternating multiplier -30; \
         comb E^30-1: {}-word span, two endpoints, L1 {}, also removes primitive orders 2, 3, 5, 30",
        check.len(),
        l1(&check),
        comb.len(),
        l1(&comb)
    );
}
