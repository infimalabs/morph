//! A finite drive changes the observable tail law without changing the step.
use super::{
    exact::{Q, int},
    ports::{V, coordinates},
};
#[path = "../support/golden_receiver.rs"]
mod receiver;

fn require_law(tail: impl IntoIterator<Item = V>, expected: &[Q]) {
    // For these autonomous state reads (or known linear scalar modes), the
    // first dependent column supplies the forward law. Check its continuation.
    let samples: Vec<_> = tail.into_iter().collect();
    let (weights, degree) = (0..samples.len())
        .find_map(|k| coordinates(&samples[..k], &samples[k]).map(|w| (w, k)))
        .expect("tail extends past the cyclic rank");
    let law: V = weights
        .iter()
        .map(|&q| int(0) - q)
        .chain([int(1)])
        .collect();
    assert_eq!(law, expected);
    assert!(samples.len() > degree + 1);
    for window in samples.windows(degree + 1).skip(1) {
        for (axis, &target) in window[degree].iter().enumerate() {
            let forecast = weights
                .iter()
                .zip(window)
                .fold(int(0), |sum, (&w, sample)| sum + w * sample[axis]);
            assert_eq!(forecast, target);
        }
    }
}

#[test]
fn impulse_factors_resolve_a_native_drive_and_its_parity_tap() {
    for (drive, state_law, tap_law) in [
        (&[1][..], &[-1, -2, 0, 1][..], &[1, 1][..]),
        (&[1, 1], &[-1, -1, 1], &[1]),
        (&[1, -1, -1], &[1, 1], &[1, 1]),
    ] {
        let mut state = [0; 3];
        let tail: Vec<_> = (0..drive.len() + 5)
            .filter_map(|t| {
                let (_, tap) = receiver::advance(&mut state, drive.get(t).copied().unwrap_or(0));
                (t + 1 >= drive.len()).then_some((state, tap))
            })
            .collect();
        require_law(
            tail.iter()
                .map(|(state, _)| state.map(|x| int(x.into())).to_vec()),
            &state_law.iter().copied().map(int).collect::<V>(),
        );
        require_law(
            tail.iter().map(|&(_, tap)| vec![int(tap.into())]),
            &tap_law.iter().copied().map(int).collect::<V>(),
        );
    }
}

#[test]
fn impulse_factors_remove_one_copy_of_a_repeated_mode() {
    for (drive, expected) in [
        (&[1][..], &[1, 2, 1][..]),
        (&[1, 1], &[1, 1]),
        (&[1, 2, 1], &[1]),
    ] {
        let (mut a, mut b) = (0, 0);
        require_law(
            (0..drive.len() + 4).filter_map(|t| {
                (a, b) = (b - a, -b + drive.get(t).copied().unwrap_or(0));
                (t + 1 >= drive.len()).then(|| vec![int(a), int(b)])
            }),
            &expected.iter().copied().map(int).collect::<V>(),
        );
    }
}

#[test]
fn impulse_factors_distinguish_decay_from_cancellation() {
    for (drive, cancelled) in [(&[1][..], false), (&[-2, 1][..], true)] {
        let half = Q::new(1, 2);
        let live = [int(0) - half, int(1)];
        let silent = [int(1)];
        let expected = if cancelled { &silent[..] } else { &live[..] };
        let mut state = int(0);
        require_law(
            (0..drive.len() + 4).filter_map(|t| {
                state = half * state + int(drive.get(t).copied().unwrap_or(0));
                (t + 1 >= drive.len()).then(|| vec![state])
            }),
            expected,
        );
    }
}
