# When one queued item is enough

Two stages need not wait for acknowledgements or agree on their initial phase to pass indivisible work at the same fractional rate. They **do** have to agree on the clock, the accumulated entitlement and what one unit buys. Clocking only the mean is not enough: compare the carry/carry and carry/coin queue peaks in [the matched run](#same-rate-is-not-the-same-service).

```sh
cargo run --offline --locked --release --example flow
# Substitute any nonempty file for the final byte-stream replay:
cargo run --offline --locked --release --example flow -- examples/support/snapshot/transfer.txt
```

The [Rust consumer](../../../examples/flow.rs) offers one opportunity per stage per tick. Arrivals enter **before** service; unused service expires. Buffers are lossless, and the synthetic source is never short of work. A stage may forward an arrival in the same tick. This is a discrete pipeline, not a network latency or CPU benchmark.

## One link and a chain: an all-tick certificate

Measure the represented share in units of one. Let $X_t=\sum_{j=1}^t p_j$, with the same $0\le p_j\le1$ at both ends; $X_0=0$. The [credit invariant](../../proofs/credit/grant.md) makes the cumulative grant of a clock with arbitrary initial phase $0\le a<1$ exactly $G_a(t)=\lfloor X_t+a\rfloor$. The phase here is the stored unsigned accumulator divided by $2^{64}$, not a fresh randomized rounding on each tick.

Let $D_t=G_a(t)-G_b(t)$. With initially empty storage, after-service queue length is

$$Q_t=D_t-\min_{0\le s\le t}D_s.$$

Indeed $Q_0=0$ and $Q_t=\max(0,Q_{t-1}+D_t-D_{t-1})$; substitution proves the formula by induction. If $a\ge b$, every $D_t$ is 0 or 1. If $a<b$, every $D_t$ is −1 or 0. Either way its range has width at most one. Thus **post-service stock is at most one; pre-service stock is at most two**. A physical one-slot FIFO needs a simultaneous read/write or a bypass to implement the latter tick ordering. We are not claiming one storage cell suffices if writes must finish before reads can start.

In a chain with empty queues, what stage $i$ actually releases in a tick is at most its scheduled grant. Replacing it by a permanently supplied stage can only increase the next queue, by monotonicity of the one-tick recursion. Apply the single-link bound to that comparison at each edge. An $h$-link empty chain retains at most $h$ items in total, so deliveries lag cumulative input by at most $h$, not by a fraction of elapsed time. This bound does not require that intermediate stages have work on every service tick.

If **every** grant must be served from the first tick, preload each edge with $\mathbf1[a<b]$ real items. Then its stock is exactly $\mathbf1[a<b]+G_a(t)-G_b(t)\in\{0,1\}$. At every tick there is enough stock including new arrivals for the downstream grant; induction along the chain supplies every stage. Preloads are inventory, not extra throughput. The [replay](../../../examples/flow/topology.rs) checks each edge every tick against the preload identity or the running-minimum oracle. Preloading changes the number delivered, not the peak:

```text run=1 from="four links, initial stock [0, 0, 0, 0]"
four links, initial stock [0, 0, 0, 0]: post-service peaks [1, 1, 1, 1]; completed 24574
four links, initial stock [0, 1, 0, 1]: post-service peaks [1, 1, 1, 1]; completed 24576
```

## Which channel actually fired?

Two dividers can both meet their local targets and still leave a channel
dark. Run this eight-tick example with an observation window `[1,5)`:

```sh
cargo run --locked --offline --example flow -- --pulses 1 5 1:2:0 1:2:4 1:2:0 1:2:4 1:2:0 1:2:4 1:2:0 1:2:4
```

Each `ticks:outer:inner` run sets two shares in quarters (0 through 4).
Use positive runs totaling at most 256 ticks. The outer divider chooses
the pair A+B or C. Only on a pair tick does the inner divider choose A
or B. The [receiver](../../../examples/flow/pulses.rs) gets one mask
per tick: A is 1, B is 2, C is 4. It counts on-ticks and the longest
uninterrupted dark stretches, including either end, not a cyclic gap.

```text
carry: [2, 4, 2, 4, 2, 4, 2, 4] on=[0, 4, 4] dark=[8, 1, 1] 1..5=[0, 2, 2]
  A local=0/4 root=-32/16 retune=-32/16
```

A requests every tick the pair **misses**. Against actual pair arrivals
A is exactly on target; against the product of the settings it is two
pulses short. The [retuning term](../handbook/grants.md#when-does-changing-a-child-share-cost-the-leaf)
accounts for the entire difference. Restarting both dividers at each
run gives the pair every tick instead. To resume between ticks, keep both
credit words and the run and offset in the same schedule.

The flat control applies `serve` to product shares on sixteenths, keeping
all three channels eligible. It hits `(2,2,4)` here, but may pay earlier
debt on a zero-share tick. Neither totals nor debt specify the waveform:
`1212` and `1122` have the same totals, but A stays dark for one tick
versus two. This measures pulses, not light output.

Run `cargo test --locked --offline --example flow pulse` for the integer
entitlement and restart comparisons.

## What can one aggregate pulse meter learn?

Run `cargo run --locked --offline --example flow -- --pulse-meter`.
An optional file supplies one scene per line:
`AMBIENT GAIN_A GAIN_B GAIN_C QUANTUM ERROR STATUS RIGHT`. The ambient
range is 0–3 and each gain range is 0–6, in ADC counts per tick.
`QUANTUM` is 1–32 counts; `ERROR` is a signed offset in −1…1 before
floor quantization. `STATUS` (`ready`, `late`, `clip`) controls the last
lit probe, and `RIGHT` (`dark` or `lit`) permits or forbids the independent
all-off observation. Up to 24 stationary scenes; no device qualification.

Measure a 16-tick pulse window by integrating the received one-hot masks.
The controller gets achieved counts, a quantized count interval, sample
and arrival ticks, not the plant parameters. With one lit channel every
tick, replacing ambient with ambient minus one and every gain with gain
plus one changes neither the waveform counts nor any window integral.
The fixtures include a channel with zero gain in one world and nonzero
gain in the other. An authorized all-off window separates them. Predicting
the lit sum does not diagnose that channel.

Three independent achieved rows can identify the effective lit rates in
the exact model. At finite precision the replay instead keeps all feasible
integer gains and ambient values. It issues a new duty only when one
allowed setting maximizes next-window counts in **every** feasible world.
On a tie keep the current duty if eligible. Repeating a row supplies no
new direction. Alternating the child command only when the pair misses
produces `[0,4,4]`, not the commanded product's `[2,2,4]`. Adding pure B
and pure C windows still leaves A unobserved, even though the nominal
three-row determinant is nonzero.

Every policy has the same decision tick and acquisition rights.
The first scene trains the fixed duty; the causal rule measures again and
the dark variant uses the separate all-off slot only when authorized.
Late and clipped probes still cost their fee, but cannot change the
decision. Then the same divider emits the chosen service window and the
meter reads it. Prices are 2 per lit probe, 5 per dark probe, and 3 per
duty change, in count-equivalent units. The output separates ADC readings
from scorer-only service totals. Hidden gain changes, delayed or clipped
windows and a return use the same three duty settings. The host still
supplies the model range, permissions and within-scene stationarity; old
scenes are never fused as if they measured one plant. Replay the controls
with `cargo test --locked --offline --example flow pulse_meter`.

## A fork needs a bound on what reaches each leaf

Route every source grant to exactly one receiver. A fixed-share binary split sends a fraction $r$ of admitted items down a given branch (use $1-r$ for the other child). Over **any interval** its actual grant differs from $r$ times its parent's actual count by strictly less than one: subtract the two prefix floors. This holds for either child and every starting phase. A source clock has interval error $<e_0=1$ relative to its entitlement. If its parent has error $<e$, the child's error is $<1+re$ by the triangle inequality. Iterate down the route.

Let the leaf receiver be a separate credit clock whose entitlement is exactly the source entitlement times the product of the fixed branch shares. Its interval error is also strictly less than one. The excess of arrivals over service on any interval is then $<e_{\rm leaf}+1$, hence the reflected **integer** queue is at most $\lceil e_{\rm leaf}\rceil$. In the run the first fork routes 3/4 left; its right child splits the other 1/4 in half. The left error bound is $1+3/4$ and both other bounds are $1+(1+1/4)/2$. Each receiver therefore needs at most **two** items after service, three before.

```text run=1 from="fan-out shares"
fan-out shares 3/4, 1/8, 1/8: sent [18432, 3072, 3072], post-service peaks [1, 0, 1] (bound 2 each)
```

The code checks floor counts through both forks and the receiver difference at every tick. This is a sufficient bound, not a claim that it is attained. The dyadic product rates are exact; rounding a product to a different mean rate or changing branch shares midstream is not this theorem.

## Same rate is not the same service

“Coin” thresholds a seeded SplitMix64 high byte. Sender and receiver have distinct streams and the same *nominal* rates, not forced equal realized counts. Compare post-service peaks (after `/`), not just how many items were sent.

```text run=1 from="65536 ticks;"
65536 ticks; receiver 96/256. Queue peaks before/after same-tick service.
carry/carry           sent 24576 completed 24576 remaining    0 peak 2/1 mean after 0.750
coin/carry            sent 24534 completed 24377 remaining  157 peak 190/190 mean after 43.906
carry/coin            sent 24576 completed 24269 remaining  307 peak 361/361 mean after 191.071
coin/coin             sent 24534 completed 24240 remaining  294 peak 341/341 mean after 142.318
wait 4 ticks for ACK  sent  8192 completed  8192 remaining    0 peak 1/1 mean after 0.250
sender +1/256         sent 24832 completed 24576 remaining  256 peak 257/257 mean after 128.691
```

Stop-and-wait allows one outstanding item. After completion on tick $t$, the next send cannot happen before $t+4$; both clocks keep ticking. A faster sender accumulates a backlog that no phase adjustment can remove.

**Headroom.** On this finite horizon, increasing the threshold on the same draws can only add arrivals, so binary search finds the largest passing rate:

```text run=1 from="seed 42:"
seed 42: highest coin rate with post-service peak <=1: 1/256 (263 sent; give up 95/256); next 2/256 peaks at 2
```

This is not a recommended rate. With independent positive-probability arrivals an arbitrarily long all-arrival run is possible.

**Throttling.** Lower the common rate at zero-based tick 16,384 and restore it at 32,768 without resetting credit. Compare synchronous changes with an eight-tick delay. Only the synchronous bound follows from the common entitlement proof.

```text run=1 from="rate 192 -> 32 -> 192 over 256, sender delay 0"
rate 192 -> 32 -> 192 over 256, sender delay 0: post-service peaks [1, 1, 1], ending 0
rate 192 -> 32 -> 192 over 256, sender delay 8: post-service peaks [1, 6, 5], ending 0
```

**Predictability.** Fix the unavailability mask at the carried sender’s known slots before either run. Fair smooth grants are not hidden grants:

```text run=1 from="same 24576 predicted slots"
same 24576 predicted slots unavailable: carry loses 24576/24576 offers, coin loses 9220/24534
```

## Real records: count the bottleneck's units

The [byte replay](../../../examples/flow/bytes.rs) sends whole lines, terminators included, in original order. The receiver drains at most $B$ **bytes**, not one line, and may partially read a line. It verifies each delivered chunk against the original file. The input stays resident; the reported buffer is outstanding payload bytes, not RSS, producer-side waiting, or the memory footprint of Rust slice descriptors.

For a nonempty file with $N$ lines and $M$ bytes choose $B=\max(1,\lfloor M/(2N)\rfloor)$. Both arms see exactly the same bytes and capacity. Line pacing meters at represented share $BN/M$ lines per tick, calibrated using the whole file, so even an accurate mean is not enough. Byte pacing releases a whole line only once its cumulative ending offset fits within $Bt$; it never reorders or splits at admission. While input remains, the unused cumulative budget is between zero and $L-1$, where $L$ is the longest line. Over every interval until the last release, arrivals thus exceed service by at most $L-1$ (at that release the cumulative arrival is still $\le Bt$). Reflection bounds after-service bytes by $L-1$; with no further arrivals the queue only drains. Before service it can reach $L-1+B$. If records are unbounded in size this is not a fixed byte guarantee.

The default input is the generated [`field-records.txt`](../../../examples/support/snapshot/field-records.txt). The mean line length sets the byte rate; the longest line sets the packet-size bound. Compare the two admission rules at that same rate:

```text run=1 from="file:"
file: 846 lines, 143780 bytes, longest 905; receiver 84 bytes/tick
line-paced: peak bytes before/after 5431/5347, all 143780 bytes verified in order by tick 1746
byte-paced: peak bytes before/after 969/885, all 143780 bytes verified in order by tick 1723
```

Byte pacing cut the receiver's post-service peak from 5,347 to 885 bytes and finished 23 ticks earlier on this input. For equal-length lines the mismatch between units disappears. Use carried credit where grants, service and the bottleneck agree on the unit; use actual costs or backpressure where they do not. All bounds here concern queueing and packetization around the existing `Credit::grant`, not a new kernel primitive.

## Resume a byte range across files

`flow --range` builds cumulative byte ends from a caller-ordered file
list, reads only the touched fragments, and writes raw payload to stdout.
Its checkpoint on stderr names the caller's snapshot, unit, next byte
and original exclusive end. Resume with the same files, order and
snapshot. Short writes advance only by the bytes accepted by the sink;
the CLI prints a checkpoint only after successful output and flush.

```sh
dir=$(mktemp -d)
printf 'A\342' > "$dir/a"
: > "$dir/empty"
printf '\202\254B\000C' > "$dir/b"
flow() { cargo run --quiet --locked --offline --example flow -- "$@"; }
flow --range s1 4 5 8 "$dir/a" "$dir/empty" "$dir/b" > "$dir/inside" # B
flow --range s1 7 7 8 "$dir/a" "$dir/empty" "$dir/b" > "$dir/eof"    # empty
flow --range s1 1 6 2 "$dir/a" "$dir/empty" "$dir/b" > "$dir/reply"  # s1:byte:3:6
flow --resume-range s1 s1:byte:3:6 8 "$dir/a" "$dir/empty" "$dir/b" >> "$dir/reply"
printf '\342\202\254B\000' > "$dir/expected"
cmp "$dir/reply" "$dir/expected"
```

The first two output bytes of the resumed example split a UTF-8 code
point; neither the sender nor the checkpoint needs to know that. The
empty file keeps its index but has no payload. The snapshot name is a
host promise, not a digest: replacing a file with different contents
of the same length under the old name can change the answer. Use a
fresh name for a new snapshot. The example does not detect out-of-band
replacements, authorize files, or provide an exactly-once network protocol.

The bill separates payload read and written, API request counts, the
in-memory index's end words and the checkpoint text. It makes one
metadata request per file, even for an empty range, and counts actual
seek/read calls, not device I/O. The metadata calls are not a claim
about their OS byte cost. For one known file, an ordinary seek and read
avoids building the index. In the eight-one-byte-file test, a range
over the last two files still builds all eight ends but opens only two
payload sources; the one-file direct control needs one seek and one
read. The [range replay](../../../examples/flow/range_tests.rs)
compares complete bytes and the next address against a concatenated
slice: `cargo test --locked --offline --example flow file_range`.

## Resume the same bytes after repacking

`flow --repack [CUT [FILE]]` writes two actual layouts of a short binary
log in a scratch directory. It consumes the old prefix through `CUT`,
retires the old chunks but keeps their manifest, then emits only the
verified suffix on stdout. With no arguments it cuts inside a four-byte
UTF-8 sequence in a ten-byte fixture that also contains NUL and `ff`.
`FILE` supplies any binary payload up to one MiB, including an empty
file. Both layouts keep empty chunks and use different boundaries.

A chunk-local cursor pins the stream's SHA-256 and the source layout
revision. It uses `Partition::rank` on that manifest, then
`Partition::locate` on the new manifest. EOF is a separate cursor case,
not an offset inside the final chunk. A stale revision or a lost source
manifest cannot recover a local byte address. The manifest must be the
trusted record for that revision; the fixture does not authenticate
the publisher or pin concurrent writers. A same-length rewrite with
the old digest is refused by checking the ordered chunk contents.

The absolute cursor pins the same stream digest and just the next
logical offset. It avoids both address mappings and the old manifest
read. At the default cut the local cursor reads 53 cursor bytes and two
manifests (152 bytes), the absolute cursor 40 cursor bytes and one
manifest (80 bytes). Both verify all ten bytes of the target, open
five chunks, seek zero times and return seven payload bytes from the
validated buffer. Neither scheme makes the full identity check free.
Prefer an absolute cursor when nobody needs the local address; keep
the source manifest when that is the address the producer publishes.
These are format bytes and file operations, not device timings.

`cargo test --locked --offline --example flow repack` compares every
prefix-plus-suffix with the independent literal byte slice, including
empty input, EOF, chunk boundaries and an equal-length rewrite.

## Fetch overlapping byte ranges once

`flow --batch-range FIXED PER_BYTE LIMIT REQUESTS PERMITTED OUT_DIR FILE...`
reads a frozen, caller-ordered file list. The request manifest has one
`ID START LENGTH` per line; IDs are unique letters, digits, underscores or
hyphens. The read permission manifest has one `START END` per line, with
exclusive ends. Empty lines are ignored. Set `LIMIT` to `-` for no length
limit. Fees are unsigned 32-bit integers in the same unit. Reply files are
created in an existing output directory named by ID, and the reply bill is
printed in input order. A zero-length request gets an empty file, even at EOF.

Fetching an authorized gap does not authorize sending its contents. The
reader rejects any request that spans a forbidden byte before opening a
payload source; it never combines reads across a file boundary. For one
legal span, merge a gap of length \(g\) exactly when
\(g\,\mathrm{PER\_BYTE}\le\mathrm{FIXED}\), taking fewer reads at a tie.
Every merged gap adds its own byte fee and saves exactly one fixed fee.
With a maximum length, those choices are coupled. With requests for
bytes 0, 3 and 5, length limit 4 and fees 3+1 per byte, merging the first
eligible gap costs 11; reading byte 0 alone and grouping 3 with 5 costs 10.
The bounded planner chooses the cheapest segmentation of the requested union.
For a read starting at the first uncovered byte, candidates end at each
reachable run end or the length limit within a run: pulling an earlier
end right within that same run removes only a prefix of subsequent reads.

```sh
dir=$(mktemp -d)
mkdir "$dir/replies"
printf 'A\000B\377CdeFGH' > "$dir/log"
printf 'tail 6 3\nfirst 0 3\nsame 6 3\noverlap 2 2\nempty 10 0\n' > "$dir/requests"
printf '0 4\n6 10\n' > "$dir/allowed"
cargo run --quiet --locked --offline --example flow -- --batch-range \
  3 1 - "$dir/requests" "$dir/allowed" "$dir/replies" "$dir/log"
dd if="$dir/log" bs=1 skip=6 count=3 2>/dev/null | cmp - "$dir/replies/tail"
```

The bill compares logical read spans and bytes with direct per-request
reads (one request has no batching gain) and a single bounding read, only
when legal. It also reports seeks, actual bytes read and emitted, peak
payload in the single streaming chunk and index sizes. These tariffs are
not filesystem timing, I/O amplification, or memory footprint. The host
still owns the frozen-file and authorization promises; the example does
not authenticate manifests or resume a partially delivered batch.
`cargo test --locked --offline --example flow batch` checks the segmentation
against literal byte partitions and the separate sinks against direct slices.

## Wait for another byte request, or flush now?

Run `cargo run --locked --offline --example flow -- --flush-range` for a
generated clustered → scattered → clustered stream, followed by sparse
requests and a source switch. Append `REQUESTS SOURCES OUT_DIR` to run on
your own files. Request rows are `ARRIVAL ID VERSION OFFSET LENGTH DUE`,
in nondecreasing arrival order. Each source row is `VERSION FILE PERMITTED`;
paths are relative to the source manifest, and permission rows are the
same half-open `START END` pairs as for `--batch-range`. Each policy writes
binary replies by request ID in its own output directory. Use fresh reply
paths. The host guarantees frozen versions; a version number does not
authenticate a file. The replay bounds arrival ticks and request count
to 4096 and total reply payload to 1 MiB per policy.

Settle replies, admit the current tick's arrivals, then decide. A source
change flushes the preceding pending batch, and a deadline requiring
issue now overrides every waiting rule. Issue captures the bytes; receipt
comes two logical ticks later, including for an empty reply. Later
arrivals cannot join issued batches. Timers keep running in silence.
The checkpoint is the logical tick, pending requests, in-flight replies
and their due dates, and the policy and its settled evidence, with the
same host-owned version and permission table on resumption.

The replay uses one fee per requested operation of 4, plus 1 per byte, an
eight-byte read cap, 1 per request per tick from arrival through receipt,
and 8 per miss. A policy comparison costs 1 and a change of wait setting
costs 2; common validation and planner work are not priced as comparisons.
All live rules issue promptly through the first five ticks. The fixed
rule scores candidate waits 0–3 on those prefix rows only; the break-even
rule compares accrued pre-issue wait with the setup fee. The learned
rule adjusts its timer within 1–3 using the sum of the last three settled
direct-read savings less pre-issue wait fees. These are not estimates
of an unbought future request. Bills are booked at issue or settlement,
including drain costs after the last arrival.

For identical single-byte requests without deadlines, an offline batch
never needs to issue after its last arrival: that only adds wait. The
exact scorer tries all contiguous arrival groups. Counting only reads and
pre-issue wait, one request costs 5 issued at arrival versus 9 at the
break-even timer. The timer also pays for five comparisons, including
the one at arrival. With a second request one tick later, waiting for it
costs 6 versus 10 for immediate separate issues. The first observed
prefix is identical. For two overlapping reads with no excess bytes,
waiting is worthwhile only if the savings on operations and bytes exceed the added
waiting, comparison and switch charges. For scattered or isolated work
with no source savings, positive delay or tuning cost cannot beat
immediate issue. This is a logical cost model, not an OS latency claim.
`cargo test --locked --offline --example flow flush` checks literal schedules,
binary payloads, permission boundaries and a restart with two pending effects.
