# Dividing a pool among job classes: afresh, held, or held within a width

**With a fixed crew and no warm-up, strict quota matches one undivided pool.** With slow starts, moving fewer workers can help. Too much tolerance can leave a job waiting forever.

The week reports use the [prepared Google trace](replay.md#the-data). The default tests do not require it.

```sh
cargo run --offline --release --example classes
cargo test --offline --release --example classes
```

The proofs apply to arbitrary arrivals under the stated assumptions. The comparisons use one [recorded week](replay.md#the-data).

## The model

Use the [minute and drain rules](replay.md#the-model), but fix the pool at $N$ workers. Each minute after arrivals, divide by the four queue lengths. A transfer restarts warm-up. *Moved* counts class starts plus stops, so a transfer counts twice. *Warming* counts worker-minutes not yet ready.

For $B=\sum_c b_c>0$ waiting jobs, class $c$ has exact share $q_c=N b_c/B$.

- **One pool, not divided.** Every worker serves any class. No division is made at all.
- **Strict.** Every class is strictly within one worker of $q_c$. One rule divides afresh by largest remainders; three hold what they have until a limit forces a move, and differ in which class absorbs. They are the rules of the [redivision study](redivide.md).
- **Within $W$.** The kernel's cut of the pool, checked against exact quota, is the centre $c_c$. The division held is moved by the fewest workers that bring every class within $W$ of its centre. Width 0 is the cut made afresh each minute, from the jobs waiting alone. When the width leaves a choice of which class gives or takes a worker, the class that would still hold the most workers for each job waiting gives and the one that would still hold the fewest takes. A control picks the first class with room instead.

Throughout the tables, **cut afresh** means that checked centre, not the bare kernel. If a count misses strict quota, the comparator instead rounds the exact running ends, with half ties up. The no-warm-up proof uses the resulting quota, not a guarantee about the bare kernel.

**Positive width can strand work.** With two workers, width 1 and instant service, send one job to each of the first two classes, then one to each of the last two a minute later. The first pair finish. The centre moves both workers to the other pair, but every old count lies within one of its new centre, so neither worker moves. For $0<W<N$ such a stall requires at least four classes: the waiting classes hold no workers but their centres sum to $N$; the staffed classes have zero centres but hold $N$ workers. Each count in either sum is at most $W$, so each group needs at least two classes.

A run never ends exactly when some minute after the last arrival moves no worker, has none warming and finishes no job while a job waits. That minute repeats, because the next one starts from the same jobs and the same division. And a run that never ends reaches it. Once arrivals stop the jobs waiting can only fall, so from some minute on nothing is finished. The centre then stays where it is, the division is within the width of it after one step and does not move again, and the last worker is warm $w$ minutes later.

A stall while arrivals remain is not that minute. Let five more jobs reach the third class in the example: its centre becomes two, a worker must cross, and the run ends. The program prints a dash for a run that never ends. A strict division and width 0 always end when the pool has a worker, because a class with no job waiting has an exact share of zero and gets nobody: every worker is in a class with a job, and finishes one once warm.

## What is proved

**1. An undivided pool is a floor.** Fix the arrivals, the pool $N$ and the warm-up $w$. Let $P_t$ be the jobs waiting after minute $t$ in the undivided pool, and $D_t$ the same under any rule that divides $N$ workers among the classes and, like the undivided pool, starts none before the first job arrives. Then $P_t\le D_t$ at every minute, so the undivided pool waits no more and ends no later.

*Proof.* Let $s$ be the first minute with a job and $a_t$ the jobs arriving at minute $t$. Neither run has a ready worker before minute $s+w$, so until then $P_t=P_{t-1}+a_t$ and $D_t=D_{t-1}+a_t$. From minute $s+w$ on the undivided pool has all $N$ ready and finishes $\min(N,\,P_{t-1}+a_t)$, while a divided pool has at most $N$ ready and each finishes at most one job:

$$P_t=\max(0,\,P_{t-1}+a_t-N),\qquad D_t\ \ge\ \max(0,\,D_{t-1}+a_t-N).$$

The map $x\mapsto\max(0,\,x+a-N)$ never decreases, so $P_{t-1}\le D_{t-1}$ gives $P_t\le D_t$, and both start from nothing. $\blacksquare$

**2. With no warm-up, a division within one worker of exact share reaches the floor.** Let $w=0$ and let every class hold $n_c$ workers with $\lfloor q_c\rfloor\le n_c\le\lceil q_c\rceil$ and $\sum_c n_c=N$. Then the minute finishes $\min(N,B)$ jobs, exactly what the undivided pool finishes, so $D_t=P_t$ at every minute.

*Proof.* If $B\le N$ then $q_c\ge b_c$, and $b_c$ is whole, so $n_c\ge\lfloor q_c\rfloor\ge b_c$: every class is cleared and $B$ jobs finish. If $B>N$ then $q_c\le b_c$, so $n_c\le\lceil q_c\rceil\le b_c$: every worker has a job and $N$ finish. With no warm-up every worker is ready at once in both runs. $\blacksquare$

The four strict rules and width 0 meet the hypothesis. So when moving a worker costs nothing, a cut made afresh from the jobs waiting is as good as any division can be, and as good as having no classes. Both statements are for workers that finish one job a minute. Statement 2 fails at a higher rate: with two workers that each finish two jobs and classes waiting 3 and 1, the division 1 and 1 is within one worker of the shares 1.5 and 0.5 and finishes 3 jobs, where the undivided pool finishes 4.

**3. Minimum movement survives a change of size.** Let $h_c$ be the old counts, $d=N-\sum h_c$, and $[l_c,u_c]$ the intervals $[c_c-W,c_c+W]$ clipped to $[0,N]$. Clamping each old count raises $U=\sum(l_c-h_c)_+$ workers and lowers $V=\sum(h_c-u_c)_+$. Any feasible raises and lowers $R,F$ satisfy $R-F=d$, $R\ge U$, $F\ge V$. Hence

$$R+F\ge\max(2U-d,2V+d).$$

The dial attains it. After clamping, remove any surplus above lower bounds (none from a raised class), or fill any deficit below upper bounds (none to a lowered class). The centres sum to $N$, so there is room. Thus $R=U$ or $F=V$. From empty use the centre; at fixed size the minimum is $2\max(U,V)$. This is a one-step bound, not a waiting optimum.

## The whole week

At 24 workers with three minutes of warm-up, moving from the best strict rule to width 4 cut class starts plus stops from 67,400 to 37,964 and warming from 81,084 to 51,310 worker-minutes. Width 16 moved just 200 but waited 710,467 job-minutes against 251,935 at width 4. At 16 workers, width 16 stranded work.

Job-minutes waited, choosing widths below pool size in hindsight. The last two choices use the same widths but different donors:

| warm-up | pool | not divided | cut afresh | best strict | best width, by load | its $W$ | best width, first with room | its $W$ |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1 | 16 | 5,616,030 | 8,068,539 | 6,041,035 | 6,274,344 | 2 | 8,068,539 | 0 |
| 1 | 24 | 90,848 | 179,593 | 165,651 | 149,542 | 2 | 179,593 | 0 |
| 1 | 32 | 19,355 | 56,064 | 54,022 | 47,909 | 4 | 56,064 | 0 |
| 3 | 16 | 5,616,134 | 14,284,198 | 6,791,746 | 7,006,822 | 1 | 14,284,198 | 0 |
| 3 | 24 | 90,918 | 367,325 | 331,988 | 251,935 | 4 | 367,325 | 0 |
| 3 | 32 | 19,419 | 168,136 | 160,575 | 95,152 | 8 | 159,871 | 1 |
| 10 | 16 | 5,617,692 | 26,379,272 | 9,094,345 | 8,332,660 | 2 | 26,379,272 | 0 |
| 10 | 24 | 91,699 | 946,683 | 863,415 | 596,151 | 8 | 936,980 | 1 |
| 10 | 32 | 20,086 | 581,283 | 567,293 | 188,837 | 16 | 562,675 | 1 |

At zero delay the four strict rules and width 0 match the undivided waits (5,616,007, 90,834 and 19,344); wider choices wait longer. At positive delays every division loses to not dividing. By load, the best width beats strict by 9.7–31.0% at 24 workers and 11.3–66.7% at 32, but loses twice at 16. Picking the first class with room leaves under 1% gain at best. The checked cut alone can cost 190% more wait than strict holding at 16.

## A width chosen on one day, judged on the next

On [cold days](replay.md#the-model) carry **only the width**. Choose yesterday’s least wait by load among completing runs with $W<N$, narrower on ties. Compare with today’s best strict division including largest remainders. Across delays 1, 3 and 10 and pools 24 and 32, yesterday’s width won 35 of 36 days. At 32 and delay 10 it kept width 16 throughout, waiting 180,000 against 506,858. At 16 workers it lost in sum at all three delays (3.0%, 4.7%, 35.5% more).

**Five wins can still lose the week.** At 24 workers and delay 10 the six-day total was 1,095,149 against 770,683, up 42%.

**Day 6 accounts for the reversal at warm-up 10 and pool 24.** Day 5 chose width 16. On day 6 it accumulated 646,751 job-minutes of waiting. Width 8 accumulated 124,429; the best strict rule (held, furthest behind) accumulated 168,423. That one day's extra 478,328 job-minutes against strict outweighed all five days the kept width won.

The widths were 0, 1, 2, 4, 8 and 16. Picking by load was itself chosen on this week. The run does not count how often the quota check needed exact rounding. [Changing pool size](matched.md) can even reverse the comparison with no classes.

## Can a pool learn its tolerance without restarting its crews?

Run `cargo run --locked --offline --release --example classes -- --adaptive`.
The total worker grant and the permitted distance from the checked class cut
are host limits. The chooser compares every integer width inside those limits.
Each width carries its own queues and warming crews on the same arrivals. Before
the next minute, the chooser takes the lowest **completed** bill, retaining its
current width on a tie. Only the width changes: no trial lends the chooser a
ready worker. All arms return to the checked cut for one minute after a stalled
service minute. This gives a stranded class another chance under the same grant.

The bill counts one unit per job-minute waiting plus the declared price per
worker started or stopped. Waiting already reflects warm-up; warming is shown
separately, not charged twice. Compare the four class waits as well as the bill:
a lower total need not help every class. The fixed widths use the same service
rule; the freeze arm chooses once after day one. Their bills do not include CPU.
The report counts extra trial updates so a service saving is not mistaken for
an executor speedup.

On the Google week, with 24 workers, a three-minute warm-up and a permitted
deviation of eight, **freezing the first day’s choice beat repeated selection
at both prices**. At two job-minutes per start or stop, strict largest remainder
cost 503,886; reselection cost 317,869; freezing cost 311,710. Keeping width
seven from the start cost 275,286, but its selection as the best fixed width
uses the whole week. Every arm finished the same 150,331 jobs. The fourth class
waited 11,425 job-minutes with reselection versus 7,002 under strict division:
the aggregate saving does not imply better service for every class.
