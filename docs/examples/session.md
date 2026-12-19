# Read a sample session

Run from the [checkout root](../../README.md#full-source-checkout) with Rust and Cargo’s locked dependencies already cached. Each file contains one integer count per fixed interval: `?` is missing and `0` is measured. The example does not fetch readings.

## Read a stream

Generate 96 minute counts: alternating zero and five, a steady middle,
then a return to alternation interrupted by one missing slot. Keep zeros
and the missing mark in their original positions. The example tests a
fixed set of candidate recurrences; it does not fit new coefficients.

Both exercises print the numbered inputs, a trace and the scores. The
`target/` paths inside each private directory keep the original source
labels and their bit charges; neither exercise writes to checkout files.

```sh
(
  checkout=$PWD
  dir=$(mktemp -d) || exit
  trap 'rm -rf -- "$dir"' EXIT
  session() { cargo run --quiet --locked --offline --release --features experimental --manifest-path "$checkout/Cargo.toml" --example session -- "$@"; }
  cd "$dir" &&
    ln -s "$checkout/rust-toolchain.toml" . &&
    mkdir target &&
    awk 'BEGIN { for (i=0; i<96; i++) print (i==72 ? "?" : (i>=32 && i<64 ? 2 : 5*(i%2))) }' > target/arrivals.txt &&
    nl -ba target/arrivals.txt &&
    session jobs minute target/arrivals.txt &&
    session --score jobs minute target/arrivals.txt
)
```

- Pick a measured interval after the first 16 slots. Add its `residual=Some(r)` to the reconstruction base for the **same interval**: use `value` for `Forecast` or `StepDown`, and zero if there is no point forecast. `StepUp { at_least: ... }` gives a lower bound on state dimension under the [certificate's assumptions](../../src/experimental/rank/certificate.rs), not a predicted count. Check the sum against input line `tick + 1` (interval numbers start at zero). A measured zero has a numeric residual; a missing count has `residual=None`. The missing interval still advances time and clears the example's recurrence window. At end of file the outstanding forecast has no residual line.
- Report one observation the run supports and one it does not. `compared` counts the historical targets behind the ranking. The example scores the forecast issued **before** it adds the target to the recurrence window. `M`, `persist` and `adapt` mean the model bank, last count, and agreement-of-last-two-increments trend (otherwise last count). Lower loss is better. After the first 16 slots, a point forecast costs its absolute error capped at 16, no point forecast costs 8 on a measured count, and a missing count is not scored. A miss alone does not identify a change in recurrence coefficients or tell it apart from a one-time input.
- Compare `M/raw/delta` bits: model residuals, fixed-width counts and signed deltas. Each payload round-trips the same measurements and gaps. Each total also charges the same header for the stream metadata; the example does not export that header. Which forecast and which encoding would you keep for **this** tape? They need not be the same choice.
- `withhold` is the bill for declining every scored target, 8 each. `coverage` counts the model's point forecasts over scored targets. A model loss equal to `withhold` can also come from point errors averaging 8; only `coverage=0/…` shows that no forecast was issued. `dual_win` asks for both verdicts: forecast skill, a model loss strictly below `persist`, `adapt` and `withhold`; and coding, model bits strictly below `raw` and `delta`. Either can hold without the other.

### Can later counts change an issued forecast?

No. Replay one 32-tick prefix with five supplied endings: steady demand,
drift, reversal through zero, an outage, and an outage followed by return.
The issued forecasts agree through the first branch tick, before its
count arrives. At return the bank has no point forecast until it receives
fresh counts. Zero is input, not an identity change. A different meter
source is refused by the old session; start a fresh one for it.

On the six drift ticks, holding the last reading costs 6 at one tick per
sample; floor means of two and four samples cost 11 and 16. They keep 16
and 32 bytes of count words, respectively, without charging metadata.
Freezing the last prefix count for the entire branch costs 21 and
abstaining costs 48. At two ticks per sample those bills are 11, 16, 23,
21 and 24, with the word budgets unchanged. These are separate
within-cadence comparisons: a two-tick error prices a total, and there
are half as many opportunities to be wrong. A missing primitive count
makes its entire aggregate missing; an all-outage branch has no bill
because it has no scored targets, not because any forecast was right.

Replay `cargo test --locked --offline --features experimental --example session branched_session_forecasts_before_each_receipt`.

### What does a gap reset?

In this fixed model bank, sessions with the same meter and next tick just
after a missing count issue the same forecasts and abstentions on every
common continuation. The gap clears the learner's window, pending forecast
and residual failures. The active history becomes empty and the verdict
becomes `TooFew`; old words beyond the active length are never read.

The learner's internal observation counters can still differ. Each new
failure is stamped at the current counter and tested only by its age
(wrapping subtraction), so shifting all the stamps and the counter by
the same amount cannot change expiration. Fitting scratch is cleared
before it is used. Starting from the two empty histories, a shared count
therefore produces the same active history, failure ages and next verdict;
a shared gap restores the empty state. The meter and next tick agree at
each step, so a mismatched input or the session limit is refused at the
same step too.

A measured zero appends a count instead. Two histories ending in
`20,10` and `9,10` give adaptive predictions −10 and 0 after the same zero.
The gap advances the meter and does not clear the cumulative bill:
past loss can differ even after future predictions start to agree.
Replay the meter, warm-up and bill with
`cargo test --locked --offline --features experimental --example session a_gap_restarts_forecasts`.

To compare models on measured crossings, prepare the four [Seattle bridge windows](seattle.md)
and pass the paths explicitly:

```sh
seattle=$(cargo run --locked --offline --example corpus -- sync "$PWD/target/replay" seattle) &&
cargo run --quiet --locked --offline --features experimental --example session -- --seattle \
  "$seattle/2024-01.txt" "$seattle/2024-04.txt" "$seattle/2024-07.txt" "$seattle/2024-10.txt"
```

The first receipt scores measured hours after the 16-slot warm-up. Its bits pay for each entire, separately labelled window. The second compares forecasts on fewer hours: the target and its 1-, 24- and 168-hour lags must all be measured. `points` counts issued forecasts on that common denominator; `loss` charges the same capped error or abstention price to every arm. The daily and weekly lags are fixed baselines.

`nested` asks whether a caller needs to pick a single lookback. Start with the last hour (`one`); at lags 2, 4, …, 128 compare the lagged count with the forecast selected by the finer levels. Take the coarser forecast only if it beat the finer rule on their **previous** jointly measured comparisons; otherwise keep the finer forecast. Each level learns on the completed hour, including during warm-up, never before predicting it. This removes a manual choice *among these lags*, not the host's choice of hourly counts, powers of two, maximum history or loss. Beyond the last-hour fallback it needs up to 128 hours of history and seven running loss differences; `updates` counts their paired updates. `changed` counts different forecasts, not wins: compare the two losses on the same targets, including ties and regressions. These already inspected windows select no default forecast or codec.

## When is it worth reviewing a forecast law?

```sh
cargo run --quiet --locked --offline --features experimental --example session -- --review
```

Compare persistence, a schedule chosen on a separate quiet prefix,
review on every new comparison, and review only when the accumulated
settled advantage of the other rule strictly exceeds review plus switch
cost. Every rule gets the same generated counts and deadlines: steady,
alternating, then steady again, with late and missing counts in each
phase. The choice is between the previous on-time count and a point
from the existing stepped-law bank.

Choose the fixed schedule after 32 training slots and the four-slot
drain. Compare errors only on counts received by their own target
deadlines, plus all forecast, review, switch and retention charges
through drain. A late receipt can guide later reviews within training,
but cannot add a target to that common set.

At issue the desk freezes both candidates for the same target. An
on-time count can both settle the pair and extend the next forecast's
history. A late count can settle only its retained pair; it does not
backfill history or repair a missed deadline. The desk drops the pair
after four slots and rejects a second receipt or one from another meter
or epoch. The bill separates point, review, switch and retained-pair
charges, plus observed loss and the replay scorer's loss including
undelivered counts. Only the scorer sees those hidden counts.

At review price 1, the full changed-tape bill is 352 for paid review,
416 for every settled opportunity, and 507 for persistence and the
prefix-trained schedule (which selects persistence). On the quiet
tape paid review loses, 243 versus 159 for persistence, entirely on
retention. Changing a permanently missing count can reverse which
frozen prediction was better without changing a single delivered
comparison. Silence does not justify promoting either rule. The host
still supplies the candidate bank, deadlines, retention window and prices.

## Can the better forecast take more bits?

Yes. Generate two tapes without recordings. Run from the checkout root:

```sh
(
  set -e
  d=$(mktemp -d)
  trap 'rm -rf -- "$d"' 0
  awk 'BEGIN { for(i=0;i<192;i++) print (i==176 ? "?" : (i<160 ? 0 : 3*(i%2))) }' > "$d/loss"
  awk 'BEGIN { for(i=0;i<64;i++) print (i==48 ? "?" : (i%5 ? 0 : 1024)) }' > "$d/bits"
  cargo run --quiet --locked --offline --features experimental --example session -- --score count slot "$d/loss" "$d/bits"
  cargo run --quiet --locked --offline --features experimental --example session -- count slot "$d/loss" "$d/bits"
)
```

| Tape | Forecast loss: bank / last count | Bank coverage | Bits: bank / raw / delta |
|---|---:|---:|---:|
| `loss`: quiet, then alternating | 75 / 95 | 166/175 | 816 / 12616 / 704 |
| `bits`: sparse spikes | 384 / 312 | 1/47 | 704 / 4296 / 904 |

The table charges a 25-byte envelope with the four-byte labels `loss` and
`bits`. The command uses temporary paths as labels, so subtract eight bits
per label byte beyond four from each printed total to compare with the table.
The totals also include all 16 warm-up slots, model change flags and IDs,
and byte padding. Every measured value has a literal or
residual; every slot has a presence bit. The scorer decodes all three
payloads from an empty history and checks every count and gap. In
particular the gap resets the predictor, not the slot counter. The
run charges the envelope but does not export a standalone file format.

On `loss`, the bank misses the first changed count at slot 161 and
first predicts the new pattern at slot 168, seven slots after the
change. It resumes point forecasts at slot 180 after the gap at 176.
These are next-slot forecasts, not advance warnings of a regime change.
No arm issues a probability, so calibration is not measured.

For a separate decision bill, warn only on a positive point forecast;
on measured slots after warm-up charge three for a missed positive
count and one for a warning on zero. Abstention gives no warning. On
`loss` the bank costs 18 vs 62 for last count; on `bits` it costs 28
vs 37 even though its forecast loss is worse. This is a chosen warning
price, not a queue result. Choose the forecast and the encoding
separately; a missing sample is never evidence for a zero count.

## Decide whether to ask for a finer reading

### When does one more count settle the next tick?

Take the declared period `0,0,1,1` with unknown phase. Predict
tick $t+1$ before reading it. With only the count at $t$, both next
counts are possible for either observed value. The four consecutive
pairs `10`, `00`, `01`, `11` predict `0`, `1`, `1`, `0` respectively.
Two counts are the shortest sufficient suffix at stride one.

At a single decision, budget two acquisitions and two stored count
words on each arm. Keeping $t-2$ as well as $t$ spends the same
budget as acquiring $t-1$ and $t$, but the stride-two history
alternates between the observed bit and its complement. It never
separates the two phases with the same most recent bit. At stride
four the sampled history is constant: repeating it cannot predict
the next **fine** count. Predicting the next stride-four reading
instead is trivial, but changes the target. For a family of
constant series with unknown level, one count already suffices.

If the newer acquisition is unavailable, keep both compatible
answers. This budget is for one appointment; sampling continuously
at the shorter cadence would require more acquisitions.
Replay all phases and score only after choosing a forecast:
`cargo test --locked --offline --features experimental --example session periodic_suffixes`.

### What if the readings are totals?

These two files describe the *same* 128 minutes at different scales. The first two-minute total covers minutes `[0,2)` and the first four-minute total covers `[0,4)`; subsequent intervals are aligned and adjacent. Neither file contains per-minute counts. Do not concatenate the files or count the second view as independent evidence.

```sh
(
  checkout=$PWD
  dir=$(mktemp -d) || exit
  trap 'rm -rf -- "$dir"' EXIT
  session() { cargo run --quiet --locked --offline --release --features experimental --manifest-path "$checkout/Cargo.toml" --example session -- "$@"; }
  cd "$dir" &&
    ln -s "$checkout/rust-toolchain.toml" . &&
    mkdir target &&
    awk 'BEGIN { for (i=0; i<64; i++) print 8 }' > target/two.txt &&
    awk 'BEGIN { for (i=0; i<32; i++) print 16 }' > target/four.txt &&
    printf '%s\n' 'Two-minute totals:' &&
    nl -ba target/two.txt &&
    printf '%s\n' 'Four-minute totals:' &&
    nl -ba target/four.txt &&
    session jobs two-minutes target/two.txt &&
    session --score jobs two-minutes target/two.txt &&
    session --score jobs four-minutes target/four.txt
)
```

- In the two-minute trace, repeat the reconstruction on a tick with a nonzero point forecast. Check it against the corresponding two-minute total, not a single minute.
- Give two different nonnegative integer minute histories that would produce **both** files. What is known at the coarse scale? What remains unknown at the minute scale, even if a coarse forecast wins?
- Name one measurement, at a specific interval and scale, that separates your two histories. Compare it with repeating a total already supplied. Say what remains unresolved if the new reading is unavailable, or if two explanations predict the same new reading. Propose the reading; do not obtain it or rewrite any previous forecast.

## Which meter stamps settle an energy bill?

**An exact usage total need not settle a two-rate invoice.** The
generated meter exposes its counter modulo 8 and can use at most 3 Wh
per tick. A counter starts at 6 and ends two ticks later at 10.
The low words 6 and 2 admit only 4 Wh. The per-tick usages may be
$(1,3)$, $(2,2)$ or $(3,1)$, with bills 17, 14 and 11 at mock
rates of 2 and 5 subunits per Wh. The low word at the intervening
tariff cut distinguishes these cases and settles the bill at 17.
Across two three-tick segments, even full endpoints at 6 and 14
and low cut word 6 permit either $(0,8)$ or $(8,0)$ Wh. An
absolute cut at 6 closes that ambiguity.

Take the nonnegative totals congruent to the difference of the
endpoint residues and no larger than the usage cap times the gap.
For each total, keep segment splits consistent with their own
bounds and any received tariff cut. A full counter at a given
time fixes an absolute origin for each candidate; it does not make
the other endpoint absolute. In the four-tick case, the trusted
end count 14 and low start 6 permit 0 or 8 Wh. Full start 6 and
full end 14 force 8 Wh. Different meters, reset epochs and
observation times are not interchangeable.

```sh
cargo run --locked --offline --features experimental --example session -- --energy-bill
cargo test --locked --offline --features experimental --example session energy_bill
```

The staged reader prices a request for the **historical** cut.
The quote gives equal joint mass to the three splits and the three
delivery outcomes (on time, missing, late), charging 9 to defer and
27 for a wrong bill. Expected loss falls from 9 to 6 before fees:
buy at 2, hold at the tie of 3. Exact invoicing still requires a
single compatible bill. A missing reply costs its request and fee;
a late reply also costs its reply bytes without settling the bill.

Frames carry a kind byte, meter, reset epoch and observation tick;
a low reading uses 7 bytes and a full one 10. The request adds a
deadline to the six-byte stamp. After reusing adjoining endpoints,
one invoice costs 29 staged bytes versus 30 full; three cost 73
versus 70, plus six subunits in staged read fees. This is generated
usage, not a utility tariff or a wire format for deployed meters.

## What must travel when a residual reader reconnects?

`cargo run --locked --offline --features experimental --example session -- --reconnect`
checks three real byte packets against one requested suffix: restart
from slot zero and replay the prefix, take a checkpoint and the same
residual bytes, or ask for an independently framed raw suffix. Append
`FILE [SLOT]` to use your own signed counts or `?` rows, starting at the
given zero-based slot or comparing the middle and final slots. Each bill
counts the bytes actually sent and the number of count records decoded,
including explicit gaps. The sender holds the source block and can capture
the checkpoint at the requested cut; a byte address alone does not do that.

The causal session picks a mode before the target is read. A changed
mode sends its ID and a full literal, with no reliance on the old
predictor. Between starts the codec uses one byte for small residuals
and a tagged signed word for larger ones or unavailable predictions.
A gap consumes its own slot and clears the history. A received zero is
a count, not a gap. The frame includes generation, first slot, and
count. The checkpoint adds the active mode and the available native
suffix: at most one word for constant, at most two for period-two and
linear. Raw sends signed words and gap tags with no predictor history.

For period-two, both `4,11` and `−8,11` can precede a zero residual.
The reply is `4` or `−8`, respectively; the shared last word cannot
choose it. The reconnect replay refuses a cold or one-word checkpoint
for that residual. A literal restart at a mode change needs neither
word. On the generated tape, the checkpoint cuts bytes and replay
updates for the longer suffix, while raw costs fewer bytes at the
final slot. This is a local, trusted, ordered packet experiment, not a
format for detecting arbitrary damage or a claim about compression
on new inputs.

Replay all generated cuts and the cold controls:
`cargo test --locked --offline --features experimental --example session reconnect`.

## Which alarms survive after the meter closes?

**Nine labels answer eight questions exactly.** The [paired meter
replay](../../examples/session/meter_menu.rs) takes two signed readings
$x,y$ between −4 and 4. For their sum $s=x+y$ and contrast $d=x-y$,
ask whether each reaches −6, −5, 6 or 7. Equality counts. Capture the
label before learning which question the receiver will ask.

Each axis has five bins. Only nine of their 25 combinations occur:
outside the central bin `[-5,5]` the magnitude is at least six, and
$|s|+|d|$ cannot exceed eight. Each outer bin occurs with the other
axis central. One label per reachable combination suffices because
every alarm is constant there. Two different combinations disagree
at a bin boundary, so no smaller alphabet can answer every permitted
question without side information.

For bounds $[-M,M]$, the exact test is $|s|+|d|\le 2M$ and matching
parity: the inverse counts are $(s+d)/2$ and $(s-d)/2$. For example,
`(s,d)=(1,0)` works over the reals but not for integer counts. Try
both common parities. In each bin take a representative of that parity
nearest zero, if one exists. These two choices minimize the sum of
magnitudes, so they settle whether the bin pair is reachable.

For a **new** threshold, split the cell at that cut and test both
parts. Contrast at least seven rules out a sum of two even though two
is inside the central sum bin. But `(0,0)` and `(1,1)` have the same
old label and disagree on sum at least one. Without further evidence
return unknown. The replay permits a stamped read of the second row
only; a stale source, menu, address or late reply cannot resolve it.

Each batch carries source, menu version, the five-byte meter address
and a format byte. The public menu and bounds are shared. Eight rows
cost 12 bytes with four-bit cell labels, 14 with independent three-bit
bin indices per axis, 16 with literal answer bits or 15 with seven-bit
native pairs in radix nine. Frame each row separately and all four
use nine bytes per row. One upgrade adds a seven-byte request and a
nine-byte reply, besides the nine bytes retained at the source.
That alone costs more than sending all eight pairs at the start.

```sh
cargo run --locked --offline --features experimental --example session -- --meter-menu
cargo test --locked --offline --features experimental --example session meter_menu
```

### When do two permitted answers disclose a forbidden sum?

Run `cargo run --locked --offline --features experimental --example session -- --meter-release`.
The [release replay](../../examples/session/meter_release.rs) freezes native pairs
in one public sum-and-contrast menu cell. Keep at least two **distinct sums**
compatible with the complete observable prefix. Two pairs with the same sum
are not two alternatives. This is a finite ambiguity guarantee under the
declared opening and public issuance, timing and cancellation rules. It is
not a bound on inference from other evidence, or a cryptographic guarantee.

Partition surviving sums by all queued and in-flight answers that could
still be delivered, then by the candidate answer. Serve every branch only
if every resulting nonempty class has at least two sums. If a future class
is a singleton, delivering that transcript exposes its sum; if none are,
any earlier prefix is a union of those classes and cannot expose one. A
public refusal must cover every branch: with sums 0, 1 and 2, sending “yes”
to `sum ≥ 1` and refusing only “no” identifies 0 just as surely as sending
“no.” The test enumerates native pairs and compares actual visible bytes
and timing, including replies too late for the receiver's decision.

On sums 0 through 5, `sum ≥ 2` and `sum ≥ 3` are safe alone. Together
they identify 2. Both requests reach the sender before the first answer;
a guard that looks only at delivered answers releases both. The shield
sends the first answer by turn 9 and a branch-independent refusal by turn
11. Waiting for turn 9 to issue the second request instead would leave
its reply until turn 13, past turn 11's cutoff. A local cancellation
can remove a queued reply but cannot erase bytes of one already issued.
Restart carries both states and the accumulated bill.

The shield and the unguarded sender each send 45 bytes on this tape,
including the opening frame and two requests; hold sends only the
opening. Yes, no and refusal occupy identical stuffed widths and turns.
A steady `sum ≥ 6` needs no request after that opening. The separately
authorized native frame is a transport price reference, not an option
for the answer-only client.

#### What survives a certified removal?

**Keep each cell count capped at \(d+2\)** for a fixed threshold menu
and at most \(d\) certified removals. The declared thresholds partition
the ordered support into atomic cells. Count distinct sums, not rows.
Each visible or promised answer class is a union of cells. The release
test needs to distinguish empty, singleton and at least two in each
class, not to identify its members.

For a cell with \(n\) possibilities and \(r\le d\) certified removals,
\(\min(2,\min(n,d+2)-r)=\min(2,n-r)\). Below the cap the subtraction
is exact; at saturation at least two survive even after all \(d\)
removals. Capping only at two before a removal is wrong: opening cell
counts two and three then look alike, but one common removal leaves
one versus two. Add cell contributions with saturation at two; this
preserves the three cases for any union. Restrict to the cells still
visible, then include queued or in-flight cut boundaries just as in the
unchanged guard.

**One cell needs \(d+3\) distinguishable levels in the worst fixed
menu.** Surround the target cell and its neighboring singleton with
two distinct sentinel sums on each outer side. Use three cuts: before the
target, between the target and singleton, and after the singleton.
Compare nested target supports of sizes \(k<\ell\) in
\(\{0,1,\ldots,d+2\}\). For \(k>0\) remove the same \(k-1\) members
in both histories, then isolate the target with the first two cuts.
One history exposes a singleton; the other permits the release. The
same cuts distinguish zero from one without removing anything. For
zero versus two or more, use the outer cuts to isolate the target
**and** its neighbor: only the empty target leaves a singleton.
The first cut alone is safe in all cases because of the sentinel pairs.
The last level represents \(d+2\) or more. This is a one-cell lower
bound, not a bound on the sum of storage over all cells.

An external certificate names a distinct member known to be present
and its original cell. The count cannot authenticate it. Refusal and
its timing are computed for the whole public support, never by asking
if the hidden true value matches a proposed removal. A removal can
itself expose a singleton, including along an already committed reply;
admission after the update does not revoke that earlier commitment.
A later model could allow the deletion event to carry its own
information, which would require guarding the event and its public
transcript as well as later answers.

The [bounded check](../../examples/session/meter_release_removals.rs)
replays capped classes against literal distinct sums, with zero to two
removals and pending cuts. In the wire control, removing sum 3 leaves
cuts 2 and 4 individually safe but jointly isolates 2. With the first
reply in flight, the existing shield sends the same refusal bytes at
turns 9–11 for every survivor. The certificate itself adds no wire
format or new command.

```sh
cargo test --locked --offline --features experimental --example session meter_release_removals
```

### When must a public checkpoint keep different records together?

If every answer to every allowed late question has exactly \(k\) possible
records, a public checkpoint cannot split any answer class. After a
label, a question and its exact answer become visible, the transcript
can only narrow that class. Any visible transcript that leaves out one
member falls below \(k\). Overlapping classes therefore force the same
label throughout their connected component. With random labels it is
the set of **possible** labels that must agree, not their probabilities.
Count distinct secrets, not occurrences of a record. A class larger
than \(k\) can split: for \(k=2\), a four-record class can contribute two
records to each of two labels.

The components say what must stay together, not what the receiver can
answer. Try blocks made of whole components. For each question, check
whether the receiver can answer on that block without splitting any of
its answer classes at a visible probe or reply. A fixed public probe
whose reply is already known buys nothing in this replay. With binary
answers and binary probes, the first probe with two possible replies
must already distinguish the two answers. Among the blocks that pass
every question, find a smallest partition of the opening support.

For the four bit pairs, opening labels precede one public choice of
`x` or `x XOR y`. Each answer has two possible pairs; the two partitions
overlap and force a constant label. One coordinate cannot answer XOR,
and two public coordinates identify the pair. A native XOR probe next
to the `x` probe works. Computing XOR privately and exposing only its
result has the same observable support; making both coordinates
public does not. If the question is known before sealing, its answer
itself is a valid two-label checkpoint. These are different observation
rights, not a promise about wire cost or privacy against outside
information. Only one question is asked per opening.

The [offline check](../../examples/session/meter_release_labels.rs)
enumerates literal label partitions and public probe trees on small
balanced menus, including a disconnected case that needs two labels
and a constant answer that needs no probe:

```sh
cargo test --locked --offline --features experimental --example session meter_release_labels
```

### Can a public label help without identifying the record?

**Five records suffice for private random choices to beat every fixed
label assignment; four never suffice.** The receiver sees the label
before one of two bit questions is chosen. It can make at most one
public Boolean read and must answer correctly on every possible path.
The observer sees the question, chosen probe, reply and answer. Every
complete transcript must leave at least two distinct secret values.

For each label, take exactly the records on which the sender emits it
with positive probability. A receiver policy must work on this whole
support for either question: it cannot use the sender's private coin,
and neither can the observer. These feasible supports must **cover**
the records. Conversely, for any such cover the sender can sample from
the labels containing its record, giving each positive probability, and
the receiver can use the corresponding feasible policy. A fixed sender
instead needs a **partition**: each record occurs under exactly one
label. Every transcript prefix is a union of its possible completions,
so testing complete paths suffices under this public schedule.

Use five physical records with bit pairs `00, 01, 10, 11, 00`. The
available reads are `y` and two views of `x`: one flips `x` only at the
first `00`, the other only at the last. Send the left label on the first
`00`, the right label on the last, and choose privately between them
on the three middle records. Each label sees four distinct pairs. For
`x` use the view that flips only the excluded record; for `y` use its
native read. Either answer leaves two IDs and two distinct pairs. The
two `00` IDs have the same answers, but different native probe replies:
they are not interchangeable physical records.

Any feasible class where a requested bit varies needs at least four
records: each answer needs at least two compatible secrets. In this
fixture the only nonvarying class of size two is the pair of `00` IDs,
which is not safe if the protected secret is the bit pair itself. No
partition of five can use a varying class of size four and safely place
the last record; a single class of five cannot recover `x` from any
allowed read. Nonvarying classes cannot cover the three singleton
pairs. With at most four records in **any** such problem, a cover
either uses a varying class containing all records, or uses only
classes constant on both answers. In the latter case merge them by
answer pair: their unions still satisfy the ambiguity floor, need no
read, and give a partition.

A native `x` read makes the single class of five feasible. Revealing
the independent coin instead leaves a fixed assignment for that
coin's value, and the minority label identifies its unique `00` ID.
Two fresh private publications can expose a different secret: seeing
both labels leaves only `01, 10, 11`, and then `x=0` identifies `01`.
Repeating the **same** sampled label and the same question in this
stationary fixture adds no evidence; asking `y` after `x` identifies
the record in either four-record label. A secret shared channel would
change which records the receiver must handle under a public label.
This is single-use **support ambiguity**, not a bound on posterior
probability, protection against other observations, or an authority to
answer additional queries.

The [replay](../../examples/session/meter_disclosure_tests.rs) enumerates
literal probe/answer maps and fixed senders up to label renaming, then
groups actual public transcripts from one or two publications:

```sh
cargo test --locked --offline --features experimental --example session meter_disclosure
```

#### Can the sender draw a fresh label every time?

**Six IDs suffice to beat every fixed assignment through any finite
number of fresh publications; five no longer suffice.** Protect the
record ID. Keep the same two possible questions, but repeat just one
of them, chosen after the first label. Each receiver gets only its own
label and the question. The record stays fixed. On every publication
the sender draws independently from the same distribution for that ID.

For a fixed question, list the IDs that can produce each complete
public transcript (label, question, probe or stop, reply and answer).
Intersect the lists for the transcripts seen so far. This is exact:
every surviving ID can produce the whole sequence with positive
probability by independence. Thus every nonempty intersection must
contain at least two IDs, and that suffices. A repeated list changes
nothing; with finitely many transcripts this is a finite test.

Start with `00, 01, 10, 11` and add `00′, 01′`. Send right on `00′`,
left on `01′` and flip a private fair coin on each original ID. Read
`y` directly. For `x` the only views flip the bit on `00′` or on `01′`;
choose the one that flips the excluded ID. Even after both labels the
four original IDs remain possible before conditioning on the answer.
Either answer leaves two of them. With a public coin the unexpected
label singles out an extra ID. With both questions and both labels,
the two answers identify one original ID.

A fixed assignment cannot use one block: no read answers `x` on all
six. Two varying blocks need at least eight IDs. A constant block must
take both copies of `00` or both copies of `01`; this leaves a singleton
`y` answer on the other side, and taking both pairs strands `10, 11`.

Why not five? Exclude a feasible full block and a cover by constant
blocks as [before](#can-a-public-label-help-without-identifying-the-record).
Every varying block now has size four. Two different ones intersect in
three IDs, which would have to be constant on both bits to avoid a
singleton answer. But any varying bit splits a four-block two against
two. So there is only one varying block. A constant block covering the
fifth ID must share at least two IDs with it, or seeing both labels
would identify one ID. Those two have identical answers, so the other
two also agree on both bits by balance. Grouping by answer pair now
gives a fixed assignment without any probe.

#### When does refreshing a label force a deterministic alternative?

**For a fixed question and independent refresh, the largest possible
posterior of an ID is its share of the prior mass of its identical-law
class.** Use a finite full-support prior, a fixed opening, a finite
public transcript alphabet, and a receiver that acts on its current label
and question, not its transcript history. Include the label, the probe
or stop, the reply, and the answer in the observable law \(P_i\) for
ID \(i\). Other IDs with the same law have the same likelihood after
every feasible history. They alone bound the posterior of \(i\) by
\(\pi_i/\sum_{j:P_j=P_i}\pi_j\).

For the converse, take finite words whose empirical frequencies converge
to \(P_i\) using only symbols of positive \(P_i\) probability. Include
each such symbol eventually; that eliminates every rival assigning any
of them probability zero. For every other distinct law \(P_j\), the
log likelihood ratio per emission converges to
\(\sum_x P_i(x)\log(P_j(x)/P_i(x))<0\) by strict concavity of the
logarithm. Thus the rival-to-true ratios tend to zero together. Any
strictly lower cap fails on some finite feasible word. Equality with
the class share is safe; the supremum need not be attained.

Now group IDs by the **label marginal** shared across questions and
pick one positive-probability label per marginal class. For every
question, IDs with identical observable laws have the same marginal
and produce the same deterministic trace at the chosen label. A
deterministic trace therefore keeps the entire original law class of
each possible ID, and may merge more. Its posterior respects the same
cap with no extra labels or reads. The choice does not require knowing
the late question.

**Caching one private draw breaks the converse.** In the six-ID
example, repeating one cached label for one fixed question adds no
likelihood factor. Under a uniform prior, each feasible trace has
either two equal-weight core IDs or two core IDs of weight \(1/2\)
and one extra ID of weight 1. The maximum posterior is \(1/2\),
though no fixed assignment even meets the support floor. With fresh
draws, two left labels with `x=0` give likelihoods \(1/4,1/4,1\),
so the extra `01′` reaches posterior \(2/3\). Revealing the coin or
switching questions can identify an ID outright. These are bounds
for this observation model, not a guarantee against side channels.

```sh
cargo test --locked --offline --features experimental --example session meter_disclosure
```

#### When does a mixed label history become the worst disclosure?

**The second fresh label already breaches one half, and a mixed word
first sets the optimal cap at four draws.** Keep the six IDs, uniform
prior, public menu and one fixed question above. Choose the stationary
coin probabilities for a known horizon \(n\), before learning the
question. The sender cannot change the rule midstream. A bound at
\(n\) also bounds every shorter prefix, by averaging over completions.

First reduce any sender with a cap below one to two labels:

* A label containing `10` or `11` needs both, and at least one `00`
  and one `01` (primed or not), or some answer identifies its ID.
  To answer `x` it must exclude at least one primed ID: `y` separates
  `10` from `11`, and the two other probes each fail on one extra.
* A label with just `x=0` needs both copies of one pair or all four
  IDs. All four are impossible: seeing this and the preceding kind
  of label isolates an ID at the `y` value of a missing extra. A
  constant pair would force every label containing `10` to contain
  **both** copies of that pair by the same intersection test. Then
  none can carry the other extra, and a constant pair covering it
  would force all four again.

Merge labels excluding `00′` into left and those excluding `01′` into
right, breaking ties arbitrarily. Retain the answer. Each resulting
posterior is a mixture of old posteriors, so cannot exceed the cap.
The two prescribed probes for these labels reveal nothing beyond the
answer. The extras now emit their forced labels.

For one draw the fair coins attain \(1/2\), and `x=1` has only two
possible IDs. For \(n\ge2\) the optimum is \(r^n/(1+r^n)\), where
\[
 R=\begin{cases}r^2+r-1,&n=2,3,\\ r^{n/(n-2)},&n\ge4,\end{cases}
 \qquad s=\frac1{1+R},\qquad s^n+(1-s)^n=r^{-n}.
\]
The root is unique for \(r>1\): the left side increases from \(2^{1-n}\)
and the right side decreases from one to zero. At \(n=2\) it lies
between \(33/25\) and \(4/3\), giving a cap just below \(16/25\)
instead of the fair coin's \(2/3\).

Write \(a,b,c,d\) for the left probabilities on `00, 01, 10, 11`.
Both coarse labels carry `10, 11` with positive probability. Each
extra forces one label; a mixed word excludes both extras. On `y=0`
a mixed word therefore needs `00` as well as `10`, forcing \(0<a<1\).
On `y=1` the same argument forces \(0<b<1\). Thus zero weights are
already excluded from any contender with cap below one.

To beat the proposed cap, two pure words on `x=0` (all left and all
right) would need
\[
 \min\{a^n+b^n,(1-a)^n+(1-b)^n\}>r^{-n}.
\]
These are the total core likelihoods competing with a forced extra.
For fixed gap the smaller of the two sums is largest at midpoint
\(1/2\): take the pair whose midpoint is at most \(1/2\) and shift
both probabilities up to that midpoint. The inequality therefore
forces \(|a-b|>1-2s\).

* **Two or three draws.** On all-left `y=0`, \(a,c\) must be within
  a factor \(r\); all-right `y=1` does the same for \(1-b,1-d\).
  Both pure `x=1` words similarly bound \(c,d\) and their complements.
  Adding \(d\le rc\) and \(1-c\le r(1-d)\) gives
  \(d-c\le(r-1)/(r+1)\). Consequently
  \[
  2s\le (1+c-d)/r\le a+1-b\le r(1+c-d).
  \]
  The gap rules out \(b>a\). In the other order,
  \(a+1-b>2-2s>r\), forcing \(c>d\). The last strict inequality
  follows from \(r<\sqrt2\): at \(\sqrt2\) the root's left side
  already exceeds its right, since \(1-s=1/r\) there, and
  \(2-2s-r=(r-1)(2-r^2)/(r(r+1))\).
  The extra on all-left `y=1` requires \(b^n+d^n>r^{-n}\), hence
  \(a^n+c^n>r^{-n}\); all-right `y=0` requires
  \((1-a)^n+(1-c)^n>r^{-n}\). That needs \(|a-c|>1-2s\), whereas
  the factor-\(r\) bound gives \(|a-c|\le1-1/r<1-2s\).
* **Four or more draws.** Let \(u<v\) be \(a,b\) in either order.
  In the mixed `x=0` words with one unlike label, the likelihood ratios
  \(v^{n-1}(1-v)/(u^{n-1}(1-u))\) and
  \(u(1-u)^{n-1}/(v(1-v)^{n-1})\) are each at most \(r^n\).
  Multiplying bounds the odds ratio \(v(1-u)/(u(1-v))\) by
  \(r^{2n/(n-2)}\). For a fixed gap \(g=v-u\) this odds ratio is
  \(1+g/(u(1-v))\), smallest when \(u+v=1\). It is therefore
  at least \(((1+g)/(1-g))^2\), so \(g\le1-2s\).
  These mixed words alone rule out a better cap; the two-ID `y`
  bounds used above are no longer needed for that lower bound.

**Attaining the bound.** Use \((a,b,c,d)=(s,1-s,1/(r+1),r/(r+1))\).
For pure `x=0` words the extra attains the bound by the root
equation. In the corresponding `y` word with an extra, its competing
core mass is no smaller (\(d>s\) on left `y=1` and symmetrically on
right). On any pure word with an extra, it is the largest single
likelihood. On other words all likelihood ratios for `y` and `x=1`
are at most \(r^n\): in a `y` pair, \(s\le c\le1/2\) and
\((1-s)/(1-c)\le c/s\le r\), with the opposite pair obtained by
reflection; for `x=1`, \(d/c=(1-c)/(1-d)=r\). A mixed `x=0`
word with \(k\) left labels has ratio (larger over smaller)
\(R^{|2k-n|}\). Its maximum is \(R^{n-2}\), attained at either
end of the mixed range. Thus the first regime allows the pure-word
choice \(R=r^2+r-1\): there is no mixed restriction at \(n=2\),
and \(r^2+r-1<r^3\) at \(n=3\). Starting at \(n=4\),
\(r^{n/(n-2)}\le r^2<r^2+r-1\); mixed words bind instead.

The `meter_disclosure` replay counts literal traces with rational
weights, retaining the two-draw bracket. At four draws, the old
pure-word tuning with \(r=3/2\) passes the pure-word cap \(81/97\)
but `LLLR` with `x=0` gives \(121/137\), as does its reversal.
Retuning from \(s=4/15\) to \(s=4/13\) meets \(81/97\) on every
four-draw word at that test price. This is a finite-horizon choice,
not one sender that can meet a fixed cap below one forever: the
identical-law argument would then give a deterministic assignment,
which this fixture rules out. Cached draws still pass the one-half
cap; neither bound covers changing questions or correlated refresh.

### How much support must an archive keep for an unannounced cut?

With at most \(d\) certified removals and **one** new threshold, keep
the lowest and highest \(d+2\) distinct totals in each cell of the
declared menu. Count a total appearing in both lists only once. A
fixed cut uses whole cells; the new cut splits at most one cell into
a prefix and a suffix. On either side, if more than \(d+2\) totals
were present, at least two retained ones remain after removals.
Otherwise the corresponding list contains them all. Cap each count
at two, and use just the committed and pending cuts that can still
affect the transcript. This needs no lookup of an arbitrary removed
identity: the caller already supplies a distinct, known member
whose removal is authorized. The summary does not enforce that
promise or make an observer-visible membership test safe.

For a cell that starts with at least \(d+4\) possible totals, this
record is also necessary up to encoding. Isolate the cell with
declared cuts and leave at least two unchanged totals on each
outside flank. With surviving ordered totals \(x_1,\ldots,x_n\),
refuse a new `sum ≥ t` exactly for
\(x_1<t\le x_2\) or \(x_{n-1}<t\le x_n\): these cuts would make
one side a singleton. With at least four survivors, the two
refusal runs are separated and identify both outer pairs.
If two openings first differ at their \(j\)-th lowest member,
delete the first \(\max(0,j-2)\) common members. For \(j\le d+2\)
this is a legal continuation for both and exposes the difference
in the surviving outer pair. The upper end is symmetric.
Thus equality of the two retained lists is exactly the condition
for indistinguishable admission on common continuations in this
family. With only three survivors the two runs touch:
\(\{2,3,6\}\) and \(\{2,5,6\}\) both refuse exactly \(2<t\le6\)
with no removals. The summary still works, but the converse
does not identify the middle total.

**Two unannounced cuts can require every membership bit.** In
\(\{0,\ldots,U\}\), fix \(0,1,U-1,U\) as sentinels and let every
interior total be optional. For any interior \(z\), each of
`sum ≥ z` and `sum ≥ z+1` is safe alone. Together they isolate
\(z\) exactly when present, so admitting the second is safe
if and only if \(z\) is absent. This still applies when the first
high reply arrives before the second request: the observer keeps
the first answer. The \(U-3\) optional totals can vary independently,
so a private checkpoint that cannot reread the opening needs at
least \(U-3\) bits. This is not a requirement to transmit those bits.
An authorized, timely membership observation from the same surviving
support could instead inform the gate just before the second decision.
No subsequent observation can retract a disclosure already made.

The [offline check](../../examples/session/meter_release_late.rs)
compares the summaries and separating continuations to literal
threshold transcripts over small ordered supports:

```sh
cargo test --locked --offline --features experimental --example session meter_release_late
```

#### Can a timely private bit replace a membership table?

**After an acknowledged high reply to `sum ≥ z`, the second
cut `sum ≥ z+1` is safe exactly when \(z\) is absent.** Keep two
unchanged sentinels on each exterior flank. On high, the second cut
separates the singleton \(\{z\}\), if present, from the upper flank.
On an acknowledged low reply the answer to the second cut is
already “no”; there is no need to send it or read membership. In
particular, \(\{0,1,3,4\}\) and \(\{0,1,2,3,4\}\) have the same two
outer totals on each side. Actual sum 3 gives the same first high
reply at \(z=2\), but the former permits the second cut and the latter
does not. An exact issuer must learn which case holds, not ask if
the hidden actual sum equals \(z\).

The [private service tape](../../examples/session/meter_release_certificate.rs)
books membership unconditionally, even when the issuer already knows a
first result it has not acknowledged publicly. The observer sees service
traffic and its timing, but not the reply payload. No second action
depends on the first result before public acknowledgment. The service
reports a property of the entire support; every allowed actual sum
under that fixed support and public schedule receives the same private
answer. This protects ambiguity of the **actual sum**, not secrecy
of which sums belong to the support.

At the last issue, a complete matching reply counts, including one
arriving at that tick. Silence, truncation, a different cut or query,
and late delivery do not certify absence. A publicly certified
retraction can invalidate a reply even when the requested bit did
not change: its support revision no longer matches. In the replay
the retraction happens first when it shares a tick with source
sealing. The original stale reply is charged, not used. A fresh
reply on the new support can still authorize the second cut.

The first result is public on turn 4 and the last issue is turn 5.
The request at turn 1 can return at turn 5; the same four-turn
service requested at public acknowledgment returns at turn 8 and
changes nothing. Retaining membership takes four messages through the
issued second answer, versus six for the staged bit and two for hold.
A prebooked low branch uses four messages and does not issue a second
query. With the same early booking rights, a service authorized to
decide admission on **hypothetical high** can send that decision
directly for the same two private messages as membership. The staged
bit does not beat that service or the retained table on message
cost; it permits release without the table where the narrower
membership service is available. These are message counts from a
fixed schedule, including unused or late traffic. There is no new
wire format or restart behavior in the replay.

```sh
cargo test --locked --offline --features experimental --example session meter_release_certificate
```

#### Which booked receipts survive a certified deletion?

**A booked absence survives known-member deletions in the same lineage.**
If \(S'\) is \(S\) with the certified members \(D\) removed, then
\(1_{z\in S'}=1_{z\in S}\,1_{z\notin D}\). A booked presence only
becomes absence when the deletion path names \(z\). A link that names \(z\)
certifies absence without the booked bit if every later link through the
current revision is present. Links identify their consecutive revisions,
cut, query and epoch; a missing link or a different identity does not carry
the bit. A duplicate delivery costs traffic but does not apply the edit
twice. This assumes authorized deletion links, not a way to authenticate
them. The acknowledged high branch and the upper flank of at least two
current totals are still required.

**Authority to use the link is not permission to publish the edit.**
After a public high on \(\{0,1,3,4,5\}\), announcing the deletion of 5
leaves \(\{3,4\}\) and the cut can proceed. Announcing the next deletion
of 4 would expose 3 before any second cut. Instead the archive checks the
projected public support before publication. In the replay the alternative
private deletion of 3 leaves actual sum 4 and gives the same public trace:
both updates are withheld on the same schedule, both private links cost
traffic, and the remaining private upper flank is too small to issue.
If publication is forced, holding the cut does not restore the second
possibility. The observer counts distinct still-possible **actual sums**
over the permitted hidden edit histories, not copies due to different
histories. Publication and traffic can reveal support metadata; these are
not claims of privacy for that metadata or for other edit models.

At turn 5 the booked turn-1 receipt and the link arrive on time, after
the public high at turn 4. Exact-stamp checking holds; the linked route
issues with eight messages through its answer (including the announcement,
the booked request and reply, and one private link). Retaining membership
issues with five messages. With the same four-turn service, a fresh
request at acknowledgment seals on the edited support and returns at
turn 8, too late for issue turns 5–7. At turn 8 direct service issues
with seven messages through its answer. A link arriving one tick after
the last issue is still billed but cannot rescue that issue. These
comparisons include drained unused traffic, not just successful replies.

```sh
cargo test --locked --offline --features experimental --example session meter_release_certificate
```

#### What must an archive remember when its support returns?

**Keep the totals still possible for the observer, not just the live
support.** The actual sum is stationary here. A public threshold reply
filters the possible totals; a public removal rules out the removed
total. Restoring a value to the live support does not restore it as a
possible value of this same sum. The restoration and private proposal
schedule in this replay convey no additional fact about the actual sum.
A new draw or another state transition needs its own observation model.

Start with a public high reply to `sum ≥ 2` on \(\{0,1,3,4,5\}\).
Remove and restore 5 in archive A, and do the same with 0 in B. Both
restore before restart. They have the same current support, revision count,
upper flank, cutoff, and fresh membership reply. Actual sum 3 permits the
same private proposal to remove 4 in both. A must withhold: its observer
has \(\{3,4\}\), so publication leaves only 3. B can publish: its observer
still has \(\{3,4,5\}\), and publication leaves \(\{3,5\}\).
In A, actual sum 4 with a private proposal to remove 3 produces the same
withholding trace, including proposal and receipt traffic. The proposal
schedule and the set of permitted private histories matter: withholding
an edit already known to the observer would not hide its implications.

An on-time reply from the current revision can authorize use of the
membership bit; it does not authorize publication by itself. The replay
charges the same request and response for a stale or one-tick-late
receipt, neither of which permits the publication. Even a fresh reply
containing the whole current support cannot distinguish A from B.
Keeping the possible-total set across restart and replaying the timely
public prefix make the same decision. Keeping only live support wrongly
publishes in A. Withholding everything loses the lawful publication in B,
where no high-branch total had previously been excluded.

**Batch removals can require the whole possible set.** Take a fixed universe
of \(N\) distinct values and require each observed prefix to leave at least
\(k\ge2\). With no timely public-prefix replay, matched opaque revision
metadata and a publication check for arbitrary valid batches, every
possible set \(H\) of size at least \(k\) can be prepared by removing
its complement publicly and then restoring it. A no-op confirmation can
occupy either edit slot. The live support is again full in every case.

For two distinct prepared sets, name them so \(H_1\setminus H_2\) is
nonempty. Choose \(k\) values in \(H_1\) including one outside \(H_2\).
If none belongs to \(H_2\), add one value from \(H_2\). Propose deleting
everything except the chosen values. At least one actual value survives
in each history, so this is a valid private proposal in both. Its
publication leaves at least \(k\) possibilities in \(H_1\) but fewer than
\(k\) in \(H_2\). Thus the decision state needs a different value for every
such \(H\): at least \(\sum_{j=k}^N\binom Nj\) states. A set (or its index
within the fixed universe) suffices for this publication check; there is
no need to retain the entire trace. This is a bound for arbitrary batches.
If only one value may be removed and the surviving count is already
above \(k\), that count alone decides the same floor check.

The [replay](../../examples/session/meter_release_restart_tests.rs)
enumerates compatible physical histories, including both alternative
private proposals, and compares literal public prefixes. It also tries
all small batch publications against distinct prepared possible sets.

```sh
cargo test --locked --offline --features experimental --example session meter_release_certificate_restart
```

## Can a warm checkpoint accept a newly legal command?

**The old checkpoint cannot supply information it omitted.** In the
[modulo-four clock](../math/recurrences/repair.md#what-does-one-new-legal-clock-command-cost-the-restart-record),
the old record at P needs `x` and the parity of `y`; at Q it needs
only `x`. The expanded menu needs both `y` and `z` parities. A source
that sealed the missing bits alongside the original checkpoint can
send `z` parity at P or both parities at Q. A reply from a different
generation, checkpoint, request or field set cannot repair it, even if
it contains the same numerical bits.

```sh
cargo run --locked --offline --features experimental --example session -- --clock-repair
cargo test --locked --offline --features experimental --example session clock_repair
```

Append a file to replay an editable tape. Each non-comment row is an
independent checkpoint and command tape:

```text
# epoch id phase x y z handover issue replies commands
11 93 P 3 2 3 2 4 ok@5,ok@4 BAA
```

Stamps and ticks are unsigned bytes; coordinates are residues 0–3.
Use `-` for no menu change or no reply. Reply entries can be `ok`,
`stale`, `other` (wrong checkpoint), `field`, `nonce` (wrong request),
`empty` or `denied`, each followed by `@tick`. The handover opens the
request; the harness delivers eligible replies at the issue tick
**before** issuing the first command. It charges later replies through
drain but never changes the already issued trace. An incomplete repair
holds the new session rather than trying a shorter, partially known
prefix. Without a handover the old menu still applies: a raw snapshot
does not make `A` legal at Q.

The implementations compare old-minimum plus repair, richer upfront
checkpoint, raw snapshot and hold. All use an actual four-byte
checkpoint frame: two identity bytes, one phase/format byte and one
payload byte. Thus the smaller payload saves bits but no bytes here.
A repair adds a four-byte request and five-byte reply (and any
duplicates); the source separately retains three bytes per checkpoint
for the repair arm. A single timely repair costs 13 bytes versus 4
upfront for the same native trace. That is a control on this framing,
not a measured network cost or a claim that repair saves storage.
The receiver decodes only frames; literal full-state ticks act as a
referee. The transport is an in-process trusted replay with injected
stamp/deadline failures, not an authentication protocol.

### Can useful commands run while repair is in flight?

**Run an ordered prefix whose replies are already determined.** In a
timed row, replace the command word with `command@tick` entries. A `+`
adds explicit retry slots for the same command. Start at the row's
issue tick and use strictly increasing ticks:

```text
# epoch id phase x y z handover issue replies commands
8 1 Q 0 1 1 3 4 ok@6 B@4,B@5,A@6
8 2 P 0 0 1 3 4 ok@6 B@4,A@5+6,A@7
```

A reply delivered at a slot is processed before that issue. An
unanswered command can run at its next explicit retry, not at a
different command's slot. After a miss, later commands stay blocked
until the earlier command runs. A successful issue does not repeat at
its retry slot. A reply beyond the last slot is billed in drain.

In the first row, both `B`s can run before the repair: they read the
known `x`. Waiting misses them, even when it gets the same reply at
tick 6. In the second row the old `P` checkpoint knows opening `y`
parity, but `B` moves to `Q` and may change that parity. The sealed
reply still belongs to the opening `P`. With odd `z`, carry the
committed `B` through the arriving parity bit; the retry of `A` reads
2, not 0. It cannot change the refusal at tick 5.

The timed comparison charges one unit per wire byte, one per issued
command and five per command still missed after its allowed slots.
For the first row, running during repair costs 16 against 28 for
waiting. A ready or raw checkpoint still costs four bytes and finishes
at cost 7; use it when that upfront evidence is available. Moving the
reply past the last issue closes the prefix at `BB`: it buys no `A`.
An ambiguous first command with no earlier usable slot removes the
advantage of issue-while-waiting. These are fixture prices, not a
claim about external command effects or transport.

The built-in `--clock-repair` tape runs both row forms. Use the
`clock_repair_in_flight` test filter to exercise all openings and
restart after a refusal with the repair still pending.
