use super::{ErrorLimit, Growing, InferError, OrderLimit};
use crate::experimental::stream::Reader;

#[test]
fn nine_needs_eighteen_words_and_an_independent_receipt() {
    let mut fixed = Reader::new(8, 0).unwrap();
    let mut short = Growing::new(18).unwrap();
    let mut reader = Growing::new(19).unwrap();
    // No shorter whole fit on a training prefix, or on any 16-word phase.
    let cycle = [3, 7, 2, 11, 4, 1, 5, 8, 9];
    for (t, word) in cycle.into_iter().cycle().take(90).enumerate() {
        assert_eq!(fixed.forecast(), None);
        assert_eq!(short.forecast(), None);
        assert_eq!(reader.forecast(), (t >= 19).then_some(word));
        fixed.push(word);
        short.push(word);
        assert_eq!(reader.push(word), (t >= 19).then_some(0));
    }
    assert_eq!(short.limits().order_limit, OrderLimit::Capacity);
    assert_eq!(reader.limits().order_limit, OrderLimit::Held);
    assert_eq!(reader.law().unwrap(), [-1, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
}

#[test]
fn a_coincidental_short_fit_is_not_a_permanent_ceiling() {
    // The first seven primes support a shorter law. Its first public
    // prediction is 7, not 19. Recovery must use observations, not its tail.
    let cycle = [2, 3, 5, 7, 11, 13, 17, 19, 23];
    let mut reader = Growing::new(19).unwrap();
    for (t, word) in cycle.into_iter().cycle().take(90).enumerate() {
        if t == 7 {
            assert_eq!(reader.forecast(), Some(7));
            assert_eq!(reader.limits().error, 0);
        }
        if t >= 45 {
            assert_eq!(reader.limits().order, 9);
            assert_eq!(reader.forecast(), Some(word));
        }
        reader.push(word);
    }
}

#[test]
fn failed_check_grows_the_window_and_a_short_law_shrinks_it() {
    let mut reader = Growing::new(13).unwrap();
    for t in 1_i64..=30 {
        // Modulo 31, sixth differences are 6! != 0. No order <= 6 can
        // fit thirteen terms (difference the Hankel rows and columns).
        // The extra bit at powers of two makes the finite alphabet tape
        // non-periodic, hence no fixed monic law holds forever.
        reader.push((t % 31).pow(6) % 31 + 31 * i64::from(t.count_ones() == 1));
        let limits = reader.limits();
        assert!(reader.forecast().is_none());
        assert_eq!(limits.retained, (t as usize).min(13));
        assert_eq!(limits.order, (limits.retained - 1) / 2);
        assert_eq!(
            limits.order_limit,
            if t < 13 {
                OrderLimit::History
            } else {
                OrderLimit::Capacity
            }
        );
    }
    for (t, y) in [5, 3].into_iter().cycle().take(80).enumerate() {
        if t >= 13 {
            assert_eq!(reader.forecast(), Some(y));
            assert_eq!(reader.limits().order, 2);
            assert_eq!(reader.limits().retained, 7);
        }
        reader.push(y);
    }
    // A miss after calibration is not allowed to buy its own admission.
    assert_eq!(reader.push(101), Some(96));
    assert_eq!(reader.forecast(), None);
    assert_eq!(reader.limits().error, 0);
    assert_eq!(reader.limits().order_limit, OrderLimit::History);
}

#[test]
fn calibration_is_not_a_retroactive_hit() {
    let mut reader = Growing::new(48).unwrap();
    for word in [10, -7, 10, -7, 10] {
        assert_eq!(reader.push(word), None);
    }
    assert_eq!(reader.limits().error, 0);
    assert_eq!(reader.limits().scored, 0);
    for (t, dirt) in [3_i64, -1, -3, 2].into_iter().cycle().take(40).enumerate() {
        let clean = [-7, 10][t % 2];
        let prior = reader.limits();
        assert_eq!((prior.order, prior.retained), (2, (5 + t).min(7)));
        assert_eq!(prior.calibrating, t < 2);
        assert_eq!(reader.forecast(), Some(clean));
        let loss = reader.push(clean + dirt).unwrap();
        assert_eq!(loss, dirt.unsigned_abs());
        assert_eq!(loss > prior.error, t == 0);
        assert_eq!(reader.limits().error, 3);
        assert_eq!(reader.limits().scored, (t + 1).min(2));
    }
    assert!(reader.errors().eq([3, 2]));
    assert_eq!(reader.push(-7), Some(0));
    assert_eq!(reader.limits().error, 2);
    assert_eq!(reader.push(10), Some(0));
    assert_eq!(reader.limits().error, 0);
}

#[test]
fn the_caller_clips_only_the_future_allowance() {
    assert!(Growing::new(2).is_none());
    assert!(Growing::new(usize::MAX).is_none());
    assert!(Growing::with_bounds(4, 2, 1).is_none());
    let mut reader = Growing::with_bounds(5, 1, 2).unwrap();
    for word in [5, 3, 5, 3, 5] {
        reader.push(word);
    }
    assert_eq!(reader.limits().error_limit, ErrorLimit::Floor);
    assert_eq!(reader.limits().error, 1);
    assert_eq!(reader.push(6), Some(3));
    assert_eq!(reader.limits().error_limit, ErrorLimit::Ceiling);
    assert_eq!(reader.limits().error, 2);
    assert!(reader.errors().eq([3]));
    assert_eq!(reader.push(5), Some(0));
    assert_eq!(reader.push(6), Some(3));
    assert_eq!(reader.forecast(), None);
}

#[test]
fn a_zero_state_and_a_forecast_outside_the_word_range() {
    let mut r = Growing::new(3).unwrap();
    for word in [0; 6] {
        r.push(word);
    }
    assert_eq!(r.limits().order, 0);
    assert_eq!(r.forecast(), Some(0));
    let mut r = Growing::new(3).unwrap();
    for word in [1_i64 << 60, 1 << 61, 1 << 62] {
        r.push(word);
    }
    assert_eq!(r.limits().refusal, Some(InferError::Overflow));
    assert_eq!(r.forecast(), None);
}
