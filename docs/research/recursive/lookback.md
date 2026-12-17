# Can the replay choose its own lookback?

The daily chooser never selected a one- or five-minute lookback on the six scored days. Its summed bill was **30.14% below** always using one minute and **20.32% below** always using five. It was **0.32% above** each case's best fixed lookback in hindsight and **0.22% above** always using 240 minutes. Against keeping the first day's pick it saved 0.04% before fees: cheaper in 6 cases, tied in 3, dearer in 7. Each percentage uses the named alternative's bill as its denominator.

The lookback is how many past minutes a rule ranks the stations on when it decides every minute. [The review-clock replay](review-clock.md#decide-every-minute-without-judging-on-just-one-minute) fixed it by hand for each run and found the bill depends on it strongly. Here the replay sets it.

Use the [prepared recordings](../../README.md#replay-recordings) for these measured comparisons.

```sh
cargo run --release --example flux -- --changes
```

The lookback output reports bills and pick counts. Compare [scoring windows](replay.md#the-model) separately from [update counts](unattended.md#total-cost-beside-total-benefit).

## What is run

- **Six rules** decide every minute and differ only in lookback: 1, 5, 15, 60, 240 or 1,440 minutes. A rule asks for the station whose run, held all week, cost least over its lookback. Its asks depend on the stream and on those station runs, never on the pool that follows it.
- **Shadows.** Each rule has a shadow pool that follows it from the first minute. A shadow's bill for a completed day is the measured loss the choice reads.
- **Common start.** Every billed pool holds 15 spare through day one, so all enter day two with the same workers and queue. Bills cover day two until no job is left.
- **`chosen`** follows on each day the rule whose shadow cost least over all completed days, the shortest lookback on a tie. There is no forgetting coefficient. One pool is carried through the week; a pick changes the rule it follows and copies no worker or queue from a shadow.
- **Controls from the same start.** `frozen` keeps the first pick. `station` holds the station that cost least through day one. Each of the six rules is also kept alone. `recent` picks on the last completed day only. The best rule and best station of each case are known only afterwards.

The cases are four warm-ups by four move prices, as in the flux replay.

## Result

Summed over the 16 cases, in worker-minutes. For the comparison with a single spare setting chosen afterwards, see the [fixed-station bill](unattended.md#result).

| Pool | Bill | `chosen` against it | `chosen` less / same / more |
|---|---:|---:|---:|
| `chosen` | 3,806,943 | | |
| `frozen` | 3,808,500 | −0.04% | 6 / 3 / 7 |
| `station`, from day one | 3,823,513 | −0.43% | 11 / 0 / 5 |
| `recent` | 3,813,932 | −0.18% | 10 / 2 / 4 |
| Best rule, known afterwards | 3,794,884 | +0.32% | 0 / 3 / 13 |
| Lookback 1 | 5,449,610 | −30.14% | 16 / 0 / 0 |
| Lookback 5 | 4,777,927 | −20.32% | 16 / 0 / 0 |
| Lookback 15 | 4,238,507 | −10.18% | 15 / 0 / 1 |
| Lookback 60 | 3,899,102 | −2.36% | 16 / 0 / 0 |
| Lookback 240 | 3,798,491 | +0.22% | 1 / 2 / 13 |
| Lookback 1,440 | 3,810,778 | −0.10% | 10 / 1 / 5 |

- **The choice avoids the costly lookbacks.** Over 96 days followed, the pick is 240 minutes on 57, 1,440 on 36, 15 on 2 and 60 on 1. It is never 1 or 5. No rule costs less than `chosen` in 3 cases, one does in 7 and two do in 6.
- **The strongest fixed window still wins.** Lookback 240 costs 8,452 less in sum and less in 13 cases. Against the weakest window `chosen` saves 30.14%; that comparison alone would hide this.
- **Price of choosing again.** `chosen` is 1,557 under `frozen` in sum. To make the five later choices online, it would need six additional shadow pools for five days: 43,200 pool-minutes per case, 691,200 over the 16 cases. This is marginal online work relative to freezing, not work counted by the offline command. A fee of exactly 1,557/691,200 worker-minutes per extra pool-minute consumes the gain; a higher fee reverses it. Charging only for the 22 changes of pick at the 80 later boundaries gives a separate break-even of 1,557/22 per change.
- **All completed days beat the last day alone.** `chosen` costs 6,989 less than `recent` and less in 10 cases.
- **A shadow slightly flatters the pick.** The shadows of the rules picked cost 3,805,221 on the days they were picked. The carried pool paid 1,722 more: the same in 6 cases, more in 9.
- **Against a held station.** `chosen` costs less than the station picked from day one in 11 cases, and less than the best station known afterwards in 9.

## Checks

- **No pick sees ahead.** Each of the 96 picks is made again from the stream cut at its boundary, and the release run asserts that all match. The first pick therefore uses day one only.
- **The carried pool is not a shadow.** Where a case's picks never change, the run asserts that `chosen` equals that rule's own pool from the common start. A test builds a week in which that pool and the rule's shadow differ.
- **Tests** also fix the tie rule on hand-set shadow bills, a first pick unchanged by what arrives after day one, and an empty stream.

## What a caller still sets, and what is not shown

- **Numbers left.** The lookback itself needs no caller. Three things are still set by hand here: the list of six candidates, the day as the period of choice, and the 15 spare held through day one. Day one is spent before any pick.
- **One week.** One stream and 16 cases that a service would not meet equally often. Sums weigh them equally.
- **Fees.** No fee is charged for a pick or for a shadow. The break-even charges above are the only statement about them.
- **Other candidates.** Lookbacks between or beyond the six, a period of choice other than a day, and candidates spaced by one ratio are not tried.
- **Interface.** No public setting or default is proposed. The five stations and the horizon of 2 are those of the flux replay.

## Does choosing again pay on both queues?

```sh
cargo run --locked --offline --release --example flux -- --reserves lookbacks
```

This compares three policies on Google and Helios, separately on the
five-reserve menu and the full 0–24 menu. All keep 15 spare through day one.
`reselect` chooses a lookback from completed days each morning; `freeze` uses
exactly the same first choice and stops comparing lookbacks; `240` uses that
window from day two without choosing one. **All three can still choose a
reserve every minute.** A change of window copies no queue or worker state.
The last reserve continues through drain; no extra retirement is charged.
Pass a local `PATH` after `lookbacks` to use the [same count format](reserves.md).

| Recording | Reserve menu | Reselect | Freeze | Fixed 240 |
| --- | --- | ---: | ---: | ---: |
| Google | five reserves | 3,806,943 | 3,808,500 | 3,798,491 |
| Google | 0–24 | 3,801,033 | 3,808,869 | 3,795,053 |
| Helios | five reserves | 1,098,431 | 1,098,431 | 1,098,044 |
| Helios | 0–24 | 439,006 | 489,005 | 386,546 |

These are summed bills in worker-minutes at the listed move prices. On Helios
with the wide menu, choosing again saved 49,999 against freezing and won all
16 cases. It incurred 829,344 more online shadow updates, so the saving pays
for less than about 0.0603 worker-minutes per extra update. With five reserves
the comparison tied all 16. Fixed 240 had the lower total on all four
recording/menu pairs, despite more waiting on wide-menu Helios (36,054 vs
28,994). That is a bill comparison, not a service guarantee or a claim of
optimality for a 240-minute window.

The rows give rent, waiting, starts, stops and the priced service bill for
each warm-up and move price, then add the 16 cases for each recording and
menu. Those cases reuse one recording. The summary gives the win/tie/loss
counts and the break-even charge per extra shadow update where a service
saving exists. One update advances one simulated pool by one minute, not a
CPU measurement. The daily arm maintains its lookback shadows while input
continues; the frozen arm only needs those shadows up to the first choice.
The separate count through the last choice excludes work that cannot have
affected a choice on this tape; it does not give the online policy advance
knowledge of when the input will end.

The [same-menu daily-reserve comparison](reserves.md) asks a different
question: it changes when a **reserve** is selected, not when a **lookback**
is selected. Neither replay measures time saved by a human operator.

### Does it pay to keep learning after a week?

**Choosing again beat keeping the learned window when the recording
changed, but not when it repeated.** Fixing four hours beat both on
the two changes. These are constructed joins, not fresh holdouts.

The same `--reserves lookbacks` command without a path also prints
week-two bills and waiting for all four joins. Allow 0–24 spare.
Use 15 on day one and reselect through day seven. Carry the live queue,
workers, readiness dates and all simulated histories across midnight,
without draining. On day eight `freeze` keeps the window selected from
the whole first week, `reselect` starts there but can change it each
morning, and `240` switches to four hours. All still set the reserve
every minute. Score only week two and each pool's own drain.

| Train → serve | Reselect | Freeze | Fixed 240 |
| --- | ---: | ---: | ---: |
| Google → Google | 4,352,515 | 4,350,493 | 4,365,368 |
| Google → Helios | 807,887 | 832,129 | 781,119 |
| Helios → Google | 4,440,670 | 4,501,977 | 4,405,821 |
| Helios → Helios | 767,569 | 767,569 | 806,560 |

Each row sums 16 service bills before decision fees. Here the end date
is known. Beyond the common reserve histories, six more mornings cost
16 × 6 × 1,440 × 6 = 829,440 window updates and 96 decisions
per row. At an illustrative 0.01 per update and 5 per decision that
costs 8,774.40 worker-minutes, less than either saving against freezing
on a change. Check waiting separately: on Google → Helios with startup
10 and move price 16, reselect costs 67,129 against 58,613 for four
hours but leaves 2,613 rather than 4,509 job-minutes waiting.

### Does an afternoon trial need a warning?

**The warning saved more in service, but the calendar cost less overall.**
Against keeping the trained window, the scheduled trial saved 29,155.40
worker-minutes net and the warning saved 29,070.60. That ranking depends
on what it costs to simulate a minute.

Start from the same week-two opening as above. Keep the learned window
unless yesterday's service bill exceeded the cheapest constant reserve's
bill by **more than 77**. Check at dawn on days nine through fourteen;
at the first warning decide once for that day. Then resume the incumbent
with the workers and queue left by that choice. Drain under the last reserve.

- **Direct:** take the four-hour window on warning.
- **Test:** each noon while watching, copy the live pool and try four hours
  until midnight. Take it on warning only if it beat the live afternoon.
  No copy when already on four hours.
- **Test both:** also nominate the constant reserve with the cheapest
  simulated morning and try it on another copy. Keep wins ties, then four
  hours. No copy supplies live workers.
- **Calendar:** run the first four-hour test and decide regardless of the gap.

Charge 1 per check or nomination, 5 per decision even to stay, and 0.01
per simulated minute even without a warning. The 25 constant histories
already cost every arm 2,520 per scored week. Those cancel; the streaming
tests need no extra log. The threshold stays fixed across the warning
arms; it is not a price fitted to each test.

| Net saving against Keep | Direct | Test | Test both |
| --- | ---: | ---: | ---: |
| Helios → Google | 18,846 | 16,057.80 | 3,350.60 |
| Google → Helios | 19,636 | 19,600.00 | −3,348.20 |
| Google repeated | 263 | −143.20 | −16,196.20 |
| Helios repeated | −18,356 | −8,280.20 | −39,192.40 |
| NASA July | −3,171 | 4,206.60 | 3,649.00 |
| NASA August, first pair | −477 | −880.20 | −205.40 |
| NASA August, second pair | −894 | −1,490.20 | −1,644.40 |
| Total | 15,847 | 29,070.60 | −53,587.00 |

Across 112 cases the warning arms made 283 checks and 84 decisions each.
Testing declined 21 direct switches, saving 15,002 in service at an extra
1,778.40 across **all** cases. It saved 12,683 job-minutes waiting against
Keep but beat its net bill in only 20 cases. Adding the constant changed
36 decisions. Only five improved the net result against testing four hours
alone. Those 36 changes lost 80,337 in service before the extra 2,320.60
in fees. Following the advice cost more than asking.

**The warning changed only nine interventions.** In 103 cases Test
and Calendar both stayed or switched on the same day. Service and
waiting matched exactly, but Test paid 1,103.40 more in fees. In the
other nine, Test won five and lost four. It saved 1,239 in service,
added 49 job-minutes waiting and paid 220.40 more in fees. Its net
saving of 1,018.60 there fell short of the fees on the unchanged cases.

Across all cases Test paid for 283 checks but 28 fewer decisions
than Calendar, leaving $1{,}239-283+28\times5=1{,}096$
to spend on 118,080 extra simulated minutes. Hold the choices fixed:
the triggers break even at $1{,}096/118{,}080$ per minute. At 0.01 the
extra copies cost 1,180.80, putting Calendar ahead by **84.80**.

Each row sums the same 16 warm-up and move-price settings. NASA pairs use
consecutive weeks starting July 1, August 5 and August 12. The weeks overlap
or repeat; four hours was chosen from earlier results on these data. These
are retrospective service bills, not measured runtime or a deployment rule.
Replay [the priced tests](../../../examples/flux/reserves/afternoon.rs)
with `cargo test --release --locked --offline --example flux lookbacks::afternoon -- --ignored --nocapture`
for service, waiting, fees and net wins and losses, split by whether the
interventions matched.

### What if the pool can act after one hour?

**The same warning saved 18,201.80 acting immediately and 439.80 waiting
for midnight.** Train on Google at warm-up 10 and move price 16. Keep its
1,440-minute window. Repeat four days, then substitute Helios at the
corresponding minute. The fifth day starts with 25 jobs in an hour,
outside the seven training hours' range of 640–1,021.

On the first such reading switch to four hours for one day or until
arrivals end. Return to the learned window with the actual queue and
workers; drain under the last reserve. Pay 1.60 per hour counted (60
minutes and a check), including training, and 5 to switch. Stop monitoring
if training already picked four hours. Here acting now saved 19,832 in
rent but added 486 job-minutes waiting and 70 moves, before 24.20 in fees.

Move the unannounced change across all seven midnights of week two.
Give the calendar its best single day **in hindsight** across the seven
cuts for each of the 16 settings per direction, or no switch. It can act
at the same hour for 5 without watching. Net savings against Keep:

| Change | Watch | Calendar | Waiting saved by watching vs Keep |
| --- | ---: | ---: | ---: |
| Google → Helios | 438,945.60 | 114,511 | −9,839 |
| Helios → Google | 109,887.40 | 123,092 | 57,716 |

Watching cost 4,151 in fees. On the 110 signals with a full day left
even after waiting until midnight, switching immediately saved 479,289.20
versus 85,822.20 with the delay, including identical fees.

Exact repeats cannot give false alarms. Read the unchanged part one
hour ahead instead, wrapping within the week: 21 of 32 intact repeats
trigger, costing 8,351.60 net instead of 593.60. Moving just the cuts to
noon puts Calendar ahead, 243,374 to 239,441.60. In the three consecutive
NASA pairs above, splice Google into week two at the seven midnights.
Watching fires too early in 140 of 336 cases, adds 290,463 job-minutes
waiting and saves 44,524 against the calendar's 292,913. The hour and
fallback were chosen on familiar recordings.

Replay [the first-hour comparisons](../../../examples/flux/reserves/first_hour.rs)
with `cargo test --release --locked --offline --example flux lookbacks::first_hour -- --include-ignored`.

### What can a warning buy?

**A cheaper simulated pool need not suggest a better window.** Take
Helios → Google with startup 10 and move price 16. On day eight the
learned 60-minute window paid 48,663. The cheapest constant reserve,
22, paid 39,188 from its own opening. Give it the live queue, workers
and readiness dates and it pays 41,906. That cuts the apparent saving
from 9,475 to 6,757. Allow only a change of window and it falls to
**zero**: none of the six beat 60. All could pick 22 each minute;
none could promise to hold it all day.

Now take Google → Helios with startup 3 and move price 4. At dawn on
day nine the gap to the cheapest constant reserve was 1,271. Replaying
day eight from the live opening says 60 minutes would have saved 528
over the incumbent 240. What if we pay for that comparison and use
its answer for one day?

| Day nine, then drain | Keep 240 | Take 60 | Net saving |
| --- | ---: | ---: | ---: |
| Helios day two | 15,161 | 14,696 | +372.60 |
| Google day two | 41,063 | 41,372 | −401.40 |

The two futures start from **one** observation and recommendation.
Charge 1 to check plus 0.01 per minute logged, then 5 to decide plus
0.01 per minute for each of the other five windows. That is 15.40
to watch and 77 to compare; the incumbent bill and the 25 constant
simulations are already available. These are illustrative prices, not
timings. The comparison must finish before the first command. The
shared past alone cannot guarantee recovery of the 92.40.

**Would waiting for the first different bill help?** Return to the
9,475 warning. At dawn keep serving with 60 and copy the live pool
twice. Try four hours on one copy and reserve 22 on the other. The
first minute allows 20 versus 22 spare, yet both issue identical
headcounts for 102 minutes. After an hour each has paid 1,194 against
1,196 live. Choosing between the copies then is just a tie rule.

At minute 103 both have 57 workers and 54 waiting jobs. Twelve arrive.
Both keep 24 ready workers and leave 42 jobs waiting, but the copies
cut to 53 and 55. Keeping two more costs two in rent and saves two
moves at 16 each. **Reserve 22 leads by 30, then loses by 379.**

Start each choice from the live pool **after** that minute, resume
60 at midnight and charge the rest of the week through drain.
Keep the prefix fixed and rotate the last six Google days, using
the rotated arrivals only from minute 104. Net savings against
keeping 60 include 1 for the warning, 5 to decide, 103 checks at 1
and 206 simulated minutes at 0.01: 111.06 either way.

| Google day supplying the rest of the day | Four hours | Reserve 22 |
| --- | ---: | ---: |
| 2 (original) | +5,117.94 | +4,738.94 |
| 3 | +6,409.94 | +5,424.94 |
| 4 | +6,959.94 | +6,318.94 |
| 5 | −25.06 | −1,250.06 |
| 6 | +467.94 | +861.94 |
| 7 | +5,216.94 | +6,775.94 |

The same evidence admits either winner. Day five even changes the
question: the experiment lost money, but once its fee was spent,
switching to four hours still saved 86 in service.

Replay [the warnings and continuations](../../../examples/flux/reserves/warning.rs):

```sh
cargo test --locked --offline --example flux lookbacks::warning -- --ignored
```

## Let the evidence set the menu, span and review

```sh
cargo run --locked --offline --release --example flux -- --adaptive-reserves
cargo run --locked --offline --release --example flux -- --reserve-review-trace
```

This trial uses the same carried worker plant, not the threaded host. Every
arm uses the same worker cap, first-day reserve, and one completed receipt per
minute where supplied. A receipt contains the arrival count and settled rent
and waiting. A missing receipt breaks the available history; it is not a
zero, and the plant still serves actual work. All arms charge their own drain
and preserve warming workers when the selected reserve changes.

After a gap, ordinary receipts do not reveal the queue and warming cohorts at
the start of the next observed minute. Without a checkpoint the chooser holds
its last reserve; it does not simulate an invented opening. A second replay
of the **same gap** grants an exact pre-minute checkpoint for one worker-minute.
It counts that read and fee separately and resumes comparisons on fresh
receipts only. A policy already frozen makes no checkpoint read. Both recorded
weeks start from a known empty plant and need no checkpoints.

- **Window.** A change in settled rent plus waiting greater than the price of
  one worker move marks a possible edge. Keep the suffix from that edge, or
  enough for a warm-up plus one tick and two adjacent counts, subject to the
  granted history. This is a rule about the bill including our own actions,
  not a claim to detect a latent workload change.
- **Menu.** Probe from zero to the larger of observed excess headroom and the
  largest change between neighboring arrival counts converted to clearance
  workers in the suffix. The per-review replay grant determines integer
  spacing, including both endpoints. Compare the incumbent even if it falls
  outside the new range. Reconstruct the actual opening of the suffix
  (including its earlier commands) once, then replay each candidate from it.
- **Review.** From the last two edges, extrapolate one more interval. Review
  by that point or the suffix length, whichever is sooner, but not before a
  warm-up plus one tick. If the expected edge has already failed to appear,
  use the suffix length rather than the old cadence. A fresh edge can trigger
  an earlier review after the response interval. Keep the incumbent if the
  historical saving does not pay for the modeled replay work. Neither a
  replay saving nor a threshold crossing is a forecast guarantee.

`five-menu`, `fixed-240` and `daily-clock` fix one choice at a time.
`first-pick` freezes the first selected reserve. `five-daily` uses the
historical five candidates; `RMS-240` reuses the measured-root-mean-square
menu's rounding and proportions in this plant, not the rest of the threaded
rule. These last two choose the lowest historical bill before review fees.
The earlier trial's fixed 240 comparator ranks reserves every minute and is
not the `fixed-240` memory ablation here.

The report separates rent, waiting, worker moves, and clearance-ready
shortfall. The shortfall is the sum of missing ready worker slots relative
to the two-minute clearance target; no per-job deadlines were supplied.
Review and history maintenance count simulated pool-minutes, not elapsed
CPU time. The trace prints each review's evidence bounds, range, stride,
historical gain, acted reserve and next scheduled review. A subsequent edge
may bring that review forward.

| Policy | Google bill | Helios bill |
| --- | ---: | ---: |
| Adaptive | 4,986,385 | 474,200 |
| Fixed five-reserve menu | 4,435,221 | 1,132,522 |
| Fixed 240-minute memory | 3,811,043 | 415,234 |
| Fixed daily review | 4,440,040 | 513,244 |
| First pick frozen | 4,488,608 | 1,435,162 |
| Five reserves, daily review | 3,817,396 | 1,186,452 |
| Measured RMS-240 menu, daily review | 3,870,349 | 458,605 |

Totals sum the 16 warm-up and move-price cases before fees. Fixing memory at
240 has the lowest bill on both recordings. On Helios, allowing reserves
below the five-rung menu buys the largest bill reduction among the three
adaptive choices, but the fully adaptive version waits more than the
240-minute ablation (76,848 vs 38,662
job-minutes). The fixed window is expensive to evaluate here: on Google it
takes 191,458,080 replay and maintenance steps versus 67,275,986 for adaptive.
Neither arm beats the five-reserve daily rule there at the illustrative charge
of one worker-minute per 256 such steps. With a flat stream, daily review
matches the adaptive bill with less decision work.

## Does a spread of windows buy protection against odd shapes?

**No under the worst-gap test: single windows of 60, 240 and 1,440 minutes each did slightly better at their worst than the full chooser, so the spread is not what buys that protection on this set.** It still helped on particular inputs. All six single windows had at least one case where they cost more than the chooser by one percentage point of the best fixed bill. Those statements are compatible: the case where a window helps need not be the case that sets the worst bill.

```sh
cargo run --locked --offline --release --example flux -- --shapes
```

The input list and the two comparisons were fixed before scoring. Each trace has 10,080 minute counts. Ten are constructed: flat at 20 jobs; steps from 8 to 32 and from 32 to 8 halfway through; a slow integer ramp spanning 8 to 32; square waves between those levels with full periods of 2, 30 and 480 minutes; 8 jobs with 120 extra every 257 minutes starting at zero; a 91-minute sawtooth from 8 to 32; and a truncated power-law draw. For the draw, count the leading zero bits $k$ in the next SplitMix64 word (seed 1), and offer $1+4\times2^{\min(k,7)}$ jobs. Each extra leading zero doubles the variable part and is half as common for a uniform word; the cap is 513 jobs. The eleventh trace is the unchanged recorded week, summing the four classes minute by minute without shuffling its days. These streams differ in volume as well as shape; this is a stress set, not an estimate of how often any shape occurs.

Every shape faces the original 16 combinations of warm-up and movement price. Each acting pool holds 15 spare through day one and then carries its own workers and queue through the drain. The six single-window arms **still choose a station every minute**; only their memory length stops changing. Holding still fixes the reserve at 15, not the headcount. The comparator for each shape and host is the cheapest of the five reserves held after day one, chosen afterwards. The program prints that reserve and its bill, then each arm’s exact bill **minus** that bill, in worker-minutes. A negative gap means the arm beat the comparator. No caller settings, machine times or cost for computing predictions enter these service bills.

| Arm | Largest gap as % of that case’s best fixed bill | Shape | Warm-up / move price |
|---|---:|---|---:|
| Daily chooser, six windows | +72.393% | step up | 1 / 1 |
| 1 minute | +299.358% | square, period 30 | 10 / 16 |
| 5 minutes | +302.739% | square, period 30 | 10 / 16 |
| 15 minutes | +95.230% | sawtooth | 10 / 16 |
| 60 minutes | +72.352% | step up | 1 / 1 |
| 240 minutes | +72.352% | step up | 1 / 1 |
| 1,440 minutes | +72.352% | step up | 1 / 1 |
| Hold 15 spare | +167.452% | square, period 30 | 10 / 16 |

The upward step is a counterexample to “always finds a decent arrangement” if decent means near the best fixed reserve. **Holding 15** bills 207,694 there at a one-minute warm-up and move price of one. The chooser pays **150,355 more**, and each of the three long windows pays **150,271 more**. Those 84 units separate their exact worst gaps; the large loss they share matters more. On the recorded week alone the chooser’s worst gap is just 0.94%. A week’s good result is not a bound.

The other comparison keeps the shape **and host** the same. On the 91-minute sawtooth with ten minutes of warm-up and a move price of 16, the 60-minute window costs the equivalent of **64.932 percentage points** of the best fixed bill more than the chooser. The largest such losses for 240 and 1,440 minutes are 37.094 points on the slow square and 33.985 on the upward step. No one window substitutes for the chooser *point by point*. No single window was picked from the data and then presented as an unattended default.

Eleven shadow pools does not mean eleven time scales: there are **five station pools and six lookback pools**. A one-window policy needs the five station histories but not the six-way daily contest; holding the reserve requires neither. The replay shares those histories to score the arms, not to give a single-window decision information from other windows. This is a result about **time**. In the [eight-slot demo](notice.md#from-a-forecast-to-eight-service-slots), a split by **job class** preserves a distinction the total cannot see. Keeping that distinction useful does not require six lengths of time.
