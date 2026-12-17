// Denjoy's continued-fraction formula, in units of 2^-64. All inputs in these
// finite checks have digit sum at most 65; no digit or tail may be rounded.
const UNIT: i128 = 1 << 64;

fn image(p: i128, q: i128) -> i128 {
    let mut value = (p / q) * UNIT;
    let (mut a, mut b) = (q, p % q);
    let mut weight = 2 * UNIT;
    while b != 0 {
        let digit = a / b;
        assert!(digit <= i128::from(weight.trailing_zeros()));
        weight /= 1 << digit;
        value += weight;
        weight = -weight;
        (a, b) = (b, a % b);
    }
    value
}

fn fractions() -> Vec<(i128, i128)> {
    let mut xs: Vec<_> = (1..=60)
        .flat_map(|q| (0..=q).map(move |p| (p, q)))
        .collect();
    xs.sort_unstable_by(|&(p, q), &(r, s)| (p * s).cmp(&(r * q)).then(q.cmp(&s)));
    xs.dedup_by(|a, b| a.0 * b.1 == b.0 * a.1);
    xs
}

#[test]
fn rational_images_preserve_order_and_count_finite_birthdays() {
    let mut last = -1;
    for (p, q) in fractions() {
        let y = image(p, q);
        assert!(last < y);
        last = y;
        assert_eq!(2 * image(p, p + q), y);
        assert_eq!(image(q - p, q), UNIT - y);
        assert_eq!(image(q + p, q), UNIT + y);
        // The endpoints are [] and [+]. For a proper dyadic the reduced
        // denominator exponent plus one is its finite sign length in (0,1).
        let day = if y == 0 { 0 } else { 65 - y.trailing_zeros() };
        let (mut a, mut b) = (q, p);
        let mut sum = 0;
        while b != 0 {
            sum += a / b;
            (a, b) = (b, a % b);
        }
        assert_eq!(i128::from(day), sum, "{p}/{q}");
    }
}

#[test]
fn positive_tree_paths_match_through_depth_twelve() {
    // Use 1/0 only as the unbounded right endpoint. There the simplest
    // successor of an integer is the next integer, not a midpoint.
    fn visit((p, q, lo): (i128, i128, i128), (r, s, hi): (i128, i128, i128), depth: u8) {
        let y = if s == 0 { lo + UNIT } else { (lo + hi) / 2 };
        let mid = (p + r, q + s, y);
        assert_eq!(image(mid.0, mid.1), y);
        if depth < 12 {
            visit((p, q, lo), mid, depth + 1);
            visit(mid, (r, s, hi), depth + 1);
        }
    }
    visit((0, 1, 0), (1, 0, 0), 0);
}

#[test]
fn open_intervals_exchange_minimum_denominator_for_minimum_birthday() {
    let xs = fractions();
    let mut seed = 17_u64;
    let mut pick = |n| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    for _ in 0..3000 {
        let i = pick(xs.len());
        let j = (i + 1 + pick(xs.len() - 1)) % xs.len();
        let ((a, b), (c, d)) = (xs[i.min(j)], xs[i.max(j)]);
        // The mediant is interior, so the denominator scan has a finite bound.
        let (p, q) = (1..=b + d)
            .find_map(|q| {
                let p = a * q / b + 1;
                (p * d < c * q).then_some((p, q))
            })
            .unwrap();
        let (lo, hi) = (image(a, b), image(c, d));
        let simplest = (1..=64)
            .find_map(|day| {
                let grid = UNIT >> day;
                let candidate = (lo / grid + 1) * grid;
                (candidate < hi).then_some(candidate)
            })
            .unwrap();
        assert_eq!(image(p, q), simplest, "({a}/{b},{c}/{d})");
    }
}

#[test]
fn metallic_convergents_approach_a_primitive_binary_rhythm() {
    for m in 1..=6 {
        let den = (1 << m) + 1;
        let (mut p, mut q) = (m, 1);
        for k in 0..=10 {
            let error = ((image(p, q) - m * UNIT) * den - 2 * UNIT).abs();
            assert!(error * (1 << (m * k)) < 4 * UNIT * den);
            (p, q) = (m * p + q, p);
        }
        let mut remainder = 2;
        for i in 0..2 * m {
            remainder *= 2;
            assert_eq!(remainder / den == 1, (m - 1..2 * m - 1).contains(&i));
            remainder %= den;
            assert_eq!(remainder == 2, i + 1 == 2 * m);
        }
    }
}
