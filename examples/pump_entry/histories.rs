//! Signed real preimages of the positive supersilver rest. No root fitting.
use std::array;

// Integer endpoints denote multiples of 1/S. D and its enclosure use i128.
const S: i128 = 30_000_000;
const CRITICAL: i128 = 2 * S / 3;
const POLE: i128 = 4 * S / 3;

fn tick_bounds(x: i128) -> (i128, i128) {
    // S * D(x/S), held as a rational until the two outward divisions.
    assert!(x.abs() < 6 * S);
    let n = 2 * x.pow(3) - 2 * x.pow(2) * S + S.pow(3);
    let d = 3 * x.pow(2) - 4 * x * S;
    let (n, d) = if d < 0 { (-n, -d) } else { (n, d) };
    (n.div_euclid(d), -(-n).div_euclid(d))
}

const ATOMS: usize = 17;

fn partition() -> ([(usize, usize); ATOMS], usize) {
    // Cuts 0..=14 follow the critical orbit; the remaining cuts are fixed.
    const LEFT: usize = 15; // minus infinity
    const ZERO: usize = 16;
    const RIGHT: usize = 17; // pole at 4/3
    let mut cuts = [(0, 0, 0); ATOMS + 1];
    let (mut lo, mut hi) = (CRITICAL, CRITICAL);
    for (i, cut) in cuts[..LEFT].iter_mut().enumerate() {
        assert!(hi < POLE && (hi < 0 || lo > 0));
        assert!(hi <= CRITICAL || lo >= CRITICAL); // monotone throughout
        *cut = (lo, hi, i);
        let (a, b) = tick_bounds(lo);
        let (c, d) = tick_bounds(hi);
        (lo, hi) = (a.min(c), b.max(d));
    }
    assert!(lo > POLE); // the next critical image escapes
    cuts[LEFT] = (i128::MIN, i128::MIN, LEFT);
    cuts[ZERO] = (0, 0, ZERO);
    cuts[RIGHT] = (POLE, POLE, RIGHT);
    cuts.sort_unstable();
    assert!(cuts.windows(2).all(|pair| pair[0].1 < pair[1].0));
    let mut rank = [0; ATOMS + 1];
    for (i, &(_, _, id)) in cuts.iter().enumerate() {
        rank[id] = i;
    }

    // Rank of a one-sided image, clipped to the interval being counted.
    let image = |id, from_right| match id {
        LEFT | RIGHT => 0,
        ZERO if from_right => 0,
        ZERO | 14 => ATOMS,
        i => rank[i + 1],
    };
    let ranges = array::from_fn(|i| {
        let a = image(cuts[i].2, true);
        let b = image(cuts[i + 1].2, false);
        (a.min(b), a.max(b))
    });
    // 2.20 < r < 2.22, so -.11 < (2-r)/2 < 0.
    let target = rank[14];
    assert!(cuts[target].1 < -11 * S / 100 && target + 1 == rank[ZERO]);
    (ranges, target)
}

fn count(depth: usize) -> Option<u128> {
    let (ranges, target) = partition();
    let mut paths = [1_u128; ATOMS];
    let mut total = 1_u128; // the rest itself
    for step in 0..depth {
        total = total.checked_add(paths[target])?;
        if step + 1 < depth {
            let mut next = [0_u128; ATOMS];
            for ((lo, hi), n) in ranges.into_iter().zip(paths) {
                for value in &mut next[lo..hi] {
                    *value = value.checked_add(n)?;
                }
            }
            paths = next;
        }
    }
    Some(total)
}

pub(super) fn print() {
    let depth = std::env::args().nth(2).map_or(31, |arg| {
        arg.parse().expect("expected a nonnegative integer depth")
    });
    match count(depth) {
        Some(n) => println!(
            "{depth} supersilver ticks: {n} signed starts, {} identifying bits",
            u128::BITS - (n - 1).leading_zeros()
        ),
        None => println!("{depth} ticks: integer path count exceeds u128"),
    }
}
