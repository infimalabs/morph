use super::{Error, Limits, Relation, Residual, Term, independent_ticks, read, refs, term};
use crate::experimental::rauzy::Cover;
use std::{vec, vec::Vec};

const LINE: Limits = Limits {
    order: 2,
    delay: 0,
    stride: 1,
    readmit: false,
};

#[test]
fn the_motion_inside_a_cut_and_the_clock_between_cuts() {
    let mut cover = Cover::default();
    let mut bins: [Vec<i64>; 4] = Default::default();
    let mut cuts = Vec::new();
    let mut triples: [Vec<i64>; 3] = Default::default();
    // Skip the small cuts: the first splits can be the only sample in a binning.
    // From exponent 10 on, keep every split in ten consecutive complete cuts.
    while cuts.len() < 10 {
        let n = cover.dots().iter().map(|d| d.exponent).min().unwrap();
        cover.split();
        if n < 10 {
            continue;
        }
        // Sample the just-split frame *before* shifting the origin.
        let mut row = [0_i64; 4];
        for dot in cover.dots() {
            row[(dot.exponent - n) as usize] += 1;
        }
        for (port, count) in bins.iter_mut().zip(row) {
            port.push(count);
        }
        let [a, b, c, d] = row;
        if a == 0 {
            cuts.push(bins[0].len());
            for (port, count) in triples.iter_mut().zip([a + c, a + b + c, a + b + d]) {
                port.push(count);
            }
        }
    }
    let ports = refs(&bins);
    // A five-row witness rules out any global link, not a local one.
    assert!(independent_ticks(&ports).unwrap().is_some());
    let reading = read(&ports, LINE).unwrap();
    assert_eq!(reading.relations, vec![Ok(vec![]); 4]);
    let segments = reading.segments(&ports).unwrap();
    assert_eq!(segments.len(), cuts.len());
    let mut start = 0;
    for (i, (segment, &end)) in segments.iter().zip(&cuts).enumerate() {
        assert_eq!((segment.start, segment.end), (start, end));
        let [x, y, z] = triples.each_ref().map(|p| i128::from(p[i]));
        let sums = [
            Relation {
                terms: vec![term(1, 0, 1)],
                level: x - y,
            },
            Relation {
                terms: vec![term(0, 0, 1), term(2, 0, 1)],
                level: -x,
            },
            Relation {
                terms: vec![term(0, 0, 1), term(3, 0, 1)],
                level: y - x - z,
            },
        ];
        // B, A+C, A+D span the integral orthogonal complement. Every tie
        // must also annihilate the split and hold through the last receipt.
        for sum in &sums {
            assert!(segment.filters(sum.terms[0].port).unwrap().contains(sum));
        }
        for links in &segment.relations {
            for link in links.as_ref().unwrap() {
                let mut slope = 0;
                for t in &link.terms {
                    assert_eq!(t.offset, 0);
                    slope += t.coefficient * [-1, 0, 1, 1][t.port];
                }
                assert_eq!(slope, 0);
                let level = |tick: usize| {
                    let value = |t: &Term| t.coefficient * i128::from(ports[t.port][tick]);
                    link.terms.iter().map(value).sum::<i128>() + link.level
                };
                assert!((start..end).all(|tick| level(tick) == 0));
            }
        }
        start = end;
    }

    let clock = Limits {
        order: 3,
        delay: 1,
        stride: 1,
        readmit: false,
    };
    let reading = read(&refs(&triples), clock).unwrap();
    for port in &reading.stretches {
        let [law] = port.as_slice() else {
            panic!("expected one law")
        };
        assert_eq!((law.start, law.end), (0, cuts.len()));
        assert_eq!(law.law, [-1, -1, 0, 1]);
    }
    // x' = z and z' = y tie at the middle port. y' = x + z uses
    // three terms, so test that sum against y as its own two-port feed.
    for terms in [
        [term(0, 1, 1), term(2, 0, -1)],
        [term(1, 0, 1), term(2, 1, -1)],
    ] {
        assert!(reading.filters(2).unwrap().contains(&Relation {
            terms: terms.to_vec(),
            level: 0
        }));
    }
    let [x, y, z] = triples;
    let sum: Vec<_> = x.iter().zip(z).map(|(a, b)| a + b).collect();
    let next = read(&[&sum, &y], clock).unwrap();
    assert_eq!(
        next.filters(0).unwrap(),
        &[Relation {
            terms: vec![term(0, 0, 1), term(1, 1, -1)],
            level: 0
        }]
    );
}

#[test]
fn a_gap_is_not_joined_to_either_level_to_force_a_link() {
    let a = [7, 7, 7, 7, 1, 3, 8, 8, 8, 8];
    let b = [3, 1, 4, 2, 1, 3, 2, 9, 3, 7];
    let ports = [&a[..], &b];
    let reading = read(&ports, Limits { order: 1, ..LINE }).unwrap();
    let parts = reading.segments(&ports).unwrap();
    assert_eq!(
        parts.iter().map(|p| p.start..p.end).collect::<Vec<_>>(),
        [0..4, 4..6, 6..10]
    );
    assert_eq!(parts[1].relations, [Ok(vec![]), Ok(vec![])]);
    assert_eq!(parts[0].filters(0).unwrap()[0].level, -7);
    assert_eq!(parts[2].filters(0).unwrap()[0].level, -8);
    assert_eq!(reading.segments(&[&a]), Err(Error::Shape));
    assert_eq!(reading.segments(&[&a[..9], &b[..9]]), Err(Error::Shape));
}

#[test]
fn a_returning_filter_can_recheck_an_old_fragment_without_borrowing_a_tap() {
    let x = [3, 1, 4, 1, 5, 9, 2, 6];
    let y = [3, 4, 8, 9, 14, 23, 25, 31];
    let input = [x, x].concat();
    let total = [y, y.map(|v| 70 - v)].concat();
    let marker = [[7; 8], [9; 8]].concat();
    let ports = [&input[..], &total, &marker];
    let reading = read(
        &ports,
        Limits {
            order: 1,
            delay: 1,
            stride: 1,
            readmit: false,
        },
    )
    .unwrap();
    let pieces = reading.segments(&ports).unwrap();
    assert_eq!(pieces.len(), 2);
    let links = pieces[0].filters(0).unwrap();
    assert_eq!(
        links,
        &[Relation {
            terms: vec![term(0, 1, 1), term(1, 0, 1), term(1, 1, -1)],
            level: 0
        }]
    );
    assert_ne!(pieces[1].filters(0).unwrap(), links);
    let mut watch = pieces[0].watch(&[&[], &[], &[]]).unwrap();
    for (a, b, outcome) in [
        (3, 67, Residual::Missing),
        (1, 66, Residual::Miss(2)),
        (4, 70, Residual::Returned),
    ] {
        let checks = watch.push(&[Some(a), Some(b), Some(9)]).unwrap();
        assert_eq!(
            checks
                .iter()
                .find(|c| c.relation == &links[0])
                .unwrap()
                .residual,
            outcome
        );
    }
}
