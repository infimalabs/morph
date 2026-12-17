use super::runs::lowest;
use super::*;

mod edges;
mod gaps;
mod pieces;
mod segments;

const LIMITS: Limits = Limits {
    order: 8,
    delay: 4,
    stride: 4,
    readmit: false,
};

fn refs(ports: &[Vec<i64>]) -> Vec<&[i64]> {
    ports.iter().map(Vec::as_slice).collect()
}

/// Whether `law` leaves no residual on `samples`: a check, not a fit.
fn holds(law: &[i64], samples: &[i64]) -> bool {
    samples
        .windows(law.len())
        .all(|t| residual(law, t) == Some(0))
}

fn wave6(t: i64) -> i64 {
    [1, 1, 0, -1, -1, 0][t.rem_euclid(6) as usize]
}

fn wave4(t: i64) -> i64 {
    [1, 0, -1, 0][t.rem_euclid(4) as usize]
}

/// A level, a six-tick wave and a four-tick wave, each port reading a fixed
/// whole-number mix of their states.
const MIX: [[i64; 5]; 3] = [[2, 3, 1, 1, 2], [1, -1, 2, 3, -1], [-3, 2, 2, -1, 1]];

fn mixed(row: [i64; 5], t: i64) -> i64 {
    let state = [1, wave6(t), wave6(t + 1), wave4(t), wave4(t + 1)];
    row.iter().zip(state).map(|(m, s)| m * s).sum()
}

/// Three mixed ports, their first two summed, the third read two ticks late,
/// and a constant.
fn box_a(len: i64) -> Vec<Vec<i64>> {
    let port = |row, late| (0..len).map(|t| mixed(row, t - late)).collect::<Vec<_>>();
    let sum = (0..len)
        .map(|t| mixed(MIX[0], t) + mixed(MIX[1], t))
        .collect();
    vec![
        port(MIX[0], 0),
        port(MIX[1], 0),
        port(MIX[2], 0),
        sum,
        port(MIX[2], 2),
        vec![7; len as usize],
    ]
}

/// (x − 1)(x² − x + 1)(x² + 1), oldest coefficient first.
const JOINT: [i64; 6] = [-1, 2, -3, 3, -2, 1];

fn term(port: usize, offset: usize, coefficient: i128) -> Term {
    Term {
        port,
        offset,
        coefficient,
    }
}

/// Relations renumbered through `map`, each signed so its first term is
/// positive: a relation and its negation say the same thing.
fn renumbered(set: &[Relation], map: &[usize]) -> Vec<Relation> {
    let mut out: Vec<Relation> = set
        .iter()
        .map(|r| {
            let mut terms: Vec<Term> = r
                .terms
                .iter()
                .map(|t| term(map[t.port], t.offset, t.coefficient))
                .collect();
            terms.sort();
            let sign = terms[0].coefficient.signum();
            for t in &mut terms {
                t.coefficient *= sign;
            }
            Relation {
                terms,
                level: r.level * sign,
            }
        })
        .collect();
    out.sort();
    out
}

#[test]
fn a_box_of_three_parts_names_its_sum_its_late_copy_and_its_constant() {
    let ports = box_a(40);
    let reading = read(&refs(&ports), LIMITS).unwrap();
    for (port, found) in reading.stretches.iter().enumerate() {
        let law = if port == 5 { &[-1, 1][..] } else { &JOINT };
        assert_eq!((found.len(), found[0].start, found[0].end), (1, 0, 40));
        assert_eq!(found[0].law, law);
    }
    let all: Vec<usize> = (0..6).collect();
    assert_eq!(
        reading.parts(0),
        [
            (vec![-1, 1], all.clone()),
            (vec![1, -1, 1], all[..5].to_vec()),
            (vec![1, 0, 1], all[..5].to_vec()),
        ]
    );
    // Each port's fewest-port relations: the late port's two ticks are decided.
    let sum = Relation {
        terms: vec![term(0, 0, 1), term(1, 0, 1), term(3, 0, -1)],
        level: 0,
    };
    let late = Relation {
        terms: vec![term(2, 0, 1), term(4, 2, -1)],
        level: 0,
    };
    let constant = Relation {
        terms: vec![term(5, 0, 1)],
        level: -7,
    };
    let expected = [&sum, &sum, &late, &sum, &late, &constant].map(|r| Ok(vec![r.clone()]));
    assert_eq!(reading.relations, expected);
    // A direct sum uses three ports. A filter uses only two, but four taps.
    let filters = reading.filters(0).unwrap();
    assert!(filters.contains(&Relation {
        terms: vec![term(0, 0, 2), term(0, 2, 4), term(2, 1, -3), term(2, 2, -1)],
        level: -24,
    }));
    assert!(filters.iter().all(|r| r.terms.len() == 4));
    assert_eq!(reading.filters(4).unwrap(), &[late]);
    assert_eq!(reading.filters(5).unwrap(), &[constant]);
    assert!(reading.breaks.is_empty() && reading.advice.is_empty());

    // Permuting the ports permutes the answer and nothing else.
    let order = [4, 2, 5, 0, 3, 1];
    let shuffled: Vec<Vec<i64>> = order.iter().map(|&i| ports[i].clone()).collect();
    let again = read(&refs(&shuffled), LIMITS).unwrap();
    for (k, &i) in order.iter().enumerate() {
        assert_eq!(again.stretches[k], reading.stretches[i]);
    }
    let back: Vec<_> = reading
        .parts(0)
        .into_iter()
        .map(|(f, ports)| {
            let mut ports: Vec<usize> = ports
                .iter()
                .map(|&p| order.iter().position(|&i| i == p).unwrap())
                .collect();
            ports.sort_unstable();
            (f, ports)
        })
        .collect();
    assert_eq!(again.parts(0), back);
    let identity: Vec<usize> = (0..6).collect();
    for (k, &i) in order.iter().enumerate() {
        assert_eq!(
            renumbered(again.filters(k).unwrap(), &order),
            reading.filters(i).unwrap()
        );
        assert_eq!(
            renumbered(again.relations[k].as_ref().unwrap(), &order),
            renumbered(reading.relations[i].as_ref().unwrap(), &identity)
        );
    }
}

/// Rank modulo [`PRIME`] of the rows over their first `columns` entries. It
/// never exceeds the rank over the rationals.
fn rank_mod(rows: &mut [Vec<u128>], columns: usize) -> usize {
    let mut rank = 0;
    for c in 0..columns {
        if rank == rows.len() {
            break;
        }
        let Some(p) = (rank..rows.len()).find(|&i| rows[i][c] != 0) else {
            continue;
        };
        rows.swap(rank, p);
        let inverse = power_mod(rows[rank][c], PRIME - 2);
        let (top, rest) = rows.split_at_mut(rank + 1);
        let pivot = &top[rank];
        for row in rest {
            let factor = row[c] * inverse % PRIME;
            for (x, &y) in row[c..].iter_mut().zip(&pivot[c..]) {
                *x = (*x + PRIME - factor * y % PRIME) % PRIME;
            }
        }
        rank += 1;
    }
    rank
}

fn full_scan(ports: &[&[i64]]) -> bool {
    let width = ports[0].len();
    let mut rows: Vec<Vec<_>> = ports
        .iter()
        .map(|p| p.iter().copied().map(residue).collect())
        .collect();
    rows.push(vec![1; width]);
    rank_mod(&mut rows, width) == ports.len() + 1
}

#[test]
fn a_large_level_does_not_hide_a_small_affine_link() {
    let limits = Limits {
        order: 1,
        delay: 0,
        stride: 1,
        readmit: false,
    };
    let m = 1_i64 << 60;
    let a = [m, 0, 0, 0];
    let b = [m, m + 1, m + 1, m + 1];
    let expected = [Relation {
        terms: vec![term(0, 0, 1), term(1, 0, m.into())],
        level: -i128::from(m) * i128::from(m + 1),
    }];
    for order in [[0, 1], [1, 0]] {
        let mut b = b;
        let pair = [&a[..], &b[..]];
        let reading = read(&order.map(|i| pair[i]), limits).unwrap();
        for port in 0..2 {
            assert_eq!(renumbered(reading.filters(port).unwrap(), &order), expected);
        }
        b[3] += 1;
        let pair = [&a[..], &b[..]];
        let changed = read(&order.map(|i| pair[i]), limits).unwrap();
        assert_eq!(changed.relations, [Ok(vec![]), Ok(vec![])]);
    }

    // The squared difference exceeds i128, but the original products fit.
    let swing = [i64::MIN, i64::MAX, i64::MAX, i64::MAX];
    let copy = Relation {
        terms: vec![term(0, 0, 1), term(1, 0, -1)],
        level: 0,
    };
    for found in read(&[&swing, &swing], limits).unwrap().relations {
        assert_eq!(found.unwrap(), std::slice::from_ref(&copy));
    }
}

#[test]
fn exact_relations_and_refusals_do_not_depend_on_port_order() {
    let limits = Limits {
        order: 1,
        delay: 0,
        stride: 1,
        readmit: false,
    };
    let a = [1_i64 << 60, 0, 0, 0];
    let b = [1, 256, 256, 256];
    let ports = [&a[..], &b[..]];
    let expected = [Relation {
        terms: vec![term(0, 0, 255), term(1, 0, 1 << 60)],
        level: -(1 << 68),
    }];
    for order in [[0, 1], [1, 0]] {
        let reading = read(&order.map(|i| ports[i]), limits).unwrap();
        for found in reading.relations {
            assert_eq!(renumbered(&found.unwrap(), &order), expected);
        }
    }

    // The three intercepts are pairwise coprime. The primitive level is
    // their product, too large even though every sample fits.
    let n = 1_i64 << 49;
    let x = [n - 1, 0, 0, n - 1, 0];
    let y = [0, n, 0, 0, n];
    let z = [0, 0, n + 1, 0, 0];
    let ports = [&x[..], &y[..], &z[..]];
    for i in 0..3 {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        for order in [[i, j, k], [i, k, j]] {
            let reading = read(&order.map(|p| ports[p]), limits).unwrap();
            assert_eq!(reading.relations, vec![Err(Error::Refused); 3]);
        }
    }
}

#[test]
fn an_independence_witness_stops_at_the_decisive_tick() {
    let a = [3, 3, 4, 4, 6, 2];
    let b = [0, 1, 0, 1, 2, 3];
    // The second port supplies its pivot before the first. The final
    // three ticks must not even be fetched.
    let mut basis = Basis::new(2);
    let inputs = [&a[..], &b[..]];
    assert!(basis.scan(a.len(), |i, t| inputs[i][..3][t]));
    assert_eq!(basis.ticks, [0, 1, 2]);
    // Tick 1 is independent over the rationals, but not modulo PRIME.
    let hidden = [0, PRIME as i64, 1];
    assert_eq!(independent_ticks(&[&hidden]), Ok(Some(vec![0, 2])));
    let mut late = [3; 64];
    late[62] = 4;
    let mut copy = [3; 65];
    copy[1..].copy_from_slice(&late);
    assert_eq!(independent_ticks(&[&late, &copy[1..]]), Ok(None));
    copy[64] += 1;
    assert_eq!(
        independent_ticks(&[&late, &copy[1..]]),
        Ok(Some(vec![0, 62, 63]))
    );
}

#[test]
fn incremental_and_full_rank_agree_even_when_the_prime_hides_a_change() {
    let a = [1, 0, 3, 0, 2, 1];
    let b = [2, 2, 0, 1, 3, 3];
    let mut sum: [i64; 6] = std::array::from_fn(|i| a[i] + b[i]);
    for change in [0, 1, PRIME as i64] {
        sum[5] = 4 + change;
        let columns = [&a[..], &b[..], &sum[..]];
        for order in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
            let ports = order.map(|i| columns[i]);
            let witness = independent_ticks(&ports).unwrap();
            assert_eq!(witness.is_some(), full_scan(&ports));
            assert_eq!(witness.is_some(), change == 1);
            for result in relate(&ports, 0).0 {
                assert_eq!(result.unwrap().is_empty(), change != 0);
            }
        }
    }
    // Exact elimination must still be able to refuse after a rank drop.
    let p = PRIME as i64;
    let x = [p, 0, 0, 0, 0, 0];
    let y = [0, p, 0, 0, 0, 0];
    let z = [0, 0, p, 0, 0, 0];
    for ports in [[&x[..], &y[..], &z[..]], [&z[..], &x[..], &y[..]]] {
        assert!(!full_scan(&ports));
        assert_eq!(relate(&ports, 0).0, vec![Err(Error::Refused); 3]);
    }

    let a: [i64; 512] = std::array::from_fn(|i| i as i64);
    let mut b = a;
    for decisive in [2, 511] {
        b[decisive] += 1;
        assert!(!full_scan(&[&a[..decisive], &b[..decisive]]));
        let ports = [&a[..], &b[..]];
        assert!(full_scan(&ports));
        assert_eq!(independent_ticks(&ports), Ok(Some(vec![0, 1, decisive])));
        b[decisive] -= 1;
    }
}

#[test]
fn a_delay_ceiling_does_not_hide_the_tail_of_a_shorter_alignment() {
    let limits = Limits { delay: 1, ..LIMITS };
    let almost = [7, 7, 7, 7, 8];
    let reading = read(&[&almost], limits).unwrap();
    assert_eq!(reading.relations, [Ok(vec![])]);

    let squares = [0, 1, 4, 9, 16, 25, 36, 49];
    let mut late = [11, 0, 1, 4, 9, 16, 25, 36];
    let wide = Limits {
        delay: usize::MAX,
        ..LIMITS
    };
    let relation = Relation {
        terms: vec![term(0, 0, 1), term(1, 1, -1)],
        level: 0,
    };
    let reading = read(&[&squares, &late], wide).unwrap();
    assert_eq!(
        reading.relations,
        [Ok(vec![relation.clone()]), Ok(vec![relation])]
    );
    late[7] += 1;
    let reading = read(&[&squares, &late], wide).unwrap();
    assert_eq!(reading.relations, [Ok(vec![]), Ok(vec![])]);
}

#[test]
fn a_relation_needs_no_extra_port_or_independence_modulo_the_prime() {
    let limits = Limits { delay: 0, ..LIMITS };
    let constant = read(&[&[7; 8]], limits).unwrap();
    assert_eq!(
        constant.relations,
        [Ok(vec![Relation {
            terms: vec![term(0, 0, 1)],
            level: -7,
        }])]
    );

    let a = [0, 1, 4, 9, 16, 25];
    let b = [2, -3, 1, 1, 0, 7];
    let sum: [i64; 6] = std::array::from_fn(|i| a[i] + b[i]);
    let ports = [&a[..], &b[..], &sum[..]];
    let equation = Relation {
        terms: vec![term(0, 0, 1), term(1, 0, 1), term(2, 0, -1)],
        level: 0,
    };
    for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
        let reading = read(&order.map(|i| ports[i]), limits).unwrap();
        for found in reading.relations {
            assert_eq!(
                renumbered(&found.unwrap(), &order),
                std::slice::from_ref(&equation)
            );
        }
    }

    // Every entry reduces to zero. Neither port is constant over the integers.
    let copy = [0, PRIME as i64, 0, 0, PRIME as i64];
    let reading = read(&[&copy, &copy], limits).unwrap();
    for found in reading.relations {
        assert_eq!(
            found.unwrap(),
            [Relation {
                terms: vec![term(0, 0, 1), term(1, 0, -1)],
                level: 0,
            }]
        );
    }
}

#[test]
fn a_late_copy_of_a_short_cycle_leaves_its_delay_open() {
    let cycle: Vec<i64> = (0..30).map(|t| [3, 1, 4][t % 3]).collect();
    let late: Vec<i64> = (0..30).map(|t| [3, 1, 4][(t + 1) % 3]).collect();
    let reading = read(&[&cycle, &late], Limits { delay: 2, ..LIMITS }).unwrap();
    // Two ticks late and one tick early fit every sample alike.
    let both = vec![
        Relation {
            terms: vec![term(0, 0, 1), term(1, 2, -1)],
            level: 0,
        },
        Relation {
            terms: vec![term(0, 1, 1), term(1, 0, -1)],
            level: 0,
        },
    ];
    assert_eq!(reading.filters(0).unwrap(), both);
    assert_eq!(reading.relations, [Ok(both.clone()), Ok(both.clone())]);
    let alone = read(&[&cycle], LIMITS).unwrap();
    assert!(alone.filters(0).unwrap().is_empty());
    let mut cycle = cycle;
    let mut late = late;
    cycle.push(3);
    late.push(9);
    let extended = read(&[&cycle, &late], Limits { delay: 2, ..LIMITS }).unwrap();
    assert_eq!(extended.filters(0).unwrap(), &both[1..]);
}

/// A four-tick source whose state triples at tick 20, a second source with
/// the same law, and ports reading `[level, first, first next, second]`.
fn shared(read_out: &[[i64; 4]]) -> Vec<Vec<i64>> {
    read_out
        .iter()
        .map(|&[level, a, b, c]| {
            (0..40)
                .map(|t| {
                    let gain = if t < 20 { 1 } else { 3 };
                    level + gain * (a * wave4(t) + b * wave4(t + 1)) + c * wave4(t + 1)
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_shared_law_needs_a_second_port_in_another_mix_to_show_two_sources() {
    let turn = vec![1, 0, 1];
    let ports = shared(&[[5, 1, 0, 1]]);
    let one = read(&refs(&ports), LIMITS).unwrap();
    let found = &one.stretches[0];
    let spans: Vec<_> = found.iter().map(|s| (s.start, s.end)).collect();
    assert_eq!(spans, [(0, 20), (20, 40)]);
    assert_eq!(
        one.breaks,
        [Break {
            at: 20,
            factor: turn.clone(),
            ports: vec![0],
            refused: vec![],
            sources: Sources::Undecided,
        }]
    );
    let [
        Advice::AnotherPort {
            port,
            change,
            stretch,
        },
    ] = one.advice[..]
    else {
        panic!("{:?}", one.advice);
    };
    // The evidence from the advice and the samples: one law on each side of
    // the break, each with the changed part, that fails across it.
    let [old, new] = [stretch - 1, stretch].map(|i| &one.stretches[port][i]);
    let b = &one.breaks[change];
    assert_eq!(
        (port, old.end, new.start, b.sources),
        (0, b.at, b.at, Sources::Undecided)
    );
    for s in [old, new] {
        assert!(holds(&s.law, &ports[port][s.start..s.end]));
        assert!(s.parts.iter().any(|p| p.factor == b.factor));
    }
    assert!(!holds(&old.law, &ports[port][old.start..new.end]));

    // Following the advice: a port weighing the two sources differently.
    let two = read(&refs(&shared(&[[5, 1, 0, 1], [5, 1, 0, 2]])), LIMITS).unwrap();
    assert_eq!(two.breaks.len(), 1);
    assert_eq!(
        (two.breaks[0].ports.as_slice(), two.breaks[0].sources),
        (&[0, 1][..], Sources::Several)
    );
    assert!(two.advice.is_empty());

    // Control: two ports reading one source keep their ratio through the jump.
    let single = read(&refs(&shared(&[[5, 1, 0, 0], [5, 2, 1, 0]])), LIMITS).unwrap();
    assert_eq!(single.breaks.len(), 1);
    assert_eq!(single.breaks[0].sources, Sources::OneFits);
}

/// A quarter wave whose gain goes from 1 to 3 at tick 20, read `late` ticks
/// late and `lead` ticks ahead.
fn quarter(len: i64, late: i64, lead: i64) -> Vec<i64> {
    (0..len)
        .map(|t| {
            let t = t - late;
            let gain = if t < 20 { 1 } else { 3 };
            gain * wave4(t + lead)
        })
        .collect()
}

fn spans(reading: &Reading) -> Vec<Vec<(usize, usize)>> {
    let spans = |found: &Vec<Stretch>| found.iter().map(|s| (s.start, s.end)).collect();
    reading.stretches.iter().map(spans).collect()
}

fn judged(reading: &Reading) -> Vec<(usize, Vec<usize>, Sources)> {
    let judged = |b: &Break| (b.at, b.ports.clone(), b.sources);
    reading.breaks.iter().map(judged).collect()
}

#[test]
fn one_change_seen_two_ticks_late_is_not_two_sources() {
    let reading = read(&refs(&[quarter(48, 0, 0), quarter(48, 2, 0)]), LIMITS).unwrap();
    assert_eq!(spans(&reading), [[(0, 20), (20, 48)], [(0, 22), (22, 48)]]);
    assert_eq!(
        judged(&reading),
        [
            (20, vec![0], Sources::Unaligned),
            (22, vec![1], Sources::Unaligned)
        ]
    );
    assert!(reading.advice.is_empty());
}

#[test]
fn one_change_hidden_by_a_zero_sample_is_not_two_sources() {
    // The second port reads one tick ahead: its sample at 20 is 3 · 0, equal
    // to the old continuation, so its break shows at 21.
    let reading = read(&refs(&[quarter(48, 0, 0), quarter(48, 0, 1)]), LIMITS).unwrap();
    assert_eq!(spans(&reading), [[(0, 20), (20, 48)], [(0, 21), (21, 48)]]);
    assert_eq!(
        judged(&reading),
        [
            (20, vec![0], Sources::Unaligned),
            (21, vec![1], Sources::Unaligned)
        ]
    );
}

#[test]
fn a_part_two_ports_lose_together_asks_for_no_other_port() {
    // Both ports drop their quarter wave at tick 20 and keep their levels.
    let port = |level: i64, gain: i64| -> Vec<i64> {
        (0..40)
            .map(|t| level + if t < 20 { gain * wave4(t) } else { 0 })
            .collect()
    };
    let reading = read(&refs(&[port(5, 1), port(7, 3)]), LIMITS).unwrap();
    assert_eq!(spans(&reading), [[(0, 20), (20, 40)], [(0, 20), (20, 40)]]);
    assert_eq!(judged(&reading), [(20, vec![0, 1], Sources::Undecided)]);
    assert!(reading.advice.is_empty());
}

#[test]
fn a_port_that_kept_the_part_shows_two_sources_only_around_every_reachable_onset() {
    let limits = Limits { order: 2, ..LIMITS };
    let judge = |len: i64| {
        let unchanged = (0..len).map(wave4).collect();
        judged(&read(&refs(&[quarter(len, 0, 0), unchanged]), limits).unwrap())
    };
    // A break at 20 in a law of order 2 under delay ceiling 4: the source
    // changed within 6 ticks of it, and a kept port of order 2 must run from
    // tick 12 to tick 28.
    assert_eq!(judge(28), [(20, vec![0], Sources::Several)]);
    assert_eq!(judge(27), [(20, vec![0], Sources::Unaligned)]);
}

#[test]
fn a_comparison_that_runs_out_of_words_is_refused_not_a_change() {
    let stretch = |start, end, factor: [i128; 2], seed, scale| Stretch {
        start,
        end,
        law: factor.iter().map(|&c| c as i64).collect(),
        parts: vec![Part {
            factor: factor.to_vec(),
            power: 1,
            seed: vec![seed],
            scale,
        }],
        readmitted: None,
    };
    let (level, doubling) = ([-1, 1], [-2, 1]);
    let big = 1_i128 << 125;
    let found = breaks(
        &[
            // Whether 2^126 equals 2^126 / 3 needs 3 · 2^126.
            vec![
                stretch(0, 5, level, 2 * big, 1),
                stretch(5, 10, level, 2 * big, 3),
            ],
            // A level that does change at the same tick.
            vec![stretch(0, 5, level, 1, 1), stretch(5, 10, level, 2, 1)],
            // Doubling 2^125 from tick 0 passes i128 before tick 5.
            vec![
                stretch(0, 5, doubling, big, 1),
                stretch(5, 10, doubling, 1, 1),
            ],
        ],
        LIMITS.delay,
    );
    assert_eq!(
        found,
        [
            Break {
                at: 5,
                factor: doubling.to_vec(),
                ports: vec![],
                refused: vec![2],
                sources: Sources::Refused,
            },
            Break {
                at: 5,
                factor: level.to_vec(),
                ports: vec![1],
                refused: vec![0],
                sources: Sources::Refused,
            },
        ]
    );
}

#[test]
fn whole_number_helpers_refuse_at_the_signed_limit() {
    let mut row = [-1, i128::MIN];
    assert_eq!(primitive(&mut row), Err(Error::Refused));
    let mut row = [-2, i128::MIN];
    assert_eq!((primitive(&mut row), row), (Ok(()), [1, 1 << 126]));
    assert_eq!(primitive(&mut [i128::MIN, 0]), Err(Error::Refused));
    assert_eq!(lowest(vec![i128::MIN], -1), Err(Error::Refused));
    assert_eq!(lowest(vec![i128::MIN], -2), Ok((vec![1 << 126], 1)));
    assert_eq!(lcm(i128::MIN, 1), Err(Error::Refused));
    assert_eq!(lcm(-4, 6), Ok(12));
    assert_eq!(gcd(i128::MIN, 0), Err(Error::Refused));
}

/// Twenty samples a cycle at amplitude 100: Φ20, order 8, holds at every
/// tick; Φ10, order 4, on every second one.
#[test]
fn a_wave_of_twenty_samples_a_cycle_is_read_every_second_sample() {
    let limits = Limits { order: 6, ..LIMITS };
    let quarter = [0, 31, 59, 81, 95, 100, 95, 81, 59, 31];
    let wave: Vec<i64> = (0..60)
        .map(|t| {
            if t % 20 < 10 {
                quarter[t % 10]
            } else {
                -quarter[t % 10]
            }
        })
        .collect();
    let reading = read(&[&wave], limits).unwrap();
    assert!(reading.stretches[0].is_empty());
    let tenth = vec![1, -1, 1, -1, 1];
    assert_eq!(
        reading.advice[0],
        Advice::Stride {
            port: 0,
            stride: 2,
            laws: vec![tenth.clone(), tenth.clone()],
        }
    );
    let Advice::Stride { stride, laws, .. } = &reading.advice[0] else {
        unreachable!();
    };
    let strands: Vec<Vec<i64>> = (0..*stride)
        .map(|r| wave[r..].iter().step_by(*stride).copied().collect())
        .collect();
    // The evidence: each strand obeys its law at every sample.
    assert!(
        laws.iter()
            .zip(&strands)
            .all(|(law, strand)| holds(law, strand))
    );
    // Following the advice: each strand read as a port of its own.
    for found in read(&refs(&strands), limits).unwrap().stretches {
        assert_eq!((found.len(), &found[0].law), (1, &tenth));
    }
}

#[test]
fn a_doubling_read_at_a_coarse_scale_is_flagged_as_rounding() {
    // Rounded to the nearest nineteenth: no law of order at most 8 holds.
    let coarse: Vec<i64> = (0..40).map(|t| ((2_i64 << t) + 19) / 38).collect();
    let reading = read(&[&coarse], LIMITS).unwrap();
    assert!(reading.stretches[0].is_empty());
    let scale = Advice::Scale {
        port: 0,
        fit: 4..6,
        law: vec![-2, 1],
        bound: 1,
    };
    assert!(reading.advice.contains(&scale));
    let Advice::Scale {
        fit, law, bound, ..
    } = scale
    else {
        unreachable!();
    };
    // The evidence: exact on the fitted samples, within the bound on every
    // window, and not exact across the port, so only rounding is inferred.
    assert!(holds(&law, &coarse[fit]));
    let residuals = coarse
        .windows(law.len())
        .map(|t| residual(&law, t).unwrap());
    assert_eq!(residuals.map(i128::abs).max(), Some(bound));
    // Following the advice: the same count at a scale nineteen times finer.
    let fine: Vec<i64> = (0..40).map(|t| 1 << t).collect();
    let found = read(&[&fine], LIMITS).unwrap().stretches.remove(0);
    assert_eq!((found.len(), found[0].law.as_slice()), (1, &[-2, 1][..]));
}

#[test]
fn a_short_window_asks_for_the_samples_a_law_needs() {
    let limits = Limits { order: 4, ..LIMITS };
    let short: Vec<i64> = (1..=6).collect();
    let reading = read(&[&short], limits).unwrap();
    assert_eq!(
        reading.advice,
        [Advice::Samples {
            port: 0,
            window: 0..6,
            more: 3,
        }]
    );
    // The evidence: every sample was too few for the ceiling, so no law was
    // fitted and the port's stretches say nothing.
    let Advice::Samples { window, more, .. } = &reading.advice[0] else {
        unreachable!();
    };
    assert_eq!(
        (window.len() + more, window.end),
        (2 * limits.order + 1, short.len())
    );
    assert!(reading.stretches[0].is_empty() && reading.refused == [0]);
    let longer: Vec<i64> = (1..=9).collect();
    let found = read(&[&longer], limits).unwrap().stretches.remove(0);
    assert_eq!((found.len(), found[0].law.as_slice()), (1, &[1, -2, 1][..]));
}

#[test]
fn free_first_samples_are_left_out_of_a_stretch() {
    // x^2 (x − 1) holds from tick 0, but only because it ignores two samples.
    let mut port = vec![5, -3];
    port.extend([7; 30]);
    let found = read(&[&port], LIMITS).unwrap().stretches.remove(0);
    let found: Vec<_> = found
        .iter()
        .map(|s| (s.start, s.end, s.law.as_slice()))
        .collect();
    assert_eq!(found, [(2, 32, &[-1, 1][..])]);
}

#[test]
fn a_halving_port_has_no_monic_law_and_is_not_refused() {
    // Modulo the prime, halving is a monic law of order 1; over the whole
    // numbers its law 2x − 1 is not monic.
    let halving: Vec<i64> = (0..40).map(|t| 1 << (40 - t)).collect();
    let reading = read(&[&halving], LIMITS).unwrap();
    assert!(reading.stretches[0].is_empty());
    assert_eq!(reading.refused, [0]);
}

/// Seeded whole-number noise: SplitMix64 draws reduced to `0..alphabet`.
fn noise(len: usize, alphabet: u64, mut state: u64) -> Vec<i64> {
    (0..len)
        .map(|_| {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) % alphabet) as i64
        })
        .collect()
}

/// How many stretches were checked on at least `k` samples, for each `k`
/// from 1 through twice the ceiling.
fn checked_at_least(found: &[Stretch], order: usize) -> Vec<usize> {
    (1..=2 * order)
        .map(|k| found.iter().filter(|s| s.checked() >= k).count())
        .collect()
}

/// Chance stretches on seeded noise, fitted and readmitted apart: how many
/// of each were checked on at least `k` samples.
#[test]
fn chance_stretches_on_noise_are_checked_on_few_samples() {
    let mut measured = Vec::new();
    for alphabet in [2, 10] {
        let port = noise(4000, alphabet, 1);
        for order in [2, 4, 8] {
            let (found, refused) = stretches(&port, order, true);
            let (cold, _) = stretches(&port, order, false);
            let cold = checked_at_least(&cold, order);
            let [fitted, readmitted] = [false, true].map(|again| {
                let kept: Vec<Stretch> = found
                    .iter()
                    .filter(|s| s.readmitted.is_some() == again)
                    .cloned()
                    .collect();
                checked_at_least(&kept, order)
            });
            std::println!(
                "{alphabet} symbols, ceiling {order}: {} stretches, refused {refused:?}; checked on at least k = 1.. samples: without readmission {cold:?}, with it fitted {fitted:?}, readmitted {readmitted:?}",
                found.len()
            );
            measured.push([cold, fitted, readmitted]);
        }
    }
    let expected: [[&[usize]; 3]; 6] = [
        [&[241, 190, 155, 115], &[3, 3, 2, 1], &[1306, 761, 377, 202]],
        [
            &[160, 83, 72, 46, 32, 23, 19, 12],
            &[6, 4, 4, 3, 3, 3, 2, 2],
            &[937, 462, 242, 143, 86, 42, 22, 9],
        ],
        [
            &[82, 28, 18, 6, 3, 2, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0],
            &[7, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            &[396, 161, 66, 30, 12, 5, 3, 1, 1, 1, 0, 0, 0, 0, 0, 0],
        ],
        [&[9, 0, 0, 0], &[4, 0, 0, 0], &[460, 31, 3, 0]],
        [&[0; 8], &[0; 8], &[0; 8]],
        [&[0; 16], &[0; 16], &[0; 16]],
    ];
    assert_eq!(measured, expected);
}

/// Repeats 5, −2, 7, a law of order three, with one sample raised by 100
/// every `gap` ticks from tick 30.
fn jittered(len: usize, gap: usize) -> Vec<i64> {
    (0..len)
        .map(|t| {
            [5, -2, 7][t % 3]
                + if t >= 30 && (t - 30) % gap == 0 {
                    100
                } else {
                    0
                }
        })
        .collect()
}

#[test]
fn one_checked_return_projects_the_entire_fifth_cycle() {
    let returning = |tail: [i64; 6]| {
        let mut port = [1, 2, 3, 4, 5].repeat(4);
        port.push(99);
        port.extend(tail);
        let limits = Limits {
            order: 5,
            readmit: true,
            delay: 0,
            stride: 1,
        };
        let reading = read(&[&port], limits).unwrap();
        assert_eq!(reading.refused, [0]);
        reading.stretches.into_iter().next().unwrap()
    };
    let runs = returning([1, 2, 3, 4, 5, 1]);
    let [first, back] = runs.as_slice() else {
        panic!("{runs:?}")
    };
    assert_eq!(first.law, [-1, 0, 0, 0, 0, 1]);
    assert_eq!((back.start, back.end, back.checked()), (21, 27, 1));
    assert_eq!(back.readmitted.as_ref().unwrap().left, 20);
    assert_eq!(back.parts, first.parts);
    let cycle = back.parts.iter().find(|p| p.factor == [1; 5]).unwrap();
    assert_eq!(cycle.scale, 1);
    assert_eq!(cycle.seed, [-2, -1, 0, 1]);

    // A level also repeats after five ticks, but has no fifth-cycle part.
    assert_eq!(returning([7; 6]), runs[..1]);
}

#[test]
fn a_known_law_is_read_again_order_plus_one_samples_after_each_glitch() {
    // At ceiling 4 a fit needs 9 samples; a gap of 6 leaves 5 clean ones.
    let (order, gap, len) = (4, 6, 90);
    let port = jittered(len, gap);
    let runs = |found: &[Stretch]| -> Vec<(usize, usize, bool)> {
        found
            .iter()
            .map(|s| (s.start, s.end, s.readmitted.is_some()))
            .collect()
    };
    let reading = |readmit| {
        let limits = Limits {
            order,
            delay: 0,
            stride: 1,
            readmit,
        };
        read(&[&port], limits).unwrap()
    };
    let fresh = reading(false);
    assert_eq!(fresh.refused, [0]);
    assert_eq!(runs(&fresh.stretches[0]), [(0, 30, false)]);
    assert!(fresh.returns[0].is_empty());
    let again = reading(true);
    assert_eq!(again.refused, [0]);
    let found = &again.stretches[0];
    let glitches = (30..len).step_by(gap);
    let after = glitches.map(|g| (g + 1, (g + gap).min(len), true));
    assert_eq!(
        runs(found),
        [(0, 30, false)]
            .into_iter()
            .chain(after)
            .collect::<Vec<_>>()
    );
    assert!(found.iter().all(|s| s.law == [-1, 0, 0, 1]));
    // Each readmitted stretch is checked on every sample after its first
    // three, the state, and resumes in phase from the stretch before it.
    for (s, before) in found[1..].iter().zip(found) {
        assert_eq!(s.checked(), s.end - s.start - 3);
        let back = s.readmitted.as_ref().unwrap();
        assert_eq!((back.left, back.in_phase()), (before.end, Some(true)));
    }
    // Ten returns six ticks apart: nine spacings, just enough for a fit at
    // ceiling 4, read as the constant 6.
    let [returns] = &again.returns[0][..] else {
        panic!("one law returns")
    };
    assert_eq!(returns.law, [-1, 0, 0, 1]);
    assert_eq!(returns.at, (31..len).step_by(gap).collect::<Vec<_>>());
    assert!(returns.refused.is_empty());
    let [spacing] = &returns.spacing[..] else {
        panic!("one spacing stretch")
    };
    assert_eq!((spacing.start, spacing.end), (0, 9));
    assert_eq!(spacing.law, [-1, 1]);
    assert_eq!(spacing.parts[0].seed, [6 * spacing.parts[0].scale]);
}

#[test]
fn a_law_hidden_for_a_while_reports_whether_it_resumed_in_phase() {
    // 5, −2, 7 until tick 30, a ramp until 50, then 5, −2, 7 again, read
    // either on the old count or one tick ahead.
    let port = |ahead: usize| -> Vec<i64> {
        (0..80)
            .map(|t| match t {
                30..50 => 100 + t as i64,
                ..30 => [5, -2, 7][t % 3],
                _ => [5, -2, 7][(t + ahead) % 3],
            })
            .collect()
    };
    for (ahead, shift) in [(0, [0, 0, 0]), (1, [-2, -7, 9])] {
        let limits = Limits {
            order: 4,
            delay: 0,
            stride: 1,
            readmit: true,
        };
        let reading = read(&[&port(ahead)], limits).unwrap();
        let found = &reading.stretches[0];
        let spans: Vec<_> = found.iter().map(|s| (s.start, s.end)).collect();
        assert_eq!(spans, [(0, 30), (30, 50), (50, 80)]);
        // The ramp's law is the most recent, and it fails; the older one
        // returns after a gap of 20 ticks.
        assert_eq!(found[2].law, [-1, 0, 0, 1]);
        let back = found[2].readmitted.as_ref().unwrap();
        assert_eq!(back.left, 30);
        // Carried across the gap, 5, −2, 7 at ticks 27–29 continue as 7, 5,
        // −2 at ticks 50–52.
        assert_eq!(back.shift.as_deref(), Some(&shift[..]));
        assert_eq!(back.in_phase(), Some(ahead == 0));
        // A single return keeps its gap and phase but has no spacing.
        let [returns] = &reading.returns[0][..] else {
            panic!("one law returns")
        };
        assert_eq!(returns.at, [50]);
        assert!(returns.spacing.is_empty());
    }
}

#[test]
fn a_law_that_changes_for_good_readmits_no_stale_law() {
    // 5, −2, 7 until tick 30, then 4, 9 for good, with one glitch at 50.
    let port: Vec<i64> = (0..80)
        .map(|t| match t {
            ..30 => [5, -2, 7][t % 3],
            50 => 104,
            _ => [4, 9][t % 2],
        })
        .collect();
    let (found, refused) = stretches(&port, 4, true);
    assert!(refused.is_empty());
    let runs: Vec<_> = found
        .iter()
        .map(|s| (s.start, s.end, s.law.as_slice(), s.readmitted.is_some()))
        .collect();
    let (old, new) = (&[-1, 0, 0, 1][..], &[-1, 0, 1][..]);
    assert_eq!(
        runs,
        [
            (0, 30, old, false),
            (30, 50, new, false),
            (51, 80, new, true)
        ]
    );
    // The fresh fit is checked beyond the four samples that fixed it; the
    // readmitted law beyond its two-sample state.
    assert_eq!(found[1].checked(), 20 - 4);
    assert_eq!(found[2].checked(), 29 - 2);
    let back = found[2].readmitted.as_ref().unwrap();
    assert_eq!((back.left, back.in_phase()), (50, Some(true)));
}

#[test]
fn malformed_ports_are_refused_before_reading() {
    assert_eq!(read(&[], LIMITS), Err(Error::Shape));
    assert_eq!(read(&[&[1, 2], &[1]], LIMITS), Err(Error::Shape));
    let none = Limits { order: 0, ..LIMITS };
    assert_eq!(read(&[&[1, 2]], none), Err(Error::Shape));
}

/// Over 2001–2025 every fourth February has 29 days, so lengths repeat every
/// 48 months and their running total grows by 1461 days every 48 months.
#[test]
fn month_lengths_and_their_running_total_are_read_in_strands() {
    let lengths: Vec<i64> = (2001..2026)
        .flat_map(|year: i64| {
            let february = if year % 4 == 0 { 29 } else { 28 };
            [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        })
        .collect();
    let total: Vec<i64> = lengths
        .iter()
        .scan(0, |sum, &days| {
            *sum += days;
            Some(*sum)
        })
        .collect();
    let limits = Limits {
        order: 8,
        delay: 1,
        stride: 12,
        readmit: false,
    };
    let reading = read(&[&lengths, &total], limits).unwrap();
    assert!(reading.stretches.iter().all(Vec::is_empty));
    let sum = Relation {
        terms: vec![term(0, 1, 1), term(1, 0, 1), term(1, 1, -1)],
        level: 0,
    };
    for port in 0..2 {
        assert_eq!(reading.filters(port).unwrap(), std::slice::from_ref(&sum));
    }
    assert_eq!(reading.relations, [Ok(vec![]), Ok(vec![])]);
    // Every sixth month: January and July are 31 days, February and August
    // repeat every eight strand steps, the other four strands alternate.
    let pair = vec![-1, 0, 1];
    let lengths_laws = vec![
        vec![-1, 1],
        vec![-1, 0, 0, 0, 0, 0, 0, 0, 1],
        pair.clone(),
        pair.clone(),
        pair.clone(),
        pair,
    ];
    // Every eighth month: (x − 1)(x^6 − 1), a step that repeats every six.
    let total_law = vec![1, -1, 0, 0, 0, 0, -1, 1];
    assert_eq!(
        reading.advice,
        [
            Advice::Stride {
                port: 0,
                stride: 6,
                laws: lengths_laws,
            },
            Advice::Stride {
                port: 1,
                stride: 8,
                laws: vec![total_law; 8],
            },
        ]
    );
}
