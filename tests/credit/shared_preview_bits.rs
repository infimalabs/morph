//! Fixed fair tapes: peers share the bucket, not the sender's draw.
use super::{Masses, Owners, Trace, audit, install, interval, literal, notices, order, shared};

const BLOCK_COUNT: usize = 3;
const BLOCKS: u8 = (1 << BLOCK_COUNT) - 1;
const TWELVE_OWNERS: usize = 12;
const SIX_OWNERS: usize = 6;
const PAIR: usize = 2;
const SINGLE: usize = 1;

fn choose_side(mask: Owners, bit: usize) -> usize {
    if bit == 0 {
        mask.trailing_zeros() as usize
    } else {
        (Owners::BITS - 1 - mask.leading_zeros()) as usize
    }
}

fn finish<const D: usize>(s: Owners, bucket: Owners, hit: bool, bit: usize) -> (Owners, usize) {
    if hit {
        return (bucket, choose_side(s & bucket, bit));
    }
    let h = D / BLOCK_COUNT;
    let fallback = interval(0, h);
    let miss = choose_side(bucket & !s, bit);
    let rank = (interval(h, miss) & !s).count_ones() as usize;
    let omit = (0..h).filter(|i| s & (1 << i) != 0).nth(rank).unwrap();
    (fallback, omit)
}

fn fair_tapes<const D: usize>(width: usize) {
    let h = D / BLOCK_COUNT;
    let m = D - h;
    let rows = notices::<D>(m as u32);
    let mut paths = Masses::<D>::new();
    for (row, &s) in rows.iter().enumerate() {
        for (seed, start) in (h..D).step_by(width).enumerate() {
            let bucket = interval(start, start + width);
            for sender in 0..width {
                let hit = s & (1 << (start + sender)) != 0;
                for receiver in 0..width {
                    let (group, omit) = finish::<D>(s, bucket, hit, receiver);
                    let word = order::<D>(m, group, omit);
                    let prefix = word[..m].iter().fold(0, |mask, i| mask | (1 << i));
                    let paid = word[..D - 1].iter().fold(0, |mask, i| mask | (1 << i));
                    assert_eq!(prefix & group, 0);
                    let required = interval(0, D) ^ s;
                    assert!(literal::<D>(prefix, (h - 1) as u32, &|p| {
                        p == paid && p & required == required
                    }));
                    install(word, s);
                    let trace = Trace {
                        symbol: usize::from(hit),
                        word,
                    };
                    paths
                        .entry((seed, trace))
                        .or_insert_with(|| vec![0; rows.len()])[row] += 1;
                }
            }
        }
        // There are m*width equally likely tapes; privacy requires one
        // width-sized share per eligible omission, not just equal counts.
        assert_eq!(
            paths.values().map(|mass| mass[row]).sum::<usize>(),
            m * width
        );
    }
    audit(m, &rows, &paths, None);
}

#[test]
fn shared_preview_bounded_fair_tapes_finish_every_notice() {
    fair_tapes::<TWELVE_OWNERS>(PAIR); // Two shared bits and one private bit per peer.
    fair_tapes::<SIX_OWNERS>(PAIR); // One shared bit, same private tapes.
    fair_tapes::<TWELVE_OWNERS>(SINGLE); // Three shared bits, no private tapes.
}

#[test]
fn shared_preview_unrestricted_local_draws_make_one_shared_bit_sufficient() {
    // One fair shared bit chooses a four-owner block. Arbitrary uniform
    // draws can resample thirds here; the finite tape test cannot.
    const H: usize = TWELVE_OWNERS / BLOCK_COUNT;
    let [left, right]: [[usize; H]; 2] =
        std::array::from_fn(|block| std::array::from_fn(|i| (block + 1) * H + i));
    let m = TWELVE_OWNERS - H;
    let (rows, paths) = shared::<TWELVE_OWNERS>(m, &[&left, &right]);
    audit(m, &rows, &paths, None);
}

type Arms = [u8; 2];

fn allows_missing(states: [Arms; 2], missing: u8) -> bool {
    let [a, b] = states.map(|arms| arms.map(|arm| if arm & missing == 0 { arm } else { 0 }));
    let (left, right) = (a[0] | a[1], b[0] | b[1]);
    let required = BLOCKS ^ missing;
    left != 0
        && right != 0
        && (left | right) == required
        // Both surviving blocks need half of the probability. If one
        // dispatcher is forced to a single block, the other must avoid it.
        && (!left.is_power_of_two() || b.contains(&(required ^ left)))
        && (!right.is_power_of_two() || a.contains(&(required ^ right)))
}

fn isolated_arm(states: [Arms; 2]) -> bool {
    let [a, b] = states;
    (0..BLOCK_COUNT).map(|i| 1 << i).any(|block| {
        let mut uses = [a[0], a[1], b[0], b[1]]
            .into_iter()
            .filter(|mask| mask & block != 0);
        uses.next() == Some(block) && uses.next().is_none()
    })
}

#[test]
fn shared_preview_one_bit_must_leave_one_block_on_its_own_arm() {
    let arms = (1..=BLOCKS).flat_map(|a| {
        (1..=BLOCKS)
            .filter(move |&b| a & b == 0)
            .map(move |b| [a, b])
    });
    let [a, b, c] = std::array::from_fn(|i| 1 << i);
    assert!((0..BLOCK_COUNT).all(|i| allows_missing([[a, b], [a, c]], 1 << i)));
    assert!(!allows_missing([[a, b | c], [a, b | c]], b));
    for a in arms.clone() {
        for b in arms.clone() {
            let states = [a, b];
            if (0..BLOCK_COUNT).all(|i| allows_missing(states, 1 << i)) {
                assert!(isolated_arm(states), "{states:?}");
            }
        }
    }
}
