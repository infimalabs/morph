//! A label is a route, not a copied token. Only the count of legal histories branches.
use super::CLOCKS;

#[derive(Clone, Copy)]
struct Cover<'a> {
    costs: &'a [usize],
    twist: Option<usize>, // route whose return exchanges the two junctions
}

impl Cover<'_> {
    fn centers(self) -> usize {
        2 * (self.costs.iter().sum::<usize>() - 1)
    }

    /// Address 2*v+s is sheet s at vertex v. Both directed loops start at v=0.
    fn edges(self, flip_on_departure: bool, mut edge: impl FnMut(usize, usize, usize)) {
        let mut offset = 0;
        for (route, &cost) in self.costs.iter().enumerate() {
            for k in 0..cost {
                let v = if k == 0 { 0 } else { offset + k };
                let w = if k + 1 == cost { 0 } else { offset + k + 1 };
                let flip =
                    self.twist == Some(route) && if flip_on_departure { v == 0 } else { w == 0 };
                for s in 0..2 {
                    edge(2 * v + s, 2 * w + (s ^ usize::from(flip)), route);
                }
            }
            offset += cost - 1;
        }
    }

    // Step all possible single-token histories one edge at a time. Count only
    // those at a junction on the requested beat, never those still in transit.
    fn returns(self, last: usize, flip_on_departure: bool) -> Vec<[i64; 2]> {
        let mut here = vec![0; self.centers()];
        let mut next = here.clone();
        here[0] = 1;
        let mut out = vec![[1, 0]];
        for _ in 0..last {
            next.fill(0);
            self.edges(flip_on_departure, |v, w, _| next[w] += here[v]);
            std::mem::swap(&mut here, &mut next);
            out.push([here[0], here[1]]);
        }
        out
    }

    // Independent last-label decomposition; columns are total and difference.
    fn characters(self, last: usize) -> Vec<[i64; 2]> {
        let mut rows = vec![[1, 1]];
        for t in 1..=last {
            let mut sum = 0;
            let mut diff = 0;
            for (route, &cost) in self.costs.iter().enumerate() {
                if let Some(i) = t.checked_sub(cost) {
                    let [s, d] = rows[i];
                    sum += s;
                    diff += if self.twist == Some(route) { -d } else { d };
                }
            }
            rows.push([sum, diff]);
        }
        rows
    }
}

// Short plastic trips switch sheets on return. Long trips stay on their
// departure sheet for both interior beats.
#[derive(Default)]
struct Trips {
    short: usize,
    long: usize,
    long_at_zero: usize,
}

impl Trips {
    fn read(word: &[u8], initial: usize) -> Self {
        let mut trips = Self::default();
        for label in word {
            match label {
                b'A' => trips.short += 1,
                b'B' => {
                    trips.long += 1;
                    trips.long_at_zero += usize::from(trips.end(initial) == 0);
                }
                _ => unreachable!("the plastic clock has two routes"),
            }
        }
        trips
    }

    fn end(&self, initial: usize) -> usize {
        initial ^ (self.short % 2)
    }

    fn dwell(&self, initial: usize) -> [usize; 8] {
        let a0 = (self.short + 1 - initial) / 2;
        let a1 = self.short - a0;
        let b0 = self.long_at_zero;
        let b1 = self.long - b0;
        [a0 + b0, a1 + b1, a0, a1, b0, b1, b0, b1]
    }

    fn elapsed(&self) -> Option<usize> {
        let beats = 2 * self.short + 3 * self.long;
        (beats != 0).then_some(beats)
    }
}

pub(super) fn report() {
    for (name, costs, flip) in [
        (CLOCKS[0].name, CLOCKS[0].costs, 1),
        (CLOCKS[1].name, CLOCKS[1].costs, 0),
        ("supergolden", &[1, 3][..], 1),
    ] {
        let cover = Cover {
            costs,
            twist: Some(flip),
        };
        let t = costs[0] * costs[1];
        let returns = cover.returns(t, false);
        let [same, other] = returns[t];
        let [sum, diff] = cover.characters(t)[t];
        assert_eq!([same + other, same - other], [sum, diff]);
        let plain = Cover {
            twist: None,
            ..cover
        }
        .returns(t, false)[t];
        println!(
            "{name}: {} centers, tick {t}, swap on {}-tick return; plain {plain:?}, twisted [{same}, {other}], opposite sheet {other}/{sum} of complete words",
            cover.centers(),
            costs[flip]
        );
    }
    for word in ["AABB", "ABAB"] {
        let trips = Trips::read(word.as_bytes(), 0);
        let counts = trips.dwell(0);
        println!(
            "plastic {word}: ends at junction {}, dwell {counts:?}, junction 0 occupied {}/{} beats",
            trips.end(0),
            counts[0],
            trips.elapsed().unwrap()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projected_totals_and_signed_reads_match_each_tick() {
        for costs in [[1, 2], [2, 3], [1, 3]] {
            let plain = Cover {
                costs: &costs,
                twist: None,
            };
            let baseline = plain.returns(24, false);
            for twist in [None, Some(0), Some(1)] {
                let c = Cover { twist, ..plain };
                let r = c.returns(24, false);
                assert_eq!(r, c.returns(24, true));
                for (([a, b], [s, d]), p) in r.into_iter().zip(c.characters(24)).zip(&baseline) {
                    assert_eq!([a + b, a - b], [s, d]);
                    assert_eq!(*p, [s, 0]);
                }
            }
        }
    }

    fn literal_dwell(c: Cover<'_>, word: &[u8], mut site: usize) -> ([usize; 8], usize) {
        let mut counts = [0; 8];
        for &label in word {
            let route = usize::from(label - b'A');
            for _ in 0..c.costs[route] {
                counts[site] += 1;
                let mut next = None;
                c.edges(false, |v, w, r| {
                    if v == site && r == route {
                        assert!(next.replace(w).is_none());
                    }
                });
                site = next.unwrap();
            }
        }
        (counts, site)
    }

    #[test]
    fn one_extra_departure_count_recovers_the_whole_dwell_record() {
        let c = Cover {
            costs: &[2, 3],
            twist: Some(0),
        };
        for initial in 0..2 {
            let mut labels = [b'A'; 8];
            for len in 0..=labels.len() {
                for bits in 0..(1usize << len) {
                    let word = &mut labels[..len];
                    for (i, label) in word.iter_mut().enumerate() {
                        *label = b'A' + ((bits >> i) & 1) as u8;
                    }
                    let trips = Trips::read(word, initial);
                    let (counts, end) = literal_dwell(c, word, initial);
                    assert_eq!((trips.dwell(initial), trips.end(initial)), (counts, end));
                    let elapsed = counts.iter().sum();
                    assert_eq!(trips.elapsed(), (!word.is_empty()).then_some(elapsed));
                }
            }
        }
        assert_eq!(literal_dwell(c, b"AABB", 0), ([3, 1, 1, 1, 2, 0, 2, 0], 0));
        assert_eq!(literal_dwell(c, b"ABAB", 0), ([2, 2, 1, 1, 1, 1, 1, 1], 0));
    }

    #[test]
    fn plastic_short_swap_separates_words_long_swap_only_reads_time() {
        let c = Cover {
            costs: &[2, 3],
            twist: Some(0),
        };
        assert_eq!(c.centers(), 8);
        assert_eq!(literal_dwell(c, b"AAA", 0).1, 1);
        assert_eq!(literal_dwell(c, b"BB", 0).1, 0);
        assert_eq!(c.returns(6, false)[6], [1, 1]);
        for (t, row) in (Cover {
            twist: Some(1),
            ..c
        })
        .returns(24, false)
        .iter()
        .enumerate()
        {
            assert_eq!(row[1 - (t % 2)], 0);
        }
    }
}
