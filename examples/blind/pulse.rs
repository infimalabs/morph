//! One boundary pulse sent along identical chains, one site per host.
const END: usize = 8;
const TICKS: usize = 32;

enum Relay {
    Average,
    Wave,
    Shift,
}

pub(super) fn print() {
    println!(
        "A unit pulse at the left end, then zero. Eight hops observed for 32 ticks, no reflection from the far boundary in this window."
    );
    for (name, rule) in [
        ("present mean", Relay::Average),
        ("one back", Relay::Wave),
        ("present shift", Relay::Shift),
    ] {
        let (mut past, mut now) = ([0.0; TICKS + 2], [0.0; TICKS + 2]);
        now[0] = 1.0;
        let (mut first, mut last, mut peak_at, mut peak, mut count) = (0, 0, 0, 0.0, 0);
        for t in 1..=TICKS {
            // All receivers read the same generation. No host reads a just-written neighbour.
            for j in 1..=TICKS {
                past[j] = match rule {
                    Relay::Average => (now[j - 1] + now[j + 1]) / 2.0,
                    Relay::Wave => now[j - 1] + now[j + 1] - past[j],
                    Relay::Shift => now[j - 1],
                };
            }
            past[0] = 0.0;
            std::mem::swap(&mut past, &mut now);
            if now[END] != 0.0 {
                if count == 0 {
                    first = t;
                }
                count += 1;
                last = t;
                if now[END] > peak {
                    peak = now[END];
                    peak_at = t;
                }
            }
        }
        let shape = if count == 1 && peak == 1.0 {
            "whole"
        } else {
            "smeared"
        };
        println!(
            "{name}: {shape}; first {first}, peak {peak:.6} at {peak_at}, last seen {last}, {count} nonzero ticks"
        );
    }
}
