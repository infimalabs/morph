# Should a controller budget its own optional work?

**No public abstraction.** The caller gave a finite allowance for optional control work, and a controller spent it at one, two or three levels. At no cap did a recursive controller beat both a flat schedule and a fixed-cadence schedule, for either caller. In Flux, with a sixth of the full work, the flat schedule missed the unmetered chooser by 1.33% on its worst run, and depth two missed by 79.82%. In the tour, depth two only tied flat. The ledger is kept as an example: it never let spend pass the cap, and every run replayed identically under refusal. No `src/` file or default changed.

```sh
cargo run --locked --offline --release --example flux -- --allowance
```

## The rule fixed before the run

There is no public abstraction in either of two cases:

- at every cap and for both callers, a flat or fixed-cadence schedule has a worst gap no larger than the better recursive arm;
- the two callers need different failure semantics.

The worst gap is how far a run's service lands above the unmetered schedule. It is computed for each case and the maximum is taken. A tie counts as a match.

## The ledger

The caller owns the allowance. Each unit of work is reserved before the work runs and charged as it runs. Work is reserved at its upper bound, or it stops at the last charged unit. A running estimate is never treated as a cap. A refused reservation spends nothing. When a reservation closes, its unused units return to whoever granted it; charged units never return. A reservation can forward part of its authority to a child: the child's charges become the parent's, and forwarding is not a second expense. The program asserts on every close that spent plus held units stay within the cap.

There are three separate quantities: permission to spend (a reservation), expense incurred (charged units) and action applied (an install). A host can decline a change after its evaluation was paid for. The charged units then stay spent, and the old action and its evidence stay. Both callers use these same failure semantics.

Service never draws on the allowance. Every job is served, every required check runs and every red verdict is delivered. The output reports service, control work spent and overruns in separate columns, with no exchange rate between them.

## The two callers

**Flux** is the daily chooser of six lookback rules on the recorded week. It runs at 4 warm-ups and 4 move prices, 16 runs in all. One unit runs one rule's imagined pool for one day. A rule's bills are known only through the days its pool has run, so it costs `day` units to bring a fresh rule up to date. The unmetered chooser runs every pool every day: 36 pool-days per run. Service is the bill after day one.

The metered arms receive only the minute-by-minute history of fixed-station costs, shared input for all lookbacks. Once a pool-day is paid, the arm advances that rule's saved pool by 1,440 actual steps, computing each request from the past. No metered arm receives a table of completed lookback bills. The full-cap flat result is checked against the original unmetered evaluator. Across metered runs there were **5,405,760 optional pool steps**, none at cap zero, beside **4,032,037 mandatory service steps**. Those counts exclude input preparation, the reference and the duplicate replay checks.

**The tour** reorders three required checks over the [check-order trial's](../../tour.md) four frozen traces, with one ready worker. A lookup costs 1 unit and a rebuild 8, the ratio of that trial's scenario prices 0.25 and 2. The unmetered schedule looks up and rebuilds before every revision: 54 units per trace. Service is feedback, counted in checks completed until the first red.

The tour runs the sample, pool and rates recipes and checks each output against its original and deliberately stale expectation. Each frozen revision selects from those observed outcomes. Every arm delivers all three in its installed order, even after a red; ranks affect time to first feedback, not which verdicts arrive. There were **1,800 verdict deliveries** across the metered runs. A hint is read only after charging; depth three tries each source and then prefers the one with the higher observed hit rate. It does not score the unpurchased hint.

Each caller is run under five arms at the same cap:

- **Depth one**: the ordinary rule alone, with no optional work.
- **Flat**: everything the unmetered schedule does, until the allowance refuses.
- **Fixed cadence**: everything, on every k-th decision, using the smallest k whose total fits the cap.
- **Depth two**: evaluate the rule in force and one more alternative. In the tour, look up the last red check and rebuild only when the revision balance (`examples/revision/balance.rs`) says the change is worth considering at price 2.
- **Depth three**: spend 1 unit choosing how to pick that alternative, then forward the reservation for the evaluation to depth two. In Flux the choice is between rotating through the rules and trying a neighbor of the rule in force. In the tour it is between the last red check and the file the revision names.

## Results

Worst gap against the unmetered schedule. Flux, 16 runs:

| Cap per run | Depth one | Flat | Fixed cadence | Depth two | Depth three |
|---:|---:|---:|---:|---:|---:|
| 0 | +41.36% | +41.36% | +41.36% | +41.36% | +41.36% |
| 6 | +41.36% | +1.33% | +1.33% | +79.82% | +79.82% |
| 12 | +41.36% | +0.42% | +1.33% | +53.31% | +53.31% |
| 18 | +41.36% | +0.28% | +1.33% | +39.24% | +39.24% |
| 36 | +41.36% | +0.00% | +0.00% | +37.63% | +37.63% |

At the full cap, depth two spent 416 of the 576 pool-days available and still missed by 37.63%. Each day it compares only two rules, and a week holds six decisions. Depth three spent 510 and missed by the same amount.

Tour, four traces:

| Cap per run | Depth one | Flat | Fixed cadence | Depth two | Depth three |
|---:|---:|---:|---:|---:|---:|
| 0 | +125.00% | +125.00% | +125.00% | +125.00% | +125.00% |
| 9 | +125.00% | +125.00% | +125.00% | +125.00% | +125.00% |
| 18 | +125.00% | +9.09% | +50.00% | +9.09% | +27.27% |
| 27 | +125.00% | +9.09% | +27.27% | +9.09% | +27.27% |
| 54 | +125.00% | +0.00% | +0.00% | +9.09% | +27.27% |

At caps 18 and 27, depth two tied flat's worst gap while spending 48 and 56 units against flat's 72 and 108. The rule scores the gap, not the spend, so the tie does not keep the abstraction. At cap 9, depth three could never reserve its upper bound of 10 units and spent nothing.

No run of any arm spent past its cap.

## Checked cases

The command asserts these cases and prints them:

- A denied reservation and a denied child spend nothing.
- At a cap of zero, no arm of either caller queries or spends, and each keeps the last safe action: the starting station or the menu order.
- A declined change stays spent. In Flux the first change was declined with 1 pool-day of that day's evaluation already charged. In the tour the first install was declined after 8 charged units; the run spent 22 units against 14 without the decline, and installed the order at the next priced revision because the evidence was kept.
- Every arm at every cap delivered all 17 red verdicts of the four traces, and every run replayed identically.

## Numbers

The caller sets five caps per caller: 0, 1/6, 1/3, 1/2 and all of the unmetered work. There are five built-in numbers:

- the lookup cost, 1;
- the rebuild cost, 8;
- the depth-three choice fee, 1;
- the evidence price, 2;
- the depth limit, 3.

The command prints the work each one did. A Flux unit is one pool-day by definition; it is not a setting.

## Evidence and limits

All figures come from the command. Flux uses [one recorded week](replay.md#the-data), which gives six daily decisions per run. The tour traces are constructed, and the lookup and rebuild costs are a ratio taken from that trial's scenario prices, not measured. Units count work; they are not CPU time.

These results count against recursion **as these two callers use it**. Neither caller makes many cheap decisions against an expensive full sweep, so that case is untested. Even there, a recursive arm would have to beat flat front-loading, which needs no new interface.
