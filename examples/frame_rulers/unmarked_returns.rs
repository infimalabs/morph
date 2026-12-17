use super::{Long, Short, advance};
use std::collections::HashMap;

// Seven launch ticks and the complete five-tick runout. Route each child
// from the native split, independently of the inverse's delay equations.
type Train = [i32; 7];
type Tape = [i32; 12];

fn record(short: Train, long: Train) -> (Tape, Tape) {
    let mut merged = Tape::default();
    let mut fast = Tape::default();
    for (branch, train) in [(Short, short), (Long, long)] {
        let [first, second] = branch.pulses();
        for (t, n) in train.into_iter().enumerate() {
            fast[t + first.0] += n;
            merged[t + first.0] += n;
            merged[t + second.0] += n;
        }
    }
    (merged, fast)
}

// No launch marks or launch horizon. Both finite polynomials are zero
// outside the supplied tape, including before the calibrated origin.
fn recover<const N: usize>(merged: &[i32; N], fast: &[i32; N]) -> Option<([i32; N], [i32; N])> {
    recover_padded(merged, fast, 0)
}

fn recover_padded<const N: usize>(
    merged: &[i32],
    fast: &[i32],
    prefix: usize,
) -> Option<([i32; N], [i32; N])> {
    let lag = |xs: &[i32], t: usize, d| {
        let sample = t.checked_sub(d).and_then(|i| i.checked_sub(prefix));
        sample
            .and_then(|i| xs.get(i))
            .map(|&x| i64::from(x))
            .unwrap_or(0)
    };
    let launch = |xs: &[i32; N], t: usize, d| {
        t.checked_sub(d)
            .and_then(|i| xs.get(i))
            .map(|&x| i64::from(x))
            .unwrap_or(0)
    };
    let mut a = [0; N];
    for t in 0..N + 6 {
        // z³ A = U − V − z⁴ V + z⁶ A. Check the low coefficients
        // and the zero tail too: a formal power series need not close.
        let x = lag(merged, t, 0) - lag(fast, t, 0) - lag(fast, t, 4) + launch(&a, t, 6);
        if (3..N + 3).contains(&t) && x >= 0 {
            a[t - 3] = i32::try_from(x).ok()?;
        } else if x != 0 {
            return None;
        }
    }
    let mut b = [0; N];
    for t in 0..N + 2 {
        let x = lag(fast, t, 0) - launch(&a, t, 2);
        if (1..N + 1).contains(&t) && x >= 0 {
            b[t - 1] = i32::try_from(x).ok()?;
        } else if x != 0 {
            return None;
        }
    }
    Some((a, b))
}

#[derive(Debug, PartialEq, Eq)]
struct Aligned<const N: usize> {
    fast_minus_merged: i128,
    short: [i32; N],
    long: [i32; N],
}

// The arrays begin two ticks before the merged tap's first occupied tick.
// Both first ticks must have been retained; polynomial closure cannot prove that.
fn recover_epochs<const N: usize>(
    merged: (i64, &[i32; N]),
    fast: (i64, &[i32; N]),
) -> Result<Option<Aligned<N>>, ()> {
    let first = |tape: &[i32; N]| tape.iter().position(|&x| x != 0);
    let (u, v) = match (first(merged.1), first(fast.1)) {
        (Some(u), Some(v)) => (u, v),
        (None, None) => return Ok(None),
        _ => return Err(()),
    };
    let fast_minus_merged = i128::from(fast.0) + v as i128 - i128::from(merged.0) - u as i128;
    // The earliest launch may precede its first arrival by two ticks.
    let (short, long) = recover_padded(&merged.1[u..], &fast.1[v..], 2).ok_or(())?;
    Ok(Some(Aligned {
        fast_minus_merged,
        short,
        long,
    }))
}

fn assert_recovers(a: Train, b: Train) {
    let (u, v) = record(a, b);
    let (recovered_a, recovered_b) = recover(&u, &v).unwrap();
    for (actual, original) in [(recovered_a, a), (recovered_b, b)] {
        assert_eq!(actual[..7], original);
        assert_eq!(actual[7..], [0; 5]);
    }
}

#[test]
fn either_port_alone_can_tie() {
    let a = [1, 0, 0, 0, 1, 0, 0];
    let b = [0, 1, 1, 0, 0, 0, 0];
    let (u, v) = record(a, [0; 7]);
    let (other_u, other_v) = record([0; 7], b);
    assert_eq!(u, [0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0]);
    assert_eq!(u, other_u);
    assert_eq!(v, [0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
    assert_eq!(other_v, [0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
    let receiver = |input: Tape| {
        let mut state = [0; 3];
        input.map(|n| advance(&mut state, i64::from(n)))
    };
    assert_eq!(receiver(u), receiver(other_u));
    assert_recovers(a, [0; 7]);
    assert_recovers([0; 7], b);

    let (u, v) = record([1, 0, 0, 0, 0, 0, 0], [0; 7]);
    let (other_u, other_v) = record([0; 7], [0, 1, 0, 0, 0, 0, 0]);
    assert_eq!(v, other_v);
    assert_ne!(u, other_u);
}

#[test]
fn overlapping_launches_translate_with_both_tapes() {
    let a = [2, 1, 0, 1, 0, 0, 0];
    let b = [1, 0, 1, 0, 0, 0, 0];
    let (u, v) = record(a, b);
    let shift = |mut x: Train| {
        x.rotate_right(2);
        x
    };
    let (late_u, late_v) = record(shift(a), shift(b));
    for (late, early) in [(late_u, u), (late_v, v)] {
        assert_eq!(late[..2], [0, 0]);
        assert_eq!(late[2..], early[..10]);
    }
    assert_recovers(a, b);
    assert_recovers(shift(a), shift(b));
}

#[test]
fn rejects_nonclosing_or_negative_solutions() {
    // U=z³,V=0 would require A=1+z³+z⁶+... .
    assert_eq!(recover(&[0, 0, 0, 1], &[0; 4]), None);
    // These nonnegative tapes have a finite solution, but A=-1.
    assert_eq!(
        recover(&[0, 0, 0, 0, 0, 0, 1, 1], &[0, 0, 0, 1, 0, 0, 0, 0]),
        None
    );
    // A=1+z⁴, B=-z is not a launch history either.
    assert_eq!(
        recover(&[0, 0, 0, 1, 0, 0, 0, 1], &[0, 0, 0, 0, 0, 0, 1, 0]),
        None
    );
}

#[test]
fn relative_epoch_separates_the_merged_collision_and_overlapping_launches() {
    let shorts = [1, 0, 0, 0, 1, 0, 0];
    let longs = [0, 1, 1, 0, 0, 0, 0];
    let overlapping = [2, 1, 0, 1, 0, 0, 0];
    for (a, b) in [
        (shorts, [0; 7]),
        ([0; 7], longs),
        ([0; 7], [1, 0, 0, 0, 0, 0, 0]),
        (overlapping, [1, 0, 1, 0, 0, 0, 0]),
    ] {
        let (u, v) = record(a, b);
        // The fast recorder opens one tick later on its own clock and has
        // less leading padding; subtracting the timestamps alone won't work.
        let fast = std::array::from_fn(|i| v.get(i + 1).copied().unwrap_or(0));
        for delta in [-13, 19] {
            let read = recover_epochs((7, &u), (8 + delta, &fast))
                .unwrap()
                .unwrap();
            let pad = 2 - u.iter().position(|&x| x != 0).unwrap();
            let expected = |train: Train| {
                std::array::from_fn(|i: usize| {
                    i.checked_sub(pad)
                        .and_then(|j| train.get(j))
                        .copied()
                        .unwrap_or(0)
                })
            };
            assert_eq!(read.fast_minus_merged, i128::from(delta));
            assert_eq!(read.short, expected(a));
            assert_eq!(read.long, expected(b));
        }
    }
}

#[test]
fn relative_epoch_requires_complete_tapes() {
    let (u, v) = record([1, 0, 0, 0, 1, 0, 0], [0; 7]);
    assert_eq!(recover_epochs((0, &[0; 12]), (7, &[0; 12])), Ok(None));
    assert_eq!(recover_epochs((0, &u), (0, &[0; 12])), Err(()));
    assert_eq!(recover_epochs((0, &[0; 12]), (0, &v)), Err(()));

    let mut late_fast = v;
    late_fast[2] = 0;
    // The remaining onset suggests +4, but excess merged pulses prevent closure.
    assert_eq!(recover_epochs((0, &u), (0, &late_fast)), Err(()));

    let mut late_merged = u;
    late_merged[2..4].fill(0);
    let mut early_fast = v;
    early_fast[6] = 0;
    // These unequal windows compare arrivals from different launches.
    let read = recover_epochs((0, &late_merged), (0, &early_fast))
        .unwrap()
        .unwrap();
    assert_eq!(read.fast_minus_merged, -4);
    assert_eq!(read.short, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(read.long, [0; 12]);
}

fn trains(mask: u16) -> (Train, Train) {
    let bits = |m: u16| std::array::from_fn(|i| i32::from((m >> i) & 1));
    (bits(mask), bits(mask >> 7))
}

#[test]
fn counts_ambiguous_merged_records_on_seven_ticks() {
    let mut groups = HashMap::<Tape, Vec<u16>>::new();
    for mask in 0..1 << 14 {
        let (a, b) = trains(mask);
        let (u, v) = record(a, b);
        // A left inverse on every input excludes any paired-tape collision.
        assert_recovers(a, b);
        let group = groups.entry(u).or_default();
        for &other in group.iter() {
            let (aa, bb) = trains(other);
            assert_ne!(v, record(aa, bb).1);
            assert!(mask.count_ones() >= 2 && other.count_ones() >= 2);
            // ΔA=(1+z⁴)H and deg(ΔA)≤6 force H to be the low three coefficients.
            let h = |i: usize| if i < 3 { a[i] - aa[i] } else { 0 };
            for i in 0..7usize {
                let lag = |d| i.checked_sub(d).map_or(0, h);
                assert_eq!(a[i] - aa[i], h(i) + lag(4));
                assert_eq!(b[i] - bb[i], -lag(1) - lag(2));
            }
        }
        group.push(mask);
    }
    assert_eq!(groups.values().filter(|g| g.len() > 1).count(), 2400);
}
