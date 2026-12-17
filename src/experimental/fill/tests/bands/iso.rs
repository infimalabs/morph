//! The Lab cube seen from ISO, without changing the deal between views.
//! cargo test --release --features experimental --lib cube_from_iso -- --ignored --nocapture

use super::{Cover, PI, Point, cross, dot, holes, median, normals, widest};
use std::{println, vec::Vec};

#[test]
fn a_cube_hole_can_lie_inside_or_at_a_corner() {
    let mut corners: [Point; 8] =
        core::array::from_fn(|i| [0, 1, 2].map(|k| if i & (1 << k) == 0 { -1. } else { 1. }));
    let room = 1e-7;
    assert!((holes::cube(&mut corners, room) - 3_f64.sqrt()).abs() <= room);
    assert!((holes::cube(&mut [[0.25, 0., 0.]], room) - 3.5625_f64.sqrt()).abs() <= room);
}

/// Camera-to-world in viz/src/camera.rs, Pose::Iso: a downward pitch
/// of atan(1/sqrt(2)) and a yaw of pi/4 put the eye on (1,1,1).
/// Equal widths in azimuth and cosine cut equal solid angles about it.
fn views(iso: Point, rings: usize, min_cos: f64) -> impl Iterator<Item = Point> {
    let r = core::f64::consts::FRAC_1_SQRT_2;
    let right = [r, 0., -r];
    let up = cross(iso, right);
    (0..rings).flat_map(move |i| {
        let z = 1. - (1. - min_cos) * (i as f64 + 0.5) / rings as f64;
        let radius = (1. - z * z).sqrt();
        (0..64).map(move |j| {
            let (s, c) = ((j as f64 + 0.5) * PI / 32.).sin_cos();
            [0, 1, 2].map(|k| z * iso[k] + radius * (c * right[k] + s * up[k]))
        })
    })
}

fn sample(cover: &Cover<'_>, offset: usize) {
    let mut steps = Vec::new();
    let mut gaps = Vec::with_capacity(normals::COUNT);
    let mut lines = Vec::with_capacity(normals::COUNT);
    for at in normals::centres(cover.points.len(), offset) {
        steps.clear();
        steps.extend(cover.steps(at));
        if let Some(sheet) = widest(&mut steps) {
            gaps.push(sheet.gap);
            lines.extend(sheet.normal);
        }
    }
    let iso = [1. / 3_f64.sqrt(); 3];
    let n = lines.len();
    let angles = lines.iter().map(|&v| dot(v, iso).abs().asin().to_degrees());
    println!(
        "sample {offset}: {n} normals, {} tied, {} omitted; gap {:.6}, ISO angle {:.3} deg",
        gaps.len() - n,
        normals::COUNT - gaps.len(),
        median(gaps),
        median(angles.collect())
    );
    // The factor by which orthographic projection shrinks a sheet's
    // area is the absolute dot product of its normal and the view.
    let hits = |view| lines.iter().filter(|&&v| dot(v, view).abs() <= 0.1).count();
    let here = hits(iso);
    let poses = [iso, [0., 0., 1.], [1., 0., 0.], [0., 1., 0.]];
    println!("ISO/front/side/top: {:?} of {n}", poses.map(hits));
    for (label, directions) in [
        ("10 deg", views(iso, 8, 10_f64.to_radians().cos())),
        ("whole sky", views(iso, 32, -1.)),
    ] {
        let mut rank = [0_usize; 3];
        let mut total = 0;
        for view in directions {
            let count = hits(view);
            match count.cmp(&here) {
                core::cmp::Ordering::Less => rank[0] += 1,
                core::cmp::Ordering::Equal => rank[1] += 1,
                core::cmp::Ordering::Greater => rank[2] += 1,
            }
            total += count;
        }
        let mean = total as f64 / (n * rank.iter().sum::<usize>()) as f64;
        println!("{label}: mean {mean:.5}, fewer/equal/more than ISO {rank:?}");
    }
}

#[test]
#[ignore = "measures the six cube deals and their sheets from fixed views"]
fn cube_from_iso() {
    normals::deals(|name, shares| {
        let mut cover = Cover::cube(shares);
        let mut pair = f64::INFINITY;
        let mut crowded = 0;
        for at in 0..shares.len() {
            let (_, d) = cover.nearest(at).expect("within three spacings");
            pair = pair.min(d);
            crowded += usize::from(d < 0.75);
        }
        println!("{} {name}: pair {pair:.6} crowded {crowded}", shares.len());
        for offset in [0, 1] {
            sample(&cover, offset);
        }
        // This rearranges the points, so use the box index only above.
        let largest = holes::cube(&mut cover.points, 1e-7 * cover.spacing) / cover.spacing;
        println!("hole {largest:.7}");
    });
}
