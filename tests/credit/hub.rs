//! Compare a table-free exit record with the literal draining automaton.
use std::collections::{BTreeMap, BTreeSet};

type Row = [(usize, usize); 3]; // (paying arm, successor) for hub, left, right

pub(super) fn refine<const N: usize>(
    edges: &[Row],
    inputs: [usize; N],
    labelled: bool,
) -> Vec<usize> {
    let mut class = vec![0; edges.len()];
    let mut refined = Vec::with_capacity(edges.len());
    loop {
        let mut ids = BTreeMap::new();
        refined.clear();
        for row in edges {
            let key = inputs.map(|site| {
                let (exit, next) = row[site];
                (labelled.then_some(exit), class[next])
            });
            let id = ids.len();
            refined.push(*ids.entry(key).or_insert(id));
        }
        if class == refined {
            return class;
        }
        std::mem::swap(&mut class, &mut refined);
    }
}

// h=0 has no phase. Otherwise 1+(h-1)*p+a is the phase code for this side.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Record {
    side: usize,
    h: usize,
    a: usize,
}

impl Record {
    fn from_state(i: usize, p: usize, d: usize) -> Option<Self> {
        let side = i / (d * d);
        let arms = [i / d % d, i % d];
        let a = arms[side];
        if a >= p {
            return None;
        } // last-send cycle
        let delta = (arms[side ^ 1] + p - a) % d;
        let (h, a) = if (1..p).contains(&delta) {
            (p - delta, a)
        } else {
            (0, 0)
        };
        Some(Self { side, h, a })
    }

    fn step(&mut self, p: usize, d: usize) -> usize {
        if self.h == 0 {
            self.side ^= 1;
        } else {
            let next = (self.a + p - d % p) % p;
            if self.a >= self.h && next < self.h {
                self.a = next;
            } else {
                self.a = if self.a < self.h {
                    self.a + p - self.h
                } else {
                    next - self.h
                };
                self.h = p - self.h;
                self.side ^= 1;
            }
        }
        1 + self.side
    }
}

pub(super) fn check(edges: &[Row], p: usize, d: usize) {
    let class = refine(edges, [0], true);
    let mut actual = BTreeMap::<usize, Vec<usize>>::new();
    let mut predicted = BTreeMap::<Record, Vec<usize>>::new();
    for (i, row) in edges.iter().enumerate() {
        let Some(start) = Record::from_state(i, p, d) else {
            continue;
        };
        actual.entry(class[i]).or_default().push(i);
        predicted.entry(start).or_default().push(i);
        let (exit, end) = row[0];
        let mut record = start;
        assert_eq!(record.step(p, d), exit);
        assert_eq!(Some(record), Record::from_state(end, p, d));
    }
    assert_eq!(actual.len(), 2 + 2 * p * (p - 1));
    assert_eq!(
        actual.values().collect::<BTreeSet<_>>(),
        predicted.values().collect()
    );
    for &start in predicted.keys() {
        let period = if start.h == 0 { 2 } else { 2 * p };
        let mut record = start;
        for step in 1..=period {
            record.step(p, d);
            assert_eq!(record == start, step == period);
        }
    }
    if (p, d) == (3, 4) {
        // (0,0,0) and (0,0,1) both alternate, beginning on the right.
        assert_eq!(class[0], class[1]);
        assert_eq!((edges[0][1].0, edges[1][1].0), (1, 2));
    }
}
