use super::{Lengths, Reading};

fn direct(lengths: &[u64], z: u128) -> u128 {
    lengths.iter().map(|&x| u128::from(x).min(z)).sum()
}

fn check(input: &[u64], sorted: Lengths<'_>, z: u64) {
    let read = sorted.read(z);
    assert_eq!(read, Reading::scan(input, z));
    for i in 0..=input.len() {
        let left = Reading::scan(&input[..i], z);
        let right = Reading::scan(&input[i..], z);
        assert_eq!(left.checked_merge(right), Some(read));
    }
    let sum = |inclusive| {
        input
            .iter()
            .filter(|&&x| x < z || inclusive && x == z)
            .map(|&x| u128::from(x))
            .sum::<u128>()
    };
    assert_eq!(read.sum_below(), sum(false));
    assert_eq!(read.sum_at_most(), sum(true));
    // Integral lengths: adjacent differences are the one-sided slopes.
    let t = u128::from(z);
    let total = direct(input, t);
    assert_eq!(read.total(), total);
    let right = direct(input, t + 1) - total;
    assert_eq!(read.right_slope() as u128, right);
    assert_eq!(read.at_most() as u128 + right, input.len() as u128);
    if z == 0 {
        assert_eq!(read.left_slope(), None);
        assert_eq!(read.below(), 0);
    } else {
        let left = total - direct(input, t - 1);
        assert_eq!(read.left_slope().unwrap() as u128, left);
        assert_eq!(read.below() as u128 + left, input.len() as u128);
    }
}

#[test]
fn both_sides_survive_chunking_and_changes_of_threshold() {
    check(&[], Lengths::prepare(&[], &mut []).unwrap(), 0);
    for word in 0..4_u32.pow(5) {
        let input: [u64; 5] = core::array::from_fn(|i| u64::from((word >> (2 * i)) & 3));
        let mut ordered = input;
        ordered.sort_unstable();
        let mut sums = [u128::MAX; 5];
        let view = Lengths::prepare(&ordered, &mut sums).unwrap();
        for z in 0..=4 {
            check(&input, view, z);
        }
    }
    let wide = [u64::MAX - 1, u64::MAX - 1, u64::MAX];
    let mut sums = [0; 3];
    let view = Lengths::prepare(&wide, &mut sums).unwrap();
    for z in [0, u64::MAX - 1, u64::MAX] {
        check(&wide, view, z);
    }
}

#[test]
fn invalid_preparation_or_merge_cannot_issue_a_reading() {
    assert!(Lengths::prepare(&[3, 1], &mut [0; 2]).is_none());
    assert!(Lengths::prepare(&[1, 3], &mut [0]).is_none());
    assert!(Lengths::prepare(&[1, 3], &mut [0; 3]).is_none());
    let mut batch = Reading::scan(&[u64::MAX - 1], u64::MAX);
    assert_eq!(batch.checked_merge(Reading::scan(&[1], 0)), None);
    // Disjoint batches of equal lengths, doubling up to the top count bit.
    for _ in 1..usize::BITS {
        batch = batch.checked_merge(batch).unwrap();
    }
    assert_eq!(batch.checked_merge(batch), None);
}
