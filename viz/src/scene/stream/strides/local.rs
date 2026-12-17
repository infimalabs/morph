use super::{ORDER, Race, STRIDES, Score, TRIAL, frame, score};
use morph::experimental::stream::Chain;

mod gap;

// Every candidate width divides TRIAL. In the score ring, slots congruent
// to the next write slot have the same position as the next unread word.
fn local(race: &Race, seat: &mut Option<usize>, joint: Option<usize>) -> Option<usize> {
    let arm = (*seat).or(joint)?;
    let k = STRIDES[arm];
    let passes = |r| {
        let net: i16 = race.scores[r..]
            .iter()
            .step_by(k)
            .map(|row| i16::from(row[arm]))
            .sum();
        4 * net >= 3 * (TRIAL / k) as i16
    };
    if passes(race.slot % k) {
        *seat = Some(arm);
        Some(arm)
    } else {
        *seat = (0..k).any(passes).then_some(arm);
        None
    }
}

#[derive(Default, Clone, Copy)]
struct Run {
    total: Score,
    tail: usize,
}

impl Run {
    fn wait(self) -> Option<usize> {
        let Score {
            right,
            wrong,
            withheld,
        } = self.total;
        (self.tail >= 9).then_some(right + wrong + withheld - self.tail)
    }
}

#[test]
fn blind_strides_keep_the_sound_positions() {
    let mut race = Race::new();
    let mut chain = Chain::new(ORDER, 0).unwrap();
    let mut seat = None;
    let mut first = None;
    let mut clock = 0;
    let mut read = |name: &str, words: &[i64]| {
        let mut positions = [[Run::default(); 7]; 3];
        for &word in words {
            let joint = race.choice();
            let chosen = local(&race, &mut seat, joint);
            if let Some(i) = chosen {
                first.get_or_insert((clock, STRIDES[i]));
            }
            let shared = score(chain.forecast(), word);
            let arms = race.push(word);
            let selected = |i: Option<usize>| i.map_or(0, |i| arms[i]);
            let choices = [selected(joint), selected(chosen), shared];
            // Only this tally knows the generating width. A deletion never
            // realigns the receiving clock to the generator's phase names.
            for (run, hit) in positions[clock % 3]
                .iter_mut()
                .zip(arms.into_iter().chain(choices))
            {
                run.total.add(hit);
                run.tail = if hit == 1 { run.tail + 1 } else { 0 };
            }
            chain.push(word);
            clock += 1;
        }
        for (i, runs) in positions.iter().enumerate() {
            print!("{name} {i}: 1 2 3 6 joint local Chain");
            for run in runs {
                let Score {
                    right,
                    wrong,
                    withheld,
                } = run.total;
                print!("  {right}/{wrong}/{withheld}:");
                match run.wait() {
                    Some(n) => print!("{n}"),
                    None => print!("-"),
                }
            }
            println!();
        }
        positions
    };
    let clean: Vec<_> = (0..90).flat_map(frame).collect();
    for runs in read("clean", &clean) {
        assert_eq!(runs[0].total.right, 0);
        assert!(runs[2].tail >= 9 && runs[3].tail >= 9);
        assert_eq!(runs[4].total, runs[5].total);
        assert!(runs[6].tail >= 9);
    }
    let mut dirty = clean.clone();
    for (i, x) in dirty.iter_mut().skip(1).step_by(3).enumerate() {
        *x += 1 + (morph::turn::golden(i as u64) >> 62) as i64;
    }
    let disrupted = read("dirty", &dirty);
    let restored = read("restored", &clean);
    for i in [0, 2] {
        assert!(disrupted[i][4].total.withheld > 0);
        for block in [&disrupted, &restored] {
            assert_eq!(block[i][5].total.right, 90);
            assert_eq!(block[i][6].total.right, 90);
        }
    }
    assert!(disrupted[1][5].total.wrong > 0 && disrupted[1][5].total.withheld > 0);
    assert!(restored[1][5].wait().is_some_and(|n| n > 0));
    let stuck: Vec<_> = clean
        .chunks_exact(3)
        .flat_map(|row| [row[0], 0, row[2]])
        .collect();
    for block in [read("stuck", &stuck), read("released", &clean)] {
        assert_eq!(block[0][5].total.right, 90);
        assert_eq!(block[2][5].total.right, 90);
        assert!(block[1][5].total.wrong > 0 && block[1][5].tail >= 9);
    }
    let shifted: Vec<_> = (1..=90).flat_map(frame).collect();
    for block in [read("jump", &shifted), read("omission", &shifted[1..])] {
        for runs in block {
            for run in &runs[4..=5] {
                assert!(run.wait().is_some_and(|n| n > 0));
            }
        }
    }
    assert_eq!(first, Some((105, 3)));
}

#[test]
fn blind_strides_cannot_tell_a_deletion_from_rewiring() {
    const CUT: usize = 90 * 3;
    // Only the scorer gets the transmitting slot, before the possible loss.
    let dropped = (0..).flat_map(frame).enumerate().filter(|&(t, _)| t != CUT);
    let rewired = (0..)
        .flat_map(|r| {
            let [a, b, c] = frame(r);
            if 3 * r < CUT {
                [a, b, c]
            } else {
                [b, c, frame(r + 1)[0]]
            }
        })
        .enumerate();
    let reader = || {
        let mut race = Race::new();
        let mut seat = None;
        let mut chain = Chain::new(ORDER, 0).unwrap();
        move |word| {
            let joint = race.choice();
            let chosen = local(&race, &mut seat, joint);
            let offer = |arm: usize| race.forecast(STRIDES[arm]);
            let common = joint.and_then(offer);
            let separate = if chosen == joint {
                common
            } else {
                chosen.and_then(offer)
            };
            let issued = [common, separate, chain.forecast()];
            race.push(word);
            chain.push(word);
            issued
        }
    };
    let (mut left, mut right) = (reader(), reader());
    let mut disturbed = [false; 3];
    let mut tail = [0; 3];
    let mut previous = None;
    for ((t, x), (u, y)) in dropped.zip(rewired).take(2 * CUT) {
        assert_eq!(x, y);
        let issued = left(x);
        assert_eq!(issued, right(y));
        if u < CUT {
            assert_eq!(t, u);
            previous = Some(t % 2);
            continue;
        }
        for (i, forecast) in issued.into_iter().enumerate() {
            if forecast == Some(x) {
                tail[i] += 1;
            } else {
                disturbed[i] = true;
                tail[i] = 0;
            }
        }
        assert_ne!(t % 3, u % 3);
        // Synchronized parity separates. A duplicate downstream and a
        // clock first seen after the seam with free phase do not.
        let observe = |slot: usize, phase: usize, word| (word, word, (slot + phase) % 2);
        assert_ne!(observe(t, 0, x), observe(u, 0, y));
        assert_eq!(observe(t, 0, x), observe(u, 1, y));
        if u == CUT {
            assert_eq!(previous, Some(t % 2));
            assert_ne!(previous, Some(u % 2));
        }
    }
    assert_eq!(disturbed, [true; 3]);
    assert!(tail.iter().all(|&n| n >= 27));
    println!("unbroken scalar hits after the seam, joint/local/Chain: {tail:?}");
}
