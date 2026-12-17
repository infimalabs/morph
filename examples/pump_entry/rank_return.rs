use morph::{
    experimental::{bridge::smith_polynomial, cartan::Cartan},
    polynomial::exact_quotient,
};

pub(super) const PERIODS: [usize; 5] = [5, 8, 12, 18, 30];

pub(super) fn cofactor(m: usize, period: usize, k: u64) -> (Vec<i128>, Vec<i128>) {
    let a: Vec<_> = Cartan::e_series(m)
        .unwrap()
        .coxeter_law()
        .unwrap()
        .into_iter()
        .map(i128::from)
        .collect();
    // C = x^(m−2) (x³−x−1) ((x^L−1)/(x−1))/A. The degree is
    // bounded by the period, independent of the requested return number.
    let geometric = exact_quotient(&vec![1; period], &a).unwrap().unwrap();
    let mut b = vec![0; geometric.len() + m + 1];
    for (i, coefficient) in geometric.into_iter().enumerate() {
        let c = coefficient * i128::from(k);
        b[m - 2 + i] -= c;
        b[m - 1 + i] -= c;
        b[m + 1 + i] += c;
    }
    b[0] = 1;
    (a, b)
}

fn report(mut args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let usage = "expected LOWER_RANK (4..=8) and RETURN_NUMBER (positive u64)";
    let m = args
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or(usage)?;
    let k = args
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&k| k > 0)
        .ok_or(usage)?;
    if !(4..=8).contains(&m) || args.next().is_some() {
        return Err(usage);
    }
    let period = PERIODS[m - 4];
    let upper = m as u128 + u128::from(k) * period as u128;
    let (a, b) = cofactor(m, period, k);
    let smith = smith_polynomial(&a, &b).ok_or("Smith reduction exceeded i128 arithmetic")?;
    println!(
        "rank {m} -> {upper} -> {m}: least gain {}",
        smith.image_gain()
    );
    match smith.image_index() {
        Some(index) => println!("component index {index}"),
        None => println!("component index exceeds i128"),
    }
    println!("Smith factors {:?}", smith.factors());
    Ok(())
}

pub(super) fn run(args: impl Iterator<Item = String>) {
    if let Err(reason) = report(args) {
        eprintln!("--return-gain: {reason}");
        std::process::exit(2);
    }
}
