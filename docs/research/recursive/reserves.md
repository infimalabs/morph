# Which reserve would you choose from yesterday’s arrivals?

On the Helios recording, choosing a reserve from yesterday’s arrivals beats the unattended lookback rule **when only the daily rule may go below seven**. Give both rules the same wider menu and the lookback rule pays less. On Google the lookback rule pays less on both matched menus. These are service bills, not a recommendation for a new pool.

```sh
cargo run --locked --offline --release --example flux -- --reserves
```

A reserve is the most spare capacity the pool may **keep**, not a target headcount. Zero spare still serves the queue. Widening the reserve permits idle workers to stay after demand falls; it does not start idle workers ahead of demand.

At the same hour, two pools with identical histories can face a burst or another quiet minute. The clock alone cannot tell which. To test whether the hour helps predict demand, shift the arrival pattern while holding starting capacity fixed. Starting one pool cold would also change what it pays to respond.

To compare the same rules on your queue, pass a local file: `flux --reserves PATH` for the service bills or `flux --reserves time PATH` for the paired CPU comparison. Use those arguments after `--` in the Cargo command above. With a path, only that recording is scored.

For a wider or narrower service comparison, pass `flux --reserves --range 0-96 PATH`. Both wide selectors and the hindsight fixed search use that inclusive integer range. The five-station and other control rows do not change. Day one still uses reserve 15; if 15 is outside the range, the lookback shadows that must choose a station before seeing any arrivals start at the nearest candidate. An **edge hit** means the selected fixed reserve equals a bound of the supplied range, not that a better reserve exists outside it. The plain replay prints no edge diagnostics.

The [NASA July replay](nasa/july.md) selects one fixed reserve on the first week and scores it beside the historical five-station lookback, wide daily and wide lookback on the second.

Write one nonnegative whole arrival count per consecutive minute; lines starting with `#` are comments. Write `0` for an observed idle minute, not for a missing observation. The first 1,440 minutes are day one; at least one later minute is required. A partial final day is scored as supplied, then the pool drains. Total arrivals must fit in `u64`. These are modeled bills for one job per ready worker per minute, not measured service latency.

## What the two rules know

Both rules hold the reserve at 15 on day one. From day two, the [unattended chooser](unattended.md#what-runs) follows the lookback whose simulated pool has cost least over completed days. That lookback can select a different reserve each minute. The daily rule makes one choice in the morning: it tries each candidate on yesterday’s arrivals from the pool it actually had **yesterday morning**, including waiting jobs and workers still warming. It scores that day without a separate drain, picks the smaller reserve on a tie, and applies the choice to the pool it has **this morning**. Neither live pool resets at midnight.

Compare the rules first on the same five allowances (7, 10, 15, 20 and 24), then on every integer from 0 through 24. The daily rule on 7 through 24 separates filling gaps between the five allowances from permitting a reserve below seven. Unlike a [fixed station chosen after the week](unattended.md#result), both rules choose before the arrivals they are scored on.

### Can a restart forget a losing reserve?

**An empty live pool and a full day of silence are not enough.** The lookback rule compares simulated pools (shadows). A reserve that lost all day can win the next minute because its simulation kept workers ready.

Try reserves 0 and 32, immediate starts and a move price of one. Start with `32, 12` arrivals or `39, 8`, then 2,878 zeros. At the start of day three the live pool, reserve zero and all six lookback pools are empty. The one-minute rule leads with a cumulative bill of 120 against 134 for each other rule. More idle days change none of this. Now send 12 jobs, then zero:

| Opening | Workers in the 32 shadow | Bills for 12 jobs (0 vs 32) | Next reserve | Next live headcount | Jobs still waiting |
| --- | ---: | ---: | ---: | ---: | ---: |
| `32, 12` | 16 | 18 vs 16 | 32 | 6 | 0 |
| `39, 8` | 20 | 18 vs 20 | 0 | 3 | 3 |

The live pool starts six workers in either case. Six starts, six rents and six waiting jobs cost 18. Only **after** that bill does the first run choose to keep all six. The idle shadow supplies the comparison, not workers for the live pool.

**Even the cumulative bills can agree on the retained side.** Take zero delay and move price, reserves $0,M$ with $M=2^{19}$. For each byte $i$ set $v=M/2+256i+(255-i)$ and $h=2(M-v)$. Send $2h,2v-h$ jobs and the same quiet tail. Both shadows pay $2h$ then $2v$. Since $v<h<2v$, the high one keeps $h$ workers; the low one has $v$ jobs left. Through the quiet tail the high one pays $h$ per minute and never wins. All six rules follow the low one.

Its remaining bills are $v,\lfloor v/2\rfloor,\ldots$, totaling $2v-9$: each set bit $2^k$ contributes $2^{k+1}-1$, and $v$ contains a byte, its complement and one higher bit. Thus all six totals and every surviving cumulative entry for reserve zero equal $2h+4v-9=4M-9$.

For any two high counts $a<b$, send $2(a-1),2,0$. Both can keep their workers since $a-1<a<b<2(a-1)$. All three first bills equal $2(a-1)$, so reserve zero wins the tie. The low pool has $a-1$ jobs left. On the second minute it pays $a+1$ against $a$ or $b$, which differ by at least 510. The one-minute rule picks high only for $a$. The third headcounts are $a/2+1$ and $\lceil a/4\rceil$. Send **one** job instead of two and low costs $a$, winning both comparisons.

All 256 histories require distinct messages. That is at least **eight more bits** in a fixed-width checkpoint given only the common clock, last day of arrivals, current reserve, live and rule pools, winning rule, rule totals and low shadow with its bill buffer. Earlier arrivals or a separate accounting log could carry those bits. This is a lower bound for restarting the selector on this family, not for running one pool from supplied commands.

Replay both cases: `cargo test --locked --offline --release --example flux losing_reserve`.

### How long can the restart ignore those workers?

For the same 256 histories, **one more reserve choice needs no extra bits**. With $x$ new jobs, zero reserve pays $x$; the high reserve pays $\max(h,x)$ and loses ties. Asking for its **bill** instead takes all eight bits: even $x=0$ reveals $h$.

**At most 19 choices tell the whole story.** Bound arrivals by $B$ per minute. To reproduce the next $n\ge2$ reserve choices, keep

$$
\min(h,U_n),\qquad U_n=2B-\lceil B/2^{n-1}\rceil.
$$

For an indefinite run use $U_\infty=2B-1$ when $B>0$. With no arrivals all choices agree. Count distinct clipped values across the byte and round the base-two logarithm up for the exact fixed-width cost. This counts choices after new reports, not bills. The opening allowance is already known; choice $n$ first acts in minute $n+1$.

**Why clip?** With $q$ jobs waiting and $x$ new ones the low shadow pays $q+x$ and leaves $\lfloor(q+x)/2\rfloor$. Repeating $B$ maximizes this queue: after $t$ minutes it is $B-\lceil B/2^t\rceil$ by induction. So no low bill through minute $n$ exceeds $U_n$. If $h\ge U_n$, high keeps its $h$ ready workers, clears every arrival and pays $h$. Low wins even ties, minute by minute, including the quiet opening. Every window therefore selects low, even across midnight. Below the cut we know $h$ exactly, including the last day’s flat bills.

**Why no further?** Take $a<b$ with $a<U_n$. Repeat $c=\min(B,a)$ until $q+c>a$, then give just $a+1-q$ jobs that minute. The crossing comes by $n$ by the queue bound (by minute two if $B>a$). Neither high shadow ever queues. Low pays $a+1$, so only $a$ wins; one fewer job leaves a tie. The one-minute rule still leads. Give zero next: the live headcounts are $a/2+1$ versus $\lceil a/4\rceil$.

Indeed $a$ is even. No crossing is possible for $B\le a/2$. At the smallest possible cap $c=a/2+1$, the maximum bill first exceeds $a$ at minute **19**, since $2^{17}<c<2^{18}$ throughout the family. Larger caps can only shorten that wait. Thus no new distinction appears after 19, well before the next election.

For two choices the smallest separating cap is $2(a+1)/3$, integral here: **262,486** for the first pair and **348,846** for the last. At **200,000** the ceiling rises from 387,500 on minute five to 393,750 on minute six, crossing only 393,728. The checkpoint goes from zero extra bits to one. The `losing_reserve` replay checks the crossing, the one-job miss and the resulting commands.

## What the host pays

Each recording supplies one arrival count per minute. A ready worker serves one job per minute. From day two through each pool’s own drain, the bill adds rent for every worker held (including idle and warming workers), a charge for each job still waiting after service, and the move price for every worker started or stopped. Final retirement is not charged. The sixteen combinations of warm-up time and move price reuse the same recording; they are not sixteen independent weeks. Decision work is separate from this bill.

## Where the bill changes

```text run=1 from="Reserve matching: totals across all 16 cases"
Reserve matching: totals across all 16 cases
Trace | menu | selector | rent | waiting | starts | stops | bill | shadow steps
Google | five | lookback | 3040925 | 577423 | 27065 | 27024 | 3806943 | 1773904
Google | five | daily | 3072106 | 571839 | 26007 | 25943 | 3817396 | 691200
Google | 0-24 | lookback | 3033637 | 580023 | 27192 | 27149 | 3801033 | 4999184
Google | 0-24 | daily | 3061731 | 576571 | 25867 | 25793 | 3815873 | 3456000
Google | 7-24 | daily | 3061731 | 576571 | 25867 | 25793 | 3815873 | 2488320
Google | zero | held | 2769820 | 3385180 | 253572 | 253812 | 8818766 | 0
Helios | five | lookback | 1085281 | 10000 | 208 | 392 | 1098431 | 1773904
Helios | five | daily | 1172520 | 10572 | 228 | 412 | 1186452 | 691200
Helios | 0-24 | lookback | 382066 | 28994 | 5351 | 5631 | 439006 | 4999184
Helios | 0-24 | daily | 585138 | 27306 | 4685 | 4965 | 638006 | 3456000
Helios | 7-24 | daily | 1150920 | 10587 | 228 | 412 | 1164867 | 2488320
Helios | zero | held | 262984 | 276768 | 19100 | 19380 | 741772 | 0
```

Read down the three daily rows for each recording. Filling gaps among the five allowances lowers the daily bill on both recordings. Allowing reserves below seven leaves the Google service totals unchanged. On Helios it cuts rent enough to outweigh the extra waiting and moves. Always choosing zero costs less rent still, but gives back too much in waiting and moves.

The `shadow steps` column counts **logical candidate-minutes**: the daily rows price the exhaustive search, whether or not it runs to completion. This keeps them comparable with the frozen NASA study. It is neither rent nor measured CPU. Starts and stops are counts; each case prices its own moves *before* the bills are summed.

## What if the reserve never changes?

The same command tries every fixed reserve from 0 through 24. Each pool still follows the queue: only its **spare allowance** is fixed. All arms use 15 spare on day one, carry the resulting queue and workers into day two, and pay through drain without forced retirement. The report gives the cheapest reserve for each warm-up and move price (smaller reserve on a tie). Summing those sixteen minima lets hindsight pick a different reserve in each case; choosing one reserve for all sixteen is a separate comparison.

| Recording | Best fixed per case, summed | Best single reserve, summed | Lookback on 0–24 | Cases cheaper than per-case fixed |
|---|---:|---:|---:|---:|
| Google | 3,796,900 | 20 spare: 3,901,696 | 3,801,033 | 8 of 16 |
| Helios | 566,586 | 1 spare: 581,536 | 439,006 | 16 of 16 |

On Google the wide-menu lookback bills **0.11% more** than the per-case fixed reference but less than any single reserve across all cases. On Helios it bills **22.52% less** than the per-case reference. Restrict that same chooser to its original five allowances and it bills 1,098,431 on Helios, losing to the wide fixed reference in every case. The gain depends on which actions are available, not just how often they are chosen. These are modeled bills, not uniform improvements in waiting: the wide Helios lookback incurred 28,994 job-minutes of waiting versus 27,306 for the wide daily rule.

## Can the menu size itself?

The five allowances are the kernel's five cubic stations times a hand-set middle of 15, and the 0–24 and 0–96 menus have hand-set bounds. A **derived menu** measures its middle instead: the same five stations times the warm-up day's mean arrivals per minute, re-centred by the same ratios whenever the acting reserve sits at an end of its ladder. The [August replay](nasa/august.md) states the recipe, its two controls, the cost charged for extra shadows and the promotion rule. None depends on the scored August arrivals.

```sh
cargo run --locked --offline --release --example flux -- --derived-menus
```

```text run=2 from="NASA August 5–11, scored once totals | arm"
NASA August 5–11, scored once totals | arm | bill | waiting | online steps | discovery steps | charged
NASA August 5–11, scored once totals | derived | 8394918 | 1019374 | 2486218 | 12293633 | 8542716.51
NASA August 5–11, scored once totals | one-scale | 10182625 | 2672402 | 1520464 | 253440 | 10200364.04
NASA August 5–11, scored once totals | uniform | 8428968 | 1007200 | 2665332 | 14281258 | 8598433.90
NASA August 5–11, scored once totals | five lookback | 12093379 | 3982821 | 1773904 | 0 | 12111118.04
NASA August 5–11, scored once totals | fixed 76 | 10960431 | 347468 | 0 | 0 | 10960431.00
NASA August 5–11, scored once totals | wide lookback | 8419077 | 1085719 | 16610192 | 0 | 8585178.92
NASA August 5–11, scored once totals | wide daily | 9407357 | 1533220 | 13409280 | 0 | 9541449.80
August, derived charged strictly below fixed 76, five lookback, one-scale and uniform: holds
Promotion: none; the stock stations stay. Not undercut in August: none. Regressed on: Google.
```

On the untouched August week, the derived menu bills 30.58% less than the five allowances and 23.41% less than reserve 76. It bills 17.56% less than its own starting ladder held still. After charging 0.01 per shadow step, it undercuts the independently re-centred uniform policy by 0.65% (in 13 of 16 cases) and the 0–96 lookback by 0.49% (in 8 of 16 cases). The former is a whole-policy difference, not an isolated placement effect: at warm-up 10 and move price 0, cubic offers 7–162 over the week and uniform offers 7–173. The latter comparison is not a promotion criterion. The derived menu takes 15% of the wide menu's online shadow steps, but replays 12,293,633 discovery steps. Reach names reserves offered, not a reserve proved to win.

```text run=2 from="Google totals | arm"
Google totals | arm | bill | waiting | online steps | discovery steps | charged
Google totals | derived | 3828246 | 555789 | 2478511 | 1514152 | 3868172.63
Google totals | one-scale | 3808064 | 592611 | 1520464 | 253440 | 3825803.04
Google totals | uniform | 3824732 | 549559 | 2676850 | 1493502 | 3866435.52
Google totals | five lookback | 3806943 | 577423 | 1773904 | 0 | 3824682.04
Google non-regression, derived charged at most five lookback: fails
```

```text run=2 from="Helios totals | arm"
Helios totals | arm | bill | waiting | online steps | discovery steps | charged
Helios totals | derived | 373063 | 32365 | 1502531 | 1069685 | 398785.16
Helios totals | one-scale | 1095380 | 11917 | 1520464 | 253440 | 1113119.04
Helios totals | uniform | 383042 | 25090 | 1507897 | 1024189 | 408362.86
Helios totals | five lookback | 1098431 | 10000 | 1773904 | 0 | 1116170.04
Helios non-regression, derived charged at most five lookback: holds
```

The stock stations stay because of Google. There the derived menu bills 0.56% more than the five allowances and charges 1.14% more, against a zero margin. On Helios it bills 66.04% less. The July 8–14 rerun is retrospective, since that week shaped the question. There the derived menu bills 12,220,404, against 19,841,598 for the five allowances, 14,756,049 for reserve 76 and 13,055,009 for the 0–96 lookback.

**Retrospective: does interior placement matter on the same range?** Run `cargo run --locked --offline --release --example flux -- --matched-placement`. A separate frozen cubic driver sets both menus from completed arrivals; neither follower's choice can move the other's endpoints. Both use the same lookback selector and get the same integer endpoints and distinct action count each minute. One keeps the cubic interior; the other divides that integer span evenly, rounding nearest with ties up. This comparison is conditional on the cubic driver's path, not a search for an optimal range. The command charges the driver's online and discovery pool-steps at 0.01 each **once** to generate the shared schedule, and shows that common charge in each standalone total beside the follower's own selection costs. It neither reopens August as a holdout nor changes stock.

**Start full and step down instead?** On a separate [August 12–18 confirmation](nasa/grid.md#confirmation), starting with plastic powers up to the first day's peak avoided much of build-up's discovery work. Pruning saved only 20,156 net updates relative to keeping that dictionary live. Uniform spacing on the same live indices bought a lower service bill for the same work, and Google regressed against the five stations. Neither default changes.

**Can a moving menu reuse a reserve without replaying its history?** Run `cargo run --locked --offline --release --example flux -- --beam-menus`. Reserve index $k$ holds the nearest integer to $\rho^k$ for the plastic station $\rho$. The warm-up mean chooses the starting window of five indices; a winning end shifts it by two. Rounded indices with the same reserve share one shadow. Once opened, that shadow keeps advancing **even outside the acting window**. Returning costs no discovery because those intervening minutes have already been paid for online.

At 0.01 per shadow step the beam costs 3,847,884.99 against 3,868,172.63 for the build-up policy on Google, and 12,185,277.91 against 12,394,541.21 on NASA July 8–14. On Helios, build-up wins at **every nonnegative work price**: it has both a lower service bill (373,063 against 412,391) and fewer total shadow steps. On the retrospective August 5–11 panel, moving windows save 10,969,989 steps but add 52,744 service units, so they win only above `52744/10969989` per step. The Google beam still costs more than the five stations.

**Can a midnight price decide when the derived menu moves?** Run `cargo run --locked --offline --release --example flux -- --priced-menus`. Each completed day since the ladder was placed is one equally weighted row. Stay sums the minute costs of the fixed-rung shadows named by the issued actions; that need not equal the bill of the live pool, which carries state across switches. Down and up use the bottom and top shadows. A direction must beat stay *on average* by more than its discovery fee: 0.01 per missing candidate-minute, including gaps on returning rungs. `price_read` must also buy at that fee across the three columns. Naming the day is perfect information about past rows, not a signal that discovery delivers.

The priced arm bought nothing on Google, Helios or either NASA July week. Of 215 unbought end pointers, 194 did not beat stay, nine beat it by at most the fee, and 12 passed the gain test but failed `price_read`. The end shadows do not measure what lies beyond the ladder. On a burst tape the up proxy beat stay by more than 10,000 bill units after its fee but the day labels were not worth buying. Beating stay on every day does not by itself rule out a purchase: a third action that is sometimes better can make the day label valuable.

The strict-window control pays to keep the two adjacent ladders current. At midnight it compares the cheapest reserve on each against the cheapest acting reserve over the *same newly selected lookback*. It stays on equality; between two improvements, the cheaper wins, down on a tie. The report prices this work against each alternative separately, by case and pooled; identical service bills and work tie at every work price.

The protocol is fixed before any confirmation week is reduced. Work costs 0.01 per step and the margin is zero. A training tape on which priced charges more than edge vetoes promotion. Otherwise priced replaces edge only if it charges strictly less on 1995 August 19–25, UTC−04, scored once and not retuned. Training already vetoes it on Helios and both July weeks.

On the [August 19–25 confirmation](nasa/august.md#priced-midnight-confirmation), priced never moved. Its 9,396,455.04 charged units exceeded edge’s 8,212,324.75: the discovery work it avoided did not repay the extra waiting. Keep the existing policy. The earlier August 5–11 comparison is unchanged.

**Does pricing the neighbour's own selector help?** Run `cargo run --locked --offline --release --example flux -- --adjacent-menus`. The acting ladder and each available neighbour train separate lookbacks on the delivered warm-up day. Each maintains six policy pools and renews its rule at midnight from its own cumulative bills. A purchased neighbour takes its rule, pools and bills into the acting role. At that handoff the new neighbours start with rule zero, fresh pools and zero policy bills; they can rank their fixed reserves on the history already paid for. The carried service pool does not reset.

Each midnight prints **both directions**, whether bought, refused or absent. The issued column sums the fixed-rung costs of the neighbour's choices, not the carried service bill. Gain requires the *mean* saving on completed days to exceed the discovery fee, not a saving on every day. Each extra policy-pool or fixed-rung step costs 0.01; shared fixed reserves run once. Neighbour work is a subset of online and discovery, not an extra fee.

| Training tape | Gain alone | With `price_read` | Frozen priced | Edge | Strict window |
| --- | ---: | ---: | ---: | ---: | ---: |
| Google | 3,862,659.40 | 3,856,443.20 | 3,825,803.04 | 3,868,172.63 | 3,838,341.75 |
| Helios | 567,263.76 | 1,053,186.68 | 1,113,119.04 | 398,785.16 | 517,481.12 |
| NASA July 1–7 | 12,479,054.60 | 12,475,211.40 | 12,822,948.04 | 12,091,164.66 | 12,304,333.32 |
| NASA July 8–14 | 13,005,450.20 | 15,307,084.00 | 16,503,730.04 | 12,394,541.21 | 13,896,938.72 |

On the same receipts, `price_read` removes 18 of 18 gain purchases on Google, 47 of 51 on Helios, 57 of 59 on July 1–7 and 50 of 64 on July 8–14. It adds none. Its actual replay charges less on Google and July 1–7, more on the other two tapes. The newest-first gate changes no gain decision and ties its bill on all four. Gain alone beats frozen priced on three tapes, edge only on Google, and strict window only on July 8–14. The backward gate adds no value here; neither remaining gate wins consistently. No promotion or new August comparison.

## When must a larger reserve start its own simulation?

**At the first headcount it would change.** Supply an increasing menu starting at zero. Simulate just zero initially. Before advancing the largest open reserve $r$ on a **completed** count $x$, take its own workers $H$ and queue $q$. Set $L=\lceil(q+x)/2\rceil$. The next size is $H$ clamped into $[L,L+r]$. If $H-L\le r$, every larger allowance does the same thing, including at equality. Otherwise open successive entries through the first covering $H-L$ (or the end of the menu).

Copy the old top's pool, including warm-ups, and its rolling bills **before** that minute. All unopened entries have followed the top so far, by induction on the clamp. The copies cannot win on past readings: smaller reserves win ties. Thus the six rules can still act on their old readings; only then do the shadows book the new minute. The initial choice nearest 15 cannot distinguish empty pools. No old arrivals are needed. This does not justify dropping a shadow after it has differed.

Replay `cargo test --locked --offline --release --example flux reserve_opening -- --include-ignored --nocapture`. The live pool sees counts one minute late for selection, holds 15 on day one and keeps its last choice through drain. The test compares each window and allowance with an eager selector and checks the service accounts. It counts one step per simulated pool-minute, including the six rules. Each opening also copies a pool and 1,441 prefix sums. At 0.01 per step, divide 0.01 times the steps saved by the number of copies for the break-even price per copy, before other overhead. These are work counts, not timings.

**Retrospective, not a new default.** Try zero and rounded powers of 1.5, dropping repeats. Across Google, Helios, both July weeks and the three August weeks, delaying those same entries saves 789,736 of 21,690,008 steps (3.64%) at the cost of 1,368 copies. That leaves 5.77 bill units per copy. As many as eight copies land in one minute, fifteen with a spike of 1,670 jobs at noon on an otherwise silent opening day before July 9–14.

Where to stop the list is a different question. Fix it through 130 (the first power covering 96) on July 8–14: waiting totals 1,834,131 job-minutes across the 16 cases, versus 1,499,577 with expansion. Counting steps but not copies, expansion costs more on July 1–7. Five evenly spaced choices through 96 beat expansion on August 12–18. Five through the first day's peak beat it on August 19–25, but replace July 8 by silence and that rule offers only zero. Its service bill then rises to 26,786,690 against expansion’s 12,648,010. A representative first day and a known ceiling are different advantages.

### Can seven jobs take less work to simulate than six?

Yes. With ten ready workers, no queue, six spare and moves priced at one, six jobs bring the upper limit down to nine workers. Dismissing one costs the rent it saves. Seven jobs let all ten stay. **Both bills are ten, but only the second pool can be left untouched.** Ten jobs also leave it unchanged; eleven leave a job waiting.

For this uncapped two-minute band, start with $h$ workers **all ready** and no queue. After choosing the allowance $r$, take the completed count $x$. If $x\le h$ and $h\le\lceil x/2\rceil+r$, the lower limit cannot force hiring, the upper limit cannot force dismissal and every job finishes. No worker can mature. Book $h$ rent and leave the pool alone for this minute. Otherwise run the ordinary step.

Try `cargo test --locked --offline --release --example flux quiet_minute -- --include-ignored --nocapture --test-threads=1`. The expanding menu above can skip physical updates of fixed reserves and all six lookback pools. It still books every bill, including the [idle reserve that wins again](#can-a-restart-forget-a-losing-reserve). The live pool always runs. Both arms rank once per completed count and carry the six choices to the next step: a newly opened reserve can only tie the old top on past bills and loses that tie.

Across the seven recordings and 16 settings, 8,003,052 of 20,900,272 shadow calls can be skipped. The price per candidate-minute buys the same comparisons either way. A rising load of 1,000 more jobs every minute leaves the test to pay for and nothing to skip. The paired process CPU replay times one setting (three minutes to start, four per move), including setup, copies, ranking, service and drain, excluding input parsing and verification. Use that comparison on the intended host, not the call count, to decide whether to add the test.

### Can the selector give back the history buffers?

**Yes, but not the headcount of the losing reserve.** A single unchanged minute saves one update. To release storage, require a full day of constant headcount, all workers ready, no backlog after each service and headcount no larger than the allowance. Every bill in that day was just rent.

Starting at the largest open reserve, drop consecutive pools and their buffers while each passes that test and holds $h=\min(r,H)$, where $r$ is its allowance and $H$ the top headcount. Keep the start of that suffix and $H$, the open menu, and the six rule pools and scores. For any window of length $w$, a dropped pool owes $wh$. Only the first dropped entry can win: rents never decrease along the suffix and earlier entries win ties.

Counts up to $h$ preserve that pool. **Before** a larger count, restore it with $h$ ready workers, no queue and cumulative bills $0,h,2h,\ldots,1440h$ ending at the current minute. A different baseline cancels from every interval, even one straddling the restart. Wake in menu order. While any suffix remains the top cannot be forced to dismiss workers, so expansion can wait until all have returned.

In the [two-reserve restart](#can-a-restart-forget-a-losing-reserve) both buffers disappear in all 256 cases. That releases $2\times1441\times16=46{,}112$ bytes of prefix data; a burst can require writing all 2,882 entries back at once. The retained $H$ still distinguishes every pair. On the seven recordings above, at most nine buffers are absent at once (207,504 bytes); 240 buffers are rebuilt across the 112 runs. These counts describe buffer contents, not process memory or a speedup.

Replay [release, partial wake and later expansion](../../../examples/flux/reserves/derived/opening/suffix.rs) with `cargo test --locked --offline --release --example flux quiet_suffix -- --include-ignored --nocapture`.

## Was the saving worth the extra computation?

Yesterday's search can stop evaluating a candidate without guessing its remaining bill. Subtract arrivals from each minute's bill: what remains is `waiting_before + (workers_held − jobs_served) + price × moves`, which cannot be negative. Every candidate sees the same arrivals. Once a later candidate's running excess reaches the best completed excess, it cannot win, even on a tie. This discards only that trial; every reserve is eligible again tomorrow.

On NASA July 8–14 at delay 3 and move price 4, the wide daily search visited **748,761 of 838,080** candidate-minutes. With the five reserves it visited all 43,200; there is no promised reduction. Run `cargo test --locked --offline --release --example flux daily_cutoff_cpu -- --ignored --nocapture --test-threads=1` to check exact parity and measure the paired CPU difference on the same host, including an idle stream and a singleton menu.

Run `cargo run --locked --offline --release --example flux -- --reserves time`. First the replay records each rule’s own readings and the worker count it actually commanded on every tick. An untimed pass must reproduce every command and both bills (day one and the scored remainder) before timing that comparison.

Each timed batch makes a fresh chooser for each of the sixteen cases. It includes learning on day one, each morning’s search, sizing the pool through drain and dropping the chooser. The daily rule pays to copy its opening state and to replay yesterday for each candidate. The readings and opening snapshots are supplied: their collection, transport, the acting pool’s work, verification and printing are outside the clock. Eight paired batches alternate which rule goes first. The command reports process CPU, not elapsed time; if that clock is unavailable it reports no timing.

The following historical measurement used **exhaustive daily replay** on an Apple M4 Pro (Darwin 25.6, rustc 1.97.1, release). Lookback used more CPU but bought a lower service bill in all four **aggregate** comparisons. Its CPU crossings do not price the cutoff implementation; rerun `--reserves time` for that comparison. The interval is the observed range across eight pairs, not a confidence interval.

| Recording | Reserve choices | Worker-minutes saved by lookback | Extra CPU, paired median (range), ms | Break-even, CPU µs per worker-minute |
|---|---|---:|---:|---:|
| Google | Five | 10,453 | 15.63 (15.20–16.02) | 1.495 |
| Google | 0–24 | 14,840 | 39.34 (38.57–39.90) | 2.651 |
| Helios | Five | 88,021 | 12.15 (11.95–12.31) | 0.138 |
| Helios | 0–24 | 199,000 | 40.81 (40.14–41.60) | 0.205 |

For example, on the wider Google menu the lookback rule spends about 39 milliseconds to save 14,840 modeled worker-minutes. If one such minute is worth more than 2.651 microseconds of this CPU, lookback is cheaper; below the crossing, daily is cheaper. In general, multiply the **signed** service difference by the host’s price in CPU microseconds per worker-minute and add the signed CPU difference. A positive crossing exists only when the two differences favor opposite rules. The recordings supply no host price, and a change of machine calls for a new measurement.

## Can equivalent shadows share a transition?

Run `cargo run --locked --offline --release --example flux -- --share-transitions`.
This checks an implementation of the five-reserve lookback rule, not a new
reserve policy. Both arms take the same arrivals and grants. The changing-grant
case holds at most three workers through the first day plus one hour, then
removes that limit while there is work waiting. The Google recording has no
extra grant limit. In both cases, starts warm for three minutes, moves cost
four, the first day keeps reserve 15, and the final reserve serves the drain.

This implementation shares a transition when the **whole starting state**
(queue, headcount, ready workers and ordered warm-up cohorts) and the
grant-capped command agree. Arrivals and clock are common. This is sufficient,
not necessary: [workers due before the next service](flux.md#when-the-sum-may-stop)
can already count as ready for that service.
If two shadows need different commands after a grant lifts, they
advance independently. Each still accumulates its own bill and keeps its own
ranking history. Equal headcounts or equal bills alone cannot justify sharing.

Before timing, the command compares every shadow and acting-pool command,
state and bill component, including ranking ties and the acting pool's drain.
It then times the two selectors on the same delivered arrivals, excluding the
acting pool and those checks. Eight paired process-CPU readings alternate
which selector goes first; grouping, splitting and copying cohort state are
included. The report counts actual transitions and sizes the extra grouping
buffers separately. Fewer transitions alone are not a reason to switch. Keep
the independent evaluator if shared transitions do not pay on your workload.
Neither result measures transport latency or human attention.

## Do additional reviews pay on recurring shifts?

These are two **synthetic held-out chronologies**, not new readings from Google
or Helios. In the common unscored first day the shift starts at minute 420 and
lasts 550 minutes. The next three days use `(start, duration)` pairs
`(131,407), (613,511), (277,333)` in the early trace and `(731,503),
(317,609), (887,379)` in the late trace. Within each shift, the first four
minutes of every 43 offer 53 ordinary jobs; the rest offer 5–7. The first
eleven minutes of each such cycle offer nine protected jobs per minute.
Outside the shifts both offers are zero, except for the same closing burst
of 17 ordinary and 13 protected jobs. No missing minutes are filled with zeros.

All arms start empty, keep allowance 15 on the first day, and use the same
0–24 candidates, three-minute warm-up, and carried pool. Each review tests
fixed allowances on completed arrivals from the arm's actual opening snapshot
at the start of its evidence window. Ties take the smaller allowance. The
frozen arm uses the last 240 minutes once; the window arm renews that rule
every morning. The daily arm considers yesterday's 1,440 minutes instead.
The extra arm adds a 240-minute review at midday. Two simpler controls keep
15 without a review, or pick from the full first day once and keep that
choice. Each arm can spend up to two reviews and 36,000 candidate-minutes
per day. None reviews during drain. All see the same arrivals at the same
time; none can move work between classes or use tomorrow's load to pick.

Rent and waiting cost one per worker- or job-minute, and starts and stops both
cost four. A review costs five more, and a candidate-minute costs 0.01. The
last two prices are assumed, not CPU or real staff cost. Service is FIFO with
protected jobs first *within* a minute; the class meter never changes worker
allocation. All jobs finish by the end of drain, so same-minute completion
is the service read that can distinguish the arms.

| Trace | Rule | Same-minute protected / offered | Same-minute ordinary / offered | Service bill | Reviews | Candidate-minutes | Total charged |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Early | Frozen | 0 / 2,983 | 185 / 13,161 | 88,314 | 1 | 6,000 | 88,379 |
| Early | Window | 0 / 2,983 | 185 / 13,161 | 88,314 | 3 | 18,000 | 88,509 |
| Early | Daily | 267 / 2,983 | 3,746 / 13,161 | 88,517 | 3 | 108,000 | 89,612 |
| Early | Extra | 435 / 2,983 | 2,281 / 13,161 | 91,460 | 6 | 36,000 | 91,850 |
| Late | Frozen | 0 / 3,541 | 228 / 15,732 | 105,593 | 1 | 6,000 | 105,658 |
| Late | Window | 0 / 3,541 | 228 / 15,732 | 105,593 | 3 | 18,000 | 105,788 |
| Late | Daily | 327 / 3,541 | 5,228 / 15,732 | 102,458 | 3 | 108,000 | 103,553 |
| Late | Extra | 203 / 3,541 | 1,274 / 15,732 | 115,047 | 6 | 36,000 | 115,437 |

Keeping 15 costs 119,357 on Early and 130,134 on Late. The full-day
one-review control selects 3 on the common opening and costs 88,622 and
103,440, including review, starts, stops and drain. The daily arm beats
that control's service bill on Late by 617, but the two additional
reviews and their shadow work cost 730. It loses by 113 once charged.
On Early the shorter frozen review is cheaper still. On Late, keep
the full-day-trained allowance rather than reviewing again at these
prices. This selects among the declared rules, not all possible schedules.
The bill ends when the last job finishes; it does not price a later
shutdown of the remaining pool.

The morning window buys no change beyond freezing. Adding midday reviews
buys earlier protected service than the morning-only window, not a lower
bill. On the late trace, the daily rule also beats the extra arm on both bill
and protected service. On the early trace there is a trade: the extra arm
completes another 168 protected jobs in their arrival minute over the daily
rule but costs 2,238 more and finishes fewer ordinary jobs that promptly.
These two traces do not select a rule for a new queue or establish a service
floor. Run `cargo test --locked --offline --example flux recurring_reserves -- --show-output`
for the separate rent, waiting, moves, review work and drain counts.

The reviews recommend allowances; they do not issue point forecasts.
Changing the first held-out receipt cannot change the opening recommendation.
For a separate [forecast test](../../examples/session.md#can-later-counts-change-an-issued-forecast),
score the issued forecasts against later receipts. And if no worker was
started, [the same log can hide either sign of the benefit of starting](live/facts.md#can-a-log-without-a-new-start-tell-whether-hiring-pays).
Without permission and a timely completion report, leave that decision
unresolved rather than transferring a result from these simulated hosts.

### Which jobs got the earlier service?

On Early, **only 21** of Extra's 435 immediate protected jobs are among
Daily's 267. Match jobs by class, arrival minute and rank within that class.
The net gain of 168 hides 414 gains and 246 losses.

If FIFO across classes is negotiable, leave the worker decisions alone.
Exchange up to two ordinary jobs due now from the previous minute for new
protected jobs that would finish next minute. Both classes keep their own
order. With $S$ slots used and $Q$ jobs left, at least
$G=\min(S,\lceil Q/2\rceil)$ can finish next minute: $S$ workers were ready,
warming workers leave first, and even an empty arrival and a change to zero
reserve require at least $\lceil Q/2\rceil$ workers.

Keep last minute's ordinary count $L$. Of the $B$ old jobs, the last
$\min(B,L)$ are those ordinary arrivals. Let $R=(B-S)_+$ be the old jobs
left by FIFO, with negative differences clipped to zero. Exchange the fewest
of the cap, the ordinary jobs due $(\min(B,L)-R)_+$, the new protected jobs
still waiting $(P-(S-B)_+)_+$ out of $P$ arrivals, and $(G-R)_+$.
For a positive exchange of $x$, the final $R+x$ old jobs are all ordinary
from last minute. Move the first $x$ waiting protected jobs ahead of them.
Next minute the whole affected prefix fits, and the deferred jobs are now
too old to defer again. So adjacent exchanges work too.

Daily reaches **448** on Early, but shares only 75 with Extra's original
435. Give Extra the same permission and it reaches **580**. On Late the
corresponding counts are 566 and 389. Every gain moves one ordinary wait
from one minute to two, invisible in the immediate ordinary count. Total
waiting, moving and rent stay fixed. At $c$ per check including quiet minutes
and drain and $e$ per pair, Daily with exchanges costs less than unchanged
Extra on Early exactly when $4324c+181e<2238$. At 0.01 and 1 respectively,
the two rules **both** allowing exchanges cost 89,836.24 and 92,038.25.
These are assumed prices, not timings.

Run `cargo test --locked --offline --example flux recurring::exchange -- --show-output`
for the identity comparison and the two short queues where dropping $L$ or
ignoring next minute's cut would break the promise.

### How many of Extra's jobs could Daily ever reach?

Even with hindsight, **88 of the 435** on Early are out of reach under
the following promises. Keep Daily's slots and order within each class.
Protected jobs may move earlier by any amount but never later. Ordinary
jobs may wait one extra minute unless served on arrival, in which case
they must still go immediately. Drop the two-pair cap.

Capacity alone rules out 25: sum each minute's excess of Extra's immediate
protected jobs over **all** Daily slots, ignoring negative differences.
With unrestricted reordering this is exact: serve those arrivals first
and fill the rest from the queue.

**Only protected dates and the used slots are needed.** On any such FIFO
trace through drain, let $A_t,F_t$ count protected arrivals and FIFO
protected completions through minute $t$, and $s_t$ be the slots actually
used in that minute. Start counts at zero. A nondecreasing integer count
$X_t$ of protected completions is feasible exactly when

$$
F_t \le X_t \le U_t = \min(A_t,F_{t-1}+s_t).
$$

Protected deadlines require $X_t\ge F_t$. Every ordinary job FIFO served
before $t$ is due by $t$ under the one-minute promise. Leaving room for
exactly that prefix gives $X_t\le F_{t-1}+s_t$. Conversely, these bounds
put $X_t-X_{t-1}$ between zero and $s_t$, so give that
many slots to the next protected jobs and the rest to ordinary jobs.
Neither class runs ahead of arrivals: protected service is capped by $A_t$,
ordinary service by its FIFO count. When FIFO serves an ordinary arrival
immediately, it has already served **all** protected arrivals through $t$
because they go first within the minute. Then $F_t=A_t$ forces the same
ordinary count too. With ordinary jobs first, even one of each arriving
together for a single slot would break this last implication.

The greatest schedule is the suffix minimum of $U$: it never falls below
the nondecreasing $F$. On Late, minute 3,806 cuts the preceding limit from
2,637 to 2,636. The need to look ahead already appears with one ordinary
arrival then one protected arrival and slots `0,1,0,1`. Exchanging them
would delay the first job by two minutes, not one.

For the least delay, take the running maximum of $F_t$ and the protected
ranks required by the attainable immediate targets so far. This stays below
the greatest schedule, so it fits without a second backward pass. Each
unit of $X_t-F_t$ adds one ordinary job-minute. The minimum is **554** extra
minutes for 347 shared jobs on Early, **248** for 171 of 203 on Late.
The [exchange replay](../../../examples/flux/reserves/exchange.rs) above
checks both schedules job by job. Neither is a live decision.

### Can I give the second job a slot now?

Four ordinary jobs arrive at minute 0. Two protected jobs arrive at minute
3, just as the first two workers finish warming. With zero reserve and no
more arrivals, the slots from minute 3 are `2,2,1,1`. Give both slots to
the newcomers and the first two ordinary jobs move to minute 4. The other
two are due by minute 5. **One misses.** Add just one ordinary arrival at
minute 5 and the pool keeps a second ready worker: `2,2,2,1`. Now both fit.

What would you have to buy to say yes without guessing who comes next?
Look at the queue **after FIFO** for this minute. The job you want is
the $\delta$th protected job left, at position $\rho$ counting both classes
from one. You need at least $\delta$ ordinary FIFO slots this minute.
Suppose the host guarantees $b$ slots or the whole queue, whichever is
smaller, each of the next $h$ minutes. After that it can stall. The exact
additional conditions are

$$
b\ge\delta,\qquad bh\ge\rho.
$$

Until FIFO reaches the job, each minute's $U$ must cover the protected
rank you just promised. The first inequality leaves room even if FIFO
hasn't advanced a single protected job; clearing the queue also suffices.
The second gets FIFO to the job before the guarantee expires. Conversely,
give exactly the minimum, then stall once. Too little width fails next
minute; too little duration fails at the stall at latest. Even one
displaced job can need two minutes of cover: two ordinary arrivals at 0,
one protected at 1, slots `0,1,1,0,1`. The **second** ordinary job would
finish at 4 instead of 2.

**With this pool, try no more arrivals.** While the reserve stays fixed,
that gives the fewest slots in each minute. Check $U$ on this quiet run
until FIFO reaches the job. Other arrivals join behind it, and FIFO can
only be further along. A failure is genuine: silence itself is possible.
Don't carry the result past a review. For ordinary arrivals of four at 0
and two at 4, then two protected at 5, take zero reserve until minute 5
and one there. Keeping one at 6 permits both jobs at 5; dropping to zero
permits just one, even in silence.

To see why silence works, let $Q$ jobs and $M$ workers remain now.
The band ensures $2M\ge Q$. At a later minute let $C$ of those workers
be due by then, counting even those since cut. With $q$ quiet jobs left
before service, the quiet pool uses
$\min(q,C,H(q))$ slots, where $H(q)=\lceil q/2\rceil+r$ for reserve $r$.
It never needs a hire, the upper limit only falls, and cuts keep the
earliest workers.

Induct with at least $q$ jobs, say $v$, before service on the busier run.
Every earlier cut kept at least the quiet headcount, so at least the quiet
slots survive. Nor can the busier run leave fewer jobs. If the upper limit
binds, $H(v)-H(q)\le v-q$. If $C$ binds and leaves work, no hire made
after the fork can yet serve. At the end of one warm-up all original
workers are due and silence leaves at most $\lfloor Q/2\rfloor\le M$
jobs; from then on $C=M$ cannot bind and leave work. With instant starts,
already $Q\le M$. This proves both comparisons through drain.

For a new protected arrival and three-minute warm-up, **how far ahead
can the decisive slot be?** One job can always trade for one older job:
while the queue lasts at least one ready worker stays. To advance two or
more, at least two must finish next minute or the promise already fails.
That leaves at most $Q-2$ jobs through the target. From the second minute
on, at least half that remaining prefix, rounded up, can finish each
minute. The prefix just after FIFO this minute was no longer than last
minute's backlog: each new protected job in it replaces an older job
served now. Last minute's crew is ready by then, and every intervening cut
keeps at least half the still outstanding prefix. Once only one remains
it is safe.

Thus for $Q\ge4$ the last possible failure is
$1+\lfloor\log_2(Q-2)\rfloor$ minutes away. In the first example add
$2^m-2$ ordinary jobs at minute 2 for $m\ge1$. After minute 4 the queue
has $2^m$ left. Silence halves it until two remain at minute $4+m$.
One arrival there again keeps a second worker, attaining the bound.
The exchange replay checks $m=1$ through $15$, the changed reserve and
the two floor conditions.

### Who tells Daily which jobs to serve?

Give Daily the requests as the jobs arrive. On Early it can serve **the
same 347** with the same 554 extra ordinary minutes as the hindsight
schedule. On Late it gets 171 for 248. It doesn't even need to copy the
pool on either tape. The expensive question is who supplies the requests.

A request names the first few protected arrivals this minute. For Extra,
subtract its old queue from its used slots, clip at zero and stop at the
number of new protected jobs. Only this minute's result goes to Daily.
The cheaper guess runs a second pool too, but with zero reserve unless
there was work arriving the minute before noon. In that case give it 23
for the afternoon. **We picked 23 after seeing Extra's decisions.**

Both ways of asking reach the same jobs on both traces. The guess saves
390 on each. Move just the first scored Late shift two hours later,
keeping its rows together. Extra now buys four spare workers instead of
zero **the next morning**. The noon guess misses 89 jobs Daily could have
served then.

| On the shifted Late trace | Shared with Extra | Ordinary jobs delayed | Total charged |
| --- | ---: | ---: | ---: |
| Caller supplies Extra's requests | 321 | 337 | 103,933.24 |
| Guess at noon | 232 | 248 | 103,892.44 |
| Track Extra | 321 | 337 | 104,371.44 |

On top of Daily, charge 0.01 per minute through drain for keeping FIFO
and checking requests, plus one per ordinary job delayed. A second pool
costs five to set up from the common opening and 0.01 per scored minute.
Tracking Extra also buys six reviews and 36,000 candidate-minutes at
the [same prices](#do-additional-reviews-pay-on-recurring-shifts). That
takes the pair to **three reviews and 48,000 candidate-minutes per
day**, beyond the original budget. With that permission the 89 jobs cost
479 more than guessing, including 89 extra ordinary minutes. Without
it, don't credit the guess with knowing which jobs Extra would serve.

**When can counts settle it?** After FIFO let $Q$ be the queue length,
$Y=A_t-F_t>0$ its protected count and $O$ this minute's ordinary arrivals,
all at the tail. The next reserve floor $r$ is today's reserve unless a
review intervenes, then zero. Set

$$
G=\min(s_t,Q,\lceil Q/2\rceil+r),\qquad
h=\min(Y,\max(0,G-(Q-Y-O))).
$$

At least $G$ slots survive next minute. At most $Q-Y-O$ ordinary jobs can
precede the protected jobs, so at least $h$ protected jobs pass FIFO.
In a later minute, if $j$ have passed and some remain, at least $Y-j+O$
of the original jobs remain before service. Today's ready workers survive
down to half that count rounded up, or $s_t$ if smaller. Adding $j$
gives the weakest bound at $j=h$. So above $F_t$ we can promise

$$\min(G,h+\lceil(Y-h+O)/2\rceil)$$

subject to today's $U_t$. If a higher requested rank could still fit
both $U_t$ and $F_t+G$, try the quiet drain. With a fixed reserve this
second limit costs nothing: either $s_t$ already limits today's advance,
or silence can serve at most $G$ next minute. Discard any calculation
unfinished at the next review. Take the running maximum of $F_t$ and
the accepted new ranks. As in the hindsight proof, this delays ordinary
jobs no more than necessary for those acceptances.

**What does a look inside the queue buy?** Lower the scored Early bursts
from 53 ordinary arrivals to 27. Counts alone reach 407 targets for 482
ordinary delays. Try eight quiet drains, 32 simulated minutes in all.
After $z$ quiet completions, at least
$\min(Y,\max(0,z-(Q-Y-O)))$ of them are protected. That's the order
with every older ordinary job first. Use this lower bound in place of
the actual protected count when checking future slots. It buys eight
more targets for eight extra delays.

Now read a ticket only if that lower bound would cut the request. Stop
as soon as enough protected jobs have passed or the prefix runs out.
Resume there if a later minute threatens the same request. Just **67
ticket reads** buy another eight targets for eight more delays, reaching
423 for 498. At five per copy and 0.01 per simulated minute or ticket
read, the two increments cost **48.32 then 8.67**, including delays.
If every target is worth the same and tickets are available, the middle
choice never wins on this tape. Either keep the counts or pay 56.99 for
all 16 gains. The break-even value is $56.99/16$ per job.

The [live replay](../../../examples/flux/reserves/targets.rs) checks
the whole resulting schedule through drain against hindsight. Run
`cargo test --locked --offline --release --example flux recurring::exchange -- --show-output`.
These matches are specific to the traces. The second ordinary pair above
shows why a live promise can fall short.
