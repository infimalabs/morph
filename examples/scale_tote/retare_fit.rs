use morph::line::{Band, Support, through_bands};
use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq)]
struct Slope(i64, i64);

impl Ord for Slope {
    fn cmp(&self, other: &Self) -> Ordering {
        (i128::from(self.0) * i128::from(other.1)).cmp(&(i128::from(other.0) * i128::from(self.1)))
    }
}

impl PartialOrd for Slope {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Slope {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Gains {
    low: Slope,
    high: Slope,
}

impl Gains {
    pub(super) fn new(low: i32, high: i32) -> Option<Self> {
        (low > 0 && low <= high).then_some(Self {
            low: Slope(i64::from(low), 1),
            high: Slope(i64::from(high), 1),
        })
    }

    fn constrain(&mut self, a: Band, b: Band) -> Option<()> {
        let (left, right) = if a.x <= b.x { (a, b) } else { (b, a) };
        let (l, h) = left.bounds();
        let (u, v) = right.bounds();
        let dx = i64::from(right.x) - i64::from(left.x);
        if dx == 0 {
            return (l <= v && u <= h).then_some(());
        }
        self.low = self.low.max(Slope(i64::from(u) - i64::from(h), dx));
        self.high = self.high.min(Slope(i64::from(v) - i64::from(l), dx));
        (self.low <= self.high).then_some(())
    }

    pub(super) fn prior(self, refs: &[Band]) -> Option<Self> {
        // Validate the earlier nonvertical affine calibration before retaining
        // its gain projection. Its fitted offset does not cross an epoch.
        if !matches!(through_bands(refs), Support::Through(..)) {
            return None;
        }
        self.intersect(refs)
    }

    pub(super) fn intersect(mut self, rows: &[Band]) -> Option<Self> {
        // At a candidate gain the possible offsets are closed intervals.
        // Pairwise intersection is sufficient for one common offset.
        for (i, &a) in rows.iter().enumerate() {
            for &b in &rows[..i] {
                self.constrain(a, b)?;
            }
        }
        Some(self)
    }

    pub(super) fn candidates(
        self,
        rows: &[Band],
        mut tote: Band,
        masses: impl Iterator<Item = i32>,
    ) -> Option<impl Iterator<Item = i32>> {
        let gain = self.intersect(rows)?;
        Some(masses.filter(move |&mass| {
            tote.x = mass;
            gain.supports(rows, tote)
        }))
    }

    pub(super) fn supports(mut self, rows: &[Band], tote: Band) -> bool {
        rows.iter().all(|&a| self.constrain(a, tote).is_some())
    }
}
