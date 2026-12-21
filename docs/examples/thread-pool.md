# Replay a thread pool

Start with the generated admission and control decisions. Use a recording for the [live surge](#follow-a-surge-and-recovery), [reserve comparison](#compare-reserve-rules), or [regrouping after raw counts expire](#regroup-an-expired-window).

## Control a pool, then try to break it

```sh
cargo run --offline --release --example branch_capacity -- 30
cargo run --offline --release --example branch_capacity -- 13
cargo run --offline --release --example governor
cargo run --offline --release --example common_dial -- 2
cargo run --offline --release --example common_dial -- 8
```

1. Three branches request `[8,24,4]` while retaining `[6,6,2]`. At capacity 30 they receive `[7,20,3]`; at 13 the 14 committed slots cannot fit. Under a fixed cap two branches can exchange all four slots forever. [Admission](../research/handbook/capacity.md)
2. At 64 active slots the widths are `[32,16,16]`; at 128 they are `[111,14,3]`. Waiting to observe each move cuts overshoot from 9.7% to 1.2%. Proportional control settles faster (13 versus 33 ticks). Reverse the response and every policy reaches the wrong output of 24 against a target of 64. [Plant and scores](../research/recursive/governor.md)
3. A common scale can send `[16,4]` to `[64,16]` yet send `[2,8]` to `[8,32]` with the same measured error. Change the sensing delay from `2` to `8` and watch the critical gain fall. [Stability and uncontrollable ratios](../research/recursive/common-dial.md)

With 64-bit atomics, `cargo run --locked --offline --example nested_slots -- --late` shows [which overlapping slots workers win or retry](../research/handbook/capacity.md#can-both-workers-start-before-they-agree-on-the-middle). Use `--help` for other settings.

## Follow a surge and recovery

From the checkout root, prepare and link `trace` with the [recording guide](../README.md#replay-recordings). The demo needs no solver or settings file:

```sh
cargo run --locked --release --example flux -- --grow-shrink
```

Use `cargo run --locked --release --example flux -- --help` to list the other replay commands.

Each mark is an hour. The demo quadruples recorded arrivals on day four, then returns to the original stream. The measured rule held **22.0, 85.4, then 26.3 workers** before, during and after the surge. Both pools finished the same jobs; measuring arrivals reduced waiting and starts at the cost of more ready workers. The measured rule paid **3.24% above** the cheapest fixed allowance per day chosen in hindsight, and the built-in rule paid **16.58% above**. Neither pool had that hindsight. [Governor comparisons and their limits](../research/recursive/governor-account.md).

The demo uses a [240-minute measuring span](../research/recursive/menu.md#bills-when-the-stream-changes) chosen in a separate comparison and [three changes tested together](../research/recursive/live/kept.md#should-the-three-become-the-default). Neither is learned during the surge. The default rule is unchanged. The threads do real work, but the surge and startup delay are imposed. The bill measures neither production latency nor the cost of collecting telemetry.

For a short latency measurement on this executor, separate from the recorded
surge, run `cargo run --locked --offline --release --example flux -- --executor-time`.
It compares parallel starts with an aged reading and serial launches. It first
checks applied counts, the ready/warming/queued split, and completed work against
the deterministic reference. It then reports sampled stage times on the wall
clock, deadline completions, and paired runs with only the deadline meter versus
the detailed trace. Chooser CPU is measured separately on the same delivered
inputs without worker threads. The pause and job schedule are synthetic, and
the times are samples, not an upper bound. Keep the current executor if a
repeatable bottleneck does not remain after accounting for tracing overhead at
unchanged useful service.

## Compare reserve rules

If the question is **which rule would have cost less on this recording?**, use `--reserves PATH` in place of `--grow-shrink`. Supply one arrival count per consecutive minute. In the matched comparisons, both rules choose from the same menu before the arrivals they are scored on. A reserve limits the idle workers the pool may keep; it is not a target worker count.

The replay reports modeled rent, waiting charges, and the cost of starting or stopping workers, through drain. Use `--reserves time PATH` to also measure the CPU cost of choosing the reserve. See [the input format, controls and price comparison](../research/recursive/reserves.md).

## Regroup an expired window

If the question is **what reserve would a different pair of scheduling classes suggest?**, seal the recording before discarding its raw counts. Supply four synchronized class counts per minute; `--regroup seal` records the evidence by 240-minute window. Later, `--regroup query` needs only the archive and the window and pair you choose. See [the seal and query walkthrough](../research/recursive/menu.md#keep-a-window-for-a-later-class-grouping).

Add the two class counts each minute before computing their root mean square. Two classes that peak together can produce a different reserve from the same counts peaking apart. Each rung multiplies that measure before rounding to whole workers, with exact halves rounded up. If the archive cannot determine the rounded reserve, the answer is unavailable, not zero. This is a reserve suggestion for a past window, not a service bill or a live sizing decision.
