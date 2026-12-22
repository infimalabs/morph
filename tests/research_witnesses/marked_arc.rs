const N: usize = 5;
const O: usize = 0;
const A: usize = 1;
const I: usize = 2;
const B: usize = 3;
const J: usize = 4;

type Point = [i64; 4];

// Direct edge-and-chord oracle. The last two coordinates contribute a
// separate alternating pairing so the same oracle can test a higher rank.
fn arc(points: &[Point; N], start: usize, edges: usize) -> i64 {
    let wedge = |[x, y, u, v]: Point, [a, b, c, d]: Point| x * b - y * a + u * d - v * c;
    let sweep: i64 = (start..start + edges)
        .map(|k| wedge(points[k % N], points[(k + 1) % N]))
        .sum();
    sweep + wedge(points[(start + edges) % N], points[start])
}

fn forward_edges(i: usize, j: usize) -> usize {
    (j + N - i) % N
}

#[derive(Debug, PartialEq, Eq)]
struct Marked {
    prefix: [i64; N],
    a: [i64; N],
    b: [i64; N],
    total: i64,
}

impl Marked {
    fn acquire(read: impl Fn(usize, usize) -> i64) -> Self {
        let prefix = std::array::from_fn(|j| read(O, j));
        let row = |anchor| {
            std::array::from_fn(|j| match j.cmp(&anchor) {
                std::cmp::Ordering::Greater => {
                    prefix[j] - prefix[anchor] - read(anchor, j - anchor)
                }
                std::cmp::Ordering::Less => prefix[j] - prefix[anchor] + read(j, anchor - j),
                std::cmp::Ordering::Equal => 0,
            })
        };
        Self {
            prefix,
            a: row(A),
            b: row(B),
            total: read(O, N),
        }
    }

    fn reconstruct(&self, i: usize, edges: usize) -> i64 {
        let j = (i + edges) % N;
        let d = self.a[B];
        let numerator = self.a[i] * self.b[j] - self.b[i] * self.a[j];
        assert_eq!(numerator % d, 0);
        let wrap = if i + edges >= N { self.total } else { 0 };
        self.prefix[j] - self.prefix[i] + wrap - numerator / d
    }
}

#[test]
fn marked_arc_reconstruction_needs_a_verified_rank_two_span() {
    let points = [
        [0, 0, 0, 0],
        [3, 0, 0, 0],
        [4, 1, 0, 0],
        [2, 3, 0, 0],
        [0, 2, 0, 0],
    ];
    let marked = Marked::acquire(|i, edges| arc(&points, i, edges));
    for i in 0..N {
        for edges in 0..=N {
            assert_eq!(
                marked.reconstruct(i, edges),
                arc(&points, i, edges),
                "start {i}, {edges} edges"
            );
        }
    }

    let late = forward_edges(I, J);
    assert_eq!(arc(&points, I, late), 6);
    for (new_coordinate, area) in [(8, -2), (-8, 14)] {
        let mut lifted = points;
        lifted[I][2] = 1;
        lifted[J][3] = new_coordinate;
        assert_eq!(Marked::acquire(|i, edges| arc(&lifted, i, edges)), marked);
        assert_eq!(arc(&lifted, I, late), area);
    }
}
