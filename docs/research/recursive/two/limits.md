# Two limits do not imply two fair shares

Run `cargo run --locked --offline --release --example two_limits`. Two jobs can be equally entitled to the calls made, or to the tokens spent, without being able to get both. This is not a rounding error: for the smallest strictly positive example below, even an offline scheduler must miss one share by at least **100 units after 1,000 calls**. It can still obey both spending caps exactly.

## What a share means here

Both tick capacities are positive integers: the rule comparisons normalize spending by these capacities. A resource with zero capacity can never admit a call that needs it; if every call costs zero on that axis, drop it and use the scalar rule.

At the beginning of each tick the host can spend at most $B_0$ and $B_1$ units. Unused capacity expires at the end of the tick. Each task offers its next indivisible turn in FIFO order and declares both costs. A turn may start only if **both** components fit; the host debits both before the next choice. Nothing is split, canceled or advanced past the head. At least one component costs a positive integer. For the file replay, the units are bytes and worker slots: a worker handles one line per tick and cannot reuse its slot in that tick. This is not a claim about unknown costs or running calls with different lifetimes.

After a call of cost $c_r$, each of the $h$ tasks that had a head **before** the call earns $c_r/h$; the selected task spends $c_r$. Debt is cumulative earned minus spent. Missing demand earns nothing. With $n$ persistent tasks this is $D_{ir}=S_r/n-s_{ir}$, where $S_r$ is total spending and $s_{ir}$ is task $i$'s spending. The [Rust replay](../../../../examples/two_limits.rs) reports each task's peak absolute debt on each resource after every call, exactly, with denominator $\operatorname{lcm}(1,\ldots,n)$. Unused capacity through tick $t$ is $t B_r-S_r$ in native units. Every admission checks both remaining capacities; no rule can breach a cap.

| Rule | How to pick the next head (earliest task on a score tie) |
|---|---|
| FirstAxis / SecondAxis | Greatest debt in resource 0 / 1. |
| Sum | Greatest $D_{i0}/B_0+D_{i1}/B_1$. Normalizing by a tick of capacity prevents a change of units from silently changing the objective. |
| Dominant | For each head pick the component maximizing $c_r/B_r$ (first on a tie); compare its task's normalized debt on that component. This is a local choice based on the **next** bundle, not a theorem about dominant-resource fairness. |
| Private | Each task also receives $B_r/n$ private credit per resource per tick, initially zero, capped at $B_r$ per account. Admit only if both private credits **and** the physical budgets cover the bundle. Rotate among eligible tasks. Accumulated private credit cannot increase this tick's physical cap. |
| WaitFirst / WaitSecond | Rank **all** offered heads by debt on the selected axis. If the winner cannot fit, end the tick; do not substitute a cheaper task. |
| TwoOfFive | For the specific persistent pair $(1,1),(1,2)$, use the exact minimum-worst-distance sequence below; wait when its next call cannot fit. Not a general file policy. |

## The smallest obstruction

Start with two perpetually backlogged equal tasks, A costing $(1,1)$ and B costing $(1,2)$. After $N$ calls, let $b$ be the number made by B. Twice A's debts are $x=2b-N$ and $y=3b-N$; B's are their negatives. Equalizing the first resource calls for $b=N/2$; equalizing the second calls for $b=N/3$. More precisely,

$$N=|3x-2y|\le5\max(|x|,|y|),\qquad \max_{i,r}|D_{ir}|\ge N/10.$$

The terminal lower bound is attained at $b=2N/5$ when $5$ divides $N$. This is a terminal optimum, not a claim that the peak on every preceding turn equals it. The executable tries **all** $N+1$ terminal counts; its distance is expressed in half units:

```text run=1 from="10 calls: best" rows=0,2
10 calls: best possible terminal worst distance = 2/2 units
1000 calls: best possible terminal worst distance = 200/2 units
```

Ordering need not be enumerated for this meter; the two counts determine the terminal debt exactly. Refusing every turn can hold debt at zero against *actual* spending, so the impossibility is conditional on unbounded service. With capacities $(4,6)$ even a fresh half-refill covers either bundle: every tested rule can make progress each tick.

**Best at every completed prefix, not just at the endpoint.** For this pair, $x\le y$, so twice the worst native-unit distance is $\max(N-2b,3b-N)$. The two lines meet at $2N/5$. Below the crossing each unit of shortfall adds two to the doubled distance; above it each unit of excess adds three. Round up when the fractional part is at least $3/5$ (either choice ties there). The resulting $b_N=\lfloor(2N+2)/5\rfloor$ starts at zero and increases by zero or one, so the minimizing counts can all be realized by one sequence: `A B A B A` repeated. At residues $N\bmod5=0,1,2,3,4$, the exact excess over $N/10$ is respectively $(0,4,3,2,6)/10$. At *each* prefix it attains the integer optimum, hence also the smallest running peak. It does **not** keep either resource bounded: at $N=5k$ both distances equal $k/2$. This choice treats one unit on either axis as equally costly to miss; rescaling an axis changes the objective.

**How small?** For two fixed cost vectors $u,v$, bounded debts at unbounded service require $a u-b v$ to stay bounded for call counts $a,b$. If $u,v$ have nonzero determinant, the inverse of the two-column matrix maps any bounded difference to bounded counts, a contradiction. Conversely, two nonzero collinear integer profiles have integer multiplicities making their totals identical. A repeating block in those multiplicities has bounded prefix errors when both calls fit a fresh tick (no throughput promise). The [search](../../../../examples/two_limits/witness.rs) orders unordered distinct pairs by increasing largest integer entry, then lexicographically, and finds the first nonzero determinant. For positive costs the first is `(1,1),(1,2)`; max entry one offers only `(1,1)`. If a resource can be free, `(0,1),(1,0)` already fails with max entry one: each task is the only consumer of its own resource. A zero-cost pair is not a turn. One task has no inter-task debt, and one resource with bounded positive turn costs admits the [scalar spent-unit bound](../budget.md#what-is-proved). This minimality is for the stated class of fixed profiles, not all possible definitions of fairness.

## What the rules buy

For the persistent pair, compare runs at the same tick. `calls` is in task order A, B; `spent` and `unused` are in resource order. `peak` gives a pair of debt numerators per task. Divide by two for native units. The two tasks have identical absolute peaks because their debts sum to zero.

```text run=1 from="Two persistent tasks," rows=0,4,7,16,19,22,26
Two persistent tasks, calls A=[1,1], B=[1,2].
FirstAxis t=1000 open calls=[2000, 2000] spent=[4000, 6000] unused=[0, 0] peak=[[1, 2000], [1, 2000]]/2 live=2
SecondAxis t=1000 open calls=[2667, 1333] spent=[4000, 5333] unused=[0, 667] peak=[[1334, 1], [1334, 1]]/2 live=2
Private t=1000 open calls=[2000, 1500] spent=[3500, 5000] unused=[500, 1000] peak=[[500, 1001], [500, 1001]]/2 live=2
WaitFirst t=1000 open calls=[2000, 2000] spent=[4000, 6000] unused=[0, 0] peak=[[1, 2000], [1, 2000]]/2 live=2
WaitSecond t=1000 open calls=[2667, 1333] spent=[4000, 5333] unused=[0, 667] peak=[[1334, 1], [1334, 1]]/2 live=2
TwoOfFive t=1000 open calls=[2400, 1600] spent=[4000, 5600] unused=[0, 400] peak=[[800, 801], [800, 801]]/2 live=2
```

Waiting costs nothing compared to its corresponding fill rule on this packing. A common bundle is the positive control: the scalar half-call bound applies to both resources.

```text run=1 from="Common [3,1] bundle:"
Common [3,1] bundle: scalar serve kept both peak distances at [3, 1]/2 through 101 calls.
```

### A share that survives a second cap

Assume $n$ continuously backlogged tasks, equal shares, zero initial debts, instantaneous known nonnegative indivisible costs, and each head fits a fresh tick. Let $M$ bound the per-call cost on the favored axis. WaitFirst and WaitSecond serve a task whose spending on that axis is **least**, since all earn equally. If its old spending is the minimum $m$, increasing it by at most $M$ keeps all totals in $[m,m+M]$, by induction from zero. Waiting preserves them unchanged. Each total is therefore within $(n-1)M/n$ of their mean after **every** call. There is at least one call per tick while backlogged, but no lower bound here on how much of both capacities is used.

| Policy under the stated hard caps | Resource 0, for persistent equal tasks | Resource 1, same domain |
|---|---|---|
| FirstAxis, SecondAxis, Sum, Dominant (fill any fitting head) | No uniform bound: packing witness below | No uniform bound: transpose the witness |
| WaitFirst | At most $(n-1)M_0/n$ | Unbounded, even on repeated $(1,1),(1,2)$ |
| WaitSecond | Unbounded, even on repeated $(1,1),(1,2)$ | At most $(n-1)M_1/n$ |
| Private | Unbounded despite separate refills | Unbounded on the same schedule |
| TwoOfFive (its specified pair only) | $k/2$ after $5k$ calls | $k/2$ after $5k$ calls |

**Why skipping can break even the favored share.** Give A cost $(1,1)$ and B cost $(1,4)$ under caps $(10,6)$. Any rule that always fills a fitting head must spend all six units on axis 1: A can fill any hole, and the other cap cannot bind first. At most one B fits, hence at least two A calls per tick. At tick $t$, A is over its first-axis share by at least $t/2$, regardless of scoring or ties. Transposing costs and caps proves the same lower bound for axis 1. On the original $(1,1),(1,2)$ witness, the determinant inequality also proves the **unfavored** axis of either waiting rule grows without bound: at every prefix $N$ with $N/10$ above the favored-axis constant, the other axis must be at least $N/10$.

**Private-credit witness.** With caps $(4,8)$, costs $(1,1),(1,3)$, each task gets two and four credits per tick. A takes two calls each tick. B takes $\lfloor4t/3\rfloor$ calls cumulatively: its remainder of zero, one or two on the second axis survives the refill cap of eight, and its first account always covers up to two calls that tick. These maxima fit the physical budgets together (at most four calls, at most eight units), so tie order cannot change the totals. A's first-axis excess is at least $t/3$ and B's second-axis excess is at least $t/2$. Individual spending ceilings are not guarantees about shares of *actual* spending.

Compare the same two rules and the same duration after increasing B’s cost and changing the capacities. Ending the tick at a blocked head keeps the first share but completes fewer cheap calls and worsens the second share:

```text run=1 from="Packing obstruction:" rows=0,4,19
Packing obstruction: A=[1,1], B=[1,4]; a fitting cheap call can bypass a blocked expensive head.
FirstAxis t=1000 open calls=[2000, 1000] spent=[3000, 6000] unused=[7000, 0] peak=[[1000, 2002], [1000, 2002]]/2 live=2
WaitFirst t=1000 open calls=[1001, 1000] spent=[2001, 5001] unused=[7999, 999] peak=[[1, 3000], [1, 3000]]/2 live=2
```

## Generated lines, two constraints

Each line costs its full byte length and one slot. Each tick offers 3,072 bytes and 32 slots. Read byte and slot debt separately; after EOF only the remaining files earn shares. Compare finish time and final spending, not raw unused capacity alone: a longer run was offered more capacity.

Divide the final byte and slot totals by their respective capacities and round each up. The larger result is a lower bound, not a promise that whole FIFO lines can attain it.

**Kernel decision:** one scalar `serve` suffices when resources come in identical bundles. With variable but collinear costs, settle the common scalar cost as in the budget study. For independent resources the host must still check both caps and decide which entitlement to privilege. Two independent scalar picks can ask for different tasks; there is no joint grant that makes the incompatible debts disappear. No kernel change.
