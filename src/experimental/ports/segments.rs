use super::{Error, Links, Reading, Relation, Watch, filters, relate, watch};
use std::vec::Vec;

/// Relations checked only on samples in `start..end` on the input clock.
/// No tap reaches into the preceding or following segment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment {
    pub start: usize,
    pub end: usize,
    /// Shortest direct links by port, with the same ties and refusals as
    /// [`Reading::relations`]. A short segment can have no links at all.
    pub relations: Vec<Result<Vec<Relation>, Error>>,
    shorter: Links,
}

impl Segment {
    /// As [`Reading::filters`], within this segment only.
    pub fn filters(&self, port: usize) -> Result<&[Relation], Error> {
        filters(&self.relations, &self.shorter, port)
    }

    /// Test the links again without extending their claimed range. Pass the
    /// segment's tail to continue, or empty slices to start on another run.
    pub fn watch(&self, tail: &[&[i64]]) -> Result<Watch<'_>, Error> {
        watch::from_links(&self.relations, &self.shorter, tail)
    }
}

impl Reading {
    /// Read between successive stretch boundaries on **any** port. Include
    /// the head, tail and gaps, even when only one side has a known law.
    /// These are observed starts and ends, not estimated times of a cause.
    /// A rewiring invisible to every individual stretch need not be found.
    ///
    /// Supply the original samples in the original order. A different shape
    /// gives [`Error::Shape`]. The same delay ceiling applies independently
    /// on each slice: a witness spanning a boundary cannot reject a local
    /// link. An `m`-term equation still needs `m + 2` overlapping samples.
    ///
    /// ```
    /// use morph::experimental::ports::{read, Limits};
    /// let ports = [&[1, 2, 3, 4, 5, 6, 7, 8][..], &[4, 3, 2, 1, 4, 3, 2, 1]];
    /// let limits = Limits { order: 1, delay: 0, stride: 1, readmit: false };
    /// let reading = read(&ports, limits).unwrap();
    /// // No order-one break reveals the two sums here. A third, level port does.
    /// assert!(reading.relations[0].as_ref().unwrap().is_empty());
    /// let marked = [ports[0], ports[1], &[1, 1, 1, 1, 2, 2, 2, 2]];
    /// let reading = read(&marked, limits).unwrap();
    /// let parts = reading.segments(&marked).unwrap();
    /// assert_eq!(parts[0].filters(0).unwrap()[0].level, -5);
    /// assert_eq!(parts[1].filters(0).unwrap()[0].level, -9);
    /// ```
    pub fn segments(&self, ports: &[&[i64]]) -> Result<Vec<Segment>, Error> {
        if ports.len() != self.stretches.len() || ports.iter().any(|p| p.len() != self.length) {
            return Err(Error::Shape);
        }
        // edges.events may be shifted by a whole-window pair delay. Use
        // actual sample indices instead, before trying any local delays.
        let mut cuts: Vec<_> = self
            .stretches
            .iter()
            .flatten()
            .flat_map(|s| [s.start, s.end])
            .collect();
        cuts.extend([0, self.length]);
        cuts.sort_unstable();
        cuts.dedup();
        let mut slices = Vec::with_capacity(ports.len());
        Ok(cuts
            .windows(2)
            .map(|pair| {
                let (start, end) = (pair[0], pair[1]);
                slices.clear();
                slices.extend(ports.iter().map(|p| &p[start..end]));
                let (relations, shorter) = relate(&slices, self.delay);
                Segment {
                    start,
                    end,
                    relations,
                    shorter,
                }
            })
            .collect())
    }
}
