//! Pairing probes on the A24 Niemeier lattice, not returns of a fixed seed.
use super::{IntegerImage, LiftError, contains, from_fn, smith};

type Row = [i128; 24];

// State basis e_k - e_24 for 0 <= k < 23, then w = sum(e_0..e_4) - 1/5.
fn root(i: usize, j: usize) -> Row {
    let entry = |k| i128::from(i == k) - i128::from(j == k);
    from_fn(|k| match k {
        23 => i128::from(i < 5) - i128::from(j < 5),
        _ => entry(k) - entry(24),
    })
}

fn orbit(q: usize, tick: usize) -> Row {
    root(tick % q, q + tick % (25 - q))
}

fn glue() -> Row {
    from_fn(|k| if k == 23 { 4 } else { i128::from(k < 5) })
}

#[test]
fn five_components_leave_four_unseen_directions() {
    let rows: [Row; 20] = from_fn(|i| orbit(10, i));
    assert_eq!(smith(24, &rows).unwrap().rank(), 20);
    let span = contains(&rows);
    for i in 20..30 {
        assert!(span(orbit(10, i)));
    }
    assert!(!span(root(0, 1)));
}

#[test]
fn four_bridges_restore_rank_but_the_fifth_reading_restores_the_lattice() {
    let rows: [Row; 25] = from_fn(|i| match i {
        0..20 => orbit(10, i),
        20..24 => root(i - 20, i - 19),
        _ => glue(),
    });
    let bridged = smith(24, &rows[..24]).unwrap();
    assert_eq!((bridged.rank(), bridged.image_index()), (24, Some(5)));
    // Even the remaining rotations of the bridge lie in this root span.
    let roots = contains(rows.first_chunk::<24>().unwrap());
    for i in 4..10 {
        assert!(roots(root(i, (i + 1) % 10)));
    }
    assert!(!roots(glue()));
    let decoder = contains(&rows);
    for j in 0..24 {
        assert!(decoder(from_fn(|i| i128::from(i == j))));
    }
}

#[test]
fn all_roots_still_need_one_glue_probe() {
    let glue = glue();
    for q in [11, 12] {
        let rows: [Row; 24] = from_fn(|i| orbit(q, i));
        let form = smith(24, &rows).unwrap();
        assert_eq!(form.rank(), 24);
        assert_eq!(form.image_index(), Some(5));
        let span = contains(&rows);
        // These simple roots generate every later difference, on or off schedule.
        assert!((0..24).all(|j| span(root(j, j + 1))));
        assert!(!span(glue));

        let image = IntegerImage::new(rows).unwrap();
        let impossible = from_fn(|i| i128::from(i % q == 0));
        assert_eq!(image.lift(impossible), Err(LiftError::NotInImage));
        // Five times the rational solution: w + 4e_0 - e_1 - ... - e_4.
        let mut state = [0; 24];
        state[..5].copy_from_slice(&[4, -1, -1, -1, -1]);
        state[23] = 1;
        assert_eq!(image.lift(impossible.map(|x| 5 * x)), Ok(state));

        let mut extended = [[0; 24]; 25];
        extended[..24].copy_from_slice(&rows);
        extended[24] = glue;
        let decoder = contains(&extended);
        // Each lift checks an integer combination giving one coordinate row.
        for j in 0..24 {
            assert!(decoder(from_fn(|i| i128::from(i == j))));
        }
    }
}
