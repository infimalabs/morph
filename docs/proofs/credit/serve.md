# Many recipients: `serve`

## CORE.CREDIT.SERVE — what a pick preserves

Feed [CORE.PARTITION](../partition.md) widths, including zeros, in a fixed recipient order and keep the total $T$ as the balance denominator. The [`serve` contract and rustdoc](../../../src/credit.rs) return the pick $m$ and update the `i64` numerators in place. Use an orthonormal basis $e_i$ indexed by recipient. Write the balance vector $d=\sum_i B_i e_i$, the sum reader $u=\sum_i e_i$ and the widths $w=\sum_i w_i e_i$. For every nonempty partition with $0<T=\sum_i w_i\le$ `i64::MAX`, a successful pick is the translation $d'=d+w-T e_m$. Its change dotted with $u$ is $T-T=0$ even from a nonzero initial sum. The lowest-index maximum of the pre-debit scores is an external policy: *any* pick conserves the sum, but not every pick attains the bounds below. Given widths and $m$, subtract the translation to recover $d$. If $m$ is erased, even the two widths $(1,1)$ and result $(0,0)$ admit two predecessors, $(1,-1)$ and $(-1,1)$.

Wrong slice length, zero/oversized total, any pre-pick score outside `i64`, or a winning balance below `i64::MIN` after debit: refuse without writing. These are per-call checks; the [harmonic envelope](#proof) is a sufficient bound on valid histories, not another refusal condition.

## Statement

Fix a total $T$ with $0<T\le$ `i64::MAX` and $n\ge1$ recipients. One turn supplies whole-number shares $w_1,\dots,w_n\ge0$ with $\sum_i w_i=T$: the cell widths of a `Partition` whose total is $T$. [`serve`](../../../src/credit.rs) adds $w_i$ to balance $B_i$, takes the largest sum (the lowest index on a tie), subtracts $T$ from it and returns its index. Write $H_n=1+\frac12+\dots+\frac1n$. **Starting from all-zero balances, after every successful call, for every sequence of shares** (including shares chosen after seeing who was served):

1. $\sum_i B_i=0$, and $B_i/T$ is recipient $i$'s accumulated share minus the units it has received.
2. $B_i\le T\,(H_n-1)$: nobody is owed more than $\frac12+\frac13+\dots+\frac1n$ units.
3. $B_i\ge -T\,(1-\frac1n)$: nobody is ahead by more than $1-\frac1n$ units.
4. If $\lfloor T H_n\rfloor\le$ `i64::MAX`, no call is refused for overflow. Every $T\le2^{57}$ qualifies on targets with at most 64-bit `usize`.

**Sharpness, on some totals only.** If every integer from 2 through $n$ divides $T$, then against *any* rule that serves one recipient per turn and never takes a unit back there is a sequence of shares leaving some recipient owed exactly $T\,(H_n-1)$ or more. On those totals bound 2 cannot be improved. On other totals bound 2 still holds but need not be reached: with $T=1$ every turn gives everything to one recipient, who is served at once, and all balances stay zero.

A call that returns `None` changes nothing.

## Proof

**Conservation.** A successful call adds $\sum_i w_i=T$ and subtracts $T$. Each $B_i$ gains its own share every turn and loses $T$ exactly when $i$ is served, which is the definition in 1.

**Nobody is owed too much.** Work in units, $b_i=B_i/T$ and $p_i=w_i/T$, so $\sum_i p_i=1$. For $1\le k\le n$ let $S_k$ be the sum of the $k$ largest balances and $h_k=\frac1{k+1}+\dots+\frac1n$, so $h_n=0$ and $h_1=H_n-1$. Claim: $S_k\le k\,h_k$ after every turn. It holds at the start, where every balance is zero, and $S_n=0$ always. Suppose it holds before a turn. Let $b'=b+p$, let $m$ be the recipient served, and let $K$ be the $k$ recipients with the largest balances after serving.

- If $m\in K$: their sum rose by $\sum_{i\in K}p_i\le1$ and then fell by one, so it is at most the old sum of those $k$ balances, hence at most the old $S_k\le k\,h_k$.
- If $m\notin K$ (so $k<n$): the $k+1$ recipients $K\cup\{m\}$ had old sum at most $S_{k+1}$ and gained at most one, so $\sum_{K\cup\{m\}}b'\le(k+1)h_{k+1}+1$. Since $b'_m$ is the largest of all, it is at least the mean of those $k+1$ numbers, and the other $k$ keep at most $\frac{k}{k+1}$ of the sum:

$$\sum_{i\in K}b'_i\le\frac{k}{k+1}\bigl((k+1)h_{k+1}+1\bigr)=k\Bigl(h_{k+1}+\frac1{k+1}\Bigr)=k\,h_k.$$

The balances in $K$ are unchanged by serving $m$, so the claim holds after the turn. Taking $k=1$ gives bound 2. The argument never looks at how the shares were chosen.

**Nobody is too far ahead.** Before serving, the sums $b'_i$ add to one, so the largest is at least $1/n$ and the served recipient ends at $1/n-1$ or more. A balance only falls when its recipient is served. That is bound 3.

**No refusal.** Each integer score is at most $\lfloor T H_n\rfloor$ by bound 2. Adding nonnegative widths cannot underflow, nor can subtracting $T$ from the positive maximum. For the exact cutoff and the first failing offer see [Which grids never refuse?](../../research/handbook/grants.md#which-grids-never-refuse)

## Changing the grid once

**Keep the floors and one priority order to reproduce every later pick on the new grid.** From old balances $B_i$ on total $T$, write $U B_i/T=q_i+r_i$ in new ticks, with $q_i$ the floor even for negative debts and $0\le r_i<1$. Order recipients by decreasing $r_i$, breaking ties by original index. Pass the floors and every new width vector to `serve` in that order. Map the returned slot back to its recipient.

Every width adds an integer and each debit subtracts $U$. The fractions never move. Unequal integer scores decide the exact comparison; on equal integers the slot order decides it. Thus each successful pick leaves the right floors for the next call. This assumes the integer operations fit. The floors need not sum to zero and do not report exact debts.

[Start from zero](../../../tests/credit/migration.rs) with tenths $(2,3,5)$ or $(3,2,5)$. C wins both. In halves the floors are $(0,0,-1)$ either way, but widths $(1,1,0)$ pay B or A respectively. Dropping the order loses a winner.

Now compare $(2,3,5)$ with $(1,4,5)$ instead. Both pay C, then B on those same halves. Both now store floors $(1,-1,-1)$ in recipient order and priority B, A, C. Switch to quarters and offer $(0,3,1)$. The exact scores in twentieths are $(14,11,-5)$ and $(12,13,-5)$: **A versus B**. The halves record cannot make that switch.

**For repeated changes, cover only the future grids.** Choose $U$ divisible by every promised future total $V$, not necessarily by the old $T$. Split the old balances once as above. Multiply each incoming width by $U/V$ and always debit $U$. The same integer comparison proof applies across switches. For halves and quarters choose $U=4$, not 20: after C both histories have floors $(0,1,-2)$ but the priorities are A, B, C versus B, A, C. That order settles the tie on the later quarter offer. Outside the promise, keep the exact debts or a way to recover them.

## The limit for any rule

Assume $2,\dots,n$ divide $T$, and let $U$ be the set of recipients never yet served, initially everyone. Each turn give every member of $U$ the share $T/|U|$ and everyone else zero; these are whole numbers by the divisibility assumption. A rule that never takes a unit back either serves a member of $U$, shrinking it by one, or serves someone outside it, leaving $U$ unchanged while each member is owed $T/|U|$ more. If the rule stops shrinking $U$ while at least two remain, their debts grow without bound. Otherwise the last unserved recipient has waited through at least one turn at each size $n,n-1,\dots,2$, so it is owed at least $T(\frac1n+\dots+\frac12)=T(H_n-1)$. The shares depend only on past service, so this binds every rule that decides online.

## When all grants can be reassigned

Suppose the host is allocating **movable reservations**, not recording spent work. At the current prefix, let $E_i$ be recipient $i$'s accumulated entitlement under the shares in effect at each turn. The total $M=\sum_i E_i$ is a whole number. Choose nonnegative whole allocations $a_i$ summing to $M$ to minimize the **largest absolute error** $\max_i|E_i-a_i|$. Old allocations may decrease; the entitlements do not change. This is a different contract from `serve`.

**Round by largest remainder (Hamilton).** Give each recipient $\lfloor E_i\rfloor$. There are $k=M-\sum_i\lfloor E_i\rfloor$ units left; give one each to the $k$ largest fractional parts, breaking ties by recipient index. This conserves $M$. If $k=0$ the fit is exact. Otherwise every error has magnitude less than one, so a better allocation could only choose different floors and ceilings. Rounding up a smaller fraction $s$ instead of a larger $r$ incurs the pair of absolute errors $1-s,r$. Swapping the extra unit gives $s,1-r$, neither larger than the old maximum. Repeating the swap proves that largest remainder minimizes the worst absolute error **at this prefix**. It does not minimize moves between prefixes.

**It also minimizes the largest debt and the largest lead separately.** Let $f_{(1)}\ge f_{(2)}\ge\cdots$ be the fractional parts in decreasing order, with $k>0$. They sum to $k$ and each is below one, so at least $k+1$ are positive. Largest remainder leaves recipients owed at most $f_{(k+1)}$ and ahead by at most $1-f_{(k)}$. Any allocation that puts someone below $\lfloor E_i\rfloor$ leaves that recipient owed at least one. Otherwise at most $k$ recipients are above their floors, so one of the $k+1$ largest fractions is not rounded up: someone is owed at least $f_{(k+1)}$. Likewise, any allocation that puts someone above $\lceil E_i\rceil$ leaves that recipient a whole unit ahead. Otherwise at least $k$ recipients sit one unit above their floors, and the smallest of their fractions is at most $f_{(k)}$. On one sequence of shares, therefore, largest remainder never ends a prefix with a larger debt or a larger lead than any other rule at the same prefix. [Shared-tape comparison](../../research/handbook/grants.md#many-recipients-the-limit-and-the-rule-that-meets-it).

**Sharp bound.** Write $d_i=E_i-a_i$ (positive is owed). When $k>0$, the largest fraction rounded down is no greater than the smallest rounded up, so $\max d_i-\min d_i\le1$. Because the $d_i$ sum to zero, $n d_i=\sum_j(d_i-d_j)$ has magnitude at most $n-1$. Thus $|d_i|\le1-1/n$. A single unit split equally forces its holder $1-1/n$ ahead under *any* allocation. After $n-1$ equal-share turns at least one recipient has nothing and is $1-1/n$ behind.

On a fixed represented share grid of denominator $T$, the sharp bound is **$(T-\lceil T/n\rceil)/T$**. All errors are multiples of $1/T$, so round the preceding upper bound down to that grid. To attain it on the first turn, distribute the $T$ share ticks as evenly as possible: nobody is entitled to more than $\lceil T/n\rceil/T$, regardless of who receives the unit. This covers one recipient and $T=1$ (zero error). For two recipients on the `Share` grid, the bound is $1/2$: `Credit::EVEN` already achieves it without a takeback. For four recipients on twelfths it is $3/4$ **in either direction**, whereas the [irrevocable lower bound](#the-limit-for-any-rule) can force $13/12$ **owed**. On an integer grid the shrinking-support construction needs the indicated divisors of $T$; it is not a lower bound of $13/12$ on every grid.

**What a takeback buys on one turn.** Hold the shares at $5/9,3/9,1/9$. At four units largest remainder gives $(2,1,1)$; at five it gives $(3,2,0)$. The third recipient loses a unit even though its entitlement *rose*. These are the unique best fits: the remainders in ninths are $(2,3,4)$ at four units and $(7,6,5)$ at five. Each winning allocation has worst error $5/9$; every other choice costs at least $6/9$. After nine more units the entitlements increase by the integer vector $(5,3,1)$, so **any** policy promising the best fit at every prefix must take back at least one unit every nine turns on this fixed sequence.

Merely promising the uniform $2/3$ bound does not force that particular move: keeping the third recipient's unit and giving the fifth to the first yields $(3,1,1)$, with worst error $6/9$. The [handbook's ordered-boundary comparator](../../research/handbook/grants.md#many-recipients-the-limit-and-the-rule-that-meets-it) rounds cumulative *group* entitlements; its results cannot be attributed to largest remainder. Takebacks count units, not lost time or migration cost. Neither rule transfers work already consumed, and neither requires golden or plastic shares.

## Which grants can I make permanent?

**C can keep that unit for good on ninths after turn five, but not after four.** Allow any later shares on that grid, keep the error within $2/3$ and let the host move any other units as often as needed.

- After four, offer $(5,4,0)/9$. The entitlements become $(25,16,4)/9$. A needs at least three units and B two. There is no fifth unit to spare for C.
- After five, C's lead is down from five ticks to four. The other two recipients can each be forced at most two ticks ahead by rounding. Even together that's only eight ticks, short of a whole missing unit.
- Change just the grid. Offer $(17,1,0)/18$ after five. Now $(67,31,10)/18$ forces A four and B two. Keeping C's unit would take seven units out of six.

Here is the test for $n\ge2$. Start with an allocation meeting the sharp error limit $e$ above. Lock $\ell_i$ of recipient $i$'s units: they can never be taken back. At any later entitlement $E'_i$ the whole allocation must lie between

$$L_i=\max(\ell_i,\lceil E'_i-e\rceil),\qquad U_i=\lfloor E'_i+e\rfloor.$$

The locks fit the upper limits now and entitlements never decrease. Largest remainder shows that the unlocked intervals are nonempty and the upper limits have room for the total. So the only question is whether the **compulsory** units $\sum L_i$ exceed the supply. If not, fill from the lower limits up to the total.

**On a fixed grid**, measure the current locked lead in ticks: $d_i=T(\ell_i-E_i)$. Put $h=\lceil T/n\rceil-1$, so the sharp limit above is $e=(T-1-h)/T$. The worst shortage over all continuations, including stopping now, is

$$\max_{E'}\left(\sum_i L_i-\sum_i E'_i\right)=
\left\lfloor\frac{\sum_i\max(d_i,h)}{T}\right\rfloor.$$

Indeed, rounding up $E'_i-e$ leaves a lead of at most $h$ ticks, and the locked lead can only fall. Add the larger limits and round down because the shortage is whole. To attain it, leave each $d_i\ge h$ alone. Where $d_i<h$, add the least nonnegative residue of $d_i-h$ modulo $T$ to that entitlement in ticks. The new locked lead is congruent to $h$, so rounding forces exactly $h$ ticks of lead. Now pad the additions to a whole number of grants, anywhere. This cannot lower any $L_i$, and increases the supply by less than one. Split the added ticks into rows of $T$: **at most $n-1$ more turns expose any mistake**. Thus the locks are safe exactly when the numerator is below $T$.

**With arbitrary real shares**, lock only through $\lfloor E_i+1/n\rfloor$ for each recipient. This is necessary and sufficient at $e=1-1/n$. Rounding forces a lead *strictly* below $1/n$. If the locks respect the limit, the sum of compulsory leads is below one: equality would require the locks alone to exceed supply. Conversely, if one lock leads by more than $1/n$, leave it alone. Raise each other entitlement by less than one to a fractional part $1-1/n+\varepsilon$. Each then needs rounding up, for a lead of $1/n-\varepsilon$. Choose $\varepsilon>0$ small enough that the leads sum to more than one. Padding as before forces a shortage.

### Who gets the next unit if C gives one back?

**On equal thirds, C instead of B.** On the $5:3:1$ opening, `serve` picks A, B, A, C, A.
Double the balances to use eighteenths. On the sixth offer $(17,1,0)$,
A wins the tie with B. The counts are $(4,1,1)$ and balances
$(-5,13,-8)$. B is owed one tick more than the host's tighter limit of
12. If the work is spent, stop here. `serve` never recalls it.

**You can stop counting spent work.** Keep each balance $B_i$ and the
number $q_i$ of units still movable. Making a promise reduces $q_i$
without changing $B_i$. Moving to queue length $b_i$ instead changes
the balance to $B_i+T(q_i-b_i)$. [`Queue::within`](../../../src/experimental/grants.rs)
solves the host's tolerance for $b_i$. Pass those bounds to
[`repair`](../../research/handbook/grants.md#can-moving-only-the-queued-grants-meet-a-target)
with **only the movable supply**. Subtracting each owner's permanent
count from both old and final counts preserves every transfer, every
unit of slack and hence the planner's choice. Only the queues and their
total need to fit in `u64`, even if lifetime grants no longer do.

Here only C's unit can move. `within(18, 12)` gives $[0,0],[1,1],[0,1]$.
With total one, zero budget reports a minimum of one. One transfer
gives $(0,1,0)$. Leave just A's unit movable instead and no budget
suffices: A still needs it.

`Queue::reassigned` gives $(-5,-5,10)$, which pays C. Adopt those
balances only when the host applies the transfer. Merely asking for the
plan leaves B next. **Both paths end at $(4,2,1)$ with balances
$(1,1,-2)$.** Even the exact checkpoint after turn seven cannot tell
you whether C's unit moved. Keep the receipt if that matters.

[Replay both outcomes](../../../tests/credit/migration.rs) with
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook -- migration:: queued::`.
This prices one decision. A [limit on moves every turn](../../research/handbook/grants.md#can-seven-transfers-do-the-work-of-23)
or a [deadline on a named unit](../../research/handbook/grants.md#when-can-i-promise-a-particular-grant)
asks more.

## What it does not say

The harmonic bound assumes zero opening balances, a fixed total and the **same recipients competing every turn**. Service scans all $n$ balances. Zero width still lets a recipient win on old credit; [freezing a sleeper](../../research/handbook/grants.md#which-grids-never-refuse) excludes it from competition. Departures are host policy.

Each call serves one unit, not a batch or a measure of effort. The harmonic limit exceeds half a unit from three recipients and a whole unit from four. It counts **represented** shares: `Weights::ends` can move each boundary by up to $1/(2T)$ per turn. Those differences from the requested weights can accumulate.

**Grant count is not a clock.** Start at zero on sixths with three
recipients. The first offer $(2,2,2)$ pays A and leaves $(-4,2,2)$.
The next offer $(0,3,3)$ pays B and leaves $(-4,-1,5)$: C is owed
$5/6$, the sharp three-recipient bound. Offer the second grant one
second after the first or a day later. The eligible set, tie order
and both grant prefixes stay the same; only B's wait changes.
Use the bound to check the allocation of grants that were offered.
A deadline needs a separate host guarantee on when offers arrive.

The rule and its optimality are not new mathematics. [The grant handbook](../../research/handbook/grants.md#many-recipients-the-limit-and-the-rule-that-meets-it) gives the proof with its chairman-assignment source, and Tijdeman's smaller errors when shares never change, a different problem.

## Pinned by

Run `cargo test --locked --lib credit` to replay the picks and `cargo test --locked --test credit_handbook` for the grid comparisons.

[Credit tests](../../../src/credit.rs) exercise shrinking support through eight recipients, reachable balances on sixths, batch versus single-unit service, changing weights and atomic refusal. The [handbook tests](../../../tests/credit_handbook.rs) check the top-$k$ bounds on small grids by exhaustive search, cross the eight-recipient overflow boundary and compare grant rules on identical seeded weights.
