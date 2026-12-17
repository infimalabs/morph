//! Retrospective controls on the complete, unshifted submission tape.
use super::{
    DAY, Family, Fit, READ_PRICE_DENOMINATOR, RECORDED_TRAIN, bit, choose, target_context,
};
use morph::paid_read::price_read;

#[cfg(test)]
#[path = "imitation.rs"]
mod imitation;

fn margin([low, high]: [u32; 2]) -> i64 {
    i64::from(high) - i64::from(low)
}

// A row's bit i represents class i. Two low bits among classes 0..2
// certify both today's low action and a common state for tomorrow.
fn prefix(mut read: impl FnMut(usize) -> bool) -> usize {
    let pair = bit(read(0)) | (bit(read(2)) << 2);
    if pair == 0 {
        return 0;
    }
    let triple = pair | (bit(read(1)) << 1);
    if triple.count_ones() < 2 {
        return 0;
    }
    triple
}

fn staged(mut read: impl FnMut(usize) -> bool) -> usize {
    let triple = prefix(&mut read);
    if triple == 0 {
        return 0;
    }
    triple | (bit(read(3)) << 3)
}

#[test]
#[ignore = "prepare and link trace (docs/README.md#replay-recordings)"]
fn the_recorded_presence_bit_can_change_the_next_alert() {
    let rows = super::parse_recorded();
    let tape = super::recorded_family(&rows, "recorded all held-out minutes", false);
    let fit = super::fit(&tape.calibration);
    let (results, _) = super::score(&tape, &fit);
    run(&rows, &tape, &fit, results[4].all.loss());
}

fn run(rows: &[[u64; 4]], tape: &Family, fit: &Fit, original_loss: u64) {
    let mut cuts = super::medians(&rows[..RECORDED_TRAIN]);
    assert_eq!(cuts[3], 0);
    assert!(!fit.base);
    let votes = &fit.per_channel;
    let maxima: [i64; 3] = std::array::from_fn(|i| *votes[i].map(margin).iter().max().unwrap());
    let constant = margin(votes[3][3]);
    let ceiling = maxima.iter().sum::<i64>() + constant;
    assert!(ceiling < 0);
    println!(
        "  Recorded vote ceiling: cuts {cuts:?}, maxima {maxima:?} plus {constant} = {ceiling}."
    );

    cuts[3] = 1;
    let key = |t: usize| (0..4).fold(0, |k, i| k | bit(rows[t][i] >= cuts[i]) << i);
    let mut fourth = [[0u32; 2]; 4];
    let mut both_low = [0; 3];
    for t in 0..RECORDED_TRAIN {
        let row = key(t);
        for (n, mask) in both_low.iter_mut().zip([0b011, 0b101, 0b110]) {
            *n += i32::from(row & mask == 0);
        }
        if t > 0 && t + 1 < RECORDED_TRAIN {
            let pair = 2 * (key(t - 1) >> 3) + (row >> 3);
            fourth[pair][bit(tape.calibration[t + 1].target)] += 1;
        }
    }
    assert_eq!(both_low[1], *both_low.iter().max().unwrap());
    let sizes = fourth.map(|[a, b]| i64::from(a + b));
    let total = sizes.iter().sum::<i64>();
    assert_eq!(fourth.map(margin).iter().sum::<i64>(), constant);
    println!(
        "  Presence pairs 00/01/10/11: sizes {sizes:?}, margins {:?}; simultaneous lows 01/02/12 {both_low:?}.",
        fourth.map(margin)
    );

    let first_three = |a: usize, b: usize| {
        (0..3)
            .map(|i| margin(votes[i][2 * ((a >> i) & 1) + ((b >> i) & 1)]))
            .sum::<i64>()
    };
    let present =
        |a: usize, b: usize| first_three(a, b) + margin(fourth[2 * (a >> 3) + (b >> 3)]) > 0;
    // The full truth table is an oracle, not part of the reader's checkpoint.
    let mut signatures = [0u16; 16];
    for (a, signature) in signatures.iter_mut().enumerate() {
        for b in 0..16 {
            let high = present(a, b);
            let n = sizes[2 * (a >> 3) + (b >> 3)];
            assert_eq!(high, first_three(a, b) * total + constant * n > 0);
            assert_eq!(high, first_three(a, b) > 0 && (a | b) & 8 != 0);
            *signature |= u16::from(high) << b;
        }
    }
    let saved = |row: usize| staged(|i| row & (1 << i) != 0);
    let states = (0..16).filter(|&a| saved(a) == a).count();
    assert_eq!(states, 9);
    for a in 0..16 {
        for b in 0..16 {
            assert_eq!(present(a, b), present(saved(a), saved(b)));
            assert_eq!(signatures[a] == signatures[b], saved(a) == saved(b));
        }
    }

    let mut histogram = [0u64; 3];
    let mut errors = [0u64; 3];
    let mut previous = 0;
    for (i, row) in rows[RECORDED_TRAIN - 1..rows.len() - 1].iter().enumerate() {
        let mut reads = 0;
        let current = staged(|channel| {
            reads += 1;
            row[channel] >= cuts[channel]
        });
        histogram[reads - 2] += 1;
        if i != 0 {
            let t = RECORDED_TRAIN - 1 + i;
            let (a, b) = (key(t - 1), key(t));
            let high = present(previous, current);
            assert_eq!(high, present(a, b));
            let truth = tape.scoring[i + 1].target;
            for (n, action) in errors.iter_mut().zip([false, first_three(a, b) > 0, high]) {
                *n += u64::from(action != truth);
            }
        }
        previous = current;
    }
    assert_eq!(errors[0], original_loss);
    let reads = 2 * histogram[0] + 3 * histogram[1] + 4 * histogram[2];
    println!(
        "  Errors median/omit vote/presence {errors:?} at {} reads each; staged presence: {states} states, 2/3/4 reads {histogram:?}, {reads} total including setup.",
        4 * histogram.iter().sum::<u64>()
    );
    let [a, b, c] = [2904, 2905, 2906].map(key);
    assert_eq!(first_three(b, c), 80);
    assert_eq!(rows[2907].iter().sum::<u64>(), 10);
    let answers = [b, b & 7].map(|middle| [present(a, middle), present(middle, c)]);
    let truth = tape.scoring[2907 - RECORDED_TRAIN + 1].target;
    assert_eq!(answers, [[false, true], [false, false]]);
    assert!(!truth);
    println!("  Keep/clear presence at 2905: alerts at 2905/2906 {answers:?}; 2907 high? {truth}.");
    trial(rows, tape, fit);
}

// Here presence is used only at t. Unlike the per-channel vote, no later
// lookup consumes that bit. Both refinements share the last-four context.
fn trial(rows: &[[u64; 4]], tape: &Family, fit: &Fit) {
    let mut deeper = [[0u32; 2]; 32];
    let mut split = [[[0u32; 2]; 2]; 16];
    for (t, row) in rows.iter().enumerate().take(RECORDED_TRAIN - 1).skip(3) {
        let context = target_context(&tape.calibration, t);
        let truth = bit(tape.calibration[t + 1].target);
        split[context][bit(row[3] > 0)][truth] += 1;
        if t >= 4 {
            let older = bit(tape.calibration[t - 4].target);
            deeper[16 * older + context][truth] += 1;
        }
    }
    let reply = split.map(|group| group.map(|counts| choose(counts, fit.base)));
    let buy = split.map(|group| {
        let mass = group.iter().flatten().copied().sum::<u32>();
        let losses =
            group.map(|[low, high]| [high, low].map(|n| u64::from(n) * READ_PRICE_DENOMINATOR));
        price_read(&losses, u64::from(mass), 1).unwrap().buy
    });
    let names = ["last-four", "last-five", "presence", "priced presence"];
    println!(
        "  Trial errors {names:?}; presence can change {} contexts, worth buying in {} on calibration.",
        reply.iter().filter(|[a, b]| a != b).count(),
        buy.iter().filter(|&&v| v).count()
    );
    let mut history = target_context(&tape.calibration, RECORDED_TRAIN - 1);
    let mut serving = 0;
    let mut served_loss = 0;
    let mut extra_reads = 1; // one extra setup label keeps the fifth bit available
    let mut parent_loss = 0;
    for (phase, ticks) in [
        RECORDED_TRAIN..RECORDED_TRAIN + DAY,
        RECORDED_TRAIN + DAY..rows.len() - 1,
    ]
    .into_iter()
    .enumerate()
    {
        let mut errors = [0u64; 4];
        let mut reads = [0u64; 4];
        for t in ticks {
            let i = t - RECORDED_TRAIN + 1;
            history = ((history << 1) | bit(tape.scoring[i].target)) & 31;
            let context = history & 15;
            let parent = choose(fit.target[context], fit.base);
            let [absent, present] = reply[context];
            let staged = if absent == present {
                absent
            } else {
                reads[2] += 1;
                reply[context][bit(rows[t][3] > 0)]
            };
            assert_eq!(staged, reply[context][bit(rows[t][3] > 0)]);
            let priced = if buy[context] {
                assert_ne!(absent, present);
                reads[3] += 1;
                staged
            } else {
                parent
            };
            let actions = [parent, choose(deeper[history], fit.base), staged, priced];
            let truth = tape.scoring[i + 1].target;
            for (n, action) in errors.iter_mut().zip(actions) {
                *n += u64::from(action != truth);
            }
        }
        println!(
            "  {} serving {}: errors {errors:?}, staged/priced reads {}/{}.",
            if phase == 0 { "Day 3" } else { "Days 4-7" },
            names[serving],
            reads[2],
            reads[3]
        );
        parent_loss += errors[0];
        served_loss += errors[serving];
        if phase == 0 {
            extra_reads += reads[2]; // the priced requests are a subset
            reads[1] = 1;
            serving = (0..names.len())
                .min_by_key(|&j| errors[j] * READ_PRICE_DENOMINATOR + reads[j])
                .unwrap();
        } else {
            extra_reads += reads[serving];
        }
    }
    println!(
        "  Served {served_loss} vs {parent_loss} parent errors; {extra_reads} extra reads including trial, net {}/64 saved.",
        (parent_loss as i64 - served_loss as i64) * READ_PRICE_DENOMINATOR as i64
            - extra_reads as i64
    );
}
