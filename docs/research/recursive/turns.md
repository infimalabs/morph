# Taking turns through a tree of tasks

One worker gives out single turns. The tasks sit at the leaves of a tree, and every fork says what share of its turns each child should get. Who should take the next turn so that no task falls far behind its share?

```sh
cargo run --offline --locked --release --example turns
cargo run --offline --locked --release --example turns -- files examples/support/snapshot
cargo run --offline --locked --release --example turns -- files examples/support/snapshot docs/proofs
```

The [experiment](../../../examples/turns.rs) runs four rules on the same trees for the same number of turns. The short answer:

- **One flat list** serves the leaf owed most. Its lag bound survives changing shares, as long as balances are not reassigned.
- **Fork by fork** isolates branches but lets lag accumulate down a lopsided chain. If shares change, regular service need not keep a task near its entitlement.
- **The golden turn** needs no balances. Its small fixed-share lags do not survive an opponent using its next position.
- **The lottery** makes larger excursions. Guessing the wrong seed reduced one opponent’s effect; the replay generator is not a source of secret randomness.

If every leaf can compete directly, use the flat list. If other branches must keep their turns, [carry credit at the gaps](#can-a-fork-keep-up-while-it-sleeps). This needs the root grid but visits only one path per grant or share edit. For fixed shares on a shallow tree, ordinary local balances need less precision.

## The setting and what is counted

Each fork issues its children whole-number shares of $W$ (normally $2^b$). A leaf's **share** $\sigma$ is the product of the shares on its path, so it is a whole number of $1/W^h$ for a tree $h$ forks high. Shares may change between turns.

After each turn, a leaf has **earned** the sum of its share over the turns so far and **taken** some whole number of turns. Its **lag** is earned minus taken: positive is behind, negative is ahead. Every lag below is an exact integer over $W^h$, read after every turn; the tables show the largest in each direction. A leaf's **wait** is the number of turns from its previous turn (or from the start) to its next one, multiplied by its share when the wait ends: 1.00 means it came round exactly on its own period.

The depth rows instead count **completed gaps in root turns**. Visits on turns 3 and 8 give a gap of 5. Neither the wait until the first visit nor the unfinished wait at the end counts. Each occupied depth reports two independent maxima: lag over all prefixes and leaves at that depth, and gap over all consecutive visits to the same leaf there (0 if no pair exists).

The flat list calls [`credit::serve`](../../../src/credit.rs) on all leaves. Fork by fork calls it only at the forks visited, starting at the root and following the winning child each time. The other rules locate a position from [`turn::golden`](../../../src/turn.rs) or a seeded generator. Leaves are laid out in walk order, so every subtree owns one unbroken interval.

## What is proved

**The flat list, whatever the shares do.** The leaf shares are whole numbers of one fixed total $W^h$, so the kernel's [theorem for `serve`](../../proofs/credit/serve.md) applies as it stands. Among $n$ leaves, after every turn and for every sequence of shares, including shares chosen after seeing the balances:

$$-\Bigl(1-\frac1n\Bigr)\ \le\ \text{lag}\ \le\ \frac12+\frac13+\dots+\frac1n .$$

The theorem applies to successful calls. $W^h\le2^{57}$ is [sufficient, not necessary](../handbook/grants.md#which-grids-never-refuse); the experiment uses $2\le W^h\le2^{56}$. After a leaf is cancelled and its balance handed on, the figures are measured only.

**Fork by fork, with shares that never change.** Write $H_n=1+\frac12+\dots+\frac1n$. Take a fork $f$ with $n$ children and a child $c$ with share $s$ of it. Let $N_f$ and $N_c$ be the turns that have reached each. The fork runs its own list once per visit, so the same theorem, counted in visits, gives

$$-\Bigl(1-\frac1n\Bigr)\ \le\ s\,N_f-N_c\ \le\ H_n-1 .$$

Let $L_f=\sigma_f T-N_f$ be the fork's own lag after $T$ turns. Then

$$L_c=\sigma_f s\,T-N_c=s\,(\sigma_f T-N_f)+(s\,N_f-N_c)=s\,L_f+\varepsilon,\qquad -\Bigl(1-\frac1n\Bigr)\le\varepsilon\le H_n-1 .$$

The root has no lag. So down a path with shares $s_1,\dots,s_d$ below forks of $n_1,\dots,n_d$ children,

$$\text{behind}\ \le\ \sum_{k=1}^{d}(H_{n_k}-1)\prod_{j>k}s_j,\qquad \text{ahead}\ \le\ \sum_{k=1}^{d}\Bigl(1-\frac1{n_k}\Bigr)\prod_{j>k}s_j .$$

Each fork's error is passed down, shrunk by every share below it. Three consequences:

1. If no share on the path exceeds $s<1$ and no fork has more than $n$ children, the lag behind is at most $(H_n-1)/(1-s)$ **at any depth and for any number of leaves**. Two-way forks at the golden shares give at most $\tfrac12/(1-0.618)=1.31$ turns.
2. It is also at most $d\,(H_n-1)$: half a turn per two-way fork.
3. On a chain whose heavy child, with share $s$, forks again $d$ times, the deepest leaf's limit is $\tfrac12(1-s^d)/(1-s)$. For $s=15/16$ that is $8\,(1-(15/16)^d)$: it grows with depth toward 8 turns.

The experiment computes these limits in whole numbers of $1/(12\,W^h)$ for forks of up to four children, and the tests compare every leaf's measured lag with them exactly.

**Fork by fork, with one moving share: unbounded deficit without loss of all service.** The root splits equally between fork $u$ and leaf $z$, serving $u$ on turns 1, 3, 5, … (numbered from 1). Let $v$'s share inside $u$ alternate between 1/4 and 3/4, low first; $y$ gets the rest. The global entitlement of $v$ alternates between 1/8 and 3/8. But $u$ sees only 1/4. In its four visits it serves $y,v,y,y$ (a tie goes to $v$); both forks return to their starting balances. Each eight root turns $v$ earns two and takes one. High first, $v$ earns the same two but takes three: the four visits serve $v,v,y,v$.

For an exact prefix write $T=8q+r$, $0\le r<8$. Add the first $r$ global entitlements in the next block and subtract its services through turn $r$. This gives the signed lag $L(T)$:

| $r$ | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| low first: $8L(T)-T$ | 0 | 0 | 2 | −6 | −4 | −4 | −2 | −2 |
| high first: $8L(T)+T$ | 0 | −4 | −2 | −6 | −4 | 0 | 2 | −2 |

Thus the residual relative to the linear trend is between −3/4 and +1/4 turn in either phase. After three turns low first, $v$ has earned 5/8 and taken one: its lag is −3/8, **not** within half a turn of $T/8=3/8$. The local half-turn bound counts visits to $u$, not all root prefixes.

**A change in one branch.** Fork by fork, the root's choices depend only on the root's shares and balances, and a fork's choices only on its own. Under the golden turn and the lottery the positions do not depend on the shares, and a branch's interval does not move when shares change elsewhere. So under those three rules a change inside one branch leaves every turn of every other branch where it was. The flat list has no such property: its balances are compared across the whole tree.

## Can a fork keep up while it sleeps?

**Yes. Keep one signed number between each pair of adjacent leaves.** On the low-first offers above the eight grants become `y z v z y z v z`. The root still sends every other turn to $z$. Both children now get the two turns they earned, and both numbers return to zero. No fork needs a timestamp.

The rule is to earn the product share at **every** root tick, then descend through the most owed child at each fork, breaking ties in walk order. Keep the roster fixed and ready, even at zero share. Unlike a flat list, the choice between branches never depends on how either spends its turns.

**Skip the global update.** Let $L$ be a fork's lag, and $S$ the combined lag of a prefix of its children. At the cut after that prefix, with cumulative share $p$, store

$$r=S-pL.$$

Each leaf gap belongs to just one fork: the first common ancestor of its neighbors. The two outside cuts need no storage since their residuals are zero. At an equal binary split $r$ is half the difference between the two child lags.

- Earning $e$ changes $S,L$ by $pe,e$. No mark moves.
- Start a grant with root lag 1 before payment. Rebuild each prefix as $r+pL$ and difference adjacent prefixes to get child scores. Descend with the winning **pre-payment** score. On this fork only, add $p$ to each mark and subtract one if the winner is in its prefix.
- To change a cut from $p$ to $q$, recover $L$ down the old path, starting at zero between grants. Add $(p-q)L$ to its mark. Neither the children’s past earnings nor any descendant mark changes.

Save the current ordered tree, issued widths and marks. Each operation reads just the siblings along its path. On a fixed tree, a fork with children has at least one factor $W$ left in its lag numerator, so divide by $W$ **before** multiplying by a cut numerator. A skipped edit can lose a grant: start with $v$ at zero share of $u$, give it half only on tick two, then restore zero. Both histories pay $y,z$. With the edit $v$ earned $1/4$ while asleep and wins the tie on tick three. Without it $y$ wins.

**What does keeping the parent's choices cost?** Suppose a fork's lag always lies in $[-A,B]$ after each tick. Starting from zero, each of its $n$ children stays in

$$-\frac{n-1+A}{n}\ \le L_i\le B+H_n-1+A(1-1/n).$$

Apply this down the tree from $A=B=0$, even under adaptive edits. The selected score is at least $(1-A)/n$ before payment, proving the lower limit. For the upper limit let $S_k$ sum the $k$ largest child lags. Bound $S_k-L$ by $F_k=k(H_n-H_k)+A(1-k/n)$, starting with $F_n=0$. For any fixed set of $k$ children this excess cannot grow on an idle tick or if the winner belongs to the set. Otherwise add the winner to the set. Before payment the enlarged sum is at most $F_{k+1}+L+1$ with $L$ the **ending** parent lag. Removing the largest leaves at most $k/(k+1)$ of that. Subtract $L$ to get at most $(k(F_{k+1}+1)+A)/(k+1)=F_k$. Take $k=1$.

For two children of the first half of a binary root the uniform upper limit is **5/4**, and no online policy keeping that root's grants can lower it across grids. Split the first tick as $((1/4,1/4),1/2)$. The pair wins the tie. On tick two give the waiting child the pair's entire share $1-1/W$. The root now pays the outside leaf, leaving the child $5/4-1/W$ behind. The flat list pays the outsider first, then the waiting child. Preserving the root decision, not a shortage of memory, costs the extra lag.

[Replay](../../../examples/turns/tests.rs) against charging every node, including the restart and the two-tick limit: `cargo test --locked --offline --example turns gap_credits`.

## Can the ordered shares replace the tree at restart?

**Yes for a full binary tree with positive shares on a known prime-power
grid $W=p^b$.** Read the issued leaf masses in order, as positive integers
over any common denominator. Push each onto a stack. While the last two
masses $L,R$ give an integer $w=WL/(L+R)$, replace them by their sum,
joining their trees with widths $w,W-w$. Exactly one block must remain.
Otherwise no such tree exists.

Why is a merge forced? Write $v(m)$ for the exponent of $p$ in $m$.
At an honest fork both children have the **same** exponent, strictly
less than their parent's: $w$ and $W-w$ have the same exponent below $b$.
This holds for any pair the test accepts. Now walk an honest tree left
to right. Whenever a right child finishes, its left sibling waits on
top and the two merge. Whenever a left child finishes, the nearest
waiting block, if any, is the left sibling of a **strict ancestor**.
Its exponent is higher, so no premature merge can occur. Thus every
possible tree has exactly the emitted forks. Conversely every completed
reduction supplies the required path products by construction. Equal
exponents alone do not suffice: $1,5$ cannot split on a binary grid.

The [replay](../../../examples/turns/tests.rs) takes fewer than $2n$
division tests on $n$ leaves, with a double-width product and one pending
mass per level on valid input (up to $n$ on rejection). The output has
$n-1$ forks. If the leaf ends are already kept, omit the shape and widths.
Otherwise a preorder leaf/fork bit per node and one width per fork can
be cheaper than storing ends on the $W^h$ grid. Resume with the **saved
gap marks in their original units**: ordered masses do not tell who was
paid. They recover issued widths, not the raw weights to use for a later
single-weight edit. The replay checks the next payments after a root edit
and compares admission with exhaustive top-down splits on small lists.

Order matters. Over eight units on $W=4$, $(1,3,2,1,1)$ and
$(1,1,2,3,1)$ even agree in their leaf exponents. The first root splits
after two leaves, the other after three. With zero gaps they pay the
second and first leaves respectively. Positivity matters too: either
bracketing of $(1,0,1)$ works at $W=2$. For a grid with two prime
factors, even strictly positive shares can coincide as below.

`cargo test --locked --offline --example turns gap_credits_recover`

### What if only the scale of each end survives?

**The brackets survive. The payments need not.** At each interior
cumulative end keep just $e$ from its reduced denominator $p^e$.
Both outside ends have label zero. In each interval take the unique
minimum interior label as the split. It must exceed the larger endpoint
label by $d$ with $1\le d\le b$. Repeat on both sides; reject a tie for
minimum or an invalid jump. Equal labels in separate branches are fine.

Indeed at the root the mass is one. In each child the endpoints have
different scales, so their difference has the larger denominator.
Write this mass as $m/p^s$ in lowest terms. A proper split has local
fraction $a/p^d$ with $p\nmid a$. Adding $ma/p^{s+d}$ to the left end
cannot cancel the new denominator. Thus the new label is $s+d$ and
every descendant is deeper. Conversely **any** such numerator works
independently at each accepted split.

There are $M=\prod_{\text{forks}} ((p-1)p^{d-1})$ choices.
In preorder pack the zero-based index of $a$ among the legal numerators
as a mixed-radix digit. For $p=2$ this is just $(a-1)/2$ in $d-1$ bits.
For a nontrivial tree, $M=1$ exactly for $p=2$ and all halves. The
simple [decoder](../../../examples/turns/tests.rs) scans each interval
for its minimum, $O(nh)$ comparisons at height $h$. This count does not
pay for obtaining or storing the labels or the gap marks.

**Why exactly $\lceil\log_2 M\rceil$ extra bits?** The digits restore
the issued cuts, so together with the marks they suffice at restart.
For necessity take identical zero marks and keep shares fixed. By
$p^{\max e}$ grants every earned amount is integral. The binary lower
lag bound above stays strictly greater than $-1$ at every depth. Thus
every leaf lag is nonnegative and their sum is zero. Counting payments
now recovers all masses, hence every digit. This deadline uses the zero
opening, not arbitrary prior debts.

For example, labels $(2,1,3)$ on a four-unit grid force a half at the
root and a half on the left. Both possible right cuts pay leaf zero
first. A right cut of $1/4$ pays leaf three next, $3/4$ pays leaf two.
`gap_credits_recover_every_scale_payload_by_the_last_denominator` checks
four-leaf payment counts against direct enumeration on grids 2, 3 and 4.

### How many bad receipts can the scales correct?

**A missing receipt costs one, a wrong leaf costs two.** Keep the
ordered scales and a trusted total $T$, a positive multiple of
$p^{\max e}$. Start with zero marks and hold all widths fixed. Only the
histogram survives, not the order of payment. If the scales force every
cut, ignore the receipts. Otherwise let $e_*$ be the largest label at
a fork with more than one numerator choice. For at most $l$ losses and
$s$ substitutions, recovery for every layout is possible exactly when

$$l+2s<D,\qquad D=\delta T/p^{e_*},\qquad
\delta=\begin{cases}2 & p=2,\\1 & p>2.\end{cases}$$

**Decode top down.** At a fork of scale $e$ the true left count is
$amT/p^e$ with $m$ the parent mass numerator above. The parent total
is already known from the decoded ancestors. Choose the legal split
whose left count minus right count is nearest the reported difference.
Distinct predictions differ by at least $2D$: binary numerators are odd,
and $m\ge1$. Each loss moves the difference by at most one; a substitution
across this cut moves it by two, within either child by zero. Thus the
nearest split is unique. Pass **corrected** totals down. The same interval
scans as above suffice. Resume with zero marks, since the exact counts
settled every lag.

**Why sharp?** At a fork of scale $e_*$ choose numerator one toward it
at every ancestor, so $m=1$. Change just that fork from $1$ to $1+\delta$.
All counts on one side increase, all on the other decrease. Exactly
$D$ receipts must move, the minimum by the first differing fork.
Pair up the $D$ unmatched receipts on each side. Discard $\min(l,D)$
pairs. If $l+2s\ge D$, at most $2s$ pairs remain. Keep the first
layout's label for half (rounded down) and the second's for the rest.
Both can produce that report with at most $s$ substitutions.

On grid four, labels $(3,2,3)$ leave only the root free. After eight
grants the counts $(1,1,3,3)$ and $(3,3,1,1)$ can both report
$(1,2,1,2)$ after two losses and one substitution. One fewer loss
allows recovery. With tick numbers, **all eight winners differ**, so
even the first failing histogram budget leaves a strict majority of
correct votes among the surviving ticks. [Replay both observations](../../../examples/turns/tests.rs)
with `cargo test --locked --offline --example turns gap_credits_recover`.

## Which grant can change when a fork rotates?

**Moving the two gaps preserves the past, not the next winner.** Give
$X,Y,Z$ a third each. In $((X,Y),Z)$ the first grant goes to $X$.
The next scores, including the new earnings, are $(-1,2,2)/3$.
Stay put and $Z$ beats the pair. Switch to $(X,(Y,Z))$ and $Y$ wins
the inner tie. Both layouts need only two binary forks, but their
**widths** must allow both halves and thirds: the smallest common $W$ is six.

**Check the cuts before moving anything.** For positive relative shares
$x+y+z=1$, the four cuts $x+y,\ a=x/(x+y),\ x,\ 1-c=y/(y+z)$ must
all be multiples of $1/W$. The [unique reconstruction](#can-the-ordered-shares-replace-the-tree-at-restart)
excludes any positive triple on a prime-power grid, even if the layouts
use different powers of the same prime (take the larger). Zero shares
can work; use the issued inner cut even in a zero-mass pair. Comparing
the two outside path products suffices in every case.

**Two updates.** Let $L$ be the outer lag and $A,B,C$ the three branch
lags, in the same root ticks. The two marks in leaf order are initially
$d=A-a(A+B)$ and $D=A+B-(x+y)L$. Apply

$$d\gets d+aD,\qquad D\gets D-cd.$$

The first result is $A-xL$. The second, using that result, is
$B-(1-c)(B+C)$. Undo in reverse order with opposite signs. Unlike the
[rounded sensor transform](integer-recoupling.md), no outer phase is
needed for these updates: $L$ cancels. Keep the outer branch's place
and share and the ancestor marks that recover $L$ for scoring. The two
cuts are neighbors in the fork tree, not necessarily in storage. With
both layouts prepared, no other mark moves.

**Price the history too.** The [replay](../../../examples/turns/tree.rs)
uses equal root grids and an outer lag divisible by $W^2$, as on the
original tree. It requires both the old and new outer marks divisible
by $W$: then the paired lag supports *any* next cut, including $1/W$.
Otherwise it refuses before writing. At $W=6$ first give $XY$ a sixth
and $X$ a sixth of that. Pay $Z$, then retune to thirds. The new $YZ$
lag is $-1/36$ turn; even halving it needs finer ticks. Raising $W$ to
36 here multiplies the two-level root grid by 36, so rescale **every**
mark by 36 and reissue the same fractions. This costs a full pass, not
two updates. Repricing a share by rounding is a different policy.

**Exact decision.** Ancestors still choose the same branch. If this fork
is reached, use the three **pre-payment** scores $u,v,w$ (branch lags
plus the incoming earnings). Compare these two answers:

| Layout | First test | Otherwise |
| --- | --- | --- |
| $((X,Y),Z)$ | $u+v<w$: pay $Z$ | $X$ if $u\ge v$, else $Y$ |
| $(X,(Y,Z))$ | $u\ge v+w$: pay $X$ | $Y$ if $v\ge w$, else $Z$ |

Different branches mean different leaves. Equal branches have identical
scores and unchanged descendants, hence the same leaf. Check both
orders, the undo and the precision refusal against [direct leaf accounting](../../../examples/turns/tests.rs):
`cargo test --locked --offline --example turns gap_credits_rotate`.

## What was measured

Everything in this section is one run of 100,000 turns per rule and tree unless it says otherwise; the lottery is one seed. These are observations on those runs, not limits.

**Fixed shares.** The columns after the rule are largest lag behind, lag ahead, longest wait in own periods, then the proved limits behind and ahead. On balanced trees the nested proof is stronger because the flat proof also covers moving shares. The measured flat and nested lags are close.

```text run=1 from="even halves:" rows=0-2,4
even halves: 64 leaves, 6 forks deep
  flat list        0.984    0.984      1.00   3.744 / 0.984
  fork by fork     0.984    0.984      1.00   0.984 / 0.984
  lottery         99.875   93.047     12.23   none
```

```text run=1 from="golden forks:" rows=0-2
golden forks: 64 leaves, 6 forks deep
  flat list        1.122    0.945      1.68   3.744 / 0.984
  fork by fork     1.147    1.089      1.82   1.234 / 1.234
```

```text run=1 from="three-way forks at plastic" rows=0-2
three-way forks at plastic shares: 27 leaves, 3 forks deep
  flat list        0.913    0.921      1.51   2.891 / 0.963
  fork by fork     1.010    0.931      1.58   1.345 / 1.076
```

```text run=1 from="chain, even halves:" rows=0-2
chain, even halves: 13 leaves, 12 forks deep
  flat list        0.500    0.500      1.50   2.180 / 0.923
  fork by fork     1.000    0.500      1.00   1.000 / 1.000
```

```text run=1 from="chain, golden forks," rows=0-2
chain, golden forks, heavy side forks again: 13 leaves, 12 forks deep
  flat list        1.020    0.775      1.64   2.180 / 0.923
  fork by fork     1.232    0.996      1.97   1.329 / 1.329
```

```text run=1 from="chain, 1 light to 15 heavy:"
chain, 1 light to 15 heavy: 13 leaves, 12 forks deep
  flat list        0.812    0.875      1.43   2.180 / 0.923
  fork by fork     3.195    3.773      5.99   4.312 / 4.312
  golden turn      3.745    2.921      1.87   none
  lottery        230.277  102.072     10.50   none
```

The asymmetric control puts a shallow and a deep subtree beneath the same root. Read the number after `/` for the longest completed gap in **root turns**, not the longest wait in own periods:

```text run=1 from="asymmetric, even halves:" rows=0,5-7
asymmetric, even halves: 10 leaves, 4 forks deep
  depth: max lag in turns / longest completed gap in root turns (0 = no pair)
  flat list     2: 0.750/5 4: 0.812/16
  fork by fork  2: 0.500/4 4: 0.938/16
```

```text run=1 from="asymmetric, golden forks:" rows=0,5-7
asymmetric, golden forks: 10 leaves, 4 forks deep
  depth: max lag in turns / longest completed gap in root turns (0 = no pair)
  flat list     2: 0.996/6 4: 0.888/55
  fork by fork  2: 0.796/5 4: 1.034/55
```

**The chain by depth.** The deepest heavy leaf can be further behind under nested service even where its completed gap in root turns is shorter. Compare the flat and nested records at depth 12 (last field) with the share-relative wait in the same chain above.

```text run=1 from="chain, each fork" rows=0-2,7-8
chain, each fork 1 light to 15 heavy: the deepest leaf, over 100000 turns
  forks   fork by fork: behind  ahead  proved   flat list: behind  ahead
      2                 0.969  0.848   0.969              0.609  0.609
     12                 3.195  3.773   4.312              0.749  0.724
     14                 3.420  4.164   4.759              0.749  0.785
```

```text run=1 from="chain, 1 light to 15 heavy:" rows=5-7
  depth: max lag in turns / longest completed gap in root turns (0 = no pair)
  flat list     1: 0.812/22 2: 0.801/24 3: 0.758/26 4: 0.720/26 5: 0.721/28 6: 0.709/31 7: 0.743/31 8: 0.746/33 9: 0.701/35 10: 0.698/37 11: 0.709/39 12: 0.749/44
  fork by fork  1: 0.438/16 2: 0.469/18 3: 0.498/20 4: 0.526/22 5: 0.548/24 6: 0.560/26 7: 0.576/28 8: 0.593/30 9: 0.601/32 10: 0.620/34 11: 0.624/37 12: 3.195/40
```

**Shares that move.** Swapping every fork’s shares halfway through a run is different from changing a share on every visit. In the latter case the fork counts local visits, while the meter charges global entitlement:

```text run=1 from="eight leaves, golden forks; halfway, every" rows=0-2,4
eight leaves, golden forks; halfway, every fork swaps its two shares:
  flat list        0.971    0.864      3.76
  fork by fork     1.003    1.121      2.12
  lottery        209.914  259.275     11.31
```

```text run=1 from="three leaves: v and y"
three leaves: v and y split one half, z has the other half. 10000 turns.
v's most behind / most ahead when its share of that half is
               1/4, 3/4, 1/4, ...     3/4, 1/4, 3/4, ...     3/4 unless v is next
  flat list        0.125 /    0.500       0.375 /    0.500       0.375 /    0.500
  fork by fork  1250.000 /    0.375       0.000 / 1250.125     625.250 /    0.375
  golden turn      0.125 /    3.000       2.000 /    1.500    1561.625 /    0.000
  lottery          6.125 /  118.000       5.000 /  184.625    1437.750 /    0.000
  proved for the flat list whatever the shares do: at most 5/6 behind, 2/3 ahead.
  fork by fork, 1/4 first: in each eight turns v earns two and is served once.
  the last column's opponent knows the rule's state; for the lottery, its seed.
  lottery, the same opponent without the seed: 7.500 /  146.000
```

In the last column the opponent knows the rule’s state; for the lottery that includes its seed. The final row changes only the predictor's seed. It measures one guesser, not all predictors.

**A change in one branch.** Compare choices in the unchanged branch to a run without the swap. Handing over a cancelled leaf’s balance is a different operation: without handover, a positive fractional debt can win a whole turn that nobody uses.

```text run=1 from="eight leaves, golden forks; halfway, one" rows=0-3
eight leaves, golden forks; halfway, one fork in the right half swaps its shares.
turns on which the left half's leaf differs from a run without the swap:
  flat list      19910
  fork by fork       0
```

```text run=1 from="eight leaves, golden forks; the last"
eight leaves, golden forks; the last is cancelled once half a turn behind; 1000 turns.
turns later given to the cancelled leaf, with its balance handed on / left alone:
  flat list      0 / 1   (cancelled after turn 63)
  fork by fork   0 / 0   (cancelled after turn 9)
```

**Generated files.** `files examples/support/snapshot` visits the nonempty UTF-8 files in one folder; add `docs/proofs` for a second fork. Each turn consumes a line, including any terminator. Compare line and byte weights at the first finish. One folder gives the root no choice of branch, so flat and fork-by-fork service agree. Under any rule, total turns less wasted turns must equal the number of lines.

## Where each rule loses

- **Fork by fork loses to the flat list** on the heavy chain and on changing shares. The meter charges entitlements at each root tick. A host counting only local visits asks a different question.
- **The flat list loses branch isolation.** The one-branch swap above changes turns elsewhere. It also needs every leaf’s share in one common grid; here bits per fork times height must not exceed 56. A local fork only needs its own grid, but the measurement still requires the common one.
- **The golden turn** needs no balances, but a task anticipating its next position can accumulate a deficit.
- **The lottery** wanders even on fixed shares. The predictor experiment distinguishes knowing the seed from guessing it. Neither measures a private random source.

If a branch must keep its turns when another changes, choose local forks even if a flat list is possible. If an opponent must not predict the order, use private randomness, not a public turn or a replay seed.

## What it does not show

The measured figures are single runs on the listed trees, lengths and one lottery seed. Nothing here proves that the chain attains its limit, that the golden turn's lag is bounded on these trees, or how the lottery's lag grows. The proved limits for fixed shares do not cover a run after a hand-over of balances. Turns are all the same size; a leaf whose turn costs more than another's needs a different account.

## Tests

[The tests](../../../examples/turns/tests.rs) check, in whole numbers: every leaf of six trees inside the fork-by-fork limit; every leaf of the same trees and of the three moving-share runs inside the flat limit; the chain's deepest leaf more than three turns out fork by fork and under one in the flat list; the alternating share leaving $v$ exactly 1,000 turns behind after 8,000; an opponent with the rule's state putting $v$ more than 400 turns behind in 8,000 under every rule but the flat list, and under 100 against the lottery without its seed; no turn of the other half moved except in the flat list; a settled cancellation keeping the balances' sum at zero and giving the leaf no further turn; an emptied fork passing its share to its sibling; and three small lists of lines each read once with no turn wasted. The kernel is unchanged.
