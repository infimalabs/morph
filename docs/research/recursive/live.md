# Does the rule hold when it sizes real threads?

On real threads doing real work the unattended rule paid **exactly** what the replay bills it, and landed 0.17% above the best fixed band known afterwards with no number set by the caller. That exactness holds on a simulated clock. On a real clock the same code ran correctly, but its bills moved with whatever else the machine was doing, enough to reverse a verdict. The rule lost where its readings were late and where the host was slower than it was told.

```sh
cargo run --locked --offline --release --example flux -- --live
```

## What is real and what is declared

**Real.** Each thread builds a 64 KiB table, then hashes 4 KiB per job. Every arm must match the single-thread job count and combined hash. Real and imagined pools use the same decision rule.

**Declared.** [`live.rs`](../../../examples/flux/live.rs) sets request-to-ready lag, starts per tick (oldest first), one job per ready worker per tick, newest-first stops and the grant of 256. The trial does not measure contention between starts. The bill charges held workers (ready or warming) and unfinished jobs at tick end, a unit each; stops are free.

## The clock is an input

The governor waits for a tick to end, reads how many jobs are not yet done, decides, and hands out orders. Who says the tick has ended is a parameter.

On the **work clock** a tick ends when every order handed out in it is done. The reading still comes from what the threads completed, but nothing depends on how long they took. This is the run the tour pins. Every arm is checked against a thread-free replay. On hosts with parallel starts, the replay checks the total bill. On the crowded host, it tracks when each start can begin and checks holding, growing and waiting separately, including the ticks after arrivals stop.

On the **wall clock** a tick ends after 2,500 microseconds whether its work is done or not, one recorded minute played 24,000 times faster. Pass `--live wall`; it takes about five minutes and prints each arm's work-clock bill beside what the wall clock billed. Those figures belong to one machine on one day.

## Does timing every hash help choose a cap?

**Report only.** `cargo run --locked --offline --release --example flux -- --hash-cap` asks for the least of 1, 2 or 4 workers to deliver all 192 results within 6 ms of submission. A 48-job single-worker pilot finishes before the choice. Each arm then runs all candidate caps in shuffled order; only the requested cap and its pilot are charged to that decision. The other bursts are scoring comparisons, not free observations. These are synthetic loads on fresh native threads, not a production arrival trace.

The [instrument](../../../examples/flux/hash_cap/pool.rs) uses the Flux table builder and hash. Unlike the tick experiment, there is no pacing. Submission through last receipt includes queue and startup holds, table building, scheduling, lock waits and result delivery. The report separates time from last receipt through joins. A worker times only the repeated hashes for a sampled job *after* acquiring its permit. Their durations can overlap and include descheduling; their sum is not process CPU or request latency. Process CPU is measured independently where supported. Every arm pays the same client-side receipt timestamp and ID tracking; even the no-worker-timer arm is not an unobserved process.

In the [frozen comparison](../../../examples/flux/hash_cap.rs), three calibration blocks precede five held-out blocks. The fixed baseline uses the most frequent calibration decision. The other predictors use elapsed time at a fixed completion count, optionally adding hash time from one job in eight or all jobs. When the closest calibration rows disagree on the least feasible cap, the predictor abstains. Choosing “none fits” is different from abstaining; a burst not admitted counts as unserved, not a successful deadline hit.

| One run, 30 held-out bursts | Exact least cap or correctly no fit | Abstentions | Feasible bursts refused | Jobs late on attempted bursts | Jobs unserved |
|---|---:|---:|---:|---:|---:|
| Fixed (no workload reading) | 10 | 0 | 20 | 0 | 5,760 |
| Elapsed and completions | 10 | 20 | 15 | 0 | 4,800 |
| Also time every eighth job | 10 | 20 | 15 | 0 | 4,800 |
| Also time every job | 10 | 20 | 15 | 0 | 4,800 |

On that run the extra timers changed no choice. With full timing, median pilot hash time was **1,614 μs** on the hash-heavy load and **1,617 μs** with a shared permit. One worker cannot contend with itself. At cap four all five ordinary bursts delivered 192 jobs by deadline; the shared-permit bursts delivered **161–173**. More precise serial timing is not a measurement of parallel scalability. The full-timer pilot's elapsed difference against the matched no-timer pilot ranged from **−369 to +336 μs**. This did not resolve a positive or negative instrumentation overhead. Raw rows from the command include all returns through drain, deadline counts, hash sums, CPU, worker charges, and the unscored retirement witness. One host, five test blocks, no wall-time regression assertion or default change.

## What it paid

Two recorded days are played and the second is billed: 43,775 jobs, 23,771 of them on the second day. Every arm holds the starting band of 15 spare through day one. The pools sized once take their size from day one and never move on day two. Bills on the work clock:

| Case | Rule | Best band, known afterwards | Start held | Rule against best band | Rule against start held |
|---|---:|---:|---:|---:|---:|
| Starts take 3 ticks | 39,045 | 38,980 (20 spare) | 40,489 | +0.17% | −3.57% |
| Starts are instant | 36,143 | 35,548 (15 spare) | 35,548 | +1.67% | +1.67% |
| Still: 16 jobs every tick | 26,219 | 25,920 (10 spare) | 33,120 | +1.15% | −20.84% |
| Too fast: 0 and 32 jobs on alternate ticks | 34,576 | 34,576 | 34,576 | 0.00% | 0.00% |
| Late: every reading 16 ticks old | 49,851 | 44,964 (24 spare) | 55,962 | +10.87% | −10.92% |
| Crowded: host begins one start a tick | 45,084 | 42,322 (20 spare) | 48,067 | +6.53% | −6.21% |

With 3-tick starts, a pool of 25 workers sized once for day one's busiest hour paid 42,544, and the rule paid 8.22% less. Sizing once for the busiest minute, 59 workers, paid 85,026; for the mean, 14 workers, 3,018,542.

The rule made 315 starts on the billed day. Holding the starting band made 539, the tightest band 1,611 and the widest 124. Fewest starts did not mean the least bill: the widest band paid 40,636, mostly for idle workers.

## Where it stops helping

**Still.** A flat line leaves nothing to follow. The rule beat holding only because 15 spare keeps 23 workers for 16 jobs; a band of 10, known afterwards, beat the rule.

**Too fast.** When the input alternates faster than a start completes, every band but the tightest settles on the same 16 workers and the rule ties them.

**Late.** With every reading 16 ticks old the rule cost 10.87% more than the widest band. It still beat holding its start with equally old readings.

**Crowded.** The rule was told starts take 3 ticks. On a host that begins only one a tick, a burst of starts queues, and the rule cost 5.97% more than the pool of 25 that never moved. It is not told how long its starts really take.

**Instant.** With nothing to wait for, holding the starting band was the best of the six and the rule paid 1.67% more. A later trial found a cheaper fixed band on this host by sizing it differently, 32,944; against that the rule is 9.71% above.

[Giving the rule its measured starts, the arrivals due and the age of its readings](live/facts.md) closed the crowded gap, halved the late one, and found a still case that is worse than any here.

## What the wall clock showed

One wall-clock run on a busy 12-core laptop agreed with the work clock to the unit on 14 of the 40 arms. The largest departure was in the pool holding its starting band with instant starts. A stall there turned the rule's 1.67% loss to holding into an apparent 11.58% win.

Those numbers will differ on the next run. A verdict that depends on them cannot be checked by anyone else, which is why the tick is simulated wherever a figure is quoted or tested.

## The parts it reached for

The live host and replay both call the decision and fixed-band controls in [`throttle.rs`](../../../examples/flux/throttle.rs). Only the live host sets the grant, delayed delivery, startup model and split bill; [`replay::run`](../../../examples/flux/replay.rs) checks it without importing the host.

## What this does not show

- One laptop. Not a production service, and not a deadline guarantee on any scheduler.
- The original live run uses one-tick jobs. The [session comparison](#when-a-session-keeps-its-worker) extends the declared holding time, not the measured CPU work.
- The best band known afterwards is the best of five fixed settings, not the best schedule possible. The [oracle](#what-if-the-scheduler-knew-tomorrows-arrivals) prints the least any schedule pays on the session host: exact for one-tick jobs, bracketed for longer ones.
- The hosts are declared models. Nothing here measures how one worker's start slows another's.
- Two recorded days of one week. The still and too-fast inputs are constructed.
- On [parallel starts](#can-limiting-new-starts-prevent-a-recruitment-spiral), the golden, plastic and doubling limits' bills are within 1% of the cheapest reported alternative. On two recorded days that ordering is **not convincing** for a different workload.

## What if the scheduler knew tomorrow's arrivals?

With instant starts, serving immediately and holding only the workers who serve attains the minimum without foresight. With delayed starts, two futures can share the same past: starting early helps before a burst but costs worker-ticks if nothing arrives. A past-only rule can match a particular schedule by luck; it cannot promise the oracle's minimum on both futures.

`cargo run --offline --release --example flux -- --sessions` compares the rule with the oracle, which knows every arrival in advance, on the [session host](#when-a-session-keeps-its-worker): the same two days, three-tick starts, grant, bill and drain. For one-tick jobs, [the search](../../../examples/flux/oracle/sessions.rs) is exact. Its states are queued jobs (up to 64), ticks since the last dismissal (up to 3) and ready workers (up to 256): at most $65\times4\times257=66{,}820$ a tick. The host replays the schedule it finds for the same bill. A job that keeps its worker longer adds that worker's release tick to the state, too many states at this scale. There the command prints a proved lower bound, from pricing occupied workers against ready ones, and the bill of a schedule replayed by the host.

```text run=3 from="one tick: oracle" rows=0,19,38
one tick: oracle 32420, exact; the rule pays +20.43% more, the measured governor +20.42% more
fixed four: oracle at least 175539; a schedule pays 180077; the rule pays +35.11% to +38.61% more, the measured governor +34.46% to +37.94% more
uneven four: oracle at least 170568; a schedule pays 175681; the rule pays +38.48% to +42.63% more, the measured governor +36.86% to +40.96% more
```

Knowing the arrivals is worth more than choosing the band. On one-tick jobs the rule's gap to the best fixed band, [below](#when-a-session-keeps-its-worker), is a small fraction of what it pays above the oracle.

## When a session keeps its worker

`cargo run --offline --release --example flux -- --sessions` plays the same two days through the real workers on the simulated clock. Compare the original one-tick job with a fixed four ticks and a mix averaging exactly four. In each day's complete blocks of eight job IDs, a seeded hash selects one to last 25 ticks; the other seven last one. Jobs in the incomplete final block last four. This is a declared occupancy pattern, not a measured distribution of agent runtimes.

A small deterministic [work-clock test](../../../examples/flux/executor_time.rs)
compares fixed four-tick and mixed one/25-tick sessions with the thread-free
replay. Both sides independently issue requests from their own visible
queues. The test checks applied workers and the four charge components at
every tick through drain: ready, warming, queued, and unfinished in service.
A zero-worker request while jobs are running cannot release their occupied
workers. These are checks of the declared host and billing clock, not
measurements of how long threads take to run.

A session keeps its worker until the final tick, when the worker hashes the job. A request to shrink cannot interrupt it; the newest **unoccupied** workers leave first. All arms finish the same jobs and checksum. The two long-job inputs each occupy workers for $4\times43{,}775=175{,}100$ ticks. Workers cost one per tick; the bill for unfinished jobs includes both waiting to start and already in service. The command prints those separately. It charges through the drain. Every arm asks within the same 256-worker cap. Replaying the sizes each arm asked, without threads, gives the same bill. On one-tick jobs, a closed-loop replay without threads also asks the same size at every tick and bills the same three parts.

```text run=3 from="one tick: rule" rows=0,19,38
one tick: rule 39045, best fixed band 38980, best sized once 42544; gap to band +0.17%
fixed four: rule 243308, best fixed band 235031, best sized once 218628; gap to band +3.52%
uneven four: rule 243281, best fixed band 231484, best sized once 217698; gap to band +5.10%
```

Keep the fixed band and once-sized pool that cost least, with the landed and measured rules:

```text run=3 from="fixed four: 175100" rows=0-2,7,9,11-13
fixed four: 175100 occupied worker-ticks across both days
arm | bill | ready warming | queued in-service (unfinished at tick end) | starts stops
  unattended rule | 243308 | 95274 2839 | 73800 71395 | 947 974
  band of 24 spare | 235031 | 95436 2550 | 65650 71395 | 850 873
  99 workers, its busiest hour | 218628 | 142707 150 | 4376 71395 | 50 0
  measured governor | 242131 | 95273 2826 | 72636 71396 | 942 972
  measured governor without the reset | 242131 | 95273 2826 | 72636 71396 | 942 972
fixed four: worker-ticks held beyond the size asked while sessions ran: none; every arm got the size it asked
```

```text run=3 from="uneven four: 175100" rows=0-2,7,9,11-13
uneven four: 175100 occupied worker-ticks across both days
arm | bill | ready warming | queued in-service (unfinished at tick end) | starts stops
  unattended rule | 243281 | 95897 2535 | 73037 71812 | 847 880
  band of 24 spare | 231484 | 95983 2148 | 61541 71812 | 716 745
  99 workers, its busiest hour | 217698 | 144801 135 | 950 71812 | 45 0
  measured governor | 240439 | 95914 2388 | 70320 71817 | 796 828
  measured governor without the reset | 240439 | 95914 2388 | 70320 71817 | 796 828
uneven four: worker-ticks held beyond the size asked while sessions ran: none; every arm got the size it asked
```

For both longer inputs, the pool sized once for day one's busiest hour beat even the best band. It uses the day-one arrival rate **and** the host's declared mean length; it is not a pool chosen by searching the scored day. The rule and bands see unfinished job count and previous arrivals, not the split between queued jobs and occupied workers or their remaining times. On the uneven input the rule's unfinished job-ticks split almost evenly between queued and already in service. Adding workers can help the first group, not speed up the second. The rule's one-tick shadows miss that distinction; the experiment does not establish that giving it another reading would close the gap.

### Does the recommended governor change the ranking?

The last two rows of each table run the [recommended governor](governor-account.md#which-governor-to-use) and then the same rule without its reset. The recommended governor has five bands sized from the root mean square of the last 240 ticks' arrivals, measures its own starts, ages its shadows and resets them. Both runs get the earlier rule's readings, host and bill. The rules, inputs and bill were fixed before these runs; the 240-tick span was not tuned on them. Each run is compared with the pool sized once for day one's busiest hour, the simpler arm, and with itself without the reset:

```text run=3 from="one tick: measured governor 39041 against the pool" rows=0-2,19-21,38-40
one tick: measured governor 39041 against the pool sized for day one's busiest hour 42544 (-8.23%), queued job-ticks 6569 against 6544; cheaper, but more jobs queued: a trade, not dominance
one tick: measured governor 39041 against the same without the reset 39041 (+0.00%), queued job-ticks 6569 against 6569; keep the same without the reset
one tick: the reset changed 0 of the measured governor's 2880 requests
fixed four: measured governor 242131 against the pool sized for day one's busiest hour 218628 (+10.75%), queued job-ticks 72636 against 4376; keep the pool sized for day one's busiest hour
fixed four: measured governor 242131 against the same without the reset 242131 (+0.00%), queued job-ticks 72636 against 72636; keep the same without the reset
fixed four: the reset changed 0 of the measured governor's 2887 requests
uneven four: measured governor 240439 against the pool sized for day one's busiest hour 217698 (+10.45%), queued job-ticks 70320 against 950; keep the pool sized for day one's busiest hour
uneven four: measured governor 240439 against the same without the reset 240439 (+0.00%), queued job-ticks 70320 against 70320; keep the same without the reset
uneven four: the reset changed 0 of the measured governor's 2912 requests
```

On one-tick jobs the lower bill buys more queueing, so it does not dominate. For long jobs keep the once-sized pool: the measured governor waits longer and costs more. It takes no reset because nothing outside the rule moved the pool, and its one-tick shadows still bill an occupied job as though another worker could finish it on the next tick.

## Can limiting new starts prevent a recruitment spiral?

**On a host that queues starts, limiting growth saved warming seats, not waiting jobs.** Run `cargo run --offline --release --example flux -- --start-limits` for the exact work-clock comparison, or pass `--start-limits wall` for the physical table-build comparison. Both run real threads on the same 43,775 jobs (checksum `4eaca6ec530fc90d`); the clocks answer different questions.

Every arm starts in the same band on day one, then requests 25 workers on its final tick (day one's busiest hour). This makes the constant pool a genuine no-move arm throughout the billed day; it also changes the opening from the original `--live`. All arms have a grant of 256. They pay the existing live prices through drain: ready and warming worker-ticks and unfinished job-ticks cost one each; there is no fee per start or stop. Each fixed ratio bounds **growth only**: round the product with current headcount down, but allow at least one new worker. Releases remain unrestricted. The comparison includes 1.25, plastic, 1.5, golden, doubling and no limit.

The third level does not search those ratios. It reads the lower pool's running mean request-to-ready time for completed starts. Round to whole ticks and subtract the declared three ticks. With no excess, leave recruitment unrestricted. With a positive excess of $e$ ticks, allow at most $\max(1,\lceil n/e\rceil)$ starts this tick for $n$ held workers: spread another pool's worth of recruitment over the observed delay. Canceled starts are not completed observations. This is a candidate rule, not a derived optimum; there are no caller-set policy numbers. Every row prints workers started/stopped, changes up/down in the band and in the permitted growth rate, and ticks on which that limit actually constrained a request. An upper setting change is not a worker start.

| Work-clock bill (identical on three passes) | No cap | 1.25 | Plastic | 1.5 | Golden | Double | Measured | Hold 25 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Parallel three-tick starts | 39,040 | 39,375 | 39,222 | 39,165 | 39,130 | **39,019** | 39,040 | 42,544 |
| One start begun per tick | 45,079 | **44,672** | 44,851 | 44,994 | 45,015 | 45,039 | 44,745 | **42,544** |

The best tested fixed growth limits sit on opposite sides of the plastic–golden interval. On the parallel host 1.25, plastic, 1.5 and golden **added** 335, 182, 125 and 90 units over unlimited. Doubling saved 21. The measured rule saw no stretch and held its setting. On the queued host it tightened once, constrained 25 requests and saved 334 warming worker-ticks. Starts fell from 366 to 331, but both arms incurred exactly 11,503 unfinished job-ticks. It missed the best fixed limit by 73 and still paid 2,201 more than holding 25 workers. Reducing recruitment need not relieve a service bottleneck.

In the [depth replay](repeated-bands.md#what-another-level-bought), a parent reacted to an unfilled **setting request**: four levels beat three in 18 of 64 cases; five beat four in 11. Here the parent observes **host start time**, not an unfilled request. Those counts do not predict the live rank.

**What the wall clock measures.** A logical minute now starts every 500 µs. Both hosts start thread builds in parallel and require a minimum of three ticks before service. A worker publishes completion after constructing its own 64 KiB or 4 MiB table. The first service scan that sees both completion and the elapsed minimum records the start; the next decision can use it. This is *observed readiness in ticks*, not a stopwatch inside the build. A late scan affects that observation. Hashes always use the identical 4 KiB slices of the first 64 KiB; the added bytes cost start work, not job service. The work-clock queue above is a reproducible control, not a fit to the 4 MiB host.

The six serial passes rotate arms and alternate the hosts; the report includes bill components, ticks at least one interval late and worst lateness. At 64 KiB, 1.25 always cost more than unlimited; unlimited won the first pass and doubling the other two. At 4 MiB, the best fixed choices were doubling, unlimited and golden. No winner lay strictly between plastic and golden.

The measured cap's differences from unlimited on 4 MiB builds were −4,020, +8,124 and −5,025. It constrained no request on either apparent win and eight on the loss (207 ticks started at least one interval late). Holding 25 cost 42,544–42,574. The measured cap cannot explain the apparent wins by limiting requests when it never did. The work-clock result isolates less warming, not less waiting.
