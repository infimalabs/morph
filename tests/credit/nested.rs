use morph::credit::{Credit, Share};

#[path = "corridor.rs"]
mod corridor;
#[path = "nested_fairness.rs"]
mod fairness;

// The replay uses quarter shares, at most three stages, eight turns and
// eight units per turn. A leaf total in 4^N ticks is at most 8 * 8 * 64.
fn weights<const N: usize>(shares: [u64; N]) -> [i64; N] {
    let mut suffix = 1;
    let mut weights = [0; N];
    for i in (0..N).rev() {
        weights[i] = suffix * 4_i64.pow(i as u32);
        suffix *= shares[i] as i64;
    }
    weights
}

fn weighted_debt<const N: usize>(credits: [Credit; N], weights: [i64; N]) -> i64 {
    credits
        .into_iter()
        .zip(weights)
        .map(|(credit, weight)| ((credit.bits() >> 62) as i64 - 2) * weight)
        .sum()
}

#[derive(Clone, Copy, Default)]
struct Meter<const N: usize> {
    last: Option<[i64; N]>,
    opening: i64,
    retuning: i64,
}

impl<const N: usize> Meter<N> {
    fn begin(&mut self, credits: [Credit; N], shares: [u64; N]) {
        let next = weights(shares);
        if let Some(last) = self.last.replace(next) {
            let change = core::array::from_fn(|i| next[i] - last[i]);
            self.retuning += weighted_debt(credits, change);
        } else {
            self.opening = weighted_debt(credits, next);
        }
    }

    fn error(&self, credits: [Credit; N]) -> i64 {
        self.opening - weighted_debt(credits, self.last.unwrap()) + self.retuning
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome<const N: usize> {
    credits: [Credit; N],
    issued: u64,
    nominal: i64,
    retuning: i64,
}

fn check_path<const N: usize>(
    opening: [i64; N],
    tape: &[(u64, [u64; N])],
    restart_after_parent: Option<usize>,
) -> Outcome<N> {
    let share = |p| Share::of(p, 4 - p).unwrap();
    let scale = 4_i64.pow(N as u32);
    let mut credits = opening.map(|ticks| Credit::from_bits(((ticks + 2) as u64) << 62));
    let mut meter = Meter::default();
    let (mut issued, mut nominal, mut variation, mut opening_weight) = (0, 0, 0, 0);
    let mut oracle_due = opening;
    let mut oracle_issued = [0; N];

    for (tick, &(units, mut shares)) in tape.iter().enumerate() {
        let current = weights(shares);
        let weight = current.iter().sum::<i64>();
        if let Some(previous) = meter.last {
            variation += current
                .into_iter()
                .zip(previous)
                .map(|(next, old)| (next - old).abs())
                .sum::<i64>();
        } else {
            opening_weight = weight;
        }
        meter.begin(credits, shares);
        nominal += units as i64 * shares.into_iter().map(|p| p as i64).product::<i64>();

        let mut input = units;
        let mut oracle_input = units as i64;
        for i in 0..N {
            // Round the full accrued entitlement independently at each fork.
            oracle_due[i] += oracle_input * shares[i] as i64;
            let rounded = (oracle_due[i] + 2).div_euclid(4);
            oracle_input = rounded - oracle_issued[i];
            oracle_issued[i] = rounded;

            (input, credits[i]) = credits[i].grant(input, share(shares[i]));
            assert_eq!(input as i64, oracle_input);
            assert_eq!(
                credits[i].bits(),
                ((oracle_due[i] + 2 - 4 * rounded) as u64) << 62
            );
            if i == 0 && restart_after_parent == Some(tick) {
                // Prefix accounting has begun; the pending child offer is the
                // issued parent amount, not a second call with the root offer.
                let saved = (credits.map(Credit::bits), input, shares, meter);
                (credits, input, shares, meter) =
                    (saved.0.map(Credit::from_bits), saved.1, saved.2, saved.3);
            }
        }
        issued += input;
        let direct_error = issued as i64 * scale - nominal;
        assert_eq!(meter.error(credits), direct_error, "prefix {}", tick + 1);
        // The half-unit debt bound is two quarter ticks.
        assert!(direct_error.abs() <= 2 * (opening_weight + weight + variation));
    }
    Outcome {
        credits,
        issued,
        nominal,
        retuning: meter.retuning,
    }
}

#[test]
fn nested_grant_retuning_meter() {
    // All opening quarter debts and pairs of two-turn offers on this grid.
    let menu = (0..4).flat_map(|m| (0..=4).flat_map(move |p| (0..=4).map(move |q| (m, [p, q]))));
    for c in -2..2 {
        for r in -2..2 {
            for first in menu.clone() {
                for second in menu.clone() {
                    check_path([c, r], &[first, second], None);
                }
            }
        }
    }
    // Three changing stages exercise products of downstream shares, not just
    // the last share. Include bulk grants, a zero offer and nonzero openings.
    for p in 0..=4 {
        for q in 0..=4 {
            for r in 0..=4 {
                check_path(
                    [-1, 1, -2],
                    &[
                        (8, [p, q, r]),
                        (0, [q, r, p]),
                        (3, [r, p, q]),
                        (7, [4 - p, 4 - q, 4 - r]),
                    ],
                    None,
                );
            }
        }
    }

    let on_even = [0, 4, 0, 4, 0, 4, 0, 4].map(|q| (1, [2, q]));
    let on_odd = on_even.map(|(_, [p, q])| (1, [p, 4 - q]));
    let starvation = check_path([0; 2], &on_even, None);
    let reversed = check_path([0; 2], &on_odd, None);
    assert_eq!(check_path([0; 2], &on_odd, Some(2)), reversed);
    let mixed = [(1, [2, 1]), (3, [1, 3]), (0, [4, 4]), (2, [3, 1])];
    assert_eq!(
        check_path([-1, 1], &mixed, Some(1)),
        check_path([-1, 1], &mixed, None)
    );

    let cancelling = [0, 4, 0, 4, 4, 0, 4, 0].map(|q| (1, [2, q]));
    assert_eq!(check_path([0; 2], &cancelling[..4], None).retuning, -16);
    let cancelled = check_path([0; 2], &cancelling, None);

    let mut parent = Credit::EVEN;
    let mut active = 0;
    let requested = [0, 4, 4, 0, 0, 4, 4, 0];
    let applied = requested.map(|next| {
        if parent == Credit::EVEN {
            active = next;
        }
        parent = parent.grant(1, Share::of(1, 1).unwrap()).1;
        active
    });
    assert_eq!(applied, [0, 0, 4, 4, 0, 0, 4, 4]);
    let neutral = check_path([0; 2], &applied.map(|q| (1, [2, q])), None);
    for (outcome, issued, retuning) in [
        (&starvation, 0, -32),
        (&reversed, 4, 32),
        (&neutral, 2, 0),
        (&cancelled, 2, 0),
    ] {
        assert_eq!(
            (
                outcome.credits,
                outcome.issued,
                outcome.nominal,
                outcome.retuning
            ),
            ([Credit::EVEN; 2], issued, 32, retuning)
        );
    }
}
