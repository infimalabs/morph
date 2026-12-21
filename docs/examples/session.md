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
replays three packets: from slot zero, from a checkpoint with unchanged
suffix bytes, or raw. Append `FILE [SLOT]` for signed counts or `?` rows
at a zero-based cut; without a cut, compare middle and last. Each bill
counts sent bytes and decoded records, including gaps.

Frames name the generation, first slot and count. The encoder chooses
the predictor before reading the next value: `RESTART` includes its mode
and an absolute count; same-mode `LITERAL` sends only the count.
A gap clears native words, not the mode. A checkpoint adds the mode and
up to one word for constant or two for period-two and linear.

**A valid sealed suffix decodes cold exactly when it is all gaps or its
first non-gap is `RESTART`.** Skipping leading one-byte gaps still leaves
no mode. `RESTART` installs it; a residual or same-mode literal cannot.
Inspecting the complete suffix at a known record boundary and authorizing
the same generation, cut and count permits re-enveloping unchanged bytes.
A visible gap alone or an unknown live tail grants neither right; a
gap-only answer supplies no mode for any later packet.

`4,11` and `−8,11` produce the same period-two zero residual and different
counts; one checkpoint word cannot tell them apart. The generated tape's
long cut favors the checkpoint; the final slot favors raw.
Check every cut and the cold cases with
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

Each complete deliverable answer word names an atom of the surviving
totals. Include queued and in-flight answers as well as the candidate.
Every nonempty atom must meet the floor. Full timed observations through
a common paid drain refine every earlier prefix, including silent turns.
So the minimum occurs on a complete tape, but that cannot certify what
was known at an earlier deadline. Refusal also discloses:
on \(\{0,1,2\}\), answer `sum ≥ 1` with “yes” or refuse only on “no”
and the refusal identifies 0. Replay checks actual bytes and timing,
including charged replies too late for the receiver.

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

**Fixed thresholds need counts capped at \(d+2\)** for at most \(d\)
certified removals. The declared cuts define original cells; every
answer atom is a union of cells. After \(r\le d\) removals, count \(n\)
contributes \(\min(2,\min(n,d+2)-r)=\min(2,n-r)\). Add with saturation
at two. Capping at two *before* deleting confuses counts two and three
when one common removal leaves one versus two.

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

A trusted certificate names a distinct present total and its cell;
the count does not authenticate it. A public removal can already expose
a singleton, which a later refusal cannot repair. In the
[wire control](../../examples/session/meter_release_removals.rs),
removing 3 leaves cuts 2 and 4 safe alone but not together. With the
first reply in flight, the shield emits identical refusal bytes at
turns 9–11 for every survivor, with no new wire command.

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

The [replay](../../examples/session/meter_disclosure_tests.rs) tries
literal probe/answer maps and fixed senders up to label renaming, then
counts public histories with their exact private coin weights:

```sh
cargo test --locked --offline --features experimental --example session meter_disclosure
```

#### Can the sender draw a fresh label every time?

**Six IDs suffice to beat every fixed assignment on support at all
lengths; five do not.** After the first label choose one question to
repeat. Receivers use only the current label and question. Independent
draws for a fixed ID make the survivors exactly the intersection of
the transcript supports. A repeat can change the odds but not this set.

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

**A summary preserves every posterior iff it merges only proportional
likelihood columns.** On finite IDs with positive prior \(\pi\), the posterior
for a possible public history \(w\) is \(m_i=\pi_i\Pr(w\mid i)\)
divided by \(\sum_j m_j\). Equality after normalization is proportionality
before it; cancel the prior. Equal support alone is not enough.

A cap \(p\) requires \(\max_i m_i\le p\sum_j m_j\) in **every** column.
Merging adds columns, so the test survives any projection, including
stopping at a prefix. A summary's worst posterior thus lower-bounds
the full risk: each summary posterior averages the originals.

For independent repeats of one question with unchanged finite law
\(P_i\), \(\Pr(w\mid i)=\prod_x P_i(x)^{n_x(w)}\), where \(n_x\)
counts **whole** reports: label, question, probe or stop, reply and answer here; symbol and
[ordered issues](../research/handbook/grants.md#when-does-drawing-a-fresh-grant-plan-reveal-the-notice)
for grants. Order *between* reports drops out. Stationarity alone
does not suffice: repeat `LLRR` or `LRLR` from a uniformly random
phase. Every four labels have two of each kind, yet only the first
cycle ever shows equal neighbors within those four.

For these independent draws the **supremum over finite lengths**
for ID \(i\) is its prior share within its identical-law class. Members
retain their prior ratios. Classify each word by the law nearest its
empirical frequencies. By the law of large numbers the error tends to
zero on every ID, so each predicted class has posterior tending to
one given that prediction. Some full word does at least as well by
averaging; the supremum need not be attained.

Now choose one supported label per label distribution **before** the
question. For each question, IDs with identical full laws have that
same distribution and agree on the deterministic readout at the chosen
label. The fixed sender therefore keeps every law class intact and
meets the same indefinite cap without extra labels or reads.

Sealing a single draw instead gives **one** likelihood factor for
unchanged repeats. With six equally likely IDs each trace has two
core weights \(1/2\) and possibly one extra of weight 1: the maximum
posterior stays \(1/2\), impossible for a fixed assignment. Two fresh
left labels with `x=0` give \(1/4,1/4,1\), raising `01′` to \(2/3\).
Changing the question or revealing the coin can identify an ID.

#### When does a mixed label history become the worst disclosure?

**The second fresh label breaches one half; a mixed word first binds
at four.** For the same uniform six IDs choose a fixed coin law for
horizon \(n\) before learning the repeated question. Shorter prefixes
inherit its cap by averaging. One draw needs \(1/2\) (`x=1` leaves
only two IDs); fair coins attain it.

For \(n\ge2\) reduce any sender with cap below one to two labels:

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
right, breaking ties arbitrarily. The prescribed probes reveal only
the answer beyond that label, so averaging applies. The extras emit
their forced labels. The optimum is \(r^n/(1+r^n)\), where
\[
 R=\begin{cases}r^2+r-1,&n=2,3,\\ r^{n/(n-2)},&n\ge4,\end{cases}
 \qquad s=\frac1{1+R},\qquad s^n+(1-s)^n=r^{-n}.
\]
The root is unique for \(r>1\): the left side increases from \(2^{1-n}\)
and the right side decreases from one to zero. At \(n=2\) it lies
between \(33/25\) and \(4/3\), giving a cap just below \(16/25\)
instead of the fair coin's \(2/3\).

Write \(a,b,c,d\) for the left probabilities on `00, 01, 10, 11`.
Both labels carry `10, 11`. Mixed words exclude both extras, so
`y=0` needs `00` alongside `10`, and `y=1` needs `01` alongside `11`.
Thus all four probabilities are strictly between zero and one.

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

At four draws the `meter_disclosure` replay tests \(r=3/2\). The
pure-word choice \(s=4/15\) meets \(81/97\) on constant words but
`LLLR` with `x=0` gives \(121/137\), as does its reversal. Retuning
to \(s=4/13\) meets \(81/97\) on **all** four-draw words. No single
law keeps a cap below one forever: it would give a fixed assignment.

### How much support must an archive keep for an unannounced cut?

**Keep the first and last \(d+k\) totals per original cell** at floor
\(k\) with at most \(d\) certified deletions and at most one distinct
new interior boundary **per cell over the public transcript**.
An answer atom meets each original cell in all of it, a prefix, a
suffix or nothing. Each relevant end list gives the exact contribution
up to \(k\): either it included the whole piece or at least \(k\)
retained totals survive. Count overlaps only once. Different cells'
cuts commute; a delivered cut still counts against its own cell.

**Isolated cell, one cut, \(k\ge2\), at least \(d+2k\) opening totals:**
the exact admission profile is the values at ranks
\([1,d+1]\cup[k,k+d]\) from each end. At floor one there is no
floor-based refusal to distinguish profiles. After common deletions
the first and \(k\)-th survivors
lie in those bands. Recover them by subtracting the number of deleted
predecessors from the stored ranks. A cut is refused when one side
has between 1 and \(k-1\) survivors. With at least \(2k\) survivors
the two refusal intervals are disjoint and expose the first and
\(k\)-th survivors from each end. To distinguish a first differing
rank \(j\) in the first band, delete the \(j-1\) common predecessors.
If that band agrees, expose rank \(j\) in the second band by deleting
\(j-k\) from the common first band. At \(k=2\) the bands join, recovering
the endpoint-list converse for a cell isolated by declared cuts with
safe exterior flanks. With only three survivors, \(\{2,3,6\}\)
and \(\{2,5,6\}\) both refuse exactly \(2<t\le6\).

A neighboring contribution can make a gap rank matter. At \(k=3,d=0\),
\(\{2,3,6,7,8,9\}\) and \(\{2,4,6,7,8,9\}\) agree in isolation.
Leave the boundary with the neighboring value 0 unpublished: cut 4
now puts three totals on the low side in the first case and two in
the second.

**Two adjacent cuts in one cell can recover every membership bit.**
At floor two, fix \(0,1,U-1,U\) and vary the \(U-3\) interior totals
independently. Cuts \(z,z+1\) are safe alone; on the first high branch
the second isolates \(z\) exactly when present. This needs \(U-3\)
retained bits without timely access to opening membership, even after
the first reply drains. It is not a requirement to transmit those bits.

The [offline check](../../examples/session/meter_release_late.rs)
compares the summaries and separating continuations to literal
threshold transcripts over small ordered supports:

```sh
cargo test --locked --offline --features experimental --example session meter_release_late
```

#### Can a timely private bit replace a membership table?

After high at \(z=2\), actual 3 is consistent with both \(\{0,1,3,4\}\)
and \(\{0,1,2,3,4\}\). Only the first allows a cut at 3. Instead of
keeping the table, book a bit for membership of 2 at turn 1 for issue
by 5. Booking after high at 4 returns at 8. Retraction precedes sealing
on a tie; only current, complete, timely replies after public high
authorize issue. Retain, read or hold costs 4, 6 or 2 frames through drain;
prebooking on low costs 4. A direct admission bit has the same price but
requires authority to test the hypothetical high.

#### Which booked receipts survive a certified deletion?

For a certified deletion set \(D\), the member bit becomes
\(1_{z\in S}1_{z\notin D}\). A link removing \(z\) needs no booked bit
if the later chain is contiguous, timely and matches the cut, query and
epoch. Duplicates still cost frames. There must still be two upper totals.
From \(\{0,1,3,4,5\}\), announcing removal of 5 after high permits issue;
announcing 4 next identifies 3 even if issue holds. Hiding that update
preserves 4 as a candidate via a private removal of 3. The bridge issues
at 5 for eight messages versus five for retention; exact-stamp checking
holds, while fresh service issues at 8 for seven. A late link is traffic
but not authority.

#### What must an archive remember when its support returns?

Restoring live support does not restore a stationary actual excluded by
public evidence. Removing and restoring 5 or 0 in the preceding example
gives the same current stamp and support but possible sets \(\{3,4\}\)
and \(\{3,4,5\}\). With actual 3, a private offer to remove 4 must hold
in the first history and publish in the second.

For a fixed menu \(M\), floor \(k\), opening possibilities \(H\) and at most
\(L\) lawful offers, keep \(T=H\cap M\) and slack \(s=|H|-k\). Outside \(T\)
an offer passes without changing slack. In \(T\), hold at zero or publish,
removing that member and spending one unit. When \(s\ge\min(L,|T|)\)
every continuation passes: at most one member and one slot are spent per
publication. Deleting 5 outside \(M=\{4\}\) can invalidate that guarantee
without changing \(T\); the menu and permitted edits are part of the contract.

For the full menu on \(N\) possible values, opaque revision metadata and
no timely replay, the exact state count is
\(\sum_{k\le j<k+L,\,j\le N}\binom Nj+[k+L\le N]\), for \(k\ge2\).
Realize each \(H\) by publicly removing and restoring its complement.
To separate two unsaturated sets, offer \(r-k+1\) distinct members of the
smaller set of size \(r\), including an absent member of the other if tied.
Both can choose a surviving actual. At floor two, \(\{3,4,5\}\) and
\(\{3,4,6\}\) both pass one offer; after deleting 3 they disagree on 5.
With three possible exclusions, a single saved bit cannot decide all
unknown targets, but it suffices if the target is known before restart.

This is an admission summary, not the observer's state. At a mandatory
hidden offer with a valid target for every actual, if timely authority
and maximal publication are known, a hold at floor excludes the sole
member of \(M\cap H\). With two or more, each actual can offer another
member; an empty intersection cannot hold. Without current authority,
even an offer outside \(H\) can hold, so that traffic need not exclude anyone.
A mandatory singleton menu containing a possible actual leaks by
silence in that actual's world even above floor, where every
submitted offer passes. A published deletion excludes its target.

With the delivery slot at 10 occupied, menu \(\{0,1\}\) needs no retained
state; letting both 3 and 4 be offered brings back the history distinction.
Cold replay and lookup both order at 9 and drain at 11 when busy, too late
to act. At one per frame and three per saved byte, either cold arm saves
one when idle. Below two per byte, the full checkpoint wins.

The [certificate tape](../../examples/session/meter_release_certificate.rs)
compares public events through drain and tests specific earlier cuts,
including the difference between a same-turn event and the ensuing silence:
`cargo test --locked --offline --features experimental --example session meter_release_certificate`.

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

The [receiver](../../examples/session/clock_repair_menu.rs) compiles two
`morph::machine::Machine` tables once. Each covers 32 states: phase,
`x`, and the two parities. Columns are `A` then `B`; a refusal leaves
the class alone. Read `(phase, x)` before issuing and after each success.
The old table has 12 classes, the expanded one 32. A class number names
the least compatible row, **not** evidence for its unobserved bits.
Restricting and expanding again requires another reading. For example,
at P with `x` and `y` parity zero, `BA` distinguishes the two possible
`z` parities. The steps from the saved class alone cannot supply that bit.

Each table keeps 32 labels, 64 optional destinations and 32 class indices.
Compilation uses two more arrays of 32 indices and at most 32 refinement
rounds. A direct parity implementation skips that preparation and needs
only the known bits and the parity of the number of committed `B`s here.
The general calculation uses `Machine::carry`: at most two scans of 32
class indices, not a pair search for a diagnostic word. It keeps two
words per compatible opening (two at P or four at Q). A predicted
success and its application each visit those candidates; a refusal
or disagreement is not issued. A validated repair scans the opening
rows once and selects the already advanced class. After repair or
without a split only one class is needed. Replaying from a corrected
opening would need the committed word and one more transition per
issued command. Forgetting the prefix cannot distinguish zero from one
`B` when applying the same opening reply. These are work
and storage counts, separate from wire costs and the issue ticks below.
Use the direct rule for this fixed clock; the tables let the same caller
check a new command without assuming the old label still works.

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

## Scalar session controls

`cargo run --locked --offline --release --features experimental --example session` scores generated streams. Append `-- UNIT CADENCE FILE [FILE ...]` for your own inputs: one source per file, at most 512 fixed ticks of signed 64-bit counts or `?`. Quantize before ingestion. Detail flushes an issued forecast before reading its target; `--score` before `UNIT` loads bounded files first but scores causally. The last eight contiguous readings rank constant, period-two and linear-trend laws; `compared=0` means no comparison. The payload bill includes byte padding and a modeled metadata header (12 bytes plus source, unit and cadence strings). Throughput includes ranking and gap resets, not setup, I/O or scoring. On switch-and-return the bank takes eight ticks per recovery and costs 118 versus persistence's 480; compare the [independent forecast and coding choices](#can-the-better-forecast-take-more-bits). Use [`realign`](../../examples/realign.rs) for unknown exact laws or the [tone replay](../research/recursive/spectral.md#which-harmonies-does-a-sampled-beam-identify) for declared frequencies and calibrated gains.

- **Buy only a distinguishable sample.** In the [optional acquisition replay](../../examples/session/probe.rs), alternating `+3,−3` and silence have the same two- and four-tick totals. An original-clock fine request binds source, tick, unit, span, deadline and price. `0` selects silence, `3` alternation, `7` neither. Missing, expired or unauthorized reads leave both open; even equal fine histories cannot name the latent generator.
- **Keep exactly the alarm's missing input.** `cargo run --locked --offline --features experimental --example session -- --meter` accepts an optional signed count/`?` file up to 65,536 slots in one epoch. Pair sum `>8` differs from slot `>4`: `1,5` and `3,3` both sum to six. Intersect possible complements with the signed word range; if still ambiguous, request just the selected slot. The [wire replay](../../examples/session/meter_wire.rs) charges a five-byte epoch/slot/span address at each end, one reply tag, eight ordinary payload bytes, sixteen for wide sums, and none for missing. The four-slot phases cost **56 native, 28 totals, or 66 with both fine requests**: native wins at that demand. The host supplies permission, units and arrival times. A pair needs both samples; an unpaired final slot is directly addressable. Wrong stamps, misses and late replies cannot revise an issued alarm. Check with `cargo test --locked --offline --features experimental --example session meter_`; for a fixed menu see [which alarms survive](#which-alarms-survive-after-the-meter-closes).
- **Keep a word or reacquire it?** `cargo run --locked --offline --release --features experimental --example session -- --recovery` compares quiet, alternating and rising 24-slot middles between identical runs of fours, with a missing slot at 38 and missed deadline at 54. Compare persistence, zero, lag-two, causal trend and the law bank. On a miss, hot keeps the second word, restart reacquires it, and salvage reuses the persistence word. Charge capped error or 8 for unserved slots once; retained words cost a sixteenth each unless `--recovery 0`. The bill distinguishes a contradiction from two correct on-time answers, and reports quiet false switches and a break-even prevalence, not an estimated frequency or runtime cost. [Separate tariff and handoff](../math/sensing/fits.md#when-can-a-sensor-shorten-its-forecast).
- **Score the action on its own continuation.** `cargo run --locked --offline --features experimental --example session -- --feedback` forks a [generated plant](../../examples/session/feedback.rs) on equal prefix, disturbances and two-unit actuation budget. Hold costs 6; acting at forecast four costs 4 with effect two or 8 with zero effect. Copying the acted-on receipts into hold falsely makes hold cost 2; the first forecast misses by one in both arms. Passive receipts `[3,5]` cannot tell the plants apart; budget 1 forbids acting but says nothing about its return. A one-arm history refuses comparison.

[Arora, Dekel and Tewari, §§2–3](https://arxiv.org/abs/1206.6400) also score on the comparator's own action history. Their Theorem 2 compares constant actions with losses in $[0,1]$, a nondecreasing base regret bound against adaptive losses, and batches longer than the last $m$ actions on which a loss can depend. A queue can remember a single early removal indefinitely if service then stops, so the paired replay supplies neither a queue memory bound nor a batching guarantee.
