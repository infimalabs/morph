use super::{MIN, Role, Table, Verdict, View};
use morph::machine::Error;
use std::ops::RangeInclusive;

const SMALL: usize = 6;
const BOUND: usize = 12;

fn bits(word: &str) -> Vec<bool> {
    word.bytes().map(|b| b == b'1').collect()
}

fn words(size: usize) -> impl Iterator<Item = Vec<bool>> {
    (0..1 << size).map(move |word| (0..size).map(|i| word & (1 << i) != 0).collect())
}

fn rotations(word: &[bool]) -> impl Iterator<Item = impl Iterator<Item = &bool> + Clone> {
    (0..word.len()).map(|i| word[i..].iter().chain(&word[..i]))
}

// For exact size, wait for one turn and compare slices. No modeled worlds.
fn direct(word: &[bool]) -> Role {
    let (root, least) = rotations(word)
        .enumerate()
        .min_by(|a, b| a.1.clone().cmp(b.1.clone()))
        .unwrap();
    if rotations(word)
        .filter(|r| r.clone().eq(least.clone()))
        .count()
        > 1
    {
        Role::NoUnique
    } else if root == 0 {
        Role::Leader
    } else {
        Role::Follower
    }
}

struct Control {
    n: usize,
    stream: Vec<bool>,
    role: Role,
    copies: usize,
}

impl Control {
    fn all(max: usize) -> Vec<Self> {
        (MIN..=max)
            .flat_map(words)
            .map(|word| Self {
                n: word.len(),
                stream: word
                    .iter()
                    .copied()
                    .cycle()
                    .take(stream_bound(max))
                    .collect(),
                role: direct(&word),
                copies: rotations(&word).filter(|r| r.clone().eq(&word)).count(),
            })
            .collect()
    }
}

// Two streams of lengths n and m repeat jointly after lcm(n, m).
fn stream_bound(max: usize) -> usize {
    max * (max - 1)
}

fn literal(worlds: &[Control], sizes: RangeInclusive<usize>, prefix: &[bool]) -> (Verdict, usize) {
    let matching: Vec<_> = worlds
        .iter()
        .filter(|w| sizes.contains(&w.n) && w.stream.starts_with(prefix))
        .collect();
    let count = matching.iter().map(|w| w.copies).sum();
    let result = match matching.first() {
        None => Verdict::Inconsistent,
        Some(first) if matching.iter().all(|w| w.role == first.role) => {
            Verdict::Settled(first.role)
        }
        Some(_)
            if matching.iter().any(|a| {
                matching
                    .iter()
                    .all(|b| a.stream != b.stream || a.role == b.role)
            }) =>
        {
            Verdict::NeedBit
        }
        Some(_) => Verdict::Ambiguous,
    };
    (result, count)
}

// These are the physical transmitters. Each sends its old bit; every receiver
// gets its neighbor's old bit, even if the sender has already settled a role.
struct Wire(Vec<bool>);

impl Wire {
    fn round(&mut self) {
        self.0.rotate_left(1);
    }
}

#[test]
fn every_small_word_and_root_matches_direct_completions() {
    let table = Table::new(SMALL, false);
    let permuted = Table::new(SMALL, true);
    let controls = Control::all(SMALL);
    let mut cases = 0;
    let mut six = (0, 0);
    for size in MIN..=SMALL {
        for word in words(size) {
            let mut leaders = 0;
            for root in 0..size {
                let mut wire = Wire(word.clone());
                let mut prefix = Vec::new();
                let mut actual = View::restore(&table, &[]).unwrap();
                let mut reordered = View::restore(&permuted, &[]).unwrap();
                for _ in 0..stream_bound(SMALL) {
                    let bit = wire.0[root];
                    prefix.push(bit);
                    actual.observe(bit).unwrap();
                    reordered.observe(bit).unwrap();
                    for sizes in [size..=size, MIN..=SMALL] {
                        let (expected, count) = literal(&controls, sizes.clone(), &prefix);
                        assert_eq!(
                            actual.verdict(sizes.clone()),
                            expected,
                            "{sizes:?} {prefix:?}"
                        );
                        assert_eq!(reordered.verdict(sizes.clone()), expected);
                        assert_eq!(
                            actual
                                .candidates
                                .possibilities()
                                .filter(|&(i, _)| sizes.contains(&table.openings[i].size))
                                .count(),
                            count
                        );
                    }
                    wire.round();
                }
                leaders +=
                    usize::from(actual.verdict(size..=size) == Verdict::Settled(Role::Leader));
                cases += 1;
            }
            assert!(leaders <= 1);
            if size == SMALL {
                if leaders == 1 { six.0 += 1 } else { six.1 += 1 }
            }
        }
    }
    assert_eq!(cases, 632);
    assert_eq!(six, (54, 10));
    println!(
        "{cases} word/root cases through {SMALL}; size six: {} unique, {} periodic",
        six.0, six.1
    );
}

fn first_verdict(table: &Table, sizes: RangeInclusive<usize>, word: &str) -> (usize, Verdict) {
    let mut wire = Wire(bits(word));
    let mut view = View::restore(table, &[]).unwrap();
    for round in 0..stream_bound(*sizes.end()) {
        view.observe(wire.0[0]).unwrap();
        let verdict = view.verdict(sizes.clone());
        if verdict != Verdict::NeedBit {
            return (round, verdict);
        }
        wire.round();
    }
    panic!("different periodic streams survived their full joint period");
}

#[test]
fn unknown_size_needs_the_first_justified_verdict_not_the_first_collision() {
    let table = Table::new(BOUND, false);
    let word = "001011";
    let doubled = "001011001011";
    let seven = "0010111";
    let prefix = bits("00101100101");
    let mut before = View::restore(&table, &prefix).unwrap();
    assert_eq!(before.verdict(MIN..=11), Verdict::NeedBit);
    // Size 6 at this root is a leader; the length-11 completion is a follower.
    assert_eq!(before.verdict(6..=6), Verdict::Settled(Role::Leader));
    assert_eq!(before.verdict(11..=11), Verdict::Settled(Role::Follower));
    assert_eq!(
        first_verdict(&table, MIN..=11, word),
        (11, Verdict::Settled(Role::Leader))
    );
    assert_eq!(
        first_verdict(&table, MIN..=12, word),
        (11, Verdict::Ambiguous)
    );
    assert_eq!(
        first_verdict(&table, MIN..=12, doubled),
        (11, Verdict::Ambiguous)
    );

    let mut mixed = View::restore(&table, &bits(word)).unwrap();
    assert_eq!(mixed.verdict(MIN..=12), Verdict::NeedBit);
    assert_eq!(mixed.verdict(7..=7), Verdict::NeedBit);
    mixed.observe(true).unwrap();
    assert_eq!(mixed.verdict(7..=7), Verdict::Settled(Role::Leader));
    let (round, verdict) = first_verdict(&table, MIN..=12, seven);
    assert_eq!(verdict, Verdict::Settled(Role::Leader));
    println!(
        "001011: 11 rounds for leader under N=11, ambiguity under N=12; 0010111: {round} rounds for leader under N=12"
    );
    println!(
        "N=12 table: {} opening rows, {} stream classes",
        table.openings.len(),
        table
            .stream
            .classes()
            .iter()
            .enumerate()
            .filter(|&(i, class)| i == *class)
            .count()
    );

    let mut tied = View::restore(&table, &bits(doubled)).unwrap();
    let compatible: Vec<_> = tied
        .candidates
        .possibilities()
        .map(|(i, _)| {
            let opening = table.openings[i];
            (opening.size, opening.word, opening.role)
        })
        .collect();
    // Same infinite stream; both original roots of the double remain.
    assert_eq!(
        compatible,
        [
            (6, 0b001011, Role::Leader),
            (12, 0b001011001011, Role::NoUnique),
            (12, 0b001011001011, Role::NoUnique),
        ]
    );
    assert_eq!(tied.verdict(12..=12), Verdict::Settled(Role::NoUnique));
    assert_eq!(tied.verdict(7..=7), Verdict::Inconsistent);
    assert_eq!(tied.verdict(MIN..=12), Verdict::Ambiguous);
    assert_eq!(tied.verdict(6..=6), Verdict::Settled(Role::Leader));
    assert_eq!(tied.observe(true), Err(Error::Contradiction)); // next bit is zero in every survivor
    tied.observe(false).unwrap();
    assert_eq!(tied.verdict(MIN..=12), Verdict::Ambiguous);
}

#[test]
fn early_follower_still_forwards_after_a_local_restart() {
    let table = Table::new(MIN, false);
    let producer = Table::new(MIN, true);
    let mut wire = Wire(bits("100"));
    let mut local: [_; MIN] = std::array::from_fn(|_| View::restore(&producer, &[]).unwrap());
    let mut saved: [Vec<bool>; 2] = std::array::from_fn(|_| Vec::new());
    for expected in [Verdict::NeedBit, Verdict::Settled(Role::Follower)] {
        for (prefix, &bit) in saved.iter_mut().zip(&wire.0) {
            prefix.push(bit);
        }
        for (view, &bit) in local.iter_mut().zip(&wire.0) {
            view.observe(bit).unwrap();
        }
        assert_eq!(local[0].verdict(MIN..=MIN), expected);
        wire.round();
    }
    assert_eq!(local[1].verdict(MIN..=MIN), Verdict::NeedBit);
    let mut resumed = View::restore(&table, &saved[0]).unwrap();
    let mut resumed_leader = View::restore(&table, &saved[1]).unwrap();
    assert_eq!(resumed_leader.verdict(MIN..=MIN), Verdict::NeedBit);
    assert_eq!(resumed.verdict(MIN..=MIN), Verdict::Settled(Role::Follower));
    for (view, &bit) in local.iter_mut().zip(&wire.0) {
        view.observe(bit).unwrap();
    }
    resumed.observe(wire.0[0]).unwrap();
    resumed_leader.observe(wire.0[1]).unwrap();
    assert_eq!(resumed.verdict(MIN..=MIN), local[0].verdict(MIN..=MIN));
    assert_eq!(local[1].verdict(MIN..=MIN), Verdict::Settled(Role::Leader));
    assert_eq!(
        resumed_leader.verdict(MIN..=MIN),
        Verdict::Settled(Role::Leader)
    );
    assert_eq!(
        local[2].verdict(MIN..=MIN),
        Verdict::Settled(Role::Follower)
    );
    assert_eq!(
        first_verdict(&table, MIN..=MIN, "000"),
        (2, Verdict::Settled(Role::NoUnique))
    );
    assert_eq!(
        first_verdict(&table, MIN..=MIN, "111"),
        (2, Verdict::Settled(Role::NoUnique))
    );
    let mut later = View::restore(&table, &bits("1001")).unwrap();
    assert_eq!(later.verdict(MIN..=MIN), Verdict::Settled(Role::Follower));
    assert!(matches!(
        View::restore(&table, &bits("1000")),
        Err(Error::Contradiction)
    ));
    println!("100: follower after one round; all roles after two rounds and six bit transmissions");
}
