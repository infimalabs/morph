use morph::{
    experimental::{
        polynomial::{FactorWork, factors},
        star::Star,
    },
    polynomial as law,
};
use std::{hint::black_box, time::Instant};

const GOLDEN: &[i128] = &[-1, -1, 1];
const PLASTIC: &[i128] = &[-1, -1, 0, 1];

fn report(name: &str, characteristic: &[i128], annihilator: &[i128], form: &str) {
    assert!(
        law::exact_quotient(characteristic, annihilator)
            .unwrap()
            .is_some()
    );
    let mut work = FactorWork::default();
    match factors(characteristic, &mut work) {
        Ok(factors) => {
            println!("{name}: law={characteristic:?}; factors and multiplicities={factors:?}")
        }
        Err(reason) => {
            println!("{name}: law={characteristic:?}; factorization refused: {reason:?}")
        }
    }
    println!("  factor search: {} integer operations", work.operations);
    println!(
        "  cadence through 30 ticks={:?}; {form}",
        law::cadence(annihilator, 30).unwrap()
    );
}

// Both quadratic fixtures have powered characteristic law (x - 1)^2.
// Cayley–Hamilton gives (C² - I)² = 0, but C² - I is zero only when
// x² - 1 is zero in the *original* quotient. That distinguishes a
// scalar tick from a nonzero nilpotent part at the same eigenvalue.
fn square_via_law(g: &[i128]) -> Option<Vec<i128>> {
    let powered = law::stride(g, 2).unwrap();
    let linear = powered[1] / 2;
    law::exact_quotient(&[linear, 0, 1], g)
        .unwrap()
        .map(|_| vec![linear, 1])
}

fn median_ns<T>(mut call: impl FnMut() -> T) -> f64 {
    const CALLS: u32 = 256;
    let mut batches = std::array::from_fn::<_, 7, _>(|_| {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(call());
        }
        start.elapsed()
    });
    batches.sort_unstable();
    batches[3].as_secs_f64() * 1e9 / f64::from(CALLS)
}

pub(super) fn alias_cost() {
    let quadratics: [(&str, &[i128], _); 2] = [
        ("distinct roots merge", &[-1, 0, 1], Some(vec![-1, 1])),
        ("repeated nonzero root keeps its chain", &[1, 2, 1], None),
    ];
    let rank_five = [-1, 0, 0, 0, -1, 1];
    let long = 21_621_600;
    println!("Exact results (ascending coefficients):");
    for (name, g, expected) in &quadratics {
        let powered = law::stride(g, 2).unwrap();
        let direct = law::alias(g, 2).unwrap();
        assert_eq!(powered, [1, -2, 1]);
        assert_eq!(&direct, expected);
        assert_eq!(square_via_law(g), direct);
        println!("{name}: g={g:?}, k=2, full law={powered:?}, merge={direct:?}");
    }
    let direct = law::alias(&rank_five, long).unwrap();
    let full = law::stride(&rank_five, long);
    assert_eq!(direct.as_deref(), Some(&[-1, 1][..]));
    assert_eq!(full, Err(law::Error::ArithmeticLimit));
    println!("long clock: g={rank_five:?}, k={long}, merge={direct:?}, full law={full:?}");

    println!("Local timing (ns/call, median of seven batches of 256 calls):");
    for (name, g, _) in quadratics {
        let alias = median_ns(|| law::alias(black_box(g), black_box(2)).unwrap());
        let via_law = median_ns(|| square_via_law(black_box(g)));
        println!("{name}: alias={alias:.0}, full law + quotient check={via_law:.0}");
    }
    let alias = median_ns(|| law::alias(black_box(&rank_five), black_box(long)).unwrap());
    println!("long clock: alias={alias:.0}; full law refused, no speed ratio");
}

pub(super) fn run() {
    let rung = |c| {
        Star::new(1, 2, c)
            .unwrap()
            .coxeter_law()
            .into_iter()
            .map(i128::from)
            .collect::<Vec<_>>()
    };
    let (e8, e9, e10) = (rung(4), rung(5), rung(6));
    println!(
        "Ascending coefficients. Cadence uses an annihilator of the actual operator, not the companion of a repeated characteristic law."
    );
    report("golden", GOLDEN, GOLDEN, "negates its (1,1) Cassini form");
    report(
        "plastic",
        PLASTIC,
        PLASTIC,
        "keeps no nonzero quadratic form",
    );
    report("E8", &e8, &e8, "finite; keeps positive Cartan form");
    report(
        "E9 unity rung",
        &e9,
        &e9,
        "null shear; keeps degenerate Cartan form",
    );
    report("E10 Salem", &e10, &e10, "keeps Lorentzian Cartan form");

    let direct = law::sum(GOLDEN, PLASTIC).unwrap();
    report(
        "golden + plastic (direct sum)",
        &direct,
        &direct,
        "spectrum is not closed under reciprocal; no nondegenerate kept form",
    );
    let tensor = law::tensor(GOLDEN, PLASTIC).unwrap();
    report(
        "golden × plastic (tensor)",
        &tensor,
        &tensor,
        "reciprocal of largest modulus falls below smallest modulus; no nondegenerate kept form",
    );
    let tensor = law::tensor(GOLDEN, GOLDEN).unwrap();
    let distinct = law::exact_quotient(&tensor, &[1, 1]).unwrap().unwrap();
    report(
        "golden × golden (tensor)",
        &tensor,
        &distinct,
        "two sign reversals now keep the (2,2) tensor form; reciprocal boost plus a period-two sector",
    );

    for (k, minimal) in [
        (5, &[1, -1, 1][..]),
        (10, &[1, 1, 1]),
        (15, &[1, 1]),
        (30, &[-1, 1]),
    ] {
        let powered = law::stride(&e8, k).unwrap();
        report(
            &format!("E8 stride {k}"),
            &powered,
            minimal,
            "keeps the same positive form; collided roots do not create a shear",
        );
    }
    let checkpoint = law::stride(&e9, 30).unwrap();
    report(
        "E9 stride 30",
        &checkpoint,
        &[1, -2, 1],
        "still a nonzero shear at the period-30 checkpoint; keeps its degenerate form",
    );

    let reversed = law::reciprocal(&e10).unwrap();
    assert_eq!(reversed, e10);
    report(
        "E10 inverse",
        &reversed,
        &reversed,
        "same law and kept Lorentz form; the expanding and contracting lines exchange roles",
    );
    let enlarged = law::scale(&e8, 2).unwrap();
    report(
        "E8 tick scaled by 2",
        &enlarged,
        &enlarged,
        "not finite or Salem; all root moduli are 2 and the old square scales by 4",
    );
}
