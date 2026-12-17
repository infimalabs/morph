//! Compare the fair-credit word to a rhythm, a line, and two substitution words.
//! `cargo run --release --example grant_words -- 32951280097`
use morph::credit::{Credit, Share};
use morph::cubic::{CubicStep, Orientation};
use morph::split::shares;

#[path = "grant_words/plastic.rs"]
mod plastic;
#[path = "grant_words/prefix.rs"]
mod prefix;

const Q: u128 = 1 << 64;

fn grid_share() -> Share {
    // Consecutive Fibonacci convergents bracket 1/phi^2. Project both onto
    // this grid: if the floors agree, they certify that floor for the irrational.
    let (mut a, mut b) = (0_u64, 1_u64);
    for _ in 0..60 {
        (a, b) = (b, a + b);
    }
    let left = Share::of(a, b).unwrap(); // F60 / F62
    let right = Share::of(b, a + b).unwrap(); // F61 / F63
    assert_eq!(left, right);
    left
}

fn grant_at(n: u64, share: Share) -> u64 {
    let phase = u64::try_from(share.numerator()).expect("the slope is below one");
    let (_, here) = Credit::from_bits(phase).grant(n, share);
    here.grant(1, share).0
}

// Independent exact letter: W0=0, W1=01, Wk=W(k-1) W(k-2).
fn fibonacci_at(n: u64) -> u64 {
    let mut i = u128::from(n);
    let (mut prev, mut len) = (1, 2);
    while len <= i {
        (prev, len) = (len, prev + len);
    }
    while len > 2 {
        let older = len - prev;
        if i < prev {
            (prev, len) = (older, prev);
        } else {
            i -= prev;
            (prev, len) = (prev - older, older);
        }
    }
    u64::from(i == 1)
}

// First rational strictly above the smaller slope and at or below the larger,
// in order of minimum denominator. Both golden projections reach it within u128.
fn first_difference(share: Share) -> u64 {
    let p = share.numerator();
    assert!(p < Q);
    let (mut l, mut b, mut r, mut d) = (0, 1, 1, 1);
    loop {
        let (m, k) = (l + r, b + d);
        let below_ideal = m * m + k * k > 3 * m * k;
        let below_grid = m * Q <= k * p;
        if below_ideal != below_grid {
            let n = u64::try_from(k - 2).unwrap();
            assert_eq!(grant_at(n - 1, share), fibonacci_at(n - 1));
            assert_ne!(grant_at(n, share), fibonacci_at(n));
            println!(
                "P={p}, parents {l}/{b} and {r}/{d}, separator {m}/{k}; first mismatch (zero-based) {n}: grid {}, Fibonacci {}",
                grant_at(n, share),
                fibonacci_at(n)
            );
            return n;
        }
        if below_ideal {
            (l, b) = (m, k);
        } else {
            (r, d) = (m, k);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rhythm = Share::of(3, 5).unwrap(); // three hits in eight slots
    let mut state = Credit::EVEN;
    let mut line = [0; 9];
    let mut beat = String::with_capacity(8);
    for t in 1..=8 {
        let (bit, next) = state.grant(1, rhythm);
        state = next;
        line[t] = line[t - 1] + bit;
        beat.push(if bit == 1 { 'x' } else { '.' });
    }
    assert_eq!(state, Credit::EVEN);
    println!("3/8 rhythm {beat}; pixel heights {line:?}");
    prefix::compare();
    let share = grid_share();
    let prefix: String = (0..48)
        .map(|i| {
            let bit = grant_at(i, share);
            assert_eq!(bit, fibonacci_at(i));
            char::from(b'0' + bit as u8)
        })
        .collect();
    println!("golden characteristic word {prefix}");
    print!("exact floor grid: ");
    let first = first_difference(share);
    let scale = CubicStep::new(2.0, Orientation::Forward).unwrap().scale();
    print!("binary64 split first: ");
    first_difference(Share::from_fraction(shares(scale)[1]).unwrap());
    let mut args = std::env::args().skip(1);
    let index = args.next().map(|a| a.parse()).transpose()?.unwrap_or(first);
    if args.next().is_some() {
        return Err("expected one zero-based u64 index".into());
    }
    println!(
        "at {index}: grid {}, Fibonacci {}",
        grant_at(index, share),
        fibonacci_at(index)
    );
    plastic::compare();
    Ok(())
}
