# Keeping many tasks under one hard spending rate

A group of tasks shares an allowance that arrives at a fixed rate: tokens a minute, bytes a second. A call spends some of it, and how much is known only when the call ends. Two questions have to be answered before every call: **may a call start now**, and **whose call is it**. This note answers the first, takes the second from the [budget experiment](budget.md), and measures what each choice costs in overshoot, idle allowance and waiting.

```sh
cargo run --offline --locked --release --example throttle
cargo run --offline --locked --release --example throttle -- files examples/support/snapshot
cargo run --offline --locked --release --example throttle -- files examples/support/snapshot docs/proofs
```

The [experiment](../../../examples/throttle.rs) runs four arrangements on the same tasks and the same calls. The short answer:

- **A shared bucket trades unused allowance for overshoot.** Reserve the largest call and any run of whole ticks stays inside its spending envelope. Admit on the last positive unit and the run may exceed that envelope by up to one largest call less one unit.
- **Continuous work can use the full long-run rate.** With the burst caps proved below and work always waiting, nothing is discarded; the difference between cumulative spending and arrivals stays bounded. This does not predict utilization of intermittent work.
- **A resetting window can accumulate debt.** On the measured busy trace it spends more than the rate. A burst spanning a boundary spends two windows' allowance in ten ticks. Constant-cost calls below give a separate proof of unbounded excess.
- **A separate allowance per task throws away the share of whoever is idle.** One idle task costs about a tenth of the allowance in the eight-task control.
- **The cap is a promise about costs, not an enforcement mechanism.** A 640-unit call exceeds the stated maximum of 64. Both shared policies then exceed their envelopes, and its task waits several times longer than without it.

## The setting and what is counted

Time runs in whole ticks. Each tick receives an integer allowance $R_t$, then runs calls serially; no calls overlap. A call reports its cost when it finishes. The envelope and wait proofs assume $1\le c\le C$: every admitted call consumes at least one unit, so the admission loop ends. The envelope accounting still works with finitely many free calls per tick, but an unlimited stream of free calls need not advance time at all. Buckets and owed balances start at zero unless a comparison explicitly shifts the starting level. Spending and waits below concern completed ticks, not parallel calls in flight.

After each call, charge the actual cost and test admission again. The tick ends when no work remains or no call can start. The four arrangements use different admission tests:

| Arrangement | A call may start when |
| --- | --- |
| **Reserve** | at least $C$ is in hand. One allowance for all tasks. |
| **Debt** | anything at all is in hand. The call may overdraw. One allowance for all tasks. |
| **Fixed window** | the count for the current window of $w$ ticks is below the window's allowance $wR$. The count starts again at every window; nothing carries over. |
| **Separate** | the task's own allowance, fed at its share of the rate, holds at least $C$. No task can use another's. |

Whose call it is, in the first three, is decided by the budget experiment's rule **charged after** unless a table says otherwise: serve the task owed most in spent units and settle the true cost afterwards. The [same code](../../../examples/budget/rules.rs) serves both experiments. A task with nothing to do, or a finished file, receives no calls, is left out of the pick and keeps its balance. The [idle note](idle.md#in-the-budget-and-throttle-experiments) proves the limit that then holds under one allowance, 444.5 units for these eight tasks, and sets every such row beside the same run with the balance handed on.

Every meter is defined once, here, and printed again above the tables:

- **spent**: everything spent, as a part of all the allowance that arrived.
- **excess**: the most by which spending over any run of whole ticks passed $B$ plus the allowance that arrived *after the run's first tick*. The first tick's arrival is already inside $B$. A negative figure means no run came that close.
- **tick, 10**: the most spent in one tick, and in any ten consecutive ticks.
- **discarded**: allowance thrown away at a cap or at a window's end although some task still had work when the tick before ended.
- **held**: the most allowance left unspent at the end of a tick in which some task still had work.
- **wait**: for a task, the most ticks it ended with work still to do between two of its calls, before its first, or after its last. A tick without work does not count, and a wait still open at the end of the run does.

## What is proved

**Reserve.** Let $B\ge C+R_{\max}-1$, where $R_{\max}$ is the largest arrival in a tick. For one shared, work-conserving bucket (keep admitting eligible work until the threshold is no longer met), any choice among ready tasks and any pattern of work:

1. *excess* $\le 0$: over any run of ticks, spending is at most $B$ plus what arrived after the first tick;
2. *held* $\le C-1$;
3. *discarded* $=0$.

*Proof.* The allowance in hand never falls below zero: a call starts with at least $C$ in hand and costs at most $C$. Over ticks $t_1,\dots,t_2$, spending equals the amount in hand after the arrival of $t_1$, plus arrivals after $t_1$, minus anything thrown away, minus the amount in hand at the end of $t_2$. The first is at most $B$ and the last at least zero, which is (1). If a tick ends with work waiting, calls stopped because less than $C$ was in hand, which is (2). Then the next arrival brings it to at most $C-1+R_{\max}\le B$, so nothing is thrown away, which is (3). $\square$

**Debt.** Let $B\ge R_{\max}$. Under the same freedom: *excess* $\le C-1$, *held* $=0$, *discarded* $=0$.

*Proof.* A call starts with at least one unit in hand and costs at most $C$, so the amount in hand never falls below $-(C-1)$; put that in place of zero above. If a tick ends with work waiting, nothing positive is in hand, and the next arrival brings it to at most $R_{\max}\le B$. $\square$

For the same calls and arrivals, set the reserve cap to $B+C-1$ and the debt cap to $B$. If reserve **starts** with $C-1$ more units than debt, the levels always differ by $C-1$: clipping to the respective caps, comparing with $C$ versus 1, and subtracting the same cost preserve that difference. The two measured buckets start **empty** with the **same** cap; their grants need not match. More generally, a shared integer bucket admitting at $\theta\in[1,C]$ can end no lower than $\theta-C$, and when work remains it can hold at most $\theta-1$. Hence its excess and held **upper bounds** sum to $C-1$, not necessarily the measured extrema.

**All five numbers are reached.** After the allowance has filled to 163, calls of 64, 35 and 64 under reserve spend exactly 163 in one tick: excess 0. Calls of 54, 54, 54 and 64 under debt spend 226: excess exactly 63. Reserve holds exactly 63 in the first table below. With the burst cap one unit lower, 162, reserve discards allowance while work waits.

**Longest wait.** Keep every task busy with fixed represented shares and no balance transfers. Use one shared bucket, either reserve with $B\ge C+R_{\max}-1$ or debt with $B\ge R_{\max}$, and arrivals $R_t\ge R_{\min}>0$. Use the owed rule looking ahead $L$ ($L=1$ is charged after, $L=C$ is reserve, refund). For a task of **positive** share $p$, let $\beta,\alpha$ be the [proved spent-unit limits behind and ahead](budget.md#what-is-proved). Then its wait is at most

$$1+\frac{(\beta+\alpha)/p+C-1}{R_{\min}}\ \text{ ticks},$$

rounded down, where $R_{\min}$ is the smallest arrival in a tick.

*Proof.* Let the task be called in tick $t_0$ and next in tick $t_1$. Right after its call it is at most $\alpha$ ahead. While others spend $X$ in total it earns $pX$ and spends nothing, and just before its next call it is at most $\beta$ behind, so $X\le(\beta+\alpha)/p$. The ticks strictly between contain only others' calls. Their spending is the amount in hand at the end of $t_0$, plus their arrivals, minus the amount in hand at the end of $t_1-1$; nothing is thrown away because work is always waiting. Under reserve the first is at least $0$ and the last at most $C-1$; under debt they are at least $-(C-1)$ and at most $0$. Either way those ticks spend at least $R_{\min}(t_1-t_0-1)-(C-1)$, which is at most $X$. $\square$

| Rule for whose call | $\beta+\alpha$ | With 8 tasks, $C=64$ |
| --- | --- | --- |
| Charged after | $C\,(H_{n-1}+1)-1$ | 228.9 |
| Reserve, refund | $C\,H_{n-1}$ | 165.9 |

The meter resets on a call, then counts the end of that same tick if work remains. Between calls at $t_0,t_1$ it therefore records $t_1-t_0$, not just the intervening ticks. Before the first call the initial lag and level are zero; the same spending argument applies to the full intervening prefix. After the last observed call it applies through the final observed tick, without assuming another call occurred. The bound need not be tight. Inactive ticks do not count as waiting in the burst replay. Leaving and returning are outside the proof.

There is **no share-independent finite wait bound** in $n,C,R$ alone. With two positive shares, $C=R=B=1$, all calls cost one and the smaller share is $1/m$. Bounded spent-unit lag forces its long-run call rate to be $1/m$; if every inter-call gap were at most $m-1$, its rate would be at least $1/(m-1)$. The replay's fixed share grid limits which $m$ it represents; for $m=8,64,1024$ the observed gaps are exactly $m$. Zero share or zero refill can preclude service entirely. Even a positive share cannot bypass a reserve cap smaller than $C$.

**Resetting windows.** In an aligned window of width $w$ with allowance $A$, the final admitted call can take spending to at most $A+C-1$. For an arbitrary stretch, sum this bound over the aligned windows it touches; do not treat the resetting counter as a bucket with a fixed burst envelope. With work waiting the shared counter ends nonpositive, so *held* and positive *discarded* as defined here are zero. Erasing debt is different from discarding positive allowance.

Take $R=1,w=2,C=B=3$, one backlogged task, every call costing 3. Each window starts with 2 units, pays 3 and forgets its unit of debt. After $k$ windows spending is $3k$ on arrivals of $2k$. The run from tick 0 through the first tick of the $k$th window spends $3k$ against $3+2(k-1)$; excess grows as $k-1$. In contrast, constant call costs dividing the window allowance incur no overshoot at aligned boundaries.

For continuous work, fixed positive $p$, $R_{\min}>0$ and an owed selector, each complete aligned window spends at least $wR_{\min}$. Between two calls of the task, the others can spend at most $(\beta+\alpha)/p$. At most $2(w-1)$ intervening ticks are in partial windows; a conservative inter-call bound is $1+2(w-1)+\lfloor(\beta+\alpha)/(pR_{\min})\rfloor$ ticks. It says nothing about a fixed spending envelope.

**Separate reserves.** If group $g$ has its own burst cap $B_g$ and nonnegative level, summing its reserve accounting gives an aggregate envelope of $\sum_g B_g$ plus arrivals after the first tick. Compared with a single cap $B$, excess is at most $\sum_g B_g-B$. While *all* groups have waiting work each ends below $C$; when just one has work the others may be full. The total held remains bounded by $\sum_g B_g$, but cumulative discard need not be bounded.

In the exact control $C=1,R=2$, two equal groups each receive 1 and have cap 2 (shared comparison cap 2). If both wait to start until full, four calls fit in one tick, two more than the shared cap. If only one works throughout $h\ge2$ ticks, it spends $h$, the idle group holds 2 and discards $h-2$ while work is waiting elsewhere.

For one continuously busy task per bucket, a positive fixed share $p$, $R_{\min}>0$ and $B_g\ge C$ give a wait at most $\lceil C/(pR_{\min})\rceil$: even starting empty that many refills cover the next reservation. This is a per-task allowance, not a borrowed share of idle neighbors.

## Measured: eight tasks, 100 units a tick

Eight tasks with golden shares, 38.9% down to 1.3%. Calls cost 1 to 64 units, the same sequence for a task under every arrangement. $R=100$, $B=163$, 10,000 ticks. The events in each load are fixed by tick, so every arrangement meets them. The program prints the proved limits first, then each load:

```text run=1 from="proved for every load" rows=0-1,3-8
proved for every load: reserve excess 0, held at most 63, discarded 0; debt excess at most 63,
held 0, discarded 0.
every task always has work
                    spent   excess     tick        10  discarded   held   wait of each task, largest share first
  reserve          99.99%        0      159      1061          0     63       3     4     6     9    14    23    33    52
  debt            100.00%        0      160      1063          0      0       3     4     6     9    14    22    33    52
  fixed window    102.03%    21149     1062      1062          0      0      10    10    10    10    20    20    40    50
  separate         99.96%      223      310      1215          0    465       2     3     5     7    12    19    30    48
```

```text run=1 from="proved for every load" rows=10-13,15
the largest share has nothing to do from tick 2500 to 5000
                    spent   excess     tick        10  discarded   held   wait of each task, largest share first
  reserve          99.99%        0      162      1061          0     63       3     4     6     9    14    22    33    54
  debt            100.00%        0      163      1063          0      0       3     4     6     9    14    21    34    54
  separate         90.20%      216      296      1219      97553    514       2     3     5     7    12    19    30    48
```

Work exists only in ticks 9 and 10 of every 20, the last tick of one window and the first of the next:

```text run=1 from="work exists" rows=0-4,6-7
work exists only in ticks 9 and 10 of every 20
                    spent   excess     tick        10  discarded   held   wait of each task, largest share first
  reserve          11.10%       -3      158       260          0     63       2     3     5     8    11    19    31    46
  debt             14.18%       60      223       323          0      0       2     3     4     7     9    14    23    36
  fixed window    102.03%    22049     1062      2098          0      0       1     1     1     1     2     2     4     5
  reserve, wide    99.90%      -39     1954      2057          0     63       2     2     2     2     2     3     4     6
  reserve, wide is reserve with a burst cap of 1999; its excess is counted against 1999.
```

A wait here counts only ticks with work, two in every twenty, so a wait under reserve spans half as many bursts as it has ticks.

```text run=1 from="the rate halves" rows=0-4
the rate halves at tick 5000
                    spent   excess     tick        10  discarded   held   wait of each task, largest share first
  reserve          99.99%        0      157      1059          0     63       5     7    12    19    28    45    63   104
  debt            100.00%        0      160      1063          0      0       5     7    12    18    28    45    64   104
  fixed window    102.86%    21867     1062      1062          0      0      10    10    10    20    30    40    60   100
```

What the tables say:

- **Reserve and debt** both satisfy their envelopes on the four loads. On bursts they use different fractions of the allowance.
- **A busy fixed window can spend its allowance in its first tick.** On this trace it spends a whole window's allowance in one tick, where debt spends little more than one tick's arrival. In complete aligned windows the potential cumulative overhead is at most $C-1$ per window, or 6.3 units a tick on average; it is not a bound for an arbitrary short stretch. Its excess keeps growing over the 10,000 ticks, and work straddling a boundary spends about two windows' allowance in ten ticks.
- **Where work comes in bursts the burst cap decides everything.** With $B=163$ reserve can use only a small part of the allowance. With $B=1{,}999$ it uses nearly all of it and spends nearly as much in ten ticks as the fixed window. A wide cap buys what the fixed window does at a boundary. The difference is that the bucket's worst run is a number chosen in advance and its long-run rate is still the rate.
- **Separate allowances** hold several times what reserve holds while all eight tasks have work. With the largest task idle for 2,500 ticks they throw away about a tenth of all the allowance while another task is waiting.

**A burst cap below the largest call admits nothing.** Reserving needs $B\ge C$, and $B\ge C+R-1$ to waste nothing. If the true limit on bursts is smaller than the largest call, reserve cannot be used; of these two only debt can.

```text run=1 from="reserve with a burst cap of 63"
reserve with a burst cap of 63, one unit below the largest call, every task with work:
                    spent   excess     tick        10  discarded   held   wait of each task, largest share first
  reserve           0.00%      -63        0         0     999900     63   10000 10000 10000 10000 10000 10000 10000 10000
  no call can ever start: reserving waits for 64 in hand and the cap is 63. Each wait above is
  the length of the run, not a longest wait.
```

## A call ten times the stated largest

```text run=1 from="every task always has work," rows=0-3,5-6
every task always has work, but call 1001 of task 4 costs 640, ten times the stated largest:
                   excess      that task's wait      longest other wait
  reserve             576                    70                      56
  debt                513                    70                      57
  separate            758                    70                      48
  every arrangement made that call. Without it the waits are 9 and 52 under reserve.
```

Reserve passes its limit by exactly $640-64$: the reservation covers only the stated largest call. This shows that spending can pass the limit by any amount when the largest call is not enforced; it says nothing against the limits when it is. The owed rule makes the offending task wait until its share catches up. The longest wait of any other task grows by a few ticks under one allowance and does not move under separate allowances. Keeping one task's mistake away from the others is the one thing separate allowances buy, and here it buys a few ticks.

## Whose call it is

Every task always has work. Longest wait of any task, in ticks, for each of the budget experiment's six rules under each shared arrangement. The separate arrangement has one task per allowance and so no rule to choose.

```text run=1 from="every task always has work:" rows=0-4,7-10
every task always has work: longest wait of any task in ticks, by who takes the next call.
The smallest share earns a mean call of 32.5 units every 24.2 ticks.
                    reserve     debt  fixed window      proved   distance from share, behind / ahead
  charged after          52       52            50         171            61.5 /     55.5
  reserve, refund        51       51            50         125            46.2 /     49.8
  strict rotation         5        5            10        none        263988.1 / 111669.2
  lottery               254      254           260        none          3970.1 /   7617.0
  proved: for the smallest share under reserve or debt while shares stay fixed and every task
  has work. Distance from share is in spent units, from the reserve run.
```

A short wait and a fair share are different goals. Strict rotation has by far the shortest longest wait because it calls the 1.3% task as often as the 38.9% task; that is exactly why it ends farthest from the shares. The owed rules make the smallest share wait about twice its fair interval and stay close to the shares. Where the need is that no task waits long, whatever its share, the owed rule is the wrong one.

## Shares in a tree

Two teams with 3/4 and 1/4 of the rate, four even tasks each. The small team has nothing to do from tick 2,500 to 5,000. Every row meets the same calls and the same idle spell. Rows marked *team* give each team an allowance of its own; *separate* gives one to each task. The program adds two columns, **cap** and **limit**:

```text run=1 from="two teams with" rows=0-9,11-12,14
two teams with 3/4 and 1/4 of the rate, four even tasks each; the small team has nothing
to do from tick 2500 to 5000. Every row meets the same calls, and its excess is counted against
the common limit of 163 whatever burst caps it has. team: an allowance for each team.
  cap    the most allowance the arrangement can hold at once: the sum of its burst caps, or
         one window's allowance
  limit  the proved most excess: cap less 163 under reserve; under debt one largest call more
         for each allowance, less one unit; none for a fixed window
                    cap   limit    spent   excess     tick        10  discarded   held   wait of each task, large team first
  reserve           163       0   99.99%        0      162      1063          0     63       5     5     5     5    12    13    13    12
  debt              163      63  100.00%        0      159      1061          0      0       5     5     5     5    13    13    12    13
  team reserve      228      65   93.74%       59      208      1104      62476    152       5     5     5     5    14    14    14    14
  team debt         228     192   93.76%      101      199      1106      62415     89       5     5     5     5    14    14    13    13
  separate          616     453   93.73%      218      347      1217      62415    526       4     4     4     4    11    11    11    11
```

**Several allowances hold more than the root cap says.** A team's bucket here has a cap of one largest call plus its allowance for a tick: $64+75$ and $64+25$, together 228. The eight separate buckets have $4\,(64+19)+4\,(64+7)=616$. Neither is 163.

*The limit.* For reserving buckets this is the separate-reserves limit [proved above](#what-is-proved): spending passes the common limit by at most $\sum_g B_g-B$. Here the buckets' rates are whole parts of one total, so their arrivals add up exactly to the common arrivals. A bucket that goes into debt starts a call only with something in hand and no call costs more than $C$, so it can also end a run less than one largest call overdrawn. The total is a whole number, so $n$ such buckets add at most $nC-1$. That gives 65 and 453 for the reserving rows, 192 for team debt, and the single-bucket limits 0 and 63. The measured excesses are inside them; none is shown to be reached. A fixed window has no limit in either arrangement.

*It cannot be tuned away.* A reserving bucket needs a cap of at least $C$ to start any call, and $C+R_g-1$ to be sure of wasting nothing. So $n$ reserving buckets that are sure of wasting nothing hold at least $nC+R-n$ between them, $(n-1)(C-1)$ more than one bucket needs. Here the two teams need 138 and 88. Splitting the root's 163 by share gives 122 and 41: the small team could never start a call. No split of 163 gives both teams what they need.

What the rows say:

- **One allowance** keeps the common limit and wastes nothing in the idle spell, under reserve and under debt.
- **Every split** throws away about the idle team's quarter of 2,500 ticks, $25\cdot2{,}500$ units, where one allowance throws away nothing.
- **Allowance sits idle while others have work.** Team debt holds the idle team's full bucket, $64+25$, while the large team has calls waiting. Team reserve holds the most those two buckets can hold with a call waiting: that bucket and the 63 a reserving bucket keeps back. One allowance under debt holds nothing.
- **Waits** barely differ between one allowance and a split. The fixed window makes every task wait ten ticks or more in both.

An allowance at every fork repeats the separate arrangement one level up. One allowance at the root with one flat list of shares loses nothing and keeps the limit. This matches what the [turns](turns.md) and [budget](budget.md) notes found for who goes next: decide once at the root.

## Generated text workloads

`files examples/support/snapshot` reads one line per call, charging its bytes including the terminator. File lengths determine shares. The longest line gives $C$, and the burst cap is $C+R-1$ for $R=1{,}000$ bytes per tick. Add `docs/proofs` for a second input directory.

**Finished** gives the tick when no line was left. **Cut off** means there were still lines at the stopping tick; recorded waits are lower bounds. **Cannot** means a future call cannot start at any tick, for instance under reserve with a cap below $C$. The report exercises the last two outcomes by limiting the duration and by reducing the cap separately.

Compare spending over complete ten-tick stretches; the final partial stretch has its own allowance and report line.

## Where each choice loses

| Choice | Loses when | What it costs |
| --- | --- | --- |
| Reserve | the burst cap must be smaller than the largest call | no call ever starts |
| Reserve | work comes in bursts and the cap is tight | most of the allowance unused |
| Reserve | calls are far below the largest | short calls wait for a full reservation |
| Debt | one call is far above the stated largest | most of that call over the cap |
| Either | the stated largest call is not enforced | reserve passes its limit by exactly $640-64$ |
| Fixed window | overshoot is forgotten, or adjacent windows spend across one boundary | spending over the rate; two windows' allowance in ten ticks |
| Separate | any task is idle or finished | a tenth of the allowance thrown away in the idle-task control |
| An allowance at each fork | a branch is idle | the idle team's share thrown away, and the common limit passed |
| The owed rule | the need is a short wait whatever the share | about ten times strict rotation's longest wait |

## What belongs in the kernel?

The throttle and the [budget experiment](budget.md) both use [`credit::settle`](../../proofs/credit/settle.md) after `serve`: the measured turn replaces the reservation on the same balances. Settlement has a proof and a checked numerical range independent of throttle admission. Which tasks can run is the caller's knowledge: both experiments hand the kernel only those.

## Tests

`cargo test --offline --release --example throttle` checks, in whole numbers:

- reserve and debt against their three limits in all four loads under four rules for whose call it is;
- that the limits are reached exactly: excess 0, excess 63, held 63;
- that a burst cap one unit lower discards allowance and a cap below the largest call admits nothing;
- every task's wait against the proved limit for three sets of shares, both owed rules, reserve and debt, at a steady and a halving rate;
- the wait formula on a hand-worked case; waits of 8, 64 and 1,024 with the same two tasks, unit cost and refill but different positive shares;
- one unpaid unit per resetting window, and separate buckets that spend the sum of their caps or discard one unit per idle tick after filling;
- that the fixed window's excess grows by more than a unit a tick and that it spends two windows' allowance in ten ticks, while reserve and debt stay inside their limit on the same load;
- that separate allowances throw away the idle task's share and one allowance throws away nothing;
- that every arrangement makes the oversize call, and that reserve and debt pass their limits by no more than its excess;
- that finite lists of calls are read whole, call by call, under every arrangement;
- that the lines of each snapshot file cost exactly its bytes on disk;
- every two-team row against its proved excess over the common limit, the caps 163, 228 and 616, and that only a split throws allowance away;
- that a run stopped early reads cut off, that reserve under a cap below the largest call and an allowance with no share read cannot, and that debt under the same cap finishes;
- that a shorter last stretch is kept apart from the complete ones, for runs that end on a boundary, inside a stretch, before the first stretch is complete, and by being cut off;
- that keeping a paused task's balance holds every one-allowance run inside the limit proved for pauses, and that handing it on lets a pausing task fall a quarter unit further behind each tick.
