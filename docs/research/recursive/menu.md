# How should the governor measure spare capacity?

Measure delivered arrivals rather than fitting the spare counts to one workload. On steady variants of one week, proportions of the mean paid least in total; plastic powers of the RMS protected the worst stream better. When size changed, a shorter span recovered faster, but it did not protect every run. That ranking by total survived a generated holdout; it reversed on the unchanged recording alone.

The measured cases use the [prepared Google recording](../../README.md#replay-recordings).

```sh
cargo run --locked --offline --release --example flux -- --live-measured
```

These trials change only the offered spare capacities or the span used to measure them, not the [three shadow changes](live/kept.md#should-the-three-become-the-default). The reserve is not a guarantee of wait time.

## What a measured menu is

A measured menu keeps the five bands and replaces their counts. Each tick, every band's count becomes the nearest whole number to a fixed multiple of one measure of the arrivals the rule has been shown so far. Until the rule is shown an arrival, every count is 0.

A reading stamped `k` includes that tick's arrivals in its backlog, but reports the **previous** tick's arrival count. Its spare counts therefore use arrivals strictly before `k`. A shadow making a decision with a reading `d` ticks old uses the menu from that reading, not the newest menu in the replay. Until the first reading arrives it holds its size.

Two measures were tried. Both cover everything the rule has seen, so neither needs a window:

- **The mean**: arrivals a tick.
- **The root mean square**: the square root of the mean of the squared arrivals a tick. It equals the mean on a perfectly even stream and grows as the stream comes in bursts.

Three sets of five multiples were tried, each with 1 in the middle:

| Multiples | Each band's multiple of the measure |
|---|---|
| Built-in proportions | 0.47, 0.67, 1.00, 1.33, 1.60 |
| Whole powers of the plastic ratio | 0.57, 0.75, 1.00, 1.32, 1.75 |
| Whole powers of the golden ratio | 0.38, 0.62, 1.00, 1.62, 2.62 |

The built-in proportions divide [each spare count](governor-account.md#where-the-five-proportions-come-from) by the middle count, 15. The other ladders use ratios of nearby terms in the plastic or golden recurrence. Those ratios approximate the irrational powers; the table shows the multiples as printed, not exact equalities.

Round the **product** of the measure and its multiple to the nearest worker, with exact halves rounded up. Rounding the measure first can change the decision by a whole worker. The [implementation and tests](../../../examples/flux/live_rule.rs) use integer arithmetic. `cargo test --locked --offline --example flux measured_bands_round_the_final_product -- --ignored` checks the recorded bands; `cargo test --locked --offline --example flux rms_rounds_the_final_product` checks a constructed half-worker tie and the nearest values on either side.

### Keep a window for a later class grouping

`flux --regroup seal ARCHIVE [SOURCE]` writes a new file; `flux --regroup show ARCHIVE` reads it without the source. Pass these arguments after `cargo run --locked --offline --release --example flux --`. With no source path, capture reads `target/replay/trace/submits.tsv`: recorded job submissions, not an estimate of demand.

Each non-comment input line is one consecutive minute, with four nonnegative job counts in scheduling-class order 0, 1, 2, 3. Write four zeros for an observed idle minute. A window covers 240 minutes starting at input row zero; empty input, partial windows and malformed rows are refused. A file without timestamps cannot reveal a minute silently deleted and replaced by another.

Each window keeps four sums of squares and the six sums of products of simultaneous pairs (01, 02, 03, 12, 13, 23). `flux --regroup seal marginals ARCHIVE [SOURCE]` skips those products entirely. An absent product is not a measured zero. The archive stores the source label and window positions, not individual minutes or proof that the source was complete. These commands do not size a live pool.

For **sums** alone, keep the total and three labeled class counts; subtraction recovers the fourth. Counts `(1,0,1,0)` and `(0,1,1,0)` both total two, with one job in each pair of classes `(0,1)` and `(2,3)`. Regroup classes 0 and 2 and the answers differ: **2 versus 1**. A separately stored checksum can expose corruption; computing one from the damaged record alone cannot.

From the checkout root, use the [prepared Google week](../../README.md#replay-recordings) or set `TRACE_MINUTES` to another complete minutes file. Delete the working copy before the query, then audit against the original:

```sh
(
  set -e
  source=${TRACE_MINUTES:-target/replay/trace/submits.tsv}
  dir=$(mktemp -d)
  trap 'rm -rf -- "$dir"' 0
  flux() { cargo run --quiet --locked --offline --release --example flux -- "$@"; }
  cp "$source" "$dir/minutes.tsv"
  flux --regroup seal "$dir/arrivals" "$dir/minutes.tsv"
  rm "$dir/minutes.tsv"
  flux --regroup query "$dir/arrivals" 0 1 0
  flux --regroup audit "$dir/arrivals" "$source"
)
```

`query ARCHIVE WINDOW CLASS CLASS` uses only the archive. Window indices start at zero, and reversing the two classes gives the same result. Each of the five existing proportional rungs reports a reserve from the marginals, a reserve using the paired product, or why the reserve is unavailable. If the two bounds round to the same reserve, that rung does not need the product.

`audit ARCHIVE [SOURCE]` separately reads the original minutes (`target/replay/trace/submits.tsv` when `SOURCE` is omitted), adds the two class counts before squaring, and checks the sealed answers using the same rounding once. A complete Google seal checks **1,260** answers (42 windows × six pairs × five rungs). An unavailable or different answer fails the audit and names its window, pair and rung.

`flux --regroup cost [SOURCE]` compares ways to keep the same six late pair choices. Run the release build on the machine where the archive would be used. It checks every answer against the raw audit **before** timing. Each query sweep reopens the file once and asks for each window and pair’s five allowances. Compare the capture time plus the number of sweeps you expect times the sweep time. Retained bytes are priced separately. The one-pair control is cheaper to store but cannot answer a different pair.

The two Gram readers keep exactly the same file: the conditional reader saves no capture work or storage. The six pooled totals can be accumulated directly or derived while sealing a Gram record; both capture timings start at the minute source, so neither gets the Gram calculation for free. If a Gram archive is independently required, only conversion and the additional storage are incremental; the standalone capture comparison does not measure that case. Query times include opening and reading a warm local file. Reported payload bytes are bytes requested of the file API, not physical disk traffic or a network tariff.

### What if the report window changes after capture?

Run `cargo run --release --example flux -- --regroup ranges`. The replay fixes six cuts and class pairs before reading the prepared week. Each 60-minute block retains ten Gram entries. A query sums contributions for its selected pair from whole blocks; for a partial block it needs the actual minutes. Only minutes `[0,240)` survive separately. A missing span, changed source or schema, incompatible block boundary, or overflow is not a measured zero. Moving a burst from the first minute to the second preserves every Gram entry but changes a one-minute answer.

On the same six queries, the existing 240-minute archive answers two; 60-minute blocks plus the retained raw span answer five; scanning only that raw span answers four. Per-minute Gram prefixes answer all six by subtracting two endpoints but store ten `u128` words per tick. Each answer is checked against the original sum of pooled squares and rounded using the requested number of minutes, not the block size. The scoring copy of the week is not available to any reader after capture.

The replay prints bytes (actual archive file; logical encoded fields and metadata for the alternatives), build products, raw retention, and query work. For repeated queries on `[0,240)` alone, scanning wins on count products below 420 queries: 240 pooled squares per scan versus 100,800 products once for a week of Grams. This is not a wall-time crossover: copies, additions, reads, and storage have their own prices. Keep the original archive for its fixed windows; neither a new storage policy nor a worker commitment follows.

### Would a later peak alarm justify keeping a cross term?

After a 240-minute window expires, flag it if **any one minute** had more than a fixed number of combined class 0 and 1 submissions. This is different from sizing a reserve by pooled energy. Fix the cap at the lower median of the six window peaks on day one of the Google recording: **32 jobs/minute**. Score only days two through seven. All readers use the same completed windows, class pair, deadline (after sealing, without reopening the source), and at most 160 retained payload bytes per window, excluding common window and schema metadata.

Of the 36 held-out windows, 26 exceeded the cap. Keeping the two individual maxima (16 bytes) certifies 13 answers with no extra read: a maximum above 32 forces a hit and a sum at most 32 rules one out. The other 23 abstain; unknown is not no. One direct exceedance bit per window (one byte unpacked) certifies **36/36** with no errors. Adding that bit to mandatory marginal maxima also gives 36/36, not a better decision than the direct bit alone. A receipt for the wrong window or cap is unusable. No way to obtain that bit retroactively from expired minutes is assumed.

Even the full 160-byte Gram archive can be insufficient. In two 240-minute windows, let A start with `[0,6,12,18]`. B starts with `[0,12,18,6]` or `[12,0,6,18]`; all other counts are zero. Both windows have the same per-class totals, maxima, and entire sealed Gram record. But the combined peaks are **30 and 36**: opposite answers. Calibrated synchronous overlap is not a peak or an event ordering. Neither a cutover between metric definitions, a signed net flow, nor a missing readiness message supplies the missing observation.

**Decision:** for this predeclared alarm, retain the direct bit, not new cross terms. If individual maxima are already required, the extra acquisition is worthwhile only if resolving the 23 abstentions is worth more than computing the predicate on all 8,640 scored minutes and retaining 36 bits (36 bytes unpacked); decline on a tie. This is a one-week replay, not a production tariff or a way to change the threshold after expiry. Replay with `cargo test --locked --offline --example flux later_overload -- --include-ignored`.

### What if the alert range is chosen later?

The [retained-bin replay](peak-plot.md) compares peaks and means at matched storage. For a **count** threshold, a complete bucket total $S$ and an enforced integer cap $U$ per tick give a sharp range. If the query covers $h$ of the bucket’s $n$ ticks, its count $C$ satisfies

$$
\max(0,S-U(n-h))\le C\le\min(S,Uh).
$$

Fill the excluded ticks first for the lower bound and the included ticks first for the upper. Add the bounds across disjoint buckets; a whole bucket contributes exactly $S$. For two of four ticks with total 8 and cap 3, the range is $[2,6]$: at least two is certain, at least six is undecidable. Without a known cap a partial bucket ($0<h<n$) permits $[0,S]$. If the total is incomplete, even that upper bound can fail.

## What was run

Each stream runs for one week without a break, on parallel three-tick, queued and instant hosts at reading ages 0, 1, 4 and 16. Day one trains; days two to seven and the drain are billed: one per worker held and one per job still waiting at tick end. Jobs take one tick. The ten steady streams are the total, its four scheduling classes, one job in 4, 16 and 64, and every job counted twice or four times. They share a single [Google recording](replay.md#the-data). “Steady” means the scale stays fixed, not that arrivals do.

Each steady run is compared to the cheapest of ten fixed bands, pools sized once (1–256), and backlog bands with one spare count (0–160). The last arm holds the same starting band through training. Compare the sum of twelve service bills to the sum of twelve comparison bills, not a mean of percentages. A negative gap is possible: an online band can move, while each of these alternatives is fixed. Changing-size and generated tests add a fourth comparator: sum the cheapest spare-count bill on each day from separate whole-week runs. No policy actually ran that splice.

## What each stream paid

```sh
cargo run --locked --offline --release --example flux -- --live-sizes
```

The five built-in counts were fitted near the recorded total, 14.91 jobs/tick. With only fixed bands and once-sized pools as alternatives, the three-change rule is within 2.14% on the five streams from 3.73 to 14.91 jobs/tick, but misses by 388.91% and 174.64% at the smallest and largest. Add the spare-count sweep and even the 3.73-job stream misses by 12.81%. With four times the arrivals, the three changes made the bill **worse** than landed, 33,539,349 vs 32,024,312. Without an outside command none of these cases triggers the reset. The data do not give a supported load range.

### The count each stream wanted

Optimizing one backlog reserve across all twelve runs gave 0 spare workers at 0.12 jobs/tick, 5 at 3.73, 21 at 14.91 and 92 at 59.66. The rule could only choose between 7 and 24. At 59.66 the best band at 92 cost 12,430,831 versus 32,023,166 with 24. On threads at one job in 16, the three-change rule and landed both paid 36,648; holding two workers paid 18,470. All arms matched counts, combined hash and replay. The spare-count sweep suggests measuring the scale, not fitting another fixed reserve.

## Bills by stream

The opening `--live-measured` command prints seven menus: fixed counts and six measured ladders. Two separate choices won.

| Steady panel | Total bill | Largest stream gap |
|---|---:|---:|
| Built-in counts | 50,748,751 | 600.11% |
| Mean, built-in proportions | 25,549,146 | 49.42% |
| RMS, plastic powers | 25,771,466 | 3.79% |

### Why the two winners differ

Mean/proportions saves more overall but loses to fixed counts on one job in 64 (137,370 vs 129,609). RMS/plastic improves the sum on each stream. On class 3 (0.12 jobs/tick), the whole-week mean times even the largest multiple rounds to zero spares; the RMS (0.58 jobs/tick) can give a whole spare. The three mean ladders tie at 104,769; the RMS ladders pay 90,370, 90,316 and 90,958 versus 88,945 for the retrospective alternatives. On class 2 RMS/proportions beats its retrospective comparison, 968,275 vs 975,776. On the recorded total both reported winners save on six runs and lose on six relative to built-in counts.

### Does a set of multiples stand out?

The RMS ladders' worst stream gaps are 3.98% for built-in proportions, 3.79% for plastic powers and 4.67% for golden powers. None wins on every stream. No host sets a number here, but the multiples, the lookbacks and the clearing horizon remain built-in decisions.

### The worst single run

RMS/plastic still paid 21.52% extra at four times the recorded arrivals, instant starts and timely readings (800,194 vs 658,479). The best backlog-only band paid 799,766 there. The ten fixed bands can also size for arrivals due; these runs do not isolate the sizing-law cost. The worst single built-in run missed by 3,569.94%.

The parallel three-tick control on threads at one job in 16 compares built-in 36,648 with 15,055–15,195 for the measured menus, and 18,470 for holding two. Jobs, hashes, sizes and bills match replay; the measured menus started 260–291 workers, versus two with built-in counts. [`watching`](../../../examples/flux/live_rule.rs) selects its closure once: only a measured branch sums arrivals or retains a history. This is a work distinction, not a latency bound.

## Bills when the stream changes

```sh
cargo run --locked --offline --release --example flux -- --live-shifts
```

Apply a sixteenfold step up or down after three days, a doubling or halving every 42 hours, or a fourfold surge on day four, plus the unchanged recording. Carry fractional arrivals to the next tick. Measure the RMS from all delivered arrivals, from a fixed trailing window (1, 5, 15, 60, 240 or 1440 ticks), or from the elected lookback; the latter elects by **bill**, not by accuracy of the arrival measure. Day-length controls vary the measure (mean) and proportions (plastic powers). A finite window uses a running sum of squares and one saved prefix per tick of history; an all-history menu needs no prefix buffer.

| Menu | Bill across 72 runs | Gap to hindsight |
|---|---:|---:|
| Built-in | 56,371,436 | +100.78% |
| RMS, all history | 35,775,717 | +27.42% |
| RMS, last day | 31,493,799 | +12.17% |
| RMS, last 240 ticks | 29,624,183 | +5.51% |

On the first day after the step down, gaps to each day's best count are 478.77%, 463.29%, 106.03% and 27.28% at all history, one day, 240 and 60 ticks, respectively. On days five through seven the all-history gaps stay between 247.90% and 292.26%; the day-long measure recovers to within 9.42%. On the busy day the best reported span still pays 19.81% extra; the next day, the one-hour measure pays just 1.35% extra while the day-long one pays 47.53%. Shorten all the way to one tick and the total gap rises to 116.93%, worse than built-in; even 240 ticks is worse than all history on the unchanged control.

Last-day measurement helps but cannot anticipate the jump. The 240-tick span was picked **after** the replay; it misses by 26.16% on the worst single run. The three preselected spans (all history, one day, elected lookback) do not stay close on the busy day. The threaded step-up case matched replay and instead favored 60 ticks (610,058 vs 618,620 at a day, 621,761 at 240, and 786,429 built-in). Other shift sizes, repeated changes and off-hour changes were not tested.

## Do hour-scale spans transfer to steady streams?

```sh
cargo run --locked --offline --release --example flux -- --steady-spans
```

Without the daily hindsight splice, 240 delivered ticks yielded a lower total on these steady runs than the matching all-history RMS ladder, but a worse largest stream gap: 25,699,024 and 6.75% for built-in proportions; 25,770,764 and 9.15% for plastic powers. None of the six shorter spans matched its own ladder's all-history worst stream gap. On class 3 the plastic gap climbs 1.54% → 9.15% → 15.93% across all history, 240 and 60 ticks; on one job in 64 it is 0.49% → 0.46% → 0.78%. A low mean does not tell the governor to shorten its memory.

## What carried over

```sh
cargo run --locked --offline --release --example flux -- --generated-streams
```

Twelve seven-day fixtures cross three rates (8 forever, 2→32, 32→2 after three days) with four laws: exactly $r$ per tick, count the ones in the top $2r$ bits of a SplitMix64 word, one draw in sixteen releasing $16r$, and $r/2$ for half a day then $3r/2$. The stochastic fixtures share draws across the rate profiles, seed 1. No count comes from the recording; it is loaded separately for comparison. This is a held-out arrival law, not another deployment.

| Menu | Total bill | Largest gap on a stream | Worst single run |
|---|---:|---:|---:|
| Built-in | 65,141,624 | 89.44% | 205.01% |
| RMS, all history | 52,122,115 | 71.75% | 174.65% |
| RMS, last day | 46,894,655 | 45.12% | 84.76% |
| RMS, last 240 ticks | 46,031,441 | 36.30% | 96.58% |

The 240-tick span wins on total and worst stream, but the last day protects the worst single run better. It also wins on the daily rhythm stepping up (13.82% vs 20.21% extra); on even steady arrivals, all three measured spans tie at 6.21% extra. The order by total matches the six changing-size streams. On the unchanged recorded week alone the order reverses: built-in 2,973,867 versus 2,995,059 for 240 ticks. No ranking here establishes a generally optimal span.

For the separate choices of [how long to remember bills](live/kept.md#shorten-arrival-memory-not-the-bill-record) and [whether to rank whole governors](live/kept.md#should-one-governor-rank-whole-governors), keep the simpler rules on these comparisons.
