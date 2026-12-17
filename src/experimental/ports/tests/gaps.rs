use super::*;

mod budget;

#[test]
fn one_step_variance_splits_the_longest_gap_within_nine_eighths_of_even_spacing() {
    const W: i64 = 256;
    let whole = (W as u128).pow(2);
    let mut ticks = vec![0, W];
    loop {
        let lengths: Vec<i64> = ticks.windows(2).map(|t| t[1] - t[0]).collect();
        let n = lengths.len() as u128;
        let squares: u128 = lengths.iter().map(|&l| (l as u128).pow(2)).sum();
        assert!(8 * n * squares <= 9 * whole);
        assert_eq!(
            8 * n * squares == 9 * whole,
            n.is_multiple_of(3) && (n / 3).is_power_of_two()
        );
        assert_eq!(n * squares == whole, n.is_power_of_two());
        let mut found: Vec<Gap> = ticks
            .windows(2)
            .enumerate()
            .filter(|(_, t)| t[1] - t[0] >= 2)
            .map(|(left, t)| Gap::new(left, t[0]..t[1], (1, 1), left..left + 2).unwrap())
            .collect();
        sampling::rank(&mut found);
        let Some(top) = found.first() else { break };
        assert_eq!(
            top.ticks.end - top.ticks.start,
            *lengths.iter().max().unwrap()
        );
        ticks.insert(top.left + 1, top.middle);
    }
    assert!(ticks.iter().copied().eq(0..=W));
}

#[test]
fn the_first_samples_asked_for_fall_where_the_walk_is_rough() {
    // Steps of one count, then of eight from tick 512.
    let mut walk = vec![0_i64];
    for (t, coin) in noise(1024, 2, 7).into_iter().enumerate() {
        let size = if t < 512 { 1 } else { 8 };
        walk.push(walk[t] + (2 * coin - 1) * size);
    }
    let mut ticks: Vec<i64> = (0..=1024).step_by(32).collect();
    let mut asked = Vec::new();
    for _ in 0..16 {
        let values: Vec<i64> = ticks.iter().map(|&t| walk[t as usize]).collect();
        let top = &gaps(&ticks, &values).unwrap()[0];
        asked.push(top.middle);
        ticks.insert(top.left + 1, top.middle);
    }
    // As many as the rough half had gaps at the start.
    assert!(asked.iter().all(|&t| t > 512), "{asked:?}");
}

#[test]
fn gaps_refuse_unordered_ticks_and_skip_adjacent_samples() {
    assert_eq!(gaps(&[0, 2, 2], &[0, 1, 2]), Err(Error::Shape));
    assert_eq!(gaps(&[0, 2], &[0]), Err(Error::Shape));
    assert_eq!(gaps(&[5], &[1]), Ok(vec![]));
    let found = gaps(&[0, 1, 3], &[0, 4, 4]).unwrap();
    assert_eq!(found.len(), 1);
    // Squares 16 + 0 over 3 ticks. A sample at the one unsampled tick
    // removes all of σ² (2² − 1) / 6.
    assert_eq!(
        (
            found[0].left,
            found[0].middle,
            found[0].step,
            found[0].removes
        ),
        (1, 2, (16, 3), (8, 3))
    );
    let huge = gaps(&[0, 2, 4], &[i64::MIN, i64::MAX, i64::MIN]);
    assert_eq!(huge, Err(Error::Refused));
}

#[test]
fn gaps_rank_across_the_whole_signed_clock() {
    let tied = gaps(&[i64::MIN, 0, 2], &[7; 3]).unwrap();
    assert_eq!(tied[0].middle, i64::MIN / 2);
    assert_eq!(tied[1].middle, 1);

    let ticks = [i64::MIN, i64::MAX];
    let full = gaps(&ticks, &[0, 1]).unwrap();
    assert_eq!(full[0].middle, -1);
    assert_eq!(full[0].step, (1, u128::from(u64::MAX)));
    // The length fits, but four times the unscaled gain does not.
    assert_eq!(gaps(&ticks, &[0, 2]), Err(Error::Refused));
}

#[test]
fn the_same_pilot_can_favor_longest_first_or_ranked() {
    let pilot = [0, 4, 6, 8];
    let [a, b] = pilot
        .windows(2)
        .map(|pair| [pair[0], pair[1]])
        .max_by_key(|&[a, b]| b - a)
        .unwrap();
    let longest = (a + b) / 2;
    let score = |values: &[i64], tick| {
        let mut sampled = [pilot[0], pilot[1], pilot[2], pilot[3], tick];
        sampled.sort_unstable();
        sampled
            .windows(2)
            .map(|pair| {
                let (a, b) = (pair[0] as usize, pair[1] as usize);
                (a + 1..b)
                    .map(|t| {
                        let estimate = (values[a] * (b - t) as i64 + values[b] * (t - a) as i64)
                            / (b - a) as i64;
                        (values[t] - estimate).pow(2)
                    })
                    .sum::<i64>()
            })
            .sum::<i64>()
    };
    for (values, errors) in [
        ([0, 3, 6, 3, 0, 0, 0, 4, 8], [0, 54]),
        ([0, 0, 0, 0, 0, 0, 0, 8, 8], [16, 0]),
    ] {
        let observed = pilot.map(|t| values[t as usize]);
        assert_eq!(observed, [0, 0, 0, 8]);
        let ranked = gaps(&pilot, &observed).unwrap()[0].middle;
        assert_eq!([score(&values, longest), score(&values, ranked)], errors);
    }
}
