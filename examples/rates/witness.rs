use super::allocation::{Rule::Dial, divide, movement};

pub fn show() {
    // Exact comparison: 64*(9k)/(512+k) - k = k*(64-k)/(512+k).
    // Vary the entire represented state at a full cap, not just one hand-picked k.
    for k in 0..=64_u64 {
        let next = divide([9.0 * k as f64, 8.0 * (64 - k) as f64], 64, Dial)[0];
        let twice = 2 * k * (64 - k);
        let den = 512 + k;
        assert_eq!(next == k, twice < den || (twice == den && k % 2 == 0));
    }
    let step = |k: u64| divide([9.0 * k as f64, 8.0 * (64 - k) as f64], 64, Dial)[0];
    let growing = divide([4.0 * 1.125_f64.powi(8), 60.0], 64, Dial)[0];
    let frozen = (0..8).fold(4, |k, _| step(k));
    println!(
        "9/8 growth at cap 64: rounded 4 -> {}, 5 -> {}; after 8 ticks dial={growing}, rounded={frozen}",
        step(4),
        step(5)
    );
    // Tie at 2^4 = 16. Compare whole counts at every prefix, not only the last.
    let mut crosses = [None; 2];
    for t in 0..=6 {
        let faster = 1_u64 << t;
        for (first, cap) in crosses.iter_mut().zip([16, 1]) {
            let [slow, fast] = divide([16.0, faster as f64], cap, Dial);
            if fast > slow {
                first.get_or_insert(t);
            }
            if cap == 16 && (3..=5).contains(&t) {
                println!("crossing tick {t}: exact demand=16:{faster}, slots={slow}:{fast}");
                assert_eq!(fast.cmp(&slow), faster.cmp(&16));
            }
        }
    }
    assert_eq!(crosses, [Some(5), Some(4)]);
    println!(
        "strict crossover: real tick 5; 16 slots tick {}; one slot tick {} (tie owned by second)",
        crosses[0].unwrap(),
        crosses[1].unwrap()
    );
    let flat = divide([1.0, 2.0, 1.0], 2, Dial);
    assert_eq!(flat, [0, 2, 0]);
    let w = [1.0, 1.0, 1.0, 1024.0];
    let raw = divide(w, 32, Dial);
    let floor = divide(w, 28, Dial).map(|g| g + 1);
    println!("32 slots: unconstrained {raw:?}; reserve one per branch {floor:?}");
    let mut old = [1; 32];
    old[31] = 0;
    let mut new = [1; 32];
    new[0] = 0;
    let (row, free) = movement(old, new);
    assert_eq!((row, free), (31, 1));
    println!("one slot transferred: row changes {row} owners; free placement changes {free}");
}
