//! Adjacency readings of the supersilver broom. Index order is
//! h, v, f, a₁, b₁, a₂, b₂, then the tail from v out to p.
use super::{Poly, broom_edges, det};

fn walk(edges: &[(usize, usize)], state: &[i128]) -> Poly {
    let mut next = vec![0; state.len()];
    for &(i, j) in edges {
        next[i] += state[j];
        next[j] += state[i];
    }
    next
}

fn recover(mut tip: Poly, [b, a, through]: [i128; 3]) -> Poly {
    let r = tip.len() - 4;
    let mut x = vec![0; r + 7];
    let mut outer = vec![0; tip.len()];
    // Shift the current trace and subtract the known neighbour to walk
    // inward. At v the next trace is the sum w=h+f, not h alone.
    for i in (7..x.len()).rev().chain([1]) {
        x[i] = tip[0];
        for (out, &next) in outer.iter_mut().zip(&tip[1..]) {
            *out = next - *out;
        }
        outer.truncate(tip.len() - 1);
        std::mem::swap(&mut tip, &mut outer);
    }
    let c = tip[1] - 2 * outer[0];
    let d = tip[2] - 2 * outer[1];
    let h = through - b;
    (x[0], x[2]) = (h, tip[0] - h);
    (x[3], x[4], x[5], x[6]) = (a, b, c - a, d - 2 * h - b);
    x
}

#[test]
fn broom_tip_impulses_see_the_growth_but_miss_three_modes() {
    for r in 1..=8 {
        let edges: Vec<_> = broom_edges(2, r).collect();
        let n = r + 4;
        let mut impulse = vec![0; r + 7];
        impulse[r + 6] = 1;
        let moments: Poly = (0..2 * n)
            .map(|_| {
                let m = impulse[r + 6];
                impulse = walk(&edges, &impulse);
                m
            })
            .collect();
        let hankel = |a, b| -> Vec<Poly> {
            (0..n)
                .map(|i| {
                    (0..n)
                        .map(|j| a * moments[i + j] + b * moments[i + j + 1])
                        .collect()
                })
                .collect()
        };
        assert_eq!(det(hankel(1, 0)), 16);
        assert_eq!(det(hankel(2, -1)), -32 * r as i128);
        for t in [-1, 0, 1] {
            let mut hidden = if t == 0 {
                vec![1, 0, -1, 0, -1, 0, -1]
            } else {
                vec![0, 0, 0, 1, t, -1, -t]
            };
            hidden.resize(r + 7, 0);
            assert_eq!(
                walk(&edges, &hidden),
                hidden.iter().map(|x| t * x).collect::<Poly>()
            );
        }
    }
}

#[test]
fn broom_tip_needs_the_third_short_reading_for_integer_recovery() {
    for r in 1..=20 {
        let edges: Vec<_> = broom_edges(2, r).collect();
        let read = |initial: &[i128]| {
            let mut state = initial.to_vec();
            let mut short = [0; 3];
            let mut tip = Vec::with_capacity(r + 4);
            for t in 0..r + 4 {
                tip.push(state[r + 6]);
                if let Some(y) = short.get_mut(t) {
                    *y = state[4];
                }
                state = walk(&edges, &state);
            }
            (tip, short)
        };
        for j in 0..r + 7 {
            let mut basis = vec![0; r + 7];
            basis[j] = 1;
            let (tip, short) = read(&basis);
            assert_eq!(recover(tip, short), basis);
        }
        // Same observations as zero until the short tip sees h.
        let mut rival = vec![1, 0, -1, 0, 0, 0, -2];
        rival.resize(r + 7, 0);
        assert_eq!(read(&rival), (vec![0; r + 4], [0, 0, 1]));
    }
}
