# Run a Morph decision from Rust

Use the unpacked Morph library with Rust and Cargo 1.97.1 or newer. The two clients below work offline against that exact source, with no registry dependencies, research checkout, or Spice installation. They are generated examples, not deployed Spice policies. Keep the [Apache-2.0 license](../LICENSE).

From a prepared Morph checkout, `cargo package --locked --offline -p morph` builds and verifies the archive. Unpack `target/package/morph-0.1.0.crate` with `tar -xf` into an empty directory. Put `budget-caller` and `machine-caller` beside the unpacked `morph-0.1.0`, not inside it. If given the archive already, start at unpacking. Each client is its own project and has its own feature resolution.

## Core client

Save as `budget-caller/Cargo.toml`:

```toml
[package]
name = "budget-caller"
version = "0.1.0"
edition = "2024"

[dependencies]
morph = { path = "../morph-0.1.0", default-features = false }
```

The library in `src/lib.rs` uses only `core`. It groups ordered jobs, then offers independent menus for the resulting ranges. Waiting is an explicit offer; a stale measurement or occupied range admits no new start.

```rust
#![no_std]
use morph::menu::{Error, Offer, Table};
use morph::partition::ordered::{self, Cut, Span, minimize};

mod decisions;
pub use decisions::check;

pub type Range = (usize, usize);

fn cover(setup: Option<u128>) -> Result<(u128, [u64; 3], usize), ordered::Error> {
    let mut scratch = [Cut::default(); 3];
    let plan = minimize(3, &mut scratch, |start| move |end| {
        let n = (end - start) as u128;
        if n > 2 {
            Span::End
        } else {
            setup.map_or(Span::Unknown, |fee| Span::Cost(fee + n * n))
        }
    })?;
    let mut ends = [0; 3];
    let mut count = 0;
    for r in plan.ranges() {
        ends[count] = r.end as u64;
        count += 1;
    }
    Ok((plan.cost(), ends, count))
}

pub fn ranges() -> [Range; 2] {
    let (_, [cut, end, _], count) = cover(Some(3)).unwrap();
    assert_eq!(count, 2);
    [(0, cut as usize), (cut as usize, end as usize)]
}

pub fn propose(
    ranges: [Range; 2], live: Option<Range>, ceiling: usize, fresh: bool, tariff: u32,
) -> Result<[Option<usize>; 2], Error> {
    let held = live.map_or(0, |(a, b)| b - a);
    let offer = |i: usize, saving, units: u64| {
        let (a, b) = ranges[i];
        (fresh && live != Some(ranges[i])).then_some(Offer {
            spend: b - a, saving, transition: units * u64::from(tariff), ..Offer::default()
        })
    };
    let wait = Some(Offer::default());
    let first = Table::<2, 4>::leaf(0, 0, &[wait, offer(0, 8, 2), offer(0, 5, 0)])?;
    let second = Table::leaf(1, 0, &[wait, offer(1, 5, 1)])?;
    Ok(first.join(&second)?.select(ceiling, held, |_| true)?.plan.selected)
}
```

Save as `src/decisions.rs`. The assertions compare the next action against small controls that do not use the corresponding solver.

```rust
use morph::credit::{ReservationError, Reservations};
use morph::paid_read::{ReadError, ReadPlan, prepare_read};
use morph::partition::{Partition, RankSpan, SpanError, ordered};
use morph::price::{Alternative::{Ready, Unpriced}, Price, Refusal, select};
use morph::search::{Cursor, Order, Pause, Probe, Scope, Step};

pub fn check() {
    price_boundary();
    grouping();
    search();
    settle();
    address();
    paid_read();
}

fn price_boundary() {
    let menu = [Ready { benefit: 7, units: 2 }, Ready { benefit: 3, units: 0 }];
    let price = |points| Price { points, units: 1.try_into().unwrap() };
    let cached = select(&menu, price(1)).unwrap();
    for fee in [1, 2, 3] {
        let score = 7 - 2 * fee;
        let direct = usize::from(score < 3);
        let next = if cached.wins(price(fee)) { cached } else { select(&menu, price(fee)).unwrap() };
        assert_eq!(next.index, direct);
    }
    assert!(!cached.strict(price(2))); // tie goes to the first eligible offer
    assert_eq!(select(&[menu[0], Unpriced], price(1)), Err(Refusal::Unpriced(1)));
}

fn grouping() {
    // Exhaust all legal covers of three jobs with at most two jobs per action.
    let possible = [([2, 3, 0], 2), ([1, 3, 0], 2), ([1, 2, 3], 3)];
    for setup in [3, 1] {
        let bill = |(ends, count): ([u64; 3], usize)| {
            ends[..count].iter().scan(0, |start, &end| {
                let width = u128::from(end - *start);
                *start = end;
                Some(setup + width * width)
            }).sum::<u128>()
        };
        let expected = possible.into_iter().min_by_key(|&cuts| bill(cuts)).unwrap();
        let (cost, ends, count) = super::cover(Some(setup)).unwrap();
        assert_eq!((cost, ends, count), (bill(expected), expected.0, expected.1));
    }
    assert_eq!(super::cover(None), Err(ordered::Error::Unknown { start: 2, end: 3 }));
}

fn search() {
    let scope = Scope { view: 1, rule: 1, len: 3 };
    let first: [Probe<u8>; 3] = [Probe::NoMatch, Probe::Unknown, Probe::NoMatch];
    let Step::Paused(cursor, Pause::Unknown) = Cursor::<1>::new(scope, Order::Any)
        .inspect(scope, 3, |i| first[i]) else { panic!("one slot is still unresolved") };
    assert_eq!(cursor.position(), first.len());
    let mut gaps = cursor.deferred();
    let saved = [gaps.next().unwrap()];
    assert_eq!(gaps.next(), None);
    let restore = || Cursor::<1>::restore(scope, Order::Any, first.len(), &saved).unwrap();
    let changed = Scope { view: 2, ..scope };
    assert!(matches!(restore().recheck::<u8>(changed, 1, |_| panic!("no stale probe")), Step::Stale(_)));
    let fresh = [Probe::NoMatch, Probe::Match(9u8), Probe::NoMatch];
    let Step::Found(witness) = restore().recheck(scope, 1, |i| {
        assert_eq!(i, 1); // previously rejected slots are not read again
        fresh[i]
    }) else { panic!("the deferred work now has evidence") };
    let direct = fresh.iter().position(|p| matches!(p, Probe::Match(_))).unwrap();
    assert_eq!((witness.slot, witness.evidence), (direct, 9));
}

fn settle() {
    let mut owed = [0, 0];
    let mut book = Reservations::new(7, 4.try_into().unwrap(), 2, [[0; 2]; 2]).unwrap();
    let before = Partition::from_ends(&[3, 4]).unwrap();
    let after = Partition::from_ends(&[1, 4]).unwrap();
    let a = book.issue(&mut owed, before, None, 2).unwrap();
    let b = book.issue(&mut owed, after, None, 1).unwrap();
    assert_eq!([a.recipient(), b.recipient()], [0, 1]);
    assert_eq!(book.issue(&mut owed, after, None, 1), Err(ReservationError::Full));
    book.correct(&mut owed, a, 1).unwrap();
    // Full ledger: A earns 3 + 1 and pays 4; B earns 1 + 3 and pays 4.
    assert_eq!(owed, [3 + 1 - 4, 1 + 3 - 4]);
    let next = book.issue(&mut owed, after, None, 1).unwrap();
    assert_eq!(next.recipient(), 1); // current scores before this pick: 1 vs 3
    let post_pick = owed;
    assert_eq!(book.correct(&mut owed, a, 1), Err(ReservationError::Ticket));
    assert_eq!(owed, post_pick);
}

fn address() {
    let old = Partition::from_ends(&[3, 6]).unwrap();
    let ranks = old.range(1).unwrap(); // keep the interval, not an invented byte
    let saved = RankSpan::new(old.total(), ranks.clone()).unwrap();
    let repacked = Partition::from_ends(&[2, 2, 6]).unwrap();
    let (cell, offsets) = saved.locate(repacked).unwrap();
    let direct = [0, 0, 2, 2, 2, 2];
    assert!(ranks.clone().all(|i| direct[i as usize] == cell));
    assert_eq!((offsets.ranks(), offsets.exact()), (1..4, None));
    let split = Partition::from_ends(&[4, 6]).unwrap();
    assert_eq!(saved.locate(split), Err(SpanError::Split { cut: 4 }));
}

fn paid_read() {
    // Each state has two units of mass: one timely label and one timeout.
    // The fee is paid even on timeout.
    let plan = prepare_read::<2, 3>(&[[0, 4], [4, 0], [4, 4]], 4).unwrap();
    let (state, map) = plan.checkpoint();
    let restored = ReadPlan::<3>::restore(state, map, 2).unwrap();
    assert_eq!(ReadPlan::<3>::restore(state, &[2], 2), Err(ReadError::InvalidCheckpoint));
    let tie = restored.at_fee(1).unwrap();
    assert_eq!((tie.quote().stop, tie.quote().informed), (4 + 4, 0 + 0 + 4));
    assert!(!tie.quote().buy);
    assert_eq!(tie.act(|| panic!("stop must not read")), Some(0));
    let cheaper = restored.at_fee(0).unwrap();
    assert!(cheaper.quote().buy);
    assert_eq!(cheaper.act(|| Some(1)), Some(1));
    assert_eq!(cheaper.act(|| Some(2)), Some(0)); // modeled timeout
    assert_eq!(cheaper.act(|| None), None); // unverified reply, not timeout
}
```

Save as `src/main.rs`. Here `std` belongs to the executable, not to its library client or Morph. The two processes share a host-written commitment; they do not serialize a Morph value.

```rust
use budget_caller::{check, propose, ranges};
use std::{env, fs, io::Write};

fn main() {
    match env::args().nth(1).as_deref() {
        Some("check") => { check(); println!("core decisions checked"); }
        Some("start") => start(),
        Some("resume") => resume("proof-v1"),
        Some("reordered") => resume("proof-v2"),
        _ => panic!("pass check, start, resume, or reordered"),
    }
}

fn start() {
    let ranges = ranges();
    let pick = propose(ranges, None, 2, true, 1).unwrap();
    let i = pick.iter().position(|&id| id != Some(0)).unwrap();
    let (a, b) = ranges[i];
    let mut receipt = fs::File::create_new("commitment").unwrap();
    writeln!(receipt, "proof-v1 1 {a} {b} {}", pick[i].unwrap()).unwrap();
    println!("start {pick:?}: {a}..{b}");
}

fn resume(current_input: &str) {
    let receipt = fs::read_to_string("commitment").unwrap();
    let mut fields = receipt.split_whitespace();
    // The generated input names model different target orders of the same length.
    if fields.next() != Some(current_input) {
        println!("different proof input; no new launch");
        return;
    }
    let mut saved = fields.map(|n| n.parse::<usize>().unwrap());
    let stamp = saved.next().unwrap();
    let live = (saved.next().unwrap(), saved.next().unwrap());
    let option = saved.next().unwrap(); // stable within this range's menu
    let ranges = ranges();
    assert!(ranges.contains(&live));
    println!("reopened {a}..{b} option {option}", a = live.0, b = live.1);
    println!("drain {:?}", propose(ranges, Some(live), 1, false, 1));
    // Restart at epoch 2: the old reading is stale; the grant is not.
    println!("stale {:?}", propose(ranges, Some(live), 3, stamp == 2, 1).unwrap());
    println!("fresh {:?}", propose(ranges, Some(live), 3, true, 1).unwrap());
    // Separate quote on an idle account at a new tariff, not a release.
    println!("repriced {:?}", propose(ranges, None, 2, true, 4).unwrap());
}
```

In `budget-caller`, run:

```sh
cargo generate-lockfile --offline
cargo tree --locked --offline --prefix none --format '{p} features=[{f}]'
cargo run --locked --offline --quiet -- check
cargo run --locked --offline --quiet -- start
cargo run --locked --offline --quiet -- reordered
cargo run --locked --offline --quiet -- resume
```

The tree has only the client and the unpacked `morph`, with no Morph features. The two-seat start keeps `0..2` and option 1. At ceiling one it is overcommitted: admit no new start. At ceiling three an old reading still admits nothing; a fresh one admits the second range. The idle quote at tariff four prefers option 2 in the first range. Rebuild the table from the original offers when repricing; a formerly dominated offer can disappear from a retained table.

With `reordered`, the cut has the same endpoints but would name a different proof input. The caller withholds a launch and leaves the old commitment untouched.

## Standard-library client

Save as `machine-caller/Cargo.toml`. Enable only `std` on Morph.

```toml
[package]
name = "machine-caller"
version = "0.1.0"
edition = "2024"

[dependencies]
morph = { path = "../morph-0.1.0", default-features = false, features = ["std"] }
```

Save as `src/main.rs`. Both original rows deny preflight. The new policy admits only one; an old class is no longer enough to choose the next action.

```rust
use morph::machine::{Error, Machine, Migration};

fn main() {
    let old_rows = [("pending", [None]), ("pending", [None])];
    let new_rows = [("pending", [None]), ("pending", [Some(0)])];
    let old = Machine::new(7, old_rows.to_vec()).unwrap();
    let new = Machine::new(7, new_rows.to_vec()).unwrap();
    let saved = old.classes()[1];
    assert_eq!(old.classes()[0], saved);
    assert_eq!(old.step(saved, 0), Ok(None));
    assert_eq!(old.migrate(saved, &new, 0), Err(Error::Workspace));
    let Migration::Split { starts, word } = old.migrate(saved, &new, 1).unwrap()
        else { panic!("do not dispatch from the old class") };
    assert_eq!(word, [0]);
    let accepts = starts.map(|i| new_rows[i].1[0].is_some());
    assert_eq!(accepts, [false, true]); // replay the raw table, not class numbers
    for (i, admitted) in starts.into_iter().zip(accepts) {
        assert_eq!(new.step(new.classes()[i], word[0]).unwrap().is_some(), admitted);
    }
    // A separately verified reading identifies row 1. Do not assume that row
    // from Split, or execute the separating word to acquire a permission.
    let next = new.step(new.classes()[1], 0).unwrap().unwrap();
    assert_eq!(new.migrate(next, &old, 0), Ok(Migration::Ready(saved)));
    println!("preflight refused from old class; verified row admits it");
}
```

In `machine-caller`, run:

```sh
cargo generate-lockfile --offline
cargo tree --locked --offline --prefix none --format '{p} features=[{f}]'
cargo run --locked --offline --quiet
```

The tree must now report `std` on Morph and nothing else. `machine` owns its input table and a row-to-class map. Split witnesses need a bounded search over class pairs. The other seven decisions need neither a heap nor `std`; their scratch, rows, capacities and persistent storage are the caller's.

## What should Spice keep?

| Host question and public import | Keep for the next decision | Invalidate or withhold when |
| --- | --- | --- |
| Is a changed disruption charge worth switching for? `price::{select, Support}` | Winning support, ordered eligible menu identity, comparable price units. Within its winning interval reuse the index, including the tie rule. | A rival's terms or eligibility changed, or the price crossed the interval: rerank the full menu. A missing eligible quote refuses the ranking; the price does not fund the winner. |
| Which launches fit after a capacity change? `menu::{Table, Offer}` | Full offers, their stable order and retained resource rows; live commitments by range and option. Reuse a table for a ceiling-only change, subtracting still-live spend. | Rebuild at new prices or eligibility. No proposed launch makes a lease or releases a commitment. For one menu use `menu::single`; use direct code if there is no ranking. |
| Which adjacent proof targets belong in one action? `partition::ordered::{minimize, Cut, Span}` | Exclusive cuts with ordered target, input, legality and pricing identity. Scratch is one slot per target; it is not a checkpoint. | New costs can change the best cuts, and unknown spans are not free. Recompute a quote; preserve the exact cuts and identity of any already-issued action. Spice chooses compatibility, mandatory coverage, and proof keys. |
| May I use a witness after pausing? `search::{Cursor, Scope, Order}` | View and rule stamps, next ordinal, order and deferred slots; retain the evidence with any witness. | A changed order or definitive answer invalidates coverage. Unresolved is not rejected. Direct indexing suffices for all-eligible inputs; `find` suffices for a complete cheap scan. |
| How do I correct a provisional charge after the weights change? `credit::{Reservations, Ticket}` | Keep one authoritative book, its balances, and open tickets together. Open slots retain issue widths, recipient, sequence and provisional cost; future picks use current weights. | Reject closed or foreign tickets. A saved launch commitment alone cannot reconstruct the private book. There is no serialized book format here; the example keeps the book in memory. The host owns durable accounting, roster lineage, measured cost and concurrency. |
| Can a source still be addressed after a repack? `partition::{Partition, RankSpan}` | Frozen source identity, units, ordered boundaries, and exact rank or possible interval. EOF is separate. A common cell may still have an unknown offset. | Don't open a guessed byte when possible ranks split; keep the interval or seek more evidence. Same length does not prove same source. The host must validate source access and any redaction. |
| Should I pay for another observation? `paid_read::{prepare_read, ReadPlan}` | Model identity, action and reply order, risks and reply-to-action map. A fee-only revision reuses the map before buying. | Rebuild on new losses, mass, interpretation or order. Stop on ties. An unverified reply grants no action; a modeled timeout is not an unverified response. A one-off quote without a carried action map can use `price_read`. |
| Can I resume workflow preflight under a new command set? `machine::{Machine, Migration}` | Class ID with exact issuing table and an independently verified common row domain. Retain the table for migration. | A split needs additional authorized evidence, not a guessed start. Incomplete tables, mismatched domains, or exhausted workspace cannot certify a migration. A single known row with no reuse can use direct lookup. |

These are decisions over host-supplied inputs, not authorization. Spice must collect current observations, validate identities and scopes, and commit against current authority before dispatch or delivery. Locking and validating proof receipts, checking privacy, and accounting inbox delivery stay in Spice. The separate [pinned dispatcher comparison](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/governor-account.md) and [coordination studies](https://github.com/infimalabs/morph/blob/HEAD/docs/research/coordination/README.md) are checkout simulations, not dependencies of either client. No runtime or deployment change follows from running the guide.

The Morph checkout regression `cargo test --locked --offline -p morph-checkout --test checkout_consumer -- --ignored --nocapture` packages a fresh archive, reads these recipes from it, and verifies the two resolved paths and feature sets. A user with only the archive can run both recipes without that regression harness.
