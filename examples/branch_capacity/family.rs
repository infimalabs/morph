//! Exact widths come from the parent's recurrence index, not from rounding a root.
use morph::partition::Partition;
use morph::split::{GOLDEN, IntegerWeights, PLASTIC};

fn fib(n: usize) -> Option<u64> {
    if n == 0 {
        return None;
    }
    let (mut a, mut b) = (1u64, 1u64);
    for _ in 3..=n {
        (a, b) = (b, a.checked_add(b)?);
    }
    Some(b)
}
fn pad(n: usize) -> Option<u64> {
    let (mut a, mut b, mut c) = (1u64, 1u64, 1u64);
    for _ in 3..=n {
        (a, b, c) = (b, c, a.checked_add(b)?);
    }
    Some(c)
}

// Report one branch bit at each comparison. No heap, table or path-length limit.
fn path(n: usize, mut rank: u64, mut branch: impl FnMut(bool)) -> Option<()> {
    let mut whole = fib(n)?;
    if rank >= whole {
        return None;
    }
    if whole > 1 {
        let mut left = fib(n - 1)?;
        while whole > 1 {
            let right = whole - left;
            let take_right = rank >= left;
            branch(take_right);
            if take_right {
                rank -= left;
                (whole, left) = (right, left - right);
            } else {
                (whole, left) = (left, right);
            }
        }
    }
    Some(())
}

// Independent explicit subdivision assigns paths to leaves in order on the small fixture.
fn leaves(n: usize, start: u64, code: u64, visit: &mut impl FnMut(u64, u64)) {
    if n <= 2 {
        visit(start, code);
        return;
    }
    leaves(n - 1, start, code * 2, visit);
    leaves(n - 2, start + fib(n - 1).unwrap(), code * 2 + 1, visit);
}

// Check every combination of the three Padovan rules for three levels.
fn pad_tree(n: usize, depth: usize) {
    if depth == 0 {
        return;
    }
    for steps in [&[2, 3][..], &[1, 5], &[3, 4, 5]] {
        assert_eq!(
            steps.iter().map(|k| pad(n - k).unwrap()).sum::<u64>(),
            pad(n).unwrap()
        );
        for k in steps {
            pad_tree(n - k, depth - 1);
        }
    }
}

fn rounded(n: u64, w: [u64; 2]) -> (u64, usize) {
    let top = u128::from(n) * u128::from(w[0]);
    let den = u128::from(w[0]) + u128::from(w[1]);
    (
        IntegerWeights::of(&w).unwrap().ends(n).next().unwrap(),
        usize::from(!top.is_multiple_of(den)),
    )
}

// Initially A and B; insert C into A. Across the before and after views only C's ranks change.
fn row(name: &str, n: u64, group: u64, first: u64, quantized: usize, ideal: [f64; 2]) {
    let (old, new) = ([group, n], [first, group, n]);
    let (before, after) = (Partition::from_ends(&old), Partition::from_ends(&new));
    let moved: u64 = before
        .unwrap()
        .owner_changes(&[0, 1], after.unwrap(), &[0, 2, 1])
        .unwrap()
        .map(|(ranks, _, _)| ranks.end - ranks.start)
        .sum();
    assert_eq!(moved, group - first);
    let errors = [first, group]
        .into_iter()
        .zip(ideal)
        .map(|(e, w)| (e as f64 - n as f64 * w).abs());
    let max = errors.fold(0., f64::max);
    println!(
        "{name}: capacity={n} widths(A,C,B)={:?} nonintegral cuts={quantized} changed owners={moved} extra=0 max edge error={max:.6} slots ({:.6} share)",
        [first, group - first, n - group],
        max / n as f64
    );
}
fn nearby(name: &str, n: u64, root: [u64; 2], child: [u64; 2], ideal: [f64; 2]) {
    let (group, a) = rounded(n, root);
    let (first, b) = rounded(group, child);
    row(name, n, group, first, a + b, ideal);
}

fn rotation(rho: f64) {
    let t = 1. / rho;
    let radius = t.sqrt(); // product of the complex pair is 1/rho
    let angle = (-rho / (2. * radius)).acos(); // sum of the pair is -rho
    for k in 1..=5 {
        let share = t.powi(k as i32);
        // D_n=P_(n-k)-t^k P_n cancels the positive real mode exactly in real arithmetic.
        let residual = |n| pad(n - k).unwrap() as f64 - share * pad(n).unwrap() as f64;
        let a = residual(k);
        let b = (residual(k + 1) / radius - a * angle.cos()) / angle.sin();
        print!("P[n-{k}]/P[n] minus t^{k}, n=5..24: ");
        for n in 5..=24 {
            let m = (n - k) as f64;
            let expected =
                radius.powi(n as i32 - k as i32) * (a * (m * angle).cos() + b * (m * angle).sin());
            let actual = residual(n);
            assert!((expected - actual).abs() < 1e-10 && actual.signum() == expected.signum());
            print!("{}", if actual > 0. { '+' } else { '-' });
        }
        println!();
    }
}

pub(super) fn run() {
    let last_f = (1..).take_while(|&n| fib(n).is_some()).last().unwrap();
    let last_p = (0..).take_while(|&n| pad(n).is_some()).last().unwrap();
    println!(
        "u64 limits F[{last_f}]={} P[{last_p}]={}",
        fib(last_f).unwrap(),
        pad(last_p).unwrap()
    );
    assert!(path(last_f + 1, 0, |_| {}).is_none());
    assert!(path(14, fib(14).unwrap(), |_| {}).is_none());
    let mut visited = 0;
    leaves(14, 0, 1, &mut |rank, expected| {
        assert_eq!(rank, visited);
        let mut code = 1;
        path(14, rank, |right| code = 2 * code + u64::from(right)).unwrap();
        assert_eq!(code, expected);
        visited += 1;
    });
    assert_eq!(visited, fib(14).unwrap());
    pad_tree(20, 3);
    // First Fibonacci width absent from the Padovan sequence: F6 = 8 lies between 7 and 9.
    assert!((1..6).all(|i| (0..=8).any(|j| fib(i) == pad(j))));
    assert_eq!((pad(8), fib(6), pad(9)), (Some(7), Some(8), Some(9)));
    let g = 2. / (1. + 5f64.sqrt());
    let rho = morph::ring::Plastic::RHO;
    let t = 1f64 / rho;
    let golden = [g * g, g];
    let plastic = [t.powi(3), t];
    row(
        "Fibonacci",
        fib(14).unwrap(),
        fib(13).unwrap(),
        fib(12).unwrap(),
        0,
        golden,
    );
    nearby(
        "nearby golden",
        fib(14).unwrap() + 1,
        GOLDEN,
        GOLDEN,
        golden,
    );
    row(
        "Padovan",
        pad(20).unwrap(),
        pad(19).unwrap(),
        pad(17).unwrap(),
        0,
        plastic,
    );
    let [a, b, c] = PLASTIC;
    nearby(
        "nearby plastic",
        pad(20).unwrap() + 1,
        [a + b, c],
        [a, b],
        plastic,
    );
    nearby("dyadic", 256, [1, 1], [1, 1], [0.25, 0.5]);
    rotation(rho);
}
