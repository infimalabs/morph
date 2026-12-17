//! A calibration for changing the loss schedule, not a change in acquisition rights.
use super::{B, Branch, Counts, Fit, Joint, price_read};
use morph::paid_read::ReadValue;
use std::{
    array,
    mem::{size_of, size_of_val},
};

fn direction([v, o]: Counts) -> Counts {
    let (mut a, mut b) = (v, o);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    [v / a, o / a] // only called on supported replies
}

pub(super) struct Partition {
    groups: Box<[Counts]>,
    offsets: [u8; B + 1],
    map: [[u8; B]; B],
    prior: bool,
}

impl Partition {
    fn new(rows: impl Fn(usize) -> [Counts; B], prior: bool) -> Self {
        let mut groups: Vec<Counts> = Vec::new();
        let mut offsets = [0; B + 1];
        let mut map = [[u8::MAX; B]; B];
        for i in 0..B {
            let mut keys = [[0; 2]; B];
            let start = groups.len();
            for (j, c) in rows(i).into_iter().enumerate() {
                if c == [0, 0] {
                    continue;
                }
                let key = direction(c);
                let len = groups.len() - start;
                let slot = keys[..len]
                    .iter()
                    .position(|&k| k == key)
                    .unwrap_or_else(|| {
                        keys[len] = key;
                        groups.push([0, 0]);
                        len
                    });
                let id = start + slot;
                map[i][j] = id as u8;
                for (sum, count) in groups[id].iter_mut().zip(c) {
                    *sum += count;
                }
            }
            offsets[i + 1] = groups.len() as u8;
        }
        Self {
            groups: groups.into_boxed_slice(),
            offsets,
            map,
            prior,
        }
    }
    fn read(&self, i: usize, fp: u64, miss: u64, fee: u64) -> (Branch, Option<ReadValue>) {
        let start = usize::from(self.offsets[i]);
        let rows = &self.groups[start..usize::from(self.offsets[i + 1])];
        let (value, stop, guesses) = price(rows, fp, miss, fee, self.prior);
        let replies = self.map[i].map(|id| {
            if id == u8::MAX {
                stop
            } else {
                guesses[usize::from(id) - start]
            }
        });
        (
            Branch {
                buy: value.is_some_and(|v| v.buy),
                stop,
                replies,
            },
            value,
        )
    }
    pub(super) fn check(
        &self,
        i: usize,
        raw: [Counts; B],
        loss: u64,
        literal: Branch,
        dense: Branch,
    ) {
        let (branch, quote) = self.read(i, loss, loss, 1);
        assert_eq!(quote, price(&raw, loss, loss, 1, self.prior).0);
        if let Some(q) = quote {
            let mistakes = |actions: [bool; B]| {
                raw.iter()
                    .zip(actions)
                    .map(|(c, a)| c[usize::from(!a)])
                    .sum::<u64>()
            };
            assert_eq!(
                (q.stop, q.informed),
                (
                    loss * mistakes([literal.stop; B]),
                    loss * mistakes(literal.replies)
                )
            );
        }
        for other in [literal, dense] {
            assert_eq!(
                (branch.buy, branch.stop, branch.replies),
                (other.buy, other.stop, other.replies)
            );
        }
    }
}

fn price(
    rows: &[Counts],
    fp: u64,
    miss: u64,
    fee: u64,
    prior: bool,
) -> (Option<ReadValue>, bool, [bool; B]) {
    let mut losses = [[0; 2]; B];
    let mut guesses = [false; B];
    let mut total = [0; 2];
    for ((slot, guess), &[v, o]) in losses.iter_mut().zip(&mut guesses).zip(rows) {
        *slot = [o * miss, v * fp];
        *guess = slot[0] > slot[1];
        total[0] += v;
        total[1] += o;
    }
    let stop = if total == [0, 0] {
        prior
    } else {
        total[1] * miss > total[0] * fp
    };
    (
        price_read(&losses[..rows.len()], total.iter().sum(), fee),
        stop,
        guesses,
    )
}

pub(super) fn calibrate(f: &Fit) -> [Partition; 2] {
    type Cuts = [[f64; B - 1]; 2];
    let dense = size_of::<(Cuts, Joint, bool)>(); // both orders can use the same counts
    let parts = array::from_fn(|ch| {
        Partition::new(
            |i| {
                array::from_fn(|j| {
                    if ch == 0 {
                        f.joint[i][j]
                    } else {
                        f.joint[j][i]
                    }
                })
            },
            f.global[1] > f.global[0],
        )
    });
    for (ch, p) in parts.iter().enumerate() {
        let payload = size_of_val(&*p.groups);
        let bytes = size_of::<(Cuts, Partition)>() + payload;
        let supported = p.map.iter().flatten().filter(|&&id| id != u8::MAX).count();
        println!(
            "order {ch}: 64 reply rows ({supported} supported) -> {} groups; repricing scans 64 -> {} rows plus 64 reply IDs to expand guesses; dense {dense} B vs grouped {bytes} B ({payload} B counts)",
            p.groups.len(),
            p.groups.len()
        );
    }
    let both = size_of::<(Cuts, [Partition; 2])>()
        + parts.iter().map(|p| size_of_val(&*p.groups)).sum::<usize>();
    println!("both orders, shared cuts: dense {dense} B vs grouped {both} B");
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_tariffs_separate_different_odds_but_not_scaled_rows() {
        let mut raw = [[0; 2]; B];
        raw[..3].copy_from_slice(&[[4, 1], [8, 2], [2, 1]]);
        let p = Partition::new(|i| if i == 0 { raw } else { [[0; 2]; B] }, true);
        assert_eq!(&*p.groups, &[[12, 3], [2, 1]]);
        // Both groups vote vacant under symmetric loss. The mediant threshold
        // (3+1)/(15+3) is strictly between their occupied fractions.
        for (fp, miss, expected) in [(1, 1, false), (4, 14, true)] {
            let (b, val) = p.read(0, fp, miss, 0);
            assert_eq!(val, price(&raw, fp, miss, 0, true).0);
            assert_eq!(
                (b.buy, b.replies[0], b.replies[1], b.replies[2]),
                (expected, false, false, expected)
            );
            assert!(!price(&[[14, 4]], fp, miss, 0, true).0.unwrap().buy);
        }
        let (empty, quote) = p.read(1, 1, 1, 1);
        assert!(quote.is_none() && !empty.buy && empty.stop && empty.replies == [true; B]);
        raw[..3].copy_from_slice(&[[1, 0], [0, 1], [0, 0]]);
        let tie = Partition::new(|_| raw, false);
        let (b, val) = tie.read(0, 2, 2, 1);
        assert_eq!(
            val.unwrap(),
            ReadValue {
                stop: 2,
                informed: 0,
                buy: false
            }
        );
        assert!(!b.buy && !b.stop && !b.replies[2]);
    }
}
