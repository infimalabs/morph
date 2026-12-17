# Start with one feedback loop

Start with **leave the current rule alone**. What does it cost when that rule misses? A feedback loop earns its place only if it can observe something in time to change a permitted action and improve the outcome after paying for the change. The evidence here is from replays and simulations: no live operator has been shown to need one fewer tuning knob. [What would establish that?](#when-can-the-operator-stop-setting-a-timeout)

The [local test tour](tour.md) separates two smaller decisions: which required check to run first, and when to report completed checks. Neither changes the check set or controls worker retention.

Try one without choosing a ratio. [Prepare the Google and Helios recordings](README.md#replay-recordings), then replay both from the repository root:

```sh
cargo run --locked --release --example flux -- --review-clock
```

**Read one Google case first:** with immediate worker readiness and free moves, the adaptive clock made far fewer decisions than the fixed clock, yet cost more than that clock or the reserve trained on three days. But it cost **less** than keeping its own first choice. [What did those extra reviews buy?](research/recursive/review-clock.md#what-if-i-keep-the-first-choice)

## Follow one decision

1. **Observe.** Each minute the pool sees new jobs and its outstanding queue. Arrivals are recorded. In the model, a ready worker can finish one job that minute; a newly requested worker cannot help until its warm-up ends.
2. **Compare settings.** The **spare-worker allowance** is how many excess workers the pool may retain. The **review interval** says when to reconsider it. The **history length** says how much past work the chooser scores: here, the preceding 240 minutes, regardless of the interval. At a review, five simulated pools advise which allowance would have cost least. That recommendation is not permission or ready capacity. The model allows requests under its pool rule and carries the real replay state forward, including outstanding jobs and readiness dates. A held allowance can still start and release workers as demand changes.
3. **Observe the effect.** A requested worker becomes ready only after warm-up; a job counts as completed only after service. The adaptive clock reviews again in one minute after a setting change; after an unchanged choice it doubles its wait, up to 240 minutes. Future arrivals cannot trigger an earlier review.
4. **Compare bills.** Days 1–3 select a fixed review interval and a fixed allowance separately. All policies start day 4 from the same state, serve the same arrivals through drain and pay for the final release. The model charges for worker-minutes, job-minutes of waiting and workers started or stopped, each at its stated price. The adaptive clock makes both an allowance decision and a timing decision at each review. The service bill excludes the work of updating five comparison pools and making those decisions; charge it separately before calling a policy cheaper in use.

On Google, with a move price of one and immediate readiness, the adaptive clock was cheapest among the original four policies before decision fees. Across all 16 warm-up/price combinations it beat the trained fixed clock only **twice**. Start with the held setting or fixed clock; use the extra loop where its *net* result earns it. [Which review fees change the choice?](research/recursive/review-clock.md#should-the-chooser-schedule-its-own-next-review)

**A useful setting need not stay useful.** Keep the cost of reaching the next setting beside the cost of running at this one. In a [matched switching-rate simulation](research/recursive/governor.md#when-does-changing-the-step-size-pay), a local rule beat a trained fixed step at fast changes when movement was free, at slow changes when it cost one, and at none of the tested rates when it cost eight. The local rule lost to the trained step **in aggregate at all three prices**. On stable plants, leaving the command alone delivered the same service without paying to check.

On the [unattended replay](research/recursive/unattended.md#total-cost-beside-total-benefit), the service saving depends on the comparator: leaving the initial reserve alone is not the same as picking the best fixed reserve afterwards. Neither bill includes the work of maintaining shadow pools.

### What changes the decision?

- **Placement.** On a known 64 × 8 grid, [fixed stripes](research/recursive/ticket.md#what-the-finite-blocks-say) put exactly one of every 512 consecutive tickets in each slot–shard pair. They balance ticket counts, not bytes.
- **One more reading.** Two hidden signs give the same reading at rest. [Moving the probe](research/recursive/six/parts.md#when-does-more-precise-state-change-a-control-decision) reveals the sign at every price. At move prices 0, 1 and 8 the total bills are 4, 8 and 36; holding costs 8 throughout.
- **History.** [Forecasting from all past jobs](research/recursive/notice.md#who-pays-less-for-a-better-forecast) cost fewer bits than choosing among windows on steady draws. On a stream with a reversal, all three sets of windows beat both the full history and the last minute alone. These are the host’s forecast costs, before paying for updates or notices.

### Can three ready workers finish in two ticks?

Four unit jobs must finish before a fifth can start. Both dividing the
work by three and counting the longest chain suggest a lower bound of
two ticks. **Three are necessary:** four predecessors cannot fit in
the first slot. If only job 4 must precede job 5, two ticks suffice,
but starting jobs 1, 2 and 3 together still takes three. Start 4 in
place of 3 and finish with 3 and 5.

[OpenAI, Theorem 1.1 and §§2–3](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/A-polynomial-time-algorithm-for-three-machine-unit-job-scheduling-September-24-2026/paper.pdf)
give a polynomial algorithm for a known nonempty acyclic graph of
nonpreemptive unit jobs on three identical machines. The
[formal scope](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/lean/docs/124.md)
includes minimum finish time and feasibility by an integer deadline
from one to the job count. No release dates, setup, extra resources
or communication delays enter that model.

**Keep just the unfinished set for small graphs.** The paper fills
empty slots with isolated jobs and splits around triples. With five
jobs and a deadline of at most five, every padded subset fits its
description budget: at most 15 jobs, each named by two rank bounds.
So split at the first slot alone. Try one to three jobs with no
unfinished predecessor, fill spare places implicitly, and add one to
the shortest remaining schedule. An empty slot can only delay completion.
This needs at most 32 real job sets here, exponentially many in general.

The [replay](../tests/research_witnesses.rs) compares that finish time
with every assignment to five slots on all $2^{10}$ subsets of edges
$i\to j$ with $i<j$. It checks the chosen schedule against the original
edges and capacity, not just the time. Run
`cargo test --locked --offline --test research_witnesses three_ready_workers`.
Use this as an offline comparison, not a replay of the full polynomial
algorithm or a promise about live deadlines or worker fees.

### When does finishing sooner cost more?

Three independent jobs become eligible at time zero. A fourth needs
all three results. With unit jobs and three ready workers, the first
three run together and the last finishes at time two. A dependency
chain of length two rules out anything faster.

Now start cold. Give each worker one tick to warm up. Charge one each
for a worker-tick (including warm-up), a tick spent eligible but waiting,
and a start or stop. No interruptions or observation fees. The cheapest
offline schedules release each worker as soon as its last job ends:

| Finish by | Durations before the one-tick join | Workers started | Worker ticks + wait + moves |
|---|---|---:|---:|
| 5 | 1, 1, 1 | 1 | 5 + 6 + 2 = 13 |
| 4 | 1, 1, 1 | 2 | 6 + 4 + 4 = 14 |
| 3 | 1, 1, 1 | 3 | 7 + 3 + 6 = 16 |
| 4 | 2, 2, 1 | 3 | 9 + 3 + 6 = 18 |

With two long jobs both must start at time one to meet four, leaving
the third job no slot unless a third worker starts. The
[replay](../tests/research_witnesses.rs) tries all integer job starts
before the deadline and all held counts zero through three each tick.
Keep busy workers first, then idle ones: replacing a retained worker
only spends moves and loses readiness. Thus adjacent counts $a,b$
give $\min(a,b)$ ready workers and $|a-b|$ moves. Include zero at
both ends. Run `cargo test --locked --offline --test research_witnesses a_join_deadline`.

**No arrivals need not mean no action.** Request one worker at zero
for one queued unit job. It is ready at tick two, but permission to
serve arrives at three. Jumping straight to three loses the distinction
between a ready worker waiting on permission and a pending start.
Stop at each reply, readiness change, service boundary or scheduled
decision. Between events, carry the queue and outstanding dates and
multiply the unchanged charge per tick by the gap. Here that gives
one start, three ticks each of waiting and holding, one service tick
and one stop: nine. If permission arrives at one, serve at two and
pay seven. This works for these fixed events, not a rule that can
change its mind at an unexamined tick.

## How close does one unchanged rule stay?

The [core example](../src/lib.rs) starts with odds of 1:2 and multiplies them by six. The same preference is now 3:1, a log factor of `ln(3)`, or shares of 3/4 and 1/4. In eight slots that gives six and two. On those fixed boundaries slot six (counting from zero) is the first slot of the second cell; its cell and offset recover the original slot. This is a reason to share a library across callers: composition, allocation and lookup agree without each caller inventing rounding rules. Shares alone cannot recover the original total. Likewise the [skin, disk and bulk](research/identities/ball.md) of one ball have different measures at the same cut, not three independent observations. Neither identity predicts which decision will be fastest.

| One rule, unchanged within the comparison | How close? | What the number leaves out |
|---|---|---|
| [Unattended pool, one recorded week](research/recursive/unattended.md#result), different startup and move prices | A lower total than the fixed station selected afterwards did not mean a win at every price. | Worker-minutes include workers, waiting and moves, not the work of evaluating shadow pools. |
| [Spare workers from measured arrivals](research/recursive/menu.md#the-worst-single-run), ten streams from one recording | Add a stream’s twelve bills before computing its gap. That pooled gap hides a worse individual run. | Ordinary proportions nearly matched plastic powers. Measuring arrivals mattered more than the choice of ladder. |
| [240-tick governor on generated streams](research/recursive/menu.md#what-carried-over) | The worst individual run was further from the reference than the worst stream or the combined bill. | The reference also permits daily hindsight. These are generated streams, not independent deployments. |

Closeness alone is not service. In the [paired sensor trial](research/recursive/plastic-selector.md#can-a-lag-test-distinguish-rattling-from-its-shuffled-twin), adding a reversal count to a lag measurement shortened the average delay **among timely alarms**. It also raised two false alarms on shuffled inputs where the lag measurement alone raised none. A lower bill under the trial’s prices can still fail a requirement of no false alarms. Likewise, one correct forecast after a change is not sustained recovery.

For a new changing workload, freeze the rule, eligible rivals, costs, acceptable gap and minimum useful service **before** seeing the test stream. Run through changes without regime labels, resets or manual retuning. Report the per-profile gap to the best equally informed, budget-eligible rival, its median and worst value, and the worst individual episode. Use absolute differences when the reference cost is zero; label a hindsight choice separately. Show recovery to sustained service on first visits versus returns, count missed visits and false interventions during quiet time, and charge reads, decisions and moves. Keep an order-destroyed twin: success on both tapes is not evidence that memory helped. Leave quantities in their own units when the caller has supplied no exchange rate.

## Are the parts sharing slots or passing news?

**Sharing slots:** A grant to one branch leaves fewer slots for its siblings. In the [capacity example](research/handbook/capacity.md#what-the-controls-distinguish), three branches request 16, 12 and 4 slots from a pool of 40. Granting those requests leaves eight slots unused. Filling the pool instead grants 20, 15 and 5: every branch gets more than it requested. A request is not permission to spend. If 12 slots are already committed and the host now offers 11, the allocator refuses to issue new grants; shrinking the numbers would not release the work.

**Passing news:** Forwarding a forecast does not take jobs away from another receiver. In the [four-receiver replay](research/recursive/notice.md#what-survives-four-handoffs) all four score the same jobs. Each link sends when its past loss from using an old forecast reaches the message price. At 256 bits per message the receivers paid less in total than by never sending. The fourth link sent far less often than the first, yet its forecast fell *further* behind the source. Fewer notices do not establish better service. If the receiver cannot price either stale information or delivery, show the tradeoff rather than letting the sender choose a price on its behalf.

## Point the loop at another outcome

Suppose an agent handoff sometimes comes back for missing context. Before each handoff, predict an observable event: **will it be returned for clarification before the agreed deadline?** A return assigned probability 1/8 costs three bits of surprisal; the same return at probability 1/2 costs one. Neither measures a person's or an agent's private experience.

A candidate action is to attach one extra context item to the **next eligible** handoff. Its effect is the subsequent need for clarification, not whether the sender emitted fewer alerts. Score *every* handoff, including silence, against the same deadline and event definition. Compare with attaching nothing and attaching the same item every time. Count delivery, attention and delayed or missed clarifications. If permitted actions cannot affect the outcome, improve the forecast or keep the current policy; don't add a controller. This is a proposed use, not measured agent behavior. The [one-bit notice experiment](research/phase/salem/exchange.md) shows the distinction: advance information can improve a prediction without acting on the system at all.

**What the host must supply:** the unit and timestamp of the observation, the service obligation, permission to act, and the real shared capacity. Reuse a split rule at each level if useful, but [pass children their actual shares](research/handbook/capacity.md#one-split-operation-at-the-root-and-its-children); never grant each the parent's whole budget. Hold the last safe setting if observations are unavailable or too old to show the last action's effect. If a trial move persistently worsens the outcome, withdraw its authority rather than moving harder. In the [wrong-direction control](research/recursive/governor.md#which-feedback-earned-its-keep), all four rules stayed under the cap and stopped oscillating—at 24 units of service against a target of 64.

An exact representation and a good policy are separate results. With a restricted sensor, a plastic reading before and after one known golden step [recovers six integer coefficients](research/recursive/six/parts.md#readings-taken-while-it-moves). If the coefficients are already readable, no step is necessary. The field degree of twelve when all conjugates are included does not give twelve measured directions. For control, ask which two states need *different permitted actions*. If both get the same action, telling them apart more accurately has bought no decision benefit.

For a working interface, see [when to send an update](research/recursive/trial-interfaces.md). A model receiver and the project's own test tour share a price test, but retain different clocks, units and delivery obligations.

In the [matched control experiment](research/recursive/six/parts.md#when-does-more-precise-state-change-a-control-decision), binary64, two exact counts, six coefficients, and a prepared hold interval with a current count issued the same ordinary commands across 2,560 simulated plants. The interval arm used no multiplication per update. At a deliberately close threshold, all three exact arms moved where binary64 held, **increasing** the bill by 1, 3, or 17 at move prices 0, 1, or 8.

In a separate hidden-demand experiment, all four arms could buy a second reading. At those same prices, probing cost 4, 8, or 36 against 8 for holding. Access to the second reading, not extra coefficients, made probing pay when movement was free.

## Can a worker make a good hold without predicting the next job?

Yes. Suppose two queues look identical through noon: same past arrivals and same idle worker. In one queue a job arrives at 12:01; the other stays empty for an hour. A reader of that history must give both the same forecast (or the same distribution of guesses). Keeping the worker briefly can still be economical across such cases. It buys the *option* of serving without a restart; it need not name the queue that will use it.

| Question | What the replay actually established |
|---|---|
| How much does it cost to **keep** a worker after service? | The [public weeks](research/coordination/hold/public.md) compare each series with its own cheapest fixed rule. Pooled excess can hide a worse individual series; counting jobs instead of occupied minutes can saturate the worker and hide the difference between policies. |
| Can a timely signal pay for a short **hold**? | In the [generated due-receipt replay](research/coordination/readiness.md#can-a-due-task-receipt-qualify-one-ready-worker-at-release), two justified holds cost less than immediate release at the stated tariff. A receipt received after release is not a forecast, and absent coverage cannot certify an empty queue. |

**Keep the option to check and switch.** Set the largest acceptable steady-state cost and say which distinction a check should recover. Keeping the option does not require a switch or a deliberate mistake.

**One exact timing comparison.** Consider 12 one-minute slots numbered 0–11. The right setting starts at 0; on the change-and-return trace it is 1 only in slots 2–4. On the quiet trace it stays at 0. No policy gets a change notice or a reset. A check reveals the current setting in time to apply it in that slot; without a check the last choice stays in force. Give every policy the same storage budget (one setting bit, one next-check slot and a count up to three) and at most three checks. The periodic policy checks at 3, 7 and 11. The other checking policy starts at 3 and waits two slots after a switch or four after no switch. Charge one unit per check and per switch, and four per slot with the wrong setting.

| Policy | Change and return: checks / wrong slots / bill | Quiet: checks / wrong slots / bill |
|---|---:|---:|
| No checks | 0 / 3 / 12 | 0 / 0 / 0 |
| Periodic | 3 / 3 / 17 | 3 / 0 / 3 |
| Shorter wait after a switch | 3 / 1 / 9 | 3 / 0 / 3 |

Both checking policies switch first at 3. The shorter wait catches the return at 5; the periodic policy is still wrong at 5 and 6. On quiet input neither switches, and leaving the setting alone costs less. These prices and slots are chosen for the example. It tests the cost of checking in a model with instant, accurate readings and instantaneous switches, not a worker-pool rollout or a win over every fixed interval. For a worker trial, also count missed changes, detection and recovery delays, and needless actions. Earlier recovery can earn the checking cost only if service and the steady-state budget both hold.

## When can the operator stop setting a timeout?

An option costs something even when nobody exercises it: a worker is paid to stand ready, a model consumes resources to stay current, or a person reads an alert. Before buying the option, name the two actions the next reading could distinguish.

Ask whether the host can release **one ready, idle worker** without ending a work session or taking capacity away from ongoing work. The [standby price](atlas/host.md#hoststandby--when-a-spare-pays) gives the break-even question: compare idle rent with the cost of restarting and making a job wait.

Require a [joined reading](research/coordination/readiness.md#can-a-due-task-receipt-qualify-one-ready-worker-at-release): independently observed eligibility, readiness and release selection at the same boundary. Arrivals alone do not measure idle rent, restart delay or readiness. A synthetic advisory is not permission to act.

**First live trial, if eligible.** In an opt-in pool, compare the existing timeout and immediate release with a rule that retains the worker only while the idle rent is below the estimated cost of restarting and making a job wait. Collect a week of observations under the existing policy before changing anything. Log which decisions would differ and what work is actually eligible. Shadow decisions cannot show the service an unstarted worker would have delivered. If missed events are costly enough to justify a trial, use comparable work windows and a host-owned off switch:

- Freeze the policy and controls using only earlier measurements. Set a tolerable regression in missed deadlines and wait before comparing, and measure warm-up from start request to the same worker's ready receipt. Keep the same admission, capacity, deadlines, stop and cancellation rules. Start with equivalent workers and queues; charge through final release. Do not fit the timeout after seeing the next burst.
- Record useful completions by deadline, idle worker-seconds, starts and stops, restart delay, observation and decision work, and operator interventions with time spent. Compare steady stretches as well as demand changes. Use the host's prices; if a cost has no agreed price, show the break-even rather than inventing one.
- Retire the manual timeout only if the proposed rule meets the service obligation through an unseen change, needs less operator attention and lowers the net bill against the simpler controls. If the controls already need no attention, claim no attention saving. Missing observations revert to the current rule; cancellation or a lost capacity grant overrides any proposed hold. If the cheaper observation or fixed rule ties, keep it.
