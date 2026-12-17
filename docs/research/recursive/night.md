# An unattended shift with a damaged receipt

Build both Rust examples in the same profile. The shift opens the files once, never edits them, and hands each successful worker a line to count. The workers and their ticks are a simulation; file reads, word counts, encoding and receiver processes are real.

```sh
cargo build --offline --locked --release --example clock_packet &&
cargo run --offline --locked --release --example night
```

To use a different UTF-8 workload with at least one line:

```sh
cargo build --offline --locked --release --example clock_packet &&
cargo run --offline --locked --release --example night -- examples/support/snapshot/transfer.txt
```

The default reads generated field records. `str::lines()` makes one job per line, including blanks and the unterminated final line. Each `audit located` row names the damaged receipt by file and one-based line; the word count includes successful jobs only. Compare peak commitments, success count, elapsed ticks and worker-ticks independently. The fixed pool starts ready; this comparison does not isolate the effect of growth, assignment or retirement.

## What connects the stages

1. **Admit.** With $n$ lines, `Weights::ends` divides 24 between backlog weight $n$ and reserve weight 256. Use the backlog cut, with a floor of two for the growth experiment. One worker holds that quota. Under [one tick busy, three ticks warming](spawn.md), the child receives the nearest represented cut of $q x^3$, clamped to $[1,q-1]$, where the forward −1 cubic station supplies $x$ satisfying $x+x^3=1$. Each split preserves the sum of positive quotas, so committed workers, **including warming children**, cannot outnumber the quota. Work starts after growth drains. The control starts with all 24 ready.
2. **Assign and measure.** Workers are interchangeable; their three branches are processing modes, not three additional pools. Each gets at most one line per tick. `Weights::ends`, `Partition`, and `credit::serve` distribute assignments on a 4,096-unit grid with 64 units reserved per branch. Given a failure on branch $b$ with share $p_b$, compose a log penalty $-0.04/p_b$, then discount all scores by `fraction(0.998)` after each outcome. Finish the batch before issuing the next, so no decision sees a future result. The control uses the same grant rule with fixed equal input weights. On both runs, job $i$ uses the same draw in 0–99 derived from `turn::golden(i+1)` and the line's byte fingerprint. IDs below $\lfloor n/2\rfloor$ fail if that draw is below the chosen branch's threshold `[5,35,75]`; all remaining IDs use `[65,30,5]`. **Potential outcomes are identical; choosing another branch can change the realized outcome.** These are injected thresholds, not measured error rates of actual workers.
3. **Find.** For exactly the zero-based job $\lfloor n/3\rfloor$, flip one bit of its outgoing audit stamp, independent of its service result. Scan the left candidate subrange's receipts against the input manifest. A mismatch costs two modeled ticks, no mismatch one. The [unequal-cost cut](cost-cut.md) keeps the golden reciprocal share on the cheap answer; the control halves. The search sees neither the chosen ID nor its path. Since exactly one stamp differs, each answer retains the unique bad row; at size one, check its stamp and compare its ID to the planting record. This locates a damaged stamp, not its cause; the fingerprint is not authentication. Probe ticks are a declared tariff, not bytes inspected.
4. **Retire.** A verified result releases the workers. After $s$ of eight allowed ticks, `cut::transport` with factor two and `Weights::ends` retire the rounded fraction $1-(1-s/8)^2$ of the original excess above one. Retire newest first and return each quota to its live parent. At $s=8$ the cut is the full excess; rounding can reach one worker earlier. The control retires all idle extras at its first opportunity. Each shift tick charges one worker-tick per live identity, including search and retirement, not decoder wall time.
5. **Report.** Each of the eight reported totals is a 64-bit field of a fixed-order report. The sibling `clock_packet` encodes each field on the golden clock; a fresh decoder receives only the width, clock and labels. Its `Partition`-based decode must recover every integer. Each policy's `receiver` row is the vector the decoder returned. This checks transport, not the truthfulness of a reporting host.

**Audit.** After each tick, issued jobs must equal successes plus reported failures plus live tickets. Every preceding one-tick ticket ID must now have a terminal receipt; duplicate completions violate the write-once ledger. At finish every source ID must have a receipt. The monitor separately checks live workers against that tick's cap and sums their growth permits. The final search, deadline and receiver checks use the observed outputs, not the policy label.

**Break it.** The third run lowers the cap from 24 to one at tick 1 and forbids new starts. The first child was already committed at tick 0, so the cap verdict fails at tick 1. Quotas conserved the original authority, not the newly desired limit.

```text run=1 from="first broken cap:"
  first broken cap: tick 1, 2 committed identities for 1 slot
```
