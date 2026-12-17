//! The largest of a chart's cell radii, without reading every cell.
//!
//! The largest radius is the farthest any place in the chart lies from its
//! nearest site, so a box of the chart bounds it without any cell. From the
//! box's centre `c`, with half-edge `e` and half-diagonal `h`:
//!
//! - no place in the box is farther from the sites than `c` is from its
//!   nearest site, plus `h`;
//! - a place `x` in the unit chart is no farther from a site `s` than
//!   `sqrt(1 + |s|² − 2 x·s)`, and over the box `x·s` is at least
//!   `c·s − e (|s₁| + … )`. Where a hole runs along the rim, this bound
//!   stays within `e |s|` of the truth and the first does not.
//!
//! A place in the box has its nearest site within `2h` of the nearest to
//! `c`. Each box therefore keeps a list of the sites that can be nearest
//! anywhere in it, and its parts search that list alone.
//!
//! Split the cube round the chart depth first. Siblings share one list;
//! keep the lists on the current path rather than two entire levels.
//! Drop a box whose bound falls short of the greatest distance found so far
//! from a place in the chart to its nearest site.
//! A box is ripe once it is small beside its distance to the sites and
//! lists few sites, or splitting removes none. Refine ripe boxes in
//! arrival order so the first small hole cannot spend the entire budget
//! before larger ones come into view. Keep splitting until a bound is
//! within the [`ROOM`] left for rounding, or until the ripe boxes have
//! listed as many sites as there are: past that the holes are too many, or
//! run along a curve or the rim, and splitting no longer tells them apart.
//! A box split no further gives each site it lists its bound on that
//! site's radius. The cells are then read from the greatest bound down,
//! until no bound left reaches the largest radius read.
//!
//! The radius returned is read from a cell, so it is the cell reader's own.
//! It is the largest of all cells provided the reader's rounding stays
//! within [`ROOM`] of the cell's true radius. Sites that share the largest
//! hole to within that are all read, and so are sites that leave the hole
//! as large all round the rim, as on a sphere about the chart's centre:
//! there the boxes spend their budget before they tell the cells apart.

use std::{collections::VecDeque, vec::Vec};

/// A box listing no more sites than this is ripe once it is small enough.
const LEAF: usize = 16;
/// A box is small enough once its half-diagonal is this share of its
/// centre's distance to the nearest site.
const GRAIN: f64 = 1.0 / 32.0;
/// A box with a half-edge this small is split no further.
const FLOOR: f64 = 1.0 / (1u64 << 40) as f64;
/// The relative room left for rounding in every comparison of a bound.
const ROOM: f64 = 1e-9;
/// How many listed sites the boxes opened between two askings to pause
/// hold: a box listing every site is asked about by itself.
const BATCH: usize = 1 << 14;

/// A box by its centre, and where `lists` holds the sites that can be
/// nearest to a place in the box it was split from.
struct Node<const D: usize> {
    centre: [f64; D],
    half: f64,
    from: usize,
    to: usize,
}

/// The search for the largest radius among the cells of sites in the unit
/// chart of `D` dimensions, in steps.
pub(super) struct Search<const D: usize> {
    /// Unopened siblings on the path from the root, deepest last.
    pending: Vec<Node<D>>,
    /// How many sites the boxes opened since the last asking listed.
    examined: usize,
    /// Each split appends a list for its children. Returning to a sibling
    /// discards the lists of all descendants together.
    lists: Vec<usize>,
    /// Ripe boxes waiting to split. Their lists together never exceed
    /// the number of sites, by the refinement budget.
    ripe: VecDeque<Node<D>>,
    saved: Vec<usize>,
    /// The greatest distance found from a place in the chart to its nearest
    /// site.
    least: f64,
    /// How many sites ripe boxes have listed.
    spent: usize,
    /// For each site, the greatest bound on its radius a box split no
    /// further gave it; none, negative infinity.
    bound: Vec<f64>,
    /// The sites given a bound: once the boxes are done, the greatest bound
    /// first.
    found: Vec<usize>,
    ranked: bool,
    /// How many cells have been read.
    pub(super) read: usize,
    /// The largest radius read.
    best: f64,
}

impl<const D: usize> Search<D> {
    /// A search among `count` sites, nothing opened yet.
    pub(super) fn new(count: usize) -> Self {
        Self {
            pending: Vec::from([Node {
                centre: [0.0; D],
                half: 1.0,
                from: 0,
                to: count,
            }]),
            examined: 0,
            lists: (0..count).collect(),
            ripe: VecDeque::new(),
            saved: Vec::new(),
            least: 0.0,
            spent: 0,
            bound: std::vec![f64::NEG_INFINITY; count],
            found: Vec::new(),
            ranked: false,
            read: 0,
            best: 0.0,
        }
    }

    /// Put the first child of a nonempty root at the batch boundary, so
    /// even a small fixture must resume with siblings still to open.
    #[cfg(test)]
    pub(super) fn pause_at_first_child(count: usize) -> Self {
        Self {
            examined: BATCH - count - 1,
            ..Self::new(count)
        }
    }

    /// Search on until the largest radius is known and return it, or until
    /// `pause` says to stop: `None`, to be called again. `cell` reads the
    /// radius of the cell of `sites[i]`. No sites give zero.
    pub(super) fn run(
        &mut self,
        sites: &[[f64; D]],
        mut cell: impl FnMut(usize) -> f64,
        mut pause: impl FnMut() -> bool,
    ) -> Option<f64> {
        while let Some(node) = self.next_box() {
            self.examined += node.to - node.from;
            self.lists.truncate(node.to);
            self.open(sites, node);
            if self.examined >= BATCH {
                self.examined = 0;
                if pause() {
                    return None;
                }
            }
        }
        if !self.ranked {
            self.lists = Vec::new();
            self.saved = Vec::new();
            self.ripe = VecDeque::new();
            let bound = &self.bound;
            self.found
                .sort_unstable_by(|&a, &b| bound[b].total_cmp(&bound[a]).then(a.cmp(&b)));
            self.ranked = true;
        }
        while let Some(&site) = self.found.get(self.read) {
            if self.bound[site] * (1.0 + ROOM) < self.best {
                break;
            }
            self.best = self.best.max(cell(site));
            self.read += 1;
            if pause() {
                return None;
            }
        }
        Some(self.best)
    }

    fn next_box(&mut self) -> Option<Node<D>> {
        if self.pending.is_empty() {
            let node = self.ripe.pop_front()?;
            self.lists.clear();
            self.lists
                .extend_from_slice(&self.saved[node.from..node.to]);
            self.split(node.centre, node.half, 0);
        }
        self.pending.pop()
    }

    /// Drop a box, split it, or keep its sites as candidates.
    fn open(&mut self, sites: &[[f64; D]], node: Node<D>) {
        let Node {
            centre,
            half,
            from,
            to,
        } = node;
        let diagonal = half * (D as f64).sqrt();
        // The place of the box nearest the chart's centre.
        let inner = centre.map(|c| c.signum() * (c.abs() - half).max(0.0));
        if inner.iter().map(|x| x * x).sum::<f64>() > 1.0 {
            return;
        }
        let list = &self.lists[from..to];
        let square = |p: [f64; D], s: [f64; D]| -> f64 {
            (0..D).map(|k| (s[k] - p[k]) * (s[k] - p[k])).sum()
        };
        // The centre's nearest site, and the rim's bound, both squared.
        let (mut near, mut first, mut rim) = (f64::INFINITY, [0.0; D], f64::INFINITY);
        for &i in list {
            let s = sites[i];
            let from = square(centre, s);
            if from < near {
                (near, first) = (from, s);
            }
            let reach: f64 = (0..D)
                .map(|k| s[k] * s[k] - 2.0 * (centre[k] * s[k] - half * s[k].abs()))
                .sum();
            rim = rim.min(1.0 + reach);
        }
        if !near.is_finite() {
            // Every site is beyond binary64 range of the box: read them all.
            for &i in list {
                give(&mut self.bound, &mut self.found, i, f64::INFINITY);
            }
            return;
        }
        let near = near.sqrt();
        let bound = (near + diagonal).min(rim.max(0.0).sqrt());
        let inside = centre.iter().map(|x| x * x).sum::<f64>() <= 1.0;
        let known = if inside {
            near
        } else {
            (list.iter().map(|&i| square(inner, sites[i])))
                .fold(f64::INFINITY, f64::min)
                .sqrt()
        };
        self.least = self.least.max(known);
        if bound < self.least * (1.0 - ROOM) {
            return;
        }
        let within = ((near + 2.0 * diagonal) * (1.0 + ROOM)).powi(2);
        // Whether some place of the box is no farther from `s` than from
        // the centre's nearest site: across their bisector the box's
        // farthest reach along `s − first` is `half` a side each way.
        let owns = |s: [f64; D]| -> bool {
            let (mut past, mut scale) = (0.0, 0.0);
            for k in 0..D {
                let along = s[k] - first[k];
                let middle = centre[k] - (s[k] * 0.5 + first[k] * 0.5);
                past += middle * along + half * along.abs();
                scale += (middle.abs() + half) * along.abs();
            }
            past >= -ROOM * scale
        };
        for at in from..to {
            let i = self.lists[at];
            let s = sites[i];
            if square(centre, s) <= within && owns(s) {
                self.lists.push(i);
            }
        }
        let kept = self.lists.len() - to;
        let ripe = diagonal <= GRAIN * near && (kept <= LEAF || kept == to - from);
        if ripe {
            self.spent = self.spent.saturating_add(kept);
        }
        let done = ripe && (self.spent > sites.len() || diagonal <= ROOM * near);
        if done || half <= FLOOR {
            for &i in &self.lists[to..] {
                give(&mut self.bound, &mut self.found, i, bound);
            }
        } else if ripe {
            let start = self.saved.len();
            self.saved.extend_from_slice(&self.lists[to..]);
            self.ripe.push_back(Node {
                centre,
                half,
                from: start,
                to: start + kept,
            });
        } else {
            self.split(centre, half, to);
        }
    }

    fn split(&mut self, centre: [f64; D], half: f64, from: usize) {
        for part in (0..1usize << D).rev() {
            let mut c = centre;
            for (k, x) in c.iter_mut().enumerate() {
                *x += if part >> k & 1 == 0 { -0.5 } else { 0.5 } * half;
            }
            self.pending.push(Node {
                centre: c,
                half: half * 0.5,
                from,
                to: self.lists.len(),
            });
        }
    }
}

/// Raise the `bound` of `site` to `value`, and count the site `found` the
/// first time.
fn give(bound: &mut [f64], found: &mut Vec<usize>, site: usize, value: f64) {
    if bound[site] == f64::NEG_INFINITY {
        found.push(site);
    }
    bound[site] = bound[site].max(value);
}
