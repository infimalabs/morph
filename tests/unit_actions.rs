//! Three simultaneous coefficient triples, with no exponents or multiplication
//! table given to the fit. All arithmetic below is for these small fixtures.
//! See docs/research/phase/flat/fields.md, “Three places per row”.
//! A fit predicts a change of coordinates, not the origin of the signals.
//! Order three does not identify a field, and a common cyclic prefix alone
//! cannot distinguish an instantaneous change of reading from a delayed copy.
use morph::determinant_in_place;
use morph::ring::{Heptagon, Plastic};

type Word = [i128; 3];
type Row = [Word; 3];
const BASIS: Row = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

#[derive(Debug, Eq, PartialEq)]
enum Failure {
    Insufficient,
    NotIntegral,
    Changed,
}

#[derive(Debug, Eq, PartialEq)]
struct Map([Word; 3]);

impl Map {
    fn apply(&self, word: Word) -> Word {
        self.0
            .map(|row| row.into_iter().zip(word).map(|(a, b)| a * b).sum())
    }

    fn cycles(&self) -> bool {
        self.0 != BASIS
            && BASIS
                .iter()
                .all(|&x| self.apply(self.apply(self.apply(x))) == x)
    }

    fn predict(&self, x: Word) -> Row {
        let y = self.apply(x);
        [x, y, self.apply(y)]
    }
}

// Fit only port 0 -> port 1. Three independent inputs uniquely fix a
// rational map. Cramer's numerators must divide exactly before we use it.
fn fit(rows: &[Row]) -> Result<Map, Failure> {
    for (i, a) in rows.iter().enumerate() {
        for (j, b) in rows[..i].iter().enumerate() {
            for c in &rows[..j] {
                let samples = [a, b, c];
                let inputs = samples.map(|row| row[0]);
                let mut scratch = inputs;
                let d = determinant_in_place(&mut scratch).unwrap();
                if d == 0 {
                    continue;
                }
                let mut map = Map([[0; 3]; 3]);
                for (output, row) in map.0.iter_mut().enumerate() {
                    for (input, coefficient) in row.iter_mut().enumerate() {
                        let mut system = inputs;
                        for (equation, sample) in system.iter_mut().zip(samples) {
                            equation[input] = sample[1][output];
                        }
                        let n = determinant_in_place(&mut system).unwrap();
                        if n % d != 0 {
                            return Err(Failure::NotIntegral);
                        }
                        *coefficient = n / d;
                    }
                }
                if rows.iter().all(|r| map.apply(r[0]) == r[1]) {
                    return Ok(map);
                }
                return Err(Failure::Changed);
            }
        }
    }
    Err(Failure::Insufficient)
}

fn product(x: Word, y: Word) -> Word {
    Heptagon(x).checked_mul(Heptagon(y)).unwrap().0
}

// This additional experiment requires access to the product operation in
// the observed coordinates. Bilinearity makes the basis pairs sufficient.
fn multiplicative(map: &Map) -> bool {
    BASIS.iter().all(|&x| {
        BASIS
            .iter()
            .all(|&y| map.apply(product(x, y)) == product(map.apply(x), map.apply(y)))
    })
}

#[test]
fn a_delay_can_mimic_a_cycle_until_the_first_new_unit() {
    // t, t²−2, 1−t−t². Traverse backwards so a one-tick delay
    // looks exactly like going forward to the next conjugate.
    let roots = [[0, 1, 0], [-2, 0, 1], [1, -1, -1]];
    let prefix: [Row; 6] = std::array::from_fn(|i| {
        let mut row = roots;
        row.rotate_right(i % 3);
        row
    });
    assert_eq!(fit(&[roots; 6]), Err(Failure::Insufficient));
    assert_eq!(fit(&prefix[..2]), Err(Failure::Insufficient));
    let map = fit(&prefix).unwrap();
    assert!(map.cycles() && multiplicative(&map));
    for t in 2..prefix.len() {
        assert_eq!(prefix[t][1], prefix[t - 1][0]);
        assert_eq!(prefix[t][2], prefix[t - 2][0]);
    }

    // Unseen t^i (1+t)^j. No port has a privileged starting position:
    // exchanging the direction learns the inverse and predicts the third too.
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let reorder = |row: Row| order.map(|i| row[i]);
        let learned = fit(&prefix.map(reorder)).unwrap();
        assert!(learned.cycles() && multiplicative(&learned));
        for (i, j) in [(1, 1), (2, 3), (3, 0), (0, 2)] {
            let row = reorder(roots.map(|r| {
                let plus = Heptagon(r).checked_add(Heptagon(BASIS[0])).unwrap().0;
                let a = (0..i).fold(BASIS[0], |x, _| product(x, r));
                (0..j).fold(a, |x, _| product(x, plus))
            }));
            assert!(row.iter().all(|&x| Heptagon(x).norm().unwrap().abs() == 1));
            assert_eq!(learned.predict(row[0]), row);
        }
    }
    let next = roots.map(|r| product(r, r));
    let delayed = [next[0], prefix[5][0], prefix[4][0]];
    assert_eq!(map.predict(next[0]), next);
    assert_ne!(map.apply(next[0]), delayed[1]);
    assert_ne!(map.predict(next[0])[2], delayed[2]);
    let mut changed = next;
    changed[2] = next[1];
    assert_eq!(map.apply(changed[0]), changed[1]);
    assert_ne!(map.predict(changed[0])[2], changed[2]);
}

#[test]
fn cycling_unit_coordinates_need_not_preserve_products() {
    let rotate = |[a, b, c]: Word| [[a, b, c], [c, a, b], [b, c, a]];
    let map = fit(&BASIS.map(rotate)).unwrap();
    let unseen = rotate([1, -1, 0]);
    assert!(
        unseen
            .iter()
            .all(|&x| Heptagon(x).norm().unwrap().abs() == 1)
    );
    assert!(map.cycles());
    assert_eq!(map.predict(unseen[0]), unseen);
    assert!(!multiplicative(&map));
    let t = BASIS[1];
    assert_ne!(
        map.apply(product(t, t)),
        product(map.apply(t), map.apply(t))
    );

    // Multiplication by the plastic unit predicts both following ports,
    // but its third power sends 1 to 1 + ρ, not back to 1.
    let step = |x| Plastic(x).checked_mul(Plastic(t)).unwrap().0;
    let rows = BASIS.map(|x| [x, step(x), step(step(x))]);
    let plastic = fit(&rows).unwrap();
    let x = step(BASIS[2]);
    assert_eq!(plastic.predict(x), [x, step(x), step(step(x))]);
    assert!(!plastic.cycles());
}

#[test]
fn independent_rows_still_need_an_integral_consistent_map() {
    let [one, t, square] = BASIS;
    let fourth = product(square, square);
    // t^4 = -1 - t + 3t². Sending it to t² while fixing 1,t
    // would require a third of a coefficient in every coordinate.
    let rows = [[one; 3], [t; 3], [fourth, square, square]];
    assert_eq!(fit(&rows), Err(Failure::NotIntegral));
    let extra = [[one; 3], [t; 3], [square; 3], rows[2]];
    assert_eq!(fit(&extra), Err(Failure::Changed));
}
