# Does the plastic pair find dark cells first?

`turn::plastic` supplies two coordinates from one counter. Does using them as a channel/lag address find a new or missing pulse before conventional two-dimensional schedules? **Not in this held-out trial. Halton found 160 of 1,308 planted episodes; plastic found 141 and lost on three fixture families.**

This is an observation schedule, not the complex squared-norm identity. One coordinate pair names one cell and buys one scalar read. It never manufactures two observations and never predicts an unread value.

## Run it

```sh
cargo run --offline --locked --release --example plastic_selector
```

The command fixes seed `0x5eed2d63656c6c73`, 128 reads per episode, every mapping and the keep test before printing results. Every selector returns two `u64` positions. The shared mapper applies `turn::rank` to the channel and lag counts. Held-out transformations reverse both ranks, permute labels, or move the cuts by `floor(t/4)` and `floor(t/7)`.

The arms are the existing plastic pair; one golden position used in both coordinates; golden plus a separately rounded $1/\sqrt2$ rotation; Halton bases 2 and 3; a two-dimensional Sobol sequence; a rank-one lattice; fixed nested round-robin; seeded random positions; and a scorer-only oracle. The lattice generator 17 was selected only by coverage on 4×4, 5×3 and 8×8 training grids. All other parameters are frozen.

The held-out grids are prime 7×5, power-of-two 8×4, skinny 3×17, reversed 5×7, scrambled 7×5 and moving-cut 6×5. Every arm gets the same read count and grid mapper. The oracle knows the active planted cell but still buys one scalar read.

## Coverage

Plastic covered every cell by read 46 on the prime grid, 48 on the power-of-two grid, 82 on the skinny grid and 47 on the reversed grid. It left two of 30 moving-cut cells unread. Halton covered all six grids but needed read 127 on the moving cuts. Fixed nested round-robin covered a static grid in one cell count—35 reads on 7×5 and 32 on 8×4—but needed 95 reads after the cuts moved.

The command prints, for every grid and selector, cells still uncovered after 128 reads, the first full-cover read, and the exact scaled discrepancy

$$\max_j |n_j\,C-128|,$$

where $C$ is the number of cells and $n_j$ the observed count. Duplicate golden left 24 of 35 cells dark on 7×5, demonstrating why one scalar position read twice is not a two-dimensional control.

## Detection

Each cell is tested once with each of six frozen fixtures: a one-read new pulse, a one-read missing pulse, an eight-read burst, an eight-read lull, an eight-read pulse that changes cell halfway through, and a two-read censored tail whose matching delivery is unavailable. Onsets vary by grid, cell and fixture. The detector is fixed: the first delivered nonzero signed residual at its labelled cell. Silence and missing delivery abstain. Identical delivered transcripts are asserted to decode identically.

| Selector | Correct / 1,308 | Misses / abstentions | False alarms | Worst delay | Reads |
| --- | ---: | ---: | ---: | ---: | ---: |
| Plastic pair | 141 | 1,167 | 0 | 7 | 167,424 |
| Duplicate golden | 152 | 1,156 | 0 | 7 | 167,424 |
| Golden + $1/\sqrt2$ | 152 | 1,156 | 0 | 7 | 167,424 |
| Halton 2/3 | **160** | 1,148 | 0 | 7 | 167,424 |
| Sobol | 154 | 1,154 | 0 | 7 | 167,424 |
| Trained lattice | 93 | 1,215 | 0 | 7 | 167,424 |
| Nested round-robin | 138 | 1,170 | 0 | 7 | 167,424 |
| Seeded random | 154 | 1,154 | 0 | 7 | 167,424 |
| Scorer oracle | 1,090 | 218 | 0 | 0 | 167,424 |

All 218 censored episodes abstain even for the oracle. Plastic versus Halton by family is new 7/9, missing 7/7, burst 41/50, lull 49/48, shifted 37/46 and censored 0/0.

## Decision and limits

The predeclared rule required plastic to beat the best usable conventional selector overall and lose on no family at equal reads and false alarms. **Plastic fails both clauses. Keep the existing library behavior unchanged.** The result records the shipped two-coordinate turn as tried; it does not remove it from callers that value its stateless cubic-field construction.

These are exact synthetic signed residuals, so the zero false-alarm count is a wiring control, not a noise calibration. Coverage does not imply detection when the target is brief and the schedule arrives at the wrong time. Round-robin knows the declared dimensions; the oracle additionally knows the planted cell. The moving-cut transform is one adversarial motion, not every changing partition. No quadratic conservation, API or default change follows.

Episodes from one seeded generator are **not convincing** as [detection](#detection) rates. A tie in unread cells is a different outcome: it is not a measured bill or evidence that an additional coordinate helps.

## Which targets have no chance?

**Two schedules reach the maximum expected 156 detections, but one can never see an odd static target on either even grid.** If each cell must have a chance to report a one-read pulse, reject that schedule even though the totals tie.

```sh
cargo run --locked --offline --example plastic_selector -- --onsets
cargo test --locked --offline --example plastic_selector onsets
```

The [replay](../../../examples/plastic_selector/onsets.rs) holds each sequence of 128 reads fixed, including the random sequence and trained lattice. For each grid and event it prints hits at the original onset seed, hits after adding one **only** to that seed, and the exact expected hit count for uniform starts. Targets are numbered from zero in channel-major order. The blind list names original targets missed at **every** legal start. The 218 unavailable tails stay at the end and contribute zero; the informed oracle is outside this comparison.

Halton drops from 160 to 134 on the second seed, while the plastic pair moves from 141 to 145. Under uniform starts Halton averages 151 hits and the plastic pair about 148.65. The reversal on a second seed is not a new keep test.

For duration $d$ the possible starts run from 4 through $128-d-5$, inclusive. Each read in a window can catch just one original target: the mapped cell, minus one modulo the cell count after the shift halfway through a moving pulse. Count distinct targets, not visits. Sum across starts and divide by the number of starts. This works because each target has the same start distribution; they need not start together. Each window contributes at most $d$, hence at most $6(1+1+8+8+8)=156$ expected hits across grids. The seeded 160 uses **one particular start per target**, not an average over those windows.

To attain the bound, request mapped cell $-kt$ modulo the cell count at read $t$, for step $k=1$ or $2$. Both controls know the inverse map at each read, including moving cuts, but not the target or its timing. They are not additional competitors. Before reduction the original targets decrease strictly and span at most $2(8-1)+1=15$, less than every held-out cell count. At 15 cells the first and last targets of the shifted step-two window already coincide.

Try step two first, then one, requiring nonzero reach for each static one-read target. Step two visits only even cells on the 32- and 30-cell grids; step one visits all cells even within the legal start range. This screen checks possibility, not a guaranteed hit, a field rate or a change to the original keep test.

## Can an interrupted scan miss a field tailored to its mounts?

Place the same 64 mounts at the centers of an \(8\times8\) grid on a periodic square of side 64. Change only the order: golden with an independent second angle, six-bit reversal of the dense index, the rank-one passes \(y=3x+r\bmod8\) for successive \(r\), and Halton bases 2 and 3. Quantize angular proposals to mounts and skip duplicate proposals **before** buying a read. The experiment charges captures, not proposal evaluations or travel. Every layout buys exactly 8, 16 or 32 captures at the three predetermined stops. Full sweeps visit the same mounts and tie.

For each stop, the worst hole is the maximum squared torus distance to the nearest bought mount over all \(64^2\) integer centers. Separately, score two frozen blocks of 64 planted disks of integer radius 3–11; mark a hit iff at least one bought mount lies in the disk. A smaller worst hole need not improve both holdout counts, and an early miss does not establish an empty scene.

For a distinct stress field per layout, fix its integer normal \(n\) and take the gcd \(g\) of 64 and the projected differences \(n\cdot(s_i-s_0)\) of its first eight mounts. The field \(\sin(2\pi m\,n\cdot(s-s_0)/g)\) has mean square \(1/2\) on the continuous torus but is exactly zero at every one of those mounts. Use an odd harmonic \(m>g/4\), at least three, giving wavelength \(g/(m\lVert n\rVert)<4\) against the 8-unit mount pitch. These are engineered fields, not part of the disk scores. On the lattice's first pass the projected spacing is 64, and cross-layout reads and the second pass can detect its alias. Some of the other aliases can hide from more than one layout because the mounts are shared. Shifting the phase by a quarter cycle gives magnitude one at the previously dark sites without buying extra reads; an ordinary full-box wave is already visible on every first prefix. This is exact nodal visibility with no noise, not a recommendation to detect arbitrarily small readings.

Run `cargo test --locked --offline --example plastic_selector interrupted_scan -- --nocapture` for the worst holes, matched held-out detections, and engineered-wave cross-controls. There is no claim of universal layout dominance.

## When both cuts keep moving

The first trial varied where a short pulse landed. This one asks a different question: **which channel and lag labels never got a read at all?** One case is one grid, one hidden movement sequence and 256 scalar reads. Lower is better. A cell that was never read is unknown, not empty.

```sh
cargo run --offline --locked --release --example plastic_selector -- --drifting > moving-cuts.csv
```

The `case,` rows give the dimensions, motion, two rates where applicable, schedule, number of unread cells, first read to complete coverage (0 means never), and largest absolute cell-count error as an exact fraction. `summary,` rows give worst and summed darkness, completed cases, latest successful cover and largest error, by family and across movement. A worst-case witness names the grid and rates. The scorer knows the cut offsets; the schedules know only the current dimensions and their own counter. Nothing learns from a visit or sees the hidden movement.

**Ordinary Sobol is kept; no morphic schedule is.** The decision was fixed before scoring. A morphic arm must leave strictly fewer cells unread, in the worst case across all held-out movement, than both the best conventional arm and its neutral twin. Its worst and total static darkness must also be no worse than that conventional arm's. Conventional ties go to the smaller static worst, static total, moving total, then declaration order. Sobol won that comparison: at worst 62 moving cells unread, 6 static and 8 static in total. The shipped plastic pair covered every static cell but left 99 cells unread under integer drift, versus 33 for Sobol. No library or default change follows. This does not rule out other read budgets, phase origins, motion processes or properties of the sampled values.

Worst unread cells on the held-out grids:

| Hidden movement | Plastic pair | Sobol | Scrambled Sobol | Random | Golden ladder | Plastic ladder | Supergolden ladder | Doubling ladder | Informed oracle |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| None | 0 | 6 | 6 | 21 | 22 | 26 | 25 | 22 | 0 |
| Integer rates | 99 | 33 | 39 | 34 | 32 | 35 | 37 | 32 | 0 |
| Irrational rates | 76 | 27 | 33 | 22 | 26 | 20 | 28 | 30 | 0 |
| Two rates added | 72 | 20 | 27 | 25 | 25 | 20 | 24 | 24 | 0 |
| Reversing | 19 | 20 | 23 | 24 | 21 | 28 | 21 | 23 | 0 |
| Dimensions change | 71 | 62 | 62 | 63 | 64 | 59 | 64 | 59 | 16 |
| Rattling | 18 | 25 | 32 | 21 | 20 | 20 | 24 | 21 | 0 |
| Same joint steps, permuted | 21 | 22 | 18 | 26 | 24 | 16 | 30 | 24 | 0 |

**The static win does not survive every movement.** The shipped plastic pair covered every static cell, as did a nested scan. Translating the cuts of an 11×11 grid by one channel every two reads and one lag every three left 99 of 121 cells unvisited by plastic. Ordinary Sobol left at most 33 on all 7,744 integer-rate cases. Scrambling Sobol did not remove all blind spots. When the dimensions change, the first epoch closes after 128 reads. No schedule can cover 144 distinct old cells with those 128 reads, even if it knows the future; the oracle shows the unavoidable 16. Later visits to the new labels do not repair an old gap.

**Which part is morphic? Nothing the doubling ladder does not match.** Every ladder starts with the same Sobol points and adds a keyed translation to each coordinate at three block lengths; within a block the translation stays fixed. All four ladders share one first block length, so only the ratio between levels differs. Later levels are three steps of `s[j] = s[j−1] + s[j−m]`, read far enough from its all-ones start that the ratio is the limiting one. That ratio is golden for `m=2`, plastic for `m=5`, and supergolden for `m=3`, a non-morphic Pisot control. The integer control doubles at each level. The shared first span was chosen from 4 through 14 reads by the worst darkness over all four ladders, then their total, then the smaller span: it is 10. The spans in reads are golden 10/42/179, plastic 10/23/54, supergolden 10/31/99 and doubling 10/20/40, so every level re-keys within the 256 reads. Training used 13×4, 3×15 and 7×13 with rate pairs 11/13 and 13/17; the held-out grids and drifts chose nothing. The plastic ladder's worst moving darkness of 59 beat its supergolden twin's 64 and Sobol's 62, but the doubling ladder also reached 59. Every ladder left at least 22 static cells unread at worst. Golden tied its twin at 64. A ladder would earn ratio credit only if kept and strictly below the doubling ladder; none did. No turn is generated from the fractional part of an increasing Pisot power, which approaches an integer.

**Rattling, beside its permuted twin.** Channel velocity switches sign with probability three quarters; lag follows its opposite three ticks later. The seeded permutation moves the *joint* one-tick increments as units. It preserves their counts, step sizes and net displacement, but not their order. On the rattling path the plastic pair left at most 18 cells unread, versus 25 for Sobol and 21 for random sampling. On the permuted twin it left 21, while scrambled Sobol and the supergolden pair left 18 and the plastic ladder 16. This is one pair of synthetic paths across 121 grids, not 121 independent motion draws, so it supports no ranking. It measures coverage, not prediction or delivered service.

Other controls use the same scalar read: the original plastic pair and its plain supergolden reciprocal-pair twin, golden plus $1/\sqrt2$, standard Sobol, binary Owen-scrambled Sobol (a seeded digit flip per input prefix and dimension), Halton bases 2/3, seeded random, and a nested scan. Only the diagnostic oracle inverts the hidden translation. Integer drift spans all pairs of divisors 2 through 9. Irrational drift uses the integer parts of $t/\sqrt2$ and $t/\sqrt3$ at 64-bit turn precision. The superposed path mixes fast periods 2 and 3 with slow periods 13 and 19; the reversing path uses triangular offsets. The resized grid gets its own labels and uniform target. The cell-count error is the maximum of $|n_j-N/C|$ over cells in each epoch of $N$ reads and $C$ cells, not an unnormalized error favoring larger grids.

## Can a lag test distinguish rattling from its shuffled twin?

**On these tapes the lag test detected every ordered burst with no false alarms.** Unlike the coverage trial above, it buys both signed increments $(a_t,b_t)$ at each tick. The [generator](../../../examples/plastic_selector/motion.rs) sets $b_{t+3}=-a_t$ within a burst. In any window of $n\ge4$ pairs, count the $M$ matches to that rule. Each match contributes $+1$ and each mismatch $-1$, so

$$
-\sum_{t=1}^{n-3} a_t b_{t+3}=2M-(n-3),\qquad
\sum_{t=1}^n(a_t^2+b_t^2)=2n.
$$

Shuffling whole pairs can change the first sum but never the second. Each 256-tick tape has a 64-tick burst starting at a hidden offset from 48 through 143. Its twin shuffles just those 64 pairs, keeping their counts, the prefix and the suffix. Only the scorer knows the onset.

Every detector reads all 256 pairs, even after acting. It scores 59 trailing windows of 24 pairs at four-tick intervals. Act once, at the end of the first window scoring **strictly above** the maximum on 128 training twins. This gives zero training alarms by construction. For the lag sum, exceeding 15 requires at least 19 matches out of 21. The third rule adds the number of sign reversals in $a$ within the window.

| Score | Training maximum | Timely / 256 | Mean timely delay | Early / late / silent | False alarms / 256 shuffled twins | Loss per pair of tapes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Energy | 48 | 0 | — | 0 / 0 / 256 | 0 | 64.00 |
| Three-tick lag | 15 | 256 | 20.38 | 0 / 0 / 0 | 0 | 20.38 |
| Lag + reversals | 29 | 255 | 18.61 | 1 / 0 / 0 | 2 | 19.29 |

On these two held-out blocks of 128 pairs, an alarm strictly between onset and burst end costs its delay in ticks. Otherwise the ordered tape costs 64. A false alarm on its twin adds 64. Counting reversals lowered the mean bill at those prices but failed the zero-false-alarm target. The comparison does not show an advantage at equal false-alarm rates.

An alarm is not a change of sensor footprint. A cell averaging `(+1, −1)` reads the same as one averaging `(0, 0)`. A trigger can request a finer read; a later paid capture of the first half distinguishes them. This trial changes no footprint.

`cargo test --locked --offline --example plastic_selector blinded_rattle_twin -- --nocapture` prints the [block totals and read counts](../../../examples/plastic_selector/rattle_alarm.rs).

## Can a receiver score a window cut into packets?

**Yes, without the interior samples.** Send one window as consecutive
rows of `epoch tick a b`, with signed 16-bit counts and one tick per pair.
The [sender](../../../examples/plastic_selector/packets.rs) starts a fresh
summary every two pairs in this example. The receiver knows the requested
epoch, first tick and count independently. Its last argument is a strict
threshold on lag plus reversals. Count adjacent opposite nonzero signs
of $a$; a zero breaks adjacency. This agrees with the sign trial above.

```sh
cargo build --locked --offline --example plastic_selector
selector() { target/debug/examples/plastic_selector --packets "$@"; }
printf '7 40 2 0\n7 41 -1 0\n7 42 -2 0\n7 43 1 -3\n7 44 0 4\n' |
  selector send 2 | selector read 7 40 5 11
```

The lag is $-2(-3)-(-1)4=10$, both products across packets. Two
reversals give 12, so the alarm fires. Energy is 35. These are count
statistics with a host-chosen threshold, not a fault prediction.

For adjacent blocks, add lengths and local totals. Subtract the dot
product of the left's last three $a$ values and the right's first
three $b$ values from the lag. Align both in time order, padding the
left suffix on the left and the right prefix on the right. These zeros
only select existing pairs at distance three; they never fill a gap.
Compare the last and first $a$ signs once for reversals. Keep the first
sign, the first three $b$ and last three $a$ of the concatenation.
This accounts for every pair exactly once, so either parenthesization
summarizes the same concatenation. Empty blocks are identities. Swapping
the blocks can change the score.

For example, send $(1,0)$ or $(-1,0)$ followed by the same block
$(0,0),(0,0),(0,-1)$. Each packet has identical local totals across
the two streams, but the final scores are $1$ and $-1$. At threshold
zero one sign bit is necessary and sufficient for this pair. In
general three possible continuations with unit vectors for their first
three $b$ values read out each of the outgoing $a$ counts separately.

Each little-endian frame starts with epoch and serial (two `u32`),
first tick (`u64`) and count (`u32`). Serial starts at zero. Trust
the sender's measurements. Reject gaps, repeats, epoch switches,
truncation and overflow, including an unrepresentable exclusive end.
After restart replay the original frames; a suffix alone is unknown.

| Payload after the 20-byte header | Bytes per frame | Receiver work |
| --- | ---: | --- |
| Raw pairs | $20+4n$ | Update a three-count ring per pair |
| Energy `u64`, lag `i64`, reversals `u32` | 40 | Add totals; crossing terms unknown |
| Totals plus first sign `i8`, three leading $b$ and three trailing $a$ (`i16`) | 53 | Three products and one sign comparison per join |

With the same framing the example costs 159 bytes versus 80 raw
and 120 for insufficient totals. At nine or more pairs per full frame
the boundary packet saves bytes. The sender still scans every pair.
All three batched methods wait for packet close, up to $n-1$ ticks
for its first sample. This reader reports only at window end and EOF.
A local raw ring is simpler for short blocks and can score every prefix
without waiting. Summaries do not support arbitrary cuts inside a packet.
Replay the split and restart controls with
`cargo test --locked --offline --example plastic_selector packets`.
