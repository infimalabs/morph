# How much past fits in 32 checkpoints?

A cap and a coverage guarantee are different promises. At a million ticks, even an offline reader cannot cover every past age to within a third with 32 checkpoints. Compare the minimum in the million-tick header below with the cap.

```sh
cargo run --offline --locked --release --example forget
# Substitute another generated text file:
cargo run --offline --locked --release --example forget -- examples/support/snapshot/transfer.txt
```

The [example](../../../examples/forget.rs) prints all six policies at three horizons, checks every tick through one million, then prints the actual text surviving a 32-line memory. The budget counts **records**, not bytes. An unbounded line can itself be large.

For a byte limit and a named payload rather than an approximate age,
use the [multi-stream archive replay](#can-a-tighter-byte-limit-keep-each-streams-recent-records).

## Can a tighter byte limit keep each stream's recent records?

**Pin each stream's last two messages, not its last two arrivals.**
The [replay](../../../examples/byte_archive.rs) has two unequal streams,
one boundary marker and two equal payloads with different IDs. After
the first stream's burst, a 59-byte hot limit fits the four required
messages and their index, but 58 cannot. The attempt at 58 leaves
the previous image and its authority unchanged.

A cap that fits at both ends may still be too small for a handoff.
Before the first burst message, the hot floor is 47 bytes. Copying
the new five-byte message while keeping the previous floor costs a
new four-byte index row and a one-byte transfer cell: peak 57. It
settles at 50 after the former floor message retires. At 50 the
copy-first change refuses without retiring that message. This is a
property of verify-before-release storage, not a lower bound on
rollback-capable storage in general.

The limit prices a two-byte hot header, four bytes per index row,
resident payload bytes and transfer overlap. The cold store is separate:
it keeps a three-byte header and exact payload per record, including a
header for the marker. Keeping a hot payload does not retire its cold
copy. Counts are for the encoded regions, not Rust bookkeeping, allocator
capacity, or an I/O benchmark. Restart reopens the same byte regions
without rematerializing them. There is no crash or persistence guarantee.

All four policies start with the same history, archive and read limits.
They make their eviction choices at 69 bytes, before seeing the changed
requests. They protect the same floors. The shared pool takes spare
bytes first from the stream holding the most, oldest first within that
stream. Pinned global LRU takes the oldest optional record (the last
access was its arrival); largest-first evicts by payload size, oldest
on a tie. Direct lookup holds no optional payload. Relaxing the cap to
79 permits new work but does not prefetch discarded records.

The cold address must resolve to the right ID, stream and length before
payload access. Identity is not content equality. A reply requested before
the cap change can carry the right bytes and still be stale at delivery.
The scorer compares returned bytes against the separate complete source;
a wrong identity or payload, a missing result, and a correct late reply
have different verdicts. The reader trusts the immutable store; a length
and ID check is not a general integrity check.

The host supplies arrival times: one tick from hot and three from cold;
the changed trace is due after one tick, at the same deadline in every
arm. No latency is inferred from byte counts. The four warm requests
all hit the floor and read 33 logical bytes in each arm. On the six
changed requests:

| Policy | Hot bytes | Cold bytes retained | Logical bytes read (cold) | Deadline misses |
| --- | ---: | ---: | ---: | ---: |
| Floors + shared pool | 67 | 68 | 40 (6) | 3 |
| Pinned global LRU | 68 | 68 | 43 (12) | 4 |
| Largest-first | 69 | 68 | 40 (8) | 3 |
| Direct lookup | 59 | 68 | 46 (20) | 5 |

Two requests name no available message. The pool and largest-first tie
on misses but save different IDs: the pool serves the old quiet-stream
message and a larger burst message; largest-first serves both `dup`
records. The program bills archive writes, hot copies, reads of
encoded rows and writes on eviction separately from query payload
reads; neither query trace writes or copies a payload.

Keep extra state only when the value of avoided misses and access
charges pays for the additional byte residence and movement. For the
pool versus direct lookup, two fewer misses and fourteen fewer cold
read bytes on the changed trace must pay for eight more resident hot
bytes over the interval at the host's prices. Charging preparation too,
the pool reads 74 more logical bytes overall and writes two fewer; it
copies the same number. Price cold reads as a surcharge only if
already charging total reads. For requests confined to the floors,
direct lookup reads less overall and uses the smallest resident image.

Run `cargo run --locked --offline --example byte_archive` for the
ledger and `cargo test --locked --offline --example byte_archive`
for the exact-byte, stale-reply and handoff checks. This addresses
[a particular immutable record](extensible-sensor.md#change-what-is-retained-while-the-carriage-is-moving),
not the nearest age or the meaning of discarded text.

## A local expiration rule

Tick $t$ means $t$ records have arrived. Record $i$, numbered from zero, has age $a=t-i$; the newest is age **one**, not zero. For an integer query $q$ from 1 through $t$, return the *youngest retained age at least* $q$. A newer record cannot answer. The ratio returned age / requested age is the cost. If no record is old enough, cost is infinite. ID zero has priority zero and never expires under the lifetime rules.

Let $D=2^{64}$, $P_i$ the integer returned by `turn::golden(i)`, and $d$ a nonnegative dial in units of $1/D$. To remove any ambiguity about units, store the integer threshold $\theta=dD$: dial 12 stores $12D$. Keep the record exactly while

$$ (t-i)P_i \le \theta. $$

For positive priority its lifetime in ticks is $\lfloor\theta/P_i\rfloor$; a lifetime below one declines the arrival. Products and cutoff comparisons are `u128`. Increasing age or decreasing the dial never revives a record. Copies with the same numbering, tick and dial can independently decide what to drop. This does not recover missing data or synchronize the copies' clocks.

## Why some old record is always near the requested age

Use normalized priorities $u_i=P_i/D$. Suppose every consecutive block of $L$ arrivals contains a priority at most $c/L$. For $d>c$, put $L=\lceil cq/(d-c)\rceil$. Look in the age interval from $q$ through $q+L-1$. Its oldest age is less than $q+cq/(d-c)$. If the interval extends past the history, the pinned oldest record already answers. Otherwise its lowest priority satisfies

$$ (q+L-1)\min u_i \le (q+L-1)c/L \le d. $$

That record is retained and at most $F=d/(d-c)$ times the requested age. The conclusion also holds for a nonincreasing dial at its *current* setting: anything eligible now was eligible at every earlier age. For smaller dials this proof gives no constant factor; the pinned oldest alone gives the crude bound $t$. A zero dial need not keep the newest record.

- **Golden: $c=3$ through histories of 24,157,817 ticks.** A consecutive block is a rotation of the prefix of that length. Its largest circular gap is less than three times the mean $1/L$: the [exact finite-grid certificate](../../proofs/turn.md#exact-circular-spacing-for-every-prefix) gives largest/smallest below 2.6181 on that range. The next point clockwise from zero is at most one largest gap away. This is a bound for the actual `u64` multiplier, not a theorem about using binary64 to evaluate an irrational number. Beyond the certified range the same proof works with a separately certified gap constant, not automatically with three.
- **Bit reversal: $c=2$.** Among $L$ consecutive IDs there is a multiple of $B=2^{\lfloor\log_2 L\rfloor}$. Its reversed word begins with $\log_2 B$ zero bits, hence $u_i<1/B<2/L$ (and $1/B=1/L$ at powers of two). No alignment assumption on the block. No ID wrap in this experiment.
- **Random control:** fixed-seed SplitMix64 priorities, with the same pinned origin. Having a uniform-looking marginal gives no such deterministic spacing guarantee. This experiment exhibits a miss, not an estimate of its probability over seeds.

**Storage.** The exact count is $N(t,d)=\sum_{i=0}^{t-1}[(t-i)P_i\le dD]$. A useful upper bound groups ages into bands $[B,2B-1]$ for powers of two $B\le t$. Each band has at most $B$ consecutive priorities and only ones in $[0,d/B]$ can survive. In the golden block the minimum spacing exceeds $1/(3B)$ by the same gap certificate (a single point is trivial). This admits at most $1+\lfloor 3d\rfloor$ records per band. For reversed bits the low bits of the IDs are distinct within the band, so there is at most one per bin of width $1/B$ and at most $1+\lfloor d\rfloor$ eligible bins. Thus total storage is at most $(1+\lfloor\log_2 t\rfloor)$ times the respective per-band bound, or $t$ if smaller. The program checks both count bounds and both coverage bounds by integer arithmetic **at every tick 1 through 1,000,000 inclusive**.

At fixed dial 12 the proved bounds are $4/3$ for golden and $6/5$ for bit reversal. Compare those bounds with the worst *observed* ratios and the random control’s first miss. A fixed dial does not fix the storage budget.

```text run=1 from="Every tick 1..="
Every tick 1..=1000000 inclusive, fixed dial 12; integer tests before decimal display:
  golden (bound 4/3): largest factor 10731/9135 = 1.174713 at tick 841784
  bit reversal (bound 6/5): largest factor 6663/5640 = 1.181383 at tick 529927
  seeded random (no bound): largest factor 627/162 = 3.870370 at tick 371871
  random first exceeds 4/3 at tick 50: 29/18
```

## Equal counts, and the price of a hard cap

For a retained sequence of increasing ages $b_1,\ldots,b_m$, put $b_0=0$. On the covered interval $1\ldots b_m$, the exact worst ratio is $\max_j b_j/(b_{j-1}+1)$: the *first* query after the preceding checkpoint is the expensive one. Conversely, from covered age $e$, the furthest next checkpoint compatible with factor $F\ge1$ is $\lfloor F(e+1)\rfloor$. Start at zero and repeat until reaching the horizon, clamping the last age to the horizon. This attains the least possible count: no other sequence of the same length reaches further, by induction. It is an **offline** lower bound on any online scheme, not a policy allowed to reconstruct its preferred set tomorrow.

For each matched horizon the three lifetime policies are calibrated separately. The 32nd smallest age-priority product is the constant cutoff; the program checks the 33rd is strictly greater. This uses only IDs and a known *final* horizon to price a counterfactual run, never reads back an expired payload. Constant cutoffs may hold more than 32 at earlier ticks. The three controls are the newest 32, every $k$-th ID starting at zero ($k=t/32$ for these divisible horizons), and an online stateful store. On overflow the stateful store protects the origin and evicts the record leaving the smallest ratio across its newly merged gap, evicting the older on a tie. This minimizes the immediate worst ratio after one deletion (unchanged gaps cannot improve by deleting an interior checkpoint); it does **not** optimize tomorrow's choices.

Each header gives the offline minimum count at the same target factor. Each policy row instead gives the achieved factor, reach and minimum storage for **that** reach and factor. The newest policy covers only recent ages; a unit ratio there does not imply finite loss on the full history.

```text run=1 from="Equal count at tick 1024;" rows=0,1,3,4,6,8-9,11,12
Equal count at tick 1024; offline minimum for full history at factor 4/3: 21
  golden         32  oldest    1024/1024  worst covered     325/237     =   1.3713  full finite  minimum 20  extra 12
    losing case: greedy with 28 checkpoints reaches 1024/769, tighter than golden with 32
  bit reversal   32  oldest    1024/1024  worst covered      12/9       =   1.3333  full finite  minimum 21  extra 11
  seeded random  32  oldest    1024/1024  worst covered      27/15      =   1.8000  full finite  minimum 12  extra 20
  newest         32  oldest      32/1024  worst covered       1/1       =   1.0000  full infinite  minimum 32  extra 0
  every k-th     32  oldest    1024/1024  worst covered      32/1       =  32.0000  full finite  minimum 2  extra 30
  least loss     32  oldest    1024/1024  worst covered      32/25      =   1.2800  full finite  minimum 24  extra 8
  fixed dial 12 checkpoint counts [golden, reversed, random]: [65, 64, 62]
```

```text run=1 from="Equal count at tick 32768;" rows=0,1,3,5,7-8,10,11
Equal count at tick 32768; offline minimum for full history at factor 4/3: 33
  golden         32  oldest   32768/32768  worst covered     218/130     =   1.6769  full finite  minimum 20  extra 12
  bit reversal   32  oldest   32768/32768  worst covered   12288/8193    =   1.4998  full finite  minimum 25  extra 7
  seeded random  32  oldest   32768/32768  worst covered     639/132     =   4.8409  full finite  minimum 7  extra 25
  newest         32  oldest      32/32768  worst covered       1/1       =   1.0000  full infinite  minimum 32  extra 0
  every k-th     32  oldest   32768/32768  worst covered    1024/1       = 1024.0000  full finite  minimum 2  extra 30
  least loss     32  oldest   32768/32768  worst covered   24576/16385   =   1.4999  full finite  minimum 25  extra 7
  fixed dial 12 checkpoint counts [golden, reversed, random]: [107, 104, 102]
```

```text run=1 from="Equal count at tick 1000000;" rows=0,1,3,5,7-8,10,11
Equal count at tick 1000000; offline minimum for full history at factor 4/3: 45
  golden         32  oldest 1000000/1000000  worst covered  214328/92936   =   2.3062  full finite  minimum 17  extra 15
  bit reversal   32  oldest 1000000/1000000  worst covered     128/65      =   1.9692  full finite  minimum 21  extra 11
  seeded random  32  oldest 1000000/1000000  worst covered    4861/715     =   6.7986  full finite  minimum 8  extra 24
  newest         32  oldest      32/1000000  worst covered       1/1       =   1.0000  full infinite  minimum 32  extra 0
  every k-th     32  oldest 1000000/1000000  worst covered   31250/1       = 31250.0000  full finite  minimum 2  extra 30
  least loss     32  oldest 1000000/1000000  worst covered  627814/321841  =   1.9507  full finite  minimum 21  extra 11
  fixed dial 12 checkpoint counts [golden, reversed, random]: [146, 147, 151]
```

The first snapshot includes a stateful store that beats golden with fewer checkpoints. A tighter golden cutoff can only remove records. Fixed-dial golden, in exchange, needs no agreement on deletion choices beyond ID, time and dial. The fixed-dial counts below the policy rows are not matched-budget runs.

**Online cap, no advance knowledge of the horizon.** Start golden at dial 12 and expire ineligible records before considering each arrival. If admitting it would exceed 32, find the largest integer score among survivors and candidate and lower $\theta$ to that score minus one; discard all ties *before* storing the new payload. The largest score is positive since the origin is the only zero here. The cap now holds, the threshold never rises, and the shrinking set never needs backfill. Replicas either run this same deterministic controller or receive its dial; unlike a fixed dial, the controller needs the current survivors. The audit independently checks that every surviving old ID was present one tick earlier. Compare the snapshot factor with the worst factor so far. Even the worst observation is not a universal error bound.

```text run=1 from="Equal count at tick 1024;" rows=0,13
Equal count at tick 1024; offline minimum for full history at factor 4/3: 21
  online golden cap 32: kept 27, peak count 32, dial 4.368013, factor now 1.4150, worst so far 36/24 at tick 1015; no restorations
```

```text run=1 from="Equal count at tick 32768;" rows=0,12
Equal count at tick 32768; offline minimum for full history at factor 4/3: 33
  online golden cap 32: kept 27, peak count 32, dial 2.619018, factor now 1.8000, worst so far 158/70 at tick 31344; no restorations
```

```text run=1 from="Equal count at tick 1000000;" rows=0,12
Equal count at tick 1000000; offline minimum for full history at factor 4/3: 45
  online golden cap 32: kept 23, peak count 32, dial 1.704412, factor now 3.1135, worst so far 5521/1341 at tick 834977; no restorations
```

**What the file loses.** The survivor count includes blank lines. The content query compares matches in the retained text with matches in the complete input:

```text run=1 from="examples/support/snapshot/field-records.txt:"
examples/support/snapshot/field-records.txt: 29 of 846 lines retained under cap 32; printed numbers are one-based
```

```text run=1 from="Lines containing 'manual review'"
Lines containing 'manual review': 0 retained of 1 input; no content pin in this policy.
```

A checkpoint close in age does not answer that query. Reserve and charge separate slots for important records. Age thinning is for interchangeable snapshots, not a semantic archive.

## Can past requests choose which ages to retain?

Run `cargo run --locked --offline --release --example forget -- --adaptive`.
This replay fixes the cap at 32 payloads for every arm. Each tick delivers
one payload, the store decides what to keep, and only then do the queries
for that tick arrive. A query pays one unit of loss unless the
youngest retained checkpoint at least as old as the requested age is also
at most 25% older. No arm can fetch an expired payload. Query scoring uses
the actual requested ages, not the representatives used to choose evictions.

At a full store, compare keeping the incoming record with keeping each
existing record (except the origin), deleting whichever one would hurt
the fewest past requests if their age distribution recurred. The estimator
keeps counts in power-of-two age bands and scores each band at its midpoint,
rounded down. Ties use the original greedy coverage criterion. The frozen
control stops counting after 256 deliveries; the greedy control ignores
queries entirely; the fixed lifetime control uses dial 12 and refuses an
arrival if expiration has not opened a slot.

All arms warm up on the same recent requests and score the same 768
deliveries on each suffix: stationary recent demand, bursts for older
ages, or an aged return. The replay reports the actual miss count, payload
slots, end-of-suffix coverage and worst covered-age ratio anywhere on the
scored suffix. Chooser work counts inspected counters, candidate gaps
and query bands within each gap for the weighted arms; it counts candidate
gaps for greedy and inspected age-priority products for fixed lifetime.
These are work counts, not elapsed times. The 128 bytes of histogram
counters are additional retained metadata, not payload slots; checkpoint
IDs and, for lifetime, priorities and the dial are stored separately.
Resuming uses the saved clock, policy state and payloads only.

The adaptive and frozen arms tie greedy on all three workloads: 0 misses
in the stationary case and 2 in each of the other cases. The adaptive
chooser does more work without answering additional requests. The fixed
lifetime control misses 233, 331, and 72 respectively. For these workloads
use greedy; reallocating by this coarse age histogram buys no improvement.
