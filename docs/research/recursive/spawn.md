# Give the child a quota, not a view of the pool

One worker must grow a pool to 32. Starting a child occupies the parent for one tick; the child needs three ticks to warm up. The parent should give the child **10 slots' worth of work**, counting the child itself, and keep 22. Repeat the same local rule at both branches. All 32 workers are ready at tick **11**, the earliest possible. Halving also lands on 32, but at tick **15**. A one-tick-old shared count instead leaves **60** workers ready at tick 12.

```sh
cargo run --offline --locked --release --example spawn -- 32
```

The argument is the **largest target**, not a single requested target. The [simulator](../../../examples/spawn.rs) prints every size from 1 through that number for each timing pair. Default 64; accepted range 1–512 inclusive. The failure demonstrations always request 32, regardless of the argument. This is a discrete-event worker model, not a live process launcher.

## What can be ready by a deadline?

One worker is ready at tick zero. If it issues a spawn at tick $s$, the parent can next act at $s+a$ and the child at $s+b$, with positive integers $a\le b$. Both count as **committed identities** immediately; neither is necessarily ready. Independent branches can act at the same tick. Idle workers stay ready. Resources, other than the target count and those delays, are unlimited.

Let $C(t)$ be the **largest number simultaneously ready** at tick $t$ from one initial worker. It is not the number of launches, and the maxima at different ticks need not come from a single always-spawning trace. For $0\le t<b$, $C(t)=1$: a new child could not be ready in time. For $t\ge b$,

$$C(t)=C(t-a)+C(t-b).$$

**Upper bound.** Waiting cannot improve the deadline: shift a first spawn earlier and idle if necessary. Its two branches have at most $t-a$ and $t-b$ ticks to act. Not spawning produces just one. **Construction.** For every $1<n\le C(t)$ give the parent $\min(n-1,C(t-a))$ and the child the remainder. Both counts are positive and within the respective capacities. Induction produces exactly $n$ ready workers, which may idle until the deadline. Thus the earliest tick is the first $t$ with $C(t)\ge n$. The executable constructs this integer witness and checks its finish for **every printed target**.

That is exactly the [unequal-cost search decision tree](cost-cut.md#the-optimum-without-searching), read forward. A search follows only the branch selected by an answer and must bound its **worst** path length. Spawning executes **both** branches concurrently and must wait for its **last** leaf. Sequentially executing both branches would be a different cost law. The common primitive here is a prefix tree with two edge durations, not a new scheduler hidden in a scale factor.

## Can workers choose the split without a clock or global count?

Take the unique $0<x<1$ with $x^a+x^b=1$. The child receives $k=\operatorname{round}(n x^b)$ slots of quota, limited to $[1,n-1]$ for $n>1$; the parent keeps $n-k$. A worker with quota one never spawns. The half rule uses the same mechanism with $1/2$ instead. Rounding is nearest-even on the represented cut with `Weights::ends`. In this simulation the common read-only table of splits saves repeating the same calculation; each worker indexes it only by **its own** quota.

**Safety and termination, for any positive split.** Each handoff replaces one positive integer by two whose sum is unchanged. Even warming identities hold positive quotas, so the count can never exceed the initial sum. Each successful split adds one identity; every nonterminal branch strictly decreases its quota. With finite delays, no loss and eventual execution, the terminal quotas are all one. There are exactly $n$ identities and $n-1$ handoffs.

**Speed is a separate assertion.** For equal delays, halving gives a balanced tree. For the three unequal pairs, the [real-share remainder theorem](cost-cut.md#rounding-the-share-exact-at-the-stations-and-where-that-ends) shows nearest rounding fits both branch capacities at the optimal deadline for every size. Rounding the child rather than the parent makes no difference for irrational cuts at integer sizes (there are no exact half ties); at equal costs either choice for an odd size is balanced. This all-size statement concerns the exact real shares. The code bisects the power equation in binary64, then quantizes the represented share. The following results concern **each of the 512 integer targets 1 through 512**, not all machine integers.

| Parent:child ticks | Child share | Local: exact & earliest | Half: exact & earliest | Worst half delay / first target | Worst delayed excess / first target |
| --- | ---: | ---: | ---: | --- | --- |
| 1:1 | 0.500000000 | 512 | 512 | 0 / 1 | 767 / 257 |
| 1:2 | 0.381966011 | 512 | 4 | 5 / 342 | 609 / 378 |
| 2:3 | 0.430159709 | 512 | 5 | 5 / 342 | 350 / 466 |
| 1:3 | 0.317672196 | 512 | 2 | 10 / 342 | 465 / 407 |

**The delayed comparator.** At the start of tick $t$, each ready worker reads the number of identities committed at the **start of tick $t-1$**, initially one. If the reading is below target, every ready worker issues a spawn; there is no atomic last-slot reservation. All then wait the same parent/child delays as the quota rules. This is a specific shared-counter protocol, not a claim that all shared or atomic counters overshoot. The printed finish is the first tick with everyone ready **after** decisions and no further starts. With extras this is a drained but *wrong-sized* pool, not an exact arrival. Counts only grow, so final excess equals peak excess. Columns report that finish tick, excess, and handoffs for each policy. The largest delayed finish penalty was one tick for all four pairs, but the count could be very wrong. The per-target rows identify all ties; the summary reports the first and how many.

## Three ways the local guarantee can fail

Under true delays 1:3 and target 32:

- **An unreconciled failure:** delete the first child and the ten permits it received, while charging the parent its busy time. The survivors can produce exactly **22** workers. The simulation reaches 22 ready at tick 11 after 22 attempts (21 successful). Blindly reissuing ten permits without establishing the original child's fate could instead duplicate ownership.
- **A timing error:** split as if delays were 1:1 but execute at 1:3. All **32** still arrive, four ticks late relative to the tuned plan. Conservation does not depend on the timing model; optimal speed does.
- **A moving limit:** after the initial launch lower the cap from 32 to one at tick 1, disallowing further launches immediately. The second identity is already committed. Both are ready at tick 3, one over the new cap. Freezing new admissions does not cancel an in-flight worker or synchronously reclaim its quota.

**Contraction.** After draining, the [simulator](../../../examples/spawn/pool.rs) retires children in reverse creation order, returning each quota to its live parent. A descendant was necessarily created later than its ancestor; reversing this order always yields a leaf whose children have already retired. Successful growth from 1 to 32 therefore takes 31 reverse handoffs to restore one owner of all 32 permits. This inverts ownership and the dependency tree. It does not undo completed work, promise equal wall time, restore lost permits, reclaim a child during warm-up, or prove fastest retirement under a different shutdown protocol. Spawn failure recovery, cancellation, authority over quotas and real warm-up measurements belong to the host. No kernel change is required.
