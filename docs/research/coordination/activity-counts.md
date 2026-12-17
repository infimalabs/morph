# Forecasting counts

Rebinning can change which forecast wins without changing a single observation. Shuffling can introduce a useful delay that the original series did not have.

## The replay

`morph::experimental::stream::Adaptive` receives a count of actions per equal clock bin, one bin at a time, and nothing else: no labels, task outcomes, configuration changes or period. Each forecast is issued before its bin is read. Its limits are those of Stream's online port replay: exact order and copy and line delays up to eight, scored over the last 60 bins. Compare the rounded mean and lower median of up to 60 preceding counts. The median minimises the sum of absolute errors on those past counts; it need not win on the next one.

For each delay $k=1,\ldots,8$, the reader offers both $x_{t-k}$ and $2x_{t-k}-x_{t-2k}$. Score every such offer, chosen or not, using persistence (the one-bin copy) when history is too short or a line exceeds signed 64-bit range. Losses are whole-number sums of absolute errors. "At changes" counts only bins that differ from the bin before; all of persistence's error falls there.

The replay reads counts on stdin, one bin per line, and `-` for a bin nobody observed. A gap starts a fresh reader, and the bin after it is not scored. The replay prints three runs: the counts as received; the same counts shuffled by the golden position of their index, gaps kept in place; and adjacent pairs summed, a pair containing a gap left unobserved and an unpaired last bin dropped. If an observed sum falls outside signed 64-bit range, the replay stops and names the wide bin, counting from one. `cargo test --locked --offline --release -p morph-viz --lib counts_keep` checks these rules and a five-bin rhythm with one gap. There the reader learns the rhythm and beats both baselines, and shuffling raises its error.

### What did the shuffle put eight bins apart?

Run `cargo test --locked --offline --release -p morph-viz --lib counts_keep_the_shuffle`.
Permute 10,080 slots with count equal to slot number divided by 128,
rounded down. Skip 64 initial targets in every order to give all delays
10,016 pairs. At delay one the golden
order gives just three original distances: 2,584, 4,181 and 6,765.
At eight, 3,376 pairs are only 610 apart but none fit in one staircase
run. This is a deterministic rearrangement, not independent noise.

The golden staircase has a useful delay of twelve **in the reordered sequence**. The original staircase has no such rhythm.

To try your own counts, supply a file of whole counts or gaps, one per line:

```sh
cargo test --release --locked --offline -p morph-viz --lib count_replay -- --ignored --nocapture < "$counts"
```

## Does the bin origin decide which forecast wins?

```sh
cargo test --release --locked --offline -p morph-viz --lib counts::origins -- --nocapture
```

At width $W$, try offsets 0 through $W-1$ minutes. Keep the same
$\lfloor(N-W+1)/W\rfloor$ whole bins at each offset, restarting after
any bin with missing minutes. Overlapping grids are not independent trials.

**Control.** Against a level of 5, a burst of 9 and a lull of 1 fall on adjacent minutes every four minutes, and one minute is missing. Two-minute bins from minute one pair each burst with its lull: every bin is 10, and all four forecasts are exact. Bins from minute zero alternate 14 and 6. On the 116 scored bins persistence pays 928, the median 664, the mean 478 and the reader, which learns the alternation, 32. In both grids the missing minute leaves one gap bin. It teaches no zero, and the reader restarts after it.

## Should the moving delay choice have to earn its place?

Run the stdin replay above, or `cargo test --locked --offline --release -p morph-viz --lib counts_keep_family -- --nocapture` for a five-bin rhythm, a switch to three after 180 bins, and irregular bursts. Each feed also runs shuffled. The same reader, median and scored bins supply both contests.

**Flat** compares persistence, median and each copy from two through the limit. **Outer** compares persistence, median and one forecast from that family of longer copies. The family issues its cheapest available member. All three contests use the previous 60 settled absolute errors, then fewer silences, then the order listed (shorter delay first). A silent candidate pays persistence and cannot win that tick. A gap clears every race. No line or recurrence competes here.

The family pays for the choices it actually made. On `0 4 4 0` it paid 4 for silence, 4 for delay two, then 0 for delay three. Delay three alone cost 4. Flat therefore takes its next offer of 4. Outer sees a family bill of 8, tied with persistence, and predicts 0.

A winning delay need not be a period.

## Does forecasting the reader's own mistakes help?

**No.** On all three Rennes voltages the first reader beat even a
hindsight choice allowed one switch. Correcting its errors lost that
advantage.

**One delay needs no second reader.** If both stages copy at lag $k$,
the old miss is $x_{t-k}-x_{t-2k}$. Adding it to the copy gives
$2x_{t-k}-x_{t-2k}$, exactly the [line forecast](../../../src/experimental/stream/adaptive.rs)
when both readings exist and the result fits `i64`. Otherwise the
line is silent and pays persistence. A gain over copying need not
mean a second rhythm.

**Switching is a different experiment.** Give a second `Adaptive` the
signed misses of the first. Each chooses separately from eight copies,
eight lines and the recurrence using 60 past losses. Score from tick 1
(zero-based), before either reader learns the receipt. There's no
earlier miss at tick 1, so use zero correction and charge the full miss.
Prices below include absolute error and one count per method or delay
change: first-layer changes alone for **First**, both layers for
**Corrected**. **Once** picks among the same 17 first-layer offers in
hindsight, paying persistence for silence and one count if it changes.

| Input | Changes, first / second | First | Corrected | Once |
|---|---:|---:|---:|---:|
| Changing wave | 69 / 39 | 3,550 | 4,923 | 2,551 |
| Rennes V1 | 78 / 722 | 3,035,747 | 4,181,772 | 3,127,117 |
| Rennes V2 | 55 / 660 | 3,062,972 | 4,324,084 | 3,169,971 |
| Rennes V3 | 48 / 686 | 3,536,196 | 4,947,821 | 3,640,177 |

The recurrence was silent on every scored Rennes tick. On the constructed wave, its 210 silences cost 2,517 of its 2,626. Two waves of periods five and eight give way to a noisy ramp at tick 180 and return at 360 (counting from zero). The split passes at 16. The reader chooses it from 23 through the first surprise, switches out at 181, drops the split at 184, admits it again at 376 and chooses it at 378. With periods three and four instead, exact forecasts return under a joint law, not an admitted split. Forecast accuracy alone does not say which parts survived.

Read the [verified Rennes recording](../../../README.md#recorded-inputs) one column at a time, in hundred-thousandths of a volt. Set `dir` as there. The first command runs the constructed controls.

```sh
cargo test --release --locked --offline -p morph-viz --lib counts::feedback -- --nocapture
cargo test --release --locked --offline -p morph-viz --lib feedback_rennes -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

## Which queue should get the next slot?

Use the [same allocation replay](../recursive/demand/split.md), eight slots per window and 16 past receipts for method choice. Each column gets one scalar reader. Equal, Last and Forecast split before the receipt. Each slot covers one operation in its own queue and window. The oracle can see the row and covers the smaller of eight and the row total.

```sh
printf '0 9 0 0\n1 9 0 0\n2 -\n3 9 0 0\n4 0 0 0\n' |
  cargo run --locked --offline --release --features experimental --example demand_split -- --activity
```

Supply consecutive window numbers from zero and three nonnegative counts per line, each fitting signed 64 bits. Keep the width and column order fixed. Write `-` instead of the three counts for a missing window. It neither consumes slots nor teaches a zero: the next allocation starts equally. An all-zero row spends eight slots and teaches silence. In the example four windows are observed, one quiet. Useful slots in order Equal, Last, Forecast, oracle: **9, 14, 14, 24**.

**Control.** Send ten operations to one queue at a time. On A, B, A, B the learned copy serves 11 and Last serves 3. Change only the last B to A: Last serves 11 and the copy serves 3. The last allocation cannot anticipate the change. Run `cargo test --locked --offline --features experimental --example demand_split activity` for this pair, clock refusals and the gap example.
