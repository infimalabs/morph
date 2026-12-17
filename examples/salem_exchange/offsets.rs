//! Three cyclic arms share one inversion. Coordinates include the three
//! constant directions only to make the permutations explicit.
use std::array::from_fn;

const ARMS: [(usize, usize); 3] = [(0, 8), (8, 8), (16, 4)];
const LEFT: [usize; 3] = [1, 5, 2];
const RIGHT: [usize; 3] = [2, 6, 1];
type Arms = [i128; 20];

fn roots(offsets: [usize; 3]) -> Arms {
    let mut b = [0; 20];
    for ((start, length), q) in ARMS.into_iter().zip(offsets) {
        assert!((1..length).contains(&q));
        b[start] = 1;
        b[start + q] = -1;
    }
    b
}

fn shift(mut p: Arms) -> Arms {
    for (start, length) in ARMS {
        p[start..start + length].rotate_right(1);
    }
    p
}

fn dot(x: &Arms, y: &Arms) -> i128 {
    x.iter().zip(y).fold(0i128, |s, (&a, &b)| {
        s.checked_add(a.checked_mul(b).unwrap()).unwrap()
    })
}

#[derive(Clone, Copy, Default)]
struct Ray {
    p: Arms,
    u: i128,
    v: i128,
}

impl Ray {
    fn tick(self, b: &Arms) -> Self {
        let m = shift(self.p);
        let half = dot(b, b) / 2;
        Self {
            p: from_fn(|i| m[i].checked_add(self.v.checked_mul(b[i]).unwrap()).unwrap()),
            u: self.v,
            v: self
                .u
                .checked_add(dot(b, &m))
                .unwrap()
                .checked_add(self.v.checked_mul(half).unwrap())
                .unwrap(),
        }
    }

    fn pairing(self, other: &Self) -> i128 {
        dot(&self.p, &other.p)
            .checked_sub(self.u.checked_mul(other.v).unwrap())
            .unwrap()
            .checked_sub(self.v.checked_mul(other.u).unwrap())
            .unwrap()
    }
}

fn trace(b: &Arms) -> i128 {
    let mut sum = 0;
    for i in 0..22 {
        let mut basis = Ray::default();
        match i {
            20 => basis.u = 1,
            21 => basis.v = 1,
            _ => basis.p[i] = 1,
        }
        let image = basis.tick(b);
        sum += match i {
            20 => image.u,
            21 => image.v,
            _ => image.p[i],
        };
    }
    sum - 3 // remove the three fixed constant directions
}

#[test]
fn shared_taps_miss_what_one_local_root_sees() {
    let translations = [LEFT, RIGHT].map(roots);
    assert_eq!(translations.each_ref().map(trace), [0, 0]);
    let taps: [Arms; 8] = from_fn(|j| (0..j).fold(roots([1; 3]), |p, _| shift(p)));
    let mut history = [[Ray::default(); 2]; 25];
    for ray in &mut history[0] {
        ray.v = 1;
    }
    for n in 1..history.len() {
        let pair = from_fn(|i| history[n - 1][i].tick(&translations[i]));
        history[n] = pair;
        assert!(pair[0].u > 0);
        assert_eq!((pair[0].u, pair[0].v), (pair[1].u, pair[1].v));
        for i in 0..2 {
            for k in 0..=n {
                assert_eq!(pair[i].pairing(&history[k][i]), -history[n - k][i].u);
            }
        }
        for tap in &taps {
            assert_eq!(dot(tap, &pair[0].p), dot(tap, &pair[1].p));
        }
    }
    assert_eq!(history[1].map(|r| r.p[0] - r.p[1]), [2, 1]);
    assert_eq!(history[1].map(|r| dot(&taps[0], &r.p)), [4, 4]);
}

// Four times the rational conjugacy. Only used on roots and unit vectors.
fn exchange([x, y, z]: [&[i128]; 3]) -> Arms {
    let sum = |i: usize| x[i] + y[i];
    let mut out = [0; 20];
    for i in 0..8 {
        let j = (i + 7) % 8;
        let twice_sum = sum(i) - sum(i ^ 4) + 2 * z[i % 4];
        let twice_diff = 2 * (x[j] - y[j]);
        out[i] = twice_sum + twice_diff;
        out[i + 8] = twice_sum - twice_diff;
        if i < 4 {
            out[i + 16] = 2 * (sum(i) + sum(i + 4));
        }
    }
    out
}

#[test]
fn rational_isometry_commutes_with_the_shift_and_preserves_the_probes() {
    let apply = |p: Arms| exchange([&p[..8], &p[8..16], &p[16..]]);
    assert_eq!(apply(roots(LEFT)), roots(RIGHT).map(|x| 4 * x));
    let tap = roots([1; 3]);
    assert_eq!(apply(tap), tap.map(|x| 4 * x));
    let basis: [Arms; 20] = from_fn(|i| from_fn(|j| i128::from(i == j)));
    let columns = basis.map(apply);
    for (i, col) in columns.iter().enumerate() {
        assert_eq!(apply(shift(basis[i])), shift(*col));
        for (j, other) in columns.iter().enumerate() {
            assert_eq!(dot(col, other), if i == j { 16 } else { 0 });
        }
    }
}
