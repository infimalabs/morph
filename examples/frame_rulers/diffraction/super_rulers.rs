//! The two cubic beta words with expansion w³ = p w² + 1.
use super::{
    DETUNING, OFF, RHO, check_near_miss, cis, magnitude, print_rows, product, sample, visit,
};

const APERTURES: [u32; 2] = [10_000, 50_000];
const PROBES: [f64; 4] = [1.0, 0.5, 1.234, 2.0];
const PHASE_TOL: f64 = 1e-11;
type Length = [i64; 3]; // coefficients of 1, w, w²

fn ruler(p: f64) -> f64 {
    let (mut lo, mut hi) = (p, p + 1.0);
    for _ in 0..56 {
        let w = (lo + hi) / 2.0;
        if w * w * (w - p) < 1.0 {
            lo = w;
        } else {
            hi = w;
        }
    }
    (lo + hi) / 2.0
}

fn inflate([a, b, c]: Length, p: i64) -> Length {
    [c, a, b + p * c]
}

// The ends must be known substitution boundaries. Scan from the right: a
// marks the preceding p copies of c, which must not be decoded as singletons.
fn parents(mut word: &[usize], p: usize) -> Option<Vec<(usize, usize)>> {
    let mut out = Vec::new();
    while let Some((&last, rest)) = word.split_last() {
        let tile = match last {
            0 => {
                let (head, group) = rest.split_at(rest.len().checked_sub(p)?);
                if group.iter().any(|&t| t != 2) {
                    return None;
                }
                word = head;
                2
            }
            _ => {
                word = rest;
                last - 1
            }
        };
        out.push((tile, word.len()));
    }
    out.reverse();
    Some(out)
}

fn amplitude(points: impl ExactSizeIterator<Item = f64>, k: f64) -> [f64; 2] {
    let n = points.len() as f64;
    points
        .fold([0.0; 2], |[a, b], x| {
            let [u, v] = cis(-k * x);
            [a + u, b + v]
        })
        .map(|x| x / n)
}

fn close([a, b]: [f64; 2], [u, v]: [f64; 2]) {
    assert!((a - u).hypot(b - v) < PHASE_TOL);
}

fn inverse_controls(rules: &[&[usize]], p: usize, w: f64) {
    let mut parent = Vec::new();
    visit(2, 9, rules, &mut |tile| {
        parent.push(tile);
        true
    });
    let child: Vec<_> = parent
        .iter()
        .flat_map(|&tile| rules[tile].iter().copied())
        .collect();
    let mut boundary = vec![[0; 3]];
    for &tile in &child {
        let mut next = *boundary.last().unwrap();
        next[tile] += 1;
        boundary.push(next);
    }
    let parsed = parents(&child, p).unwrap();
    assert!(parsed.iter().map(|&(tile, _)| tile).eq(parent));
    let mut position = [0; 3];
    for (tile, at) in parsed {
        assert_eq!(boundary[at], inflate(position, p as i64));
        position[tile] += 1;
    }
    assert_eq!(*boundary.last().unwrap(), inflate(position, p as i64));
    // A cropped image which loses the marker can look like p standalone b parents.
    assert_eq!(parents(rules[2], p), Some(vec![(2, 0)]));
    assert!(parents(&[0], p).is_none());
    assert!(
        parents(&rules[2][..p], p)
            .unwrap()
            .iter()
            .all(|&(tile, _)| tile == 1)
    );

    let real = |[a, b, c]: Length| a as f64 + w * (b as f64 + w * c as f64);
    let span = real(*boundary.last().unwrap());
    let points = &boundary[..child.len()];
    for k in PROBES {
        let [re, im] = amplitude(points.iter().copied().map(real), k);
        let reflected = amplitude(points.iter().copied().map(|x| span - real(x)), k);
        close(reflected, product(cis(-k * span), [re, -im]));
        close(
            amplitude(points.iter().copied().map(|x| real(x) / w), k),
            amplitude(points.iter().copied().map(real), k / w),
        );
    }
    println!(
        "complete labeled block: {} tiles; parent recovery, reflection and contraction pass",
        child.len()
    );
}

const SPECIMENS: [[i32; 6]; 2] = [[0, 1, 4, 10, 12, 17], [0, 1, 8, 11, 13, 17]];

fn homometric_control() {
    let [a, b] = SPECIMENS;
    let separations = |points: [i32; 6]| {
        let mut out = [0; 15];
        let mut next = 0;
        for (i, &x) in points.iter().enumerate() {
            for &y in &points[i + 1..] {
                out[next] = y - x;
                next += 1;
            }
        }
        out.sort_unstable();
        out
    };
    assert_ne!(a, b);
    assert_ne!(a, std::array::from_fn(|i| 17 - b[5 - i]));
    assert_eq!(separations(a), separations(b));
    for k in PROBES {
        let x = magnitude(amplitude(a.into_iter().map(f64::from), k));
        let y = magnitude(amplitude(b.into_iter().map(f64::from), k));
        assert!((x - y).abs() < PHASE_TOL);
    }
    println!(
        "homometric nonreflected specimens: exact pair-separation multiset and equal sampled intensity"
    );
}

#[test]
fn rhythm_triples_lose_the_next_hit_but_an_adjacent_gate_recovers_it() {
    use std::collections::BTreeSet;

    // Bit t is a hit at tick t. Intersect the permitted origins.
    let [a, b] = SPECIMENS.map(|points| points.into_iter().fold(0_u64, |word, t| word | (1 << t)));
    let shifted =
        |word: u64, n: usize, lag: usize| (word >> lag) | ((word << (n - lag)) & ((1 << n) - 1));
    for lag in 0..36 {
        let pairs = |word: u64| (word & shifted(word, 36, lag)).count_ones();
        assert_eq!(pairs(a), pairs(b));
    }
    let triple = |word| word & shifted(word, 36, 1) & shifted(word, 36, 4);
    assert_eq!([triple(a), triple(b)], [1, 0]);

    for n in (2..=12).chain([16]) {
        let mut triples = BTreeSet::new();
        let mut gated = BTreeSet::new();
        let mut collision = false;
        for word in 0..1_u64 << n {
            let opposite = shifted(word, n, n / 2) ^ word == (1 << n) - 1;
            if n == 16 && !opposite && word.count_ones().is_multiple_of(2) {
                continue;
            }
            if (1..n).any(|lag| shifted(word, n, lag) < word) {
                continue; // one representative per shift, not per reflection
            }
            let count = |origins: u64| {
                let mut table = Vec::with_capacity(n * n);
                for a in 0..n {
                    let hits: u64 = origins & shifted(word, n, a);
                    for b in 0..n {
                        table.push((hits & shifted(word, n, b)).count_ones() as u8);
                    }
                }
                table
            };
            if !triples.insert(count(word)) {
                collision = true;
                assert!(!n.is_power_of_two() || word.count_ones().is_multiple_of(2));
            }
            if opposite && n.is_power_of_two() {
                assert!(gated.insert(count(word & shifted(word, n, 1))));
            }
        }
        assert_eq!(collision, n >= 12);
    }

    // Read the two candidate loops literally in opposite directions.
    let forward = *b"100111011000";
    let mut backward = forward;
    backward.reverse();
    let origins = |word: &[u8; 12], a: usize, b: usize| {
        (0..12_usize)
            .filter(|&t| [0, a, b].into_iter().all(|j| word[(t + j) % 12] == b'1'))
            .count()
    };
    for a in 0..12 {
        for b in 0..12 {
            assert_eq!(origins(&forward, a, b), origins(&backward, a, b));
        }
    }
    for (word, next) in [(forward, b'0'), (backward, b'1')] {
        assert_eq!(origins(&word, 1, 3), 1);
        let t = (0..12)
            .find(|&t| (0..5).all(|i| word[(t + i) % 12] == b"11011"[i]))
            .unwrap();
        assert_eq!(word[(t + 5) % 12], next);
    }
}

pub(super) fn run(phi: f64) {
    let w = [ruler(1.0), ruler(2.0)];
    let mu = std::array::from_fn::<_, 2, _>(|i| {
        let x = w[i];
        (3.0 * x * x - 2.0 * (i as f64 + 1.0) * x).recip()
    });
    let plastic_probe = RHO * RHO / (3.0 * RHO * RHO - 1.0); // μρ³ of the plastic ruler
    let probes = [
        mu[0],
        mu[1],
        1.0,
        2.0,
        OFF[0],
        OFF[1],
        phi * phi,
        plastic_probe,
        1.0 + DETUNING,
    ];
    for (i, (name, image)) in [
        ("Supergolden", &[2, 0][..]),
        ("Supersilver", &[2, 2, 0][..]),
    ]
    .into_iter()
    .enumerate()
    {
        let x = w[i];
        let rules: &[&[usize]] = &[&[1], &[2], image];
        inverse_controls(rules, i + 1, x);
        let rows = sample(rules, 2, 35, &[1.0, x, x * x], probes, APERTURES);
        for row in &rows {
            check_near_miss(row.length, row.amplitudes[2], row.amplitudes[8]);
        }
        print_rows(
            name,
            "μ_supergolden, μ_supersilver, 1, 2, 1/2, 1.234, φ², μ_plasticρ³, 1+10⁻⁸",
            APERTURES,
            &rows,
        );
    }
    homometric_control();
}
