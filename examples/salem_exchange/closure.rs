// Planar spin/dilation from the shared quartic, not its four-mode companion map.
fn step([x, y]: [f64; 2], [a, b]: [f64; 2]) -> [f64; 2] {
    [a * x - b * y, b * x + a * y]
}

// Inverse stereographic projection. Outside the equator use the reciprocal
// radius so r² need never be formed for a point escaping towards the north pole.
fn sphere([x, y]: [f64; 2]) -> [f64; 3] {
    let r = x.hypot(y);
    if r <= 1.0 {
        let d = 1.0 + r * r;
        [2.0 * x / d, 2.0 * y / d, (r * r - 1.0) / d]
    } else {
        let t = 1.0 / r;
        let d = 1.0 + t * t;
        let latitude_radius = 2.0 * t / d;
        [
            latitude_radius * (x / r),
            latitude_radius * (y / r),
            (1.0 - t * t) / d,
        ]
    }
}

fn chord([x, y, z]: [f64; 3], [u, v, w]: [f64; 3]) -> f64 {
    (x - u).hypot(y - v).hypot(z - w)
}

pub(super) fn print() {
    let (scale, angle) = super::shared_quartic();
    let (sin, cos) = angle.sin_cos();
    let factor = [scale * cos, scale * sin];
    let mut pair: [[f64; 2]; 2] = [[1.0, 0.0], [-1.0, 0.0]];
    println!("Same two labels, starting at +1 and -1. Sphere has radius one.");
    println!("tick   planar separation   spherical chord   radial-disk separation");
    for n in 0..=12 {
        let [p, q] = pair;
        let r = p[0].hypot(p[1]);
        let planar = (p[0] - q[0]).hypot(p[1] - q[1]);
        let d = chord(sphere(p), sphere(q));
        assert_eq!(q, [-p[0], -p[1]]); // Opposite bearings, same unoriented line.
        let disk = planar / (1.0 + r); // Distance after z -> z/(1+|z|) on this pair.
        assert!((d - 4.0 / (r + 1.0 / r)).abs() < 1e-14);
        assert_eq!(d < 0.01, n == 12);
        if matches!(n, 0 | 11 | 12) {
            println!("{n:4}   {planar:17.6}   {d:15.9}   {disk:22.9}");
        }
        pair = pair.map(|z| step(z, factor));
    }
    println!("Below 0.01 at tick 12: one limiting pole, no finite meeting or return.");
    println!(
        "Keep the bearing: the two labels remain a half-turn apart. Keep only the line: they tie."
    );
    let start = [1.0, 0.0];
    let quarter_turn = [0.0, 1.0];
    let mut p = start;
    for n in 1..=4 {
        p = step(p, quarter_turn);
        assert_eq!(sphere(p) == sphere(start), n == 4);
    }
    println!("Control: a unit-scale quarter-turn really returns at tick 4.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_bearings_survive_when_the_height_rounds_to_one() {
        assert_eq!(sphere([0.0, 0.0]), [0.0, 0.0, -1.0]);
        let [x, y, z] = sphere([1e200, 0.0]);
        assert_eq!((y, z), (0.0, 1.0));
        assert!(x > 0.0 && (x * 1e200 - 2.0).abs() < 1e-14);
        assert_eq!(sphere([-1e200, 0.0]), [-x, 0.0, z]);
    }

    #[test]
    fn reciprocal_radii_meet_at_the_equator_not_at_the_same_pole() {
        for r in [0.5, 1.0, 2.0] {
            let p = sphere([r * 0.6, r * 0.8]);
            let q = sphere([0.6 / r, 0.8 / r]);
            assert!(chord([p[0], p[1], -p[2]], q) < 1e-14);
            assert_eq!(chord(p, q) < 1e-14, r == 1.0);
        }
    }
}
