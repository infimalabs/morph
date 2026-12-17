//! One affine lap is linear after appending a fixed 1. At most 24 + 24
//! contacts, the outside mirror and that extra register give dimension ≤50.
//! On a pair of laps the difference of the two reads is a linear observation
//! in dimension ≤100. Cayley–Hamilton holds over Z/2^k, and the characteristic
//! polynomial is monic: 100 consecutive zero differences force all later ones.
//! This is a bound on the proof, not a claim of period 100.
use super::super::{Label, Row, Target, cases};
use super::run;

const LIMIT: usize = 100;
const MASK: i128 = u32::MAX as i128;

// Zeros below the first changed bit agree at every tick of this prefix.
fn required(a: &[i128], b: &[i128]) -> u32 {
    let changed = a.iter().zip(b).fold(0, |bits, (x, y)| bits | (x ^ y));
    assert_ne!(changed, 0, "even all 32 bits agree");
    changed.trailing_zeros() + 1
}

type Witness<'a> = (u32, Label<'a>, Label<'a>);

struct Survey<'a> {
    prefix: Witness<'a>,
    last: Witness<'a>,
    // Indexed by width minus one: tied pairs, permanent pairs, latest split.
    counts: [(usize, usize, usize); 32],
    latest_parity: Option<(usize, Label<'a>, Label<'a>)>,
}

fn survey<'a>(rows: &'a [Row], tapes: &[[i128; LIMIT]], target: Target, end: usize) -> Survey<'a> {
    let label = |i: usize| target.label(&rows[i]);
    let mut prefix = (0, 0, 0);
    let mut last = (0, 0, 0);
    let mut counts = [(0, 0, 0); 32];
    let mut late_pair = None;
    let mut blind_pair = None;
    for (i, a) in tapes.iter().enumerate() {
        for (j, b) in tapes[..i].iter().enumerate() {
            if label(i) == label(j) {
                continue;
            }
            let bits = required(&a[..end], &b[..end]);
            prefix = prefix.max((bits, i, j));
            last = last.max((required(&a[end - 1..end], &b[end - 1..end]), i, j));
            for width in 1..bits {
                let (ties, permanent, latest) = &mut counts[width as usize - 1];
                *ties += 1;
                let mask = (1i128 << width) - 1;
                let split = (end..LIMIT).find(|&t| (a[t] ^ b[t]) & mask != 0);
                if let Some(t) = split {
                    *latest = (*latest).max(t + 1);
                    if width == 1 {
                        late_pair = late_pair.max(Some((t + 1, i, j)));
                    }
                } else {
                    *permanent += 1;
                    if width == 1 {
                        blind_pair.get_or_insert((i, j));
                    }
                }
            }
        }
    }
    let case = |i: usize| Target::Order.label(&rows[i]);
    for (mode, (bits, i, j)) in [("prefix", prefix), ("last", last)] {
        println!(
            "{target:?} through {end}, {mode} needs {bits} bits: {:?} vs {:?}",
            case(i),
            case(j)
        );
        let start = if mode == "last" { end - 1 } else { 0 };
        let equal =
            |width| (start..end).all(|t| (tapes[i][t] ^ tapes[j][t]) & ((1i128 << width) - 1) == 0);
        assert!(equal(bits - 1));
        assert!(!equal(bits));
    }
    for (k, &(ties, permanent, latest)) in counts[..prefix.0 as usize].iter().enumerate() {
        println!(
            "{} bits: {ties} tied pairs, {permanent} permanent, last late split {latest}",
            k + 1
        );
    }
    if let Some((tick, i, j)) = late_pair {
        println!("parity: {:?} and {:?} separate at {tick}", case(i), case(j));
        for row in [i, j] {
            println!("{:?}", &tapes[row].map(|x| x & 1)[..tick]);
        }
    }
    if let Some((i, j)) = blind_pair {
        println!(
            "parity: {:?} and {:?} agree forever: {:?} …",
            case(i),
            case(j),
            &tapes[i].map(|x| x & 1)[..end]
        );
    }
    let witness = |(bits, i, j)| (bits, case(i), case(j));
    Survey {
        prefix: witness(prefix),
        last: witness(last),
        counts,
        latest_parity: late_pair.map(|(tick, i, j)| (tick, case(i), case(j))),
    }
}

#[test]
fn how_much_of_each_return_is_needed() {
    let rows = cases();
    let tapes: Vec<_> = rows
        .iter()
        .map(|r| {
            let tape = run::<LIMIT>(r.name, &r.q, MASK);
            assert_eq!(tape[..r.u.len()], r.u.map(|x| x & MASK));
            tape
        })
        .collect();
    let by_type = survey(&rows, &tapes, Target::Type, 9);
    let by_order = survey(&rows, &tapes, Target::Order, 13);
    for result in [&by_type, &by_order] {
        let prefix: Witness = (5, ("24A1", &[1; 24]), ("8A3", &[2; 8]));
        assert_eq!(result.prefix, prefix);
        assert_eq!(result.counts[3..5], [(1, 1, 0), (0, 0, 0)]);
        let late: (usize, Label, Label) = (24, ("A24", &[1]), ("D24", &[]));
        assert_eq!(result.latest_parity, Some(late));
    }
    let ninth: Witness = (15, ("8A3", &[1, 1, 1, 2, 2, 2, 2, 2]), ("A15D9", &[2]));
    let thirteenth: Witness = (18, ("8A3", &[1; 8]), ("4A6", &[2; 4]));
    assert_eq!(by_type.last, ninth);
    assert_eq!(by_order.last, thirteenth);
    assert_eq!(
        by_type.counts[..3],
        [(479, 456, 24), (42, 41, 12), (3, 3, 0)]
    );
    assert_eq!(
        by_order.counts[..3],
        [(585, 584, 24), (56, 56, 0), (4, 4, 0)]
    );
}

#[test]
fn identical_branches_cancel_in_pairs_modulo_two() {
    // Paired contacts make equal contributions at J. The remaining
    // update is x_J <- 1 - x_J regardless of the paired diagrams.
    let alternating = std::array::from_fn::<_, LIMIT, _>(|t| i128::from(t % 2 == 0));
    for name in ["2D12", "4E6"] {
        assert_eq!(run(name, &[], 1), alternating);
    }
    assert_ne!(run::<2>("2D12", &[], 3), run::<2>("4E6", &[], 3));
}

// Minimize a common width first, then the number of scheduled receipts.
// Four bits fail even without damage: this pair stays tied forever by
// Cayley–Hamilton above. With five bits only the positions of differences
// matter: one substitution can change any number of bits in ONE receipt.
#[test]
fn five_bits_still_suffice_at_the_damage_deadlines() {
    assert_eq!(
        run::<LIMIT>("24A1", &[1; 24], 15),
        run::<LIMIT>("8A3", &[2; 8], 15)
    );
    let mut rows = cases();
    for row in &mut rows {
        row.u = row.u.map(|x| x & 31);
    }
    for (target, first, schedules) in [
        (
            Target::Type,
            9,
            [
                (&[3, 5, 9][..], 7),
                (&[3, 6, 9, 10], 2),
                (&[2, 3, 6, 9, 10, 11], 19),
            ],
        ),
        (
            Target::Order,
            13,
            [
                (&[3, 10, 13][..], 17),
                (&[6, 9, 13, 14], 1),
                (&[2, 6, 9, 13, 14, 15], 22),
            ],
        ),
    ] {
        // Bit zero is lap one. Test sparse differences first so most
        // insufficient schedules fail on the pair forcing the final laps.
        let mut differences = Vec::new();
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[..i] {
                if target.label(a) != target.label(b) {
                    let mut mask = 0u16;
                    for t in 0..first + 2 {
                        if a.u[t] != b.u[t] {
                            mask |= 1 << t;
                        }
                    }
                    differences.push(mask);
                }
            }
        }
        differences.sort_unstable_by_key(|&m| (m.count_ones(), m));
        differences.dedup();
        for (damage, (ticks, count)) in schedules.into_iter().enumerate() {
            let end = first + damage;
            let sufficient = |read: u16| {
                differences
                    .iter()
                    .all(|&m| (m & read).count_ones() > damage as u32)
            };
            let witness = ticks.iter().fold(0u16, |m, &t| m | (1 << (t - 1)));
            assert!(witness < 1 << end && sufficient(witness));
            let mut winners = 0;
            for read in 0u16..1 << end {
                if read.count_ones() <= witness.count_ones() && sufficient(read) {
                    assert_eq!(read.count_ones(), witness.count_ones());
                    winners += 1;
                }
            }
            assert_eq!(winners, count);
            println!("{target:?} through {end}: {ticks:?}, one of {count} shortest schedules");
        }
    }

    // Extending the unique erasure schedule by lap 15 doesn't buy
    // correction. 3A8 sends 10,25,17,24,1 and 24A1 sends 24,1,17,24,1.
    let mut tape = [None; 15];
    for (t, value) in [(6, 10), (9, 1), (13, 17), (14, 24), (15, 1)] {
        tape[t - 1] = Some(value);
    }
    let survivors = Target::Order.survivors(&rows, &tape, 1);
    for label in [("3A8", &[2, 2, 3][..]), ("24A1", &[1; 24])] {
        assert!(survivors.contains(&label));
    }
}
