use morph::{determinant_in_place, experimental::cartan::Cartan};

#[test]
fn rank_ten_light_cone_has_no_proper_simple_root_carrier() {
    const RANK: usize = 10;
    const FULL: usize = (1 << RANK) - 1;
    let star = Cartan::star([1, 2, 6]).unwrap();
    let gram = star.rows();
    let mut workspace = [[0_i128; RANK]; RANK];
    let mut connected = 0;
    let mut affine = None;
    for mask in 1..FULL {
        let mut nodes = [0; RANK];
        let mut n = 0;
        for i in 0..RANK {
            if mask & (1 << i) != 0 {
                nodes[n] = i;
                n += 1;
            }
        }
        let mut edges = 0;
        for (i, &row) in nodes[..n].iter().enumerate() {
            for (j, &col) in nodes[..n].iter().enumerate() {
                workspace[i][j] = i128::from(gram[row][col]);
                edges += usize::from(j > i && gram[row][col] == -1);
            }
        }
        let mut rows = workspace.each_mut().map(|row| &mut row[..n]);
        let det = determinant_in_place(&mut rows[..n]).unwrap();
        // Includes disconnected masks, so these are every principal minor
        // of every proper Gram matrix. Nonnegativity is the PSD criterion.
        assert!(det >= 0, "mask {mask:#x}, Gram determinant {det}");
        if edges + 1 == n {
            connected += 1;
            if det == 0 {
                assert!(affine.replace(mask).is_none());
            }
        }
    }
    assert_eq!(connected, 66);
    assert_eq!(affine, Some(FULL ^ (1 << 9)));
    assert_eq!(star.determinant(), Some(-1));
    assert_eq!(
        star.coxeter_law().as_deref(),
        Some([1, 1, 0, -1, -1, -1, -1, -1, 0, 1, 1].as_slice())
    );

    // The primitive E9 null root and the new tip generate an integral
    // hyperbolic plane, orthogonal to the two short-arm tips.
    let h = [6, 3, 4, 2, 5, 4, 3, 2, 1, 0];
    let mut other_null = h;
    other_null[9] = 1;
    let tip = |idx| std::array::from_fn(|i| i64::from(i == idx));
    let basis = [h, other_null, tip(1), tip(3)];
    let pairing = |u: &[i64; RANK], v: &[i64; RANK]| -> i64 {
        gram.iter()
            .zip(u)
            .map(|(row, &a)| a * row.iter().zip(v).map(|(b, c)| b * c).sum::<i64>())
            .sum()
    };
    assert_eq!(
        basis.map(|u| basis.map(|v| pairing(&u, &v))),
        [[0, -1, 0, 0], [-1, 0, 0, 0], [0, 0, 2, 0], [0, 0, 0, 2]]
    );
}
