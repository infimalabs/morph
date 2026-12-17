use super::{Credit, Share};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

fn displacement(units: u64, share: Share) -> u64 {
    Credit::from_bits(0).grant(units, share).1.bits()
}

// Only the turn touches shared state. Keep its input word for the local split.
fn turn(phase: &AtomicU64, units: u64, share: Share) -> Credit {
    Credit::from_bits(phase.fetch_add(displacement(units, share), Relaxed))
}

fn reverse(phase: &AtomicU64, units: u64, share: Share) -> u64 {
    let delta = displacement(units, share);
    let old = phase.fetch_sub(delta, Relaxed);
    let (debit, reflected) = Credit::from_bits(!old).grant(units, share);

    // Check both outputs against subtracting the displacement first.
    let before = Credit::from_bits(old.wrapping_sub(delta));
    assert_eq!(!reflected.bits(), before.bits());
    assert_eq!(before.grant(units, share), (debit, Credit::from_bits(old)));
    debit
}

#[test]
fn delayed_receipts_follow_turn_order_not_return_order() {
    // Each offered share is an exact number of eighths. The serial oracle
    // rounds the entire prefix, without using the phase or the grant rule.
    let max = u64::MAX;
    let offers = [(1, 4), (3, 1), (0, 5), (max, 8), (max, 0), (max, 3)];
    let share = |p| Share::of(p, 8 - p).unwrap();
    for first in 0..offers.len() {
        let phase = AtomicU64::new(Credit::EVEN.bits());
        let mut order = offers;
        order.rotate_left(first);
        // Pause the first writer between its fetch_add and its grant. A
        // second writer finishes all its offers before the first resumes.
        let [(n, p), ref rest @ ..] = order;
        let saved = turn(&phase, n, share(p));
        let later = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    rest.each_ref().map(|&(m, q)| {
                        let rate = share(q);
                        turn(&phase, m, rate).grant(m, rate).0
                    })
                })
                .join()
                .unwrap()
        });
        let receipts = core::iter::once(saved.grant(n, share(p)).0).chain(later);
        let mut eighths = 0_u128;
        let mut paid = 0_u128;
        for ((m, q), receipt) in order.into_iter().zip(receipts) {
            eighths += u128::from(m) * u128::from(q);
            paid += u128::from(receipt);
            assert_eq!(paid, (eighths + 4) / 8);
        }

        let debit = reverse(&phase, n, share(p));
        eighths -= u128::from(n) * u128::from(p);
        paid -= u128::from(debit);
        assert_eq!(paid, (eighths + 4) / 8);
        let resumed = Credit::from_bits(phase.load(Relaxed));
        assert_eq!(u128::from(resumed.bits()), ((eighths + 4) % 8) << 61);
        let next = resumed.grant(1, share(4)).0;
        assert_eq!(paid + u128::from(next), (eighths + 8) / 8);
    }
}

#[test]
fn reversal_debits_the_current_split_not_the_old_receipt() {
    let half = Share::of(1, 1).unwrap();
    let phase = AtomicU64::new(Credit::EVEN.bits());
    let issue = || turn(&phase, 1, half).grant(1, half).0;
    assert_eq!(issue(), 1);
    assert_eq!(reverse(&phase, 1, half), 1);
    assert_eq!(phase.load(Relaxed), Credit::EVEN.bits());

    let first = issue();
    let second = issue();
    assert_eq!((first, second), (1, 0));
    let debit = reverse(&phase, 1, half);
    assert_eq!((debit, 1 - debit), (0, 1));
    assert_eq!(first + second - debit, 1);
    // Restoring the first writer's snapshot would grant A again.
    assert_eq!(issue(), 0);
}

#[test]
fn negating_the_word_restores_the_phase_but_misses_the_borrow() {
    let bit = Share::of(1, u64::MAX).unwrap();
    for (start, debit) in [(u64::MAX, 1), (0, 0)] {
        let phase = AtomicU64::new(start);
        let (_, end) = turn(&phase, 1, bit).grant(1, bit);
        let (wrong, negated) = Credit::from_bits(end.bits().wrapping_neg()).grant(1, bit);
        assert_eq!(negated.bits().wrapping_neg(), start);
        assert_eq!(wrong, 1 - debit);

        assert_eq!(reverse(&phase, 1, bit), debit);
        assert_eq!(phase.load(Relaxed), start);
        assert_eq!(turn(&phase, 1, bit).grant(1, bit), (debit, end));
    }
}

#[test]
fn swapping_weights_leaves_the_inverse_one_bit_short() {
    let third = Share::of(1, 2).unwrap();
    let p = u64::try_from(third.numerator()).unwrap();
    let complement = Share::of(p.wrapping_neg(), p).unwrap(); // weights sum to 2^64
    let zero = Credit::from_bits(0);
    let (paid, end) = zero.grant(1, third);
    assert_eq!(end.grant(1, complement), (1 - paid, zero));

    let (crossings, short) = end.grant(1, Share::of(2, 1).unwrap());
    assert_eq!((crossings, short.bits()), (0, u64::MAX));
    let bit = Share::of(1, u64::MAX).unwrap();
    assert_eq!((short.grant(1, bit).0, zero.grant(1, bit).0), (1, 0));
}
