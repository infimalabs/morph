use morph::cover;
use morph::experimental::bend::{Bend, Chart, Form, Prepared};
use morph::experimental::fill::{cells, radii};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_2_SQRT_PI};

const DOTS: u64 = 32_768;

fn golden(count: u64) -> Vec<[f64; 2]> {
    (0..count).map(|dot| cover::golden(dot, count)).collect()
}

fn cap(amount: f64) -> Prepared {
    Form::of(Chart::Disk)
        .bent(Bend::Cap, amount)
        .prepare()
        .unwrap()
}

fn corners(count: u64) -> [usize; 4] {
    let shares = golden(count);
    [0.0, 1.0 / 3.0, FRAC_1_SQRT_2, 1.0].map(|amount| {
        cells(&cap(amount), &shares)
            .unwrap()
            .iter()
            .map(<[_]>::len)
            .sum()
    })
}

#[test]
fn golden_cells_have_six_corners_each() {
    let corners = corners(DOTS);
    // On the sphere three cells meet at every corner, so Euler's count
    // gives twelve fewer than six to a cell.
    assert_eq!(corners, [197_448, 197_448, 196_225, 6 * 32_768 - 12]);
}

#[test]
fn golden_cells_keep_their_corners_past_the_box_cap() {
    // Four times the dots would take more boxes than the search keeps on
    // the bent frames, and still a box each on the flat disk.
    let corners = corners(4 * DOTS);
    assert_eq!(corners, [788_343, 788_343, 785_587, 6 * 131_072 - 12]);
}

#[test]
fn cells_about_a_bare_middle_close_across_it() {
    // The dots about the bare middle have cells that reach its centre, far
    // past the boxes searched about them.
    let shares: Vec<[f64; 2]> = (golden(8_192).into_iter())
        .filter(|share| share[1] >= 0.15)
        .collect();
    for amount in [0.0, 1.0 / 3.0, FRAC_1_SQRT_2, 0.9, 1.0] {
        let frame = cap(amount);
        let found = cells(&frame, &shares).unwrap();
        let (mut corners, mut far) = (0, 0);
        for (i, cell) in found.iter().enumerate() {
            corners += cell.len();
            let p = frame.lay(&shares[i]).unwrap().0;
            let reach = (cell.iter())
                .map(|corner| (0..3).map(|k| (corner.at[k] - p[k]).powi(2)).sum::<f64>())
                .fold(0.0, f64::max)
                .sqrt();
            far += usize::from(reach > 0.3);
            // An edge between two cells is an edge of both.
            for across in cell.iter().filter_map(|corner| corner.across) {
                let back = found.get(across).unwrap();
                assert!(
                    back.iter().any(|corner| corner.across == Some(i)),
                    "{amount}: {i} {across}"
                );
            }
        }
        assert!(far >= 20, "{amount}: {far}");
        if amount == 1.0 {
            assert_eq!(corners, 6 * shares.len() - 12);
        }
    }
    // On the flat disk a cell clear of the rim reaches as far as the radius
    // reading says.
    let disk = &cap(0.0);
    let laid: Vec<[f64; 3]> = shares.iter().map(|s| disk.lay(s).unwrap().0).collect();
    let flat: Vec<[f64; 2]> = (laid.iter())
        .map(|p| [p[0] / FRAC_2_SQRT_PI, p[2] / FRAC_2_SQRT_PI])
        .collect();
    let read = radii(&flat).unwrap();
    let found = cells(disk, &shares).unwrap();
    for (i, cell) in found.iter().enumerate() {
        if cell.iter().all(|corner| corner.across.is_some()) {
            let reach = (cell.iter())
                .map(|corner| {
                    (0..3)
                        .map(|k| (corner.at[k] - laid[i][k]).powi(2))
                        .sum::<f64>()
                })
                .fold(0.0, f64::max)
                .sqrt()
                / FRAC_2_SQRT_PI;
            assert!((reach - read[i]).abs() <= 1e-9, "{i}: {reach} {}", read[i]);
        }
    }
}

#[test]
fn cells_on_a_half_sphere_are_open() {
    let sphere = cap(1.0);
    let mut shares = golden(512);
    assert!(cells(&sphere, &shares).is_some());
    // The outermost cells extend across the bare half and cannot close.
    shares.retain(|share| share[1] < 0.5);
    assert!(cells(&sphere, &shares).is_none());
}
