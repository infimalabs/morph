//! Finite inverse Jacobi problem. For H=K/2 the integer at order j is 2^j m_j.

fn moments<const N: usize, const M: usize>(k: [[i64; N]; N]) -> [i64; M] {
    let mut state = [0; N];
    state[0] = 1;
    core::array::from_fn(|_| {
        let value = state[0];
        state = k.map(|row| row.iter().zip(state).map(|(a, b)| a * b).sum());
        value
    })
}

#[test]
fn inverse_path_peels_link_weights_from_endpoint_returns() {
    let k = [[2, 1, 0, 0], [1, -1, 2, 0], [0, 2, 3, 3], [0, 0, 3, 1]];
    let data = moments::<4, 10>(k);
    let mut m = data[..8].to_vec();
    let mut recovered = [[0; 4]; 4];
    for j in 0..4 {
        assert_eq!(m[0], 1);
        let mut inv = vec![1; m.len()];
        for i in 1..m.len() {
            inv[i] = -(1..=i).map(|l| m[l] * inv[i - l]).sum::<i64>();
        }
        recovered[j][j] = -inv[1];
        if j + 1 < 4 {
            let b2 = -inv[2];
            let b = b2.isqrt();
            assert!(b > 0 && b * b == b2);
            recovered[j][j + 1] = b;
            recovered[j + 1][j] = b;
            m = inv[2..]
                .iter()
                .map(|&x| {
                    assert_eq!(x % b2, 0);
                    -x / b2
                })
                .collect();
        }
    }
    assert_eq!(recovered, k);
    assert_eq!(moments::<4, 10>(recovered)[8..], data[8..]);

    let mut changed = k;
    changed[3][3] += 5;
    let later = moments::<4, 10>(changed);
    assert_eq!(later[..7], data[..7]);
    assert_eq!(later[7] - data[7], 5 * (2_i64 * 3).pow(2));
    for matrix in [&mut changed, &mut recovered] {
        matrix[1][2] = 0;
        matrix[2][1] = 0;
    }
    assert_eq!(moments::<4, 10>(changed), moments::<4, 10>(recovered));
}

#[test]
fn inverse_path_cannot_identify_a_hidden_star() {
    let star = [
        [0, 2, 0, 0, 0],
        [2, 0, 1, 2, 2],
        [0, 1, 0, 0, 0],
        [0, 2, 0, 0, 0],
        [0, 2, 0, 0, 0],
    ];
    let path = [[0, 2, 0], [2, 0, 3], [0, 3, 0]];
    assert_eq!(moments::<5, 16>(star), moments::<3, 16>(path));
}
