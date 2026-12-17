//! Directed root moves between the Hopf fibres of Wilson's L, and the common
//! block moves that keep both glue conditions.
use super::bridge::{gamma, phi, right, root};
use super::{Basis, Oct, add, basis, contains, dot, sublattices, wilson_roots};
use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

const LABELS: [i32; 10] = [-7, -6, -5, -4, -3, 3, 4, 5, 6, 7];

/// A linear map known by the images of eight independent roots.
type Key = [u8; 8];

fn neg(x: Oct) -> Oct {
    x.map(|a| -a)
}

fn halve(x: Oct) -> Oct {
    x.map(|a| {
        assert_eq!(a % 2, 0);
        a / 2
    })
}

/// Γ_w for a signed label among ±3, …, ±7.
fn axis(w: i32, x: Oct) -> Oct {
    let y = gamma(w.unsigned_abs() as usize, x);
    if w < 0 { neg(y) } else { y }
}

/// U_wd = (I − A)(I + Γ_d Γ_w)/2.
fn lift(w: i32, d: i32, x: Oct) -> Oct {
    let y = add(&x, &axis(d, axis(w, x)));
    halve(add(&y, &neg(right(1, y))))
}

/// The signed axis that is the Hopf image of `x`.
fn label(x: &Oct) -> i32 {
    let mut found = None;
    for i in 3..=7 {
        let z = dot(x, &gamma(i, *x));
        if z != 0 {
            assert_eq!(z.abs(), dot(x, x));
            assert!(found.replace(i as i32 * z.signum() as i32).is_none());
        }
    }
    found.unwrap()
}

/// x, Ax, Bx, Jx.
fn quaternion_frame(x: Oct) -> [Oct; 4] {
    [x, right(1, x), right(2, x), right(1, right(2, x))]
}

/// (R₃ − R₄)(R₄ − R_j)/2 in Wilson's difference notation.
fn wilson(j: usize, x: Oct) -> Oct {
    let y = add(&right(4, x), &neg(right(j, x)));
    halve(add(&right(3, y), &neg(right(4, y))))
}

struct Roots {
    all: Vec<Oct>,
    index: HashMap<Oct, u8>,
}

impl Roots {
    fn new() -> Self {
        let all = wilson_roots();
        let index = (0..).zip(&all).map(|(i, &x)| (x, i)).collect();
        Self { all, index }
    }

    fn of(&self, x: &Oct) -> u8 {
        self.index[x]
    }

    fn permutation(&self, f: impl Fn(Oct) -> Oct) -> Vec<u8> {
        self.all.iter().map(|&x| self.of(&f(x))).collect()
    }

    fn fibre(&self, w: i32) -> Vec<Oct> {
        self.all.iter().copied().filter(|x| label(x) == w).collect()
    }

    /// Orthogonal quaternion frames of the first roots over e₄ and −e₄.
    fn frame(&self) -> Key {
        let [p, q] = [4, -4].map(|w| quaternion_frame(self.fibre(w)[0]));
        let frame = [p, q].concat();
        for (i, x) in frame.iter().enumerate() {
            assert!(frame[..i].iter().all(|y| dot(x, y) == 0));
        }
        std::array::from_fn(|k| self.of(&frame[k]))
    }

    fn moves(&self) -> HashMap<(i32, i32), Vec<u8>> {
        let pairs = LABELS.into_iter().flat_map(|w| LABELS.map(|d| (w, d)));
        pairs
            .filter(|(w, d)| w.abs() != d.abs())
            .map(|(w, d)| ((w, d), self.permutation(|x| lift(w, d, x))))
            .collect()
    }
}

fn after(g: &[u8], key: Key) -> Key {
    key.map(|i| g[usize::from(i)])
}

fn closure(start: Key, generators: &[Vec<u8>]) -> HashSet<Key> {
    let mut seen = HashSet::from([start]);
    let mut todo = vec![start];
    while let Some(key) = todo.pop() {
        for g in generators {
            let next = after(g, key);
            if seen.insert(next) {
                todo.push(next);
            }
        }
    }
    seen
}

#[test]
fn six_nearest_roots_and_one_signed_choice_per_transverse_label() {
    let l = basis();
    let roots = Roots::new();
    assert_eq!(roots.all.len(), 240);
    let fibres: HashMap<i32, Vec<Oct>> = LABELS.map(|w| (w, roots.fibre(w))).into();
    assert!(fibres.values().all(|over| over.len() == 24));
    for &x in &roots.all {
        assert!(dot(&x, &x) == 8 && contains(&l, 1, &x));
        let w = label(&x);
        let first = neg(right(1, x));
        for d in LABELS.into_iter().filter(|d| d.abs() != w.abs()) {
            // The continuous optimum over d is a lattice vector, not a root.
            let balanced = add(&x, &axis(d, x));
            assert!(dot(&balanced, &balanced) == 16 && contains(&l, 1, &balanced));
            assert_eq!(label(&balanced), d);
            let over = &fibres[&d];
            assert_eq!(over.iter().map(|y| dot(&x, y)).max(), Some(4));
            let nearest: BTreeSet<Oct> = over.iter().copied().filter(|y| dot(&x, y) == 4).collect();
            let six: BTreeSet<Oct> = quaternion_frame(balanced)[1..]
                .iter()
                .flat_map(|t| [add(&balanced, t), add(&balanced, &neg(*t))].map(halve))
                .collect();
            assert_eq!(six.len(), 6);
            assert_eq!(nearest, six);
            let signed: Vec<Oct> = six.into_iter().filter(|y| dot(&first, y) == 4).collect();
            assert_eq!(signed, [lift(w, d, x)]);
        }
    }
}

#[test]
fn directed_moves_return_turned_and_depend_on_order() {
    let [_, a, b] = sublattices();
    let roots = Roots::new();
    let moves = roots.moves();
    let units: Basis = std::array::from_fn(|i| std::array::from_fn(|j| 2 * i64::from(i == j)));
    for &(w, d) in moves.keys() {
        for x in units {
            let y = lift(w, d, x);
            assert!(
                units
                    .iter()
                    .all(|&z| dot(&y, &lift(w, d, z)) == dot(&x, &z))
            );
            assert_eq!(lift(w, d, axis(w, x)), axis(d, y));
            assert_eq!(lift(d, w, y), neg(right(1, x)));
        }
        assert!(b.iter().all(|&x| contains(&b, 2, &lift(w, d, x))));
        assert!(!a.iter().all(|&x| contains(&a, 2, &lift(w, d, x))));
    }

    // Two loops over e₄ from e₀ − e₁, in both orders.
    let walk = |path: [i32; 3], mut x: Oct| {
        let mut w = 4;
        for d in path {
            x = lift(w, d, x);
            w = d;
        }
        x
    };
    let x = [2, -2, 0, 0, 0, 0, 0, 0];
    let (p, q) = ([3, 5, 4], [3, 6, 4]);
    assert_eq!(label(&x), 4);
    assert_eq!(walk(q, walk(p, x)), [0, 2, 0, 0, 2, 0, 0, 0]);
    assert_eq!(walk(p, walk(q, x)), [2, 0, 0, 0, 2, 0, 0, 0]);

    let start = roots.frame();
    let adjacent: Vec<Vec<u8>> = (3..7).map(|i| moves[&(i, i + 1)].clone()).collect();
    let group = closure(start, &adjacent);
    assert_eq!(group.len(), 7680);
    assert!(moves.values().all(|g| group.contains(&after(g, start))));

    // Follow the current label: every element has exactly one.
    let mut current = HashMap::from([(start, 4)]);
    let mut todo = vec![start];
    while let Some(key) = todo.pop() {
        let w = current[&key];
        for (&(_, d), g) in moves.iter().filter(|&(&(from, _), _)| from == w) {
            let next = after(g, key);
            match current.entry(next) {
                Entry::Vacant(slot) => {
                    slot.insert(d);
                    todo.push(next);
                }
                Entry::Occupied(slot) => assert_eq!(*slot.get(), d),
            }
        }
    }
    assert_eq!(current.len(), group.len());

    // Over e₄ the frame is orthogonal with squared length 8, so each root
    // there is (1/2)Σ ⟨r, f_k⟩/4 f_k.
    let over = roots.fibre(4);
    let frame = quaternion_frame(over[0]);
    let act = |key: Key| -> Vec<u8> {
        let image = |r: &Oct| {
            frame.iter().zip(key).fold([0; 8], |y, (f, k)| {
                let c = dot(r, f) / 4;
                add(&y, &roots.all[usize::from(k)].map(|v| c * v))
            })
        };
        over.iter().map(|r| roots.of(&halve(image(r)))).collect()
    };
    let returns: Vec<Key> = current
        .iter()
        .filter(|&(_, &w)| w == 4)
        .map(|(&k, _)| k)
        .collect();
    assert_eq!(returns.len(), 768);
    let permutations: HashSet<Vec<u8>> = returns.into_iter().map(act).collect();
    assert_eq!(permutations.len(), 96);
    assert_eq!(
        permutations
            .iter()
            .map(|p| p[0])
            .collect::<HashSet<_>>()
            .len(),
        24
    );
}

#[test]
fn common_glue_symmetries_leave_golden_up_to_exchange() {
    let [l, a, b] = sublattices();
    let roots = Roots::new();
    let moves = roots.moves();

    // L is unimodular, so pairings with its basis name each class modulo 2L.
    let class = |x: &Oct| -> u8 {
        l.iter().zip(0..).fold(0, |c, (y, k)| {
            let t = dot(x, y);
            assert_eq!(t % 4, 0);
            c | (u8::from((t / 4).rem_euclid(2) == 1) << k)
        })
    };
    let span = |vectors: &[Oct]| -> BTreeMap<u8, Oct> {
        let mut reps = BTreeMap::from([(0, [0; 8])]);
        for v in vectors {
            let c = class(v);
            for (k, r) in reps.clone() {
                reps.entry(k ^ c).or_insert(add(&r, v));
            }
        }
        reps
    };
    let classes = |vectors: &[Oct]| span(vectors).into_keys().collect::<BTreeSet<u8>>();
    let (ls, lsbar) = (classes(&a), classes(&b));
    assert_eq!(ls.intersection(&lsbar).count(), 1);

    let adjacent: Vec<(i32, i32)> = (3..7).map(|i| (i, i + 1)).collect();
    let mut orbit = HashMap::from([(ls.clone(), a.to_vec())]);
    let mut todo = vec![a.to_vec()];
    while let Some(vectors) = todo.pop() {
        for &(w, d) in &adjacent {
            let image: Vec<Oct> = vectors.iter().map(|&x| lift(w, d, x)).collect();
            if let Entry::Vacant(slot) = orbit.entry(classes(&image)) {
                slot.insert(image.clone());
                todo.push(image);
            }
        }
    }
    assert_eq!(orbit.len(), 64);
    // Each image is a totally singular complement of Ls̄/2L for |x|²/2 mod 2.
    let mut shared = [0; 3];
    for (key, vectors) in &orbit {
        assert_eq!(key.len(), 16);
        assert!(span(vectors).values().all(|r| dot(r, r) % 16 == 0));
        assert_eq!(key.intersection(&lsbar).count(), 1);
        shared[[16, 4, 1]
            .iter()
            .position(|&n| n == key.intersection(&ls).count())
            .unwrap()] += 1;
    }
    assert_eq!(shared, [1, 35, 28]);

    let start = roots.frame();
    let generators: Vec<Vec<u8>> = adjacent.iter().map(|k| moves[k].clone()).collect();
    let group = closure(start, &generators);
    assert_eq!(group.len() / orbit.len(), 120);
    let symmetries: Vec<Vec<u8>> = (5..=7)
        .map(|j| roots.permutation(|x| wilson(j, x)))
        .collect();
    let common = closure(start, &symmetries);
    assert_eq!(common.len(), 120);
    assert!(common.is_subset(&group));
    // The doubled root 2(e₇ − e₀) represents 1. Its image gives the
    // right multiplier, including its sign, in the icosian root chart.
    let one = [-2, 0, 0, 0, 0, 0, 0, 2];
    let coordinates = l.map(root);
    for j in 5..=7 {
        for (lattice, scale) in [(&l, 1), (&a, 2), (&b, 2)] {
            assert!(
                lattice
                    .iter()
                    .all(|&x| contains(lattice, scale, &wilson(j, x)))
            );
        }
        let u = root(wilson(j, one));
        assert_eq!(u.norm().0, [1, 0]);
        let mut wrong_hand_differs = false;
        for (x, &q) in l.into_iter().zip(&coordinates) {
            let image = root(wilson(j, x));
            assert_eq!(image, q.checked_mul(u).unwrap());
            wrong_hand_differs |= image != u.checked_mul(q).unwrap();
        }
        assert!(wrong_hand_differs);
    }

    for x in l {
        assert!((5..=7).all(|j| wilson(j, phi(x)) == phi(wilson(j, x))));
        assert!(l.iter().all(|&y| dot(&phi(x), &y) == dot(&x, &phi(y))));
    }
    // aI + bΦ on e₀ − e₁ has zero coordinates, so a + b and b are integers.
    assert_eq!(phi([2, -2, 0, 0, 0, 0, 0, 0]), [2, -2, 0, 0, 0, 0, 2, -2]);
}
