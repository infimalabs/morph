//! The 96 equal-width bands of docs/research/cameras/fractional-shadows.md.
//! Enclose radii and shell shares in units of 10^-18. All products fit
//! u128: the largest is at most 96 times UNIT squared.

use super::{E, PI, TAU, scale, transport};

const UNIT: u128 = 10_u128.pow(18);
const BANDS: u128 = 96;

fn divide(n: u128, d: u128, up: bool) -> u128 {
    if up { n.div_ceil(d) } else { n / d }
}

/// Round 2^(-1/δ) down or up from the first 18 decimals of δ. Bound
/// exp(log(2)/(8δ)) in the opposite direction before reciprocating.
fn kept(delta: u128, up: bool) -> u128 {
    let log = 693_147_180_559_945_309 + u128::from(!up);
    let z = divide(log * UNIT, 8 * (delta + u128::from(up)), !up);
    assert!(z < UNIT);
    let mut exp = UNIT;
    for j in (1..=20).rev() {
        exp = UNIT + divide(exp * z, j * UNIT, !up);
    }
    // The omitted tail is below e/21! < 10^-18.
    exp += u128::from(!up);
    let mut fraction = divide(UNIT * UNIT, exp, up);
    for _ in 0..3 {
        fraction = divide(fraction * fraction, UNIT, up);
    }
    fraction
}

/// Apply both contractions to each surviving interval. The copy anchored
/// at one moves left as the kept fraction increases.
fn addresses([low, high]: [u128; 2], depth: u32) -> Vec<[u128; 2]> {
    let half = UNIT / 2;
    let mut radii = Vec::with_capacity(1 << depth);
    radii.push([half, UNIT]);
    for _ in 0..depth {
        for i in 0..radii.len() {
            let [a, b] = radii[i];
            radii[i] = [
                half + (a - half) * low / UNIT,
                half + ((b - half) * high).div_ceil(UNIT),
            ];
            radii.push([
                UNIT - ((UNIT - a) * high).div_ceil(UNIT),
                UNIT - (UNIT - b) * low / UNIT,
            ]);
        }
    }
    radii
}

/// Fraction outside band edge j/96. For an upper bound round the
/// squared radius ratio down, then every positive factor up.
fn outside(m: u32, j: u128, radius: u128, up: bool) -> u128 {
    if j * UNIT >= BANDS * radius {
        return 0;
    }
    if m == 2 {
        return UNIT;
    }
    let ratio = divide(j * UNIT * UNIT, BANDS * radius, !up);
    let x = UNIT - divide(ratio * ratio, UNIT, !up);
    if m == 4 {
        return x;
    }
    let root = (x * UNIT).isqrt();
    let c = root + u128::from(up && root * root < x * UNIT);
    match m {
        3 => c,
        7 => divide(divide(x * x, UNIT, up) * c, UNIT, up),
        _ => unreachable!(),
    }
}

fn inside(m: u32, j: u128, radii: &[[u128; 2]]) -> [u128; 2] {
    let mut lower = 0;
    let mut upper = 0;
    for &[a, b] in radii {
        lower += UNIT - outside(m, j, b, true);
        upper += UNIT - outside(m, j, a, false);
    }
    let count = radii.len() as u128;
    [lower / count, upper.div_ceil(count)]
}

/// Outside area x balances inside mass 1 - x^(power/2).
fn ordinary(power: i32) -> (f64, f64) {
    let (mut low, mut high) = (0., 1.);
    for _ in 0..54 {
        let x: f64 = (low + high) / 2.;
        if x + x.sqrt().powi(power) < 1. {
            low = x;
        } else {
            high = x;
        }
    }
    let odds = high / (1. - high);
    (0.75_f64.sqrt().powi(power), odds.max(odds.recip()))
}

#[test]
fn fractional_shadows() {
    // Exact control: keeping a quarter at either end leaves a gap
    // about 9/16 after two cuts. In the plane only one address is inside.
    let quarter = [UNIT / 4; 2];
    assert_eq!(inside(2, 54, &addresses(quarter, 2)), quarter);
    // In four coordinates, at 7/8 the first child is wholly inside;
    // the second contributes between (7/8)^2 and one of its own mass.
    assert_eq!(
        inside(4, 84, &addresses(quarter, 1)),
        [113 * UNIT / 128, UNIT]
    );

    println!("whole: skin and solid outside half radius, then their balance odds");
    for d in 3..=8 {
        let (skin, a) = ordinary(d - 2);
        let (solid, b) = ordinary(d);
        println!("{d}: {skin:.6} {solid:.6} {a:.6} {b:.6}");
    }
    assert!((ordinary(3).1 - scale(1.)).abs() < 1e-14);
    assert!((ordinary(4).1 - scale(2.)).abs() < 1e-14);

    // Dimension, floor of its fractional part times UNIT, camera depth.
    for (name, d, delta, depth) in [
        ("plastic", scale(1.), 324_717_957_244_746_025, 6),
        ("golden", scale(2.), 618_033_988_749_894_848, 10),
        ("e", E, 718_281_828_459_045_235, 11),
        ("pi", PI, 141_592_653_589_793_238, 6),
        ("2 pi", TAU, 283_185_307_179_586_476, 6),
    ] {
        let m = d as u32 + 1;
        let radii = addresses([kept(delta, false), kept(delta, true)], depth);
        let width = radii.iter().map(|[a, b]| b - a).max().unwrap();
        let mut widest = 0;
        let mut previous = [0, 0];
        let mut half = [0, 0];
        for j in 0..=BANDS {
            let [a, b] = inside(m, j, &radii);
            assert!(a <= b && previous[0] <= a && previous[1] <= b);
            previous = [a, b];
            widest = widest.max(b - a);
            if j == BANDS / 2 {
                half = [a, b];
            }
        }
        assert_eq!(previous, [UNIT, UNIT]);
        let [a, b] = half;
        let law = transport(0.25, d / 2.);
        println!(
            "{name} {d:.6} in {m}: law {law:.6}, shells [0.{a:018}, 0.{b:018}], depth {depth}, widths {:.2e} {:.2e}",
            width as f64 / UNIT as f64,
            widest as f64 / UNIT as f64,
        );
        // The gap between the two prescriptions survives every choice
        // of radius within each of the remaining intervals.
        let bulk = law * UNIT as f64;
        if m == 2 {
            assert!(bulk > b as f64);
        } else {
            assert!(bulk < a as f64);
        }
    }
}

#[test]
fn fractional_shadows_of_the_quarter_shells() {
    let intervals = addresses([UNIT / 4; 2], 2);
    let mut order = [[0; 2]; 4];
    let mut middle = [[0; 2]; 4];
    for (i, &[a, b]) in intervals.iter().enumerate() {
        let share = (i as f64 + 0.5) / 4.;
        let (_, radius) = morph::experimental::bend::cantor([0., 0.5, share]).unwrap();
        // Half the returned radius lies on the grid of 128ths. Check
        // before casting so a misplaced radius cannot round into its slot.
        let ticks = radius * 64.;
        assert_eq!(ticks, ((a + 3 * b) / (UNIT / 32)) as f64);
        order[i] = [ticks as u128 * (UNIT / 128); 2];
        middle[i] = [(a + b) / 2; 2];
    }

    for j in 0..=BANDS {
        let [low, high] = inside(3, j, &intervals);
        let dealt = inside(3, j, &order);
        let center = inside(3, j, &middle);
        assert!(low <= dealt[0] && dealt[0] <= center[0]);
        assert!(dealt[1] <= center[1] && center[1] <= high);
        if j == BANDS / 2 {
            // (3/4)^(5/4) > 697/1000, so the continued inside share is below .303.
            const { assert!(3_u64.pow(5) * 1000_u64.pow(4) > 4_u64.pow(5) * 697_u64.pow(4)) };
            assert!(low > 34 * UNIT / 100 && dealt[1] < center[0]);
            println!(
                "2.5 at half radius: shells [{low}, {high}], order {dealt:?}, midpoint {center:?} in units of 1e-18"
            );
        }
    }
}

#[test]
fn fractional_shadows_with_the_same_rim_exponent() {
    // After one outer choice, the next gap contains the opening at
    // 90/96 and ends at 87/96 on its inner side. Bound the mass outside.
    let radii = addresses([UNIT / 4; 2], 3);
    let narrow_min = UNIT - inside(3, 90, &radii)[1];
    let wide_max = UNIT - inside(3, 87, &radii)[0];
    assert!(wide_max.pow(2) < 2 * narrow_min.pow(2));

    // Uniform disk areas in units of 1/96².
    let narrow = BANDS.pow(2) - 90_u128.pow(2);
    let wide = BANDS.pow(2) - 87_u128.pow(2);
    assert!(wide.pow(2) > 2 * narrow.pow(2));
    println!("rim ratio: quarter shells <= {wide_max}/{narrow_min}, disk = {wide}/{narrow}");
}
