//! Three constructed minutes using the same controller as the week comparison.
use super::{Bits, FRACTION, K, Policy, Schedule, doubling, host, run};
use std::{ffi::OsString, num::NonZeroU32};

fn bits(score: Bits) -> f64 {
    score as f64 / (1u64 << FRACTION) as f64
}

fn usage(mode: &str) -> ! {
    eprintln!("usage: notice {mode} [positive whole bits per notice]");
    std::process::exit(2)
}

pub(super) fn price(mode: &str, mut args: impl Iterator<Item = OsString>) -> Option<u32> {
    let price = args.next().map(|arg| {
        arg.to_str()
            .and_then(|s| s.parse::<NonZeroU32>().ok())
            .unwrap_or_else(|| usage(mode))
            .get()
    });
    if args.next().is_some() {
        usage(mode);
    }
    price
}

pub(super) fn print(price: Option<u32>) {
    let jobs = [[0, 12, 0, 0], [0, 8, 0, 0], [0, 2, 0, 0]];
    let host = host(&jobs, &doubling(jobs.len()));
    let hold = run(&jobs, &host, Policy::Scheduled(Schedule::Hold), 0);
    let send = run(&jobs, &host, Policy::Once(2), 0);

    println!("Should you send your colleague a new forecast, or save the message?");
    println!("Three constructed minutes, four kinds of job. Every job arrives either way.\n");
    println!(
        "1. Start even: each kind has a 1 in 4 chance. Minute 1 brings {:?} jobs.",
        jobs[0]
    );
    println!("   Add one to each count so no kind is impossible. Before minute 2 your forecast is");
    println!(
        "   {:?} parts out of {}. The shares still add to one; only their sizes changed.\n",
        host.models[1].parts(),
        host.models[1].ends[K - 1]
    );
    println!(
        "2. Your colleague still expects four equal shares. Minute 2 brings {:?} jobs.",
        jobs[1]
    );
    println!(
        "   Score the guesses in bits: a 1 in 4 chance costs 2 bits; a 1 in 2 chance costs 1."
    );
    println!(
        "   Your colleague scores {:.2} bits, your forecast {:.2}. The {:.2}-bit difference",
        bits(hold.bills[1]),
        bits(host.bills[1]),
        bits(hold.bills[1] - host.bills[1])
    );
    println!("   is already spent. It is evidence for sending, not a promise of savings.\n");
    println!(
        "3. Before minute 3, your latest forecast is {:?} out of {}. Send if the extra",
        host.models[2].parts(),
        host.models[2].ends[K - 1]
    );
    println!(
        "   cost already observed covers the message price. Now reveal the jobs: {:?}.",
        jobs[2]
    );
    println!("   The receiver pays for naming the jobs plus any notice. Three-minute totals:");
    let compare = |price| {
        let priced = run(&jobs, &host, Policy::Scheduled(Schedule::Priced), price);
        let decision = if priced.notices.contains(&2) {
            "send"
        } else {
            "hold"
        };
        println!(
            "   Notice price (bits): {price}. Rule says {decision}. Hold {:.2} bits; send once {:.2} bits.",
            bits(hold.total(price)),
            bits(send.total(price))
        );
    };
    match price {
        Some(p) => compare(u64::from(p)),
        None => {
            compare(1);
            compare(16);
        }
    }
    println!("\nTry a price of 4: cargo run --release --example notice -- --guide 4");
    println!("With the prepared Google trace: cargo run --release --example notice");
}
