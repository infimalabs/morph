//! An immutable partition gives stronger evidence than a clean textual merge.
use super::controls::{CLEAR, chunk, replace};
use super::{BASE, FLEX, ORDERS, Scope, Shape, shape};

const SWITCH: usize = 0;
const A: usize = 2;
const B: usize = 4;
const C: usize = 6;
const TAIL: usize = 8;
const SLOTS: usize = TAIL + 1;
const INITIAL: usize = 1486;
const TRIM: usize = 12;
const GROWTH: usize = 13;
const SECOND: usize = 8;
const FINAL: usize = INITIAL + GROWTH - TRIM + SECOND;
const HIGH: usize = INITIAL + GROWTH + SECOND;

#[derive(Clone, Copy)]
struct File<'a> {
    scope: Scope<'a>,
    layout: u32,
    blocks: [&'a [u8]; SLOTS],
}

// Setting a slot is idempotent. A disabled section is removed, not installed.
#[derive(Clone, Copy)]
struct Edit<'a> {
    id: usize,
    write: usize,
    body: &'a [u8],
}

impl<'a> File<'a> {
    fn set(mut self, edit: Edit<'a>) -> Self {
        self.blocks[edit.write] = if self.blocks[SWITCH] == b"on\n" {
            edit.body
        } else {
            b""
        };
        self
    }

    fn measure(&self, bill: &mut Work) -> Option<Shape> {
        self.blocks.iter().try_fold([0; 2], |sum, bytes| {
            bill.partition += bytes.len();
            replace(sum, [0; 2], chunk(bytes)?)
        })
    }
}

struct View<'a> {
    file: &'a File<'a>,
    counts: std::cell::OnceCell<Option<Shape>>,
}

impl<'a> View<'a> {
    fn new(file: &'a File<'a>) -> Self {
        Self {
            file,
            counts: std::cell::OnceCell::new(),
        }
    }

    fn measure(&self, bill: &mut Work) -> Option<Shape> {
        *self.counts.get_or_init(|| self.file.measure(bill))
    }
}

#[derive(Clone, Copy)]
struct Quote<'a> {
    source: &'a File<'a>,
    edit: Edit<'a>,
    removed: Shape,
    added: Shape,
}

impl<'a> Quote<'a> {
    fn prepare(source: &'a File<'a>, edit: Edit<'a>, bill: &mut Work) -> Option<Self> {
        let old = source.blocks[edit.write];
        let new = source.set(edit).blocks[edit.write];
        bill.prepare += old.len() + new.len() + source.blocks[SWITCH].len();
        Some(Self {
            source,
            edit,
            removed: chunk(old)?,
            added: chunk(new)?,
        })
    }

    // Supply a fresh view at use, including after a pause. Counts and contents
    // come from the same immutable snapshot. No verdict survives this call.
    fn project(
        &self,
        view: &View<'_>,
        edit: Edit<'_>,
        whole: bool,
        bill: &mut Work,
    ) -> Option<Shape> {
        let old = self.source;
        let now = view.file;
        let w = edit.write;
        if old.scope != now.scope
            || old.layout != now.layout
            || self.edit.id != edit.id
            || self.edit.write != w
            || !bill.same(self.edit.body, edit.body)
        {
            return None;
        }
        let same = |i: usize| bill.same(old.blocks[i], now.blocks[i]);
        let valid = if whole {
            (0..SLOTS).all(same)
        } else {
            [SWITCH, w - 1, w, w + 1].into_iter().all(same)
        };
        if !valid {
            return None;
        }
        replace(view.measure(bill)?, self.removed, self.added)
    }
}

#[derive(Default, Debug)]
struct Work {
    partition: usize,
    prepare: usize,
    compare: usize,
    copied: usize,
    parsed: usize,
    retained: usize,
    invalid: usize,
    checks: usize,
    retries: usize,
}

impl Work {
    fn same(&mut self, a: &[u8], b: &[u8]) -> bool {
        self.compare += a.len().min(b.len());
        a == b
    }

    fn prediction_bytes(&self) -> usize {
        self.partition + self.prepare + self.compare
    }
}

// Under Scope::crosses, a committed value above flex fails even if unchanged.
// Thus each rejection predicate is monotone despite the inherited-debt rule.
fn crossing(scope: Scope<'_>, low: Shape, high: Shape) -> Option<bool> {
    if scope.crosses(low)?.contains(&true) {
        Some(true)
    } else if scope.crosses(high)? == [false; 2] {
        Some(false)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug)]
enum Method {
    Compose,
    Exact,
    Incremental,
    Transport,
}

fn scan(
    method: Method,
    source: &File<'_>,
    now: &File<'_>,
    offers: &[Edit<'_>],
) -> (Option<(usize, Vec<u8>)>, Work) {
    let mut bill = Work::default();
    let view = View::new(now);
    for (step, &edit) in offers.iter().enumerate() {
        bill.retries = step;
        let preview = match method {
            Method::Compose => None,
            Method::Incremental => Quote::prepare(now, edit, &mut bill)
                .and_then(|q| replace(view.measure(&mut bill)?, q.removed, q.added)),
            Method::Exact | Method::Transport => {
                bill.retained = size_of::<Quote<'_>>();
                Quote::prepare(source, edit, &mut bill).and_then(|q| {
                    q.project(&view, edit, matches!(method, Method::Exact), &mut bill)
                })
            }
        };
        if !matches!(method, Method::Compose) && preview.is_none() {
            bill.invalid += 1;
        }
        if preview.and_then(|s| crossing(now.scope, s, s)) == Some(true) {
            continue;
        }
        let bytes = now.set(edit).blocks.concat();
        bill.copied += now.blocks[SWITCH].len() + bytes.len();
        bill.parsed += bytes.len();
        bill.checks += 1;
        let actual = shape(&bytes);
        if preview.is_some() {
            assert_eq!(actual, preview);
        }
        if actual.and_then(|s| now.scope.crosses(s)) == Some([false; 2]) {
            return (Some((edit.id, bytes)), bill);
        }
    }
    (None, bill)
}

struct Batch {
    tail: String,
    trim: String,
    first: String,
    second: String,
}

impl Batch {
    fn new() -> Self {
        // One flag, four guards and three occupied edit slots before growth.
        Self {
            tail: "tail\n".repeat(INITIAL - TAIL - TRIM),
            trim: "b\n".repeat(TRIM + 1),
            first: "A\n".repeat(GROWTH + 1),
            second: "C\n".repeat(SECOND + 1),
        }
    }

    fn offers(&self) -> (File<'_>, [Edit<'_>; 3]) {
        let base = File {
            scope: CLEAR,
            layout: 1,
            blocks: [
                b"on\n",
                b"a:\n",
                b"a\n",
                b"b:\n",
                self.trim.as_bytes(),
                b"c:\n",
                b"c\n",
                b"end\n",
                self.tail.as_bytes(),
            ],
        };
        let bodies = [self.first.as_bytes(), b"B\n", self.second.as_bytes()];
        let edits = std::array::from_fn(|i| Edit {
            id: i + 1,
            write: [A, B, C][i],
            body: bodies[i],
        });
        (base, edits)
    }
}

#[test]
fn predict_every_prefix_before_composing_it() {
    let batch = Batch::new();
    let (base, edits) = batch.offers();
    let bill = &mut Work::default();
    let quotes = edits.map(|e| Quote::prepare(&base, e, bill).unwrap());
    let mut crossings = Vec::new();
    for order in ORDERS {
        let mut current = base;
        let mut text = base.blocks.concat();
        for (step, id) in order.into_iter().enumerate() {
            let edit = edits[id - 1];
            let predicted = quotes[id - 1]
                .project(&View::new(&current), edit, false, bill)
                .unwrap();
            if crossing(CLEAR, predicted, predicted).unwrap() {
                crossings.push((order, step + 1));
                assert_eq!(predicted[0], HIGH);
            }
            // Shadow every prefix, even a refusal. Independently splice flat
            // text between named delimiters, not at partition offsets.
            let left = base.blocks[edit.write - 1];
            let right = base.blocks[edit.write + 1];
            let find = |s: &[u8]| text.windows(s.len()).position(|w| w == s).unwrap();
            text.splice(
                find(left) + left.len()..find(right),
                edit.body.iter().copied(),
            );
            current = current.set(edit);
            assert_eq!(current.blocks.concat(), text);
            assert_eq!(shape(&text), Some(predicted));
        }
        assert_eq!(shape(&text).unwrap()[0], FINAL);
    }
    assert_eq!(crossings, [([1, 3, 2], 2), ([3, 1, 2], 2)]);
    println!("generated crossings {crossings:?}");
}

#[test]
fn compare_ordered_scans_on_the_same_snapshot() {
    let batch = Batch::new();
    let (base, [a, b, c]) = batch.offers();
    let busy = base.set(a);
    let mut stale = busy;
    stale.blocks[B + 1] = b"x:\n";
    for (case, now, offers, saved) in [
        ("quiet", base, &[a][..], 0),
        ("busy", busy, &[c, b][..], 1),
        ("stale", stale, &[c, b][..], 0),
    ] {
        let (want, direct) = scan(Method::Compose, &base, &now, offers);
        assert_eq!(want.as_ref().unwrap().0, offers.last().unwrap().id);
        println!("{case} direct {direct:?}");
        for method in [Method::Exact, Method::Incremental, Method::Transport] {
            let (got, work) = scan(method, &base, &now, offers);
            assert_eq!(got, want);
            assert_eq!(work.retries, direct.retries);
            let avoided = direct.checks - work.checks;
            match method {
                Method::Transport => {
                    assert_eq!(avoided, saved);
                    assert_eq!(work.invalid, if case == "stale" { offers.len() } else { 0 });
                }
                Method::Incremental => assert_eq!(avoided, direct.retries),
                _ => assert_eq!(avoided, 0),
            }
            let extra = work.prediction_bytes();
            // At one unit per input byte copied or parsed, with storage free.
            let saving = direct.copied + direct.parsed - work.copied - work.parsed;
            assert_eq!(saving > extra, avoided != 0);
            println!(
                "{case} {method:?} {work:?}; buy iff {avoided} × avoided bill > {extra} read units"
            );
        }
    }
}

#[test]
fn revalidate_the_read_write_and_boundary_after_a_pause() {
    let batch = Batch::new();
    let (base, [a, _, c]) = batch.offers();
    let current = base.set(a);
    let bill = &mut Work::default();
    let saved = Quote::prepare(&base, c, bill).unwrap();
    let resume =
        |now: &File<'_>, edit| saved.project(&View::new(now), edit, false, &mut Work::default());
    assert_eq!(resume(&current, c).unwrap()[0], HIGH);
    assert_eq!(resume(&current, Edit { id: a.id, ..c }), None);
    let other = batch.second.replace('C', "D");
    assert_eq!(
        resume(
            &current,
            Edit {
                body: other.as_bytes(),
                ..c
            }
        ),
        None
    );

    for (slot, data) in [
        (SWITCH, &b"no\n"[..]),
        (C, b"x\n"),
        (C - 1, b"x:\n"),
        (C + 1, b"fin\n"),
        (A - 1, b"z:\n"),
    ] {
        let mut next = current;
        next.blocks[slot] = data;
        assert_eq!(next.measure(bill), current.measure(bill));
        let projected = resume(&next, c);
        let (result, cost) = scan(Method::Transport, &base, &next, &[c]);
        assert_eq!(result, scan(Method::Compose, &base, &next, &[c]).0);
        if slot == A - 1 {
            assert_eq!(projected.unwrap()[0], HIGH);
            assert_eq!(cost.checks, 0);
        } else {
            assert_eq!(projected, None);
            assert_eq!((cost.invalid, cost.checks), (1, 1));
        }
        // Same-size changed input turns a predicted crossing into a fit.
        assert_eq!(result.is_some(), slot == SWITCH);
    }

    assert_eq!(
        resume(
            &File {
                layout: 2,
                ..current
            },
            c
        ),
        None
    );
    for scope in [
        Scope {
            path: "new.rs",
            ..CLEAR
        },
        Scope { policy: 2, ..CLEAR },
        Scope {
            latch: Some([true, false]),
            ..CLEAR
        },
        Scope {
            committed: Some([HIGH, 1]),
            ..CLEAR
        },
        Scope {
            latch: None,
            ..CLEAR
        },
    ] {
        let changed = File { scope, ..current };
        assert_eq!(resume(&changed, c), None);
        let (answer, cost) = scan(Method::Transport, &base, &changed, &[c]);
        assert_eq!(answer, None);
        assert_eq!((cost.invalid, cost.checks), (1, 1));
    }
}

#[test]
fn a_duplicate_or_split_separator_is_not_an_independent_addition() {
    let batch = Batch::new();
    let (mut base, [a, _, _]) = batch.offers();
    base.blocks[A] = b"";
    let installed = base.set(a);
    let (got, cost) = scan(Method::Transport, &base, &installed, &[a]);
    assert_eq!(got.unwrap().1, installed.blocks.concat());
    assert_eq!((cost.invalid, cost.checks), (1, 1));

    // Both tails have the same stand-alone shape. Only one joins the LF.
    let mut seam = base;
    seam.blocks[TAIL - 1] = b"x\r";
    seam.blocks[TAIL] = b"\n";
    let mut closed = seam;
    closed.blocks[TAIL - 1] = b"x\n";
    assert_eq!(shape(b"x\r"), shape(b"x\n"));
    let (result, work) = scan(Method::Transport, &base, &seam, &[a]);
    assert_eq!((work.invalid, work.checks), (1, 1));
    let split = shape(&result.unwrap().1).unwrap();
    let complete = shape(&closed.set(a).blocks.concat()).unwrap();
    assert_eq!(complete, [split[0] + 1, split[1]]);
}

#[test]
fn only_a_strict_lower_crossing_can_skip_composition() {
    for i in 0..2 {
        let mut over = FLEX;
        over[i] += 1;
        assert_eq!(crossing(CLEAR, BASE, FLEX), Some(false));
        assert_eq!(crossing(CLEAR, FLEX, over), None);
        assert_eq!(crossing(CLEAR, over, over), Some(true));
        let debt = Scope {
            committed: Some(over),
            ..CLEAR
        };
        assert_eq!(crossing(debt, BASE, over), None);
        assert_eq!(crossing(debt, FLEX, over), Some(true));
    }
}

#[derive(PartialEq)]
enum Recipe {
    Logical,
    Lf,
}

struct Measurement<'a> {
    bytes: &'a [u8],
    recipe: Recipe,
    value: Shape,
}

fn measure<'a>(
    bytes: &'a [u8],
    recipe: Recipe,
    saved: Option<&Measurement<'_>>,
    work: &mut Work,
) -> Measurement<'a> {
    let value = match saved {
        Some(old) if old.recipe == recipe && work.same(old.bytes, bytes) => old.value,
        _ => {
            work.parsed += bytes.len();
            match recipe {
                Recipe::Logical => shape(bytes).unwrap(),
                Recipe::Lf => [bytes.iter().filter(|&&b| b == b'\n').count(), bytes.len()],
            }
        }
    };
    Measurement {
        bytes,
        recipe,
        value,
    }
}

#[test]
fn retain_the_measurement_not_the_decision() {
    let text = format!("{}x\u{2028}", "row\n".repeat(FINAL - 1));
    let bytes = text.as_bytes();
    let raw = measure(bytes, Recipe::Logical, None, &mut Work::default());
    assert_eq!(raw.value[0], FINAL);
    let blind = CLEAR.crosses(raw.value);
    assert_eq!(blind, Some([false; 2]));
    let latched = Scope {
        latch: Some([true, false]),
        ..CLEAR
    };
    let mut cold = Work::default();
    let mut warm = Work::default();
    let full = measure(bytes, Recipe::Logical, None, &mut cold);
    let reused = measure(bytes, Recipe::Logical, Some(&raw), &mut warm);
    assert_eq!(latched.crosses(full.value), Some([true, false]));
    assert_eq!(latched.crosses(reused.value), latched.crosses(full.value));
    assert_ne!(latched.crosses(reused.value), blind);
    assert_eq!(
        (cold.parsed, warm.parsed, warm.compare),
        (bytes.len(), 0, bytes.len())
    );
    let changed = measure(bytes, Recipe::Lf, Some(&raw), &mut warm);
    assert_eq!(changed.value[0], FINAL - 1);
    assert_eq!(warm.parsed, bytes.len());
    let sibling = text.replacen("row", "r\nw", 1);
    let fresh = measure(sibling.as_bytes(), Recipe::Logical, Some(&raw), &mut warm);
    assert_eq!(fresh.value, [FINAL + 1, bytes.len()]);
    assert_eq!(warm.parsed, 2 * bytes.len());
}
