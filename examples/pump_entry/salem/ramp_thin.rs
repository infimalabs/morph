use super::{EnclosedPlane, I, Ladder};

// In color order (0,1), C = [[BBᵀ−I,−B],[Bᵀ,−I]]. Each off-diagonal
// entry of BBᵀ has a unique middle vertex because the graph is a tree.
fn entries<const N: usize>(weight: f64, mut emit: impl FnMut(usize, usize, I)) {
    let edge = |i| if i == N - 1 { I::point(weight) } else { I::ONE };
    let mut diagonal = [I::point(-1.0); N];
    for (first, end) in Ladder::<N>::ARMS {
        for mid in (first..end).step_by(2) {
            let parent = if mid == first { 0 } else { mid - 1 };
            let child = mid + 1;
            let a = edge(mid);
            if child < end {
                let path = a * edge(child);
                emit(parent, child, path);
                emit(child, parent, path);
            }
            for j in [Some(parent), (child < end).then_some(child)]
                .into_iter()
                .flatten()
            {
                let w = if j == parent { a } else { edge(child) };
                diagonal[j] = diagonal[j] + w.square();
                emit(mid, j, w);
                emit(j, mid, I::ZERO - w);
            }
        }
    }
    for (i, d) in diagonal.into_iter().enumerate() {
        emit(i, i, d);
    }
}

pub(super) fn thin_bounds<const N: usize>(
    rung: &Ladder<N>,
    before: &EnclosedPlane<N>,
    after: &EnclosedPlane<N>,
    weight: f64,
) -> ([[I; 2]; 2], usize) {
    let normalized = |plane: &EnclosedPlane<N>| -> [I; N] {
        let norm = plane.square.map(I::sqrt);
        std::array::from_fn(|i| plane.shape[i] / norm[rung.color[i]])
    };
    let v = normalized(before);
    let w = normalized(after);
    let mut cv = [[I::ZERO; 2]; N];
    let mut ctw = [[I::ZERO; 2]; N];
    let mut f = I::ZERO;
    let mut visits = 0;
    entries::<N>(weight, |i, j, c| {
        visits += 1;
        f = f + c.square();
        let a = &mut cv[i][rung.color[j]];
        *a = *a + c * v[j];
        let b = &mut ctw[j][rung.color[i]];
        *b = *b + c * w[i];
    });
    let mut cross = [[I::ZERO; 2]; 2];
    for (i, row) in cv.iter().enumerate() {
        for (k, &value) in row.iter().enumerate() {
            let entry = &mut cross[rung.color[i]][k];
            *entry = *entry + w[i] * value;
        }
    }
    fn square_sum(rows: &[[I; 2]]) -> I {
        rows.iter().flatten().fold(I::ZERO, |s, x| s + x.square())
    }
    let (k, l, r) = (square_sum(&cross), square_sum(&ctw), square_sum(&cv));
    let squares = [[k, l - k], [r - k, f - l - r + k]];
    (
        squares.map(|row| {
            row.map(|s| {
                assert!(s.hi >= 0.0);
                s.sqrt()
            })
        }),
        visits,
    )
}

#[test]
fn directed_sweep_thin_matches_basis() {
    fn compare<const N: usize>() {
        let rung = Ladder::<N>::new();
        for weights in [
            [0.0, 0.0, 0.0],
            [0.0, 0.03125, 0.125],
            [0.0, 0.125, 0.03125],
        ] {
            for pair in weights.windows(2) {
                let a = super::plane(&rung, pair[0], 48).unwrap();
                let b = super::plane(&rung, pair[1], 48).unwrap();
                let reference = super::basis_bounds(&rung, &a, &b, pair[1]);
                let (thin, visits) = thin_bounds(&rung, &a, &b, pair[1]);
                assert!(visits <= 4 * N);
                for (x, y) in thin.iter().flatten().zip(reference.iter().flatten()) {
                    assert!(x.lo <= y.hi && y.lo <= x.hi && x.width() < 1e-4);
                }
            }
        }
    }
    compare::<10>();
    compare::<11>();
    fn count<const N: usize>() -> usize {
        let mut n = 0;
        entries::<N>(0.5, |_, _, _| n += 1);
        n
    }
    assert_eq!([count::<10>(), count::<20>(), count::<40>()], [36, 76, 156]);
}
