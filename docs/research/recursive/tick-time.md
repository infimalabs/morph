# How long does a decision take? What if its reading is late?

The whole chooser made one decision without allocating, but fast computation did not make a stale reading fresh. One minute of delivery delay raised the modeled weekly bill in the 16 cases combined from 3,806,943 to 3,914,907. Both beat holding the original setting **at the same delay**. Holding a setting does not mean holding the worker count.

```sh
cargo run --locked --offline --release --example flux -- --tick-time
```

## What one tick does

The host emits the backlog **including** this minute's arrivals and the previous completed minute's arrival count. The [chooser](../../../examples/flux/tick_time.rs) consumes at most one delivered frame, advances its five fixed-station and six lookback pools by one tick, picks the next spare allowance and sizes the actual pool from the delivered backlog and the last count it commanded. The host, not the chooser, starts or stops workers and serves the actual queue. No future arrival, wall-clock timer or hindsight comparator enters a decision. These are ordered, lossless readings with fixed latency, not a burst of catch-up reports. Without a first reading the command stays put.

The [same ranking cursor](../../../examples/flux/look_when.rs) can also catch up several missed ticks. That operation is **not** time-bounded independently of the gap. This trial calls its one-reading update instead. The longest window is 1,440 minutes: a ring of 1,441 cumulative rows, each with five 128-bit costs, gives a window score from two rows. The six candidate policies each rank five stations. At a day boundary six cumulative policy bills determine the new winning lookback. Each of the eleven simulated pools starts at most one cohort per minute; with readiness at most ten minutes, at most ten cohorts need inspecting, retiring or shifting per pool. The work is bounded by these fixed menus and lags, **not** by elapsed history or number of workers. It is not literally the same instruction count on every branch. Counters must still fit their integer types.

## Measured time, not a deadline

In one release run on an Apple M4 Pro (Darwin 25.6.0, rustc 1.97.1), the 16 per-case medians ranged from **125 to 166 ns**, and the longest observation was **15,334 ns**. Each case times one complete call at a time in all 8,640 decision minutes on days 2–7, including the daily change of lookback. The interval starts before consuming the delivered reading and ends once the worker count is available. It includes clock measurement overhead, not input parsing, transport, actuator execution, scoring, printing or sorting the timing samples. The [sizing-only measurement](restraint.md) is a different question.

The chooser occupied **115,968 to 117,728 bytes** including its object and requested heap storage, depending on readiness. The allocator counted **zero allocation or reallocation calls** after initialization in the replay loops. The input, timing samples, acting plant and delivery line are outside the stated chooser size. The delivery line reserves `delay + 1` frames; longer delays are not free host storage. These are a fixed work bound for this setup and timings under a **patient replay clock**, not a worst-case execution-time proof or a deadline met on a live scheduler.

## Which cost does lateness change?

All arms use the same recorded 10,080 arrival counts, horizon two, five spare allowances, four readiness lags and four movement prices. A fixed delay shifts both fields of the frame; neither the chooser nor a fixed rival sees today's real queue early. All use 15 spare through the first observed day; actual service bills count from physical day two through each pool's own drain, without forced retirement. No caller-selected numbers. The experimenter chose the menus, input, delivery delays and cost model. Here the obligation is to complete accepted work, not to maintain a live service floor.

| Reading delay (minutes) | Chooser, sum of 16 bills | Hold 15, same delay | Largest chooser excess over the best fixed spare at that delay |
|---:|---:|---:|---:|
| 0 | 3,806,943 | 4,186,586 | 0.94% |
| 1 | 3,914,907 | 4,350,746 | 1.38% |
| 4 | 4,229,069 | 4,825,268 | 8.00% |
| 16 | 5,330,841 | 6,360,090 | 50.83% |
| 240 | 10,117,720 | 11,991,481 | 356.40% |
| 1,440 | 156,385,657 | 162,635,440 | 52.63% |

**No tested delay erased the aggregate saving against equally stale holding.** It is not a claim about every case or a license to delay. At four minutes, even the chooser's combined bill was higher than **on-time** holding. At readiness three and move price four, increasing delay from zero to eight took the chooser from 0.94% *below* the best fixed station to 2.59% *above* it. The command prints every case including delays 2, 8 and 60 and the first tested loss or tie in each. A hindsight fixed choice is a scoring reference, not a deployable timing prediction. Neither the aggregate crossover nor the worst gap is assumed monotone.
