# Do three more facts close the rule's live gaps?

Two of three did, and only in the places they were aimed at. Told how long its own starts really take, the rule closed its whole gap on the slow host. Given shadow pools that get their readings as late as it does, it halved its gap when readings were sixteen ticks old. Counting the jobs due to arrive made it dearer in 8 of 11 cases. The trial also found a case worse than any the [live run](../live.md) printed, and neither fact worth keeping repairs it.

[One rule carrying every change kept here](kept.md) shows which of them add up and which one interferes.

Use the [prepared recordings](../../../README.md#replay-recordings) for the measured runs and opt-in tests.

```sh
cargo run --locked --offline --release --example flux -- --live-facts
```

## The three facts

The [live run](../live.md) put the unattended rule in charge of a pool of real threads and found three places where it lost to a fixed band chosen afterwards. Each traced to something the rule is not told.

**Measured starts.** The rule is told once how many ticks a new worker takes to become ready. Its shadow pools, the eleven imagined pools it uses to rank the bands, all assume that figure. Here the host counts the ticks from the moment each worker was asked for to the first tick it could serve, and the shadow pools use the mean so far, to the nearest tick.

**Arrivals due.** A band sizes the pool to clear the jobs waiting within two ticks. It does not count the jobs that will arrive during those ticks. Here every band clears the backlog plus one more tick of arrivals, taken to be the last tick's again.

**Aged shadows.** With late readings the rule sees the past, but its shadow pools were run as if their readings were fresh. Here the rule counts the ticks that pass before its first reading comes, and gives every shadow pool readings that old.

A caller sets no number for any of them. The host measures the first, the reading already carries the second, and the rule counts the third. Three choices do the work and were fixed before scoring: the mean of all starts so far, not the recent ones; the last tick's arrivals as the forecast; and the wait for the first reading as the age.

## What each paid

Each rule ran live beside ten fixed bands: the five the rule chooses among, sized each of the two ways. The bill is the live run's: over the second day, one for each worker held each tick and one for each job not yet done when a tick ends.

| Case | Best fixed band | Landed | Measured starts | Arrivals due | Aged shadows |
|---|---:|---:|---:|---:|---:|
| On time, starts take 3 ticks | 38,980 | 39,045 | 39,045 | 42,222 | 39,045 |
| Crowded, one start begins a tick | 42,322 | 45,084 | 42,322 | 53,480 | 45,084 |
| Reading 1 tick old | 39,610 | 39,696 | 39,696 | 44,359 | 39,991 |
| Reading 16 ticks old | 44,964 | 49,851 | 49,851 | 54,480 | 47,447 |
| Still, billed day opens with 16 | 23,040 | 26,195 | 26,195 | 23,040 | 26,195 |

Over all eleven cases, measuring starts wins twice with no loss; aging shadows wins twice and loses once. Combining those two wins four and loses one. Forcing arrivals due loses eight cases alone and seven with the other changes. The command reports every arm, including the instantaneous and still-opening controls.

## Measured starts: kept

On the crowded host the rule was told 3 ticks and its starts took a mean 6.76. Given the measure it paid 42,322 in place of 45,084: exactly the bill of the best band known afterwards, from 6.53% above it. Told 3 ticks on a host whose starts are instant, it paid 36,143 in place of 36,164, which is what a rule told the truth pays.

Where the host is as told, the measure equals the figure told and every size the rule asked for is the same, tick for tick. It was never dearer.

## Aged shadows: kept, with a cost

With readings 16 ticks old the gap to the best band fell from 10.87% to 5.52%, and at 4 ticks from 2.53% to 0.18%. At 1 tick it rose from 0.22% to 0.96%. Where readings are on time the rule counts an age of zero and nothing changes.

At 16 ticks the rule is still 5.52% above the widest band. Matching the shadows' delay tells the rule which band suits old readings; it does not make the readings newer.

### Does the one-tick loss repeat across the week?

Run `cargo run --offline --release --example flux -- --shadow-delay`. Replay each adjacent pair of the seven recorded days at every delay from zero through sixteen ticks. Start every arm empty, learn on the first day, charge the second day and drain. The three-tick host, grant, rule and ten fixed bands are unchanged. The only difference between the two decision rules is whether their imagined pools receive stale readings too. The command checks both bills and the best fixed bill against the first pair's live results at delays 1, 4 and 16.

| Reading age (ticks) | Pairs cheaper with aged shadows | Equal | Dearer |
| --- | ---: | ---: | ---: |
| 0 | 0 | 6 | 0 |
| 1 | 2 | 0 | 4 |
| 2 and 3 (each) | 5 | 0 | 1 |
| 4 through 16 (each) | 6 | 0 | 0 |

The one-tick loss repeats, but not on every day. In scored-day order, aging changed the bill by **+295, +97, +39, −253, −724, +29**. It lost on four days but saved 517 units in total: minimizing the number of losses and minimizing the week's bill would give different advice. At one tick, keep the default unless the host's own traces and costs justify changing it. At four ticks or more, aged shadows were cheaper in all 78 comparisons here. Four is the first unanimous delay on *this* grid, not a threshold fitted for deployment.

The worst gap to the cheapest of ten fixed bands was **33.95%** without aging (day 7, delay 16) and **24.28%** with aging (day 7, delay 15). Matching observation times changes the price the chooser assigns to a band; it cannot supply missing current demand. The six overlapping pairs from one week do not give independent estimates for a new host.

## Arrivals due: not as a forced change

On the recorded days with 3-tick starts the rule paid 42,222 in place of 39,045, **8.14% more**. It made 1,823 starts against 315 and spent 4,618 worker-ticks on workers not yet ready against 945. A floor that follows the last tick's arrivals moves every tick, and each move costs a start.

It was cheaper in three cases, and all three are cases where a start costs nothing or nothing needs to move: both instant hosts, and the still input opened at exactly the arrival rate. With instant starts it paid 32,944, the best of the ten bands.

**Still.** Sixteen jobs arrive every tick. The least any arm can pay is 23,040: one worker-tick a job. Counting arrivals removes the backlog that a band sized on backlog alone can carry for ever, and from an opening of 16 workers every arm then pays exactly 23,040. But a band holds any size inside its range. Opened at 64 workers, or at none and overshooting as it catches up, each band comes down to the top of its range and stays: 23 workers for the tightest and 40 for the widest, 33,161 to 57,624. The cost of standing still depends on where the pool stood when the input went still, under both ways of sizing.

All three together inherit this: dearer than the rule as landed in 7 of 11 cases.

## A stronger control changed one earlier figure

The bands sized with arrivals due are five more fixed alternatives nobody had tried. With instant starts the tightest of them paid 32,944. The live note's best band there was 35,548, and against the better one the rule as landed is **9.71%** above, not 1.67%. In the other cases both commands print (on time, too fast, 16 ticks late, crowded) the best of the ten is one of the original five and the live note's figures stand.

## A new worst case

Still input, with the billed day opened at exactly 16 workers. The four wider bands sized on backlog alone hold 16 and pay the least possible, 23,040. The rule as landed does not hold: it makes 17 stops and 2 starts, returns to 16 workers, and carries a backlog for the rest of the day, 3,143 job-ticks in all. It paid 26,195, **13.69% above**, close to the 26,217 of the tightest band. That is now the widest gap the rule as landed has in any case printed here or in the live run, and measured starts and aged shadows leave it as it is.

Each shadow pool has held its own band since the start. Its price answers what the band would have cost had it been held all along, not what it would cost from the real pool's current size and backlog. The [restart control](#does-it-help-to-restart-the-shadow-pools) isolates this difference on the still opening.

## What is checked

Every figure is taken on the work clock, where a tick ends when its work is done. No decision uses wall time; a start is measured in ticks. Each rule and fixed band, including the wider menu below, must complete the same jobs by count and combined hash, and must match a thread-free replay of its host in the requested size at every tick and the bill split three ways.

### Can a log without a new start tell whether hiring pays?

**No.** Give one ready worker four one-tick jobs at tick zero and no
more arrivals. One host still starts new workers in one tick; the other
now takes two. Until zero they were identical. Keep the original worker
through drain. Without another hire both hosts report the same sizes,
queues and completed starts. Rent is four and the queues after service
are 3, 2, 1, 0: total **10**.

Allow one extra hire at zero, to be released at tick two. The fast host
pays **9** (five rent, queues 3, 1, 0). The slow host pays **12**: the
worker is cut before serving. More accurate fitting of the passive log
cannot tell a saving of one from a loss of two.

If the host permits a test, **one extra worker-tick** buys the answer.
Read completions before the tick-one size decision. Keep the extra
worker for that tick only if ready. No cheaper test using these readings
can distinguish the hosts: without that first rental the observations
are identical. This cuts the slow bill to **11**, not 10. With no other
fees, the test beats staying at one worker in expectation only if the
fast probability exceeds half. That probability is not in the log.
Delay the report one tick and both hosts still look alike at the
decision. Without permission or a timely report, the benefit is unknown.

This is a generated control, not a claim about a live host. The
[thread-free replay](../../../../examples/flux/live_facts.rs) also
changes one fact at a time on the eleven cases above, including the
[Google counts](../../../README.md#replay-recordings).
Each rule gets the same arrivals and host conditions but its own queue,
launches, completions and drain. Repeating arrivals still loses eight times.

```sh
cargo test --locked --offline --example flux worker_facts -- --include-ignored
```

### Can a reward model fill in the missing hire?

**No, not from a log that never hires.** Reuse the two hosts above, now
drawn independently with equal probability and indistinguishable before
the decision. One decision per episode: keep the original worker or
hire at tick zero and cut at tick two. Score the whole episode as
$(12-\text{bill})/3$: keep gives $2/3$ on either host; hire gives 1
on the fast host and 0 on the slow one. The paired outcomes say to
keep: $2/3$ beats $1/2$.

For the comparison, let the logger hire with probability $p=1/4$,
independently of the host. It reports only the chosen action and its reward.
[Dudík, Langford and Li, §2.2, equation (1) and §3, Theorem 1](https://arxiv.org/abs/1103.4601)
add a residual from matching actions, weighted by the inverse of their
estimated logging probability. For the policy that always hires, start
each row at the fixed hire prediction $q$; add $(r-q)/\hat p$ on hire
rows only. Their bias calculation assumes the estimates are fixed
independently of the evaluation log. Here the mean is
$q+(p/\hat p)(1/2-q)$: the reward prediction or the propensity can
be wrong, but not both without risking a biased answer.

| Hire prediction $q$ | Logged hire probability estimate $\hat p$ | Corrected mean | Decision against the known keep reward |
| --- | --- | --- | --- |
| 1 | $1/4$ | $1/2$ | keep |
| $1/2$ | $1/2$ | $1/2$ | keep |
| 1 | $1/2$ | $3/4$ | hire, incorrectly |

Direct prediction with $q=1$ says hire. Inverse weighting alone gives
the correct mean at known $p=1/4$, as does the corrected estimate; this
example does not require the more elaborate estimator. These are exact
expectations, not guarantees for a finite log that may happen to contain
no hires.

Now set $p=0$. The log is precisely the same on a wholly fast host and
a wholly slow one, but hiring wins on one and loses on the other.
Using the true zero probability cannot supply an inverse weight; giving
it a positive estimate leaves just the unsupported prediction $q$.
Keep the coverage check and report **cannot tell** before pricing the
alternative. A sequence of starts changes later queues and what actions
remain available; this one-decision estimate does not price that sequence.

Replay the four possible rows with their exact probabilities:

```sh
python3 - <<'PY'
from fractions import Fraction as F
from itertools import product
for q, phat in ((1, F(1,4)), (F(1,2), F(1,2)), (1, F(1,2))):
    total = 0
    for fast, hire in product((0, 1), repeat=2):
        mass = F(1 if hire else 3, 8)
        total += mass * (q + (fast - q) / phat if hire else q)
    print(total)
PY
```

## What this does not show

- The hosts are declared models, as in the live run. [When start times drift](#when-start-times-drift) tests what happens when the host changes within the day.
- The arrivals forecast is still just the last tick repeated. The [wider menu](#can-the-rule-choose-how-to-size) changes which forecasts a band may use, not how the forecast is made.
- Three openings of the still input, and readings 1, 4 and 16 ticks old.
- The best of ten fixed bands is not the best schedule possible. The [oracle](../live.md#what-if-the-scheduler-knew-tomorrows-arrivals) measures that distance only on the three-tick session host.
- One laptop, two recorded days of one week, jobs that last one tick. Jobs that [keep their worker](../live.md#when-a-session-keeps-its-worker) are a separate comparison, and none of the three facts was tried there.

## Can the rule choose how to size?

The same `--live-facts` command also ranks ten candidates rather than five. Each spare is offered once with backlog alone and once with the last tick's arrivals added. The six existing lookback lengths and their daily ranking are unchanged. All candidates learn on day one; the live chooser starts at the landed backlog band and does not switch before it has received a full day of history. Ties go to the first candidate, so a tie between the two laws at the same spare does not introduce a forecast. Starts and shadow age are left as in the landed rule. No number is set by a caller.

The cost of looking is reported separately from the service bill. Each delivered historical tick advances five candidate pools and six lookback pools for the landed rule, ten and six for the chooser. One shadow pool-tick means advancing one imagined pool by one input tick. It is neither a real worker-tick nor a measured time cost. The report includes day-one learning, and does not count readings that never reached the rule by the end of its drain.

The wider menu cut the bill in one of the eleven cases, tied the landed rule in ten, and cost more in none **before charging for its extra shadow work**. When starts were instant and the rule knew it, choosing and forcing the forecast both paid 32,944, against 36,143 for backlog alone. On the recorded three-tick host the chooser avoided the forced forecast’s regression: 39,045 rather than 42,222. Both on-time cases cost 46,064 shadow pool-ticks for the chooser against 31,669 for the landed rule.

It did not find every useful forecast. With instant starts *reported as three ticks*, the chooser paid 36,164; forcing the forecast paid 35,469. With the still pool opened at its arrival rate, the chooser paid 26,195 where the forecast could simply hold at 23,040. That left its worst gap to the best fixed band at **13.69%**, the same as the landed rule; forcing the forecast had a worst gap of **27.71%**. The menu protects against some costs of forcing the wrong law. These runs do not establish that the extra comparisons pay on a host that charges for them.

## Does it help to restart the shadow pools?

```sh
cargo run --offline --release --example flux -- --live-restart
```

**When an external command put the pool at exactly 16 workers, resetting the shadow pools once was sufficient.** It held 16 for every billed tick and the drain. Its bill was 23,040, the lower bound of one worker-tick per job, instead of 26,195. Both spent 31,669 shadow pool-ticks. Replaying at every ranking reached exactly the same service result, but spent 10,399,669 shadow pool-ticks.

The one-time control isolates the cause on that opening. The rule is not told of the command. It remembers the size it last asked for, and when the pool it is handed is another size, it sets the eleven shadow pools to that size and the observed backlog for that tick. Only their physical state changes; the station menu, accumulated scores, lookback selection, band in force, and tie order survive. No reset happens on the eight traces without an external command, where the pool is always the size the rule asked for. At openings 0 and 64 it also cut the bill, from 26,665 to 26,366 and from 26,265 to 25,966.

The more expensive alternative keeps the original eleven shadows running to select the same lookback. At each new ranking it starts each of the five backlog bands at the real held count and latest delivered pre-service backlog. The first simulated tick already includes its arrivals; the remaining ticks repeat the rest of that lookback’s observed arrivals in order. Same five bands, prices and tie order; no caller chooses a window. Day one learns at the original band, and with no new completed input tick the last rank stands. This prices possible moves from the current reading; it does **not** reveal the next arrivals. Both resets treat held workers as ready: readiness is not in the reading, and a delayed backlog is not current ground truth.

Restarting every ranking beat all ten fixed bands with the still pool opened at zero (24,943 vs 26,366), but was dearer than the landed rule on six of eleven cases. On the on-time three-tick host it paid 39,080 vs 39,045 even before charging for its extra 10,368,000 shadow steps. Worst gaps to the best fixed band were 13.69% landed, 10.87% resetting only after an external opening, and 10.80% replaying at every ranking. The still result supports resetting stale shadow state after an external change, not a general switch to continual replay.

## When start times drift

```sh
cargo run --offline --release --example flux -- --start-drift
```

On two work-clock days, use a three-tick startup until day two steps halfway to ten ticks, steps up at one third and back at two thirds, or ramps from three to ten. Delay is fixed when a launch begins, so a later launch can finish first. Compare the mean of all completed starts, the last start, and means over the six existing lookbacks (1 through 1,440 ticks). Weight starts, not ticks; round to ticks. In an empty window use the most recently delivered start, or the declared delay before the first completion. Simultaneous completions arrive newest by request last. No arm can measure a pending start's eventual duration.

All eight estimates pay 40,005 on the single step. A shorter memory never cuts the bill: the last start pays 39,518 vs 39,500 on the step back, and forgetting adds 6–134 on the ramp. Steady parallel (including instant) estimates tie; on the queued host, the last start pays 42,546 vs 42,322 for the running mean. Keep the mean on this comparison. The [receipt counterexample](#can-the-receipts-tell-which-fixed-band-would-have-won) tests a different question: whether the starts already made can reveal the cheaper band.

### When do more hires buy a cheaper audit?

**Give the pool room to make 76 hires instead of 44. Worst rent falls
from 789 worker-minutes to 232.** No jobs run. The hires measure the
slowdown before anyone chooses which bands to compare.

Reset the clock. One day, ticks 0 through 1439. Starts take ten ticks
on `[x,x+480)`, three outside, for an unknown `x` from 0 through 960.
Locate `x` by the last reading. That gives the delay at every possible
launch; with the arrivals we can replay any fixed band. This requires
the same launch conditions for the audit and the jobs, unaffected by
the extra hires. If we already know the comparison, [one well-placed
hire can suffice](#can-the-receipts-tell-which-fixed-band-would-have-won).

Start empty, launch in parallel, drop newest first. Count every hire,
even if cancelled, and charge each tick held. Each row minimizes one
worst case, then the other at that limit.

| Size decisions | Minimize first | Hires | Rent |
|---|---|---:|---:|
| Use completed counts | Hires | 44 | 789 |
| Use completed counts | Rent | 76 | 232 |
| Set once for the day | Hires | 483 | 58,099 |
| Set once for the day | Rent | 684 | 2,874 |

Hire at `u`, keep through `u+2`. The [count at `u+3`](#can-the-receipts-tell-which-fixed-band-would-have-won)
tells fast from slow before that tick’s cut. Call this a sample.
Try three consecutive samples. Sizes must reach at least `1,2,3,3,3`:
the first worker has answered but we can't drop it from under the last.
Even a gap of three joins samples into one run: **one size command
can't cut and rehire**. All `k` workers stay for the last three ticks.
Before that, each gap after hire `i` costs at least `i` worker-minutes
per tick. At one tick per gap we pay once per pair of hires:
`T(k) = 3k + k(k−1)/2 = k(k+5)/2`. Each extra tick in gap `i`
adds `i`. Consecutive hires attain the minimum.

**Buy more early samples to shorten the final run.** Divide 0 through
959 into blocks shorter than 480. Sample each last tick until the first
slow answer puts `x` in its block `[L,U]`. Empty the pool immediately,
even if later samples are pending. Sample `j+480` for `L ≤ j < U`:
it's slow exactly when `j < x`. Add the slow count to `L`. If the
survey never hits, answer 960.

<details>
<summary>Why the last few hires set the price</summary>

Follow any plan on `x=960`. Its sample ticks before 960 are all fast;
number them from one, with tick −1 as the starting boundary. Adjacent
starts `j,j+1` differ only at `j` and `j+480`. For `j=957,958,959`
the second report would miss the deadline. All three first chances
are compulsory on this path: before each, both neighbors still look
like 960.

For a gap ending at sample `i`, its last `m` starts (the gap width
capped at 480) all give their first slow answer there. Every adjacent
pair inside has missed its first chance. At the second chance the
rightmost start still agrees with that pair on all prior samples.
So one path needs all `m−1` consecutive hires. Budgets `K` hires and
`B` rent require `i+m−1 ≤ K` and `3i+T(m−1) ≤ B`. These exclude
`m=480` here. Use the largest allowed `m` as the width.

With 43 hires the widths sum to at most `43+…+1=946`, short of 960.
For a tighter bound, sample 957 has index `r ≤ K−2`. Its gap can be
at most `K−r−1`: 958 and 959 launch before it answers, even on a hit.
If `r=K−2` that leaves width one, forcing two pending hires for its
predecessor too, hence width at most two. That in turn forces one
pending hire for the sample before it, hence width at most four.
For `r=K−3` the last two widths through 957 are at most four and two;
for `r=K−4` the last is at most three. Thus the first `K−5` widths
must cover at least `958−(4+2+1)=951` starts. At `(44,788)` and
`(75,232)` they cover only 950.

Even with unlimited hires, 231 rent covers at most 954 starts in the
first 72 widths. So `r ≥ 73`, and `3(r−1)+T(3) ≤ 231` gives `r ≤ 74`.
At 73 the gap is at least four: `3·73+T(3)=231` before paying three
ticks on the pending pair. At 74 the fast path spends every tick, so
the sample before 957 must be at or before 953 to avoid joining the
last run. Again the gap is at least four and `3·74+T(3)>231`.

To attain `(44,789)` take 39 maximal widths then `4,2,1,1,1`.
For `(76,232)` take 71 then `3,1,1`. The replay charges the overlaps.

</details>

**A fixed calendar can still answer soonest.** By tick 1185 only
launches through 1182 can answer. That forces first chances 703 through
959 on the fast path: 257 consecutive hires on a grant of 256. At
**1186** the calendar below separates even 703 from 704.

<details>
<summary>Which ticks to buy on a fixed calendar</summary>

For each `j` from 0 through 479, cover both adjacent boundaries `j` and
`j+480`: sample the middle tick `j+480` or both outer ticks `j,j+960`.
Breaking the 480 middle hires into runs takes at least three consecutive
outer pairs. With just three, balance the 477 remaining hires: put the
pairs at 238 through 240 for `T(238)+T(239)+2T(3)=58,099`. Move them
to 221 through 223 for the earliest answer: 256 seats, last hire 1183.

For rent, each outer pair costs at least six. A middle run of `k`
costs at least `6k−6` since the difference is `(k−3)(k−4)/2`.
Between runs, three consecutive pairs add at least six above their
baseline across the two copies. Thus rent is at least `6·480−6=2,874`.
Equality with `g` middle runs and `a` pairs requires `480−a ≤ 4g`
and `a ≥ 3(g−1)`, hence `a ≥ 204`. Repeat four middle ticks then
three pairs 68 times and finish with four middle ticks.

Covering neighbors alone needn't distinguish distant starts: sampling
only the middle would tie 0 with 960. Count slow samples `L,M,R` in
the three thirds. Even these counts tie 479 with 481.
All three calendars sample tick 480 and use at least one outer pair.
Keep one bit from that tick. If `L>0` or 480 is slow,
`x ≤ 480`: count positions before `x` as `a−L+M`. Otherwise count
from 480: `x=480+(480−a−M)+R`. No lookup table needed.

</details>

```sh
cargo test --locked --offline --release --example flux locate_the_slowdown -- --ignored --nocapture
```

### Can the receipts tell which fixed band would have won?

**Not if the only informative hire was never made.** Take the first two
[Helios days](../../../README.md#replay-recordings), the full mean
and the ten fixed bands above. Starts run in parallel and take ten ticks
on `[E−480,E)`, three otherwise. The rule knows neither endpoint.
Two placements give identical readings and commands through drain for
each of the eight estimators separately. Yet the best fixed band flips:

| End E | Full mean | Backlog +10 | With arrivals due +7 |
|---:|---:|---:|---:|
| 2621 | 18,182 | **19,731** | 20,080 |
| 2622 | 18,182 | 19,731 | **19,319** |

Only hires at 2141 and 2621 see different delays. The rule makes none
there. No finer clock on the starts it did make can settle the question.

In fact, with two possible positive delays `a < b`, one per launch tick,
the **count** of completed starts suffices to reconstruct the other start
readings. Let `n(t)` be the size issued, initially zero. Of the hires at
`t`, exactly `max(0, min(n(t), …, n(t+a−1)) − n(t−1))` survive to the
reading at `t+a`: newest hires leave first, and reports precede that tick's
cut. Subtract from the count increment the survivors of the older **long**
batch launched at `t+a−b`, counted the same way through `t+a−1`. Its type
was already settled at its own first possible report, or none survived.
The remainder is the entire surviving batch at `t` if short, zero if long.
When both report, the short one is newest. A batch gone before its first
possible report never serves. So with fixed arrivals and a deterministic
controller, replaying just the increments recovers sizes, service and the
whole transcript by induction. This argument excludes queued launches.

Across all 961 placements inside day two, the full mean sees 17 distinct
records. Only one is ambiguous: `2154 ≤ E ≤ 2622`. Always naming
backlog +10 on that record risks 412 extra at worst, the least possible worst loss
for a deterministic fixed answer. Naming the other winner risks 453.

**Buy a report, not service.** Hold eight instead of seven for three ticks
starting at 2621, cut to seven at 2624 and resume. Now there are 19 records
and no ambiguity. The arrivals-due band wins exactly when neither 2146 nor
2624 reports a new start: both 2143 and 2621 fell inside the slowdown
(`E` is 2622 or 2623). Release one tick earlier and the same ambiguity
remains. Every ready count and queue is unchanged either way. The extra
rent is three or two. These ticks were chosen after seeing the trace;
the answer audits a past choice, not a saving for the live rule.

```sh
cargo test --locked --offline --release --example flux which_fixed_band_can_the_receipts_certify -- --ignored --nocapture
```

### When should I hire one worker early?

Eight jobs must all run at tick seven. Hire eight workers at tick three
and you're safe. Hire **one at zero** and you might be able to wait until
four for the rest. Who pays for finding out?

Start empty. No earlier jobs. Workers start in parallel, all in three ticks
or all in four, and each job takes one tick. Rent costs one per worker per
tick through service. Charge $\mu$ per hire or cut, excluding final teardown.
The only clue to speed is a start count bought before the size decision at
three. It costs $c$ even if nobody is ready. All fees are nonnegative.

* **Slow.** Keep the first worker and hire seven now. Rent is 43 against
  the calendar's 40. You paid three to learn you couldn't wait.
* **Fast.** Release that worker now and hire eight at four. Rent is 35,
  but you paid for two extra moves. Or keep the worker and hire seven
  at four. Rent is 36. **Keep it when $2\mu>1$**. At equality either works.

Run once at each speed. With free reports, raise the move price from zero
to two. Repricing the release decision **loses two** against the calendar.
Choosing again **saves one**. Half a unit per report takes the whole saving.

More generally let $M$ jobs fit the grant, starts take $a$ or $a+1$ ticks
($a\ge1$), and service be due at $2a+1$. Let $p$ be the fast fraction.
The least expected extra cost over knowing the speed in advance is

$$\min\{pM,\ a+c+p\min(1,2\mu)\}.$$

Without an answer by tick $a$, even on a fast host you must have hired
all $M$ by then, one tick early. To tell in time you must rent at least
one worker from zero through $a-1$. None of that rent covers service.
On a fast host you must then pay at least one more tick or a cut and a
replacement. The two plans attain these bounds. So buy the report only
if $p(M-\min(1,2\mu))>a+c$ for a strict saving. The calendar still wins
on worst bill: the slow host already needs every worker from $a$ on.

Delay the report one tick, or move service up to $2a$. Either way the
last safe hire comes before the first clue. And the clue says nothing
about a later change. Let only the first launch at zero take three ticks
and all later ones four. Both fast plans miss the deadline. The calendar
still serves all eight on time.

```sh
cargo test --locked --offline --example flux when_to_hire_one_worker_early
```

### Which completed starts survive a cut?

**The host's count, sum of durations and newest reported duration suffice
for four possible delays. Five can hide whether the last worker kept can
serve.** Assume `m` known possible positive integer delays, one shared
by each parallel launch batch, one-tick jobs, on-time reports before newest-first cuts, and known
applied sizes from an empty opening. We want readiness after *any* cut,
not the eventual dates of workers still warming.

At each tick use the increments since the last report. The longest delay
is forced: any survivors of that age not already reported must finish now.
Subtract them. If anyone else finishes, the newest report identifies a
whole batch by age; subtract its surviving size too. With four delays at
most two ages `a < b` remain. For residual count `k` and sum `h`, exactly
`(h − ak)/(b − a)` finished at age `b`, the rest at `a`. This recovers
the reporting batches for the next tick by induction. More generally,
for `m ≥ 3` delays, exact sums of duration powers `0…m−3` plus newest
suffice: on at most `m−2` remaining ages interpolate a polynomial equal
to one at the desired age and zero at the others, then sum it.

Hire the following batches from tick zero, one batch per tick. At the
first report, keep just the oldest worker and offer one job. It runs now
on the left and one tick later on the right.

| Hires | Delays by batch, left / right | First report: count, sum, newest |
|---|---|---|
| 1,1 | 2,2 / 3,1 | (1,2,2) / (1,1,1) |
| 1,2,1 | 3,4,1 / 4,2,4 | (2,4,1) / (2,4,2) |
| 1,2,1,1 | 4,5,2,1 / 5,3,5,1 | (3,7,1) on both |

**How much extra beyond count?** After removing the forced oldest,
there are at most `n = min(m−1, worker grant)` possible batches. Subsets
giving the same count cannot strictly contain one another: each contributes
a positive number of survivors. So at most `C(n, floor(n/2))` labels
are needed, where `C` counts subsets of a given size. Indeed, in a random
permutation each size-`k` subset is a prefix with probability `1/C(n,k)`,
and at most one compatible subset can be a prefix. Round the base-two log
of the label count up for fixed-width bits. With three delays the one
extra bit is needed only when two equal batches could each account for
the entire residual count.

The bound is sharp. For each of `n` distinct nonmaximal delays `d`, hire
one worker at `t−d`. Let any half (rounded down) finish at `t`, the rest
take the longest delay. All earlier reports are empty. Any two subsets
differ on some retained prefix, so some cut separates their service with
enough jobs. This prices one report given the decoded past, not a whole
restart. Given newest as well, reduce `n` by one (down to zero): one
batch is identified, or there are no unknown completions. For sharpness,
reserve the youngest hire as a common completion and vary half the rest.

**If the cut is announced first, count answers, not subsets.** Start with
the count alone and subtract the forced completions. For each remaining
candidate batch let $b_i$ be its size before the cut and $r_i$ the number
kept, possibly only part of the batch. Given residual count $k$, the
possible additions to known ready capacity are

$$
R_k=\left\{\sum_{i\in S}r_i:\ \sum_{i\in S} b_i=k\right\}.
$$

Each such subset can finish now while the others take the longest delay.
Exactly $\lceil\log_2 |R_k|\rceil$ extra bits suffice and are necessary:
send the index of the sum; enough jobs distinguish any two sums.
For `n` singletons keeping `j`, every count from `max(0,k+j−n)` through
`min(j,k)` fits. But with two batches of two, two completions and only the
older batch kept, the answer is zero or two, never one: **one bit, not two**.
In the `1,2,1` example above, keep two instead of one. Both histories
now give one ready worker: **no extra bit**. Hold both for another tick
and the left pool still has one ready while the right has two.

```sh
cargo test --locked --offline --example flux which_completed_starts_survive_a_cut
```

### Which worker leaves when starts finish out of order?

**Protecting ready workers never increases waiting for the same sequence of
pool sizes. It can increase waiting when the same rule chooses those sizes.**
The [live host](../../../../examples/flux/thread_host.rs) and its
[thread-free replay](../../../../examples/flux/live.rs) cut the newest hire.
The [shadow crew](../../../../examples/hunt/shop.rs) first moves everyone due
into the ready count, then cuts the newest worker **still warming** before
cutting any ready worker. These agree when ready dates follow hire order,
including with a fixed delay.

Hire one at tick 0 due at 4 and another at 1 due at 3. Cut to one at tick 2
and both keep the older worker. Wait until 3 and only the shadow can serve
a job immediately: the host drops the worker who just became ready.

Start empty, allow all hires to begin immediately, and give each its actual
ready date. For each prefix of the roster and each deadline from now on,
count workers due by the deadline. Moving ready workers to the front without
reordering the rest can only raise or preserve these counts. Truncating both
rosters to the same length preserves the comparison for every remaining
prefix; appending identical hires preserves it too. So at every tick the
shadow has at least as many ready workers (whole roster, deadline now).
With identical arrivals and one-tick jobs its queue cannot be longer.

On the two Google days above, starts take ten ticks on `[1920,2400)` and
three otherwise. With seven spare and backlog alone the live bill is 61,180.
The shadow pays 61,167 copying every size through the host's drain and
61,166 sizing from its own queue through its own drain.

Move the same slowdown 40 ticks earlier and keep ten spare instead.
Clearing more jobs can now prompt a deeper cut before the next burst.
With rent and waiting charged from day two through drain:

| Who sizes the pool? | Rent | Waiting |
|---|---:|---:|
| Host | 31,048 | 22,914 |
| Shadow copying host sizes | 31,048 | 22,848 |
| Shadow using its own backlog | 31,074 | 22,978 |

Across all 961 placements within day two and ten fixed bands, the shadow
using its own queue paid less 584 times, the same 8,936 times and more 90
times. The set of cheapest bands never changed **on that sweep**.

**Retirement alone can reverse the winner.** Keep the same ten bands,
prices and 480 slow ticks. Change the arrivals to
[NASA August 19–20](../nasa/august.md#priced-midnight-confirmation)
and use `[2157,2637)`, or keep Google and split the slowdown between
`[1631,1871)` and `[2520,2760)`. Here are the only bands that win in
either comparison, with day two and drain billed as above:

| Input and band | Host | Copy host sizes | Own queue |
|---|---:|---:|---:|
| NASA, arrivals due +20 | 57,256 | **57,228** | **57,208** |
| NASA, arrivals due +24 | **57,238** | 57,238 | 57,238 |
| Google, backlog +20 | 42,328 | **42,256** | **42,241** |
| Google, backlog +24 | **42,309** | 42,274 | 42,251 |

On NASA the first difference for +20 comes at tick 2643. Cutting from
85 to 65 leaves 42 ready on the host and 62 in the shadow. At identical
rent that saves 20 waiting jobs now and eight next tick, enough to undo
the lead of 18. Both pools know the true durations in these tests;
this does not explain the rankings of the start-time estimates above.

**Does matching the host's cuts change which estimate to use?** No ranking
or tie changed on these seven hosts, but four of the 56 bills fell. Change
only the eleven shadows to cut the newest hire. Each arm still learns
from its own host completions and predicts immediate launch. On the host
that starts one worker per tick, even a constant build time gives varying
request-to-ready times because requests queue.

On that host the last start and the 1-, 5- and 15-tick estimates each
changed 53 applied sizes, saving 17 in rent and 35 in waiting through
drain. The last start fell from 42,546 to 42,494, still above the full
mean's 42,322. At 60 ticks some shadow bills changed but no applied size
did. None of the other six hosts changed a size, even on the pulse where
the **known** durations above led to different bills.

```sh
cargo test --locked --offline --release --example flux start_drift::tests -- --include-ignored --nocapture
```

### Does a higher waiting price change which start estimate to use?

**Repricing the old runs gives conflicting answers. Let the controller use
the new prices and both models prefer 15 ticks.** Compare only that estimate
with the mean over all starts on the same Google pair and one-launch-per-tick
host. The host always releases the newest hires. Only the simulations differ.

On the unit-price paths, the 15-tick estimate rents 556 more worker-ticks
but saves 346 job-ticks of waiting with ready-first shadows. With newest-first
shadows those differences are 539 and 381. So the two models pick opposite
strict winners exactly when

$$539/381 < \text{waiting price}/\text{rent} < 556/346.$$

At each endpoint one comparison ties. On the 15-tick path the retirement
rules first choose different allowances at tick 1,522 (15 versus 20), but
the first different size comes at 2,158 (18 versus 21).

Charge two for rent and three for waiting, with no move fee. **On those
fixed paths**, 15 ticks costs 74 more than the full mean with ready-first
shadows and 65 less with newest-first. **Rerank from the start** with those
prices in every shadow. For 15 ticks, changing prices with ready-first
shadows changes the allowance at tick 1,440 (15 to 20) and the first size
at 1,538 (55 to 59). Now both retirement rules issue identical sizes for
that estimate. From day two through drain, 15 ticks costs **91,631** against
**92,836** for the mean under either rule. Only the newest-first comparison
keeps its winner. The interval above prices fixed service, not a range of
prices over which the controller will keep making the same decisions.

```sh
cargo test --locked --offline --release --example flux repricing_estimates -- --ignored --nocapture
```
