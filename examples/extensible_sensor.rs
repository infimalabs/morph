//! Append detail to an existing position alarm. Integer codes, half-open intervals.
use morph::cubic::{CubicStep, Orientation};
use morph::partition::{Partition, RankSpan};
use morph::split::{Weights, shares};
use std::ops::Range;

#[path = "extensible_sensor/archive_tune.rs"]
mod archive_tune;
#[path = "extensible_sensor/carriage.rs"]
mod carriage;
#[path = "extensible_sensor/staged.rs"]
mod staged;
#[path = "extensible_sensor/versioned.rs"]
mod versioned;

const N: u64 = 4096;
const BANDS: usize = 16;
const FRAMES: usize = 512;

struct Ends {
    home: [u64; 2],
    detail: [[u64; BANDS]; 2],
}

impl Ends {
    // Independently place the cut in each of eight pairs in either half.
    fn new(trip: u64, first: [[f64; BANDS / 2]; 2]) -> Self {
        let detail = std::array::from_fn(|h| {
            let size = [trip, N - trip][h];
            let weights: [f64; BANDS] = std::array::from_fn(|i| {
                let w = first[h][i / 2];
                if i % 2 == 0 { w } else { 1.0 - w }
            });
            let mut ends = Weights::of(&weights).unwrap().ends(size);
            let mut last = 0;
            std::array::from_fn(|_| {
                let end = ends.next().unwrap();
                assert!(
                    (1..=256).contains(&(end - last)),
                    "band offset must fit a byte"
                );
                last = end;
                end
            })
        });
        Self {
            home: [trip, N],
            detail,
        }
    }

    fn view(&self) -> Chart<'_> {
        Chart {
            home: Partition::from_ends(&self.home).unwrap(),
            detail: self
                .detail
                .each_ref()
                .map(|ends| Partition::from_ends(ends).unwrap()),
        }
    }
}

struct Chart<'a> {
    home: Partition<'a>,
    detail: [Partition<'a>; 2],
}

impl Chart<'_> {
    fn encode(&self, x: u64) -> Option<[u8; 3]> {
        self.prefix(RankSpan::new(N, x..x.checked_add(1)?)?, 3)
    }

    fn prefix(&self, span: RankSpan, depth: u8) -> Option<[u8; 3]> {
        let (h, local) = span.locate(self.home).ok()?;
        let mut data = [h as u8, 0, 0];
        if depth >= 2 {
            let (band, offsets) = local.locate(self.detail[h]).ok()?;
            data[1] = band as u8;
            if depth == 3 {
                data[2] = offsets.exact()? as u8;
            }
        }
        Some(data)
    }

    // Possible original positions, not a point estimate. None means malformed input.
    fn support(&self, fields: &[u8]) -> Option<Range<u64>> {
        let (&h, rest) = fields.split_first()?;
        let area = self.home.range(h.into())?;
        let bands = self.detail[h as usize];
        let local = match rest {
            [] => return Some(area),
            &[b] => RankSpan::new(bands.total(), bands.range(b.into())?)?,
            &[b, d] => bands.point((b.into(), d.into()))?,
            _ => return None,
        };
        Some(local.lift(self.home, h.into())?.ranks())
    }

    fn reframe(&self, fields: &[u8], target: &Self) -> Option<[u8; 3]> {
        target.prefix(RankSpan::new(N, self.support(fields)?)?, 3)
    }
}

#[derive(Clone, Copy)]
enum Request {
    Alarm(u64, u64),
    Position,
}

impl Request {
    fn answer(self, r: Range<u64>) -> Option<u64> {
        match self {
            Self::Position => (r.end == r.start + 1).then_some(r.start),
            Self::Alarm(a, b) if r.end <= a || r.start >= b => Some(0),
            Self::Alarm(a, b) if r.start >= a && r.end <= b => Some(1),
            Self::Alarm(_, _) => None,
        }
    }
}

fn positions() -> [u64; FRAMES] {
    std::array::from_fn(|t| {
        // Synthetic reversible carriage sweep; each position held until end of tick only.
        let phase = (83 * t as u64) % (2 * (N - 1));
        phase.min(2 * (N - 1) - phase)
    })
}

const HOME: Request = Request::Alarm(2048, N);
const WINDOW: Request = Request::Alarm(1800, 2300);

#[derive(Default)]
struct Bill {
    kept: usize,
    measured: usize,
    unavailable: usize,
}

// Old readers still read one byte per frame. New readers also open segments of
// fixed-width suffixes. The initial format is shared; later segments pay for a header.
struct Segment {
    header: [u8; 3],
    suffixes: Vec<u8>,
}

impl Segment {
    fn new(t: usize, depth: usize) -> Self {
        let [lo, hi] = u16::try_from(t).unwrap().to_le_bytes();
        Self {
            header: [lo, hi, depth as u8],
            suffixes: Vec::new(),
        }
    }

    fn start(&self) -> usize {
        u16::from_le_bytes([self.header[0], self.header[1]]).into()
    }

    fn depth(&self) -> usize {
        self.header[2].into()
    }

    fn suffix(&self, t: usize) -> &[u8] {
        let width = self.depth() - 1;
        let pos = (t - self.start()) * width;
        &self.suffixes[pos..pos + width]
    }
}

fn replay(name: &str, c: &Chart<'_>, fixed: Option<usize>, raw_side: bool, xs: &[u64]) {
    let mut legacy = Vec::with_capacity(xs.len());
    let mut depth = fixed.unwrap_or(1);
    let mut segments = vec![Segment::new(0, depth)];
    let mut bills: [Bill; 4] = std::array::from_fn(|_| Bill::default());
    for (t, &x) in xs.iter().enumerate() {
        if segments.last().unwrap().depth() != depth {
            segments.push(Segment::new(t, depth));
        }
        let h = u8::from(x >= 2048);
        legacy.push(h);
        if depth > 1 {
            let fields = if raw_side {
                (x as u16).to_be_bytes()
            } else {
                let [old, band, offset] = c.encode(x).unwrap();
                assert_eq!(old, h);
                [band, offset]
            };
            segments
                .last_mut()
                .unwrap()
                .suffixes
                .extend_from_slice(&fields[..depth - 1]);
        }
        // A request arrives only AFTER acquisition; its next change is not announced.
        let epoch = t / (FRAMES / 4);
        let query = [HOME, WINDOW, Request::Position, HOME][epoch];
        let index = if t % 2 == 0 { t } else { t.saturating_sub(2) };
        let i = segments.partition_point(|s| s.start() <= index) - 1;
        let suffix = segments[i].suffix(index);
        let h = legacy[index];
        let support = if raw_side && !suffix.is_empty() {
            let start = u64::from(suffix[0]) << 8;
            match suffix {
                [_, lo] => {
                    let x = start + u64::from(*lo);
                    x..x + 1
                }
                _ => start..start + 256,
            }
        } else {
            let mut row = [h, 0, 0];
            row[1..1 + suffix.len()].copy_from_slice(suffix);
            c.support(&row[..1 + suffix.len()]).unwrap()
        };
        let actual = xs[index]; // scorer only; separated from decoding the archived columns
        let wanted = query.answer(actual..actual + 1).unwrap();
        let bill = &mut bills[epoch];
        if let Some(decision) = query.answer(support) {
            assert_eq!(decision, wanted);
            bill.kept += 1;
        } else if index == t {
            // One paid observation of the still stationary carriage; not available for a past tick.
            assert_eq!(query.answer(x..x + 1), Some(wanted));
            bill.measured += 1;
        } else {
            bill.unavailable += 1;
        }
        if fixed.is_none() {
            let wanted_depth = match query {
                Request::Alarm(2048, N) => 1,
                Request::Alarm(_, _) => 2,
                Request::Position => 3,
            };
            // Add or remove at most one field for subsequent arrivals, never backfill.
            depth = wanted_depth.clamp(depth.saturating_sub(1), depth + 1);
        }
    }
    let bytes = legacy.len()
        + segments.iter().map(|s| s.suffixes.len()).sum::<usize>()
        + 3 * (segments.len() - 1);
    print!("{name:18} {bytes:4} bytes");
    for bill in &bills {
        print!(
            "  {:3}/{:2}/{:2}",
            bill.kept, bill.measured, bill.unavailable
        );
    }
    println!();
}

// A caller tightens an error budget *only in the first pair* of its lower half.
// Choose the least relabeling that meets the two new maximum band widths.
fn local_changes(choices: &[(f64, &str)]) {
    let uniform = [[0.5; BANDS / 2]; 2];
    let mut old = Ends::new(2048, uniform);
    let mut prev_cut = 128;
    let mut ordinary = prev_cut;
    println!(
        "Local width caps (left,right): choice, cut, changed bands/offsets/outside, unrestricted cut/movement"
    );
    for (left, right) in [(160, 112), (160, 100), (128, 128)] {
        let (ends, name, cut) = choices
            .iter()
            .map(|&(w, name)| {
                let mut first = uniform;
                first[0][0] = w;
                let ends = Ends::new(2048, first);
                let cut = ends.detail[0][0];
                (ends, name, cut)
            })
            .filter(|(_, _, cut)| *cut <= left && 256 - cut <= right)
            .min_by_key(|(_, _, cut)| cut.abs_diff(prev_cut))
            .unwrap();
        let (a, b) = (old.view(), ends.view());
        let mut changed = 0;
        let mut offsets = 0;
        let mut outside = 0;
        for x in 0..N {
            let original = a.encode(x).unwrap();
            let new = a.reframe(&original, &b).unwrap();
            assert_eq!(original[0], new[0]);
            changed += u64::from(original[1] != new[1]);
            offsets += usize::from(original[2] != new[2]);
            outside += usize::from(x >= 256 && original != new);
        }
        assert_eq!(changed, cut.abs_diff(prev_cut));
        assert_eq!(outside, 0);
        let nearest = ordinary.clamp(256 - right, left);
        println!(
            "({left},{right}): {name} {cut}, {changed}/{offsets}/{outside}; ordinary {nearest}/{}",
            nearest.abs_diff(ordinary)
        );
        ordinary = nearest;
        prev_cut = cut;
        old = ends;
    }
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (None, None) => archive(),
        (Some("--carriage"), None) => carriage::demo(),
        (Some("--route-carriage"), None) => carriage::route::demo(),
        (Some("--refinement-audit"), None) => staged::audit::run(),
        (Some("--schedule"), Some(mode)) if args.next().is_none() => {
            carriage::schedule::run(&mode)?
        }
        (Some("--tune-archive"), None) => archive_tune::run(),
        _ => {
            return Err(
                "usage: extensible_sensor [--carriage|--route-carriage|--refinement-audit|--schedule safe|empirical|--tune-archive]",
            );
        }
    }
    Ok(())
}

fn archive() {
    let share = |q| shares(CubicStep::new(q, Orientation::Forward).unwrap().scale())[0];
    let p = share(1.0);
    let g = share(2.0);
    let home = Ends::new(2048, [[p; BANDS / 2]; 2]);
    let golden = Ends::new(2048, [[g; BANDS / 2]; 2]);
    versioned::run(golden.view(), home.view());
    local_changes(&[(0.5, "unity"), (p, "plastic"), (g, "golden")]);
    let moved = Ends::new(2560, [[0.5; BANDS / 2]; 2]);
    let equal = Ends::new(2048, [[0.5; BANDS / 2]; 2]);
    let (c, m, eq) = (home.view(), moved.view(), equal.view());
    staged::run(&eq);
    for x in 0..N {
        let old = c.encode(x).unwrap();
        let new = c.reframe(&old, &m).unwrap();
        assert_eq!(new, m.encode(x).unwrap());
        assert_eq!(m.reframe(&new, &c), Some(old));
        for n in 1..=3 {
            assert!(c.support(&old[..n]).unwrap().contains(&x));
            assert_eq!(
                HOME.answer(c.support(&old[..n]).unwrap()),
                Some(old[0].into())
            );
        }
    }
    assert!(c.encode(N).is_none() && c.support(&[0, 16]).is_none());
    let a = c.encode(1799).unwrap();
    let b = c.encode(1800).unwrap();
    assert_eq!(a[..2], b[..2]);
    assert_eq!(WINDOW.answer(c.support(&a[..2]).unwrap()), None);
    assert!(c.reframe(&a[..2], &m).is_none());
    println!(
        "All {N} codes reframed and restored. Collision: {a:?} and {b:?} need opposite window alarms."
    );
    println!(
        "Synthetic 512 frames. Bytes plus archive answers / fresh reads / unknown in home, window, position, home-return epochs."
    );
    let xs = positions();
    for (name, chart, depth, raw) in [
        ("legacy", &c, Some(1), false),
        ("plastic + band", &c, Some(2), false),
        ("ordinary + band", &eq, Some(2), false),
        ("plastic + residual", &c, Some(3), false),
        ("legacy + raw u16", &c, Some(3), true),
        ("grow plastic", &c, None, false),
        ("grow equal", &eq, None, false),
        ("grow raw bytes", &c, None, true),
    ] {
        replay(name, chart, depth, raw, &xs);
    }
}
