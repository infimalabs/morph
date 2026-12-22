use morph::line::{Band, Support, excluding_triple, through_bands};
use morph::search::joint_cut;

const HORIZON: usize = 21;

fn band(x: i32, low: i32, high: i32) -> Band {
    Band::new(x, low, high).unwrap()
}

fn cut_band(n: u64, cuts: core::ops::RangeInclusive<u64>, padding: i32) -> Band {
    let twice = |k| i32::try_from(k).unwrap().checked_mul(2).unwrap();
    let (lo, hi) = (twice(*cuts.start()), twice(*cuts.end()));
    band(
        i32::try_from(n).unwrap(),
        lo.checked_sub(padding).unwrap(),
        hi.checked_add(padding).unwrap(),
    )
}
// Direct alternative: stream the two active bounds on 2q, keeping their rows.
// This assumes the exact origin and positive sizes, not arbitrary line data.
fn share_bounds(rows: impl IntoIterator<Item = Band>) -> (Band, Band) {
    let mut lower = band(1, 0, 0);
    let mut upper = band(1, 2, 2);
    for row in rows {
        let (lo, hi) = row.bounds();
        if fraction_lt(lower.bounds().0, lower.x, lo, row.x) {
            lower = row;
        }
        if fraction_lt(hi, row.x, upper.bounds().1, upper.x) {
            upper = row;
        }
    }
    (lower, upper)
}

fn fraction_lt(a: i32, b: i32, c: i32, d: i32) -> bool {
    i64::from(a) * i64::from(d) < i64::from(c) * i64::from(b)
}

fn fits(rows: &[Band], numerator: i32, denominator: i32) -> bool {
    rows.iter().all(|row| {
        let (lo, hi) = row.bounds();
        (lo * denominator..=hi * denominator).contains(&(2 * numerator * row.x))
    })
}

// Independent check on just the returned rows: interpolating between the
// two outer intervals must be able to meet the middle one.
fn excludes_three([a, b, c]: [Band; 3]) -> bool {
    assert!(a.x < b.x && b.x < c.x);
    let (al, ah) = a.bounds();
    let (bl, bh) = b.bounds();
    let (cl, ch) = c.bounds();
    let (left, right) = (c.x - b.x, b.x - a.x);
    al * left + cl * right > bh * (left + right) || ah * left + ch * right < bl * (left + right)
}

#[test]
fn a_common_cut_table_outlives_its_share() {
    let mut before = [band(0, 0, 0); HORIZON];
    let mut after = before;
    for n in 2..=HORIZON {
        let size = n as u64;
        let base = joint_cut(size, 50, 100).unwrap().left;
        let changed = joint_cut(size, 51, 100).unwrap().left;
        assert!(base.contains(changed.start()) && base.contains(changed.end()));
        before[n - 1] = cut_band(size, base, 1);
        after[n - 1] = cut_band(size, changed, 1);
    }

    for (rows, num, den) in [(&before[..], 13, 21), (&after[..HORIZON - 1], 19, 32)] {
        assert!(fits(rows, num, den));
        assert!(matches!(through_bands(rows), Support::Through(..)));
        let (lo, hi) = share_bounds(rows[1..].iter().copied());
        assert!(!fraction_lt(hi.bounds().1, hi.x, lo.bounds().0, lo.x));
    }
    assert_eq!(through_bands(&after), Support::Excluded);
    let mut triple = excluding_triple(&after).unwrap().map(|i| after[i]);
    triple.sort_unstable_by_key(|row| row.x);
    assert!(excludes_three(triple));

    let (lo, hi) = share_bounds(after[1..].iter().copied());
    assert!(fraction_lt(hi.bounds().1, hi.x, lo.bounds().0, lo.x));
    let (at_16, at_21) = (after[15], after[20]);
    assert_eq!(at_16, band(16, 17, 19));
    assert_eq!(at_21, band(21, 25, 27));
    assert!(fraction_lt(19, 32, 25, 42));
    // Without the origin this pair allows a nonzero intercept.
    assert!(matches!(
        through_bands(&[at_16, at_21]),
        Support::Through(..)
    ));

    let raw = |n| cut_band(n, joint_cut(n, 1, 1).unwrap().left, 0);
    let unpadded = [after[0], raw(2), raw(3)];
    assert!(fits(&unpadded, 1, 2));
    assert!(matches!(through_bands(&unpadded), Support::Through(..)));
    assert!(!joint_cut(3, 1, 1).unwrap().left.any(|k| 2 * k == 3));
}
