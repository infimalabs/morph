# A derived reserve menu, scored once on an August week

The stock reserve menu (7, 10, 15, 20 and 24 spare) is the kernel's five cubic stations times a hand-set middle of 15, rounded. On NASA July traffic, the best fixed reserve sat above that menu's top in every case. The **derived menu** replaces the hand-set middle and every hand-set menu bound with a measurement. The menu, controls, costs, promotion rule and scored interval are specified independently of August arrivals. July 8–14 had already been inspected, so that comparison is retrospective only. The [reserve study](../reserves.md#can-the-menu-size-itself) quotes the scored result: the August bar holds, Google regresses, and the stock stations stay.

Prepare and link `trace`, `helios` and `nasa` as shown in the [recording guide](../../../README.md#replay-recordings).

```sh
cargo run --locked --offline --release --example flux -- --derived-menus
```

## The menu

- **Starting ladder.** The kernel's forward cubic factors at charges −2 to 2 (0.4534, 0.6823, 1, 1.3247, 1.6180) times the warm-up day's mean arrivals per minute. Each product is rounded to the nearest whole reserve, halves away from zero, and repeats are dropped. The warm-up day is the first 1,440 minutes; no later minute can change this ladder.
- **Selector.** The lookback selector of the stock arm, unchanged: six lookback windows (1,440, 240, 60, 15, 5 and 1 minutes), each with its own shadow pool; at each midnight the window whose shadow has cost least so far is followed (the shorter window on a tie); each minute that window's cheapest rung acts (the smaller reserve on a tie). Before any minute, the rung nearest 15 acts.
- **Re-centring.** Whenever the acting rung is the ladder's top, the next ladder is the same five factors times the old middle times the top factor (1.6180). Whenever it is the bottom and above zero, the middle is multiplied by the bottom factor (0.4534). A bottom rung at zero, the physical floor, stays put. An idle warm-up day gives the ladder {0}, which never moves.
- **Adjacent scales.** The ladders one re-centring above and below the acting one keep live shadows at the same time. A reserve joining the live set replays every completed minute from the start before it is ranked; that replay, including day one's for the starting ladder, is **discovery work**, counted apart from the shadow steps taken as minutes arrive.

The menu has no hand-set middle and no hand-set bound. What remains: the five kernel factors, rounding to whole reserves, the 1,440-minute warm-up day at reserve 15, the six lookback windows and their midnight renewal, the zero floor, and the two-minute clearing horizon every band uses.

## The arms

Every arm gets identical arrivals, the same 16 cases (warm-up 0, 1, 3 or 10 minutes; move price 0, 1, 4 or 16), reserve 15 on day one, and scoring through its own queue drain without a final retirement charge.

| Arm | Menu |
|---|---|
| derived | the derived menu above |
| one-scale | the starting ladder only, never re-centred and without adjacent shadows |
| uniform | five evenly spaced factors between the same two end factors, with the same re-centring, adjacent shadows and selector |
| fixed July reserve | the one reserve the [July study](july.md) selects from July 1–7 |
| five lookback | the original five stations, 7, 10, 15, 20 and 24, named explicitly |
| wide lookback, wide daily | every integer reserve from 0 through 96 |

The one-scale arm holds the starting menu still. The uniform arm uses the same end **factors**, but its own winning rungs set later centres. Realized endpoints and distinct integer-action counts need not match. Its comparison is between whole policies, not a measurement of interior placement at fixed reach. The [retrospective matched replay](../reserves.md#can-the-menu-size-itself) makes that separate comparison without changing the promotion test.

## Cost and service

Each arm's **bill** adds a worker-minute of rent for every worker held, a job-minute for every job still waiting after service, and the move price for every worker started or stopped. **Charged** adds 0.01 per shadow step, online and discovery alike: the candidate-minute price the recurring-shift study already assumes, not a CPU measurement. Totals sum the 16 cases, which share one stream.

## Promotion

The stock stations become the derived menu **if and only if** all of the following hold, and otherwise stay as they are, with the result recorded either way:

1. On the August week, the derived arm's charged total is strictly below each of the fixed July reserve, five lookback, one-scale and uniform arms.
2. On each of the recorded Google and Helios weeks, the derived arm's charged total is at most the five-lookback arm's.

The margin is zero: any strict improvement counts and a tie does not. Promotion changes no pinned July bill, break-even row or study table; the five-station arm stays in every replay under its own name.

## The August interval

The [August 1995 log](https://ita.ee.lbl.gov/traces/NASA_access_log_Aug95.gz) comes from the same [Internet Traffic Archive](https://ita.ee.lbl.gov/html/contrib/NASA-HTTP.html) page as July. The page states **“The traces may be freely redistributed”**, and that from 01/Aug/1995:14:52:01 until 03/Aug/1995:04:36:13 no accesses were recorded because the server was shut down for Hurricane Erin.

The scored interval is **Saturday August 5, 00:00, through Friday August 11, 23:59**, in the log's fixed UTC−04:00: 10,080 minutes, starting on the same weekday as both July weeks and wholly after the outage. Each request line's bracketed `DD/Aug/1995:HH:MM:SS -0400` timestamp, regardless of status, increments its local minute; seconds are discarded. A line without such a timestamp counts nowhere. Inside the interval a minute without a request line is zero recorded requests, not a missing observation, and the provenance reports the longest such run. Only the per-minute counts are kept.

## Provenance

Every one of the archive's 1,569,898 lines carries such a timestamp; 364,784 fall inside the interval. The longest run of zero-request minutes inside it is 11 minutes, August 7 17:13–17:23.

| File | SHA-256 |
|---|---|
| `NASA_access_log_Aug95.gz`, as downloaded | `14995aed0ba4558ab832613ebea9a3ef2d87cb4297fc67f5694e0032bbb6b788` |
| the same log, decompressed | `c656a5665fcf9c8442bc9e09762de1411f1b97e7bbee65803c6738cdde4cf302` |
| `05-11.tsv`: 10,080 counts, one per line | `913ba72b9b80c170d789a8019d3be2949016fc768dde32f77d74e8acf374ee39` |

## Priced midnight confirmation

The [training protocol](../reserves.md#can-the-menu-size-itself) fixes the selector, six comparators including the priced arm, the 0.01 charge per shadow step, the zero-margin promotion rule and the August interval independently of the scored arrivals. The training command remains training-only. Run `cargo run --locked --offline --release --example flux -- --priced-confirmation` to print that same training ledger followed by the confirmation ledger: all 16 startup-delay/move-price cases, retained rungs, purchases, vetoes and break-even prices.

`19-25.tsv` covers August 19 00:00 through August 26 00:00 exclusive, fixed UTC−04:00. Both archive digests matched the [August source](#provenance). The same timestamp rule counted 346,329 requests in 10,080 minutes; the longest run without a recorded request was nine minutes. The normalized file (one decimal count and a newline per minute) has SHA-256 `71d2cfdf4cddaa4c3f6b8479f29446fe74ad437c0d553827e03fe28d7581fe32`.

| Policy | Service bill | Menu moves | Online steps | Discovery steps | Charged total |
|---|---:|---:|---:|---:|---:|
| Priced midnight | 9,378,716 | 0 | 1,520,464 | 253,440 | 9,396,455.04 |
| Edge | 8,067,174 | 637 | 2,483,828 | 12,031,247 | 8,212,324.75 |
| Strict window | 8,862,931 | 36 | 2,488,032 | 1,602,720 | 8,903,838.52 |
| Five stations | 11,074,582 | 0 | 1,773,904 | 0 | 11,092,321.04 |
| Fixed July (76) | 10,237,868 | 0 | 0 | 0 | 10,237,868.00 |
| Wide lookback | 8,046,593 | 0 | 16,610,192 | 0 | 8,212,694.92 |

**No promotion.** Compared with edge, priced saved 12,741,171 shadow steps but added 1,311,542 service units. It would cost less only above `1311542/12741171` service units per step, not at the frozen 0.01. Of 33 unbought end pointers, 29 had no historical gain and four had gain within the fee. Training had already vetoed promotion on Helios and both July weeks. These are modeled totals for 16 scenarios sharing one arrival stream, not CPU or production savings.
