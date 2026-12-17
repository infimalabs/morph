//! What would moving one slot have changed in this completed minute?
//!
//! The intake meter sees offers. The desk knows only its grants and completions,
//! and may receive one bit from that meter. A receipt says nothing about the
//! size of an overflow, another class, or another minute.

use super::Jobs;

/// Arm before intake. `slots` is the recipient's grant in this minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Probe {
    pub minute: usize,
    pub class: usize,
    pub slots: u64,
}

#[derive(Clone, Copy)]
pub(super) struct Receipt {
    probe: Probe,
    overflow: bool,
}

impl Probe {
    /// At the meter, count offers for the armed class during the armed minute.
    pub(super) fn sample(self, offered: u64) -> Receipt {
        Receipt {
            probe: self,
            overflow: offered > self.slots,
        }
    }

    /// Decode only the same class, depth and completed minute, on time.
    pub(super) fn read(self, delivery: Option<(usize, Receipt)>) -> Option<bool> {
        let (delivered, receipt) = delivery?;
        (delivered == self.minute && receipt.probe == self).then_some(receipt.overflow)
    }
}

/// One slot transferred from `donor` to `recipient`, for this minute only.
/// In `min(offers, slots)`, adding a slot serves one iff offers exceed slots;
/// removing one costs one iff the donor filled its grant. Without a timely
/// receipt, only an underfull recipient proves that an extra slot was unused.
/// A receipt must be delivered before the next allocation; the replay labels
/// its delivery with the last completed minute, not the start of the next one.
pub(super) fn gain(
    minute: usize,
    slots: &Jobs,
    completed: &Jobs,
    donor: usize,
    recipient: usize,
    delivery: Option<(usize, Receipt)>,
) -> Option<i8> {
    if donor == recipient || slots[donor] == 0 {
        return None;
    }
    let extra = if completed[recipient] < slots[recipient] {
        false
    } else {
        Probe {
            minute,
            class: recipient,
            slots: slots[recipient],
        }
        .read(delivery)?
    };
    Some(i8::from(extra) - i8::from(completed[donor] == slots[donor]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn served(d: Jobs, s: Jobs) -> Jobs {
        std::array::from_fn(|i| d[i].min(s[i]))
    }

    #[test]
    fn matches_direct_service_even_at_zero_grant() {
        // Two active classes vary, the other two hold the rest of eight slots.
        for a in 1..=8 {
            for b in 0..=8 - a {
                let s = [a, b, 8 - a - b, 0];
                let moved = [a - 1, b + 1, s[2], 0];
                for x in 0..=9 {
                    for y in 0..=9 {
                        let d = [x, y, 4, 7];
                        let c = served(d, s);
                        let delta = served(d, moved).iter().sum::<u64>() as i8
                            - c.iter().sum::<u64>() as i8;
                        let bit = Probe {
                            minute: 0,
                            class: 1,
                            slots: b,
                        }
                        .sample(y);
                        assert_eq!(gain(0, &s, &c, 0, 1, Some((0, bit))), Some(delta));
                        assert_eq!(gain(0, &s, &c, 0, 1, None), (y < b).then_some(delta));
                    }
                }
            }
        }
    }

    #[test]
    fn one_bit_separates_only_its_question() {
        let s = [2; 4];
        let c = [2, 1, 2, 2];
        let p = Probe {
            minute: 38,
            class: 3,
            slots: 2,
        };
        for (d, expected) in [([2, 1, 2, 20], 1), ([20, 1, 2, 2], 0), ([19, 1, 2, 3], 1)] {
            assert_eq!(d.iter().sum::<u64>(), 25);
            assert_eq!(served(d, s), c);
            let delivery = Some((38, p.sample(d[3])));
            assert_eq!(gain(38, &s, &c, 1, 3, delivery), Some(expected));
            // The first and third worlds even agree on D overflow, but differ on A.
            assert_eq!(gain(38, &s, &c, 1, 0, delivery), None);
        }
        for (q, delivered) in [
            (p, 39),
            (Probe { minute: 37, ..p }, 38),
            (Probe { slots: 3, ..p }, 38),
        ] {
            assert_eq!(
                gain(38, &s, &c, 1, 3, Some((delivered, q.sample(20)))),
                None
            );
        }
        assert_eq!(gain(39, &s, &c, 1, 3, Some((38, p.sample(20)))), None);
    }
}
