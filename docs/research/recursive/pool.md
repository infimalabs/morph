# Size a pool from discarded allowance and waiting workers

```sh
cargo run --locked --offline --release --example pool
# Substitute generated workload files; each line is one call.
cargo run --locked --offline --release --example pool -- examples/support/snapshot/calibration.txt examples/support/snapshot/transfer.txt
```

The [throttle](throttle.md) controls admission; this [Rust example](../../../examples/pool.rs) changes how many workers can ask. On the burst control, AddOne, Proportional and Paced finish as many calls as the best fixed pool but occupy more worker-ticks.

## What a worker and an allowance mean

All trials start with an empty bank and a hard limit of 24. In the six-arm comparison the policy starts with four ready workers; the hindsight comparator tries every starting size from one through 24 and holds it fixed. In tick order:

1. Complete the calls finishing now. Each releases its reservation and charges its **actual** cost. Finish any warm-ups.
2. Move toward the controller's target. A new worker warms for three ticks. Only ready or warming workers can be removed. A busy worker keeps its slot until its call finishes, even if the target is now smaller.
3. Add this tick's allowance, discarding what does not fit in the bank. A ready worker with a released FIFO call may start only if there is enough **unreserved** allowance for the largest permitted call. Hold that amount until completion. Another worker may start in the same tick; none can use another's reservation.

The simulator knows each call's release tick, duration and eventual cost. The six controllers see none of these, nor queue length, available balance, actual spending, or the changing incoming rate. They know their own commands, constants and the clock. They receive just two sums per eight-tick window: **waste** (discarded allowance) and **waiting** (ready worker-ticks denied funds with work queued). A ready worker with nothing queued is *not* waiting by this definition. Extra delay of three windows means that the first window, ticks 0–7, is acted on at tick 32 rather than tick 8. No arm sees a partial or future window.

**Six arms, one actuator.** Fixed keeps its starting size. AddHalve halves the target (round down) on any waiting, otherwise adds one on any waste. AddOne subtracts just one instead of halving. GatedHalve holds the initial target until it sees its first overflow, then follows AddHalve. All three ignore size of waste and give waiting priority in a mixed window.

The other two arms also use **no workload-specific cost conversion**. Let $h$ be the previous target, $w$ the latest window's waste, $p$ the largest observed window waste so far (including this one), and $v$ the number of waiting worker-ticks. Proportional changes the target by $\operatorname{round}(h w/p-v/8)$, taking the first term as zero when $p=0$. Round halves away from zero and clamp to 1–24. The growth term is unchanged if allowance units are rescaled; it is not an estimate of call cost. A large old spill can suppress a later growth signal. Paced issues the same target but spreads each change across eight ticks with [`cut::transport`](../../proofs/cut.md) at power two and [`Weights::ends`](../../proofs/weights.md) to place whole steps. Reserve the last notch for the eighth tick so even a one-worker change cannot finish early. Warm-up and outstanding calls can delay the physical change beyond the commanded one.

## What is guaranteed

**Account for the bank, including reservations.** Let $B$ be stored allowance *including* the held amount $Q$; $K$ the burst cap; $C$ the largest cost. Starting with $0\le Q\le B\le K$, admission needs $B-Q\ge C$ and raises only $Q$ by $C$. A completion of cost $c\le C$ decreases $Q$ by $C$ and $B$ by $c$. Refilling admits at most $K-B$. Induction gives $0\le Q\le B\le K$ in every phase and

$$\text{allowance arrived}=\text{spent on completed calls}+B+\text{discarded}. $$

Thus spending in any interval is at most its arriving allowance plus its opening bank, **not** necessarily at most a single tick's rate. The example checks the complete balance and number of outstanding reservations every tick. If a cost exceeds its declared maximum, this argument fails. The historical replay measures the maximum line length *before* the trial; an unknown stream needs an independent cap.

**Best fixed versus any pool.** At most $\min(24,\lfloor K/C\rfloor)$ reservations fit at once for $C>0$. With that many initially ready workers, the plant starts each offered FIFO call as soon as bank, release time and physical slots allow. This maximizes completions and minimizes discarded allowance separately.

Induct on the index of the next call. If the greedy pool started the preceding calls no later than another policy, each also finishes no later (its duration and nonnegative cost are fixed). Up to the first proposed overtake, greedy cumulative completed spending $S$ is therefore at least the other's. For cumulative arriving allowance $A$, the overflow recursion gives cumulative discarded allowance $W_t=\max(0,\max_{u\le t}(A_u-S_u-K))$, with $S_u$ measured just before each refill. Thus greedy has discarded no more. At an overtake both histories have issued the same FIFO prefix of $j$ calls. Free allowance is $A-W-jC+\sum_{\rm finished}(C-c_i)$, no smaller for greedy because it completed a superset of that prefix. Greedy also has no more busy workers, and any policy starting another call must have fewer busy than both the worker cap and the reservation ceiling. With the candidate released, greedy too can start it. This contradicts the overtake, including multiple starts in one tick. No claim for reordered calls, different opening credit, or unreserved admissions.

The executable still **replays all 24 fixed sizes** on each load and selects most completions, then least waste, then smallest size. The proof makes the first two extrema compatible; it does *not* minimize worker time. More workers than reservations cannot speed up this FIFO.

**Exact steady comparator.** Suppose $h$ fixed ready workers have unlimited queued work, duration is one tick, actual cost equals reservation $c>0$, exactly $kc$ units arrive each tick, burst cap is $kc$, and the bank starts empty. In every tick exactly $s=\min(h,k)$ calls start and $h-s$ workers wait. On the first tick the bank fills, with nothing discarded. At every later tick the previous $s$ calls return and consume $sc$, so only $sc$ refill fits; the bank is full again. For $T\ge1$ the exact totals are

$$\text{waste}=(T-1)c(k-s),\quad \text{waits}=T(h-s),\quad \text{completed}=(T-1)s.$$

At $h=k$ both penalties vanish. `fixed_pool_counts_each_side_of_the_steady_balance_point` checks all three counts, in-flight calls, actual spend and final bank for $h=2,3,5$, $k=3$, $c=7$, $T=40$. This theorem is **not** a convergence guarantee for delayed feedback, unknown variable costs or two-tick calls.

**The steady plant actually measured.** Eight calls arrive each tick, each takes two ticks, reserves 16 and costs 8. Refill is 32 and cap is 128. For fixed ready size $h$, write $x_t$ for starts and $B_t$ for the bank just after refill. Before tick zero all history entries are zero. Demand is never short, so

$$B_t=\min(128,B_{t-1}-8x_{t-2}+32),\qquad
x_t=\min\{h-x_{t-1},\lfloor B_t/16\rfloor-x_{t-1}\}.$$

Unclipped refill minus $B_t$ is waste; $h-x_{t-1}-x_t$ workers wait. For $h=4$ the recurrence starts two calls each tick; the bank reaches 128 on tick 5 (zero-based), then spills 16 per tick. For $T\ge 10$: $2T-4$ completed, two waiting worker-ticks total, $16(T-6)$ discarded. For **any $8\le h\le24$**, the first eight start counts are `2,2,3,3,3,4,3,4`; tick 8 brings the bank to 128 with four starts, followed by four starts every tick. Substitution reproduces the full-bank, four-start state indefinitely. Thus $4T-16$ finish, eight are busy at horizon, waste is zero and waits are $20+(h-8)T$. Fewer than eight workers cannot sustain four starts per tick indefinitely because each occupies a worker for two ticks. The balance size is eight, not the four used by the fixed comparison arm.

**Can the controllers rest there?** Yes, for every arm, given target and live size eight in that steady state, a finished pacing window, and no old nonzero windows pending. Each future window sees zero waste and zero waits, so every update is zero; the plant repeats. This proves existence, **not convergence from four**. Even an empty-bank start at eight produces 20 waiting worker-ticks in the first window. GatedHalve ignores these because there is no spill; it then stays at eight forever on this load. Late nonzero observations or a change of service time invalidate the rest argument.

## Which rule wins where?

All arms face the same FIFO calls, releases and refill clock, not the same admissions. They stop at the same tick without draining. `excess` is waste above the minimum, `missed` is completions below the best fixed run. `alive` sums physical worker-ticks (warming, ready and busy); `early min` covers ticks 0–31. `changes` counts ticks with a net physical headcount change. `rev` counts direction changes in the last half; zero alone does not prove convergence.

Synthetic calls last two ticks, reserve 16 and normally cost 8. Eight arrive per tick, except in the burst run (80 every 32 ticks). The bank holds 128 and receives 32 per tick unless the rate halves at tick 128. In the doubling run the **release cohort** changes to cost 16 at tick 32: all arms get the same first 256 cheap calls, regardless of when they start them. Each completes costly calls before the horizon. No run pretends to measure CPU latency or actual concurrency.

In each 256-tick run, replay all 24 fixed sizes and report the best completions and minimum waste. `excess` is waste above that minimum and `missed` is completions below it; `done`, `busy`, `spent` and `bank` give the absolute counts. File units are bytes.

```text run=1 from="Waste =" rows=0-5,7,9,11-14,17,19,21-24,27,29,31-34,37,39-44,47,49
Waste = allowance rejected by a full bank. Waiting = ready worker-ticks with queued work but insufficient free allowance. Live includes warming and in-flight workers. Changes count ticks of actual headcount change; reversals count direction changes within the last half. Spent = completed call cost.

steady: 256 ticks, 2048 offered calls, reserve 16, burst 128, extra delay 0 windows
Fixed hindsight 1..=24: size 8, finished 1008, minimum waste 0; bank holds 8 simultaneous reservations.
policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank
Fixed           4000    4000       2    1024  4..4         4       0   0    508     500     4   4064    128
AddOne          1208    1208      17    1792  3..8         3      31  15    857     151     7   6856    128
Proportional     112     112      68    2104  4..16        4       4   0    994      14     8   7952    128

cost doubles: 256 ticks, 2048 offered calls, reserve 16, burst 128, extra delay 0 windows
Fixed hindsight 1..=24: size 8, finished 636, minimum waste 0; bank holds 8 simultaneous reservations.
policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank
AddOne           704     704      45    1256  3..8         3      14   0    592      44     4   7424     64
Proportional     112     112     100    1400  4..16        4       5   0    629       7     4   8016     64

rate halves: 256 ticks, 2048 offered calls, reserve 16, burst 128, extra delay 0 windows
Fixed hindsight 1..=24: size 8, finished 759, minimum waste 0; bank holds 8 simultaneous reservations.
policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank
AddOne           824     824      76    1424  3..8         3      20   1    656     103     4   5248     72
Proportional     112     112     100    1632  4..16        4       6   0    745      14     4   5960     72

bursts: 256 ticks, 640 offered calls, reserve 16, burst 128, extra delay 0 windows
Fixed hindsight 1..=24: size 6, finished 640, minimum waste 2944; bank holds 8 simultaneous reservations.
policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank
AddOne          2944       0     133    2048  3..10        3      31   8    640       0     0   5120    128
Proportional    2944       0    1080    3456  4..24        4      31   8    640       0     0   5120    128
Paced           2944       0     952    3255  4..24        4     110   7    640       0     0   5120    128

late sensor: 256 ticks, 2048 offered calls, reserve 16, burst 128, extra delay 3 windows
Fixed hindsight 1..=24: size 8, finished 1008, minimum waste 0; bank holds 8 simultaneous reservations.
policy         waste  excess    waits   alive   live  early min  changes rev   done  missed  busy  spent   bank
AddOne          1592    1592     134    1800  3..11        4      27   2    809     199     5   6472    128
Proportional    3232    3232    1028    2422  1..24        4      20   2    604     404     8   4832    128
```

The steady Fixed row is the recurrence above at $h=4$, $T=256$: $2T-4$ done and $16(T-6)$ discarded.

On the steady run AddOne reverses most often in the last half (15 times); Fixed and Proportional never reverse. With the late sensor every adaptive rule reverses equally often. These are measured reversals, not stability guarantees.

**Where tuning buys nothing.** In bursts AddOne, Proportional and Paced all match the best fixed pool's completions and its unavoidable waste. But they occupy more worker-ticks than the smallest equally good fixed pool's $6\times256=1536$, Proportional and Paced more than twice as many. Two governors reach 24 workers although the bank can reserve at most eight. Delay makes an observation about an old size look like evidence about the current one.

**Variable costs.** The generated field-record run gives the bank 512 bytes a tick and reserves the longest line for each call. Waiting on the initial refill is a credit constraint, not evidence of too many workers. The reservation maximum $\lfloor K/C\rfloor$ is a concurrency ceiling, not an optimal fixed pool size.

## Would one more worker help?

**A spill of two and zero waits can mean either add or hold.** In the
short replay at the end of `pool`, AddOne first requests a second worker
at tick 24. Both histories have one busy worker and one queued job.
With two free allowance units the new worker can start the job at 25
and finish by 26. With nothing free it must wait for the refill at 26,
when the original worker can already do the work.

The host permits one sample after tick 23, delivered by the tick-24
decision, of any subset of four flags: released work still queued,
room for one reservation, a ready worker, a warming worker. Each flag
costs one read. **Queue and funds together** are the cheapest sufficient
choice across the short traces with a three-tick leading call or no
leading call. Neither flag alone suffices. This is a comparison of
information, not permission to read in the six-arm trial.

The scorer alone tries both targets for ticks 24–26, then returns to
one worker at 27. One live worker-tick costs one, each job unfinished
after tick 26 costs eight, and starts and releases are free. By the end
of tick 27 all calls have settled under both choices. If the leading
call can instead finish at 24, **even all four flags leave the decision
open**: the original worker can start the queued job in time. No future
completion is a sensor reading.

Replay the [sensor and event ledger](../../../examples/pool/sensor.rs)
with `cargo test --locked --offline --example pool bottleneck`.
