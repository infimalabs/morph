//! Exact counts, first three clean ticks, a suspect fourth acquisition.
use super::{LAWS, Law};

#[derive(Clone, Copy)]
enum Fault {
    None,
    Spike,
    Skip,
}

fn step(law: Law, state: &mut [i64; 3]) -> i64 {
    let next = law.next(*state);
    *state = [state[1], state[2], next];
    next
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Fits {
    normal: bool,
    spike: bool,
    skip: bool,
}

// elapsed is a trusted SOURCE-tick delta across the suspect acquisition, not
// the receiver's arrival time. An absent delta supplies no timing constraint.
fn read(laws: &[Law], counts: &[i16], elapsed: Option<u8>) -> Option<Fits> {
    let [a, b, c, tail @ ..] = counts else {
        return None;
    };
    if tail.is_empty() {
        return None;
    }
    let permits = |fault| {
        let skip = matches!(fault, Fault::Skip);
        elapsed.is_none_or(|dt| dt == 1 + u8::from(skip))
            && laws.iter().any(|&law| {
                let mut state = [*a, *b, *c].map(i64::from);
                if skip {
                    step(law, &mut state);
                }
                tail.iter().enumerate().all(|(i, &x)| {
                    let error = step(law, &mut state).abs_diff(i64::from(x));
                    error == u64::from(i == 0 && matches!(fault, Fault::Spike))
                })
            })
    };
    Some(Fits {
        normal: permits(Fault::None),
        spike: permits(Fault::Spike),
        skip: permits(Fault::Skip),
    })
}

// Nine ticks suffice for the certificate. Only the unit seeds enter the rank
// calculation; all minors fit i64 (row entries have magnitude below 100).
fn tape(law: Law, seed: [i64; 3]) -> [i64; 9] {
    let mut x = [0; 9];
    x[..3].copy_from_slice(&seed);
    for t in 3..x.len() {
        x[t] = law.next([x[t - 3], x[t - 2], x[t - 1]]);
    }
    x
}

fn rank(rows: &[[i64; 3]]) -> u8 {
    let Some(a) = rows.iter().find(|&&a| a != [0; 3]) else {
        return 0;
    };
    let normal = rows
        .iter()
        .map(|b| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        })
        .find(|&n| n != [0; 3]);
    let Some([i, j, k]) = normal else { return 1 };
    2 + u8::from(rows.iter().any(|r| i * r[0] + j * r[1] + k * r[2] != 0))
}

// Row m times the clean seed gives the difference of the two underlying
// predictions m acquisitions AFTER the suspect fourth one (m=0: that one).
fn difference(spike: Law, skip: Law) -> [[i64; 3]; 5] {
    let columns = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(|seed| {
        let a = tape(spike, seed);
        let b = tape(skip, seed);
        core::array::from_fn::<_, 5, _>(|m| a[3 + m] - b[4 + m])
    });
    core::array::from_fn(|m| columns.map(|c| c[m]))
}

pub(super) fn run() {
    let prefix = [-2, -1, -1, 0, 0, -1, 0];
    println!(
        "suspect fourth acquisition {prefix:?}: {:?}; source delta 1: {:?}; delta 2: {:?}",
        read(&LAWS, &prefix, None).unwrap(),
        read(&LAWS, &prefix, Some(1)).unwrap(),
        read(&LAWS, &prefix, Some(2)).unwrap()
    );
    let mut pairs = 0;
    for a in LAWS {
        for b in LAWS {
            let rows = difference(a, b);
            assert_eq!(rank(&rows), rank(&rows[1..]));
            if a == b {
                assert_eq!(rank(&rows[..4]), rank(&rows[1..4]));
            }
            pairs += 1;
        }
    }
    println!(
        "{pairs} law pairs: a nonzero fourth-read spike and a skipped tick separate within four later exact counts (three if law known); skip vs no fault may never separate."
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn four_later_counts_tighten_to_three_only_with_the_law_known() {
        let plastic = Law::new(1, false);
        for (laws, spike, skip) in [
            (
                &[plastic][..],
                &[0, 0, 1, 1, 1, 1, 1][..],
                &[0, 0, 1, 1, 1, 1, 2][..],
            ),
            (
                &LAWS[..],
                &[-2, -1, -1, 0, 0, -1, 0, 0][..],
                &[-2, -1, -1, 0, 0, -1, 0, 1][..],
            ),
        ] {
            assert_eq!(spike[..spike.len() - 1], skip[..skip.len() - 1]);
            let prefix = &spike[..spike.len() - 1];
            let possible = read(laws, prefix, None).unwrap();
            assert!(possible.spike && possible.skip);
            assert!(!read(laws, prefix, Some(1)).unwrap().skip);
            assert!(!read(laws, prefix, Some(2)).unwrap().spike);
            assert!(
                read(laws, spike, None).unwrap().spike && !read(laws, spike, None).unwrap().skip
            );
            assert!(read(laws, skip, None).unwrap().skip && !read(laws, skip, None).unwrap().spike);
        }
        assert_eq!(read(&LAWS, &[0; 3], None), None);
        assert_eq!(
            read(&LAWS, &[0; 8], None),
            Some(Fits {
                normal: true,
                spike: false,
                skip: true
            })
        );
        assert_eq!(read(&LAWS, &[1, 1, 1, 100], Some(2)), Some(Fits::default()));
    }

    #[test]
    fn matches_complete_edited_tapes() {
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    let mut expected = BTreeMap::<[i16; 8], Fits>::new();
                    for law in LAWS {
                        let dense = tape(law, [x, y, z]).map(|v| i16::try_from(v).unwrap());
                        let clean: [i16; 8] = dense[..8].try_into().unwrap();
                        expected.entry(clean).or_default().normal = true;
                        for e in [-1, 1] {
                            let mut spike = clean;
                            spike[3] += e;
                            expected.entry(spike).or_default().spike = true;
                        }
                        let mut skip = clean;
                        skip[3..].copy_from_slice(&dense[4..]);
                        expected.entry(skip).or_default().skip = true;
                    }
                    for (samples, fits) in expected {
                        assert_eq!(read(&LAWS, &samples, None), Some(fits));
                    }
                }
            }
        }
    }
}
