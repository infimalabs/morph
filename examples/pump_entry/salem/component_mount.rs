//! Two driven companions and a fixed seam. A chart moves every port; a remount does not.
use super::{Poly, apply, characteristic, det, product};
use crate::companion::tick;

type Matrix = Vec<Poly>;
type Read = [i128; 3]; // sender position, receiver position, receiver velocity
const SEED: [i128; 4] = [1, 0, 1, 2];
const DRIVE: [i128; 8] = [1, 0, -1, 0, 0, 0, 0, 0];
const GOLD: [i128; 3] = [-1, -1, 1];
const UNITY: [i128; 3] = [1, -2, 1];

struct Mount {
    map: Matrix,
    inv: Matrix,
}
impl Mount {
    fn new(map: Matrix) -> Self {
        let d = det(map.clone());
        assert_eq!(d.abs(), 1);
        let inv = vec![
            vec![map[1][1] / d, -map[0][1] / d],
            vec![-map[1][0] / d, map[0][0] / d],
        ];
        Self { map, inv }
    }
}

fn mounts() -> [Mount; 5] {
    let id = vec![vec![1, 0], vec![0, 1]];
    let f = vec![vec![-1, 0], vec![0, 1]];
    let h = vec![vec![2, 1], vec![1, 1]];
    let fh = product(&f, &h);
    let hf = product(&h, &f);
    [id, f, h, fh, hf].map(Mount::new)
}

fn lift(m: &[Poly]) -> Matrix {
    vec![
        vec![m[0][0], m[0][1], 0, 0],
        vec![m[1][0], m[1][1], 0, 0],
        vec![0, 0, 1, 0],
        vec![0, 0, 0, 1],
    ]
}

#[derive(Clone)]
struct Branch {
    next: Matrix,
    input: Poly,
    read: Matrix,
    state: Poly,
}
impl Branch {
    fn new(s: &Mount, gain: i128, passive: bool) -> Self {
        let native = vec![
            vec![0, 1, 0, 0],
            vec![1, 1, 0, 0],
            vec![gain, 0, 0, 1],
            vec![gain, 0, -1, 2],
        ];
        let input = vec![0, 1, 0, 1];
        let read = vec![vec![1, 0, 0, 0], vec![0, 0, 1, 0], vec![0, 0, -1, 1]];
        let (p, q) = (lift(&s.map), lift(&s.inv));
        let mut next = product(&p, &product(&native, &q));
        if passive {
            Self {
                next,
                input: apply(&p, &input),
                read: product(&read, &q),
                state: apply(&p, &SEED),
            }
        } else {
            // Only the sender's internal update is remounted. Keep the seam,
            // source, detector and initial physical preparation in world units.
            next[2..].clone_from_slice(&native[2..]);
            Self {
                next,
                input,
                read,
                state: SEED.to_vec(),
            }
        }
    }
    fn advance(&mut self, drive: i128) {
        self.state = apply(&self.next, &self.state);
        for (v, b) in self.state.iter_mut().zip(&self.input) {
            *v += drive * b;
        }
    }
    fn reading(&self) -> Read {
        apply(&self.read, &self.state).try_into().unwrap()
    }
}

// Independently evolve the two physical sections. The input and receiving
// seam see the world sender, not the sender's private chart.
fn observations(s: &Mount, gain: i128) -> [Read; 9] {
    let [mut x, mut y, mut c, mut d] = SEED;
    std::array::from_fn(|t| {
        let read = [x, c, d - c];
        if let Some(&v) = DRIVE.get(t) {
            let a = apply(&s.map, &tick(&GOLD, apply(&s.inv, &[x, y])));
            let b = tick(&UNITY, [c, d]);
            (x, y, c, d) = (a[0], a[1] + v, b[0] + gain * x, b[1] + gain * x + v);
        }
        read
    })
}

// Issue from the paid prefix. The final target is scored but never used to
// select a branch. A reduced port changes the *observation right*, not the plant.
fn predict<const N: usize>(
    mut bank: Vec<Branch>,
    rows: &[Read; 9],
    port: impl Fn(Read) -> [i128; N],
) -> (usize, usize) {
    let mut issues = 0;
    for (&receipt, &v) in rows.iter().zip(&DRIVE) {
        issues += bank.len();
        bank.retain_mut(|b| {
            if port(b.reading()) != port(receipt) {
                return false;
            }
            b.advance(v);
            true
        });
    }
    assert!(!bank.is_empty());
    let predicted = port(bank[0].reading());
    assert!(bank.iter().skip(1).all(|b| port(b.reading()) == predicted));
    assert_eq!(predicted, port(rows[8]));
    (bank.len(), issues + bank.len())
}

#[test]
fn component_mount_order_and_blind_ports() {
    let ms = mounts();
    for gain in [1, 0] {
        let base = observations(&ms[0], gain);
        let bank: Vec<_> = ms.iter().map(|s| Branch::new(s, gain, false)).collect();
        assert_ne!(bank[3].next, bank[4].next);
        assert_eq!(bank[1].next, bank[4].next); // H commutes with FGF⁻¹
        let mut passive: Vec<_> = ms.iter().map(|s| Branch::new(s, gain, true)).collect();
        for (i, s) in ms.iter().enumerate() {
            assert_eq!(characteristic(&bank[i].next), vec![-1, 1, 2, -3, 1]);
            let rows = observations(s, gain);
            let mut frozen = bank[i].clone();
            for t in 0..rows.len() {
                assert_eq!(passive[i].reading(), base[t]);
                assert_eq!(frozen.reading(), rows[t]);
                if let Some(&v) = DRIVE.get(t) {
                    passive[i].advance(v);
                    frozen.advance(v);
                }
            }
            let first = rows.iter().zip(&base).position(|(a, b)| a != b);
            let receiver = rows.iter().zip(&base).position(|(a, b)| a[1] != b[1]);
            assert_eq!(first, [None, Some(2), Some(1), Some(1), Some(2)][i]);
            assert_eq!(
                receiver,
                if gain == 0 {
                    None
                } else {
                    [None, Some(3), Some(2), Some(2), Some(3)][i]
                }
            );
            let (survivors, issues) = predict(bank.clone(), &rows, |r| r);
            assert_eq!(survivors, [1, 2, 1, 1, 2][i]);
            assert_eq!(predict(bank.clone(), &rows, |r| [r[2]]), (5, 45));
            println!(
                "seam={gain} mount={}: first joint/receiver={first:?}/{receiver:?}, held-out={:?}, survivors={survivors}, branch issues={issues}; blind rate: 5 survivors, 45 issues",
                ["I", "F", "H", "FH", "HF"][i],
                rows[8]
            );
        }
    }
}
