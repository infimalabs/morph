//! A checkout-only alternative to the generic checked recurrence evaluator.
use super::next_word;

type Evaluate = fn(&[i64], &[i64]) -> Option<i64>;

static BY_ORDER: [Evaluate; 25] = [
    checked::<0>,
    checked::<1>,
    checked::<2>,
    checked::<3>,
    checked::<4>,
    checked::<5>,
    checked::<6>,
    checked::<7>,
    checked::<8>,
    checked::<9>,
    checked::<10>,
    checked::<11>,
    checked::<12>,
    checked::<13>,
    checked::<14>,
    checked::<15>,
    checked::<16>,
    checked::<17>,
    checked::<18>,
    checked::<19>,
    checked::<20>,
    checked::<21>,
    checked::<22>,
    checked::<23>,
    checked::<24>,
];

pub(super) fn table_bytes() -> usize {
    std::mem::size_of_val(&BY_ORDER)
}

pub(super) fn evaluate(law: &[i64], window: &[i64]) -> Option<i64> {
    let order = law.len().checked_sub(1)?;
    match BY_ORDER.get(order) {
        Some(eval) => eval(law, window),
        None => next_word(law, window),
    }
}

fn checked<const N: usize>(law: &[i64], window: &[i64]) -> Option<i64> {
    let (&lead, lower) = law.split_last()?;
    if !matches!(lead, 1 | -1) {
        return None;
    }
    let lower: &[i64; N] = lower.try_into().ok()?;
    let tail = window.last_chunk::<N>()?;
    // Do not reassociate: an overflowing partial sum refuses even if later
    // terms would have canceled it.
    let partial = lower.iter().zip(tail).try_fold(0i128, |sum, (&c, &w)| {
        sum.checked_add(i128::from(c) * i128::from(w))
    })?;
    i64::try_from(partial.checked_mul(-i128::from(lead))?).ok()
}

pub(super) fn check_boundaries() {
    let check = |law: &[i64], window: &[i64], expected| {
        assert_eq!(next_word(law, window), expected);
        assert_eq!(evaluate(law, window), expected);
    };
    check(&[], &[1], None);
    check(&[2], &[], None);
    check(&[1], &[], Some(0));
    check(&[-1], &[7], Some(0));
    check(&[-2, 1], &[1 << 62], None); // forecast outside i64
    check(&[1, 1], &[i64::MIN], None); // negation outside i64
    let lo = i64::MIN;
    // The first two products exceed i128, although all five sum to zero.
    check(
        &[lo, lo, lo, lo, lo, 1],
        &[lo, lo, i64::MAX, i64::MAX, 2],
        None,
    );
    // The products sum to i128::MIN exactly; applying the leading sign fails.
    check(&[lo, lo, lo, 1], &[i64::MAX, i64::MAX, 2], None);
    for order in 1..=BY_ORDER.len() {
        let mut law = [0; BY_ORDER.len() + 1];
        law[0] = -1;
        law[order] = 1;
        let mut words = [0; 3 * BY_ORDER.len()];
        words[0] = 7;
        words[order] = 7;
        words[2 * order] = 7;
        let view = &law[..=order];
        check(view, &words[..order - 1], None);
        for target in order..3 * order {
            check(view, &words[..target], Some(words[target]));
        }
        law[0] = 1;
        law[order] = -1;
        check(&law[..=order], &words[..order], Some(7));
    }
}

#[cfg(test)]
#[test]
fn all_specialized_orders_and_generic_fallback_match_checked_forecasts() {
    check_boundaries();
}
