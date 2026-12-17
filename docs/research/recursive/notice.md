# When to re-send a model: a surprise signal against its null

**Verdict.** Waiting until the accumulated cost of a stale model reaches the notice price beat never sending, always sending and a recent-error rule in all 12 comparisons. Timing mattered even with the signal values held fixed: the causal rule beat 191 of 192 offline permutations across the three streams and four prices. Those permutations reuse the streams; they are not 192 independent weeks. On the recorded week at 4096 bits a notice, sending just once after day one still beat the loop.

This is a proxy. The signal is the bits a held split of recorded job classes costs. It is not a measurement of any agent's surprise, and nothing here was run on a live system.

The week, battery and slot reports use the [prepared Google trace](replay.md#the-data). The `--guide` and `--scales` modes use constructed inputs.

```sh
cargo run --offline --release --example notice
```

## The setting

A host sees every job of [a recorded week](replay.md) and keeps a split over the four job classes. It revises that split before almost every minute: 10060 of them. The receiver of each job holds whichever split it was last sent. A job of a class the held split gives a share `p` costs the receiver `-log2 p` bits. A notice re-sends the host's split and costs its price in bits. Every job is handed over and billed under every policy, and at most one notice is sent before a minute.

After each minute, add the receiver's job bill minus the host's job bill to the balance and floor the result at zero. Before the next minute, send and reset if the balance reaches the notice price. A minute in which the held split does better can cancel debt, but cannot bank credit. Each job adds `log2` of the host's share over the held share. This is a log score ratio for those two predictors, not necessarily evidence for a specified change in the job law. The floor follows [Page's cumulative sum rule](https://doi.org/10.1093/biomet/41.1-2.100); the threshold here is the price, not a calibrated false-alarm limit. The command shows four prices: 1, 16, 256 and 4096 bits.

**Timing control, offline only.** For each stream and price, freeze the signed difference from every minute of the causal run, before the zero floor. In identity order those values reproduce every notice and every job bill exactly. Shuffle only their order, using 16 seeds; the receiver still serves the original jobs in order and pays for the model it actually holds. Thus each lot has the same signal multiset, not necessarily the same number of notices. It is not a deployable predictor: it reads a completed run. Rebilling a different minute under today's held split would change the size of the signal and would not isolate its timing.

## What the command prints

| Stream | Loop against the least other row, at each price | Lots the loop beat, of 16 |
|---|---|---|
| The recorded week | -0.58% -0.87% +0.24% +2.38% | 16 16 15 16 |
| Steady: classes by lot from the week's mix | -0.06% -0.71% -2.54% -1.36% | 16 16 16 16 |
| The classes reverse at the middle | -0.26% -1.00% -3.08% -5.98% | 16 16 16 16 |

"The least other row" is picked afterwards among never, once after the first day, always, recent error, the luckiest of the 16 lots and the best fixed gap in hindsight. The loop's largest excess over it was 2.38%.

On the recorded week the loop bills 242192, 245772, 254277 and 265547 bits with 1006, 173, 26 and 3 notices. Never sending bills 300662. Always sending bills 250909 at a price of 1 and 41524414 at 4096. Scoring jobs under the host's current split costs 240830 bits before notices; that benchmark is not a lower bound on other predictors.

**Holding back versus passing on.** At a price of 256 the loop's net stale bits are 6791 and its notices cost 6656; at 4096 they are 12429 and 12288. The two bills need not match. The trigger uses a zero floor and only observes the excess after a minute is served; the reported stale bill is the *signed* sum without the floor.

**After a change.** When the classes reverse at minute 5040 the loop's first notice follows 6, 11, 15 and 147 minutes later as the price rises. Setting the model once after the first day bills 411577 bits at price 1 versus 300662 for never sending. At 4096 the loop spends 261206 with two notices. Both the cheapest and dearest permutations there send **one** notice, but bill 277807 and 433359: one beats never sending, the other loses. The same number sent does not guarantee the same service.

**Steady load.** With a stationary class mix but an initially uninformed receiver, the loop sends 24, 4, 2 and 1 notices in 10080 minutes. It beats every frozen permutation. At 4096 the loop and both extreme lots each send once: their bills are 252473, 302447 and 303461. Stationarity does not remove the cost of learning too late.

## Where it loses

- **A dear notice on a quiet week.** At 4096 bits on the recorded week one notice after the first day bills 259386 against the loop's 265547. The loop waits until staleness has cost a whole notice before it sends its first, so it pays for being sure.
- **One permutation beat the real order.** At 256 on the recorded week the best shuffle cost 253660 versus 254277, both with 26 notices. At 4096 even the cheapest permutation cost 275861 with three notices, but one deliberately timed notice still cost less than the loop.
- **A best fixed gap, known afterwards, wins once.** At 256 on the recorded week it bills 254157 against 254277.

## Can I stop as soon as the bills differ convincingly?

**Not by repeating a fixed-sample test.** For a small control, fix two
opposite binary forecasts before each fair independent outcome. Both
score that same outcome, paying one for a mistake. Count false alarms
over all $2^{24}$ equally likely tapes of 24 rounds:

| Two-sided rule | Tapes |
| --- | ---: |
| Exact 5% binomial test only at round 24 | 380,102 |
| Stop on its first rejection at any round through 24 | 1,891,912 |
| Stop on the first confidence boundary crossing below | 672 |

The binomial test counts outcomes at least as far from even as the
observed split. Looking repeatedly raises the false alarm rate above
11%. Use the single test if the deadline is fixed and only that answer
matters. The uniform rule here is conservative: even a perfect streak
cannot signal before round 19.

For fresh comparisons, let $X_t$ be the first loss minus the second,
bounded in $[-1,1]$. Condition on the history through the previous
outcome and both forecasts fixed before this one. The target at $t$ is
the **average of the conditional means** through $t$, not the next
round's advantage. With predictable estimate zero, put
$V_t=\sum_{i\le t}X_i^2$ and $S_t=\sum_{i\le t}X_i$.
[Howard et al., Lemma 1 and Theorem 4](https://arxiv.org/abs/1810.08240)
give simultaneous 95% coverage around $S_t/t$ with radius
$[4\ln40+(\ln2-1/2)V_t]/t$ (scale 2, $\lambda=1/4$, $1/40$ per tail).
The replay rounds the numerator **up** to $15+V_t/5$ and stops when
$|S_t|$ reaches it. Here $V_t=t$. The rule needs only running totals
but its radius then never shrinks below $1/5$.

Reuse just one fair outcome 24 times and either sign now crosses.
After the first outcome the conditional mean is that known sign, not
zero. Likewise, reshuffling one recorded week tests timing, not fresh
weeks. The raw minute bills above have no stated unit bound either:
the table gives no confidence guarantee for them.

Replay: `cargo test --locked --offline --test research_witnesses paired_losses`.

## Does the same update rule win for both receivers?

No. In the [15-minute comparison](../../../examples/notice.rs), both
receivers see the same 37 jobs and can read the same settled reports.
The host starts even, prefers A in minutes 1–3, B in 4–6, and A in 7–14
(minutes start at zero). A preferred job costs one bit; an A or B job
under the other split or the even split costs two. These are constructed
splits and deliveries, not fitted forecasts or measured latencies.

Before each minute, a receiver can send the current proposal for four
bits. One can use it immediately; the other installs it one minute later.
Each trigger uses the last **settled** loss difference between the held
and current splits. Raw sends at a four-bit residual; Weighted uses
$(2\,\text{last}+\text{previous})/3$ at the same threshold; CUSUM adds
signed residuals with a zero floor and resets when it sends. Missing
startup reports contribute zero. Periodic sends every third minute
after start and reads no residual. Hold sends nothing. A residual read
costs a quarter bit; the last minute needs no report for another decision.
Messages are charged when sent, including when another is in flight.

Each cell gives **sends / reports read / minutes with a stale split /
signed extra job bits / total bits**. Staleness compares the split actually
used with the current proposal, not with the last message sent. Totals
include the jobs, notices and report reads.

| Rule | Shared tick | One tick late |
|---|---:|---:|
| Hold | 0 / 0 / 14 / 36 / 74 | 0 / 0 / 14 / 36 / 74 |
| Raw | 2 / 14 / 6 / 17 / 66.5 | 3 / 14 / 8 / 24 / 77.5 |
| Weighted | 1 / 14 / 9 / 26 / 71.5 | 1 / 14 / 10 / 28 / 73.5 |
| Periodic | 4 / 0 / 6 / 17 / 71 | 4 / 0 / 9 / 26 / 80 |
| CUSUM | 3 / 14 / 5 / 15 / 68.5 | 4 / 14 / 7 / 19 / 76.5 |

At these prices Raw wins for the first receiver; Weighted saves only half a
bit against Hold for the late receiver. At one bit per report, even that
saving disappears. Periodic sends exactly the same four notices at the
same times but incurs nine more job bits when late. CUSUM gives the fewest
stale minutes in both cases, but neither receiver pays less to use it here.
That does not change the recorded-week result above or imply a general
ranking. Price the actual delivery clock and the reports for the receiver
that will use them.

Replay: `cargo test --locked --offline --example notice update_prices_depend_on_the_receivers_delivery_clock`.

## Does a paid notice indicate a change?

**The stale bill can justify paying before a statistical alarm, but it can
also trigger a notice on a steady tape.**
In [Page, §2.2, equations (6)–(7)](https://doi.org/10.1093/biomet/41.1-2.100),
one score arrives per observation at regular intervals. The running sum above
its all-time low is updated by $S\leftarrow\max(0,S+x)$; an upper threshold
signals action. Page chooses scores with negative mean under satisfactory
quality and positive mean under deterioration. That does not require the
scores to be log likelihood ratios.

Use one job per tick, two labels, and at most one switch. The nominal laws
give `A` probability $1/3$ before a change and $2/3$ after it, with independent
jobs within each regime. The statistical rule gets $x=+1$ for `A` and $-1$
for `B`, the base-two log likelihood ratios for those laws. The held and
candidate predictions instead give `A` probabilities $1/5$ and $4/5$. The
stale bill adds $+2$ or $-2$ bits, respectively. Under the nominal steady law,
$\mathbb E[2^x]=1$ for the statistical score but $3/2$ for the stale bill:
the stale bill is not a likelihood ratio for that null. Both triggers here
fire at or above 3; both pay 3 bits to install the same candidate before
the next tick. The statistical threshold is a separate choice from the fee.

| Fixed jobs | Statistical rule | Stale bill rule |
| --- | --- | --- |
| Steady `BBAABBAB` | no false alarm; same cost as holding | one false alarm after tick 4; 7 bits more than holding |
| Reversal `BBABBB` then `AAAA` | no early alarm; 3 new jobs before trigger; 1 bit more than holding | no early alarm; 2 new jobs before trigger; 1 bit less than holding |

The reversal leaves one more `A` for the earlier notice to save two bits on.
The same early trigger buys a worse predictor for the remaining steady jobs.
Count notice fees and signed savings after delivery separately from alarm
counts and detection delay. These two tapes do not estimate a false-alarm
rate or a mean delay. Keep the bill for pricing this notice; do not use it
to certify a change or add a statistical trigger without a separate need.

Replay the two cases with integer scores and charge the first notice only:

```sh
python3 - <<'PY'
for tape in ("BBAABBAB", "BBABBB" + "AAAA"):
    bill = [2 if x == "A" else -2 for x in tape]
    for scale in (2, 1):  # log likelihood, stale bill
        score = 0
        for tick, step in enumerate(bill, 1):
            score = max(0, score + step // scale)
            if score >= 3:
                print(tape, tick, 3 - sum(bill[tick:]))
                break
        else:
            print(tape, "no alarm", 0)
PY
```

## Who pays less for a better forecast?

The table scores each job under the **host’s forecast**, before any notices. Before each minute the host uses the window with the lowest bill so far. It switched windows 71 times on the recorded week.

| Ladder | Rungs | Recorded | Steady | A change | Window splits billed |
|---|---:|---:|---:|---:|---:|
| doubling | 14 | 240830 | 244124 | 245027 | 141120 |
| golden | 19 | 240653 | 244122 | 245041 | 191520 |
| plastic | 31 | 240651 | 244125 | 245031 | 312480 |
| the last minute alone | 1 | 267615 | 266103 | 266146 | 10080 |
| all the past alone | 1 | 243821 | 244112 | 295970 | 10080 |

The ladders differ by less than 180 bits per stream, before pricing the extra work. Keeping all the past beats every ladder on steady draws but loses to all three on the stream with a reversal.

**The cheaper host can cost its receiver more.** Try the last two rows on [four minutes](../../../examples/notice.rs): `B | AA | A | C`. Add one count per class and charge one bit per notice. On `AA` both hosts give `A` only `1/5` against the receivers’ `1/4`, so both balances stay at zero. On the next `A` the hosts give `1/2` and `3/7`. Only the first saves a full bit. It sends the **next** split, giving `C` a share of `1/5` against the other host’s `1/8`. The last-minute host scores better on both final jobs, yet its receiver pays $1+\log_2 5$ bits for the notice and `C`. The other keeps `1/4` and pays just two.

## Does following several thresholds fix the expensive notice?

No. At 4,096 bits a notice, the recorded-week bill fell from 265,547 to **265,289 bits**. Sending once after day one still cost **259,386**. Following the leader recovered 258 bits of the gap, not the remaining 5,903.

Each shadow sends when its own balance reaches its threshold: the full price, half, a quarter, and so on down to one bit. The **fee stays at full price**. Before each minute the receiver chooses the threshold with the lowest cumulative bill through the previous minute, breaking ties in favor of the higher threshold. It keeps its own model and balance when leadership changes. Otherwise switching would silently give it a new model for free. No caller tunes this ladder; halving and stopping at one bit are design choices.

| Stream | 1 bit | 16 bits | 256 bits | 4,096 bits |
|---|---|---|---|---|
| Recorded week | same | more | more | less |
| Steady draws | same | more | less | same |
| Midweek reversal | same | more | more | less |

Each cell compares the carried receiver's unrounded bill to the original single threshold. The ladder cost less in three cases, more in five and the same in four; at one bit there is no alternative. Against the cheapest of the original rows **including** the single threshold, its worst miss was **+2.28%**, on the recorded week at 4,096. The original loop's +2.38% above uses competitors *excluding itself*.

One shadow keeps an installed model reference, a reflected balance and a cumulative bill. At 4,096 the receiver followed 13 shadows and changed leaders five times on the recorded week. It made **112,148 extra held-model evaluations in 10,080 minutes** (11.13 per minute), beyond the real receiver and the common host predictor. Models installed at the same minute share a score; the current source model is already scored. The command prints this work separately from bits: no conversion from computations to notice price was measured. Greater bookkeeping did not reliably buy better predictions.

## Cost beside benefit

- **Numbers the caller set: 0.** Fixed inside: one more job per class and windows that double. Each column assumes and charges the same price; it does not measure the penalty for getting the host's price wrong.
- **Work.** The host scores 141120 candidate splits per stream (14 per minute), and also bills its selected model. The receiver bills the held model. The loop takes their signed difference, adds it to its balance, compares with zero and compares with the notice price. The offline permutations are additional replay work, not live overhead.
- **State.** The online decision needs the held split and one balance besides the host predictor. Scoring the host's windows also requires counts for expiring jobs and a cumulative loss per window. The replay retains the stream and bill histories; each offline shuffle additionally permutes a copy of 10080 signed values.
- **Arithmetic.** Bits are whole numbers in units of 2^-32 of a bit, from a logarithm computed by repeated squaring, so every bill is the same on every machine. Each squaring rounds down.

## Limits

One recorded week, four classes, two drawn streams with one seed. Both sides count in bits, so no price converts a miss into the cost of an action; a host whose misses and notices are not in one unit must supply that conversion. The receiver is a rule, not an agent.

## Can a physical controller use the same price test?

Run `sh examples/revision/compare.sh` from the repository root. The [shared code](../../../examples/revision/balance.rs) is one 16-byte signed balance, not a model of a host. `observe(settled_excess)` adds the previous outcome’s signed loss difference and floors at zero. `due(price)` compares without spending it. Only `committed()` clears it. The host compares the actual proposals, checks permission and its off switch at the point of action. In the printed trace an excess of 3 covers a price of 3; switching off leaves command 20 alone, an unchanged proposal does not spend the balance, and admitting 19 after re-enabling resets it. This is a bounded integer experiment; an out-of-range sum is rejected, not wrapped.

For the **notice receiver**, both predictions can score the same job after it arrives. Suppressing a due notice when the two splits have identical shares leaves the original four bills and notice counts unchanged on the recorded week. The caller did not need a new setting. It still needed the class predictor, its 141120 candidate scores and 10080 selected scores, a held-model score per minute, and a price for sending.

For the **physical plant**, only the chosen command produces a reading. The [plant replay](../../../examples/feedback_population/revision.rs) uses three members of the existing population: goal and speed 20, no sensor delay, 96 ticks, same command cap and slew limit, common teardown. Its proposed step is one unit toward target. If held back, a *supplied exact model* evaluates that alternative after the next service tick, from the same previous service and realized disturbance. The revision balance receives the difference. Charge one tracking-error unit per model evaluation, in addition to the original bills for tracking error, decisions, retunes and movement. This is a sensitivity price, not a CPU measurement.

| Load | Movement price | Hold / no model | Original local rule | Revision + model | Revisions / model evaluations |
|---|---:|---:|---:|---:|---:|
| Steady | 1 or 8 | 0 | 95 | 95 | 0 / 0 |
| Changes every 8 ticks | 1 | 720 | 1114 | 720 | 22 / 73 |
| Changes every 8 ticks | 8 | 720 | 2346 | 999 | 11 / 84 |
| Response reverses | 1 | 240 | 1011 | 382 | 0 / 47 |
| Response reverses | 8 | 240 | 1291 | 382 | 0 / 47 |

At price 1 on the changing load, tracking error fell from 720 to 524. But 28 units of movement including teardown, 95 decisions and 73 model evaluations spent **exactly the 196 saved**. At price 8 even the tracking error rose to 724. The alternatives have different proposal laws; this is not an isolated test of better timing on the plant.

Without a model, abstain rather than treat an unobserved alternative as free. At a one-tick delay, a steady and a reversing plant have the **same entire delivered prefix** through tick 48 under command 20. At tick 48 the physical losses for commands 20 versus 18 are 0 versus 2 in the steady plant, but 5 versus 4 in the reversing one. Even the sign of the loss difference cannot be read from that prefix. A later observation of the chosen action is not a measurement of the unchosen one.

**Keep the balance beside the examples, not in the public kernel.** The two hosts share a comparison, not a sensor, gain, ladder, price or grant. Reusing those three operations made the missing input visible; it did not earn a general-purpose controller.

## What survives four handoffs?

`cargo run --locked --offline --release --example notice -- --chain` gives four receivers the **same jobs**. Each link decides before the minute starts. If it sends, it forwards the model its sender already held; a model can cross only one link per minute. After the jobs arrive, the link adds its job bill minus its immediate sender’s job bill to its balance, flooring at zero. The first link is the original notice experiment. A recipient chooses when to forward, not which jobs to serve.

Two bills answer different questions. The trigger prices falling behind **one neighbor**. The reported stale bits compare each recipient to **the current source**, before notice fees. The chain total pays four job bills, not one. To isolate the cost of forwarding and delay at equal service, subtract four copies of the source bill. These are prediction and notice bits, not CPU time, worker rent, or lost jobs. There are no caller settings; four levels, one hop per minute, the predictor, streams and link prices are experiment choices.

| Scenario | Notices at levels 1 → 4 | Stale bits above source, levels 1 → 4 | What it cost |
|---|---|---|---|
| Recorded week; each notice costs 256 bits | 26, 10, 7, 5 | 6,791; 7,243; 7,485; 7,749 | 1,004,875 bits across four receivers; 240,830 for one informed receiver. Excess above four informed receivers: 41,556 bits. Always forwarding costs 11,288,526; never forwarding costs 1,202,648. |
| Same week; only link 2 falls to 1 bit | 26, 26, 9, 6 | 6,791; 7,194; 7,217; 7,492 | 1,002,535 bits. The cheap link passes as many notices as its sender instead of filtering most of them. It changes nothing upstream, but the two downstream links both send more. |
| Steady draws; each notice costs 16 bits | 4, 4, 4, 4 | 56; 122; 186; 257 | 977,374 bits, 877 above four informed receivers. Equal notice counts do not imply equally fresh views. |

**Following the reversal, not just counting messages.** The two drawn streams use the same jobs per minute, seed and draws; only the class labels reverse halfway through one stream. Tag a transmitted source model if its class shares differ from the no-reversal source model at its creation minute. Track that tag with the model, without exposing it to any decision rule. At 256 bits the first changed payload arrives **15, 30, 46 and 66 minutes** after the reversal. Making only link 2 cheap changes these to **15, 16, 30 and 46** with the same three notices per link. Always forwarding takes 1, 2, 3 and 4 minutes; never forwarding stops at the first link. With a 4,096-bit price the last receiver waits **473 minutes**.

On these streams, pricing local notices can damp message traffic **and increase distance from the source**. Neither observation alone establishes that the chain is better. The controls use one recorded week and two draws based on it; the source predictor is a benchmark, not an oracle. Bills and their differences are rounded after summing, so displayed integers need not add exactly.

## From a forecast to eight service slots

Run `cargo run --locked --release --example notice -- --battery` from the root. The input is the first recorded hour. The intervention is constructed: in one copy only, exchange labels B and D from minute 31 on. The totals agree in every minute by construction. The forecasts need not: when minute 31 ends, the sender has seen seven jobs in D that would otherwise have belonged to B.

Four desks forecast **all** offers, served or not. In the chain, only a notice can replace a forecast. The priced rule uses past bills to decide when to take the neighbor’s forecast. Before each minute, the last desk divides eight slots by forecast weight as in `branch_capacity`. Each slot serves one job of its kind; spare slots cannot change kind and excess jobs expire. Service does not affect arrivals or messages.

| Rule at 16 bits per notice | First changed forecast at last desk | Prediction + notice bits at all four desks (rounded) | Jobs served at last desk out of 742 |
|---|---:|---:|---:|
| Hold the initial equal shares | Never | 5,936 | 293 |
| Send on accumulated extra cost | 8 minutes after swap | 6,007 | 324 |
| Send every minute after the first | 4 minutes after swap | 9,050 | 341 |
| Learn locally from all past offers | 1 minute after swap | 5,000 | 356 |

At minute 39 the priced desk assigns `[3, 0, 1, 4]` instead of `[3, 3, 2, 0]` in the unchanged copy. It serves 31 more jobs than holding but spends more bits. Pass `4096` after `--battery` and it never sends, matching hold.

**The delay belongs to forwarding.** Give each desk the same start, clock, rule and tie order as the sender, and let it learn from all offers. Each minute it selects the same forecast from identical scores, then updates them on the same jobs. No notice is needed. The local forecast changes at minute 32 but the slots first differ at minute 33. A bill or capped completions alone need not reveal those offers. The bit totals do not price four copies of the history or six candidate scores per desk per minute.

## Can one more reading put a slot to work?

The forecast example scores all arrivals. A desk that sees only completions has a different problem: when a class fills its grant, the desk does not know whether anybody was turned away. Service is the smaller of the offered count and the grant. Moving one slot costs one completion if the donor filled its grant and adds one if the recipient had more offers than slots.

**Why the finite check covers the eight-slot desk.** The [Rust test](../../../examples/notice/probe.rs) `matches_direct_service_even_at_zero_grant` compares the computed change with the difference in actual capped service. It tries every legal donor and recipient grant pair and offers `0..=9` for both classes. Every grant before and after the move is at most eight, so clamping each of the two offers to nine preserves capped completions, whether the donor filled its grant, and whether the recipient strictly exceeded its grant. The other classes' contributions cancel because their grants do not change. This covers every representable offered count for this desk; it does not preserve the offered total or justify the same test range for larger capacities.

**What the desk cannot tell from totals.** Give each class two slots. Both `[2, 1, 2, 20]` and `[20, 1, 2, 2]` offer 25 jobs and complete `[2, 1, 2, 2]`. Moving B's unused second slot to D serves one extra job in the first row and none in the second. Ask intake for `D arrivals > 2`. Since D filled both slots, a timely **no** means exactly two D jobs arrived; a timely **yes** means at least three. Either answer settles the transfer for that minute, not the next. A yes does not give the exact count or settle a transfer to A: `[2, 1, 2, 20]` and `[19, 1, 2, 3]` agree on the D bit, yet only the latter would use an extra A slot. The same Rust file's `one_bit_separates_only_its_question` checks the collision and refuses late or mismatched replies. Without a matched reply, the desk cannot tell whether D overflowed.

**When is the action known but the queue still unknown?** In a finite counterfactual, fix grants `[2,2,2,2]`, completions `[2,1,2,2]`, and an independently known total of eight offers. Exactly one excess offer went to A, C or D. The two allowed actions give B's unused slot to A or D. Require service of **all offered D jobs**, then maximize total completions, breaking ties toward A. Serving two D jobs is not the same as serving every D offer. The same free observations require opposite actions in the A-overflow and D-overflow worlds. With a timely D-overflow bit, “yes” selects D and “no” selects A without distinguishing A from C. Zero bits cannot decide all three worlds, so one is the cheapest sufficient read under a per-capture tariff.

The [finite replay](../../../examples/notice/decision.rs) gives each policy four class captures over four completed minutes, with the excess respectively in A, C, D, D. Every scheduled bit is from its own minute; the bit policies differ in placement, not age. Asking about D every time certifies **4/4** actions; rotating A–D certifies **2/4**; fixed A certifies **1/4**; buying all four counts in the first minute certifies **1/4**. Every certified action meets the D floor. The rest abstain rather than guess. This tariff charges one capture per class even for a whole count; it is not a measured bit or CPU price. At seven offers, no extra tap changes the decision. With four D offers, even a full read cannot make either action feasible: neither gives D four slots. A reported total below seven contradicts the completions instead.

Run `cargo test --locked --offline --example notice protected_decision_fiber`. These are synthesized offers using the desk's actual receipt semantics, not an independent queue deployment. The result certifies a decision for the minute observed, not the next one.

The replay below asks a separate empirical question: whether past readings help the desk serve more jobs later.

```sh
cargo run --locked --offline --release --example notice -- --slots
```

The [replay](../../../examples/notice/slots.rs) uses the [recorded Google week](replay.md#the-data), then reports the last six days with day-one history retained and the constructed swap hour as a diagnostic, not a second recording. All arms start with two slots per class, keep at least one, and can move at most one before each minute. A move needs a strictly positive lower bound on extra completions over the preceding 60 completed minutes (fewer at startup); class order breaks ties. Each desk observes its **own** completions. Unresolved overflow stays a range, not zero. The bound describes those past minutes, not what the next minute will bring.

Every fourth minute the three metered arms arm one bit before intake: **Fixed A** always asks about A, **Cyclic** rotates A through D, and **Directed** asks where the most past next-slot outcomes remain unresolved at that class's current grant. Each attempt pays for one capture and one request even if no answer is usable: of every 16 attempts, the 15th arrives late and the 16th is lost. This is a model of capture and delivery, not a measurement of wire bytes or CPU time. **No read** uses completions alone; **Full history** receives all four counts after each minute under the same move rule. It is a reference with more information, not a bound using future arrivals.

| Observation rule | Served in the week `[A, B, C, D]` | Attempts / timely replies in the week | Served, last six days | Served, swap hour |
|---|---:|---:|---:|---:|
| No read | 52,000 `[19,092, 16,624, 15,328, 956]` | 0 / 0 | 44,600 | 293 |
| Fixed A | 59,961 `[34,465, 16,624, 8,103, 769]` | 2,520 / 2,206 | 51,410 | 302 |
| Cyclic | 59,161 `[27,347, 22,942, 8,103, 769]` | 2,520 / 2,206 | 50,667 | 290 |
| Directed | 59,161 `[27,347, 22,942, 8,103, 769]` | 2,520 / 2,206 | 50,667 | 290 |
| Full history | 60,349 `[30,996, 15,854, 12,730, 769]` | Four counts per minute, not metered bits | 51,778 | 307 |

The evaluator sees all 150,331 offers. **Directing the reads did not pay here.** At the same capture and request count it matched Cyclic and served 800 fewer jobs than Fixed A. In the swap hour it served three fewer than no read, before charging for 15 attempts. Fixed A beat no read by 7,961 jobs for the week but served 7,225 fewer C jobs and 187 fewer D jobs. A one-slot floor preserves a chance to serve, not the same number served. These are expiring jobs and simulated deliveries, not a test of a live policy.

**Could the desks tell whether A should have given C a slot?** Over the last six days `[3,2,2,1]` beats `[4,2,1,1]` by 116 jobs (51,526 against 51,410). The difference each minute is `[C ≥ 2] − [A ≥ 4]` on offers. In 135 four-minute blocks the [paired replay](../../../examples/notice/slots.rs) trades one C job for one B job between the last two minutes. C drops from two to one where its partner already had at least two. Each minute's total and each class's two-minute total stay fixed. Neither minute is probed and B and C stay full under all three metered desks. Every grant, completion and reply agrees, yet the transfer now **loses 19** jobs (51,391 against 51,410).

To read both thresholds from completions alone on *any* input, grant A at least four and C at least two. Otherwise offers just below and at the missing threshold look alike. With one slot required per class, only `[4,1,2,1]` works. Measuring that way would have served 51,233 on the recorded six days, 177 fewer than holding Fixed A. This third grant settles the historical comparison, not tomorrow's choice.

**Could better questions move another slot?** All three metered desks move a slot from C to A at minute 1, counting from zero. D gives one to B at minute 5 for Cyclic and Directed (`[3,3,1,1]`), or to A at minute 9 for Fixed A (`[4,2,1,1]`). With those openings, even perfectly targeted, timely probes every fourth minute cannot justify a third move that week.

Until a third move, no completion exceeds its class's settled grant, even in the opening rows. Each guaranteed gain therefore needs a probe: at most 15 per hour. Only A and B can donate. Whenever offers reached a donor's **settled** grant, the desk must count a possible loss, even if the grant at intake differed. In every full window A and B reached those grants at least 29 and 21 times for Cyclic and Directed, 18 and 27 for Fixed A. The [replay test](../../../examples/notice/slots.rs) checks the shorter startup windows too: losses cover all probe opportunities, and a tie cannot move a slot.

Freezing each desk after day one saves **2,160 attempts** and matches continuing service in every class over the last six days: **51,410** jobs for Fixed A and **50,667** each for Cyclic and Directed. The evaluator uses offers the metered desks cannot see.

**Can a live desk skip those probes?** To match Fixed A’s grants on *every continuation*, even past the recording, it must still arm A at all **1,890 timely opportunities** on that six-day path. Assume the same delivery clock, only its own completions and one probe armed before intake, no offer totals or later access to the row. Late and lost replies need not be captured.

At any timely opportunity, replace that minute’s offers by `[4,1,1,1]` or `[5,1,1,1]`, then repeat the lower row. Without the A bit the two histories look identical until grants differ. Only A can show a guaranteed gain, and only B can donate to it. In the low case Fixed A’s score is A yeses minus B fills: at most 15 against at least 26 after one old row expires. Each further expiration changes it by at most one. It reaches zero within 60 minutes, while the extra yes still counts. At the first tie only the high case moves. The desk must decide to ask before it can tell the recorded row from either alternative.

**How long does one question pay?** Change only Fixed A’s second probe: ask about C at minute 4, then return to A. A finishes two jobs in three slots, so its answer was already known from completions. C fills its one slot; the probe reveals a second job. At minute 5 D restores C’s slot and `[3,2,2,1]` holds for the week. Service rises from **59,961 to 60,066**: C gains 7,223 jobs, A loses 7,118. Restart both desks every 1,440 minutes with equal grants, empty history and a fresh probe clock, and the same change **lowers** service from **60,074 to 60,037**. The replay matches attempts and timely replies within each comparison. These are two ways to run the same recording, not independent weeks.

## When should a part keep a slower history?

`cargo run --locked --release --example notice -- --scales` separates **keeping a fractional remainder** from **creating a slower scale**. Two pairs of classes each receive four whole jobs and four slots per tick. Within each pair, demand shifts by a quarter-job per tick toward one class and away from the other. The source keeps the signed remainder and transfers a whole job when it reaches one. Every policy gets the same integer jobs. Slots can move within a pair only. Queues carry over; the experiment ends after 48 ticks, with no free drain.

The receiver sees the previous tick’s source rate, *not* the source's remainder, today's arrivals or its own queues. In the coarse control that rate is rounded to whole jobs, erasing every quarter-job change while **leaving the jobs unchanged**. Three constructed traces keep total demand fixed: persistent bias in both pairs; equal-size fluctuations that reverse each tick; and a persistent bias that switches pairs every 12 ticks and returns. No rates, spans or thresholds were fitted to the results.

| Rule | What it keeps and when |
|---|---|
| Immediate | Round the latest rate to whole slots. No memory of a fractional shortfall. |
| Shallow | Apply the latest rate and carry the unspent fraction forward, one signed remainder per pair. |
| Always | Same remainders; use the mean of the last **completed** four-reading block. Keep the latest rate until the first block is ready. |
| Local / Global | Same remainders. Two consecutive equal, nonzero readings qualify a pair. Local keeps a block only for qualifying pairs; Global keeps both if either qualifies. When the condition stops, discard the block, including its last mean. No recording or replay while absent. |
| LocalHot | Same decisions about *when to use* a mean as Local, but continuously pay to update both blocks. On reactivation the block need not be rebuilt. |

Births count initializations separately from subsequent residence. Each occupied block costs one update per tick, even before it can supply a mean. The printed mask shows residence, not merely use; the binary digits correspond to the two pairs. Cold reads count decisions that request a slow mean before one is ready and therefore use the fast reading. Detectors run even when no block exists. These are logical state and operation counts, not heap bytes or CPU timings. The fixed-capacity replay reserves room for both histories. No caller settings; the four-reading span and two-reading detector are study choices, not optimality claims.

| Exact quarter-job readings | Immediate: served / wait | Shallow | Always | Global | Local | LocalHot |
|---|---:|---:|---:|---:|---:|---:|
| Persistent | 360 / 552 | 382 / 90 | 382 / 90 | 382 / 90 | 382 / 90 | 382 / 90 |
| Canceling | 384 / 0 | 384 / 0 | 384 / 0 | 384 / 0 | 384 / 0 | 384 / 0 |
| Returning | 372 / 276 | 382 / 78 | 381 / 107 | 379 / 127 | 382 / 78 | 381 / 87 |

Wait is summed in job-ticks; 384 jobs were offered in each row. For persistent drift, Shallow saves 462 job-ticks of waiting for 44 slot transfers and 94 carry updates. If only wait and transfers are priced, that pays below **10.5 job-ticks per transfer**; at 11, acting costs 22 more than holding. With rounded readings **all six arms match Immediate on service, wait and movement**. With exact but canceling readings the signal is visible but warrants no change.

When the bias returns, Local starts four blocks, retires three and charges 47 block-ticks; Global also starts four, but charges 90 block-ticks and incurs 49 more job-ticks of waiting. Keeping Local's blocks hot costs 94 block-ticks and two births; it saves four transfers but waits nine job-ticks longer. Cold starts are not always worse: during warm-up the controller uses the most recent reading rather than an older mean. The [catch-up experiment](unattended.md#can-surprise-choose-when-to-compare) took the other route and replayed the skipped work: most skipped shadow updates had to be paid for later.

**On these inputs the cheaper answer was to remember the fraction.** Shallow matched Local's aggregate service, waiting and movement in every case without detectors, block births or block updates. Local beat a global switch on returning drift, but did not earn its cost against Shallow. No live timing, long-running jobs or general limit on the usefulness of another scale follows from this comparison.
