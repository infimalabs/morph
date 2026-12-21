# Run a Morph decision from Rust

**What changed?** Start with a direct lookup or scan if it already answers the question. Keep state only for a later choice that would otherwise require more work or information. Imports below start at `morph::`. The first seven rows use the [core client](#core-client) without `std` or an allocator; only the last needs the [standard-library client](#standard-library-client).

| Decision | Smallest operation → what to keep | When to rebuild or withhold |
| --- | --- | --- |
| Has a different offer won? | Compare two scores directly. For repeated prices, `price::select` gives the winning interval and tie rule. | Outside it, rerank. A changed rival, order or eligibility invalidates support; a missing eligible quote refuses the ranking. |
| Which adjacent jobs fit together? | `partition::ordered::minimize` for one bill; `by_count` keeps best cuts by exact count for a new cap or common fee. | Rebuild on new order, legality or base costs. Unknown spans aren't free. Bind issued cuts to the exact input. |
| Can I start more work? | Enumerate a few offers directly. For one menu, pass only eligible offers that fit verified headroom to `menu::single`, keeping `None` slots. Use `menu::Table` for independent menus sharing a ceiling. | Withhold if current live spend is unverified; drain if it exceeds the ceiling. Rebuild changed offers before pruning. Include wait only if legal. A quote doesn't release work. |
| Can I skip failed candidates? | Index or `find` for a cheap scan. Save `search::Cursor` position and gaps with scope and order. | Transfer only a prefix with the same ordered identities and still-valid definitive rejections. A gap is not a rejection. Revalidate a match before acting. |
| Who gets the next turn after a correction? | `credit::reserve` then `settle` if settlement precedes the next pick; `credit::Reservations` if picks overlap open turns. | Bind ordered roster, units and tickets. Save header, slots and balances together. Zero width still ranks on credit; explicit suspension excludes a pick, not an old bill. |
| Can I open a repacked record? | For the same source and units use `partition::Partition` with an exact rank, `RankSpan` with an interval. | Equal length doesn't establish identity. If split, seek evidence; even a common cell needn't give an exact offset. Check access separately. |
| Should I buy one more answer? | Use a trusted answer directly. `paid_read::price_read` quotes once; `prepare_read` saves a reply map to reprice an unissued read. `ReadMenu` compares channels. | Rebuild an unissued plan if the model changes. For a verified reply already bought, if only legal actions shrink, keep the winner if legal or compare the surviving losses in that reply's row. Without a verified reply or permitted action, withhold. |
| Can I continue under new commands? | Look up a verified current row. Otherwise keep the issuing table and class; use `machine::Machine::migrate` or `carry` all possible openings. | Verify a complete ordered effect prefix through the decision point, not just individual receipts. On a split, don't guess the start or execute the diagnostic word. Require agreement for the proposed step. |

These operations don't grant authority. Verify identities, freshness, permissions and delivery independently. In particular, a required clearance isn't an optional purchase. For multi-step review and direct alternatives see the [checkout comparisons](../README.md#full-source-checkout).

## Run either client

Use Rust and Cargo 1.97.1 or newer. Unpack `morph-0.1.0.crate` with `tar -xf` in an empty directory. Create each client directory and its `src` beside the unpacked `morph-0.1.0`, outside any workspace. No registry dependencies or experimental features are needed. Keep the [license](../LICENSE).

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

Save as `src/lib.rs`. Each job group costs its length squared plus a setup fee. The two selected ranges compete for seats. Each menu has an explicit wait and two possible starts.

```rust
#![no_std]
use morph::menu::{Error, Offer, Table};
use morph::partition::ordered::{Cut, Span, minimize};

mod decisions;
pub use decisions::check;

pub type Range = (usize, usize);

fn spans(start: usize, fee: Option<u128>) -> impl Fn(usize) -> Span {
    move |end| {
        let n = (end - start) as u128;
        if n > 2 { Span::End } else { fee.map_or(Span::Unknown, |f| Span::Cost(f + n * n)) }
    }
}

pub fn ranges() -> [Range; 2] {
    let mut scratch = [Cut::default(); 3];
    let mut groups = minimize(3, &mut scratch, |i| spans(i, Some(3))).unwrap().ranges();
    let ranges = core::array::from_fn(|_| {
        let r = groups.next().unwrap();
        (r.start, r.end)
    });
    assert_eq!(groups.next(), None);
    ranges
}

pub fn menu(
    ranges: [Range; 2], live: Option<usize>, eligible: [[bool; 2]; 2], tariff: u32,
) -> Result<Table<2, 4>, Error> {
    let leaf = |i: usize, terms: [(u64, u64); 2]| {
        let (a, b) = ranges[i];
        let offer = |j: usize| {
            let (saving, units) = terms[j];
            (live != Some(i) && eligible[i][j]).then_some(Offer {
                spend: b - a, saving, transition: units * u64::from(tariff), ..Offer::default()
            })
        };
        Table::leaf(i, 0, &[Some(Offer::default()), offer(0), offer(1)])
    };
    leaf(0, [(8, 2), (5, 0)])?.join(&leaf(1, [(5, 1), (3, 1)])?)
}
```

Save as `src/decisions.rs`. The host models trusted storage by keeping the approved values separately. Shape checks can't authenticate a saved search or book.

```rust
use morph::credit::{ReservationError, Reservations};
use morph::paid_read::{ReadChoice, ReadError, ReadMenu, ReadPlan, prepare_read, price_read};
use morph::partition::{Partition, RankSpan, SpanError, ordered};
use morph::price::{Alternative::{Ready, Unpriced}, Price, Refusal, select};
use morph::search::{Cursor, Order, Pause, Probe, Scope, Step, UnchangedPrefix};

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
    use ordered::{CountError, Cut, by_count, minimize};
    let mut scratch = [Cut::default(); 9];
    let plans = by_count(3, 3, &mut scratch, |i| super::spans(i, Some(0))).unwrap();
    assert_eq!(plans.cost(1), Err(CountError::NoCover));
    // Every k-group cover pays the same extra k * fee. No new span reads.
    for (cap, fee) in [(3, 3), (3, 2), (3, 1), (2, 1)] {
        let (bill, k) = (2..=cap).map(|k| {
            (plans.cost(k).unwrap() + k as u128 * fee, k)
        }).min().unwrap(); // prefer fewer groups at a tie
        // All covers, longest first: 2+1, 1+2, 1+1+1.
        let choices = [(&[2, 3][..], 4 + 1), (&[1, 3], 1 + 4), (&[1, 2, 3], 3)];
        let (ends, base) = choices.into_iter().filter(|(e, _)| e.len() <= cap)
            .min_by_key(|(e, cost)| cost + e.len() as u128 * fee).unwrap();
        assert_eq!(bill, base + ends.len() as u128 * fee);
        assert!(plans.ranges(k).unwrap().map(|r| r.end).eq(ends.iter().copied()));
    }
    assert_eq!(minimize(3, &mut scratch, |i| super::spans(i, None)).unwrap_err(),
               ordered::Error::Unknown { start: 2, end: 3 });
}

fn search() {
    let scope = Scope { view: 1, rule: 1, len: 3 };
    let first: [Probe<u8>; 3] = [Probe::NoMatch, Probe::Unknown, Probe::NoMatch];
    let Step::Paused(first_only, Pause::Unknown) = Cursor::<1>::new(scope, Order::First)
        .inspect(scope, 3, |i| first[i]) else { panic!("first must wait at B") };
    assert_eq!(first_only.position(), 1);
    let Step::Paused(cursor, Pause::Unknown) = Cursor::<1>::new(scope, Order::Any)
        .inspect(scope, 3, |i| first[i]) else { panic!("one slot is still unresolved") };
    let mut gaps = cursor.deferred();
    let approved = (scope, Order::Any, cursor.position(), [gaps.next().unwrap()]);
    let restore = |image| {
        let (view, order, next, slots) = approved;
        (image == approved).then(|| Cursor::<1>::restore(view, order, next, &slots).unwrap())
    };
    assert!(Cursor::<1>::restore(scope, Order::Any, 3, &[0]).is_some());
    assert!(restore((scope, Order::Any, 3, [0])).is_none()); // wrong gap
    let len = ['A', 'B', 'C'].into_iter().zip(['A', 'B', 'D']).take_while(|(a, b)| a == b).count();
    let changed = Scope { view: 2, ..scope };
    for (current, fresh, expected_probes) in [
        (changed, [Probe::NoMatch, Probe::NoMatch, Probe::Match(9)], &[1, 2][..]),
        (Scope { rule: 2, ..changed }, [Probe::Match(7), Probe::NoMatch, Probe::NoMatch], &[0][..]),
    ] {
        let Step::Stale(mut scan) = restore(approved).unwrap()
            .recheck::<u8>(current, 1, |_| panic!("no stale probe")) else { panic!() };
        // The fixture certifies that old definitive rejections still hold
        // under this same rule. Matching IDs alone cannot certify a new rule.
        if current.rule == scope.rule {
            scan.transfer(UnchangedPrefix { from: scope, to: current, order: Order::Any, len }).unwrap();
        } else {
            scan = Cursor::new(current, Order::Any);
        }
        let mut calls = expected_probes.iter().copied();
        let Step::Found(hit) = scan.recheck(current, fresh.len(), |i| {
            assert_eq!(Some(i), calls.next());
            fresh[i]
        }) else { panic!("identity-only reuse would miss the newly eligible A") };
        let direct = fresh.into_iter().enumerate().find_map(|(i, answer)| match answer {
            Probe::Match(value) => Some((i, value)),
            _ => None,
        });
        assert_eq!(Some((hit.slot, hit.evidence)), direct);
        assert_eq!((hit.scope, calls.next()), (current, None));
    }
}

fn settle() {
    let mut winners = [0; 2];
    for (i, widths) in [[9, 7], [7, 9]].into_iter().enumerate() {
        let mut owed = [0, 0];
        let mut live = Reservations::new(i as u64, 10.try_into().unwrap(), 2, [[0; 2]; 2]).unwrap();
        let tickets = widths.map(|w| {
            live.issue(&mut owed, Partition::from_ends(&[w, 10]).unwrap(), None, 1).unwrap()
        });
        assert_eq!(tickets.map(|t| t.recipient()), [0, 0]);
        assert_eq!(owed, [-4, 4]); // same balances, same recipients
        let receipt = tickets[0].parts();
        let saved = {
            let mut rows = live.open();
            core::array::from_fn(|_| rows.next().unwrap())
        };
        let approved = (live.header(), saved, owed);
        let reopen = |image: (morph::credit::ReservationHeader,
                              [Option<morph::credit::OpenReservation<'_>>; 2], [i64; 2])| {
            let (header, open, balances) = image;
            (image == approved).then(|| {
                (Reservations::restore(header, open, [[0; 2]; 2]).unwrap(), balances)
            })
        };
        let mut altered = saved;
        altered[0].as_mut().unwrap().widths = saved[1].unwrap().widths;
        assert!(Reservations::restore(live.header(), altered, [[0; 2]; 2]).is_ok());
        assert!(reopen((live.header(), altered, owed)).is_none());
        let (mut book, mut balance) = reopen(approved).unwrap();
        let first = book.ticket(receipt).unwrap();
        let current = Partition::from_ends(&[7, 10]).unwrap();
        assert_eq!(book.issue(&mut balance, current, None, 1), Err(ReservationError::Full));
        book.correct(&mut balance, first, 0).unwrap(); // cancel the first turn
        // Independent live continuation for comparison, not a second posting.
        live.correct(&mut owed, tickets[0], 0).unwrap();
        assert_eq!(balance, owed);
        // Only the second turn remains: A received ten and earned widths[1].
        let debt = 10 - widths[1] as i64;
        assert_eq!(balance, [-debt, debt]);
        winners[i] = book.issue(&mut balance, current, None, 1).unwrap().recipient();
        assert_eq!(winners[i], usize::from(7 - debt < 3 + debt));
        let post_pick = balance;
        assert_eq!(book.ticket(receipt), Err(ReservationError::Ticket));
        assert_eq!(book.correct(&mut balance, first, 0), Err(ReservationError::Ticket));
        assert_eq!(balance, post_pick);
    }
    assert_eq!(winners, [1, 0]);
    suspension();
}

fn suspension() {
    let mut account = Reservations::new(2, 10.try_into().unwrap(), 2, [[0; 2]; 2]).unwrap();
    let mut balances = [0, 0];
    let ticket = account.issue(&mut balances, Partition::from_ends(&[7, 10]).unwrap(), None, 1).unwrap();
    assert_eq!(ticket.recipient(), 0);
    account.correct(&mut balances, ticket, 2).unwrap();
    let settled = [2 * (7 - 10), 2 * 3]; // actual earnings minus A's charge
    assert_eq!(balances, settled);

    let offers = Partition::from_ends(&[10, 10]).unwrap();
    let scores = [settled[0] + 10, settled[1]];
    let suspended = &[true, false][..];
    for (mut book, mask) in [(account.clone(), None), (account, Some(suspended))] {
        let mut next = balances;
        let winner = usize::from(mask.is_none() && scores[1] > scores[0]);
        let bill = book.issue(&mut next, offers, mask, 1).unwrap();
        assert_eq!(bill.recipient(), winner);
        assert_eq!(next, core::array::from_fn(|i| scores[i] - 10 * i64::from(i == winner)));
        if mask.is_none() {
            // Suspend B while its bill is open. A takes this whole offer;
            // it does not change the balance, nor does it cancel B's bill.
            let before = next;
            assert_eq!(book.issue(&mut next, offers, Some(suspended), 1).unwrap().recipient(), 0);
            assert_eq!(next, before);
            book.correct(&mut next, bill, 2).unwrap();
            assert_eq!(next, [before[0] + 10, before[1] - 10]);
        }
    }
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
    let slow = [[0, 4], [4, 0], [4, 4]];
    let plan = prepare_read::<2, 3>(&slow, 4).unwrap();
    let (state, map) = plan.checkpoint();
    // The caller binds the model ID to the ordered replies, actions and losses,
    // including the deadline and mass. Restore checks shape, not that binding.
    let issuing_model = 1;
    let restore = |current_model| {
        (current_model == issuing_model).then(|| ReadPlan::<3>::restore(state, map, 2).unwrap())
    };
    let restored = restore(issuing_model).unwrap();
    assert_eq!(ReadPlan::<3>::restore(state, &[2], 2), Err(ReadError::InvalidCheckpoint));
    let tie = restored.at_fee(1).unwrap();
    assert_eq!(price_read(&slow, 4, 1), Some(tie.quote()));
    assert_eq!((tie.quote().stop, tie.quote().informed), (4 + 4, 0 + 0 + 4));
    assert!(!tie.quote().buy);
    assert_eq!(tie.act(|| panic!("stop must not read")), Some(0));
    let cheaper = restored.at_fee(0).unwrap();
    assert!(cheaper.quote().buy);
    assert_eq!(cheaper.act(|| Some(1)), Some(1));
    assert_eq!(cheaper.act(|| Some(2)), Some(0)); // modeled timeout
    assert_eq!(cheaper.act(|| None), None); // unverified reply, not timeout

    // The new model swapped the timely reply meanings. The quote did not change.
    let reordered = [slow[1], slow[0], slow[2]];
    let current_model = 2;
    assert!(restore(current_model).is_none());
    let rebuilt = prepare_read::<2, 3>(&reordered, 4).unwrap();
    let priced = rebuilt.at_fee(0).unwrap();
    assert_eq!(priced.quote(), cheaper.quote());
    let reply = 0; // independently verified in current_model
    let [a, b] = reordered[reply];
    let direct = usize::from(b < a);
    assert_ne!(map[reply], direct); // the shape-valid old map would choose wrongly
    assert_eq!(priced.act(|| Some(reply)), Some(direct));

    // Same losses before reading. The faster channel always answers.
    let fast = [[0, 8], [8, 0]];
    let menu = ReadMenu::<2, 3>::prepare([&slow, &fast], 4).unwrap();
    // At fee one: slow costs 4 + 4, fast costs 0 + 4, stopping costs 8.
    let ReadChoice::Buy { channel, read, .. } = menu.select([Some(1); 2], 1).unwrap()
        else { panic!() };
    assert_eq!((channel, read.act(|| Some(1))), (1, Some(1)));
    assert_eq!(menu.select([Some(1), None], 1), Ok(ReadChoice::Stop(0)));

    // These models price the read identically and agree on every original
    // winner, but their second-best choices differ on reply zero.
    let left = [[0, 1, 2], [6, 0, 0], [0, 6, 6]];
    let right = [[0, 2, 1], [6, 0, 0], [0, 6, 6]];
    let issued = prepare_read::<3, 3>(&left, 3).unwrap();
    let rival = prepare_read::<3, 3>(&right, 3).unwrap();
    assert_eq!(issued.checkpoint(), rival.checkpoint());
    assert!(issued.at_fee(1).unwrap().quote().buy);
    let (_, original) = issued.checkpoint();
    // verified_reply is supplied only after binding the receipt to its
    // issuing model. Equal checkpoint payloads do not establish that binding.
    let choose = |losses: &[[u64; 3]], verified_reply: Option<usize>, legal: [bool; 3]| {
        let reply = verified_reply?;
        let winner = original[reply];
        if legal[winner] { return Some(winner); }
        (0..legal.len()).filter(|&i| legal[i]).min_by_key(|&i| losses[reply][i])
    };
    for (losses, fallback) in [(&left, 1), (&right, 2)] {
        let reply = Some(0);
        let row = losses[0];
        let direct = if row[1] <= row[2] { 1 } else { 2 };
        assert_eq!(direct, fallback);
        assert_eq!(choose(losses, reply, [true, false, true]), Some(0));
        assert_eq!(choose(losses, reply, [false, true, true]), Some(direct));
        assert_eq!(choose(losses, reply, [false; 3]), None);
        assert_eq!(choose(losses, None, [false, true, true]), None);
    }
}
```

Save as `src/main.rs`. Here `std` belongs to the executable, not to its library client or Morph. `start` writes the fixture's one host commitment; the other processes only reopen it. The receipt and current readings stand in for verified host facts, not an authenticated format. Nothing launches or settles work.

```rust
use budget_caller::{check, menu, ranges};
use morph::menu::Table;
use std::{env, fs, io::Write};

const FRESH: [[bool; 2]; 2] = [[true; 2]; 2];
const STALE: [[bool; 2]; 2] = [[false; 2]; 2];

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
    let table = menu(ranges, None, FRESH, 1).unwrap();
    let plan = table.select(2, 0, |_| true).unwrap().plan;
    let pick = plan.selected;
    let i = pick.iter().position(|&id| id != Some(0)).unwrap();
    let (a, b) = ranges[i];
    let mut receipt = fs::File::create_new("commitment").unwrap();
    writeln!(receipt, "proof-v1 seats-v1 {a} {b} {} {}", pick[i].unwrap(), plan.offer.spend).unwrap();
    println!("start {pick:?}: {a}..{b}");
}

fn quote(label: &str, table: &Table<2, 4>, ceiling: usize, held: Option<usize>) {
    match held {
        None => println!("{label} unverified exposure; no new launch"),
        Some(spend) => {
            let pick = table.select(ceiling, spend, |_| true).map(|pick| pick.plan.selected);
            println!("{label} {pick:?}");
        }
    }
}

fn resume(current_input: &str) {
    let receipt = fs::read_to_string("commitment").unwrap();
    let mut fields = receipt.split_whitespace();
    // The generated input names model different target orders of the same length.
    if fields.next() != Some(current_input) {
        println!("different proof input; no new launch");
        return;
    }
    let issued_basis = fields.next().unwrap();
    let mut saved = fields.map(|n| n.parse::<usize>().unwrap());
    let live = (saved.next().unwrap(), saved.next().unwrap());
    let option = saved.next().unwrap();
    let issued_spend = saved.next().unwrap();
    let ranges = ranges();
    let i = ranges.iter().position(|&range| range == live).unwrap();
    println!("reopened {a}..{b} option {option}", a = live.0, b = live.1);

    let fresh = menu(ranges, Some(i), FRESH, 1).unwrap();
    // The host attests the current basis and supplies any verified conversion.
    for (label, current_basis, mapped) in [
        ("compatible", "seats-v1", None),
        ("unmapped", "seats-v2", None),
        ("mapped", "seats-v2", Some(3)),
    ] {
        let held = if current_basis == issued_basis { Some(issued_spend) } else { mapped };
        quote(label, &fresh, 3, held);
    }

    let stale = menu(ranges, Some(i), STALE, 1).unwrap();
    quote("drain", &stale, 1, Some(issued_spend));
    quote("stale", &stale, 3, Some(issued_spend));

    // Separate case: the host verifies one live seat for the same receipt.
    let one_seat = Some(1);
    quote("before withdrawal", &fresh, 3, one_seat);
    quote("ceiling only", &fresh, 2, one_seat);
    println!("fallback in old rows: {}", fresh.plans().iter().any(|row| row.selected[1] == Some(2)));
    let mut eligible = FRESH;
    eligible[1][0] = false;
    let revised = menu(ranges, Some(i), eligible, 1).unwrap();
    quote("after withdrawal", &revised, 2, one_seat);
    quote("below live spend", &stale, 0, one_seat);
    // Separate quote on an idle account at a new tariff, not a release.
    quote("repriced", &menu(ranges, None, FRESH, 4).unwrap(), 2, Some(0));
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

The tree has only the client and the unpacked `morph`, with no Morph features. The start records range `0..2`, option 1 and two issued seats. At ceiling three, compatible accounting leaves room for one fresh start. An unmapped basis withholds the quote; a verified mapping to three leaves no headroom. Stale offers wait, and a ceiling below the live spend reports `Overcommitted` even if no offers remain.

When the host verifies one live seat, lowering the ceiling from three to two still leaves room for the preferred offer on `2..3`. Withdraw only that offer: the old rows have already pruned option 2 at the same spend and demand, so filtering them cannot recover it. Rebuild from the ordered offers before joining. Option 2 now wins over waiting. Repricing likewise starts from the original offers: at tariff four the separate idle quote takes option 2 on `0..2`.

With `reordered`, the same endpoints name a different proof input. Withhold without modifying the receipt. A dependency revision change alone establishes neither compatible accounting nor release; the host verifies the receipt, current units, eligibility and settlement.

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

Save as `src/main.rs`. A delayed opening answer identifies the **opening**, not the current row. A switch receipt instead reports an effect: verify stream, command and position before advancing. Redelivery does not advance the row. A later position exposes a gap; even contiguous receipts may omit a tail. Withhold preflight until the host verifies completeness through the decision point. If the host already knows the current row, look it up directly.

```rust
use morph::machine::{Error, Machine, Migration, Observation, Prediction, Probe};

fn main() {
    let old_rows = [("pending", [None]), ("pending", [None])];
    let new_rows = [("pending", [None, Some(1)]), ("pending", [Some(0), Some(0)])];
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
    let preflight = Probe::Command(0);
    let switch = Probe::Command(1);
    for (delivered, tip, expected) in [
        (&[1, 1][..], Some(1), Some(true)),
        (&[1, 2], Some(2), Some(false)),
        (&[2, 3], Some(3), None),
        (&[1, 2], Some(3), None),
        (&[1, 2], None, None),
        (&[1, 2, 3], Some(3), Some(true)),
    ] {
        // The host supplies the authoritative effect tip, not max(delivered).
        let Some(tip) = tip else {
            assert_eq!(expected, None);
            println!("preflight withheld: unknown effect tip");
            continue;
        };
        let mut possible = old.carry(saved, &new, 2).unwrap();
        assert!(matches!(possible.predict(preflight), Ok(Prediction::Disagreement(_))));
        assert_eq!(possible.predict(switch), Ok(Prediction::Common(Observation::Read(&"pending"))));
        let mut applied = 0;
        for &position in delivered {
            // The host already verified each receipt's stream and command.
            if position <= applied { continue; }
            if position != applied + 1 || position > tip { break; }
            possible.observe(switch, Observation::Read(&"pending")).unwrap();
            applied += 1;
        }
        if applied != tip {
            assert_eq!(expected, None);
            println!("preflight withheld: verified {applied} of {tip} effects");
            continue;
        }
        assert_eq!(possible.unique_class(), None);
        let request = 5;
        for (id, opening) in [(4, 1), (5, 0)] {
            if id != request {
                assert!(matches!(possible.predict(preflight), Ok(Prediction::Disagreement(_))));
                continue;
            }
            possible.retain_openings(|i| i == opening).unwrap();
            let current = (0..tip).fold(opening, |row, _| new_rows[row].1[1].unwrap());
            assert_eq!(possible.unique_class(), Some(new.classes()[current]));
            let direct = new_rows[current].1[0]
                .map_or(Observation::Refused, |row| Observation::Read(&new_rows[row].0));
            assert_eq!(possible.predict(preflight), Ok(Prediction::Common(direct)));
            // A table lookup is a forecast, not executing preflight.
            let after = new.step(new.classes()[current], 0).unwrap();
            assert_eq!(after, new_rows[current].1[0].map(|row| new.classes()[row]));
            assert_eq!(Some(after.is_some()), expected);
            if let Some(next) = after {
                assert_eq!(new.migrate(next, &old, 0), Ok(Migration::Ready(saved)));
            }
            let decision = if after.is_some() { "allowed" } else { "refused" };
            println!("{tip} switch effect(s): opening {opening}, row {current}; preflight {decision}");
        }
    }
}
```

In `machine-caller`, run:

```sh
cargo generate-lockfile --offline
cargo tree --locked --offline --prefix none --format '{p} features=[{f}]'
cargo run --locked --offline --quiet
```

The tree must report only `std` on Morph. Migration bounds the search for a separating word by class pairs; `carry` instead budgets one pair per compatible opening.

## Verify from a checkout

`cargo package --locked --offline -p morph` creates `target/package/morph-0.1.0.crate`.
`cargo test --locked --offline -p morph-checkout --test checkout_consumer -- --ignored --nocapture` extracts and runs these clients from a fresh package.
