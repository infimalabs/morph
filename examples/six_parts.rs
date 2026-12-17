//! One quantity as six whole numbers over the golden and plastic ratios.
//!
//! A [`Six`] counts the six products of `1, φ` with `1, ρ, ρ²`, where
//! `φ² = φ + 1` and `ρ³ = ρ + 1`. Sums, products and the four steps are
//! exact; floating point appears only in one display and decides nothing.

use std::array;

type Part = i128;

/// Names of the parts, in the order they are printed.
const PARTS: [&str; 6] = ["1", "ρ", "ρ²", "φ", "φρ", "φρ²"];
/// Largest whole size taken out and back.
const BOUND: Part = 4096;
/// Steps in one drawn chain, chains drawn, and the size each starts from.
const LENGTH: usize = 12;
const CHAINS: usize = 1000;
const START: Part = 1000;

#[cfg(feature = "experimental")]
#[path = "six_parts/axes.rs"]
mod axes;
#[path = "six_parts/change.rs"]
mod change;
#[path = "six_parts/degrees.rs"]
mod degrees;
#[cfg(test)]
#[path = "six_parts/mirror.rs"]
mod mirror;
#[path = "six_parts/observe.rs"]
mod observe;
#[path = "six_parts/parity.rs"]
mod parity;
#[path = "six_parts/product.rs"]
mod product;
#[path = "six_parts/quantity.rs"]
mod quantity;
#[path = "six_parts/unit.rs"]
mod unit;
#[path = "six_parts/walk.rs"]
mod walk;
use quantity::Six;

const ZERO: Six = Six([[0; 3]; 2]);
const ONE: Six = Six([[1, 0, 0], [0; 3]]);
const GOLDEN: Six = Six([[0; 3], [1, 0, 0]]);
const PLASTIC: Six = Six([[0, 1, 0], [0; 3]]);
/// Two independent mixed directions invisible to both stationary traces.
const HIDDEN: [Six; 2] = [Six([[0, -1, 0], [0, 2, 0]]), Six([[2, 0, -3], [-4, 0, 6]])];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Golden,
    Ungolden,
    Plastic,
    Unplastic,
}

use Step::{Golden, Plastic, Ungolden, Unplastic};

const STEPS: [Step; 4] = [Golden, Ungolden, Plastic, Unplastic];

impl Step {
    fn reverse(self) -> Self {
        match self {
            Golden => Ungolden,
            Ungolden => Golden,
            Plastic => Unplastic,
            Unplastic => Plastic,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Golden => "× golden",
            Ungolden => "÷ golden",
            Plastic => "× plastic",
            Unplastic => "÷ plastic",
        }
    }
}

impl Six {
    /// The quantity with a one in part `index` of [`PARTS`].
    fn unit(index: usize) -> Self {
        let mut parts = [[0; 3]; 2];
        parts[index / 3][index % 3] = 1;
        Six(parts)
    }

    fn part(self, index: usize) -> Part {
        self.0[index / 3][index % 3]
    }

    fn add(self, other: Self) -> Self {
        Six(array::from_fn(|g| {
            array::from_fn(|p| self.0[g][p].strict_add(other.0[g][p]))
        }))
    }

    fn sub(self, other: Self) -> Self {
        Six(array::from_fn(|g| {
            array::from_fn(|p| self.0[g][p].strict_sub(other.0[g][p]))
        }))
    }

    /// The exact product: 36 multiplications, then the two equations.
    fn mul(self, other: Self) -> Self {
        self.product(other, Part::strict_add, Part::strict_mul)
    }

    // Use the same reduction for exact inputs and for wrapped clock powers.
    fn product(
        self,
        other: Self,
        add: impl Fn(Part, Part) -> Part,
        mul: impl Fn(Part, Part) -> Part,
    ) -> Self {
        let mut raw = [[0_i128; 5]; 3];
        for (g, mine) in self.0.iter().enumerate() {
            for (h, theirs) in other.0.iter().enumerate() {
                for (p, a) in mine.iter().enumerate() {
                    for (q, b) in theirs.iter().enumerate() {
                        let cell = &mut raw[g + h][p + q];
                        *cell = add(*cell, mul(*a, *b));
                    }
                }
            }
        }
        // ρ⁴ = ρ² + ρ and ρ³ = ρ + 1; then φ² = φ + 1.
        let rows = raw.map(|r| [add(r[0], r[3]), add(add(r[1], r[3]), r[4]), add(r[2], r[4])]);
        Six(array::from_fn(|g| {
            array::from_fn(|p| add(rows[g][p], rows[2][p]))
        }))
    }

    /// One step, by additions alone: 3 for a golden step, 2 for a plastic.
    fn step(self, step: Step) -> Self {
        let [a, b] = self.0;
        // (x + yρ + zρ²)ρ = z + (x+z)ρ + yρ², and its reverse.
        let turn = |[x, y, z]: [Part; 3]| [z, x.strict_add(z), y];
        let back = |[x, y, z]: [Part; 3]| [y.strict_sub(x), z, x];
        match step {
            // (a + bφ)φ = b + (a+b)φ, and its reverse.
            Golden => self.checked_golden().expect("golden step exceeds i128"),
            Ungolden => Six([array::from_fn(|p| b[p].strict_sub(a[p])), a]),
            Plastic => Six([turn(a), turn(b)]),
            Unplastic => Six([back(a), back(b)]),
        }
    }

    /// Bits of the largest part.
    fn bits(self) -> u32 {
        let most = self.0.iter().flatten().map(|part| part.unsigned_abs());
        128 - most.max().unwrap_or(0).leading_zeros()
    }

    /// Sum over the three plastic roots: a pair on `1, φ`.
    fn golden_trace(self) -> [Part; 2] {
        self.0
            .map(|row| row[0].strict_mul(3).strict_add(row[2].strict_mul(2)))
    }
}

impl std::fmt::Display for Six {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [a, b] = self.0;
        write!(
            f,
            "({} {} {} | {} {} {})",
            a[0], a[1], a[2], b[0], b[1], b[2]
        )
    }
}

/// Whether `a/b` lies below the step's factor, by the sign of the factor's
/// own equation at `a/b`. Each is negative from zero up to the factor.
fn below(a: Part, b: Part, step: Step) -> bool {
    let a2 = a.strict_mul(a);
    let b2 = b.strict_mul(b);
    let sign = match step {
        Golden => a2.strict_sub(a.strict_mul(b)).strict_sub(b2),
        Ungolden => a2.strict_add(a.strict_mul(b)).strict_sub(b2),
        Plastic => a2
            .strict_mul(a)
            .strict_sub(a.strict_mul(b2))
            .strict_sub(b2.strict_mul(b)),
        Unplastic => a2
            .strict_mul(a)
            .strict_add(a2.strict_mul(b))
            .strict_sub(b2.strict_mul(b)),
    };
    sign < 0
}

/// The whole number nearest `n` times the step's factor. The factor is
/// irrational and below two, so no tie occurs and the answer is at most `2n`.
fn nearest(n: Part, step: Step) -> Part {
    let twice = n.strict_mul(2);
    let (mut low, mut high) = (0, twice);
    while low < high {
        let middle = low + (high - low) / 2;
        if below(middle.strict_mul(2).strict_add(1), twice, step) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

/// How many of the rows are independent: the parts a reading can see.
fn rank<const C: usize>(mut rows: [[Part; C]; 6]) -> usize {
    let mut rank = 0;
    for column in 0..C {
        let Some(pivot) = (rank..6).find(|&row| rows[row][column] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let lead = rows[rank];
        for row in &mut rows[rank + 1..] {
            let scale = row[column];
            for (cell, above) in row.iter_mut().zip(lead) {
                *cell = cell
                    .strict_mul(lead[column])
                    .strict_sub(above.strict_mul(scale));
            }
        }
        rank += 1;
    }
    rank
}

/// Both readings side by side.
fn both(x: Six) -> [Part; 5] {
    let ([a, b], [c, d, e]) = (x.golden_trace(), x.plastic_trace());
    [a, b, c, d, e]
}

/// The golden reading before and after up to two steps, side by side. Places
/// not used are zero.
fn golden_through(x: Six, steps: &[Step]) -> [Part; 6] {
    let mut out = [0; 6];
    out[..2].copy_from_slice(&x.golden_trace());
    let mut now = x;
    for (i, &step) in steps.iter().enumerate() {
        now = now.step(step);
        out[2 * i + 2..2 * i + 4].copy_from_slice(&now.golden_trace());
    }
    out
}

/// The plastic reading before and, if a step is given, after it.
fn plastic_through(x: Six, step: Option<Step>) -> [Part; 6] {
    let mut out = [0; 6];
    out[..3].copy_from_slice(&x.plastic_trace());
    if let Some(step) = step {
        out[3..].copy_from_slice(&x.step(step).plastic_trace());
    }
    out
}

/// `x` divided by a whole number, when every part divides.
fn exact(x: Six, by: Part) -> Option<Six> {
    let whole = x.0.iter().flatten().all(|part| part % by == 0);
    whole.then(|| Six(x.0.map(|row| row.map(|part| part / by))))
}

/// The quantity whose golden readings before and after one and two plastic
/// steps are `r`, if there is one.
fn from_golden(r: [Part; 6]) -> Option<Six> {
    let row = |g: usize| {
        let (still, once, twice) = (r[g], r[2 + g], r[4 + g]);
        [
            still
                .strict_mul(5)
                .strict_sub(once.strict_mul(6))
                .strict_add(twice.strict_mul(4)),
            twice
                .strict_mul(9)
                .strict_sub(still.strict_mul(6))
                .strict_sub(once.strict_mul(2)),
            still
                .strict_mul(4)
                .strict_add(once.strict_mul(9))
                .strict_sub(twice.strict_mul(6)),
        ]
    };
    exact(Six([row(0), row(1)]), 23)
}

/// The quantity whose plastic readings before and after one golden step are
/// `r`, if there is one.
fn from_plastic(r: [Part; 6]) -> Option<Six> {
    let first = array::from_fn(|p| r[p].strict_mul(3).strict_sub(r[3 + p]));
    let second = array::from_fn(|p| r[3 + p].strict_mul(2).strict_sub(r[p]));
    exact(Six([first, second]), 5)
}

/// The quantity whose parts are the base-three digits of `index`, less one.
fn small(index: usize) -> Six {
    let mut rest = index;
    Six(array::from_fn(|_| {
        array::from_fn(|_| {
            let digit = rest % 3;
            rest /= 3;
            digit as Part - 1
        })
    }))
}

#[path = "support/splitmix64.rs"]
mod splitmix64;
use splitmix64::draw;

fn print_steps() {
    println!(
        "A quantity is six whole numbers (a b c | d e f): a + bρ + cρ² + (d + eρ + fρ²)φ,
with φ² = φ + 1 and ρ³ = ρ + 1. Exact ring arithmetic; this example rejects i128 overflow.

One step moves whole numbers and adds; it multiplies nothing and rounds nothing:"
    );
    let x = Six([[1, 2, 3], [4, 5, 6]]);
    for step in STEPS {
        let factor = match step {
            Golden => GOLDEN,
            Plastic => PLASTIC,
            Ungolden => GOLDEN.sub(ONE),
            Unplastic => PLASTIC.mul(PLASTIC).sub(ONE),
        };
        assert_eq!(x.step(step), x.mul(factor));
        assert_eq!(x.step(step).step(step.reverse()), x);
        let sums = match step {
            Golden => "3 additions",
            Ungolden => "3 subtractions",
            Plastic => "2 additions",
            Unplastic => "2 subtractions",
        };
        println!("  {:<9} {x} -> {}   {sums}", step.name(), x.step(step));
    }
    let product = GOLDEN.mul(PLASTIC);
    let powers: [Six; 7] = {
        let mut power = ONE;
        array::from_fn(|_| {
            let now = power;
            power = power.mul(product);
            now
        })
    };
    // X⁶ - 3X⁴ - 4X³ + X² + X - 1 at X = φρ.
    let residue = [-1, 1, 1, -4, -3, 0, 1]
        .iter()
        .zip(powers)
        .fold(ZERO, |sum, (&count, power)| {
            sum.add(power.mul(Six::whole(count)))
        });
    assert_eq!(residue, ZERO);
    println!(
        "A general product takes 36 multiplications. golden × plastic = {product}; put into
X^6 - 3X^4 - 4X^3 + X^2 + X - 1 it leaves {residue}."
    );
}

fn print_trips() {
    println!(
        "
Out by one step and back by its reverse, every whole size from 1 to {BOUND}:
first step   rounded to a whole number after each step   six parts"
    );
    for step in STEPS {
        let (mut rounded, mut exact, mut lost) = (0, 0, None);
        for n in 1..=BOUND {
            let middle = nearest(n, step);
            let end = nearest(middle, step.reverse());
            if end == n {
                rounded += 1;
            } else if lost.is_none() {
                lost = Some((n, middle, end));
            }
            let six = Six::whole(n).step(step).step(step.reverse());
            exact += usize::from(six == Six::whole(n));
        }
        assert_eq!(exact as Part, BOUND);
        print!(
            "{:<12} returns {rounded:>4} of {BOUND}                         {exact} of {BOUND}",
            step.name()
        );
        match lost {
            Some((n, middle, end)) => println!("   first lost: {n} -> {middle} -> {end}"),
            None => println!(),
        }
    }

    let mut state = 1;
    let (mut mirrored, mut same, mut widest) = (0, 0, 0);
    for _ in 0..CHAINS {
        let steps: [Step; LENGTH] = array::from_fn(|_| STEPS[(draw(&mut state) >> 62) as usize]);
        let out = steps.iter().fold(START, |n, &step| nearest(n, step));
        let undo = |n, step: &Step| nearest(n, step.reverse());
        mirrored += usize::from(steps.iter().rev().fold(out, undo) == START);
        same += usize::from(steps.iter().fold(out, undo) == START);

        let mut six = Six::whole(START);
        for &step in &steps {
            six = six.step(step);
            widest = widest.max(six.bits());
        }
        let home = |x: Six, step: &Step| x.step(step.reverse());
        assert_eq!(steps.iter().rev().fold(six, home), Six::whole(START));
        assert_eq!(steps.iter().fold(six, home), Six::whole(START));
    }
    println!(
        "{CHAINS} chains of {LENGTH} steps drawn from the four, from size {START}, then undone:
  rounded after each step: returns in {mirrored} chains undone last step first, {same} undone first step first
  six parts:               returns in {CHAINS} and {CHAINS}; the largest part reached {widest} bits
Bits in the largest part after one step repeated on the number one:
steps   × golden   ÷ golden   × plastic   ÷ plastic"
    );
    for steps in [40, 80, 160] {
        print!("{steps:>5}");
        for step in STEPS {
            let end = (0..steps).fold(ONE, |x, _| x.step(step));
            print!("   {:>8}", end.bits());
        }
        println!();
    }
    let mut last = ONE;
    let mut count = 0;
    while let Some(next) = last.checked_golden() {
        last = next;
        count += 1;
    }
    assert_eq!(count, 184);
    println!(
        "From one, golden step {count} fits in i128; step {} exceeds it.",
        count + 1
    );
}

fn print_collapse() {
    println!(
        "
Sizes 1 to {BOUND} after repeated ÷ golden, counted by how many different results remain:
steps   rounded after each step   six parts   most inputs sharing a rounded output   output"
    );
    let mut frequency = vec![0_usize; BOUND as usize + 1];
    let mut states = Vec::with_capacity(BOUND as usize);
    for steps in [1, 5, 10, 20] {
        frequency.fill(0);
        states.clear();
        for n in 1..=BOUND {
            let end = (0..steps).fold(n, |n, _| nearest(n, Ungolden));
            frequency[end as usize] += 1;
            states.push((0..steps).fold(Six::whole(n), |x, _| x.step(Ungolden)));
        }
        states.sort_unstable();
        states.dedup();
        let rounded = frequency.iter().filter(|&&n| n != 0).count();
        // On a tie report the smallest output with that multiplicity.
        let (output, most) = frequency
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|&(_, n)| n)
            .unwrap();
        println!(
            "{steps:>5}   {rounded:>23}   {:>9}   {most}   {output}",
            states.len()
        );
    }
}

fn print_readings() {
    let seen = [
        rank(array::from_fn(|i| Six::unit(i).golden_trace())),
        rank(array::from_fn(|i| Six::unit(i).plastic_trace())),
        rank(array::from_fn(|i| both(Six::unit(i)))),
    ];
    println!(
        "
Conjugate averages (integer trace numerators divided by the number of roots):
  golden mean  (3a + 2c, 3d + 2f)/3 on 1, φ                         sees {} of 6 parts
  plastic mean (2a + d, 2b + e, 2c + f)/2 on 1, ρ, ρ²               sees {} of 6 parts
  the two side by side                                             see  {} of 6 parts
  parts seen by neither, even side by side                              {}",
        seen[0],
        seen[1],
        seen[2],
        6 - seen[2]
    );

    const ALL: usize = 729;
    let (mut counts, mut hidden) = ([0usize; 4], None);
    for i in 0..ALL {
        for j in i + 1..ALL {
            let apart = small(i).sub(small(j));
            let golden = apart.golden_trace() != [0; 2];
            let plastic = apart.plastic_trace() != [0; 3];
            counts[usize::from(golden) + 2 * usize::from(plastic)] += 1;
            if !golden && !plastic && hidden.is_none() {
                hidden = Some((small(i), small(j)));
            }
        }
    }
    println!(
        "The {ALL} quantities whose parts are each -1, 0 or 1 make {} different pairs:
  told apart by the golden reading alone   {:>6}
  told apart by the plastic reading alone  {:>6}
  told apart by both                       {:>6}
  told apart by neither                    {:>6}",
        ALL * (ALL - 1) / 2,
        counts[1],
        counts[2],
        counts[3],
        counts[0]
    );
    match hidden {
        Some((x, y)) => println!("  one pair neither reading separates: {x} and {y}"),
        None => println!("  no pair escapes both readings"),
    }

    let mut golden: Vec<_> = (0..ALL).map(|i| small(i).golden_trace()).collect();
    let mut plastic: Vec<_> = (0..ALL).map(|i| small(i).plastic_trace()).collect();
    let mut pair: Vec<_> = (0..ALL).map(|i| both(small(i))).collect();
    println!(
        "Different values among the {ALL}, and the most quantities sharing one value:
  golden reading  {:>3} values, {:>2} share one
  plastic reading {:>3} values, {:>2} share one
  side by side    {:>3} values, {:>2} share one
  six parts       {ALL} values,  1 shares one",
        distinct(&mut golden).0,
        distinct(&mut golden).1,
        distinct(&mut plastic).0,
        distinct(&mut plastic).1,
        distinct(&mut pair).0,
        distinct(&mut pair).1
    );
}

/// How many different values, and the most equal ones.
fn distinct<T: Ord>(values: &mut [T]) -> (usize, usize) {
    values.sort_unstable();
    let runs = values.chunk_by(|a, b| a == b);
    runs.fold((0, 0), |(count, most), run| {
        (count + 1, most.max(run.len()))
    })
}

/// Six reading numbers of a quantity.
type View = fn(Six) -> [Part; 6];

fn print_moving() {
    let views: [(&str, View); 7] = [
        ("golden reading, still", |x| golden_through(x, &[])),
        ("golden reading, before and after one golden step", |x| {
            golden_through(x, &[Golden])
        }),
        ("golden reading, before and after one plastic step", |x| {
            golden_through(x, &[Plastic])
        }),
        (
            "golden reading, before and after one and two plastic steps",
            |x| golden_through(x, &[Plastic, Plastic]),
        ),
        ("plastic reading, still", |x| plastic_through(x, None)),
        ("plastic reading, before and after one plastic step", |x| {
            plastic_through(x, Some(Plastic))
        }),
        ("plastic reading, before and after one golden step", |x| {
            plastic_through(x, Some(Golden))
        }),
    ];
    println!(
        "
Readings taken before and after the quantity moves, side by side:"
    );
    for (name, view) in views {
        let seen = rank(array::from_fn(|i| view(Six::unit(i))));
        println!("  {name:<59} sees {seen} of 6 parts");
    }
    println!(
        "Means of one: {:?}/3 = 1; {:?}/2 = 1.",
        ONE.golden_trace(),
        ONE.plastic_trace()
    );

    let (golden, plastic) = (views[3].1, views[6].1);
    let x = Six([[3, 1, 4], [1, 5, 9]]);
    assert_eq!(from_golden(golden(x)), Some(x));
    assert_eq!(from_plastic(plastic(x)), Some(x));
    println!(
        "{x} has golden trace numerators {:?} (means divide by 3) through two plastic steps; recover from numerators by dividing by 23
{x} has plastic trace numerators {:?} (means divide by 2) through one golden step; recover from numerators by dividing by 5",
        golden(x),
        plastic(x)
    );
    println!(
        "Still means of {x}: {:?}/3 and {:?}/2.",
        x.golden_trace(),
        x.plastic_trace()
    );

    // One reading number changed, in every place, up and down.
    let caught = |view: View, back: fn([Part; 6]) -> Option<Six>, by: Part| {
        let mut caught = 0;
        for x in (0..729).map(small) {
            assert_eq!(back(view(x)), Some(x));
            for place in 0..6 {
                for change in [by, -by] {
                    let mut read = view(x);
                    read[place] += change;
                    caught += usize::from(back(read).is_none());
                }
            }
        }
        caught
    };
    println!(
        "All 729 small quantities come back both ways. One reading number changed, in each of 6 places,
up and down, makes {} wrong readings:
  golden readings:  changed by 1, {} are refused; changed by 23, {}
  plastic readings: changed by 1, {} are refused; changed by 5, {}",
        729 * 12,
        caught(golden, from_golden, 1),
        caught(golden, from_golden, 23),
        caught(plastic, from_plastic, 1),
        caught(plastic, from_plastic, 5)
    );
}

fn print_one() {
    let lost = Six::whole(nearest(1, Ungolden)).step(Golden);
    let cases = [
        (
            "out by golden, back by golden",
            ONE.step(Golden).step(Ungolden),
        ),
        (
            "out by golden then plastic, undone golden first",
            ONE.step(Golden)
                .step(Plastic)
                .step(Ungolden)
                .step(Unplastic),
        ),
        ("out by golden, never brought back", ONE.step(Golden)),
        ("out by plastic, never brought back", ONE.step(Plastic)),
        (
            "out by golden, back by plastic",
            ONE.step(Golden).step(Unplastic),
        ),
        (
            "out by plastic, back by golden",
            ONE.step(Plastic).step(Ungolden),
        ),
        ("one whole unit added", ONE.add(ONE)),
        ("÷ golden, rounded to a whole number, × golden", lost),
    ];
    println!(
        "
The number one is {ONE}. After each of these it reads:"
    );
    for (what, end) in cases {
        print!("  {what:<48} {end}  changed:");
        let moved = (0..6).filter(|&i| end.part(i) != ONE.part(i));
        let mut any = false;
        for index in moved {
            print!(" {}", PARTS[index]);
            any = true;
        }
        println!("{}", if any { "" } else { " none" });
    }
}

fn print_split() {
    let share = |step, times| (0..times).fold(ONE, |x, _| x.step(step));
    // Three widths that sum to one: 1/φ², 1/φ², 1/φ³ and 1/ρ³, 1/ρ⁴, 1/ρ⁵.
    let golden = [2, 2, 3].map(|times| share(Ungolden, times));
    let plastic = [3, 4, 5].map(|times| share(Unplastic, times));
    let sum = |pieces: &[Six]| pieces.iter().fold(ZERO, |sum, &piece| sum.add(piece));
    assert_eq!(sum(&golden), ONE);
    assert_eq!(sum(&plastic), ONE);
    let mut leaves: [Six; 27] =
        array::from_fn(|i| golden[i / 9].mul(plastic[i / 3 % 3]).mul(golden[i % 3]));
    assert_eq!(sum(&leaves), ONE);
    let lost = leaves[5];
    let short = ONE.sub(sum(&leaves[..5])).sub(sum(&leaves[6..]));
    assert_eq!(short, lost);
    let alike = leaves.iter().filter(|&&leaf| leaf == lost).count();
    let (values, most) = distinct(&mut leaves);
    println!(
        "
One split into three by the golden widths, each piece into three by the plastic widths, each
of those into three by the golden widths again: {} leaves, each an exact six-part share.
  golden widths   {} {} {}
  plastic widths  {} {} {}
  the leaves sum to {ONE}; they take {values} different values and at most {most} leaves share one
  with one leaf left out the rest fall short of one by {short}, the value of {alike} leaves",
        leaves.len(),
        golden[0],
        golden[1],
        golden[2],
        plastic[0],
        plastic[1],
        plastic[2]
    );
}

fn print_roots() {
    // Display only. The plastic equation's other roots are -ρ/2 ± i·√(1/ρ - ρ²/4).
    let golden = 5f64.sqrt().midpoint(1.0);
    let mut plastic = 1.3f64;
    for _ in 0..80 {
        plastic = (plastic + 1.0).cbrt();
    }
    let turn = (1.0 / plastic - plastic * plastic / 4.0).sqrt();
    let x = GOLDEN.mul(PLASTIC).add(ONE);
    println!(
        "
The six whole numbers do not say which root is meant. {x}, which is 1 + φρ,
read through each choice of roots (shown rounded; nothing is decided from these):"
    );
    for phi in [golden, 1.0 - golden] {
        for (re, im) in [
            (plastic, 0.0),
            (-plastic / 2.0, turn),
            (-plastic / 2.0, -turn),
        ] {
            let square = (re * re - im * im, 2.0 * re * im);
            let powers = [(1.0, 0.0), (re, im), square];
            let value =
                x.0.iter()
                    .zip([1.0, phi])
                    .fold((0.0, 0.0), |sum, (row, g)| {
                        row.iter().zip(powers).fold(sum, |sum, (&count, power)| {
                            let count = count as f64 * g;
                            (sum.0 + count * power.0, sum.1 + count * power.1)
                        })
                    });
            if im == 0.0 {
                println!(
                    "  φ = {phi:>9.6}, ρ = {re:>9.6}:              {:>9.6}",
                    value.0
                );
            } else {
                println!(
                    "  φ = {phi:>9.6}, ρ = {re:>9.6} {im:>+9.6}i:  {:>9.6} {:>+9.6}i",
                    value.0, value.1
                );
            }
        }
    }
}

fn main() {
    let option = std::env::args_os().nth(1);
    match option.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some(
            mode @ ("--observe" | "--report" | "--multiply" | "--norm-read" | "--norm-open"
            | "--spiral-read" | "--spiral-open" | "--spiral-repair" | "--echo"
            | "--echo-open"),
        ) => {
            if let Err(error) = observe::run(mode) {
                eprintln!("{error}");
                std::process::exit(2);
            }
            return;
        }
        Some("--walk") => return walk::print(),
        Some(mode @ ("--parity-read" | "--parity-open")) => {
            if let Err(error) = parity::run(mode == "--parity-read") {
                eprintln!("{error}");
                std::process::exit(2);
            }
            return;
        }
        Some("--degrees") => return degrees::print(),
        Some("--change") => return change::print(),
        Some("--unit") => return unit::print(),
        Some("--product") => {
            product::print();
            #[cfg(feature = "experimental")]
            axes::print();
            return;
        }
        _ => {
            if let Some(mode) = option {
                eprintln!("unknown six_parts mode: {mode:?}");
                std::process::exit(2);
            }
        }
    }
    print_steps();
    print_trips();
    print_collapse();
    print_readings();
    print_moving();
    print_one();
    print_split();
    print_roots();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_equations_hold() {
        assert_eq!(GOLDEN.mul(GOLDEN), GOLDEN.add(ONE));
        assert_eq!(PLASTIC.mul(PLASTIC).mul(PLASTIC), PLASTIC.add(ONE));
    }

    #[test]
    fn products_match_hand_arithmetic() {
        // (1 + φ)(1 + ρ) = 1 + ρ + φ + φρ.
        let product = ONE.add(GOLDEN).mul(ONE.add(PLASTIC));
        assert_eq!(product, Six([[1, 1, 0], [1, 1, 0]]));
        // (φ + ρ)² = φ² + 2φρ + ρ² = 1 + ρ² + φ + 2φρ.
        let sum = GOLDEN.add(PLASTIC);
        assert_eq!(sum.mul(sum), Six([[1, 0, 1], [1, 2, 0]]));
    }

    #[test]
    fn zero_times_anything_is_zero_and_adds_nothing() {
        let x = Six([[3, -1, 4], [1, -5, 9]]);
        assert_eq!(x.mul(ZERO), ZERO);
        assert_eq!(ZERO.mul(x), ZERO);
        assert_eq!(x.add(ZERO), x);
        assert_eq!(x.sub(x), ZERO);
        assert_eq!(STEPS.map(|step| ZERO.step(step)), [ZERO; 4]);
    }

    #[test]
    fn each_step_is_the_product_by_its_factor_and_its_reverse_undoes_it() {
        let x = Six([[3, -1, 4], [1, -5, 9]]);
        // 1/φ = φ - 1 and 1/ρ = ρ² - 1.
        let factors = [
            GOLDEN,
            GOLDEN.sub(ONE),
            PLASTIC,
            PLASTIC.mul(PLASTIC).sub(ONE),
        ];
        for (step, factor) in STEPS.into_iter().zip(factors) {
            assert_eq!(x.step(step), x.mul(factor));
            assert_eq!(x.step(step).step(step.reverse()), x);
        }
        assert_eq!(GOLDEN.mul(factors[1]), ONE);
        assert_eq!(PLASTIC.mul(factors[3]), ONE);
    }

    #[test]
    fn golden_times_plastic_satisfies_its_sextic() {
        let x = GOLDEN.mul(PLASTIC);
        let power = |n| (0..n).fold(ONE, |product, _| product.mul(x));
        let terms = [(6, 1), (4, -3), (3, -4), (2, 1), (1, 1), (0, -1)];
        let sum = terms.iter().fold(ZERO, |sum, &(n, count)| {
            sum.add(power(n).mul(Six::whole(count)))
        });
        assert_eq!(sum, ZERO);
    }

    #[test]
    fn nearest_whole_numbers_match_hand_values() {
        // φ = 1.618…, 1/φ = 0.618…, ρ = 1.324…, 1/ρ = 0.754….
        assert_eq!([1, 2, 3].map(|n| nearest(n, Golden)), [2, 3, 5]);
        assert_eq!([1, 2, 3].map(|n| nearest(n, Ungolden)), [1, 1, 2]);
        assert_eq!([1, 2, 3].map(|n| nearest(n, Plastic)), [1, 3, 4]);
        assert_eq!([1, 2, 3].map(|n| nearest(n, Unplastic)), [1, 2, 2]);
        assert_eq!(STEPS.map(|step| nearest(0, step)), [0; 4]);
    }

    #[test]
    fn root_five_times_plastic_is_not_zero_yet_both_readings_miss_it() {
        // √5 = 2φ - 1.
        let hidden = GOLDEN.add(GOLDEN).sub(ONE).mul(PLASTIC);
        assert_ne!(hidden, ZERO);
        assert_eq!(hidden.golden_trace(), [0; 2]);
        assert_eq!(hidden.plastic_trace(), [0; 3]);
    }

    #[test]
    fn readings_of_one_count_the_roots_summed_over() {
        assert_eq!(ONE.golden_trace(), [3, 0]);
        assert_eq!(ONE.plastic_trace(), [2, 0, 0]);
        // The plastic roots sum to 0 and their squares to 2; the golden roots sum to 1.
        assert_eq!(PLASTIC.golden_trace(), [0, 0]);
        assert_eq!(PLASTIC.mul(PLASTIC).golden_trace(), [2, 0]);
        assert_eq!(GOLDEN.plastic_trace(), [1, 0, 0]);
    }

    #[test]
    fn rank_counts_independent_rows() {
        let rows = [[1, 0], [0, 1], [1, 1], [2, 2], [0, 0], [3, 1]];
        assert_eq!(rank(rows), 2);
        assert_eq!(rank([[0, 0]; 6]), 0);
        assert_eq!(rank([[2, 4], [1, 2], [3, 6], [0, 0], [0, 0], [0, 0]]), 1);
    }

    #[test]
    fn moving_readings_give_the_quantity_back() {
        for x in [ZERO, ONE, GOLDEN, PLASTIC, Six([[3, -1, 4], [1, -5, 9]])] {
            let golden = golden_through(x, &[Plastic, Plastic]);
            let plastic = plastic_through(x, Some(Golden));
            assert_eq!(from_golden(golden), Some(x));
            assert_eq!(from_plastic(plastic), Some(x));
        }
        // By hand for one: the plastic roots' powers 0..4 sum to 3, 0, 2, 3, 2.
        assert_eq!(golden_through(ONE, &[Plastic, Plastic]), [3, 0, 0, 0, 2, 0]);
        assert_eq!(plastic_through(ONE, Some(Golden)), [2, 0, 0, 1, 0, 0]);
    }

    #[test]
    fn a_reading_that_no_quantity_has_is_refused() {
        assert_eq!(from_golden([1, 0, 0, 0, 0, 0]), None);
        assert_eq!(from_plastic([1, 0, 0, 0, 0, 0]), None);
        // Off by the divisor it is another quantity's reading.
        assert_eq!(
            from_golden([23, 0, 0, 0, 0, 0]),
            Some(Six([[5, -6, 4], [0; 3]]))
        );
        assert_eq!(
            from_plastic([5, 0, 0, 0, 0, 0]),
            Some(Six([[3, 0, 0], [-1, 0, 0]]))
        );
    }
}
