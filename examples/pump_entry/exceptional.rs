//! Divisors in h, e₁, …, eₙ coordinates; unneeded tail entries stay zero.
use std::collections::BTreeSet;

type Class = [i32; 10];

fn classes(n: usize, degrees: std::ops::RangeInclusive<i32>) -> BTreeSet<Class> {
    let mut found = BTreeSet::new();
    // Keep the full class at the leaf so distinct assignments retain their labels.
    fn enumerate(v: &mut Class, n: usize, i: usize, sum: i32, sq: i32, out: &mut BTreeSet<Class>) {
        if sum * sum > (n + 1 - i) as i32 * sq {
            return;
        }
        if i > n {
            if sq == 0 {
                out.insert(*v);
            }
            return;
        }
        let r = sq.isqrt();
        for x in -r..=r {
            v[i] = x;
            enumerate(v, n, i + 1, sum - x, sq - x * x, out);
        }
    }
    for a in degrees {
        let mut v = [0; 10];
        v[0] = a;
        enumerate(&mut v, n, 1, 1 - 3 * a, a * a + 1, &mut found);
    }
    found
}

fn tick(mut v: Class, n: usize) -> Class {
    // Reflect in h−e₁−e₂−e₃, then each eᵢ−eᵢ₊₁.
    let k = v[..4].iter().sum::<i32>();
    v[0] += k;
    for x in &mut v[1..=3] {
        *x -= k;
    }
    for i in 1..n {
        v.swap(i, i + 1);
    }
    v
}

#[test]
fn exceptional_classes_on_finite_rungs() {
    for (n, total) in (3..=8).zip([6, 10, 16, 27, 56, 240]) {
        let mut set = classes(n, -1..=7);
        assert_eq!(set.len(), total);
        if n == 8 {
            let counts: Vec<_> = (0..=6)
                .map(|a| set.iter().filter(|v| v[0] == a).count())
                .collect();
            assert_eq!(counts, [8, 28, 56, 56, 56, 28, 8]);
        }
        let mut k = [0; 10];
        k[0] = -3;
        k[1..=n].fill(1);
        assert_eq!(tick(k, n), k);
        let mut cycles = Vec::new();
        while let Some(&start) = set.first() {
            let mut v = start;
            let mut length = 0;
            loop {
                assert!(set.remove(&v));
                v = tick(v, n);
                length += 1;
                if v == start {
                    break;
                }
            }
            cycles.push(length);
        }
        cycles.sort_unstable();
        match n {
            6 => assert_eq!(cycles, [3, 12, 12]),
            7 => assert_eq!(cycles, [2, 18, 18, 18]),
            8 => assert_eq!(cycles, [30; 8]),
            _ => (),
        }
    }
}

#[test]
fn exceptional_classes_at_unity_have_unbounded_degree() {
    for (a, count) in (0..=3).zip([9, 36, 126, 252]) {
        assert_eq!(classes(9, a..=a).len(), count);
    }
    // e₉ + t(e₁−e₂) + t²F, F = −K. Pairings certify the identity for every t.
    let pair = |v: Class, w: Class| v[0] * w[0] - (1..10).map(|i| v[i] * w[i]).sum::<i32>();
    let mut f = [-1; 10];
    f[0] = 3;
    let mut e = [0; 10];
    e[9] = 1;
    let mut d = [0; 10];
    d[1] = 1;
    d[2] = -1;
    assert_eq!(
        [
            pair(e, e),
            pair(e, d),
            pair(e, f),
            pair(d, d),
            pair(d, f),
            pair(f, f)
        ],
        [-1, 0, 1, -2, 0, 0]
    );
}
