//! Compiled inside the disposable reader. Only the projection schedule changes.
use super::*;
use spice::rooms::{MAX_CATCH_UP_BYTES, MAX_CATCH_UP_ITEMS};
use std::cell::RefCell;

mod bound;
mod cases;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Original,
    // No independence guarantee for the sources: keep all reads in place.
    Volatile,
    Ordered,
    Journal,
}

type Shown = BTreeMap<Seq, (usize, Publication)>;

fn ordered(
    gathered: &mut Gathered,
    owners: SourceOwners<'_>,
    items: &mut [CatchUpSource],
    shown: &mut Shown,
) {
    let mut window = bound::Window::new(items.len(), MAX_CATCH_UP_BYTES);
    for (index, room) in gathered.rooms.iter_mut().enumerate() {
        let mut reader = RoomSources::new(Some(owners), room.task.born());
        for row in std::mem::take(&mut room.rows) {
            scan(1);
            let Ok(rank) = items[..window.end].binary_search_by_key(&row.seq, |item| {
                compare();
                item.seq
            }) else {
                continue;
            };
            let p = row.project(owners.tape, &mut reader);
            let width = p.to_string().len();
            items[rank].bytes = width;
            let steps = window.observe(width, MAX_CATCH_UP_BYTES, |i| items[i].bytes);
            if steps != 0 {
                record(|b| {
                    b.bounds += steps;
                    b.stops.push(window.end);
                });
            }
            shown.insert(p.seq, (index, p));
        }
    }
}

// Only for immutable sources. Keep one reader per room rather than reopening
// the same repository on each alternation. Do not clone publication bodies.
fn journal_order(
    gathered: &mut Gathered,
    owners: SourceOwners<'_>,
    items: &mut [CatchUpSource],
    shown: &mut Shown,
) {
    let mut rows = BTreeMap::new();
    for (index, room) in gathered.rooms.iter_mut().enumerate() {
        for row in std::mem::take(&mut room.rows) {
            scan(1);
            if items
                .binary_search_by_key(&row.seq, |item| {
                    compare();
                    item.seq
                })
                .is_ok()
            {
                rows.insert(row.seq, (index, row));
            }
        }
    }
    record(|b| b.pending = rows.len());
    let mut readers = BTreeMap::new();
    let mut left = MAX_CATCH_UP_BYTES;
    for item in items {
        let (index, row) = rows.remove(&item.seq).unwrap();
        let reader = readers
            .entry(index)
            .or_insert_with(|| RoomSources::new(Some(owners), gathered.rooms[index].task.born()));
        let p = row.project(owners.tape, reader);
        item.bytes = p.to_string().len();
        shown.insert(p.seq, (index, p));
        let Some(next) = left.checked_sub(item.bytes) else {
            break;
        };
        left = next;
    }
    record(|b| b.readers = readers.len());
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Bill {
    projections: usize,
    opens: usize,
    bytes: usize,
    renders: usize,
    metadata: usize,
    comparisons: usize,
    bounds: usize,
    peak: usize,
    pending: usize,
    readers: usize,
    stops: Vec<usize>,
    order: Vec<Seq>,
    citations: Vec<(TaskStamp, Seq)>,
}

impl Bill {
    fn add(&mut self, page: &Self) {
        self.projections += page.projections;
        self.opens += page.opens;
        self.bytes += page.bytes;
        self.renders += page.renders;
        self.metadata += page.metadata;
        self.comparisons += page.comparisons;
        self.bounds += page.bounds;
        self.peak = self.peak.max(page.peak);
        self.pending = self.pending.max(page.pending);
        self.readers = self.readers.max(page.readers);
    }
}

thread_local! { static BILL: RefCell<Bill> = RefCell::default(); }

fn record(update: impl FnOnce(&mut Bill)) {
    BILL.with(|cell| update(&mut cell.borrow_mut()));
}

fn bill() -> Bill {
    BILL.with(RefCell::take)
}

pub(crate) fn scan(n: usize) {
    record(|b| b.metadata += n);
}

fn compare() {
    record(|b| b.comparisons += 1);
}

fn projected_peak(n: usize) {
    record(|b| {
        b.peak = n;
        if n > 0 && b.readers == 0 {
            b.readers = 1;
        }
    });
}

// Only the mutability counterexample removes this generated repository.
thread_local! { static HIDE_ON: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

pub(crate) fn project(seq: Seq) {
    record(|b| {
        if HIDE_ON.get() == b.projections + 1 {
            let root = std::path::PathBuf::from(std::env::var_os("INBOX_SCRATCH").unwrap());
            std::fs::rename(root.join("citations"), root.join("hidden")).unwrap();
            HIDE_ON.set(0);
        }
        b.order.push(seq);
        b.projections += 1;
    });
}

pub(crate) fn owner(room: &TaskStamp, seq: Seq) {
    record(|b| b.citations.push((room.clone(), seq)));
}

pub(crate) fn render() {
    record(|b| b.renders += 1);
}

pub(crate) fn opened() {
    record(|b| b.opens += 1);
}

pub(crate) fn blob(bytes: usize) {
    record(|b| b.bytes += bytes);
}
