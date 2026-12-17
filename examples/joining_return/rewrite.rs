use super::signed::*;

fn impulses(pulses: &[(usize, i64)]) -> Tape {
    let mut tape = [0; 32];
    for &(tick, value) in pulses {
        tape[tick] = value;
    }
    tape
}

#[test]
fn rewrite_delay_plastic_mismatch_ends_but_the_golden_tail_begins_at_five() {
    for (left, right, sign) in [(LONG, SHORT, 1), (SHORT, LONG, -1)] {
        let input = launch(&[(0, 1)], left, right);
        assert_eq!(
            input,
            impulses(&[(1, sign), (2, -sign), (3, -sign), (5, sign)])
        );
        assert_eq!(receive(&input, SHORT), impulses(&[(1, sign), (2, -sign)]));

        let golden = receive(&input, [1, 2]);
        assert_eq!(
            golden[..12],
            [0, 1, 0, 0, 0, 1, 1, 2, 3, 5, 8, 13].map(|v| sign * v)
        );
        let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
        let normalized = golden[31] as f64 / phi.powi(31);
        assert!((normalized - sign as f64 * phi.powi(-4) / 5.0_f64.sqrt()).abs() < 1e-10);
    }
    for split in [SHORT, LONG] {
        let input = launch(&[(0, 1)], split, split);
        assert_eq!(input, [0; 32]);
        assert_eq!(receive(&input, SHORT), [0; 32]);
        assert_eq!(receive(&input, [1, 2]), [0; 32]);
    }
}

#[test]
fn rewrite_delay_fixed_paths_shift_the_precursor_and_tail_together() {
    let source = receive(&launch(&[(0, 1)], LONG, SHORT), [1, 2]);
    let paths: [Tape; 3] = [2, 2, 5].map(|delay| std::array::from_fn(|t| at(&source, t, delay)));
    assert_eq!(paths[0], paths[1]);
    for (path, delay) in paths.iter().zip([2, 2, 5]) {
        assert_eq!(path.iter().position(|&v| v != 0), Some(1 + delay));
        assert_eq!(path[2 + delay..5 + delay], [0; 3]);
        assert_eq!(path[5 + delay..9 + delay], [1, 1, 2, 3]);
    }
}

#[test]
fn rewrite_delay_three_signed_launches_cancel_but_two_cannot() {
    for sign in [-1, 1] {
        let input = launch(&[(0, sign), (1, -sign), (2, -sign)], LONG, SHORT);
        assert_eq!(receive(&input, [1, 2]), launch(&[(0, sign)], LONG, SHORT));
        for gap in 1..=8 {
            for other in [-1, 1] {
                let input = launch(&[(0, sign), (gap, other)], LONG, SHORT);
                let golden = receive(&input, [1, 2]);
                // After the second precursor, the earlier Fibonacci tail dominates.
                assert!(golden[gap + 6..].iter().all(|&v| v.signum() == sign));
            }
        }
    }
}

#[test]
fn rewrite_delay_prices_both_pulse_count_and_last_output() {
    // Delay, costs (consecutive, unrestricted). The last launch here
    // is at 24, leaving room for all inputs and both recurrence states.
    for (d, costs) in [
        (1, [2, 2]),
        (2, [3, 3]),
        (3, [5, 5]),
        (4, [8, 8]),
        (5, [13, 12]),
        (12, [377, 323]),
    ] {
        for (schedule, cost) in corrections(d).into_iter().zip(costs) {
            let [(first, a), (last, b)] = schedule;
            assert_eq!(first, d);
            assert_eq!(a.abs() + b.abs(), cost);
            for sign in [-1, 1] {
                let events = [(0, sign), (first, sign * a), (last, sign * b)];
                let input = launch(&events, LONG, SHORT);
                for (lags, end) in [(SHORT, last + 2), ([1, 2], last + 3)] {
                    let raw = receive(&launch(&events[..1], LONG, SHORT), lags);
                    let repaired = receive(&input, lags);
                    assert_eq!(repaired[..=d], raw[..=d]);
                    assert_eq!(repaired.iter().rposition(|&x| x != 0), Some(end));
                    assert_eq!(repaired[end], -sign * b);
                }
            }
        }
    }
    // At delay two the Lucas schedule also cancels, but costs four.
    let input = launch(&[(0, 1), (2, -3), (4, 1)], LONG, SHORT);
    let golden = receive(&input, [1, 2]);
    assert_eq!(golden.iter().rposition(|&x| x != 0), Some(7));
}

#[test]
fn rewrite_delay_four_has_a_third_cheapest_finish_between_the_two_extremes() {
    let [early, late] = corrections(4);
    let middle = [(4, -6), (5, -1), (7, -1)];
    for (correction, end) in [(&early[..], 8), (&middle[..], 10), (&late[..], 11)] {
        assert_eq!(correction.iter().map(|&(_, n)| n.abs()).sum::<i64>(), 8);
        let mut input = launch(&[(0, 1)], LONG, SHORT);
        for (word, change) in input.iter_mut().zip(launch(correction, LONG, SHORT)) {
            *word += change;
        }
        for (lags, last) in [(SHORT, end - 1), ([1, 2], end)] {
            let words = receive(&input, lags);
            assert_eq!(words.iter().rposition(|&x| x != 0), Some(last));
        }
    }
}
