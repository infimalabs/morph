# Sharing a budget when turns cost different amounts

One worker gives out turns, but the turns are not equal: a turn spends some amount of a shared budget (tokens, bytes, seconds) and the amount is known only when the turn ends. Every task has a share of the budget. Who should take the next turn so that no task strays far from its share of what has been spent?

```sh
cargo run --offline --locked --release --example budget
cargo run --offline --locked --release --example budget -- files examples/support/snapshot
cargo run --offline --locked --release --example budget -- files examples/support/snapshot docs/proofs
```

The [experiment](../../../examples/budget.rs) runs six rules on the same tasks, the same costs and the same budget. The short answer:

- **Serve whoever is owed most, in spent units, and settle the true cost afterwards.** Two versions are proved to keep every task within a fixed distance of its share whatever the shares and costs do, as long as no turn exceeds a stated largest turn $C$. That distance is about $C$ times the logarithm of the number of tasks, and it does not grow with the length of the run.
- **Reserve the largest turn, then refund the change** has the better proved limit, and no rule that must choose before it learns the cost can have a better one. With unequal shares and turns far below the largest it pays a standing price for that caution.
- **Charge one unit, then the rest afterwards** has a limit about one largest turn worse than reserving.
- **Fairness in turns is not fairness in spending.** On eight even shares, a rule can give each task one turn per round and still hand most of the budget to the task whose turns always cost 64.
- **The size of a turn matters.** One turn of 640 units puts its task seven eighths of that ahead under every ordered rule. It is still just one turn: the bound concerns bytes or tokens, not turn counts.

## Who pays for escaping binary data?

Run `cargo run --locked --offline --example budget -- serial`. The
[link](../../../examples/budget/serial.rs) sends up to four payload bytes
per frame. Stream 0 sends only delimiters and escapes; stream 1 starts
with NUL and `ff` (hex). Each frame carries a stream byte, a two-byte
little-endian payload offset and the data. Replace each `7e` or `7d`
with `7d` followed by the byte XOR `20`, then append `7e`.

Both runs require room for 14 bytes before picking: the ID and terminator
take one each, everything else may double. The first two frames carry
four bytes each but cost 12 and 8. **Stream 1 gets the third turn when
paying by transmitted bytes; stream 0 gets it when paying by turns.**
Both reconstruct both inputs under the same 82-byte allowance. An
exhausted stream stops earning and keeps its balance.

Appending to the local link spends the bytes. Only a complete in-order
decode acknowledges the next offset. Until then the sender blocks, even
though it has settled the bill. Pause after acknowledgment with both
endpoints intact: retain the inputs, offsets, balances, remaining allowance
and received prefixes. This is not crash recovery. It assumes a reliable
ordered link and trusted receipts, not detection of arbitrary byte changes.

`cargo test --locked --offline --example budget serial::` checks the
balances, byte counts, interruption and refusal cases.

## When does a larger serial frame earn its turn?

`cargo run --locked --offline --example budget -- frame-tune` compares
ceilings of two, four and six payload bytes on one link. Before every
pick the host checks one common worst-case reservation $2n+6$ for all
released streams. The owed-bytes rule keeps its original ranking
parameter; it settles the actual wire bytes, then a trusted receipt
advances the stream's offset. No second frame is outstanding. A
boundary restart restores acknowledged offsets, balances, received
prefixes and the tuner observations; this is not crash recovery.

The tuner moves one size at a time. It aims small when both streams
have data and the oldest released byte has waited at least 14 ticks,
or when a currently eligible stream's last settled frame had at
least one escape per two payload bytes. Otherwise it aims large.
Header escapes count toward transmission but not this observed
payload ratio. The comparison includes fixed small and large,
last settled ratio without the wait rule, and a fixed size trained
on a separate, earlier tape. The sender tries both fixed sizes on
that history, chooses the cheaper one (large on ties) and pays both
training bills once. Only the chosen ceiling carries into delivery.
Training on the measured bytes instead would leak their escape
density into the very first decision.
The two ablations print the first ceiling that removing the
corresponding observation changes.

The tape swaps the streams' escape density and then switches back.
Other arms repeat quiet data or reverse each release's content
under a tight cap. Release counts are visible; future byte values
are not. The modeled link sends one octet per tick; arrival time
includes header and escape bytes, and an entire frame completes
before the receiver credits its original byte offsets. The bill
counts emitted octets, encoder header/payload and decoder scan/parse
inspections, queued byte-ticks, size switches, decision work and
missed original byte deadlines. It distinguishes an unreservable
frame from a drained stream. These units and costs are chosen for
the replay, not measurements or a parameter recommendation.
On the quiet tape, fixed six delivers all 72 bytes on time for a
bill of 1449. The tuner downsizes after observing wait, but pays
1820 and delivers only 66 on time. The oldest wait alone does not
tell the host whether more turns will shorten the queue.

Supply a text tape with `budget frame-tune FILE`. The first line is
the reservation cap. Each other line is `STREAM RELEASE DEADLINE HEX`;
releases are nondecreasing by stream and a deadline includes its final
tick. The default history sends `ABC` on stream 0 at tick 0, due at
tick 6. To substitute an independent history with the same cap and
format, use `budget frame-tune FILE HISTORY`. Each tape starts its
own clock. For example, a delivery file:

```text
10
0 1 7 7e7d
0 10 30 002a
1 2 30 00
```

The first two bytes drain intact but miss their deadline.
`cargo test --locked --offline --example budget frame_tune`
checks literal wire lengths, deadlines by byte offset, exact receive
and restart, tight admission, and the losing and ablation controls.

## Does a shorter vibration report arrive sooner?

Run `cargo run --locked --offline --example budget -- alarm`. The
[replay](../../../examples/budget/alarm.rs) seals two 16-pair blocks and
a 64-byte binary transfer before service starts. The nonzero counts
are $a_{15}=2$ and $b_{18}=-3$ (indices from zero). Each block alone
scores zero. Together they score six: the decisive lag product crosses
the packet boundary. The alarm requires a strictly positive score.

Send either the [ordered summaries](plastic-selector.md#can-a-receiver-score-a-window-cut-into-packets)
or the original signed pairs with the same epoch, serial, tick and count
headers. Epoch 7 starts at sample tick 40. Both arms use the same
byte-charged link above, with 16-byte chunks. Each service tick adds
64 or 512 bytes to a bank initially empty. Reserve 38 before each
frame and refund unused bytes immediately. The host supplies the window
address, count, encoding, threshold and deadline independently.

At 64 bytes per tick the summary answers by tick four; the literal
samples miss. At 512 both answer in tick one despite different lengths.
`wire` counts transmitted bytes per stream including escapes. `current`
is the answer available at the deadline; `None` is not a negative.
`outstanding` gives unacknowledged payload bytes at that cut. Keep
sending, count the extra wire bytes through `drain`, and compare the
recovered file byte for byte. The final score checks against a direct
scan, never as an input to the receiver.

Append `PAIRS FILE` for two signed 16-bit integers per text line and
an arbitrary binary file. Each encoded stream must fit 65,535 bytes.
This measures service after collection, not sampling latency, CPU
time or a network with loss. `cargo test --locked --offline --example
budget alarm_` checks escaping, exact and one-short reservations, late
delivery, interruption, duplicate refusal and resume at an acknowledged
prefix with the same budget and balances.

## The setting and what is counted

There are $n$ tasks. Before each turn every task has a whole-number share $w_i$ of one fixed total $W$; shares may be zero and may change before any turn. The rule picks a task. The task takes its turn and only then reports the cost $c$, a whole number of spent units with $0\le c\le C$.

After each turn a task has **earned** the sum of $(w_i/W)\,c$ over all turns so far, by anyone, and has **spent** the sum of $c$ over its own turns. Its **lag** is earned minus spent: positive is **behind**, negative is **ahead**. Every lag is an exact integer over $W$, read after every turn. Each table shows the largest in each direction over all tasks and all turns of a run. The lags of all tasks always add to zero.

Shares arrive as real-number weights and are issued as whole numbers by the kernel's [`Weights::ends`](../../../src/split.rs). Everything below is relative to the issued whole-number shares, not to the weights.

Before the turn, [`credit::reserve`](../../../src/credit.rs) adds $Lw_i$ to each balance, picks the largest (lowest index on a tie) and subtracts $LW$ from the winner. When the cost arrives, `credit::settle` uses the same partition and pick: add $(c-L)w_i$ to each balance and subtract $(c-L)W$ from the winner. The whole number $L$ sets how far ahead the rule looks:

- $L=1$ is **charged after**: one unit up front, the rest when the cost is known.
- $L=C$ is **reserve, refund**: the largest turn up front, the unspent part returned.

The other rules: **rotation with carry** goes round in order, adds each task its share of one unit per task per round, and gives a task the turn while its carry is positive, charging it the true cost (the usual way to do this with a round-robin). **Equal turns** is the kernel's `serve` unchanged: a turn counts one whatever it cost. **Strict rotation** gives one turn each in order. **The lottery** draws a position among the shares.

## What is proved

Write $H_n=1+\frac12+\dots+\frac1n$.

**Limit for one list, starting from zero balances.** Let $1\le L\le C$ be whole numbers. Shares may depend on previous turns but must be set before the pick; the cost may be chosen after seeing the pick. For every such sequence with $0\le c\le C$, after every turn and for every task,

$$-\Bigl(C-\frac Ln\Bigr)\ \le\ \text{lag}\ \le\ L\,(H_n-1)+(C-L)\,H_{n-1}.$$

| Rule | Most behind | Most ahead |
| --- | --- | --- |
| Charged after, $L=1$ | $C\,H_{n-1}-\bigl(1-\frac1n\bigr)$ | $C-\frac1n$ |
| Reserve, refund, $L=C$ | $C\,(H_n-1)$ | $C\,\bigl(1-\frac1n\bigr)$ |

With $C=1$ both rows give the kernel's limits for [`serve`](../../proofs/credit/serve.md). If every turn costs exactly one, the rule and its balances are `serve` itself; a zero-cost turn instead cancels the provisional charge.

*What the limit counts and needs.* It counts lag in spent units after every turn, for a fixed share denominator $W$, costs at most $C$, and no manual balance transfers. It does not cover an oversized turn or extend past a stopped task's balance transfer; the measurements of those cases are separate.

The [kernel proof](../../proofs/credit/settle.md) derives both limits, the matching reserve lower bound on divisible grids, and separate sufficient number ranges for settlement and for the next pick. For example, with two equal shares, $W=2^{57},L=1,c=65$, the individual final balances $\pm65\cdot2^{56}$ fit, although $(c-L)W=2^{63}$ does not fit `i64`. `settle` uses the net correction and accepts this turn. A refusal leaves the post-pick balances unchanged.

**Forks with fixed edge shares.** Keep every edge share on the path fixed, but let turn costs vary within the cap. Let $s$ be the share of child $c$ within fork $f$, and let every fork run the owed rule on the costs of the turns that visit it. Writing $\sigma$ for product shares and $S$ for spending, the child's lag is

$$\sigma_f\,s\,S_{\text{all}}-S_c\ =\ s\,\bigl(\sigma_f\,S_{\text{all}}-S_f\bigr)+\bigl(s\,S_f-S_c\bigr),$$

its share of the fork's lag plus its own lag inside the fork. The second part obeys the limits above with $n$ the fork's number of children. So the limits add up along a path, each weighted by the shares below it, as in the [turn-taking experiment](turns.md) with each fork's term replaced by the limits above. One list of product shares has the single limit instead.

This path bound does **not** hold for moving edge shares. Global earned spend sums the product share at *every* turn; a child account sees only visits to its fork. In the [moving-share example](turns.md), the root visits the fork on odd turns. The child's share alternates between 1/4 on those turns and 3/4 on the even turns. At unit cost it earns two of every eight root units but receives only one: after $8q$ turns its lag is $q$. One flat list, updated with the current product shares on every turn, still has the flat bound.

## What is measured

Eight tasks; compare the first $B=1{,}000{,}000$ spent units. Each task's $k$-th turn costs the same under every rule. The scheduler charges each indivisible turn in full. If a turn costs $c$ after $s<B$ units, the meter counts $\min(c,B-s)$ toward both spend and entitlement; the rest is reported as excess, not refunded. This is an observation at a common cost, not a way to interrupt a turn. Within a turn each task's lag is linear in the cost counted, so the peak on a clipped prefix is at an endpoint. Figures are peak behind / peak ahead, rounded to one decimal; each row's excess lists the final turn's overrun for the four cost columns.

```text run=1 from="even shares;" rows=0-5,7
even shares; largest behind / ahead of any task, in spent units
                             all turns 1     1 to 64, any task    one task always 64    every 50th turn 64
  charged after            0.9 /      0.9        44.6 /     50.9         8.8 /     56.0        56.0 /     56.0  excess [0, 26, 0, 0]
  reserve, refund          0.9 /      0.9        44.6 /     50.9         8.8 /     56.0        56.0 /     56.0  excess [0, 26, 0, 0]
  rotation, carry          0.9 /      0.9        44.6 /     50.9         8.8 /     56.0        56.0 /     56.0  excess [0, 26, 0, 0]
  equal turns              0.9 /      0.9      2187.8 /   1935.6    110916.0 / 776412.0        56.0 /     56.0  excess [0, 8, 28, 0]
  lottery                858.8 /    628.0      5206.8 /   4166.5    110882.0 / 775480.1       912.4 /   1009.5  excess [0, 9, 0, 0]
```

```text run=1 from="shares falling" rows=0-4,6-7
shares falling by the golden ratio, 38.9% down to 1.3%; largest behind / ahead of any task, in spent units
                             all turns 1     1 to 64, any task    one task always 64    every 50th turn 64
  charged after            0.9 /      0.7        61.5 /     55.5        16.0 /     39.1        66.0 /     61.1  excess [0, 6, 60, 31]
  reserve, refund          7.6 /     17.6        46.2 /     49.8        15.4 /     56.0        50.6 /     55.6  excess [0, 46, 17, 58]
  rotation, carry          2.1 /      2.4       119.9 /     62.2        17.2 /     40.2       117.0 /     62.9  excess [0, 50, 60, 61]
  strict rotation     265274.0 / 111557.0    264008.0 / 111669.2    227111.7 / 511138.0    265274.0 / 111557.0  excess [0, 8, 28, 0]
  lottery                602.6 /    408.6      3970.1 /   7617.0    231991.7 / 586593.0      1102.5 /    785.1  excess [0, 17, 29, 34]
```

The program states the proved limits for eight tasks and largest turn 64, and compares all sixteen owed-rule runs of the two tables with them in whole numbers:

```text run=1 from="proved for any shares"
proved for any shares and any costs up to 64, behind / ahead:
  charged after      165.1 /   63.9
  reserve, refund    109.9 /   56.0
  owed-rule runs in the two tables above beyond their limit, in whole numbers: 0 of 16
```

With even shares, reserving adds the same amount to every task before the pick, so it changes no pick: the two owed rules take identical turns (tested). The rotation with carry gives the same figures as they do on even shares in these runs; that is an observation, not a proof.

**The task whose every turn is the largest.** With even shares, its part of everything spent:

```text run=1 from="one task always 64" rows=0-2,4
one task always 64, even shares: its part of everything spent (its share is 12.50%)
  charged after     12.50%
  reserve, refund   12.50%
  equal turns       90.14%
```

**Shares that change.** Golden shares, costs 1 to 64, the order of the shares reversed at half the budget:

```text run=1 from="golden shares, costs" rows=0-2,5
golden shares, costs 1 to 64; at half the budget the shares reverse order:
  charged after         61.5 /     56.1  excess 41
  reserve, refund       45.9 /     50.2  excess 41
  strict rotation   131709.7 /  56327.8  excess 8
```

**One turn ten times the largest.** Even shares, every turn one unit but one of 640. Every ordered rule puts that turn's task $640\,(1-\frac18)$ ahead:

```text run=1 from="even shares, all turns 1" rows=0-2,6
even shares, all turns 1 but one turn of 640, ten times the stated largest:
  charged after         80.8 /    560.0
  reserve, refund       80.8 /    560.0
  lottery              938.6 /    642.9
```

**Every sequence, searched to the end.** With shares in twelfths the program visits every state the owed rule can reach under every sequence of shares and of whole costs from 1 to the largest turn. Figures are in twelfths of a spent unit, with the proved limit in brackets:

```text run=1 from="every sequence"
every sequence of shares in twelfths and of whole costs up to the largest turn,
searched to the end; figures in twelfths of a spent unit:
  tasks  largest turn  look ahead  most behind (limit)  most ahead (limit)  states
      2             4           1           42 ( 42)           42 ( 42)      84
      2             4           4           24 ( 24)           24 ( 24)      48
      3             4           1           64 ( 64)           44 ( 44)    7518
      3             4           2           56 ( 56)           40 ( 40)    6012
      3             4           4           40 ( 40)           32 ( 32)    3432
      4             2           2           26 ( 26)           18 ( 18)   35720
  look ahead 1 is charged after; look ahead at the largest turn is reserve and refund.
```

Both limits are reached exactly in all six, so on this total neither can be lowered for these sizes. That is a finding for twelfths and these six rows; for other totals and more tasks the limits are proved but not shown to be reached.

**Matched departure.** Task four leaves immediately after the 15,000th completed turn, independently of its balance. Even at 64 units per turn this precedes the horizon. Its future share is zero, it is left out of the pick, and its balance stays with it; the independent meter does not erase its past spend or entitlement. Every rule completes the measured million units with no grant to the retired task. Distances are peaks over the whole run, not just the moment of departure. Sharing the balance out among the seven that stay instead gives the same figure in every cell: one departure does not tell the two treatments apart, and the [idle note](idle.md) shows that repeated ones do.

```text run=1 from="task four leaves" rows=0-5,12-15
task four leaves after 15000 completed turns under every rule.
  kept       it is left out of the pick and its balance stays with it
  handed on  its balance is shared out among the others in proportion to their shares
  policy           balance    stop turn  spent then     peak behind /    ahead   idle    metered   charged over  result
  charged after    kept          15000    491198       43.9 /     52.2      0   1000000   1000014  +14  complete
                   handed on     15000    491198       43.9 /     52.2      0   1000000   1000014  +14  complete
  strict rotation  kept          15000    490720     1998.3 /   1961.2      0   1000000   1000024  +24  complete
                   handed on     15000    490720     1998.3 /   1961.2      0   1000000   1000024  +24  complete
  lottery          kept          15000    490900     6268.6 /   4906.4      0   1000000   1000005   +5  complete
                   handed on     15000    490900     6268.6 /   4906.4      0   1000000   1000005   +5  complete
```

**Liveness counterexample, not a matched stop.** For the two owed rules only, stop task four as soon as it is owed most after half the budget. Left out of the pick with its balance kept, or with its balance handed on, both rules finish the million units with no grant to the stopped task. Leave its balance alone and hand the kernel every balance (**ranked**), and charged-after repeats a zero-cost grant to it immediately; reserve/refund first serves some live work and then stalls. Each such run stops after 1,000 consecutive idle grants. No cost changes the balances during that streak, so deterministic selection repeats. Neither reaches the million-unit horizon, so their measured peaks cannot be compared as if they had.

```text run=1 from="liveness control" rows=0-3,5-6,8
liveness control only: remove task four when owed most after half the budget.
  ranked     its balance is untouched and the kernel is handed every balance, its own included
  policy           balance    stop turn  spent then     peak behind /    ahead   idle    metered   charged over  result
  charged after    kept          15292    500357       43.9 /     53.6      0   1000000   1000021  +21  complete
                   ranked        15292    500357       43.9 /     49.9   1000    500357    500357   +0  stalled
  reserve, refund  kept          15292    500357       43.9 /     53.6      0   1000000   1000021  +21  complete
                   ranked        15292    500357       43.9 /     49.9   1000    500553    500553   +0  stalled
```

**When a task can stop.** The harmonic limits rank everyone, even at zero share. Instead, keep sleepers' balances but rank only ready tasks. For $n$ fixed identities starting level, with $0<L\le C$ and costs at most $C$, the error bound is $(2C-L)(n-1)/2$ either way: here 444.5 for charged after and 224 for reserve/refund. It does not cover handing balances on.

**Would knowing the cost change the pick?** From a ledger that passes the [continuation test](idle.md#guarantees-and-their-limits), try the preferred pick on a copy and settle at the cap. If that passes, every smaller charge lies between two passing ledgers and satisfies the same linear bounds. If it fails and the cost is unknown, reserve the cap on the original ledger instead.

In this [four-task example](../../../examples/budget/tests.rs), start A–D at `3, −11, −2, 10` ticks, four ticks per unit, cap two. Keeping each balance within 11 ticks requires every pair to stay within 15 ticks together, sleepers included. Only A and C are ready, with widths `0:4`. Reserving two picks C and changes nothing. Reserving one picks A. At cost one A and C end at `−1, 2`; at two they end at `−5, 6`. Each task still fits, but C and D together are owed 16. Wake only those two at `3:1` and cost two: both score 12, so either pick breaks the promise.

The cost is the same whoever wins. Price the largest absolute **ready** balance after the pick. At odds `3:1` for short versus long, the weighted rows for A and C are `[[6,9],[6,3]]`. Both average $12/4$ ticks, but only C is safe without a reading. A timely exact reading lets us pick A on short and C on long for $9/4$ ticks before fees. [`price_read`](../../../src/paid_read.rs) buys at fee zero and stops at one tick.

**Can sleepers change the purchase?** Set the odds to `7:1` and the fee to half a tick. In half ticks the quote stops: picking A costs $40/8$, reading costs $(34+8)/8$. But A is unsafe without a reading, so **buy**: the reading costs $21/8$ ticks against C's $24/8$. Change only sleepers B and D to `−10, 9`. Now even an expensive A leaves C and D at 15 together. **Stop** and pick A for $20/8$ ticks. The ready losses and quote never changed; the set of safe picks did.

**A tree.** A chain of six forks, each one light leaf to fifteen heavy, seven leaves:

```text run=1 from="chain of 6 forks"
chain of 6 forks, 1 light to 15 heavy; largest behind / ahead of any of the 7 leaves
                                                 one list          fork by fork
  charged after   all turns 1               0.8 /    0.8          2.5 /    2.2  excess 0/0
  charged after   1 to 64, any task        67.4 /   55.7        223.3 /   59.6  excess 25/21
  reserve, refund all turns 1               6.9 /   34.6         28.0 /  143.8  excess 0/0
  reserve, refund 1 to 64, any task        41.1 /   50.4         79.3 /  161.2  excess 25/52
```

The turn-taking finding carries over with the unit changed: one list of product shares stays near one largest turn, and forks that each decide alone add up along the heavy path. This is one chain; no claim is made here for other shapes beyond the proved recurrence.

**Text files.** `files examples/support/snapshot` reads generated records. A turn consumes a line including its terminator. Reserve service gets the longest line as its cap. The report compares byte-weighted and even shares, with the finished file's balance kept or handed on. Add `docs/proofs` for a second input directory.

**Against byte pacing.** The [flow experiment](flow.md) waits for enough byte allowance before releasing a line. Here a line of $c$ bytes moves its file $c(1-p)$ bytes toward ahead, where $p$ is its share. Flow carries an indivisible line as waiting bytes; budget service records a lead that later turns repay.

## Where it loses

- **Reserving when turns are small and shares unequal.** With golden shares and every turn one unit, reserve and refund sits further from the shares than charged after. Its better limit is a worst-case guarantee.
- **Equal turn counts need not give equal spend.** With all turns one unit, equal turns matches charged after exactly, and with even shares and every task's fiftieth turn costing 64 both reach the same extremes. But costs of 1 to 64 drawn the same way for each task leave equal turns far behind over the million-unit run.
- **No cap-independent bound in spent units.** Start eight even tasks from zero. Whichever takes the first turn, a cost $c$ puts it $7c/8$ units ahead. Make $c$ arbitrarily large and no uniform spent-unit bound survives, although its turn-count lead is only $7/8$ of a turn. The one turn of 640 among unit turns shows it under the five ordered policies; the reserve bound of $64\,(1-\frac18)$ assumes $C=64$.
- **Even inside the cap, one largest turn costs 56 ordinary ones.** In the fiftieth-turn column with even shares every rule but the lottery is that far ahead: the task that draws a 64-unit turn is $64\,(1-\frac18)$ ahead at once.
- **A stopped task left on the books stops the worker.** Zero-cost turns never reduce a balance. Leave a task that cannot run out of the pick, or the two owed rules spin.
- **Fork by fork.** On the chain with costs of 1 to 64, charged after fork by fork falls more than three times as far behind as one list.
- **The rotation with carry is a real competitor.** It ties the owed rules on even shares and needs no search for the most owed task. With golden shares and mixed costs it falls about twice as far behind as charged after, and no limit for it is proved here.
- **The largest turn must be known.** The file run reads it from the files first. A consumer that cannot bound a turn has no limit to state.

When multiple bills remain open, a different question is whether a **group alert** can already be settled. The [delayed-receipt experiment](group-alert.md) keeps issue-time shares and enforced charge ranges, then compares the exact group bounds with polling or waiting for every bill.

## Tests

[The tests](../../../examples/budget/tests.rs) check, in whole numbers: both limits reached exactly in the searches for two and three tasks (the four-task row is compared by the tour); the limit formulas at three hand-worked points and their refusals; the limits holding over 20,000 turns for 2, 3, 5, 7 and 8 tasks with shares redrawn every turn, about a third of them zero, and costs from 0 to a largest turn of 1, 3 and 64; every owed-rule arrangement of the two tables inside its limit over 200,000 units (the program compares the full runs); charged after at one unit a turn equal to the kernel rule, balance for balance; even shares making the two owed rules take identical turns; the always-largest task's 12.50% and 90.14%; one turn of 640 passing the proved limit and leaving its task exactly 560 ahead; the stopped task spinning when ranked with the rest and given no turn when left out or handed on; both stops inside the limit proved for pauses when the balance is kept; the chain inside the one-list limit and inside the fork-by-fork recurrence, leaf by leaf; and every file's line costs adding up to its size on disk, with every rule reading every byte.
