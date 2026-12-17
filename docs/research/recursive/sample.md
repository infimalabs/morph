# Keeping one event in four is not estimating one byte in four

On a stream where every fourth event carries 64 bytes and the rest carry zero, keeping those fourth events gives exactly the right **count** and estimates four times the **total**. Moving the retained slot from block to block helps on that stream. A different periodic input defeats the moving slot too.

```sh
cargo run --locked --offline --release --example sample
cargo run --locked --offline --release --example sample -- examples/support/snapshot/transfer.txt examples/support/snapshot/field-records.txt
```

The [Rust consumer](../../../examples/sample.rs) makes its decisions without consulting the event value. Its audit sees all values to measure what was missed; a deployed sampler would not. A source is a file, an event is a line, and its value is its length **in bytes**, including a terminating LF or CRLF. An unterminated last line counts; an empty file has no events. The reader does not have to store a long line. Synthetic inputs have a single source at rate $1/4$. File rates are $1/2,1/4,1/8,1/8$ in argument order, repeating. Sampling by event count does not cap retained bytes.

## What one printed cell means

At prefixes 17, 128, 1,024, 1,692 and the end, when reached, each row gives **kept count : exact target count : estimated minus true bytes**, for all sources together and for each named source. Target counts in eighths print exactly. For source $s$, let $k_s$ be its inverse rate, $n_s$ its arrivals, $x_i$ the byte value, and $b_i$ its zero-or-one decision. The cell reports

$$K_s=\sum b_i,\qquad n_s/k_s,\qquad E_s=\sum (k_s b_i-1)x_i.$$

The overall cell sums these three quantities **by column**. Multiplying the global retained bytes by one average inverse rate would give the wrong estimator. Every rule sees the same input in the same order. Each source keeps its own index when another source runs. Three seeded SplitMix64 threshold controls use the global index and seeds 17, 31 and 73; these are repeatable runs, not confidence limits.

## Which prefix promises hold?

Let $n=qk+r$, $0\le r<k$, at one source. Indices start at zero.

| Rule | How it selects | Count at this prefix |
|---|---|---|
| Every $k$th | Keep slot zero of every block of $k$. | $q+[r>0]$. May lead its allowance. |
| Raw golden | Keep `rank(golden(i), k) == 0`. | Exactly $2^{64}/k$ in the full cycle for these $k$; **not** within one event at every prefix. |
| Block golden | In block $q$, keep slot `rank(golden(q), k)`. | $q+[r>\mathrm{slot}(q)]$. Error at most $1-1/k$ in either direction. |
| Banked block | Same slot, but skip the first block. | Never above $\lfloor n/k\rfloor$, never more than one below that floor. Costs one event at every positive complete-block boundary. |
| Whole quotas | Call `credit.grant(1, Share::of(1,k-1))` on each arrival; start with stored credit bits zero. | Exactly $\lfloor n/k\rfloor$. With a fixed rate this selects the **last** event of each complete block; the carry is not an anti-aliasing device. |
| Seeded random | Keep if the mixed word's rank is zero. | No short-prefix quota. Under independent uniform draws the count has mean $n/k$, not a hard cap. |

**Proof.** `rank` is in $[0,k)$: every complete block contributes one and the unfinished block contributes one exactly when its chosen slot has passed. Skipping block zero subtracts the first such grant; in a later unfinished block this leaves $q-1$ or $q$. For the whole quotas, the [credit identity](../../proofs/credit/grant.md) gives $\lfloor (0+n(2^{64}/k))/2^{64}\rfloor$ grants. These rates divide $2^{64}$; otherwise the exact entitlement uses the represented share. Independently summing the local identities works under **any interleaving**, provided source IDs and counters survive pauses. A global target of 160.5 need not give 160 keeps: floors taken separately can trail the global floor by up to one less than the number of sources. Block position does not need an irrational constant for its count guarantee. If a source requires *both* no early spending *and* the exact floor at every prefix, consecutive differences of the floor determine every decision: there is no freedom to vary the slots.

**What about the unmodified rotation?** On the $D=2^{64}$ grid its odd multiplier $A$ permutes all residues, which proves the complete-cycle result. A complete cycle does not guarantee rounding at a prefix. For example, read the kept and target fields for raw golden here:

```text run=1 from="every fourth event is large" rows=28,30
prefix 1692: true total 27072 bytes; columns: all, then sources in input order
  raw golden    426:423.000:-192  426:423.000:-192
```

There is a weaker deterministic prefix bound, independent of starting phase. Compare a run of $m$ positions to step $h/m$, where $h,m$ are coprime. The latter positions form an equally spaced grid, and each true position is within circular distance $\epsilon=(m-1)|A/D-h/m|$ of its grid point. Enlarging or shrinking the acceptance interval by $\epsilon$ at each end traps its count between the corresponding grid counts; an interval's grid count differs from $m$ times its length by at most one. Thus the error in a complete $m$-block is at most $1+2m\epsilon$. For $m=89,h=55$, $2(m-1)|mA-hD|<D$ using the [integer multiplier](../../../src/turn.rs), so each such block errs by less than two. Split a longer prefix into 89-blocks and bound a remainder of $r'$ positions by $r'(1-1/k)$. This coarse bound is not a claim that the quarter-rate prefix count is rounded. The block rule above gives the stronger promise directly.

## What can be guaranteed about bytes?

If the absolute prefix count error is at most $d$ at a source, partial summation gives

$$|E_s|\le k_s d\left(|x_n|+\sum_{i=1}^{n-1}|x_{i+1}-x_i|\right).$$

Indeed $k_s b_i-1$ is $k_s$ times the difference between successive prefix count errors. Multiplying by $x_i$ and collecting endpoints gives the inequality. A constant or slowly varying value makes count balance useful. A stream of alternating long and short lines can have large variation. Apply the bound within each source, not across file boundaries. For genuinely independent Bernoulli decisions independent of fixed values the estimator is unbiased and its variance is $\sum_i(k_s-1)x_i^2$ over events. It is the standard error of the **mean**, for bounded values and fixed rate, that falls as $1/\sqrt n$; absolute error of a total need not fall. No unbiasedness theorem follows from three fixed seeds.

**Exact adversarial search.** For binary values $0$ and 64 with period $p$, collect the coefficient $c_j=\sum_{i\bmod p=j}(k b_i-1)$ for each residue. To maximize signed error put 64 precisely where $c_j>0$; to minimize it put 64 where $c_j<0$. Compare the two magnitudes. The [search](../../../examples/sample/search.rs) covers *all* masks of every period 1–64 at horizon 4,096 without enumerating $2^{64}$ streams. Its small-horizon test actually enumerates the masks. Ties prefer the shorter period, then positive error. The example prints the masks and replays both witnesses through **every** rule.

Compare the signed error (third field) in the every-kth, raw-golden and block-golden rows. Each block names the input and shows the same final prefix.

```text run=1 from="every fourth event is large" rows=0,37-40
every fourth event is large: one source, target 1/4
prefix 4096: true total 65536 bytes; columns: all, then sources in input order
  every kth     1024:1024.000:+196608  1024:1024.000:+196608
  raw golden    1025:1024.000:+0  1025:1024.000:+0
  block golden  1024:1024.000:+512  1024:1024.000:+512
```

```text run=1 from="raw golden: worst" rows=0,2,39-42
raw golden: worst absolute error with 0 or 64 bytes, 4096 events, periods 1..64: period 55, mask 0x004b5a5adad2d696, signed error +77696 bytes
replaying that periodic witness: one source, target 1/4
prefix 4096: true total 142976 bytes; columns: all, then sources in input order
  every kth     1024:1024.000:-128  1024:1024.000:-128
  raw golden    1025:1024.000:+77696  1025:1024.000:+77696
  block golden  1024:1024.000:-7808  1024:1024.000:-7808
```

```text run=1 from="block golden: worst" rows=0,2,39-42
block golden: worst absolute error with 0 or 64 bytes, 4096 events, periods 1..64: period 55, mask 0x0012496d24925b69, signed error +119040 bytes
replaying that periodic witness: one source, target 1/4
prefix 4096: true total 114432 bytes; columns: all, then sources in input order
  every kth     1024:1024.000:+0  1024:1024.000:+0
  raw golden    1025:1024.000:-8192  1025:1024.000:-8192
  block golden  1024:1024.000:+119040  1024:1024.000:+119040
```

```text run=1 from="only block golden's retained" rows=0,37-40
only block golden's retained events are large: one source, target 1/4
prefix 4096: true total 65536 bytes; columns: all, then sources in input order
  every kth     1024:1024.000:+512  1024:1024.000:+512
  raw golden    1025:1024.000:-256  1025:1024.000:-256
  block golden  1024:1024.000:+196608  1024:1024.000:+196608
```

The last row is not just a losing example. With $K$ keeps and values in $[0,M]$ the largest possible absolute error is $M\max((k-1)K,n-K)$: set only the kept values to $M$, or only the dropped ones. For 1,024 keeps out of 4,096 at $k=4$, $M=64$, both give 196,608. No deterministic count-only schedule can promise an accurate total of unrestricted unseen values. The periodic maxima above are for the given initial phase, rate and horizon, not for all streams.

## File replay and decision

The default samples generated calibration and field records. The first cell in each row is the aggregate; the remaining cells show each source's contribution. An exact per-file count does not imply an exact byte estimate.

One file set and three random draws are **not convincing** as a ranking of samplers.

The [ticket experiment](ticket.md) assigns every event to a shard. Here an event can disappear: the consequence is an **estimation error** measured against bytes, not a shard-load difference. Use per-source floors for a strict count allowance; use banked blocks if changing which position is observed matters enough to pay a one-event startup cost per source. Do not substitute either rule for a statistical sampling design when the data can follow the schedule. No new kernel operation is needed.

## When the caller grants reads rather than source rates

Run `cargo run --locked --offline --release --example sample -- --adaptive`. Four public source IDs arrive each frame. One read token arrives before each frame; in eight frames every source must receive at least one read. These are hard grants, not probabilities. The chooser sets the next block’s counts from the last changes it actually saw, divided by the elapsed frames. An extra read goes to the source with the largest decrease in estimated stale-reading cost. A seeded shuffle determines the read slots. An equally expensive randomized control uses the same calculation but rotates the proposed counts among sources; a fixed-rate control spends two reads per source.

The estimate records the actual value when read and otherwise carries the last paid reading (zero before the first read). Future slots can have zero conditional chance of a read, so this is **not** an unbiased inverse-probability estimate. The report shows each signed byte error, its largest missed source, reads spent on the service floor, quota changes and chooser work. A second fixed-rate control uses the existing golden rotation to order its slots; golden sets the order, not the byte estimator or its guarantees. No plastic-family law is assumed for the source values.

The golden comparator is a translation on the finite word circle: add the existing odd `golden` step modulo $2^{64}$, then sort the eight positions by that word. It approximates rotation by the reciprocal of the positive root of $x^2-x-1$; it does not iterate a Fibonacci state. The adaptive law has no algebraic rate parameter. Writing $s_i$ for the observed absolute byte change per elapsed frame, increasing a source quota from $q_i$ to $q_i+1$ reduces the surrogate $s_i/q_i$ by $s_i/[q_i(q_i+1)]$. The largest such reduction gets the next read; flat evidence favors the least-served source. This prices staleness, not unseen bytes.
