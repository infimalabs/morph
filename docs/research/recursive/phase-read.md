# Should the clock choose the reference or the next reading?

**Use the schedule to interpret a reading.** On four cluster job classes with a synthetic rotating load, comparing each count with its scheduled stage raised timely detections of the right class and sign from 2,088 to 3,019. Direct lookup and ranking the phase agreed. Using the golden angle to choose *which class to read* instead of cycling through them cut detections to 1,867.

```sh
cargo run --locked --offline --release --example phase_read
```

This runs on generated counts. To reproduce the measured comparison, supply the four-column Google week explicitly:

```sh
trace=$(cargo run --locked --offline --example corpus -- sync "$PWD/target/replay" trace) &&
cargo run --locked --offline --release --example phase_read -- --trace "$trace/submits.tsv"
```

Pass `--episodes` among the example arguments to see each target’s class, sign, onset, duration and whether the observation ended before the change did. The [driver](../../../examples/phase_read.rs) prints the rule before the scores.

## What the receiver can see

At each minute boundary the receiver buys one count for one of four **named** channels, whether or not the read succeeds. A reply carries its source minute and stage. No retry buys back a missed minute. The opportunity clock advances through silence; a stale reply cannot replace a newer one. A scorer can inspect all four counters and the planted differences; the receiver has neither. Keeping four source registers up to date is work even if a receiver reads only one. The report counts that work separately from attempts and replies; these are not machine timings.

There is no measured workload phase. A synthetic four-stage source adds 24 jobs to the class named by the stage. That scheduled load is **normal**, not a target. A phase shift, jitter or drift can move it relative to wall time. Fit a median count per channel and stage, plus one deviation threshold per channel, on an initial prefix. All arms use the same signed threshold test. On the *same cyclic tape* only the reference changes: pooled, time-only, scrambled tag, aligned tag by rank, or aligned tag by plain indexing. In the *address* comparison all arms use the aligned table; only the choice of channel changes.

On the measured week, fit on the first 2,880 minutes and select the comparator on the next 1,440. Selection maximizes timely correct localizations, then minimizes false calls; the fixed tie order is printed. Hold out the rest in blocks of at most 32 minutes and replay at three rotations. These are repeated views, **not independent trials**. Policy phase and plant share the declared block origin; this is not a search over every relative alignment. Each policy has exactly one attempt per elapsed minute; the full recorder takes four and bypasses failed delivery.

Repeated views make the localization comparisons in [which choice paid](#which-choice-paid) **not convincing** as rates.

## Which choice paid?

A hit needs a sampled minute inside the planted episode, the correct channel and sign, and a reply no later than three minutes after onset. A missed read is not a zero count. Each false call is a nonzero report on an unchanged source channel-minute; the program gives both the number of complete unchanged source windows and the number actually observed. It reports the first matching sample’s onset error separately from the time to receive it. Offset error uses the first subsequent nonmatching reply on that channel, excludes censored ends and never crosses the next same-sign episode. A sum over no identified offsets is `0/0`, not zero error.

| Held-out source | Eligible signed episodes | Cyclic timely / false | Golden timely / false | Attempts per deployable arm |
|---|---:|---:|---:|---:|
| Cluster with scheduled load | 6,210 | 3,019 / 9,321 | 1,867 / 8,390 | 207,360 |

Golden needed strictly more timely hits with no more false calls or reads. **It failed against cyclic.** The largest loss was on deficits: 172 timely against 737. On the blind pulse it found none against 120. No deployable arm recovered a pulse whose only source minute was dropped, or a tail that never arrived.

## What absence means

A minute with zero events and a minute with one undelivered event both give an empty list. **Without a separate witness both are unknown.** A source-sealed count for that exact minute distinguishes confirmed zero from present-but-missing; the seal costs one additional count per query. A stale seal cannot certify this minute. Another pair of worlds adds one event only to an unread channel: the entire golden read transcript stays identical. Aggregate counts do not reveal a job identity even to the full recorder.

In the supplied-week comparison, only the job-count background is measured. Scheduled load, interventions, transport faults and rotations are synthetic.
