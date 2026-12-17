use super::*;
use crate::experimental::cartan::characteristic;

type Matrix = Vec<Vec<i64>>;

fn matrix(n: usize, at: impl Fn(usize, usize) -> i64) -> Matrix {
    (0..n).map(|i| (0..n).map(|j| at(i, j)).collect()).collect()
}

fn companion(g: &[i64]) -> Matrix {
    let n = g.len() - 1;
    matrix(n, |i, j| {
        if j + 1 == n {
            -g[i]
        } else {
            i64::from(i == j + 1)
        }
    })
}

fn law(a: &Matrix) -> Vec<i128> {
    characteristic(a)
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect()
}

fn wide(g: &[i64]) -> Vec<i128> {
    g.iter().copied().map(i128::from).collect()
}

#[test]
fn composite_laws_match_built_operators() {
    // Explicit matrices provide an independent oracle for the resultant
    // kernels, including at powers that merge eigenvalues.
    for (f, g) in [
        (&[-1, -1, 1][..], &[-1, -1, 0, 1][..]),
        (&[1, 1, 1][..], &[1, 2, 1][..]),
    ] {
        let (a, b) = (companion(f), companion(g));
        let (n, m) = (a.len(), b.len());
        let (f, g) = (wide(f), wide(g));
        let direct = matrix(n + m, |i, j| match (i < n, j < n) {
            (true, true) => a[i][j],
            (false, false) => b[i - n][j - n],
            _ => 0,
        });
        let kronecker = matrix(n * m, |i, j| a[i / m][j / m] * b[i % m][j % m]);
        assert_eq!(sum(&f, &g), Ok(law(&direct)));
        assert_eq!(tensor(&f, &g), Ok(law(&kronecker)));

        for (g, a) in [(&f, &a), (&g, &b)] {
            let n = a.len();
            let mut power = matrix(n, |i, j| i64::from(i == j));
            for k in 0..=6 {
                assert_eq!(stride(g, k), Ok(law(&power)));
                power = matrix(n, |i, j| (0..n).map(|l| power[i][l] * a[l][j]).sum());
            }
            let reversed = matrix(n, |i, j| {
                if j == 0 {
                    i64::try_from(-g[i + 1] / g[0]).unwrap()
                } else {
                    i64::from(i + 1 == j)
                }
            });
            assert_eq!(reciprocal(g), Ok(law(&reversed)));
            for gain in [-2, 0, 3] {
                let scaled = matrix(n, |i, j| gain * a[i][j]);
                assert_eq!(scale(g, gain.into()), Ok(law(&scaled)));
            }
        }
    }
}
