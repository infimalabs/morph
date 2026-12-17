# When is it worth sending an update?

Two callers ask this question. In [notice](notice.md) an update replaces a receiver's model of arriving jobs. In the project's own tour it delivers completed checks to a reader. **Share the decision about when to send. Don't share a type for what was observed or a method that actually sends it.** A failed check must reach the reader even when the cheapest recommendation is to wait.

## The part both callers use

The [trial module](../../../examples/revision/trial.rs) is private to the Rust examples. No dependencies, kernel changes or public library API. Its small piece of memory is the existing [reflected balance](../../../examples/revision/balance.rs): `observe(delta: i128)` adds settled loss, flooring the result at zero; `committed()` clears it. For example, with a price of 8, settled losses `5, -2, 5` leave balances `5, 3, 8`. Only the last recommends sending. Reading the recommendation twice does not send twice or erase what was owed.

| Interface (Rust, receivers abbreviated) | Contract and cost |
|---|---|
| `Schedule::{Hold, Every(NonZeroUsize), Priced}`; `due(self, boundary: usize, debt: &Balance, price: u128) -> bool` | One predicate, no allocation. Hold never asks; Every asks at a multiple of its interval; Priced asks when debt reaches price. The host defines a tick, supplies the price in the debt's units and decides whether it can act. No clock, payload, or permission in the rule. No tuning number for Hold or Priced; the fixed rival needs one positive width. |
| `bill(loss: u128, sends: usize, price: u128) -> u128` | After service, add `loss + sends × price` in one unit. Constant work and space; rejects overflow instead of wrapping. Zero tuning numbers. It does not choose a price or convert delayed figures into bits, worker-minutes or money. |
| `compare(prices: &[u64], widths: impl Clone + Iterator<Item=NonZeroUsize>, unit: &str, quanta_per_unit: NonZeroU128, caller_settings: usize, run: impl FnMut(u64, Schedule) -> u128)` | After a trial, report each price, the priced bill, hold, the cheapest fixed alternative and the signed gap. For each price run hold, priced and each width on fresh host state. Hold wins fixed ties, then the first listed width. Exact integer comparisons; conversion to display units and rounding happen afterwards. Constant scoring state; host simulation and printing are extra. Zero fitted numbers: units, scale, test cases and the number of settings the user had to pick are declarations, not learned settings. |

**The two clocks are different.** The model host decides *before* each minute after the first, using only prior bills: observed job-code length minus the length under the fresh model, in $2^{-32}$ bits. The tour asks *after* a verdict: each previously undelivered figure aged one verdict, but newly checked figures have not aged yet. The paid unit is one figure delayed for one verdict. Failure and shutdown force a flush; only successful delivery clears the tour buffer. The decision needs one integer balance, but the tour still stores the undelivered text. Neither caller has a proved time deadline.

**What stayed local:** No general `Reading` or surprise field: the tour doesn't predict a probability for a verdict, whereas the model prices a job by its probability. No staffing `Grant` or universal governor: the parent in [continuous service](soaked.md) can limit headcount, not waive a tour failure. No five-component bill: neither notice host buys workers. No shared live shadow bank: the model must carry different receiver states; the tour can record real outcomes once and replay only delivery. The scorer shares the comparison, not a fiction that an untaken action was observed. No transport interface: one host copies a split; the other flushes bytes and can fail.

## What the runs showed

```sh
cargo run --locked --offline --release --example notice -- --price-grid
cargo run --locked --offline --release --example tour -- --price-grid
```

The new model study is 12 lines (`notice::price_grid`, declaration through closing brace). It fits the host once, supplies the cases and calls the real policy. No handwritten minima, totals, gap or output rows. The original `print_stream` spends 50 lines from `let each` through the best-gap comparison; it also reports once-only and shuffled controls, so this is a comparison of authoring effort, not equal functionality. With zero caller-selected numbers, the model's worst gap was **+119.71 bits at 256 bits per notice**, relative to the best of holding and that study's doubling intervals. Holding alone cost 300,662 bits at every price. Choosing a winner after seeing the week does not make it a forecast.

At price 8, sending 70 immediate notices costs 560. If 22 notices suffice and waiting incurs 262 figure-ticks, the same accounting gives `22 × 8 + 262 = 438`. This prices the stated counts, not execution time or general batching performance.
