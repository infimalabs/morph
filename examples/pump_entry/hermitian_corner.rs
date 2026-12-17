//! The binary Jordan product in the marked 2+1 chart of H₃(O).

use super::octonion::{Oct, mul, unit, unit_product};

#[path = "hermitian_corner/half_product.rs"]
mod half_product;

const SLOTS: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];

#[test]
fn seven_clock_turn_and_mirror() {
    use morph::ring::Heptagon;

    let mut hour = 1;
    let powers: [usize; 6] = core::array::from_fn(|_| {
        let now = hour;
        hour = hour * 3 % 7;
        now
    });
    assert_eq!(powers, [1, 3, 2, 6, 4, 5]);
    assert_eq!(hour, 1);
    assert_eq!((2_usize.pow(3) % 7, 3_usize.pow(2) % 7), (1, 2));

    // In the real cubic the phase square is the family's third turn.
    let x = Heptagon([0, 1, 0]);
    let double = |v: Heptagon| {
        v.checked_mul(v)
            .unwrap()
            .checked_sub(Heptagon([2, 0, 0]))
            .unwrap()
    };
    let y = double(x);
    assert_ne!(y, x);
    assert_eq!(double(double(y)), x);
    assert_eq!(
        y.checked_mul(Heptagon([1, 1, 0])),
        Some(Heptagon([-1, 0, 0]))
    );

    // Exponents of ζ, not binary vector labels. Test each translate of
    // (1,2,4) in the marked octonion table, including the orientation.
    let residues = [1, 2, 4];
    for n in 0..7 {
        let [a, b, c] = residues.map(|k| (k + n) % 7 + 1);
        assert_eq!(unit_product(a, b), (c, 1));
        assert_eq!(unit_product(b, a), (c, -1));
    }

    // A = ζ+ζ²+ζ⁴ and B = conjugate(A). In their product, every
    // nonzero exponent occurs once, so AB = 3 + (-1) = 2.
    let mut coeff = [0; 7];
    for i in residues {
        for j in residues {
            coeff[(i + 7 - j) % 7] += 1;
        }
    }
    assert_eq!(coeff, [3, 1, 1, 1, 1, 1, 1]);
}

/// The sixteen words of the eight-bit code that plastic's law x³ + x + 1
/// generates modulo two. Hour `t` is bit `t`; bit 7 is the parity bit.
fn plastic_code() -> [u16; 16] {
    std::array::from_fn(|message| {
        let word = (0..4)
            .filter(|i| message >> i & 1 == 1)
            .fold(0_u16, |word, i| word ^ (0b1011 << i));
        word | (word.count_ones() as u16 & 1) << 7
    })
}

/// The parities of a whole vector as a word: `i_t` at bit `t`, the unit at
/// bit 7.
fn parities(v: &Oct) -> u16 {
    (0..8).fold(0, |word, i| {
        word | (v[i].rem_euclid(2) as u16) << ((i + 7) % 8)
    })
}

/// The class modulo two of a member of Wilson's lattice `B` (§2), given
/// doubled: a whole vector whose parities are a word of the code. Bits 0–7
/// are that word and bits 8–11 tell apart the sixteen classes sharing it.
fn class(v: &Oct) -> u16 {
    let (code, word) = (plastic_code(), parities(v));
    assert!(code.contains(&word), "{v:?} is not in the lattice");
    // The code is its own dual, so the parities of the halved rest against
    // its four generators name that rest modulo the code.
    let rest = parities(&v.map(|x| x.div_euclid(2)));
    (0..4).fold(word, |class, j| {
        class | ((rest & code[1 << j]).count_ones() as u16 & 1) << (8 + j)
    })
}

/// The table's seven-turn: `i_t` to `i_{t+1}`, the unit fixed.
fn turn(v: &Oct) -> Oct {
    std::array::from_fn(|i| if i == 0 { v[0] } else { v[(i + 5) % 7 + 1] })
}

/// A law in the turn applied to a vector: `law[e]` copies of the vector
/// `e` hours on.
fn law_at_turn(law: &[i64], v: &Oct) -> Oct {
    let (mut sum, mut moved) = ([0; 8], *v);
    for &copies in law {
        for (total, x) in sum.iter_mut().zip(moved) {
            *total += copies * x;
        }
        moved = turn(&moved);
    }
    sum
}

type Half = std::collections::BTreeMap<u16, Oct>;

/// Wilson's `s = (−1 + i_0 + … + i_6)/2`, doubled.
const S: Oct = [-1, 1, 1, 1, 1, 1, 1, 1];

fn add(a: &Oct, b: &Oct) -> Oct {
    std::array::from_fn(|i| a[i] + b[i])
}

/// The product of two doubled octonions, doubled.
fn times(x: &Oct, y: &Oct) -> Oct {
    mul(x, y).map(|c| {
        assert_eq!(c % 2, 0);
        c / 2
    })
}

/// The 240 roots of `B`, doubled: squared length four, parities in the code.
fn code_roots() -> Vec<Oct> {
    let mut roots = Vec::with_capacity(240);
    for i in 0..8 {
        roots.extend([-2, 2].map(|sign| unit(i).map(|x| sign * x)));
    }
    for word in plastic_code().into_iter().filter(|w| w.count_ones() == 4) {
        for signs in 0..16 {
            let mut root = [0; 8];
            let mut support = word;
            for bit in 0..4 {
                // The real coordinate is bit seven.
                let i = (support.trailing_zeros() as usize + 1) % 8;
                root[i] = if signs & (1 << bit) == 0 { 1 } else { -1 };
                support &= support - 1;
            }
            roots.push(root);
        }
    }
    roots
}

/// One vector in each class modulo `2B` of the roots times `by`, on the
/// right or on the left.
fn half(roots: &[Oct], by: &Oct, left: bool) -> Half {
    let mut classes = Half::from([(0, [0; 8])]);
    for b in roots {
        let product = if left { times(by, b) } else { times(b, by) };
        classes.entry(class(&product)).or_insert(product);
    }
    classes
}

fn check_wilson_roots(roots: &[Oct]) {
    use std::collections::BTreeSet;

    let code = plastic_code();
    assert!(
        code.iter()
            .all(|a| code.iter().all(|b| (a & b).count_ones() % 2 == 0))
    );
    assert_eq!(roots.len(), 240);

    // s·conj(s) = 2.
    assert_eq!(times(&S, &conj(&S)), [4, 0, 0, 0, 0, 0, 0, 0]);
    // B·s is Wilson's L: its roots are ±i_t ± i_u and the halves of
    // ±1 ± i_0 ± … ± i_6 with an odd number of minus signs. And
    // (b·s)·conj(s) = 2b = (b·conj(s))·s, so L·conj(s) = 2B.
    let mut wilson = BTreeSet::new();
    for b in roots {
        assert_eq!(dot(b, b), 4);
        assert!(code.contains(&parities(b)));
        let l = times(b, &S);
        let minus = l.iter().filter(|&&c| c < 0).count();
        let halves = l.iter().all(|c| c.abs() == 1) && minus % 2 == 1;
        let pair = l.iter().filter(|&&c| c.abs() == 2).count() == 2 && dot(&l, &l) == 8;
        assert!(halves || pair, "{l:?}");
        assert_eq!(times(&l, &conj(&S)), b.map(|c| 2 * c));
        assert_eq!(times(&times(b, &conj(&S)), &S), b.map(|c| 2 * c));
        wilson.insert(l);
    }
    assert_eq!(wilson.len(), 240);
}

#[test]
fn the_seven_turn_reads_both_binary_clocks_on_the_octonion_halves() {
    use std::collections::BTreeSet;

    let roots = code_roots();
    check_wilson_roots(&roots);

    // One vector in each class of B·s and of B·conj(s) modulo 2B.
    let (first, second) = (half(&roots, &S, false), half(&roots, &conj(&S), false));
    assert_eq!((first.len(), second.len()), (16, 16));
    // Their sums are all 256 classes, so the halves meet in zero alone.
    let all: Half = first
        .values()
        .flat_map(|a| second.values().map(move |b| add(a, b)))
        .map(|v| (class(&v), v))
        .collect();
    assert_eq!(all.len(), 256);

    // The turn keeps each half, with one fixed class besides zero. The
    // first obeys plastic's law (x+1)(x³+x+1) and the second the heptagon's
    // (x+1)(x³+x²+1), lowest power first.
    let plastic_law: [i64; 5] = [1, 0, 1, 1, 1];
    let heptagon_law: [i64; 5] = [1, 1, 1, 0, 1];
    let dies = |law: &[i64], half: &Half| half.values().all(|v| class(&law_at_turn(law, v)) == 0);
    let kept = |half: &Half| half.values().all(|v| half.contains_key(&class(&turn(v))));
    let fixed = |half: &Half| half.iter().filter(|&(&c, v)| class(&turn(v)) == c).count();
    assert!(kept(&first) && kept(&second));
    assert!(dies(&plastic_law, &first) && !dies(&heptagon_law, &first));
    assert!(dies(&heptagon_law, &second) && !dies(&plastic_law, &second));
    assert_eq!((fixed(&first), fixed(&second), fixed(&all)), (2, 2, 4));
    // With s on the left the two laws change places.
    assert!(dies(&heptagon_law, &half(&roots, &S, true)));
    assert!(dies(&plastic_law, &half(&roots, &conj(&S), true)));

    // In the frame of the code: the code itself turns by the heptagon's law
    // and the whole vectors by plastic's. The second half meets every word
    // of the code once; the first holds only the empty and the full word.
    let code_dies = |law: &[i64]| all.values().all(|v| parities(&law_at_turn(law, v)) == 0);
    assert!(code_dies(&heptagon_law) && !code_dies(&plastic_law));
    let whole: Half = all
        .iter()
        .filter(|&(&c, _)| c & 0xff == 0)
        .map(|(&c, &v)| (c, v))
        .collect();
    assert_eq!(whole.len(), 16);
    assert!(dies(&plastic_law, &whole) && !dies(&heptagon_law, &whole));
    let words = |half: &Half| half.keys().map(|c| c & 0xff).collect::<BTreeSet<_>>();
    assert_eq!(words(&second).len(), 16);
    assert_eq!(words(&first), BTreeSet::from([0, 0xff]));
    assert_eq!(first.keys().filter(|&&c| whole.contains_key(&c)).count(), 8);

    check_rung_laws(&first, &second);

    // 120 classes hold a root. Each non-zero class of one half makes one
    // with exactly eight of the other's sixteen: 120 = 15·8, and the other
    // 135 = 15·8 + 15 non-zero classes hold none.
    let rooted: BTreeSet<u16> = roots.iter().map(class).collect();
    assert_eq!(rooted.len(), 120);
    for (&c, a) in &first {
        let partners = second
            .values()
            .filter(|b| rooted.contains(&class(&add(a, b))))
            .count();
        assert_eq!(partners, if c == 0 { 0 } else { 8 });
    }
}

fn check_rung_laws(first: &Half, second: &Half) {
    // The rank-eight rung law at the turn: every class of the first half
    // goes one hour on and every class of the second stays.
    let thirty: [i64; 9] = [1, 1, 0, -1, -1, -1, 0, 1, 1];
    assert!(
        first
            .values()
            .all(|v| class(&law_at_turn(&thirty, v)) == class(&turn(v)))
    );
    assert!(
        second
            .iter()
            .all(|(&c, v)| class(&law_at_turn(&thirty, v)) == c)
    );
    // In whole numbers on the seven-hour dial: x·E_8 = (1 + x)³ − Φ_7.
    let mut dial = [0; 7];
    for (e, c) in thirty.into_iter().enumerate() {
        dial[(e + 1) % 7] += c;
    }
    for (e, c) in [1, 3, 3, 1].into_iter().enumerate() {
        dial[e] -= c;
    }
    assert_eq!(dial, [-1; 7]);
    // Every rank, from (x − 1)E_n = x^(n−2)F + R: what the turn moves goes
    // one hour in the first half and n − 1 in the second, and the fixed
    // classes stay at even rank and vanish at odd, as unity reads 9 − n.
    for n in 3..=30_usize {
        let mut numerator = vec![0_i64; n + 2];
        for (i, c) in [-1, -1, 0, 1].into_iter().enumerate() {
            numerator[n - 2 + i] += c;
        }
        for (i, c) in [-1, 0, 1, 1].into_iter().enumerate() {
            numerator[i] += c;
        }
        let (mut rung, mut carry) = (vec![0; n + 1], 0);
        for i in (1..=n + 1).rev() {
            carry += numerator[i];
            rung[i - 1] = carry;
        }
        assert_eq!(carry + numerator[0], 0);
        if n == 8 {
            assert_eq!(rung, thirty);
        }
        for (half, hours) in [(first, 1), (second, (n - 1) % 7)] {
            for (&c, v) in half {
                let moving = add(v, &turn(v));
                let later = (0..hours).fold(moving, |w, _| turn(&w));
                assert_eq!(
                    class(&law_at_turn(&rung, &moving)),
                    class(&later),
                    "rank {n}"
                );
                if c != 0 && class(&turn(v)) == c {
                    let stays = if n % 2 == 0 { c } else { 0 };
                    assert_eq!(class(&law_at_turn(&rung, v)), stays, "rank {n}");
                }
            }
        }
    }
}

#[test]
fn wilsons_three_blocks_modulo_two_have_turyns_shape() {
    use std::collections::{BTreeMap, BTreeSet};

    let roots = code_roots();
    let (first, second) = (half(&roots, &S, false), half(&roots, &conj(&S), false));
    // The 256 classes of B modulo 2B, numbered, with their addition table.
    let all: Vec<Oct> = first
        .values()
        .flat_map(|u| second.values().map(move |a| add(a, u)))
        .collect();
    let number: BTreeMap<u16, usize> = all.iter().enumerate().map(|(i, v)| (class(v), i)).collect();
    assert_eq!(number.len(), 256);
    let plus: Vec<Vec<usize>> = all
        .iter()
        .map(|x| all.iter().map(|y| number[&class(&add(x, y))]).collect())
        .collect();
    let within =
        |half: &Half| -> Vec<bool> { all.iter().map(|v| half.contains_key(&class(v))).collect() };
    let (in_first, in_second) = (within(&first), within(&second));

    // Wilson §5, on B: the triples whose pair sums lie in B·conj(s) and
    // whose triple sum lies in B·s. Each test holds or fails for a whole
    // class, as 2B lies in both halves.
    let mut lattice = BTreeSet::new();
    for x in 0..256 {
        for y in (0..256).filter(|&y| in_second[plus[x][y]]) {
            for z in 0..256 {
                if in_second[plus[x][z]] && in_second[plus[y][z]] && in_first[plus[plus[x][y]][z]] {
                    lattice.insert([x, y, z]);
                }
            }
        }
    }
    // Turyn's shape: (a + u, b + u, a + b + u) with a and b in the half of
    // conj(s), where the turn obeys the heptagon's law, and u in the half
    // of s, where it obeys plastic's.
    let members = |within: &[bool]| (0..256).filter(|&i| within[i]).collect::<Vec<_>>();
    let mut shape = BTreeSet::new();
    for &a in &members(&in_second) {
        for &b in &members(&in_second) {
            for &u in &members(&in_first) {
                shape.insert([plus[a][u], plus[b][u], plus[plus[a][b]][u]]);
            }
        }
    }
    assert_eq!(shape.len(), 4096);
    assert_eq!(lattice, shape);
}

fn conj(a: &Oct) -> Oct {
    std::array::from_fn(|i| if i == 0 { a[i] } else { -a[i] })
}

fn dot(a: &Oct, b: &Oct) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[derive(Default, Debug, PartialEq, Eq)]
struct Hermitian {
    diag: [i64; 3],
    upper: [Oct; 3],
}

impl Hermitian {
    fn diagonal(diag: [i64; 3]) -> Self {
        Self {
            diag,
            ..Self::default()
        }
    }

    fn edge(slot: usize, value: Oct) -> Self {
        let mut matrix = Self::default();
        matrix.upper[slot] = value;
        matrix
    }

    // XY + YX, twice the Jordan product, keeps the witness integral. The
    // generated real span and all Peirce tests are unchanged by this scale.
    fn doubled_jordan(&self, rhs: &Self) -> Self {
        let [a, b, c] = &self.upper;
        let [u, v, w] = &rhs.upper;
        let mut diag = std::array::from_fn(|i| 2 * self.diag[i] * rhs.diag[i]);
        let cross = [
            (mul(b, &conj(w)), mul(v, &conj(c))),
            (mul(a, w), mul(u, c)),
            (mul(&conj(a), v), mul(&conj(u), b)),
        ];
        let upper = std::array::from_fn(|slot| {
            let (i, j) = SLOTS[slot];
            let inner = 2 * dot(&self.upper[slot], &rhs.upper[slot]);
            diag[i] += inner;
            diag[j] += inner;
            std::array::from_fn(|k| {
                (self.diag[i] + self.diag[j]) * rhs.upper[slot][k]
                    + (rhs.diag[i] + rhs.diag[j]) * self.upper[slot][k]
                    + cross[slot].0[k]
                    + cross[slot].1[k]
            })
        });
        Self { diag, upper }
    }

    fn in_corner(&self) -> bool {
        self.diag[2] == 0 && self.upper[1..] == [[0; 8]; 2]
    }
}

fn corner_basis() -> [Hermitian; 10] {
    std::array::from_fn(|i| match i {
        0 => Hermitian::diagonal([1, 0, 0]),
        1 => Hermitian::diagonal([0, 1, 0]),
        _ => Hermitian::edge(0, unit(i - 2)),
    })
}

// Certify dimensions by exhibiting mutually orthogonal nonzero vectors in
// disjoint marked slots, not by confusing number of products with rank.
fn generated_dimension(bridge: &Hermitian) -> usize {
    let basis = corner_basis();
    for x in &basis {
        for y in &basis {
            assert!(x.doubled_jordan(y).in_corner());
        }
    }
    assert_eq!(bridge.diag, [0; 3]);
    assert_eq!(bridge.upper[0], [0; 8]);
    let Some(slot) = (1..3).find(|&slot| bridge.upper[slot] != [0; 8]) else {
        return basis.len();
    };
    let seed = basis[slot - 1].doubled_jordan(bridge);
    assert_eq!(seed, Hermitian::edge(slot, bridge.upper[slot]));
    let other = 3 - slot;
    let transfer = |slot: usize, seed: &Hermitian| {
        let original = &seed.upper[3 - slot];
        let square = dot(original, original);
        assert!(square > 0);
        let images: [Hermitian; 8] = std::array::from_fn(|i| basis[i + 2].doubled_jordan(seed));
        for (i, x) in images.iter().enumerate() {
            assert_eq!(x, &Hermitian::edge(slot, x.upper[slot]));
            for (j, y) in images.iter().enumerate() {
                assert_eq!(
                    dot(&x.upper[slot], &y.upper[slot]),
                    if i == j { square } else { 0 }
                );
            }
        }
        images
    };
    let images = transfer(other, &seed);
    transfer(slot, &images[0]);
    let square = dot(&seed.upper[slot], &seed.upper[slot]);
    let mut third = [0; 3];
    third[slot - 1] = 2 * square;
    third[2] = 2 * square;
    assert_eq!(seed.doubled_jordan(&seed), Hermitian::diagonal(third));
    // Subtract the known corner diagonal to retain the third one.
    basis.len() + 8 + 8 + 1
}

#[test]
fn hermitian_corner_exposes_the_diagonal_that_the_traceless_view_discards() {
    let local_unit = Hermitian::diagonal([1, 1, 0]);
    let twice_local_unit = Hermitian::diagonal([2, 2, 0]);
    for i in 0..8 {
        let x = Hermitian::edge(0, unit(i));
        assert_eq!(x.doubled_jordan(&x), twice_local_unit);
        assert_eq!(
            local_unit.doubled_jordan(&x),
            Hermitian::edge(0, std::array::from_fn(|k| 2 * i64::from(i == k)))
        );
    }
    let traceless_diagonal = Hermitian::diagonal([1, -1, 0]);
    assert_eq!(
        traceless_diagonal.doubled_jordan(&traceless_diagonal),
        twice_local_unit
    );
    assert_eq!(local_unit.doubled_jordan(&local_unit), twice_local_unit);
    let bridge = Hermitian::edge(1, unit(0));
    let far = Hermitian::diagonal([0, 0, 1]);
    assert_eq!(local_unit.doubled_jordan(&bridge), bridge);
    assert_eq!(local_unit.doubled_jordan(&far), Hermitian::default());
    assert_eq!(
        Hermitian::diagonal([1, 1, 1]).doubled_jordan(&far),
        Hermitian::diagonal([0, 0, 2])
    );
    assert_eq!(mul(&unit(1), &unit(2)), unit(4)); // Wilson's i_0 i_1 = i_3.
    println!(
        "Dimensions: off-diagonal 8, traceless corner 9, closed corner 10; a unit edge squares to diag(1, 1, 0)."
    );
}

#[test]
fn hermitian_corner_one_pure_bridge_generates_the_third_diagonal_and_both_ports() {
    let zero = generated_dimension(&Hermitian::default());
    assert_eq!(zero, 10);
    for bridge in [
        Hermitian::edge(1, [1, 2, 0, -1, 0, 0, 0, 0]),
        Hermitian::edge(2, unit(3)),
        Hermitian {
            diag: [0; 3],
            upper: [[0; 8], unit(1), unit(2)],
        },
    ] {
        assert_eq!(generated_dimension(&bridge), 27);
    }
    println!("Generated real dimension: zero bridge {zero}, every tested nonzero pure bridge 27.");
}

fn slice_element(t: i64, opposite: i64, u: Oct) -> Hermitian {
    Hermitian {
        diag: [t, opposite * t, 0],
        upper: [u, [0; 8], [0; 8]],
    }
}

/// The common-diagonal slice tE + X₁₂(u).
fn common(t: i64, u: Oct) -> Hermitian {
    slice_element(t, 1, u)
}

/// The traceless slice tD + X₁₂(u), with D = E₁₁ - E₂₂.
fn traceless(t: i64, u: Oct) -> Hermitian {
    slice_element(t, -1, u)
}

fn slice_basis(make: fn(i64, Oct) -> Hermitian) -> [Hermitian; 9] {
    std::array::from_fn(|i| match i {
        0 => make(1, [0; 8]),
        _ => make(0, unit(i - 1)),
    })
}

/// Twice the trace form tr(a∘b), from the doubled product.
fn trace_form(a: &Hermitian, b: &Hermitian) -> i64 {
    a.doubled_jordan(b).diag.iter().sum()
}

/// Two exact witnesses with every octonion coordinate in play.
const WITNESSES: [(i64, Oct); 2] = [
    (3, [1, 2, 0, -1, 0, 3, 0, 1]),
    (-2, [0, -1, 2, 0, 1, 0, -2, 1]),
];

/// A quarter-turn in the plane of i₀ and i₁ that fixes the octonion unit.
fn quarter_turn(u: &Oct) -> Oct {
    let mut out = *u;
    (out[1], out[2]) = (-u[2], u[1]);
    out
}

/// A slice basis followed by the witnesses.
fn samples(make: fn(i64, Oct) -> Hermitian) -> Vec<Hermitian> {
    let witnesses = WITNESSES.map(|(t, u)| make(t, u));
    slice_basis(make).into_iter().chain(witnesses).collect()
}

#[test]
fn hermitian_corner_common_diagonal_slice_closes_while_the_traceless_slice_needs_its_unit() {
    let local_unit = Hermitian::diagonal([1, 1, 0]);
    let (closed, open) = (samples(common), samples(traceless));
    let parts = |a: &Hermitian| (a.diag[0], a.upper[0]);
    let mut unit_line = 0;
    for (slice, closes) in [(&closed, true), (&open, false)] {
        let make: fn(i64, Oct) -> Hermitian = if closes { common } else { traceless };
        for a in slice {
            let (s, u) = parts(a);
            assert_eq!(local_unit.doubled_jordan(a), make(2 * s, u.map(|x| 2 * x)));
            for b in slice {
                let (t, v) = parts(b);
                let scalar = 2 * (s * t + dot(&u, &v));
                let product = a.doubled_jordan(b);
                if closes {
                    // Polarized spin-factor product: (s, u)(t, v) = (st + <u, v>, sv + tu).
                    let vector = std::array::from_fn(|k| 2 * (s * v[k] + t * u[k]));
                    assert_eq!(product, common(scalar, vector));
                } else {
                    // D∘X₁₂(u) = 0, so every product is a multiple of the unit.
                    assert_eq!(product, Hermitian::diagonal([scalar, scalar, 0]));
                    unit_line += usize::from(scalar != 0);
                }
                assert_eq!(trace_form(a, b), 2 * scalar);
            }
        }
    }
    // A nonzero product leaves the traceless slice: its diagonal is not opposite.
    assert!(unit_line > 0);
    assert_eq!(closed[0], local_unit);
    println!(
        "Common diagonal: 9 coordinates, closed spin factor with unit diag(1, 1, 0). Traceless: 9 coordinates, {unit_line} sampled nonzero products all on the unit line; closing needs 1 more."
    );
}

#[test]
fn hermitian_corner_rotations_of_the_spin_factor_ignore_octonion_multiplication() {
    let lift = |a: &Hermitian| Hermitian {
        diag: a.diag,
        upper: [quarter_turn(&a.upper[0]), [0; 8], [0; 8]],
    };
    let closed = samples(common);
    let local_unit = Hermitian::diagonal([1, 1, 0]);
    assert_eq!(lift(&local_unit), local_unit);
    for a in &closed {
        let (t, u) = (a.diag[0], a.upper[0]);
        assert_eq!(trace_form(a, a), 4 * (t * t + dot(&u, &u)));
        assert!(*a == Hermitian::default() || trace_form(a, a) > 0);
        for b in &closed {
            assert_eq!(lift(a).doubled_jordan(&lift(b)), lift(&a.doubled_jordan(b)));
            assert_eq!(trace_form(&lift(a), &lift(b)), trace_form(a, b));
        }
    }
    let moved = (0..8)
        .flat_map(|i| (0..8).map(move |j| (i, j)))
        .filter(|&(i, j)| {
            let (x, y) = (unit(i), unit(j));
            mul(&quarter_turn(&x), &quarter_turn(&y)) != quarter_turn(&mul(&x, &y))
        })
        .count();
    assert!(moved > 0);

    // On the traceless slice no coordinate is a unit: exchanging D with the
    // real octonion coordinate keeps every product. The same exchange of E on
    // the closed slice does not.
    let exchange = |a: &Hermitian, opposite: i64| {
        let mut u = a.upper[0];
        let t = std::mem::replace(&mut u[0], a.diag[0]);
        slice_element(-t, opposite, u)
    };
    let open = slice_basis(traceless);
    for a in &open {
        for b in &open {
            assert_eq!(
                exchange(a, -1).doubled_jordan(&exchange(b, -1)),
                a.doubled_jordan(b)
            );
        }
    }
    let swapped = exchange(&local_unit, 1);
    assert_ne!(
        swapped.doubled_jordan(&swapped),
        exchange(&local_unit.doubled_jordan(&local_unit), 1)
    );
    println!(
        "Quarter-turn of i0, i1: preserves the spin-factor product and trace form on 11x11 samples, moves {moved} of 64 octonion unit products."
    );
}

#[test]
fn hermitian_corner_a_shear_along_the_unit_is_not_a_positive_form_action() {
    // Fix E and every upper coordinate, and move along E by the i₀ coordinate,
    // as the rank-nine trace shear moves along I by a functional of the rest.
    let shear = |a: &Hermitian, m: i64| common(a.diag[0] + m * a.upper[0][1], a.upper[0]);
    let local_unit = Hermitian::diagonal([1, 1, 0]);
    let x = common(0, unit(1));
    let norms: Vec<i64> = (0..4)
        .map(|m| trace_form(&shear(&x, m), &shear(&x, m)) / 2)
        .collect();
    assert_eq!(shear(&local_unit, 3), local_unit);
    assert_eq!(norms, [2, 4, 10, 20]); // tr = 2(1 + m²)
    let square = x.doubled_jordan(&x);
    assert_eq!(shear(&square, 1), square);
    assert_ne!(shear(&x, 1).doubled_jordan(&shear(&x, 1)), square);
    println!(
        "Unit shear: fixes E and X12(i0)'s coordinates; tr square over m = 0..3 is {norms:?}."
    );
}

/// Dimension of the derivations of a bilinear product on `n` basis vectors:
/// the kernel of D(xy) = D(x)y + xD(y) over every basis pair, by exact rank.
fn derivation_dimension(n: usize, product: impl Fn(usize, usize) -> Vec<i64>) -> usize {
    let mut rows = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let ij = product(i, j);
            let (left, right): (Vec<_>, Vec<_>) =
                (0..n).map(|r| (product(r, j), product(i, r))).unzip();
            for m in 0..n {
                // Unknown D[m][k] sits at m * n + k: D(e_k) = sum_m D[m][k] e_m.
                let mut row = vec![0i64; n * n];
                for (k, &c) in ij.iter().enumerate() {
                    row[m * n + k] += c;
                }
                for r in 0..n {
                    row[r * n + i] -= left[r][m];
                    row[r * n + j] -= right[r][m];
                }
                rows.push(row);
            }
        }
    }
    n * n
        - morph::experimental::bridge::smith(n * n, &rows)
            .unwrap()
            .rank()
}

#[test]
fn hermitian_corner_octonion_product_has_fewer_symmetries_than_its_spin_factors() {
    let octonion = derivation_dimension(8, |i, j| mul(&unit(i), &unit(j)).to_vec());
    let slice = slice_basis(common);
    let spin8 = derivation_dimension(9, |i, j| {
        let p = slice[i].doubled_jordan(&slice[j]);
        std::iter::once(p.diag[0]).chain(p.upper[0]).collect()
    });
    let corner = corner_basis();
    let spin9 = derivation_dimension(10, |i, j| {
        let p = corner[i].doubled_jordan(&corner[j]);
        assert!(p.in_corner());
        p.diag[..2].iter().copied().chain(p.upper[0]).collect()
    });
    // G₂ = Der(O); so(8) and so(9) are the derivations of the two spin factors.
    assert_eq!((octonion, spin8, spin9), (14, 28, 36));
    println!(
        "Derivations: octonion product {octonion} (G2), common-diagonal slice {spin8} (so(8)), ten-axis corner {spin9} (so(9))."
    );
}

#[test]
fn octonion_left_multiplications_are_seven_anticommuting_clifford_generators() {
    let left = |a: usize, x: &Oct| mul(&unit(a), x);
    let pseudoscalar = |x: &Oct| (1..8).rev().fold(*x, |y, a| left(a, &y));
    let basis: [Oct; 8] = std::array::from_fn(unit);
    for x in &basis {
        for a in 1..8 {
            for b in 1..8 {
                let sum: Oct =
                    std::array::from_fn(|k| left(a, &left(b, x))[k] + left(b, &left(a, x))[k]);
                let expected = if a == b { x.map(|v| -2 * v) } else { [0; 8] };
                assert_eq!(sum, expected);
            }
        }
    }
    // Their ordered product is central with square one. A single sign on all
    // eight axes puts them in one simple summand M₈(R) of Cl₇, whose only
    // eight-axis module is irreducible.
    let sign = pseudoscalar(&basis[0])[0];
    for x in &basis {
        assert_eq!(pseudoscalar(x), x.map(|v| sign * v));
    }
    println!("Left octonion units: 7 generators of Cl7 on 8 axes; L1...L7 = {sign} I.");
}
