# Replay a thread pool

Start with the surge to see a pool react to changing demand. With a recording of your own, [compare reserve rules](#compare-reserve-rules) or [ask about a new class grouping after the raw counts expire](#regroup-an-expired-window).

## Follow a surge and recovery

From the checkout root, this demo needs only Rust; no solver or settings file:

```sh
cargo run --locked --release --example flux -- --grow-shrink
```

Use `cargo run --locked --release --example flux -- --help` to list the other replay commands.

Each mark in the chart is one hour. The demo quadruples the recorded arrivals on day four and returns to the original stream on day five. Follow the two worker counts against the arrivals above them. How quickly does each pool grow, and how long does it keep extra workers after the surge?

Both pools finished the same jobs. On this replay the rule measuring recent arrivals paid more for ready workers but needed fewer starts and cut waiting enough to lower the total bill. The cheapest alternative picks the best fixed allowance for each day **in hindsight**. Neither live pool had that information.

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
