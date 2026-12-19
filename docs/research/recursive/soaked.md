# What if the queue is never empty?

**The spare-setting chooser loses its advantage when none of its choices can change the worker count.** That happens even with the original clearance rule. Changing the rule to honor an external range is not necessary to produce the tie.

```sh
cargo run --locked --offline --release --example flux -- --soaked
```

The [replay](../../../examples/flux/soaked.rs) uses the same 10,080 minutes of [prepared Google arrivals](replay.md#the-data) in every arm. It distinguishes three things: the signal that sets headcount, the price of a job waiting, and the obligation at the end of the observation. A sprint can finish every job it accepted without retiring a single worker. A continuously busy pool can stay within its grant by refusing incoming work; that does not count as finishing it.

## When five choices become one

The command prints the original finite [chooser](unattended.md), starting station and hindsight-best station beside two continuous hosts. Both open hosts inherit 300 waiting jobs and eight ready workers, can hold ten workers and can admit up to 300 jobs before each minute’s service. They see identical offers. Jobs that do not fit are refused at 60 worker-minutes each. Every held worker and every admitted job still waiting costs one per minute; each worker started or stopped costs the indicated move price. There is no terminal drain or retirement. Waiting work remains at the end and is reported, not silently counted as service. These numbers are supplied host conditions, not estimates from the trace.

- **Clearance under a cap:** use the original two-minute horizon. Even the *smallest* queue under this grant needs at least ten workers at that horizon. Every spare setting therefore commands ten, every minute, irrespective of the chooser.
- **External range:** the host grants 9–10 workers for the next hour if the last completed hour offered at least 900 jobs, otherwise 6–8. It starts at 6–8. The local rule keeps its present size when legal, moves up to the lower bound if needed, and retains at most the station’s spare allowance above that bound. Even the smallest allowance (seven workers) spans the whole range. All five station choices therefore make the same move from the same state. This remains true if the choice changes on every tick. It does **not** mean every possible staffing policy ties.

The command prints, for every readiness and move price, the finite chooser's bill beside its starting station and the hindsight-best station, and each open host's cheapest and dearest station:

```text run=1 from="Recorded minute arrivals"
Recorded minute arrivals; open arms start with 300 jobs and 8 ready workers, cap 10, buffer 300, shed price 60. No terminal drain or retirement.
After day one. Original: chooser / starting station / hindsight best. Open: cheapest vs dearest of five stations under clearance and external range; identical paths make shadow selection irrelevant.
warm move | original (finite) | open clearance min/max | open range min/max
   0    0 | 199938 202019 199953 | (5120896, 5120896) | (5997901, 5997901)
   0    1 | 204482 205911 205911 | (5120896, 5120896) | (5997953, 5997953)
   0    4 | 217337 217587 217587 | (5120896, 5120896) | (5998109, 5998109)
   0   16 | 243410 264291 244307 | (5120896, 5120896) | (5998733, 5998733)
   1    0 | 209287 208930 208930 | (5120896, 5120896) | (5999497, 5999497)
   1    1 | 213831 213380 213380 | (5120896, 5120896) | (5999549, 5999549)
   1    4 | 224804 226730 226730 | (5120896, 5120896) | (5999705, 5999705)
   1   16 | 249792 280130 250627 | (5120896, 5120896) | (6000329, 6000329)
   3    0 | 224087 226581 226581 | (5120896, 5120896) | (6002711, 6002711)
   3    1 | 227339 231985 230006 | (5120896, 5120896) | (6002763, 6002763)
   3    4 | 235162 248197 237395 | (5120896, 5120896) | (6002919, 6002919)
   3   16 | 265639 313045 265398 | (5120896, 5120896) | (6003543, 6003543)
  10    0 | 262111 296966 260453 | (5120896, 5120896) | (6013862, 6013862)
  10    1 | 264668 304582 262557 | (5120896, 5120896) | (6013914, 6013914)
  10    4 | 268782 327430 268746 | (5120896, 5120896) | (6014070, 6014070)
  10   16 | 296274 418822 293502 | (5120896, 5120896) | (6014694, 6014694)
```

With readiness three minutes and move price four the original chooser bills well below its starting station. In both open hosts every row's cheapest station bills exactly what its dearest does: all five stations tie under capped clearance and under the external range, at all 16 combinations of readiness and price. Compare methods *within* each contract: the finite host must complete the week’s jobs; the open hosts price refusals and leave work waiting. Their totals are not interchangeable scores. A spare chooser’s prediction or polling cost would be extra even when its choice makes no difference.

## How far is each open host from the oracle?

The same command prints the oracle: the [exact minimum for a short window and bounds for the week](../../../examples/flux/oracle/open.rs). Both use the model the open arms run:

- **Start:** 300 waiting jobs and eight ready workers.
- **Feasible headcounts:** each minute, any headcount from 0 to 10 on the capped host, or the current hourly grant on the ranged host.
- **Bill:** rent, the queue left after service, the move price per worker started or stopped, and 60 per refusal.
- **Horizon:** the week is billed over days two to seven; the short control below bills its only minute. Neither drains the final queue.

This is not the [`--sessions`](../../../examples/flux/sessions.rs) comparator, which serves every job without preemption and bills day two plus a drain. Nor is it [`readiness`](../../../examples/readiness.rs), which closes only when nothing is held and the queue is empty.

**Certificate.** Let the reference plan hold the top of the allowed range every minute. The replay asserts that its queue never empties, so every ready worker it has serves. No feasible plan has more ready workers in any minute, because a worker ready at minute *t* was held throughout the preceding warm-up. Every plan therefore serves at most as many jobs as the reference in each minute. Admission and refusal are monotone in the queue, so by induction no plan has a shorter queue or fewer refusals.

A worker still warming can add rent without serving a job. In one minute with no arrivals, a three-minute warm-up and free moves, holding eight or ten workers serves eight and leaves 292 waiting. Eight costs 300, the exact minimum; ten costs 302.

Compare **rent plus waiting** instead. A plan starts service with at least as many queued jobs as the reference, so its queue after service is larger by at least the difference in jobs served. It rents at least one worker for each job it serves. Adding the two inequalities gives a floor: the reference's served count plus its waiting bill. Thus any plan costs at least the reference bill less two corrections:

- the reference's warming worker-minutes, rented before those workers can serve;
- the move price times the reference's moves beyond the fewest moves any feasible plan can make.

On the capped host after day one, both corrections are zero, so the reference is the exact minimum. On the ranged host the corrections leave an interval.

The same command prints the worked minute and both comparisons for every readiness and move price:

```text run=1 from="One capped minute"
One capped minute without arrivals, three-minute warm-up, free moves: 300, exact. Holding eight or ten serves eight; the extra two only add rent.
Per-minute oracle on the same start, actions, bills and horizon. Capped host: 0..=10; ranged host: the hourly grant.
warm move | capped oracle | clearance regret | ranged oracle | range-arm regret
   0    0 | 5120896, exact | 0 | 5749639, exact | 248262..=248262
   0    1 | 5120896, exact | 0 | at least 5749691; a schedule pays 5749743 | 248210..=248262
   0    4 | 5120896, exact | 0 | at least 5749847; a schedule pays 5750055 | 248054..=248262
   0   16 | 5120896, exact | 0 | at least 5750471; a schedule pays 5751303 | 247430..=248262
   1    0 | 5120896, exact | 0 | at least 5752803; a schedule pays 5752855 | 246642..=246694
   1    1 | 5120896, exact | 0 | at least 5752855; a schedule pays 5752959 | 246590..=246694
   1    4 | 5120896, exact | 0 | at least 5753011; a schedule pays 5753271 | 246434..=246694
   1   16 | 5120896, exact | 0 | at least 5753635; a schedule pays 5754519 | 245810..=246694
   3    0 | 5120896, exact | 0 | at least 5759187; a schedule pays 5759343 | 243368..=243524
   3    1 | 5120896, exact | 0 | at least 5759239; a schedule pays 5759447 | 243316..=243524
   3    4 | 5120896, exact | 0 | at least 5759395; a schedule pays 5759759 | 243160..=243524
   3   16 | 5120896, exact | 0 | at least 5760019; a schedule pays 5761007 | 242536..=243524
  10    0 | 5120896, exact | 0 | at least 5781164; a schedule pays 5781684 | 232178..=232698
  10    1 | 5120896, exact | 0 | at least 5781216; a schedule pays 5781788 | 232126..=232698
  10    4 | 5120896, exact | 0 | at least 5781372; a schedule pays 5782100 | 231970..=232698
  10   16 | 5120896, exact | 0 | at least 5781996; a schedule pays 5783348 | 231346..=232698
```

At every readiness and price the capped minimum is exact and capped clearance attains it. On the ranged host the minimum is exact only with readiness and price both zero; elsewhere the bounds leave an interval, and the range arm's miss is printed as that interval. The arm keeps its present size whenever that is legal, while the reference rises to each upper grant. Every [fixed request above the grant](#what-still-changes-service) also holds the upper grant from day two on, and those requests bill exactly what the reference schedule pays at the same readiness and price.

`cargo test --release --features experimental --example flux oracle` compares the short-window solver with every feasible five-minute plan on both hosts: readiness 0, 1 and 3, billing from minute 0 or 2, zero or bursty arrivals, and every move price. Each minimum matches exactly. For the week, coincident bounds prove the minimum; distinct bounds do not.

## What did closing for an hour buy?

After day one, take the **first completed hour whose submissions fell** relative to its predecessor. The event is selected without knowing the next hour. At the end of that hour two copies start from the same queue and workers. One keeps serving at the host’s upper grant. The other closes for one hour and rebuilds under that same grant. Both continue for one more hour after reopening; neither drains or pays a made-up exit fee. Readiness is three minutes. The inventory check is `starting queue + offered = served + refused + ending queue`.

```text run=1 from="Contraction then rebound"
Contraction then rebound: hourly arrivals [999, 915, 1282]. At minute 1620, after observing the decline, close for 60 minutes or keep running. Score those 60 minutes and 60 after reopening, warm-up 3, start/stop price 4 each.
policy | rent growth shrink wait refusals total | served shed | queue start/end/min | last workers
running | 1200 0 0 34654 60300 96154 | 1200 1005 | 290/290/256 | 10
retire/rebuild | 600 40 40 35288 98100 134068 | 570 1635 | 290/290/256 | 10
```

Taking the two rows' differences, closing saves 600 worker-minutes of rent. It costs 80 in teardown and restart, 634 in extra waiting and 630 more refusals. Even at a refusal price of zero its bill is $600-80-634=-114$, that is 114 higher, at these rent, move and wait prices. Equal ending queues would hide the service loss. This is one recorded turn under modeled service, not an argument that a quiet service must never close.

## Can branches still save rent by following their queues?

`flux -- --soaked` compares four recorded job classes, one job per ready worker per minute. Each branch inherits 300 worker-ticks of work and refuses new work beyond that buffer. Warm-up is three ticks. Both controllers receive the same grant. The fixed controller always asks for the same number; it does not always receive it. A fixed competitor must wait no more than the follower, and in open service must also refuse no more and finish with no more work outstanding.

For a byte-workload control, run the same comparison on generated text:

```sh
cargo run --locked --offline --release --example follow -- --soaked
```

```text run=1 from="Supplied starting stock"
Supplied starting stock: 300 worker-ticks per branch; 4 branches at 1 work units per worker-tick.
Warm-up 3; 1 work units per ready worker. Follow vs cheapest fixed, finite worker-ticks: 181192 vs Some(241968).
Follow vs matched fixed, open worker-ticks: 84960 vs Some(84960); follower served 84813, refused 65829, left 889. Fixed request clipped to same grant.
Classes/together/matched, same four class arrivals. Finite paid/wait vs open paid/wait/served/refused/left/moved. Fixed 24 asks for the upper grant when open.
fixed strict: 241968/334183 vs 89280/9171543/89046/61595/890/156
fixed width 4: 241968/251935 vs 89280/9190364/87853/62791/887/116
follow strict: 181192/391573 vs 84960/9249969/84813/65829/889/98
follow width 4: 174004/360716 vs 84960/9130984/82534/68110/887/58
```

The rent advantage disappears in open service. Placement still matters: at a fixed request of 24, widening the allowed class cut from strict to four reduces finite waiting but increases open waiting. Both open fixed arms pay the same rent; the wider cut serves $89{,}046-87{,}853=1{,}193$ fewer jobs and moves fewer workers. Under the following policy the wider cut reduces open waiting but refuses $68{,}110-65{,}829=2{,}281$ more jobs. These are not wins at equal service.

`cargo run --locked --offline --release --example matched -- --soaked` searches fixed sizes and divisions. A follower that saves rent on the [finite, draining replay](matched.md#the-carried-rule) does not save it here: each open-service whole-week pair pays the same rent. Yesterday’s pair meets the service comparison on only five of six next days at each open warm-up. A lower bill on the sixth day is not a saving at matched service.

```text run=3 from="Supplied starting stock"
Supplied starting stock: 300 worker-ticks per branch; 4 branches at 1 work units per worker-tick.
Width chosen by least waiting, narrowest on ties. Fixed size and division chosen by least rent at no more waiting; in open service also no more refused or remaining. Each daily trial starts under its host's own entry contract. No matching rival is not a win.
finite warm 0: whole week (follower rent, fixed rent, service matched) Some((193825, 947520, true))
  kept from previous day: rent [167610, 652320], 6/6 priced and 3/6 matched on the judged day
open warm 0: whole week (follower rent, fixed rent, service matched) Some((84960, 84960, true))
  kept from previous day: rent [72900, 72120], 6/6 priced and 5/6 matched on the judged day
finite warm 1: whole week (follower rent, fixed rent, service matched) Some((178841, 262106, true))
  kept from previous day: rent [154969, 221891], 6/6 priced and 1/6 matched on the judged day
open warm 1: whole week (follower rent, fixed rent, service matched) Some((84960, 84960, true))
  kept from previous day: rent [72900, 72120], 6/6 priced and 5/6 matched on the judged day
finite warm 3: whole week (follower rent, fixed rent, service matched) Some((174004, 231886, true))
  kept from previous day: rent [151166, 193715], 6/6 priced and 3/6 matched on the judged day
open warm 3: whole week (follower rent, fixed rent, service matched) Some((84960, 84960, true))
  kept from previous day: rent [72900, 72120], 6/6 priced and 5/6 matched on the judged day
finite warm 10: whole week (follower rent, fixed rent, service matched) Some((172440, 211953, true))
  kept from previous day: rent [151172, 177384], 6/6 priced and 3/6 matched on the judged day
open warm 10: whole week (follower rent, fixed rent, service matched) Some((84960, 84960, true))
  kept from previous day: rent [72900, 72900], 6/6 priced and 5/6 matched on the judged day
```

## What survived choosing settings on yesterday’s work?

For the recorded day-ahead comparison, prepare `trace` under `target/replay` with [corpus](../../README.md#replay-recordings) and run `cargo run --locked --offline --release --example day_ahead -- --soaked target/replay/trace/submits.tsv`. Omit the path for generated counts. For the carried-pool version run `cargo run --locked --offline --release --example restraint -- --soaked`. Both run eleven streams, four warm-ups and six next-day evaluations. Each finite arm retains its original initial and terminal obligations. The open arms inherit **100,801** queued jobs so even the thinnest stream cannot run dry in a week at the common ten-worker ceiling. This is a stress test, not a measured starting backlog. The parent sets the next hour's range from the last whole-stream hour, even for a thin child. The original horizons cannot change the externally requested headcount. Spare widths beyond the maximum range width give the same headcount as that width.

At unit waiting price and zero movement price, yesterday’s cheapest held setting attains today’s minimum in only some finite `day_ahead` cases, and in every open case:

```text
Supplied starting stock: 100801 queued jobs per stream, not observed arrivals.
All 11 streams and four warm-ups. Score yesterday's best held setting on today's row against the cheapest held setting today. This scores choices on independently carried paths, not a trajectory that switches settings. In the open host all five horizons agree because the host request replaces ceil(queue/horizon).
finite move price 0: yesterday 2401878, least held 2374670, exact in 168/264; largest daily excess 2187
open move price 0: yesterday 26541489779, least held 26541489779, exact in 264/264; largest daily excess 0
```

For `restraint` the finite count falls as movement price rises from zero to 16; the open count stays at every case at all four prices:

```text run=5 from="Supplied starting stock"
Supplied starting stock: 100801 queued jobs per stream, not observed arrivals.
All 11 streams and four warm-ups. Score yesterday's best held setting on today's row against the cheapest held setting today. This scores choices on independently carried paths, not a trajectory that switches settings. In the open host all five horizons agree because the host request replaces ceil(queue/horizon).
finite move price 0: yesterday 2357226, least held 2325691, exact in 173/264; largest daily excess 2332
open move price 0: yesterday 26541489779, least held 26541489779, exact in 264/264; largest daily excess 0
finite move price 1: yesterday 2642702, least held 2603427, exact in 151/264; largest daily excess 3215
open move price 1: yesterday 26541492067, least held 26541492067, exact in 264/264; largest daily excess 0
finite move price 4: yesterday 2809360, least held 2761211, exact in 134/264; largest daily excess 4220
open move price 4: yesterday 26541498931, least held 26541498931, exact in 264/264; largest daily excess 0
finite move price 16: yesterday 3061979, least held 2965498, exact in 131/264; largest daily excess 11982
open move price 16: yesterday 26541526387, least held 26541526387, exact in 264/264; largest daily excess 0
```

This scores a choice on the held policies’ trajectories, not a switch between their states. Large common waiting bills make percentages misleading; the printed largest absolute open miss is zero.

## Can a limit on growth or shrinking still win?

If every permitted next pool size covers the target, a service-only score cannot separate those limits. Ceiling ties do not identify a preferred ratio.

`cargo run --locked --offline --release --example restraint -- --soaked-pairs` crosses ten growth limits with ten release limits. On the finite trace none of the four golden/plastic pairs is cheapest with yesterday’s band in the 16 price/readiness cases. On the narrow open range **all 100 pairs tie in all 16 cases**, with yesterday’s band or the best whole-week band. The original ordering does not reverse; it disappears.

```text run=6 from="Supplied starting stock"
Supplied starting stock: 100801 queued jobs per stream, not observed arrivals.
100 pairs of growth and release limits. For each pair score yesterday's cheapest held band today, as in --picked. Also score whole-week hindsight bands. Count ties as ties.
finite picked warm 0 price 0: min 130327, 1 least; none 130327, PP 171976, PG 171997, GP 158770, GG 155935
open picked warm 0 price 0: min 874326541, 100 least; none 874326541, PP 874326541, PG 874326541, GP 874326541, GG 874326541
open whole warm 0 price 0: min 1019969095, 100 least; none 1019969095, PP 1019969095, PG 1019969095, GP 1019969095, GG 1019969095
finite picked warm 0 price 1: min 198760, 1 least; none 202137, PP 203043, PG 203125, GP 200920, GG 199210
open picked warm 0 price 1: min 874326593, 100 least; none 874326593, PP 874326593, PG 874326593, GP 874326593, GG 874326593
open whole warm 0 price 1: min 1019969153, 100 least; none 1019969153, PP 1019969153, PG 1019969153, GP 1019969153, GG 1019969153
finite picked warm 0 price 4: min 217390, 1 least; none 217652, PP 218152, PG 218384, GP 217699, GG 217622
open picked warm 0 price 4: min 874326749, 100 least; none 874326749, PP 874326749, PG 874326749, GP 874326749, GG 874326749
open whole warm 0 price 4: min 1019969327, 100 least; none 1019969327, PP 1019969327, PG 1019969327, GP 1019969327, GG 1019969327
finite picked warm 0 price 16: min 242474, 1 least; none 248383, PP 242920, PG 242883, GP 243840, GG 244426
open picked warm 0 price 16: min 874327373, 100 least; none 874327373, PP 874327373, PG 874327373, GP 874327373, GG 874327373
open whole warm 0 price 16: min 1019970023, 100 least; none 1019970023, PP 1019970023, PG 1019970023, GP 1019970023, GG 1019970023
finite picked warm 1 price 0: min 200952, 1 least; none 202061, PP 209715, PG 209823, GP 207732, GG 206999
open picked warm 1 price 0: min 874328137, 100 least; none 874328137, PP 874328137, PG 874328137, GP 874328137, GG 874328137
open whole warm 1 price 0: min 1019970874, 100 least; none 1019970874, PP 1019970874, PG 1019970874, GP 1019970874, GG 1019970874
finite picked warm 1 price 1: min 213332, 2 least; none 213371, PP 215562, PG 215544, GP 213692, GG 213956
open picked warm 1 price 1: min 874328189, 100 least; none 874328189, PP 874328189, PG 874328189, GP 874328189, GG 874328189
open whole warm 1 price 1: min 1019970932, 100 least; none 1019970932, PP 1019970932, PG 1019970932, GP 1019970932, GG 1019970932
finite picked warm 1 price 4: min 224342, 4 least; none 224490, PP 225692, PG 225614, GP 224554, GG 224414
open picked warm 1 price 4: min 874328345, 100 least; none 874328345, PP 874328345, PG 874328345, GP 874328345, GG 874328345
open whole warm 1 price 4: min 1019971106, 100 least; none 1019971106, PP 1019971106, PG 1019971106, GP 1019971106, GG 1019971106
finite picked warm 1 price 16: min 251790, 1 least; none 253281, PP 255191, PG 255140, GP 254815, GG 254783
open picked warm 1 price 16: min 874328969, 100 least; none 874328969, PP 874328969, PG 874328969, GP 874328969, GG 874328969
open whole warm 1 price 16: min 1019971802, 100 least; none 1019971802, PP 1019971802, PG 1019971802, GP 1019971802, GG 1019971802
finite picked warm 3 price 0: min 224220, 2 least; none 224221, PP 226678, PG 226334, GP 224964, GG 224434
open picked warm 3 price 0: min 874331351, 100 least; none 874331351, PP 874331351, PG 874331351, GP 874331351, GG 874331351
open whole warm 3 price 0: min 1019974454, 100 least; none 1019974454, PP 1019974454, PG 1019974454, GP 1019974454, GG 1019974454
finite picked warm 3 price 1: min 227940, 1 least; none 228730, PP 229933, PG 229162, GP 228929, GG 228801
open picked warm 3 price 1: min 874331403, 100 least; none 874331403, PP 874331403, PG 874331403, GP 874331403, GG 874331403
open whole warm 3 price 1: min 1019974512, 100 least; none 1019974512, PP 1019974512, PG 1019974512, GP 1019974512, GG 1019974512
finite picked warm 3 price 4: min 237678, 1 least; none 238167, PP 238947, PG 238712, GP 237823, GG 238138
open picked warm 3 price 4: min 874331559, 100 least; none 874331559, PP 874331559, PG 874331559, GP 874331559, GG 874331559
open whole warm 3 price 4: min 1019974686, 100 least; none 1019974686, PP 1019974686, PG 1019974686, GP 1019974686, GG 1019974686
finite picked warm 3 price 16: min 261729, 1 least; none 264837, PP 264742, PG 264742, GP 264837, GG 264837
open picked warm 3 price 16: min 874332183, 100 least; none 874332183, PP 874332183, PG 874332183, GP 874332183, GG 874332183
open whole warm 3 price 16: min 1019975382, 100 least; none 1019975382, PP 1019975382, PG 1019975382, GP 1019975382, GG 1019975382
finite picked warm 10 price 0: min 260915, 1 least; none 261234, PP 261805, PG 262206, GP 262356, GG 261164
open picked warm 10 price 0: min 874342502, 100 least; none 874342502, PP 874342502, PG 874342502, GP 874342502, GG 874342502
open whole warm 10 price 0: min 1019986890, 100 least; none 1019986890, PP 1019986890, PG 1019986890, GP 1019986890, GG 1019986890
finite picked warm 10 price 1: min 262758, 1 least; none 264594, PP 263529, PG 263520, GP 263416, GG 264502
open picked warm 10 price 1: min 874342554, 100 least; none 874342554, PP 874342554, PG 874342554, GP 874342554, GG 874342554
open whole warm 10 price 1: min 1019986948, 100 least; none 1019986948, PP 1019986948, PG 1019986948, GP 1019986948, GG 1019986948
finite picked warm 10 price 4: min 266469, 1 least; none 269190, PP 267558, PG 266502, GP 266472, GG 269042
open picked warm 10 price 4: min 874342710, 100 least; none 874342710, PP 874342710, PG 874342710, GP 874342710, GG 874342710
open whole warm 10 price 4: min 1019987122, 100 least; none 1019987122, PP 1019987122, PG 1019987122, GP 1019987122, GG 1019987122
finite picked warm 10 price 16: min 267824, 1 least; none 279216, PP 279718, PG 279718, GP 279830, GG 279830
open picked warm 10 price 16: min 874343334, 100 least; none 874343334, PP 874343334, PG 874343334, GP 874343334, GG 874343334
open whole warm 10 price 16: min 1019987818, 100 least; none 1019987818, PP 1019987818, PG 1019987818, GP 1019987818, GG 1019987818
```

### Do independently learned limits settle between plastic and golden?

Counting the growth minutes whose chosen limit falls between the two roots measures occupancy, not what either limit costs. Two different limits can produce the same whole-worker command. If they do so at every tick from the same initial state on the same arrivals, the queues and service bills remain equal by induction. That is what the narrow-grant comparison above checks; it does not show where freely learned limits settle. To choose a setting, compare the service and cost of the commands it actually changes.

For the same check on an announced unit price rather than a worker count, [group the settings by their local replies](posted-price.md#what-does-a-station-change).

## What still changes service?

`flux -- --soaked` checks every candidate command on the reached open states: five spares and 25 pairs of growth/shrink limits at each minute. With a common initial state, every candidate gives the same next headcount on the narrow range. This covers even a chooser that switches settings every tick. A different clock, memory or shadow price can still change the cost of *deciding*. It cannot change service by choosing among identical commands.

```text run=1 from="Checked"
Checked 1260000 candidate commands on reached open states. Finite vs open service advantage before lookup fees:
  Single, reversed, staged or repeated station changes: finite switches can cost or save; open stitched excess 0 for every sequence.
  Restrained reviews and adaptive memory: 8/96 finite past-only plans beat hold before switch fees; open 0 beat hold, all tie.
  Daily spare / release choice: cheaper in 11/16 and 13/16 finite cases; 0/16 in either open comparison.
  Random plans, wrong shadow prices and bin lengths can still change requests and decision work; no station request changes open service.
```

Run `cargo run --locked --offline --release --example flux -- --soaked-flows` for three choices not covered by that equality:

| Decision | Finite result | Open result |
|---|---|---|
| Delay release of arrivals in a lull (readiness 3, move price 4) | Immediate release costs least; every staged release costs more. | Immediate release still costs least. The staged policies end with jobs **outside** the service queue; fewer refusals do not mean more completions. |
| Set the request once from day one (same prices) | The peak-hour request costs more than the chooser. | All six fixed requests exceed the upper grant. They cost less than the chooser, exactly what the oracle's schedule pays. A constant request is not a constant workforce when the grant changes. |
| Minimize changes of speed in the first eight minutes | The least bill and the least jerk come from different schedules. | Holding, the chooser and both optima cost the same with jerk zero. Over days 2–7 the smoothing rule still differs, with a higher bill and more jerk than holding. The eight-minute optimum is not a whole-week optimum. |

Lull release at readiness 3 and move price 4, by the span over which a lull's arrivals are staged (0 releases at once):

```text run=7 from="Lull release:" rows=0,11,27,43,59,75
Lull release: span/warm/move; finite (drained) and open (week cutoff) total; open served/refused/inside/outside. Waiting outside is charged every tick in both hosts.
0 3 4 | 286391 6924606 | 84873 65466 292 0
1 3 4 | 1778639 8222393 | 84873 65244 292 222
4 3 4 | 1793909 8251508 | 84873 65244 292 222
16 3 4 | 1802997 8365642 | 84873 65244 292 222
64 3 4 | 2234780 8830101 | 84873 65244 292 222
```

Requests set once from day one, at the same prices:

```text run=7 from="Six fixed requests" rows=0,71-77
Six fixed requests from day one: [59, 74, 25, 31, 14, 18]. Subsequent requests are clipped to the common service grant. Finite / open bill, with the actual finite chooser and the open station-equivalent command.
warm 3 move 4: chooser 235162/6002919
  peak minute: 510361/5759759
  minute +25%: 639645/5759759
  peak hour: 282620/5759759
  hour +25%: 289667/5759759
  day mean: 67622240/5759759
  mean +25%: 1477627/5759759
```

Smoothing, finite and under the external range:

```text run=7 from="recorded, day two opening"
recorded, day two opening (8 ticks)      bill    move    ramp    jerk   missed   queue
  hold                  135       0       0       0        0       0
  follow                130      40      64     105        0       0
  smooth 1/2            125      16      23      33        0       0
  unattended            135       0       0       0        0       0
  least bill            112      10      18      29        0       0
  least movement        135       0       0       0        0       0
  least jerk            135       0       0       0        0       0
  throttle movement +0 (optimal), jerk +0 (optimal)
  least feasible bill but not least jerk: [least bill]
  external range: bill    move    ramp    jerk   missed   queue
  hold                 4788       0       0       0        0     286
  follow               5398       2       4       8        0     292
  smooth 1/2           5093       1       2       4        0     289
  unattended           4788       0       0       0        0     286
  least bill           4788       0       0       0        0     286
  least movement       4788       0       0       0        0     286
  least jerk           4788       0       0       0        0     286
recorded, days 2–7 (no exact search) (8640 ticks)      bill    move    ramp    jerk   missed   queue
  hold              5589437       0       0       0  2670147      47
  follow             202452   72125  126012  229894        0       0
  smooth 1/2         191261   30162   42544   70227        0       0
  unattended         204469    5141    8468   15462        0       3
  lowest bill among feasible tested controls: smooth 1/2; jerk 70227 vs least observed 15462 (not an exact bound)
  external range: bill    move    ramp    jerk   missed   queue
  hold              5998853      52     104     208        0     292
  follow            6566937     158     316     632        0     294
  smooth 1/2        6283464     105     158     316        0     293
  unattended        5998853      52     104     208        0     292
```
