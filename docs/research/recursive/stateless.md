# How close can a stateless cut come to a held one?

A size follows an input. A **stateless** rule computes the size from the input alone. A **held** rule keeps the current size while it is within a width of the input, then moves it to the nearer allowed value.

Run `cargo run --locked --offline --release --example stateless` for generated drift and wobble. To measure arrivals from your own files, append `-- --files DIRECTORY`.

Holding saves at most its width for each one-way run of the input. That bound needs only the input, before any rule runs. Holding gives up agreement: two holders begun at different sizes can see the same inputs and still hold different sizes.

This builds on the nearest rule of [the tolerance study](band.md), which [the ends study](ends.md) and [the following study](follow.md) reuse.

## The setting

The input is a whole number $x(t)$ at ticks $t=0,1,\dots,T$, and a rule gives a whole size $y(t)$.

- **Exact**: $y(t)=x(t)$.
- **Input-only**: $y(t)=f(x(t))$ for a fixed $f$. Exact is one. A **grid** of step $q\ge1$ and offset $o<q$ is another: $f(x)$ is the least number at or above $x$ among the points $kq-o$. A grid is less than a step above its input.
- **Held** in a band of $a$ below and $b$ above, of **width** $W=a+b$:

$$y(t)=\min\bigl(\max(y(t-1),\,x(t)-a,\,0),\ x(t)+b\bigr).$$

The held rule reads one number besides the input, the size there is now. It keeps no record of earlier inputs or sizes. That number has to be the size actually allocated, not the size last asked for.

The cost counted is **travel**, $\sum_{t=1}^{T}|y(t)-y(t-1)|$. Every rule begins on its own size for the first input: $y(0)=x(0)$ for exact and held, the grid's point for a grid. The cost of reaching $y(0)$ from anywhere else is not counted for any rule. $E$ is the travel of exact following and $H$ that of the held rule.

A **one-way run** is a longest stretch over which the input never rises or never falls, ticks where it stands still included. Its **length** is how far the input moves over it. The lengths $r_1,\dots,r_k$ sum to $E$.

## What is proved

**1. Holding travels no more than exact following and saves at most its width for each run.**

$$0\ \le\ E-H\ \le\ \sum_{j=1}^{k}\min(W,\,r_j)\ \le\ kW.$$

*Proof.* Exact following is a schedule inside the bands from the same start, and by the first statement of [the tolerance study](band.md#what-is-proved) the held rule travels no more than any such schedule. For the other side take a rising run from $x=u$ to $x=u+r$. Entering it the held size is at most $u+b$, either because it was allowed at $u$ or, on the first run, because it is $u$. Over a rising run the upper end of the band rises, so the size is never pushed down and its travel is the difference of its last and first values. Its last value is at least $u+r-a$. So it travels at least $r-W$, and never less than nothing, where exact travels $r$. A falling run is the same with the ends exchanged, and the cut-off at zero only raises a lower end. $\blacksquare$

The bound is reached. In the band $[x-2,\,x]$ the input 0, 5, 0, 5 from 0 has three runs of 5; exact travels 15 and held travels 9, saving 2 on each. It is not always reached: a run shorter than the width saves at most its own length, and the first run saves at most $a$ if it rises and $b$ if it falls.

**2. Summed over its offsets, a grid travels the step times what exact following travels.** For every input and every step $q$, with $G_o$ the travel of the grid of offset $o$,

$$\sum_{o=0}^{q-1}G_o\ =\ q\,E.$$

*Proof.* When the input goes from $u$ to $v>u$ a grid moves $q$ times the number of its points in $[u,v)$, because its size is the least point at or above the input. Each whole number in $[u,v)$ is a point of exactly one of the $q$ offsets, so the points counted over all offsets number $v-u$. Sum over the ticks. $\blacksquare$

The mean over all offsets is exactly $E$. For $q>1$, no offset saves travel on every input: crossing its grid point by one costs a whole step. For $q=1$ the grid is exact. The identity uses one offset for the whole path and no cap. The Rust example refuses an unrepresentable output rather than clipping it. At step 2 and offset 1 even `u64::MAX` is a valid grid point.

**3. An input-only rule within a band pays for unit wobbles somewhere.** Let $f$ stay within a band of width $W$ of its input over the positions $0,\dots,D$. Then

$$\sum_{i=0}^{D-1}|f(i+1)-f(i)|\ \ge\ |f(D)-f(0)|\ \ge\ D-W.$$

*Proof.* The first step is the triangle inequality. For the second, $f(D)\ge D-a$ and $f(0)\le b$. $\blacksquare$

When the input steps between $i$ and $i+1$ and back, an input-only rule travels $|f(i+1)-f(i)|$ at every tick, exact following travels 1, and a held rule of any width at least 1 travels at most 1 in all. So over the $D$ positions an input-only rule pays on average at least $1-W/D$ of what exact following pays. It can choose where the wobble costs, not whether. The statement says nothing when $W\ge D$: a rule allowed to be that far off can stay still.

**4. Two holders agree once the input has been seen at two values a width apart, and need not before.** Let two holders of the same band read the same input from different sizes. They are never further apart than they began, and at most $W$ apart after their first tick. From the first tick at which the highest input seen so far is $W$ or more above the lowest, they hold the same size. If no such tick has come and no lower end has been cut off at zero, two holders begun far enough apart still differ.

The span test is sufficient even on a capped line. The converse assumes the common band still contains two legal sizes: a cap can force agreement earlier. For example, at a constant input of `u64::MAX`, the Rust band's saturating upper end makes `[x,x+1]` a singleton. No input movement is needed.

*Proof.* The rule moves a size to the nearest point of an interval, which keeps order and never increases a distance; after one tick both are inside one band. Let the lowest input so far be $m$, at tick $p$, and the highest $M\ge m+W$, at tick $q>p$. At tick $p$ both are at most $m+b$. After that a size rises only when a lower end pushes it, to at most $M-a$, so entering tick $q$ both are at most $\max(m+b,\,M-a)=M-a$. At tick $q$ the lower end is $M-a$ and both are moved onto it. Equal sizes stay equal. The case $q<p$ is the same from above. Conversely, if $M-m<W$ and nothing was cut off, every band so far contains $[M-a,\,m+b]$, which has more than one point; a holder begun below it stands on its lower end and one begun above it on its upper end. $\blacksquare$

## What is measured

**File arrivals.** With `--files DIRECTORY`, each regular UTF-8 text file sends up to eight lines per tick. Sum their bytes, including line endings, and round up to workers of 64 bytes. The report compares the rules over six widths from 1 to 32. *Holders agree by* is the tick of statement 4, counted from one.

**Can the grid targets be used as cuts?** Rounding can exceed the line. With step 3 and offset 0, inputs 3 and 4 map to 3 and 6; clipping at 4 reduces travel from 3 to 1. Clipping a common offset preserves order because both maps are monotone, but the travel identity in statement 2 is for the uncapped grid.

**Made-up drift and wobble.** Each input gets a fixed drift per tick plus a whole number from zero to the listed wobble. Each row uses the same pseudorandom sequence. Percentages round down.

```text run=1 from="made-up input,"
made-up input, 256 ticks: a drift each tick plus a wobble of zero to the stated most, drawn
from a fixed sequence; width 8
  drift  wobble  runs   exact    held  held/exact  at most saved   grid least    grid most
      0       0     0       0       0           -              0       0 at 0       0 at 0
      0       2   128     201       0          0%            201       0 at 1     963 at 8
      0       8   158     779       6          0%            779       0 at 1   1,206 at 5
      0      32   169   2,864   1,682         58%          1,238   2,709 at 1   2,979 at 5
      1       0     1     256     256        100%              8     252 at 1     261 at 0
      1       2    48     303     255         84%            179     270 at 1     333 at 5
      1       8   152     805     259         32%            760     711 at 6     882 at 3
      1      32   165   2,886   1,704         59%          1,230   2,781 at 6   2,952 at 0
      2       0     1     512     512        100%              8     504 at 1     513 at 0
      2       2     1     511     511        100%              8     504 at 0     513 at 1
      2       8   130     885     514         58%            668     765 at 5   1,071 at 1
      2      32   169   2,924   1,746         59%          1,238   2,736 at 4   2,988 at 6
      8       0     1   2,048   2,048        100%              8   2,043 at 1   2,052 at 0
      8       2     1   2,047   2,047        100%              8   2,043 at 0   2,052 at 4
      8       8     1   2,047   2,047        100%              8   2,043 at 0   2,052 at 4
      8      32   133   3,374   2,526         74%            960   3,294 at 4   3,492 at 2
```

When wobble fits within the width, holding can eliminate nearly all travel; crossing a grid point can still move a full step. When drift is at least wobble the input never reverses, so holding saves nothing on these runs.

**A wobble of one at every position.** The same grid repeatedly pays for some crossings and nothing for others:

```text run=1 from="a wobble of one,"
a wobble of one, 100 ticks, at each of 64 positions; width 8
  exact following moves 100 at every position, 6,400 in all
  a grid of step 9 moves 900 at 8 positions and nothing at 56, 7,200 in all; any rule reading
    only the input and staying within the width moves at least 5,600 in all
  holding moves at most 1 at a position, 64 in all
```

## Reading an input

Statement 1 needs only the input. Divide **at most** by exact travel to bound the fraction a holder could save before choosing a rule; divide **saved** by the same denominator for the observed fraction.

What the stateless rule keeps is agreement. Any two readers of the same input compute the same size, at every tick, with nothing shared. Statement 4 says when holders reach that: after the input has spanned the width, and until then they can differ by up to the width. A partition that two readers must compute alike from the input, such as the cells of [the coder](coder.md) or a table of offsets, needs the stateless cut and does not count travel at all.

## Where each loses, and what is outside

- **Exact following loses on inputs that turn.** Compare exact and held on a wobble with no drift.
- **A grid does not repair that.** Its mean travel over offsets is exact following’s. The generated rows show that individual offsets can cost less or more.
- **Holding loses agreement.** A short input span may leave two holders apart for the entire record. It also needs the present allocation.
- **Holding saves little on drift.** One run can save at most the width once.
- **Holding sits off the input.** A held size is up to the width from the input for as long as the input lets it. What that costs is not counted here; [the following study](follow.md) counts it for a pool.
- **Outside.** One size at a time. [The ends study](ends.md) treats ordered boundaries; [the re-division study](redivide.md) treats coupled parts that must sum to a fixed total. Travel is the only cost here: not owners changed, work delayed or reaching the first size.
