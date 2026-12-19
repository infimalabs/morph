use morph::credit::{Credit, Share};

const D: u128 = 1 << 64;
// Attempts per clock tick: silence, individual attempts and a burst.
const TAPE: [u64; 10] = [0, 2, 0, 1, 3, 0, 1, 4, 0, 2];

fn step_source(remaining: &mut u64, period: u64) -> bool {
    *remaining -= 1;
    if *remaining != 0 {
        return false;
    }
    *remaining = period;
    true
}

// Exact numerator in units of 1/period. Each input is less than a whole,
// except one tick at period 1. Both a tick and a pool can cross at most once.
fn feed(residue: &mut u64, input: u64, period: u64) -> bool {
    *residue += input;
    if *residue < period {
        return false;
    }
    *residue -= period;
    true
}

fn check_timed_restart(period: u64, opening: u64, cut: usize) {
    let step = D / u128::from(period);
    let mut credit = period.is_power_of_two().then(|| {
        (
            Share::of(1, period - 1).unwrap(),
            Credit::from_bits((u128::from(opening) * step) as u64),
        )
    });
    let mut remaining = period - opening;
    let mut residue = opening;
    let mut attempts = opening;
    for (tick, count) in TAPE.into_iter().chain([1]).enumerate() {
        if tick == cut {
            let saved_phase = period - remaining;
            remaining = period - saved_phase;
            if let Some((_, state)) = &mut credit {
                *state = Credit::from_bits(state.bits());
            }
            // Compare the next attempt now, including checkpoints at a gap.
            let (mut source, mut detector) = (remaining, residue);
            let next = (attempts + 1) / period - attempts / period;
            assert_eq!(u64::from(step_source(&mut source, period)), next);
            assert_eq!(u64::from(feed(&mut detector, 1, period)), next);
            if let Some((share, state)) = credit {
                assert_eq!(state.grant(1, share).0, next);
            }
        }

        let before = attempts / period;
        let opening_credit = credit;
        for _ in 0..count {
            let expected = (attempts + 1) / period - attempts / period;
            let source = step_source(&mut remaining, period);
            assert_eq!(feed(&mut residue, 1, period), source);
            if let Some((share, state)) = &mut credit {
                let (paid, carry) = state.grant(1, *share);
                assert_eq!(paid, u64::from(source));
                *state = carry;
            }
            attempts += 1;
            assert_eq!(u64::from(source), expected);
        }
        assert_eq!(period - remaining, attempts % period);
        assert_eq!(residue, attempts % period);
        if let (Some((share, opened)), Some((_, state))) = (opening_credit, credit) {
            assert_eq!(u128::from(state.bits()), u128::from(residue) * step);
            assert_eq!(
                opened.grant(count, share),
                (attempts / period - before, state)
            );
        }
    }
}

fn check_switch(period: u64, total: u64, switch: u64) {
    let mut remaining = period;
    let mut whole = [0; 2];
    let mut clicks = [0; 2];
    let mut residues = [0; 2];
    for attempt in 1..=total {
        let side = usize::from(attempt > switch);
        let source = step_source(&mut remaining, period);
        let detector = feed(&mut residues[side], 1, period);
        whole[side] += u64::from(source);
        clicks[side] += u64::from(detector);
        assert_eq!(source, attempt.is_multiple_of(period));
        let local_attempt = if side == 0 { attempt } else { attempt - switch };
        assert_eq!(detector, local_attempt.is_multiple_of(period));
        if switch.is_multiple_of(period) {
            assert_eq!(source, detector);
        }
    }

    let lengths = [switch, total - switch];
    assert_eq!(whole, [switch / period, total / period - switch / period]);
    assert_eq!(period - remaining, total % period);
    assert_eq!(clicks, lengths.map(|n| n / period));
    assert_eq!(residues, lengths.map(|n| n % period));
    for (i, n) in lengths.into_iter().enumerate() {
        assert_eq!(clicks[i] * period + residues[i], n);
    }

    let [mut pooled, last] = residues;
    let extra = u64::from(feed(&mut pooled, last, period));
    let remainder_sum = switch % period + (total - switch) % period;
    assert_eq!(extra, remainder_sum / period);
    assert_eq!(clicks.iter().sum::<u64>() + extra, total / period);
    assert_eq!(pooled, total % period);
}

#[test]
fn detector_routing_distinguishes_a_carried_phase_from_transferred_fractions() {
    for period in [1, 2, 3, 4, 7, 8] {
        for opening in 0..period {
            for cut in 0..=TAPE.len() {
                check_timed_restart(period, opening, cut);
            }
        }
        for total in [0, period, 2 * period, 3 * period + 1] {
            for switch in 0..=total {
                check_switch(period, total, switch);
            }
        }
    }

    let thirds = Share::of(1, 2).unwrap();
    let (paid, saved) = Credit::from_bits(0).grant(3, thirds);
    assert_eq!((paid, saved.bits()), (0, u64::MAX));
    assert_eq!(Credit::from_bits(saved.bits()).grant(1, thirds).0, 1);
}
