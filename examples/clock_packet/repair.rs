//! One lost label on a two-label clock with distinct costs. The unfilled
//! ticks name the label; the complete word's position sum names the place.

use super::{Clock, Frame};
use std::collections::HashMap;
use std::error::Error;

/// Sum of the one-based places of label B.
pub(super) fn position_sum(word: &[u8]) -> usize {
    let places = word.iter().enumerate().filter(|&(_, &label)| label == b'B');
    places.map(|(at, _)| at + 1).sum()
}

fn count_b(word: &[u8]) -> usize {
    word.iter().filter(|&&label| label == b'B').count()
}

/// Tag values that separate every word one loss could have come from, for a
/// complete word with `a` and `b` labels: the other label's count, plus one.
pub(super) fn tag_values(a: usize, b: usize) -> usize {
    let lost_a = if a > 0 { b + 1 } else { 1 };
    let lost_b = if b > 0 { a + 1 } else { 1 };
    lost_a.max(lost_b)
}

/// Which label `seen` lacks, by the ticks it leaves unfilled. Refuses a
/// clock whose labels number other than two or share a cost.
pub(super) fn missing(clock: Clock, deadline: usize, seen: &[u8]) -> Option<usize> {
    let &[a, b] = clock.costs else { return None };
    let mut spent = 0;
    for &label in seen {
        spent += *clock.costs.get(usize::from(label.checked_sub(b'A')?))?;
    }
    let short = deadline.checked_sub(spent)?;
    (a != b).then(|| clock.costs.iter().position(|&cost| cost == short))?
}

/// The word `seen` was before its one loss, from the complete word's
/// position sum modulo `values`.
pub(super) fn restore(
    clock: Clock,
    deadline: usize,
    seen: &[u8],
    tag: usize,
    values: usize,
) -> Option<Vec<u8>> {
    let label = missing(clock, deadline, seen)?;
    if tag >= values {
        return None;
    }
    let (sum, b) = (position_sum(seen), count_b(seen));
    // How many of the other label stand left of the lost one.
    let (other, others, left) = if label == 0 {
        (b'B', b, (sum + b + values - tag) % values)
    } else {
        let before = (sum + b + 1) % values;
        (b'A', seen.len() - b, (tag + values - before) % values)
    };
    if left > others {
        return None;
    }
    let mut places = seen.iter().enumerate().filter(|&(_, &l)| l == other);
    let at = match left.checked_sub(1) {
        None => 0,
        Some(earlier) => places.nth(earlier)?.0 + 1,
    };
    let mut word = seen.to_vec();
    word.insert(at, b'A' + label as u8);
    Some(word)
}

/// Every complete word at a deadline, by a direct walk in label order.
fn complete(costs: &[usize], left: usize, word: &mut Vec<u8>, all: &mut Vec<Vec<u8>>) {
    if left == 0 {
        all.push(word.clone());
        return;
    }
    for (label, &cost) in costs.iter().enumerate() {
        if cost <= left {
            word.push(b'A' + label as u8);
            complete(costs, left - cost, word, all);
            word.pop();
        }
    }
}

/// A book whose words survive one loss with no tag sent: of the complete
/// words with each count of B, the largest class of position sums modulo
/// `values(a, b)`. Returns the words and each count's agreed class.
fn book(
    costs: &[usize],
    deadline: usize,
    values: impl Fn(usize, usize) -> usize,
) -> (Vec<Vec<u8>>, Vec<usize>) {
    let mut words = Vec::new();
    complete(costs, deadline, &mut Vec::new(), &mut words);
    let modulus = |word: &[u8]| values(word.len() - count_b(word), count_b(word));
    let most = words.iter().map(|word| count_b(word)).max().unwrap_or(0);
    let mut tally = vec![Vec::new(); most + 1];
    for word in &words {
        let classes: &mut Vec<usize> = &mut tally[count_b(word)];
        classes.resize(modulus(word), 0);
        classes[position_sum(word) % modulus(word)] += 1;
    }
    let largest = |classes: &Vec<usize>| {
        let most = classes.iter().max().copied().unwrap_or(0);
        classes.iter().position(|&size| size == most).unwrap_or(0)
    };
    let agreed: Vec<usize> = tally.iter().map(largest).collect();
    words.retain(|word| position_sum(word) % modulus(word) == agreed[count_b(word)]);
    (words, agreed)
}

struct Sweep {
    losses: usize,
    ambiguous: usize,
    largest: usize,
    restored: usize,
}

/// Lose each label of each word in turn. `tag` gives the receiver's tag and
/// its number of values for a complete word.
fn sweep(
    clock: Clock,
    deadline: usize,
    words: &[Vec<u8>],
    tag: impl Fn(&[u8]) -> (usize, usize),
) -> Sweep {
    let lose = |word: &[u8], at: usize| [&word[..at], &word[at + 1..]].concat();
    let mut sources: HashMap<Vec<u8>, usize> = HashMap::new();
    for word in words {
        for at in 0..word.len() {
            // Losing any label of a run leaves the same word; count it once.
            if at == 0 || word[at] != word[at - 1] {
                *sources.entry(lose(word, at)).or_default() += 1;
            }
        }
    }
    let mut result = Sweep {
        losses: 0,
        ambiguous: 0,
        largest: 0,
        restored: 0,
    };
    for word in words {
        let (tag, values) = tag(word);
        for at in 0..word.len() {
            let seen = lose(word, at);
            result.losses += 1;
            result.ambiguous += usize::from(sources[&seen] > 1);
            result.largest = result.largest.max(sources[&seen]);
            let back = restore(clock, deadline, &seen, tag, values);
            result.restored += usize::from(back.as_deref() == Some(word.as_slice()));
        }
    }
    result
}

/// Shortest deadline at which a tagless book holds every payload, checked
/// by losing every label of every word in it.
fn tagless(clock: Clock, frame: &Frame, values: impl Fn(usize, usize) -> usize + Copy) -> usize {
    let mut deadline = frame.ticks();
    loop {
        let (words, agreed) = book(clock.costs, deadline, values);
        if words.len() as u128 >= frame.payloads {
            let tag = |word: &[u8]| {
                let b = count_b(word);
                (agreed[b], values(word.len() - b, b))
            };
            let swept = sweep(clock, deadline, &words, tag);
            assert_eq!(swept.restored, swept.losses);
            return deadline;
        }
        deadline += 1;
    }
}

// A fixed deadline permits only O(T) binary count pairs, even for a 64-bit payload.
fn tag_sizes(deadline: usize, ca: usize, cb: usize) -> (usize, usize) {
    (0..=deadline / cb)
        .filter_map(|b| {
            let left = deadline - b * cb;
            left.is_multiple_of(ca).then(|| {
                let a = left / ca;
                (tag_values(a, b), a + b + 1)
            })
        })
        .fold((1, 1), |(known, classical), (x, y)| {
            (known.max(x), classical.max(y))
        })
}

// Insert before all labels, then slide across the word. Crossing an equal
// label reproduces the same word; only a different label creates a candidate.
fn candidates(frame: &Frame, seen: &[u8], lost: u8) -> (usize, usize) {
    let mut word = Vec::with_capacity(seen.len() + 1);
    word.push(lost);
    word.extend_from_slice(seen);
    let mut counts = (1, usize::from(frame.decode(&word).is_some()));
    for (i, &label) in seen.iter().enumerate() {
        word.swap(i, i + 1);
        if label != lost {
            counts.0 += 1;
            counts.1 += usize::from(frame.decode(&word).is_some());
        }
    }
    counts
}

const CENSUS_BITS: u32 = 8;

pub(super) fn report(clock: Clock, bits: u32, payload: u64) -> Result<(), Box<dyn Error>> {
    let &[ca, cb] = clock.costs else {
        return Err("needs two labels of distinct cost".into());
    };
    if ca == cb {
        return Err("needs two labels of distinct cost".into());
    }
    if bits == 0 {
        return Err("empty frame has no label to delete".into());
    }
    let frame = Frame::new(clock, bits)?;
    let deadline = frame.ticks();
    let (values, classical) = tag_sizes(deadline, ca, cb);
    let mut word = Vec::with_capacity(deadline / ca.min(cb));
    frame.encode(payload, &mut word)?;
    let tag = position_sum(&word) % values;
    println!(
        "{}, {bits} bits, {deadline} ticks: {payload} is {}, position sum {tag} of {values}",
        clock.name,
        std::str::from_utf8(&word)?
    );
    for at in (0..word.len()).filter(|&at| at == 0 || word[at] != word[at - 1]) {
        let seen = [&word[..at], &word[at + 1..]].concat();
        let (total, assigned) = candidates(&frame, &seen, word[at]);
        let back = restore(clock, deadline, &seen, tag, values).ok_or("not restored")?;
        println!(
            "  saw {:<w$} timing alone leaves {:>2} words, {:>2} of them payloads; the sum restores {} = {}",
            std::str::from_utf8(&seen)?,
            total,
            assigned,
            std::str::from_utf8(&back)?,
            frame
                .decode(&back)
                .ok_or("restored word is not a payload")?,
            w = word.len()
        );
    }
    // Outside the one-loss contract: two adjacent A's leave one B's worth
    // of ticks. Report the actual decoder result, not just the cost collision.
    if 2 * ca == cb
        && let Some(at) = word.windows(2).position(|pair| pair == b"AA")
    {
        let seen = [&word[..at], &word[at + 2..]].concat();
        if let Some(wrong) = restore(clock, deadline, &seen, tag, values) {
            println!(
                "two A labels lost: saw {}; one-loss repair returned {} instead of {}",
                std::str::from_utf8(&seen)?,
                std::str::from_utf8(&wrong)?,
                std::str::from_utf8(&word)?,
            );
        }
    }

    let ticks = |n: usize| Frame::for_values(clock, n as u128).ticks();
    println!(
        "tag sent in its own frame: {values} values, {} ticks more; without timing {classical} values, {} ticks more",
        ticks(values),
        ticks(classical)
    );
    if bits > CENSUS_BITS {
        println!("one-word repair only; exhaustive census limited to {CENSUS_BITS} bits");
        return Ok(());
    }
    let mut all = Vec::new();
    complete(clock.costs, deadline, &mut Vec::new(), &mut all);
    let fixed = |word: &[u8]| (position_sum(word) % values, values);
    for (name, words) in [
        ("payload words", &all[..1 << bits]),
        ("complete words", &all[..]),
    ] {
        let swept = sweep(clock, deadline, words, fixed);
        println!(
            "every loss of {} {name}: {} losses, {} ambiguous by timing alone, at most {} words fit one; the sum restores {}",
            words.len(),
            swept.losses,
            swept.ambiguous,
            swept.largest,
            swept.restored
        );
    }
    println!(
        "no tag, a book that repairs itself: {} ticks with timing, {} without; plain frame {deadline}",
        tagless(clock, &frame, tag_values),
        tagless(clock, &frame, |a, b| a + b + 1)
    );
    Ok(())
}
