use super::natural::{Count, Sum};
use std::collections::BTreeSet;

const INNER: usize = 17;
const SIZE: usize = 27;
type Vertex = [i8; 5];
type Row = [i32; SIZE];

fn neighbor(mut v: Vertex, axis: usize, step: i8) -> Vertex {
    v[axis] += step;
    v.sort_unstable();
    let v = v.map(|x| x - v[2]);
    v.min(std::array::from_fn(|i| -v[4 - i]))
}

fn combine(a: i32, x: &Row, b: i32, y: &Row) -> Row {
    std::array::from_fn(|i| a * x[i] + b * y[i])
}

struct Solve {
    pivot: usize,
    divisor: (u32, u32),
    terms: Vec<(usize, i32, i32)>,
}

pub(super) struct Walk {
    solves: Vec<Solve>,
    stencils: Vec<Vec<(usize, i32)>>,
    counts: [Count; SIZE],
    next: [Count; INNER],
    sum: Sum,
}

// Radius, then lexicographic order: indices 0..26 are A..Z, AA.
fn vertices() -> Vec<Vertex> {
    let mut vertices = vec![[0; 5]];
    let mut first = 0;
    let mut sizes = [1; 6];
    for radius in 1..=5 {
        let mut layer = BTreeSet::new();
        for &v in &vertices[first..] {
            for i in 0..5 {
                for s in [-1, 1] {
                    let w = neighbor(v, i, s);
                    if w.iter().map(|x| x.abs()).sum::<i8>() == radius {
                        layer.insert(w);
                    }
                }
            }
        }
        sizes[radius as usize] = layer.len();
        first = vertices.len();
        vertices.extend(layer);
    }
    assert_eq!(sizes, [1, 1, 3, 4, 8, 10]);
    assert_eq!((first, vertices.len()), (INNER, SIZE));
    vertices
}

type Gradients = Vec<Vec<(i32, Row)>>;

fn measure(vertices: &[Vertex]) -> (Vec<Row>, Gradients) {
    let mut stencils = Vec::new();
    let mut gradients = Vec::new();
    for &v in &vertices[..INNER] {
        let adjacent = |s| -> [usize; 5] {
            std::array::from_fn(|i| {
                vertices
                    .iter()
                    .position(|&w| w == neighbor(v, i, s))
                    .unwrap()
            })
        };
        let (minus, plus) = (adjacent(-1), adjacent(1));
        let mut row = [0; SIZE];
        for i in minus.into_iter().chain(plus) {
            row[i] += 1;
        }
        stencils.push(row);
        let mut gaps = Vec::new();
        for i in 1..5 {
            let gap = i32::from(v[i] - v[i - 1]);
            if gap == 0 {
                continue;
            }
            let mut grad = [0; SIZE];
            grad[minus[i]] += 1;
            grad[plus[i - 1]] += 1;
            grad[plus[i]] -= 1;
            grad[minus[i - 1]] -= 1;
            gaps.push((gap, grad));
        }
        gradients.push(gaps);
    }
    (stencils, gradients)
}

fn solve_boundary(stencils: &[Row], gradients: &[Vec<(i32, Row)>]) -> Vec<Solve> {
    let id = |letter: u8| usize::from(letter - b'A');
    // (s,g) denotes (s + t*g) dot C[t-1] = 0, from the gap moment identity.
    let moment = |name, i: usize| {
        let (gap, grad): (i32, Row) = gradients[id(name)][i];
        (stencils[id(name)].map(|x| gap * x), grad.map(|x| -x))
    };
    let contrast = |name, i: usize, j: usize| {
        let (a, x) = gradients[id(name)][i];
        let (b, y) = gradients[id(name)][j];
        (combine(b, &x, -a, &y), [0; SIZE])
    };
    // The two equations for P share X and Z. Cancel X in the row for Z.
    let (px, _) = contrast(b'P', 0, 1);
    let (ps, pg) = moment(b'P', 1);
    let x = id(b'X');
    assert_eq!((px[x], ps[x], pg[x]), (-1, 1, 0));
    let rows = [
        (id(b'Z') + 1, moment(b'Q', 0)),
        (id(b'Z'), (combine(1, &ps, 1, &px), pg)),
        (x, (px, [0; SIZE])),
        (id(b'W'), moment(b'O', 0)),
        (id(b'Y'), contrast(b'N', 1, 2)),
        (id(b'V'), contrast(b'N', 0, 2)),
        (id(b'U'), moment(b'M', 0)),
        (id(b'T'), contrast(b'L', 0, 1)),
        (id(b'S'), contrast(b'K', 0, 1)),
        (id(b'R'), moment(b'J', 0)),
    ];
    let mut known: [bool; SIZE] = std::array::from_fn(|i| i < INNER);
    let solves = rows
        .into_iter()
        .map(|(pivot, (s, g))| {
            let (a, b) = (s[pivot], g[pivot]);
            assert!((b == 0 && a != 0) || (b != 0 && a == 4 * b));
            assert!(!known[pivot]);
            let sign = a.signum();
            let mut terms = Vec::new();
            for i in 0..SIZE {
                if i != pivot && (s[i] != 0 || g[i] != 0) {
                    assert!(known[i]);
                    terms.push((i, -sign * s[i], -sign * g[i]));
                }
            }
            known[pivot] = true;
            Solve {
                pivot,
                divisor: (a.unsigned_abs(), b.unsigned_abs()),
                terms,
            }
        })
        .collect();
    assert!(known.into_iter().all(|k| k));
    solves
}

impl Walk {
    pub(super) fn new() -> Self {
        let (stencils, gradients) = measure(&vertices());
        let solves = solve_boundary(&stencils, &gradients);
        let stencils = stencils
            .into_iter()
            .map(|row| {
                row.into_iter()
                    .enumerate()
                    .filter(|&(_, k)| k != 0)
                    .collect()
            })
            .collect();
        let mut counts: [Count; SIZE] = std::array::from_fn(|_| Count::default());
        counts[0] = Count::from(1);
        Self {
            solves,
            stencils,
            counts,
            next: Default::default(),
            sum: Sum::default(),
        }
    }

    pub(super) fn origin(&self) -> &Count {
        &self.counts[0]
    }

    pub(super) fn step(&mut self, t: u32) {
        for solve in &self.solves {
            for &(i, c, g) in &solve.terms {
                self.sum
                    .add(i64::from(c) + i64::from(t) * i64::from(g), &self.counts[i]);
            }
            let value = &mut self.counts[solve.pivot];
            self.sum.store(value);
            let (a, b) = solve.divisor;
            value.div_exact(u64::from(a) + u64::from(t) * u64::from(b), t);
        }
        for (stencil, out) in self.stencils.iter().zip(&mut self.next) {
            for &(i, k) in stencil {
                self.sum.add(i64::from(k), &self.counts[i]);
            }
            self.sum.store(out);
        }
        self.counts[..INNER].swap_with_slice(&mut self.next);
    }
}
