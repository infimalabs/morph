# Starting full and stepping down

With `trace`, `helios` and `nasa` [prepared and linked](../../../README.md#replay-recordings), run `cargo run --quiet --locked --offline --release --example flux -- --full-grid` from the checkout root. A sliding lookback forgets; a rung not chosen today may be useful tomorrow. Its removal is a policy whose bill is measured, not an exact collapse.

## Frozen recipe

- Use the next Saturday-start week, **August 12–18, 1995** (fixed UTC−04:00, end exclusive August 19 00:00). Apply the [same NASA archive, redistribution statement and timestamp reduction](august.md#the-august-interval). Record every minute including zeros, counting only access lines in that window. Do not impute an outage as idle load: the known August 1–3 shutdown is outside the panel. Report the archive and normalized counts digests, request count and longest zero run. No August 12–31 input is used to set these rules.
- Day one acts at 15. Once that day is complete, let the candidate dictionary be zero followed by distinct nearest-integer powers of the positive plastic station (forward kernel charge +1), starting at power zero, stopping at the first rounded value at least the measured peak. Half rounds up; an all-idle first day yields only zero. The maximum reserve stops moving once scoring starts.
- Reconstruct the initial candidate and lookback shadow histories from day one, charging every replayed step as discovery. All candidates are available for day two. At each following midnight retain the union of the indices used by **any of the six rule shadows** during the day just completed plus their immediate neighbours in the original dictionary. A previously inactive neighbour catches up from its last update, charged as discovery. Inactive shadows stop computing, but their old states and prefixes stay in memory. The six lookback shadows remain live. Choose the smaller reserve on a station tie and the shorter lookback on a window tie. No new decisions in queue drain.
- Compare this policy to the entire dictionary kept live and an evenly spaced integer dictionary of the same size and global endpoints. Uniform follows the structured policy's completed-day live **indices**, not its own winners. Thus dictionary reach, daily active counts and shadow-update counts match. Interior values, and hence the numerical *live* endpoints after pruning, may differ; the report prints both. This is a conditional placement control with its schedule supplied, not a claim that a standalone uniform selector could discover that schedule at no cost.
- Also score the frozen cubic build-up, original five-station lookback, single fixed reserve selected on July 1–7, and 0–96 lookback and daily policies. Every arm sees identical arrivals and the same 16 delay/price conditions. Use the existing two-minute clearing model, score from day two through each arm’s drain, no final retirement. Compare aggregate service bills plus **0.01 per online or discovery shadow step**, not CPU time. For each comparison report the service regret, work saved and nonnegative price where the verdict ties, or its sign if no such price exists.
- The promotion margin is zero. Require strictly lower charged totals on August than cubic build-up, schedule-matched uniform, five-station lookback and fixed July. On Google and Helios require charged totals no higher than five-station lookback. Any failure keeps the five stations. Keep losses and the previous July and August 5–11 receipts irrespective of this verdict.

## Confirmation

The archive's compressed and decompressed SHA-256 digests matched the [August provenance](august.md#provenance). The normalized `12-18.tsv` has SHA-256 `247030bfdd87b0aa9d019cfcb940bdfe6e23a6d0a7cb80413510f72e89935e3c`: 365,163 requests in 10,080 consecutive minutes; the longest run with no recorded requests was 32 minutes.

| August policy | Service bill | Online steps | Discovery steps | Charged total |
|---|---:|---:|---:|---:|
| Full grid, then step down | 8,332,084 | 3,101,396 | 587,520 | 8,368,973.16 |
| Full grid, never prune | 8,332,373 | 3,179,152 | 529,920 | 8,369,463.72 |
| Uniform, matched live indices | 8,311,406 | 3,101,396 | 587,520 | 8,348,295.16 |
| Cubic build-up | 8,306,894 | 2,481,534 | 11,251,929 | 8,444,228.63 |
| Five original stations | 11,753,057 | 1,773,904 | 0 | 11,770,796.04 |
| Fixed July reserve 76 | 11,000,808 | 0 | 0 | 11,000,808.00 |
| Wide lookback | 8,319,112 | 16,610,192 | 0 | 8,485,213.92 |
| Wide daily | 9,381,828 | 13,409,280 | 0 | 9,515,920.80 |

**Keep stock.** Stepping down saved 20,156 net updates and 289 service units against never pruning on this week. Against building up, it spent 25,190 more service units but saved 10,044,547 updates; the two tie at a work price of `25190/10044547`. Neither result selects plastic spacing: with the same index schedule and work, uniform cost 20,678 less. Google also failed the non-regression bar (charged 3,852,726.44 against 3,824,682.04); Helios passed (404,636.04 against 1,116,170.04). These are modeled bills, not CPU measurements or evidence that a retired state is exactly recoverable for free.
