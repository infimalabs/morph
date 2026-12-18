//! A trusted guard protects one replaced coordinate of a binary detail word.
use super::{Details, Four, check, turn};

const BALANCED: [[usize; 3]; 3] = [[0, 2, 4], [0, 1, 2], [2, 3, 4]];
const STAMP: Stamp = Stamp {
    epoch: 1,
    masses: [1; 4],
    tree: BALANCED,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    epoch: u64,
    masses: Four,
    tree: [[usize; 3]; 3],
}

#[derive(Clone, Copy)]
struct Guard {
    stamp: Stamp,
    parity: [bool; 2],
}

impl Guard {
    fn seal(stamp: Stamp, [u, v, w]: Details) -> Self {
        Self {
            stamp,
            parity: [u != v, u != w],
        }
    }
}

fn distance(a: Details, b: Details) -> usize {
    a.into_iter().zip(b).filter(|(x, y)| x != y).count()
}

fn regroup([u, v, w]: Details) -> Details {
    let mut boundaries = [v, u, w];
    turn(0, [1, 1, 2], [0, 1], &mut boundaries, true);
    boundaries
}

fn recover(stamp: Stamp, received: Details, guard: Guard) -> Option<Details> {
    if stamp != guard.stamp || stamp.masses != STAMP.masses || stamp.tree != BALANCED {
        return None;
    }
    let [p, q] = guard.parity;
    // The two candidates are complements. Their radius-one balls are disjoint
    // even if a replacement can take a value outside the binary alphabet.
    [false, true]
        .into_iter()
        .map(|u| [u, u ^ p, u ^ q].map(i64::from))
        .find(|&candidate| distance(candidate, received) <= 1)
        .map(regroup)
}

fn moments([u, v, w]: Details) -> Four {
    [v, u - v, w - u, -w]
}

fn direct(word: Details) -> Details {
    check::encode(STAMP.masses, moments(word), check::OTHERS[2])
}

fn report_case(word: Details, damaged: Details, guard: Guard) {
    let answer = recover(STAMP, damaged, guard);
    println!(
        "original {word:?}, received {damaged:?}, guard {:?}: recovered {answer:?}, direct {:?}",
        guard.parity,
        direct(word),
    );
}

fn three_leaf_collision() -> [i64; 2] {
    // Freeze ABC at total zero; D is just an unused fourth leaf in the referee.
    [[0; 4], [1, -1, 0, 0]].map(|leaves| {
        assert_eq!(leaves[..3].iter().sum::<i64>(), 0);
        let old = check::encode(STAMP.masses, leaves, check::LEFT);
        assert!(distance(old, [0; 3]) <= 1);
        check::encode(STAMP.masses, leaves, check::OTHERS[0])[0]
    })
}

pub(super) fn report() {
    let original = [0; 3];
    let damaged = [0, 1, 0];
    println!("Frozen total 0, unit masses, one replaced old detail; payload bits only.");
    report_case(original, damaged, Guard::seal(STAMP, original));
    println!("Independent guard: 2 bits; complete trusted detail word: 3 bits.");
    let roots = three_leaf_collision();
    println!(
        "Three unit masses, same total 0 and possible damaged word [0, 0]; separate roots {roots:?}."
    );
    print!("Shared failure domain: ");
    report_case(original, damaged, Guard::seal(STAMP, damaged));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_matches_direct_regrouping_on_each_replacement_class() {
        for bits in 0..8 {
            let word = std::array::from_fn(|i| (bits >> i) & 1);
            let leaves = moments(word);
            assert_eq!(leaves.iter().sum::<i64>(), 0);
            assert_eq!(check::encode(STAMP.masses, leaves, BALANCED), word);
            let expected = direct(word);
            assert_eq!(regroup(word), expected); // Complete trusted packet.
            let guard = Guard::seal(STAMP, word);
            assert_eq!(recover(STAMP, word, guard), Some(expected));
            for i in 0..word.len() {
                let mut changed = word;
                for value in [1 - word[i], i64::MIN, i64::MAX] {
                    changed[i] = value;
                    assert_eq!(recover(STAMP, changed, guard), Some(expected));
                }
            }
        }
    }

    #[test]
    fn guard_requires_two_bits_and_cannot_be_a_function_of_total() {
        let clique = [[0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1]];
        for (i, a) in clique.into_iter().enumerate() {
            for &b in &clique[i + 1..] {
                let shared = [0, a[1], b[2]];
                assert!(distance(a, shared) <= 1 && distance(b, shared) <= 1);
                assert_ne!(direct(a), direct(b));
            }
        }
        assert_eq!(three_leaf_collision(), [0, 1]);
    }

    #[test]
    fn guard_refuses_mismatched_context_and_fails_with_shared_damage() {
        let original = [0; 3];
        let changed = [0, 1, 0];
        let guard = Guard::seal(STAMP, original);
        for stamp in [
            Stamp {
                epoch: STAMP.epoch + 1,
                ..STAMP
            },
            Stamp {
                masses: [2, 1, 1, 1],
                ..STAMP
            },
            Stamp {
                tree: check::LEFT,
                ..STAMP
            },
        ] {
            assert_eq!(recover(stamp, changed, guard), None);
        }
        assert_eq!(recover(STAMP, [2, 2, 0], guard), None);
        assert_eq!(recover(STAMP, changed, guard), Some(direct(original)));
        let damaged_guard = Guard::seal(STAMP, changed);
        let wrong = recover(STAMP, changed, damaged_guard).unwrap();
        assert_eq!(wrong, direct(changed));
        assert_ne!(wrong, direct(original));
    }
}
