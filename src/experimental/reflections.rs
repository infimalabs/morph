//! Simple reflections in the labelled E-series root basis. At rank `n >= 3`
//! the chain runs from 0 through `n-2`; the last node attaches to 2 for
//! `n >= 4` and is isolated at rank 3. These coordinates are not a companion
//! matrix's history slots. No group enumeration is needed.

/// The neighbours of `node` in the rank-`rank` E-series diagram, in the
/// labelling above. Callers ensure `node < rank` and `rank >= 3`.
pub(super) fn neighbors(rank: usize, node: usize) -> impl Iterator<Item = usize> {
    let last = rank - 1;
    let (chain, branch) = if node == last {
        ([None, None], (rank > 3).then_some(2))
    } else {
        let next = (node + 1 < last).then_some(node + 1);
        ([node.checked_sub(1), next], (node == 2).then_some(last))
    };
    chain.into_iter().chain([branch]).flatten()
}

/// Reflect in the chosen simple root. Return `None` without mutation on an
/// invalid rank or label, or when the resulting coordinate does not fit `i64`.
pub fn reflect(x: &mut [i64], node: usize) -> Option<()> {
    let n = x.len();
    if n < 3 || node >= n {
        return None;
    }
    let value = neighbors(n, node).fold(-i128::from(x[node]), |sum, j| sum + i128::from(x[j]));
    x[node] = i64::try_from(value).ok()?;
    Some(())
}

/// Apply labels in slice order, first label first. Reversing the slice undoes
/// the word. Any refused step undoes its prefix; no state copy is needed.
pub fn word(x: &mut [i64], labels: &[usize]) -> Option<()> {
    if x.len() < 3 {
        return None;
    }
    for (i, &node) in labels.iter().enumerate() {
        if reflect(x, node).is_none() {
            for &undo in labels[..i].iter().rev() {
                reflect(x, undo).expect("inverse recovers an already represented coordinate");
            }
            return None;
        }
    }
    Some(())
}

/// Program a parity reading on an arm of unknown length `m` in `1..=target.len()`.
/// `target[m-1]` packs one desired bit per parallel arm of that same length.
/// For one arm use just 0 and 1. The bound and the shared length are promises.
///
/// Each item is a mask of unit launches, earliest lap first. On each arm of
/// rank `9 + m`, set `x[7] = x[8] + bit` before applying the descending
/// [`word`] from the last label through zero. Read `x[8]` modulo two after
/// `laps` laps. The caller checks arithmetic and supplies the local writes.
///
/// Start with `previous = &[]` for arbitrary preloads. After running a plan,
/// pass its **target table**, not the observed mask, as `previous` to reuse
/// its launches. `None` means no fixed continuation can guarantee the new
/// table from that history by this date. No allocation; linear time in
/// the table overlap plus the number of laps. Unneeded early launches are zero.
///
/// ```
/// use morph::experimental::reflections::arm_launches;
/// let high = [0, 0, 0, 0, 1, 1, 1, 1];
/// let low = high.map(|b| b ^ 1);
/// let middle = [0, 0, 1, 1, 1, 1, 0, 0];
/// assert!(arm_launches(&[], &low, 8).unwrap().eq([0, 0, 0, 1, 0, 0, 0, 1]));
/// assert!(arm_launches(&low, &middle, 2).unwrap().eq([0, 0]));
/// assert!(arm_launches(&high, &middle, 2).is_none());
/// ```
pub fn arm_launches<'a>(
    previous: &[u64],
    target: &'a [u64],
    laps: usize,
) -> Option<impl ExactSizeIterator<Item = u64> + use<'a>> {
    // Slot eight adds the last m launches. A longer arm includes one
    // more old launch; the new ones contribute the same mask throughout.
    let (fresh, overlap) = target.split_at(laps.min(target.len()));
    let offset = fresh.last().copied().unwrap_or(0);
    let old = previous.get(..overlap.len())?;
    if !old.iter().zip(overlap).all(|(&a, &b)| a ^ offset == b) {
        return None;
    }
    Some((0..laps).rev().map(move |i| {
        if i >= fresh.len() {
            0
        } else if i == 0 {
            fresh[0]
        } else {
            fresh[i] ^ fresh[i - 1]
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{vec, vec::Vec};

    // Keep the branch leaf last; insert the extra zeros at the long tip.
    fn extend(x: &[i64], extra: usize) -> Vec<i64> {
        let (&leaf, chain) = x.split_last().unwrap();
        let mut y = vec![0; x.len() + extra];
        y[..chain.len()].copy_from_slice(chain);
        *y.last_mut().unwrap() = leaf;
        y
    }

    fn lap(x: &mut [i64], backward: bool) {
        let leaf = x.len() - 1;
        for color in [usize::from(backward), usize::from(!backward)] {
            for j in (color..leaf).step_by(2) {
                reflect(x, j).unwrap();
            }
            if color == 1 {
                reflect(x, leaf).unwrap(); // attached to even node 2
            }
        }
    }

    #[test]
    fn star_stack_preserves_pairings_and_old_reflections_but_not_the_lap() {
        use crate::experimental::cartan::Cartan;
        let n = 11;
        let old = Cartan::e_series(n).unwrap();
        let next = Cartan::e_series(n + 1).unwrap();
        let label = |j: usize| if j == n - 1 { n } else { j };
        let mut seed = [0; 11];
        seed[9] = 1;
        seed[10] = -2;
        for i in 0..n {
            for j in 0..n {
                assert_eq!(old.rows()[i][j], next.rows()[label(i)][label(j)]);
            }
            let mut a = seed;
            let mut b = extend(&a, 1);
            reflect(&mut a, i).unwrap();
            reflect(&mut b, label(i)).unwrap();
            assert_eq!(extend(&a, 1), b);
        }
        let mut b = extend(&seed, 1);
        lap(&mut seed, false);
        lap(&mut b, false);
        assert_eq!((extend(&seed, 1)[10], b[10]), (0, 1));
    }

    #[test]
    fn star_stack_cone_is_exact_in_both_time_directions() {
        let seed = [1, 0, -2, 0, 0, 0, 0, 0, -3, 2, -1];
        for backward in [false, true] {
            for horizon in 0..=5 {
                let mut bounded = extend(&seed, 2 * horizon);
                let mut wider = extend(&bounded, 7);
                for t in 1..=horizon {
                    lap(&mut bounded, backward);
                    lap(&mut wider, backward);
                    assert_eq!(extend(&bounded, 7), wider);
                    assert!(
                        wider[seed.len() - 1 + 2 * t..wider.len() - 1]
                            .iter()
                            .all(|&v| v == 0)
                    );
                }
                for _ in 0..horizon {
                    lap(&mut bounded, !backward);
                }
                assert_eq!(bounded, extend(&seed, 2 * horizon));
            }
        }
    }

    #[test]
    fn marked_words_preserve_form_and_obey_diagram_relations() {
        for n in [3, 4, 8, 9, 10] {
            let seed = [3, -1, 4, 2, -5, 8, 0, 1, 6, -3];
            let run = |w: &[usize]| {
                let mut v = seed;
                word(&mut v[..n], w).unwrap();
                v
            };
            let form = |v: &[i64]| {
                let squares = v[..n].iter().map(|a| a * a).sum::<i64>();
                let edges = v[..n - 1].windows(2).map(|a| a[0] * a[1]).sum::<i64>();
                squares - edges - if n > 3 { v[2] * v[n - 1] } else { 0 }
            };
            for i in 0..n {
                assert_eq!(run(&[i, i]), seed);
                assert_eq!(form(&run(&[i])), form(&seed));
                for j in i + 1..n {
                    if (j < n - 1 && j == i + 1) || (n > 3 && i == 2 && j == n - 1) {
                        assert_eq!(run(&[i, j, i]), run(&[j, i, j]));
                    } else {
                        assert_eq!(run(&[i, j]), run(&[j, i]));
                    }
                }
            }
            assert_ne!(run(&[0, 1]), run(&[1, 0]));
        }
    }
    #[test]
    fn refused_word_restores_every_coordinate() {
        let seed = [0, 1, i64::MIN];
        for w in [&[0, 1, 2][..], &[0, 1, 3], &[usize::MAX], &[2]] {
            let mut v = seed;
            assert_eq!(word(&mut v, w), None);
            assert_eq!(v, seed);
        }
        let mut short = [1, 2];
        assert_eq!(word(&mut short, &[]), None);
        assert_eq!(reflect(&mut short, 0), None);
        assert_eq!(short, [1, 2]);
        let mut v = [0, i64::MAX, i64::MAX, i64::MAX, -1];
        assert_eq!(reflect(&mut v, 2), Some(()));
        assert_eq!(v[2], i64::MAX - 1);
        assert_eq!(word(&mut v, &[]), Some(()));
    }
}
