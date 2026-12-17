//! Two marked null directions, two native integral isometries, and a paid lift.
use super::{Poly, apply, cartan, det, dot, identity, product, rank};

const N: usize = 12;
const DELTA: [usize; 2] = [8, 9];
const PARTNER: [usize; 2] = [10, 11];

fn gram() -> Vec<Poly> {
    let mut g = cartan(8);
    g.resize_with(N, Vec::new);
    for row in &mut g {
        row.resize(N, 0);
    }
    for (d, f) in DELTA.into_iter().zip(PARTNER) {
        g[d][f] = 1;
        g[f][d] = 1;
    }
    g
}

fn clock(g: &[Poly], arm: usize) -> Vec<Poly> {
    let (d, other) = (DELTA[arm], DELTA[1 - arm]);
    let (f, other_f) = (PARTNER[arm], PARTNER[1 - arm]);
    let mut t = identity(N);
    for j in 0..N {
        // Eichler translation by the first simple root (norm two).
        // T(x) = x + <δ,x> α - (<α,x> + <δ,x>) δ.
        let tip = g[d][j];
        t[0][j] += tip;
        t[d][j] -= g[0][j] + tip;
        // Shear the two marked nulls; apply the inverse transpose to their partners.
        t[other][j] += t[d][j];
        t[f][j] -= t[other_f][j];
    }
    t
}

fn transpose(m: &[Poly]) -> Vec<Poly> {
    (0..m[0].len())
        .map(|j| m.iter().map(|row| row[j]).collect())
        .collect()
}

fn promised(g: &[Poly], ports: [bool; 2]) -> Vec<Poly> {
    g.iter()
        .take(10)
        .chain(
            PARTNER
                .iter()
                .zip(ports)
                .filter(|&(_, on)| on)
                .map(|(&f, _)| &g[f]),
        )
        .cloned()
        .collect()
}

fn closed_rank(read: &[Poly], ticks: &[&[Poly]]) -> usize {
    let mut rows = read.to_vec();
    for tick in ticks {
        rows.extend(product(read, tick));
    }
    let dim = rank(rows.clone());
    let mut check = rows.clone();
    for tick in ticks {
        check.extend(product(&rows, tick));
    }
    assert_eq!(
        rank(check),
        dim,
        "one-pullback span must be closed under every allowed tick"
    );
    dim
}

#[test]
fn rank_twelve_gram_and_both_ticks_are_exact() {
    let g = gram();
    assert_eq!(det(g.clone()), 1);
    assert_eq!(g, transpose(&g));
    assert!((0..N).all(|i| g[i][i] % 2 == 0));
    // Sylvester's criterion on the E8 summand; each U has eigenvalues ±1.
    for n in 1..=8 {
        assert!(det(g[..n].iter().map(|r| r[..n].to_vec()).collect::<Vec<_>>()) > 0);
    }
    for [d, f] in std::array::from_fn::<_, 2, _>(|i| [DELTA[i], PARTNER[i]]) {
        assert_eq!([g[d][d], g[d][f], g[f][d], g[f][f]], [0, 1, 1, 0]);
        assert!(
            (0..N)
                .filter(|i| *i != d && *i != f)
                .all(|i| g[d][i] == 0 && g[f][i] == 0)
        );
    }
    let units = identity(N);
    for arm in 0..2 {
        let t = clock(&g, arm);
        assert_eq!(product(&transpose(&t), &product(&g, &t)), g);
        assert_eq!(apply(&t, &units[DELTA[1 - arm]]), units[DELTA[1 - arm]]);
        assert_ne!(apply(&t, &units[PARTNER[arm]]), units[PARTNER[arm]]);
        assert_eq!(det(t), 1);
    }
}

#[test]
fn rank_twelve_pullbacks_distinguish_clock_admission_from_read_admission() {
    let g = gram();
    let [a, b] = [clock(&g, 0), clock(&g, 1)];
    let unit = identity(N);
    for (ports, expected) in [
        ([false, false], [10, 10, 10, 10]),
        ([true, false], [11, 11, 12, 12]),
        ([false, true], [11, 12, 11, 12]),
        ([true, true], [12, 12, 12, 12]),
    ] {
        let read = promised(&g, ports);
        for (i, on) in ports.into_iter().enumerate() {
            let seen = apply(&read, &unit[DELTA[i]]);
            assert_eq!(seen.iter().map(|x| x.abs()).sum::<i128>(), i128::from(on));
        }
        for (ticks, dim) in [
            &[][..],
            &[a.as_slice()][..],
            &[b.as_slice()][..],
            &[a.as_slice(), b.as_slice()][..],
        ]
        .into_iter()
        .zip(expected)
        {
            assert_eq!(closed_rank(&read, ticks), dim);
        }
    }
    assert_ne!(
        product(&a, &b),
        product(&b, &a),
        "ports do not make the clocks commute"
    );
}

#[test]
fn rank_twelve_first_cross_tick_reveals_one_folded_mark() {
    let g = gram();
    let ticks = [clock(&g, 0), clock(&g, 1)];
    let common = promised(&g, [false; 2]);
    for arm in 0..2 {
        let other = 1 - arm;
        let folded = DELTA[other];
        let active = promised(&g, [arm == 0, arm == 1]);
        for delay in [0, 1, 3, 7] {
            // Two unequal local rates. Vary the offset to move the first cross
            // tick, never the rank required once that transition is admitted.
            let schedule = std::iter::repeat_n(arm, delay).chain([other, arm, arm, other, arm]);
            let [mut u, mut v] = [0, 3].map(|mark| {
                let mut x = vec![1; N];
                x[folded] = mark;
                x
            });
            assert_eq!(apply(&active, &u), apply(&active, &v));
            let mut first = None;
            for (i, next) in schedule.enumerate() {
                if i == delay {
                    // The still-folded states differ only in one marked word.
                    // One partner pairing recovers it before the new tick.
                    let mut reopened = u.clone();
                    reopened[folded] = dot(&g[PARTNER[other]], &v);
                    assert_eq!(reopened, v);
                    assert_eq!(apply(&ticks[next], &reopened), apply(&ticks[next], &v));
                }
                u = apply(&ticks[next], &u);
                v = apply(&ticks[next], &v);
                assert_eq!(apply(&common, &u), apply(&common, &v));
                if first.is_none() && apply(&active, &u) != apply(&active, &v) {
                    first = Some(i + 1);
                    assert_eq!(dot(&g[PARTNER[arm]], &v) - dot(&g[PARTNER[arm]], &u), 3);
                }
            }
            assert_eq!(first, Some(delay + 1));
        }
    }
}
