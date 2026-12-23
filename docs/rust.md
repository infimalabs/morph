# Run a Morph decision from Rust

**What changed?** Start with direct code if it answers the question. Keep a record only if it answers a later question more cheaply or preserves information the next decision needs. The table chooses the smallest operation; follow its source link for the API contract and its example for a runnable comparison. All imports start at `morph::`; only the [command comparison](#standard-library-client) needs Morph's `std` feature.

| Decision | Smallest operation → what to keep | When to rebuild or withhold | Run |
| --- | --- | --- | --- |
| Has a different offer won? | Compare two scores directly. For repeated prices, [`price::select`](../src/price.rs) gives the winning interval and tie rule. | Outside it, rerank. A changed rival, order or eligibility invalidates support; a missing eligible quote refuses the ranking. | [Core test](#core-client) `price_boundary` |
| Does exactly one candidate fit this limit? | Scan exact closed bands once, or save [`search::CapSummary`](../src/search/cap.rs) to retry different caps. It distinguishes one possible slot from one guaranteed fit and returns two witnesses to ambiguity. | Withhold on missing readings. Rebuild on changed bands, calibration, identity or order. A possible slot needs a separate existence promise before it identifies anything. | [Cap eligibility](#cap-eligibility) |
| Which adjacent jobs fit together? | [`partition::ordered::minimize`](../src/partition/ordered.rs) for one bill; `by_count` keeps best cuts by exact count for a new cap or common fee. | Rebuild on new order, legality or base costs. Unknown spans aren't free. Bind issued cuts to the exact input. | [Core test](#core-client) `grouping` |
| How many jobs remain under equal service? Would a growing job clear its threshold in a shared pool? | Scan once, or reuse [`clip::Lengths`](../src/clip.rs) with sorted lengths and one `u128` per job. | Rebuild for a new batch. Withhold if possible horizons disagree or the growing job’s original length is unverified. A forecast isn't a release. | [Service horizon](#service-horizon) |
| Did a newly chosen combination of two channels cross a limit? | For a known direction, sum squared dot products directly. Use [`moment::Gram`](../src/moment.rs) to keep three sums when the direction can change after the pairs expire. | Reuse on changed coefficients or limit; withhold on missing pairs, stale binding or overflow. Revalidate or recapture after a change of calibration, frame, units or clock. | [Paired projection](#paired-projection) |
| How large were the steps, or which turn fits better? | Scan adjacent pairs once for a fixed comparison. [`moment::Transitions`](../src/moment.rs) keeps projected step energy, peak, signed sweep and both boundary samples for joins and later queries. | Verify order, window and calibration. A different origin or known drift needs the corresponding correction; an unresolved tie or peak cap may need the original rows. | [Ordered steps and turns](#paired-projection) |
| Can I start more work? | Enumerate a few offers directly. For one menu, pass only eligible offers that fit verified headroom to [`menu::single`](../src/menu.rs), keeping `None` slots. Use `menu::Table` to choose one joint plan under a shared ceiling. | Withhold if current live spend is unverified; drain if it exceeds the ceiling. Rebuild changed offers before pruning. Include wait only if legal. A quote doesn't release work. | [Admission](#admission) |
| Can I skip failed candidates? | Index or `find` for a cheap scan. Save [`search::Cursor`](../src/search.rs) position and gaps with scope and order. | Transfer only a prefix with the same ordered identities and still-valid definitive rejections. A gap is not a rejection. Revalidate a match before acting. | [Core test](#core-client) `search` |
| Can I keep a binary search cut after repricing? | For equally likely ordered targets and fixed answer prices, [`search::joint_cut`](../src/search/cut.rs) gives every optimal left count and the worst bill. Keep a prepared count in that interval. | Withhold without a quote. Keep truthful answers only for unchanged ordered identities. Reprice each reached size: an optimal root can hide a worse child. | [Core test](#core-client) `priced_search` |
| Can one share fit all the supplied search sizes? | Intersect share bounds directly, or combine `joint_cut` and an anchored [`line` witness](../src/line.rs) for a half-position tolerance. | Rebuild on changed order, tariffs, model or sizes. A failed fit need not invalidate any prepared cut or change either bill. | [One share](#one-share-for-many-cuts) |
| Which next count respects a jerk limit? | For one exact candidate, take a widened third difference directly. For changed limits or uncertain observations, [`motion::Jerk`](../src/motion.rs) keeps the two attained extremes and gives every compliant legal count. | Withhold on missing or irregular samples, or if no legal count fits. To advance, keep the three verified samples and shift only after observing the next count. | [Sampled jerk](#sampled-jerk) |
| Who gets the next unit after a restart? | Restore exact bits and call [`Credit::grant`](../src/credit.rs). If the bits are gone, ordered one-unit receipts can bound the possible words. | Require a complete verified prefix for the same pair, units and epoch. Withhold if the possible words disagree or no word fits. | [Credit after a restart](#credit-after-a-restart) |
| Who gets the next turn after a correction? | [`credit::reserve`](../src/credit.rs) then `settle` if settlement precedes the next pick; `credit::Reservations` if picks overlap open turns. | Bind ordered roster, units and tickets. Save header, slots and balances together. Zero width still ranks on credit; explicit suspension excludes a pick, not an old bill. | [Core test](#core-client) `settle` |
| Can I open a repacked record? | For the same source and units use [`partition::Partition`](../src/partition.rs) with an exact rank, `RankSpan` with an interval. | Equal length doesn't establish identity. If split, seek evidence; even a common cell needn't give an exact offset. Check access separately. | [Core test](#core-client) `address` |
| Should I buy one more answer? | Use a trusted answer directly. [`paid_read::price_read`](../src/paid_read.rs) quotes once; `prepare_read` saves a reply map to reprice an unissued read. `ReadMenu` compares channels. | Rebuild an unissued plan if the model changes. After a verified reply, if only legal actions shrink, compare surviving losses in that reply's row. Without a verified reply or permitted action, withhold. | [Paid-read test](#paid-read) |
| Can I continue under new commands? | Look up a verified current row. Otherwise keep the issuing table and class; use [`machine::Machine::migrate`](../src/machine.rs) or `carry` all possible openings. | Verify a complete ordered effect prefix through the decision point, not just individual receipts. On a split, don't guess the start or execute the diagnostic word. Require agreement for the proposed step. | [Command run](#standard-library-client) |

These operations don't grant authority. Verify identity, freshness, permission and delivery independently. A required clearance isn't an optional purchase. To compare with direct code after an unexpected change, give both routes the same choices, deadline and prices; charge for readings, switching and rebuilding. The [checkout comparisons](../README.md#full-source-checkout) explore cases beyond these client fixtures.

## Run either client

Use Rust and Cargo 1.97.1 or newer. [Verify the Morph source and target features](../README.md#try-it) first. No registry dependency or experimental feature is needed.

For a disposable application, set `ROOT` to the absolute path to your trusted source: unpack the `.crate` with `tar -xf`, or use the matching checkout. Set `CLIENT=budget-caller` for the core comparisons or `CLIENT=machine-caller` for commands. From **outside any workspace**, run:

```sh
cargo new --offline --vcs none --edition 2024 --bin "$CLIENT"
cd "$CLIENT"
cp -R "$ROOT/docs/clients/$CLIENT/." .
cargo add --offline --path "$ROOT" --no-default-features
cargo tree --locked --offline -e normal --format '{p} features=[{f}]'
```

For `machine-caller`, append `--features std` to `cargo add`. Check the resolved path and expect no Morph features for `budget-caller`, only `std` for `machine-caller`. Keep the [license](../LICENSE).

If your application already has a verified dependency, do not replace it with a path dependency to run a comparison. See the [paid-read route](#paid-read) for a test you can add without changing the manifest or lock.

## Core client

The [named tests](clients/budget-caller/src/decisions.rs) use a `no_std` library. Run the case named in the table; for example:

```sh
cargo test --locked --offline --lib decisions::search -- --exact
```

Run `decisions::price_boundary`, `decisions::grouping`, `decisions::settle` or `decisions::address` in the same way. The fixtures compare against direct choices and keep approved search and reservation state separately: matching shape does not authenticate a saved cursor or book.

### Credit after a restart

In `budget-caller`, run `cargo test --locked --offline --lib decisions::grant_after_lost_credit -- --exact`.
Three \(3/8\) offers paying `BBA`, `BAB` or `ABB` have equal totals.
Without the saved word, the next \(3/8\) offer pays B, cannot be decided,
or pays A, respectively. The [interval proof](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/grant.md#can-receipts-decide-one-more-grant-without-the-saved-bits)
on `HEAD` explains the fallback. The packaged replay checks both sides of
the cuts using forward grants; no forecast is a receipt or permission to act.

### Service horizon

In `budget-caller`, run `cargo test --locked --offline --lib decisions::service -- --exact` to compare a direct scan with a prepared view of the [two batches in the README](../README.md#same-work-done-how-many-jobs-still-need-service). Try horizons 2, 3 and 1 from the same start. For `[1, 2, 9]` that leaves one, one and two jobs active. Reusing the leftovers `[0, 0, 7]` from horizon 2 would answer a different question: who needs more than **one additional** unit?

The scan uses constant space. Preparing the view needs sorted input and one pass to write the sums; each new horizon takes at most two binary searches. In a matching checkout, the [viewer comparison](https://github.com/infimalabs/morph/blob/HEAD/viz/docs/views.md#service-horizon) shows the same batches and lets you vary the possible lengths. That link follows `HEAD`.

If only the [reading](../src/clip.rs) survives, its left slope at 2 still gives the count at 1. Farther back, `[0, 2, 4]` and `[1, 1, 4]` give identical readings at 3. At 1 either batch fits two service slots, but only the second fits one. The same test checks the exact range of possible counts against direct scans.

**What if one job grows and service comes from a shared pool?** Start the same batches afresh. Add five units to job A, originally the first job. Spend five divisible units on the longest remaining jobs, splitting service equally at ties, with no further arrivals. Does A get **more than one**? In `[1, 2, 9]`, bringing 9 down to 6 costs three; A shares the last two and gets exactly one. In `[1, 3, 8]` it shares the last three and gets `3/2`. This is a host policy, not a parallel cap, proportional split or whole-unit grant.

Use nonnegative integer inputs in the same units. Let $S$ be the original total, $T$ the growth of A and $B$ the pool, with $0 < B \le S+T$. A cannot get more than $c$ if $c \ge B$ or $c \ge L_A+T$, where $L_A$ is its original length. Otherwise, A has received exactly $c$ when the longest jobs reach height $h=L_A+T-c$. For one query, scan the updated lengths and sum their excess above $h$. A gets more than $c$ exactly when that sum is **less than** $B$.

For repeated queries, `decisions::service` uses the **original** prepared view. Read $S$ once at `u64::MAX`. The original excess is $S$ minus `lengths.read(h).total()` (zero excess if $h$ exceeds `u64::MAX`). A’s contribution changes from $\max(c-T,0)$ to $c$, so add $\min(c,T)$ to that excess before comparing. Widen before arithmetic and withhold on overflow or an invalid pool.

Keep A’s verified original length with its identity: swapping the first two labels in `[1, 2, 9]` preserves every horizon reading but now A gets `3/2`. Withhold without that binding. Rebuild for a new batch; the correction covers just one change from the original, not successive edits.

### Paired projection

Run `cargo test --locked --offline --test paired_projection` in `budget-caller`. Capture the expected synchronized pairs, returning an error for each invalid or missing item; keep the window binding with the summary. `Gram::project(u, v)` gives an unnormalized squared bill $S$, not a threshold decision. For a nonzero direction and a normalized threshold $p/q$ with $q>0$, compare $qS>p(u^2+v^2)$ in checked arithmetic. Equality does not cross the limit. A changed threshold or direction needs no new samples.

For one known direction, read $2n$ input scalars once and keep one sum. For absolute energy in later directions, keep three sums from the same $2n$ reads; rescoring the raw pairs keeps $2n$ scalars and reads them again per query. To [rank normalized directions without measuring absolute energy](proofs/alignment.md#choose-between-normalized-probes), save two contrasts and the same verified window binding before the rows expire. Compare with checked arithmetic; if both directions are already known, fold their signed gap directly. The savings are in logical sums, not a promise about bit width or elapsed time.

Before [dropping one sample](proofs/alignment.md#can-one-sample-be-removed), check whether **every** linear direction keeps enough of its original energy. Keep the raw Gram and the verified marked occurrence. Using the sample mean also needs the count and both channel sums; decide whether to keep that mean or refit it. For a known probe, compare its two bills directly.

The archive also compares unit-tick planar acceleration tracks with equal individual energies but sampled jerk bills 5 and 1 at the same step. This is not a bound between ticks, and a window total does not recover the actual peak or its time. See [SENSE.ALIGN](atlas/sense.md#sensealign--what-two-records-share).

A saved raw Gram can [clear some caps on the sum of squared edge sweeps](proofs/alignment.md#a-cap-on-the-squared-sweep-bill) without an ordered capture, for an open trace at verified unit ticks about a fixed origin. If the first channel is the zero-based tick index, a saved ordered block can tighten the bounds in either direction. If still undecided, use a verified exact bill, scan the original rows if available, or withhold.

For exact projected step energy, squared step peak, or open signed sweep, capture [`moment::Transitions`](../src/moment.rs) on verified ordered rows. It keeps the Gram of adjacent differences, the peak and signed sweep, and both boundary samples. `endpoints()` reads those pairs without keeping a second copy; it doesn't give a count or verify the binding. A singleton and a closed path can both have equal endpoints. Join only consecutive, nonoverlapping blocks with the same trace, clock, units, calibration, frame and origin. Verify those bindings again before using the summary.

The test joins two blocks after comparing with a direct scan: the same four pairs in two orders give change totals 58 and 22 and squared peaks 20 and 18, so only the second stays within 19. The original order fits a +90° step better than −90° about the calibrated origin; its reverse fits −90° better at the same peak. The [seam and signed-fit proof](proofs/alignment.md#ordered-steps-and-signed-fit) also shows how known drift updates projected step energy from signed displacement and step count. With the full displacement and both components’ total step energy, some peak caps can be certified without recovering the exact peak. For a single known question, scan the adjacent pairs once with only the preceding pair and the needed accumulator; retain the wider summary only for later projections or joins.

For a verified open word in three modes, [price directed switches](proofs/alignment.md#reprice-directed-switches) from ordered steps already saved. A uniform hold fee also needs the row count; different hold fees need the mode visit counts. Directly fold known fees or keep just the counts for a planned late menu.

For a running position sum, add each sample directly while the rows are live. After expiry, [timed sweeps](proofs/alignment.md#recover-a-running-sum-from-a-timed-sweep) can restore the sum from verified opening memory. With that same opening memory, a verified tick count and only an untimed `Transitions` record, try bounding both signs before buying another reading. The `timed_sums` replay uses those signs for one already permitted box move, not a restart. Withhold unless both bounds exclude zero.

Can the measurement error [reverse the preferred turn](proofs/alignment.md#can-sample-error-change-the-preferred-turn)? `bounded_sample_errors_can_reverse_a_turn` checks independent coordinate errors. Reusing the first sample to close a square can certify a turn even when a fresh endpoint with the same displayed coordinates permits either sign.

For a verified three-row open capture, a
[middle-sample threshold](proofs/alignment.md#a-later-threshold-on-the-middle-sample)
can still be answered after expiry if all compatible middles agree.
If the middle pair is available, read it directly.

For one known lag, compare shifted samples directly, or sum squared differences for the distance. If only [closed cyclic lag sweeps](proofs/alignment.md#does-a-saved-sweep-settle-a-later-sampled-repeat) survive, three reads can rule out a repeat; one verified whole-cycle bit resolves the odd-lag tie on an even cycle. The [archived replay](clients/budget-caller/tests/paired_projection/cyclic.rs) checks this against the samples. The bit does not replace an odd-lag distance for an unresolved distance cap. An open sweep is not a closed reading, and a sampled repeat is not a clock.

On a verified ring, the [closed sweep](proofs/alignment.md#would-a-transfer-around-a-ring-lower-squared-load) ranks two opposite transfers. If you need a strict improvement over doing nothing, skip both at zero sweep. Otherwise try the saved step energy and, if the same ring’s raw Gram survives, the axis and mixed products. If still undecided, sum the squared differences at lag two on the original frozen signal or withhold. This is one transfer, not two.

For [two prescribed transfers with recomputation](proofs/alignment.md#compare-two-prescribed-transfers), rehearse both on the original ring to compare the final bill and any prefix cap separately. Equal bills do not establish equal terminal loads. For that check, use the live rows or, on a verified binary squared signal, two saved closed sweeps. The [core-only replay](clients/budget-caller/tests/paired_projection/two_transfers.rs) checks the alternatives without authorizing a move.

In the matching checkout, [change the direction in Stream](https://github.com/infimalabs/morph/blob/HEAD/viz/docs/views.md#change-the-direction-after-capture) on the same captured rows. The link follows `HEAD`.

### Sampled jerk

Run `cargo test --locked --offline --lib decisions::sampled_jerk -- --exact` in `budget-caller`. At prices `2:3`, two verified histories allow different zero-jerk first cuts for the same eight ordered targets. At `1:1` one history has no compliant optimal cut; a quote doesn't override the constraint. The fixture also retries a raised service floor and withholds on a missing tick. Its fixed comparison holds the cut at four; it isn't an optimum over future moves.

A one-off exact check needs three prior counts and the candidate, and no prepared state. Both routes pay for obtaining and checking the same observations, in one frame, in the same units, at equal tick intervals. Reusing the two extremes avoids reprocessing those bands when only legal counts or the cap change. Keep the sample window to advance: histories with the same answer now can diverge after the same verified next sample. Neither route predicts the next legal interval nor minimizes future jerk.

**Positions across zero.** For an `i64` axis, add the same $B=2^{63}$ in `i128` to both endpoints of every observation band, the proposed position and both legal endpoints. The results fit `u64`. Subtract $B$ in `i128` from each returned legal position before converting back to `i64`. Leave the cap and `worst` magnitude unchanged: the center $c=x_0-3x_1+3x_2$ shifts by $(1-3+3)B=B$, so the third difference $x_3-c$ does not change. Rebasing each sample separately can change it. The test compares the translated bounds with direct signed differences.

In a matching checkout, replay **Credit → Search cut after repricing → Check sampled jerk**. The [viewer instructions](https://github.com/infimalabs/morph/blob/HEAD/viz/docs/views.md#search-cut-after-repricing) follow `HEAD`, which may differ from the archive.

### One share for many cuts

Run `cargo test --locked --offline --test search_horizon a_common_cut_table_outlives_its_share -- --exact` in `budget-caller`. For each supplied size $n$, `joint_cut` gives a contiguous interval of jointly optimal integer cuts $[L,U]$. Their closed half-position neighborhoods touch, so one share $q$ fits exactly when the line of slope $2q$ meets $[2L-1,2U+1]$ at each $n$ **and** passes through $(0,0)$. The cut intervals restrict $q$ to $[0,1]$. Check the chart's `i32` bounds before converting; the fixture only needs sizes 2 through 21.

At `50:100` the share $13/21$ fits. At `51:100` the share $19/32$ fits through 20, but the returned three-row certificate excludes every anchored line through 21. Even so, the same size-indexed cuts are jointly optimal at both fixed quotes. The bounds $25/42\le q\le19/32$ show why the share fails, not why a quote would pay. Dropping the origin gives a free intercept; dropping the half-position padding tests continuous overlap, not exact integer cuts.

Both routes compute one cut interval per supplied size. To answer once, stream the two active share bounds and their source rows with integer cross-products, saving constant space. If the rows are already needed for inspection, `through_bands` and `excluding_triple` each take a linear pass and constant extra space on this anchored input. Keeping the rows takes one band per size; neither route constructs a tree. A one-size repricing needs only `joint_cut`. These are fixed-price comparisons, not a strategy for prices changing between answers.

### Cap eligibility

Run `cargo test --locked --offline --test eligibility` in `budget-caller`. The same summary for `[2,5]` and `[4,6]` reports no fit at 1, a possible first slot at 2 or 3, and two possible slots at 4. No cap guarantees only the first. Tighten its upper bound to 3 and rebuild: cap 3 now guarantees exactly one. For exact closed bands the first lower endpoint starts the possible interval, the first upper endpoint starts the guaranteed interval, and the second lower endpoint (if any) ends both. See the [two-extrema proof](../src/search/cap.rs).

The joint-reading case intersects both readings against the **same** latent value before finding each law's first feasible integer error. Two scalar fits need not give a joint fit, and guaranteed fit of a feasibility threshold does not make that law true.

For motion, if the host has validated a common frame and endpoint error bounds $e_1,e_2$, a measured distance $d$ encloses the true distance in $[\max(0,d-e_1-e_2),d+e_1+e_2]$ by the triangle inequality. Form the bounds without overflow in wide exact units. A motion model and complete candidate set are still needed for label identity. Local ambiguity need not imply global ambiguity: from 0 and 3 to −2 and 1 at cap 2, nearest takes 1 from 0, but the only bijection reserves 1 for 3.

#### Which way did a folded path start?

On a unit-speed track reflecting at 0 and 4, the host fixes the track and reference, verifies exact endpoints, and supplies a travel bound and a calibrated closed clock interval in distance units. This recipe assumes an integer entry \(0<e<4\). Unfolding successive copies of the track puts exit 2 at \(8k\pm2\). For travel at most 9, enumerate **all** these lifts in \([e-9,e+9]\). A lift \(\ell\) took distance \(|\ell-e|\) and started in the direction of \(\ell-e\); zero travel has no direction. Report a unique direction from one surviving lift only when a true path is known to be in the supplied set and interval. No fit contradicts that promise; an absent or invalid reading cannot narrow the set.

At a reflecting endpoint, lifts on opposite sides of the entry can describe the same physical start: from 0, lifts −2 and 2 both start toward 1; from 4, lifts 2 and 6 both start toward 3.

From entry 2, even an exact distance of 8 leaves opposite lifts −6 and 10. From entry 3, the same five lifts −6, −2, 2, 6 and 10 have distances 9, 5, 1, 3 and 7. \([7,9]\) is ambiguous, \([7,8]\) keeps only 10, \([8,9]\) keeps only −6, and \([8,8]\) fits none. An upper cap of 8 is not the two-sided interval \([7,8]\); it still includes the shorter lifts, including 6.

For one interval, scan the distances directly. For repeated half-widths $w$ around a fixed center $c$, with both $c$ and $w$ in multiples of a half unit, prepare [`CapSummary`](../src/search/cap.rs) on point bands $(r,r)$, with $r=\bigl|2\,|\ell-e|-2c\bigr|$, then query at $2w$. Doubling keeps the calculation in exact integers. The replay widens a saved center of 7.5 from width 0.5 to 1.5, changing one fit to two without rescanning. Moving the center to 8.5 at width 0.5 instead changes which direction fits; rebuild for a changed center, endpoint, reference, calibration or candidate set.

```sh
cargo test --locked --offline --test eligibility a_folded_path_needs_a_two_sided_clock_reading -- --exact
```

### Paid read

Copy [the paid-read test](clients/budget-caller/tests/paid_read.rs) from the matching source to `tests/paid_read.rs` in your application if it is not already there. If that file exists, use an unused test target name and pass it after `--test`. Keep the reviewed dependency and cached lock. The normal application graph omits dev edges; inspect the test graph and run the comparison with the same package, target (`TARGET`) and feature flags:

```sh
cargo tree --locked --offline --target "$TARGET" -e normal,dev --format '{p} features=[{f}]'
cargo test --locked --offline --target "$TARGET" --test paid_read paid_read -- --exact
```

`cargo tree` diagnoses feature resolution; the actual compiler invocation establishes which features a build used. A pass with `std` is valid, but not a core-only check. Use the [disposable core client](#run-either-client) for core-only evidence without changing your application's pin or features. The named test checks the fee tie, reply meanings, rival channels and [bounded withdrawals after a verified reply](proofs/acquisition.md#what-if-the-reply-row-will-be-unavailable); it does not run admission or write a receipt.

### Admission

A fixed schedule needs only a sum at each stage. With 8 of 10 blocks already in use at both stages, two copies needing 2 temporary blocks each fit if one runs early and the other late. If the late copy can also choose early, the worst excess is `[2, 0]`. If both can choose either time, it is `[2, 2]`: both can choose early, or both can choose late.

For independent choices, use [`menu::shortfall`](../src/menu.rs) to add each group's largest allowed use at each stage to live use. Only put mutually exclusive alternatives in the same group, and keep outstanding rights in the check until the host verifies release. Pairwise fit is not enough: at live use 8 and capacity 10, any pair of three one-block requests fits, but all three need 11. Zero excess checks capacity, not permission to start.

Run `cargo test --locked --offline --test independent` in the disposable `budget-caller`. The [copy-time and pairwise tests](clients/budget-caller/tests/independent.rs) check when to keep choices open and when to require a joint plan. The same target compares a single menu with a shared-ceiling plan. For admission across processes, run in the same directory:

```sh
cargo run --locked --offline --quiet -- start
cargo run --locked --offline --quiet -- reordered
cargo run --locked --offline --quiet -- resume
```

The [process driver](clients/budget-caller/src/main.rs) uses `std`; the library and Morph do not. `start` writes one fixture receipt for range `0..2`, option 1 and two seats. `reordered` withholds on a different proof input without changing the receipt. With ceiling three, verified spend two leaves room for more work, an unmapped basis withholds, and a verified mapping to three leaves no headroom. Stale offers wait. A ceiling below live spend reports overcommitment even if no offers remain.

With one verified live seat, reducing the ceiling to two still allows the preferred offer on `2..3`. Withdraw only that offer: the old table pruned option 2 at the same spend and demand. Rebuild from the original offers and option 2 wins. Unlike a [paid reply's loss row](#paid-read), a pruned table does not retain every alternative. The separate idle quote at tariff four similarly rebuilds and chooses option 2 on `0..2`. These are fixture forecasts, not evidence of a launch or settlement; the host must verify the receipt, units and eligibility.

## Standard-library client

Run `cargo run --locked --offline --quiet` from `machine-caller`. A delayed reply identifies the **opening**, not the current row. The [command comparison](clients/machine-caller/src/main.rs) binds switch effects to an ordered stream: a repeated position advances once, and a gap, missing tail or unknown tip withholds preflight. It checks complete recovery against raw row stepping without executing the forecast. Migration bounds the search for a separating word by class pairs; `carry` budgets one pair per compatible opening.

## Verify from a checkout

`cargo package --locked --offline -p morph` creates `target/package/morph-0.1.0.crate`.
`cargo test --locked --offline -p morph-checkout --test checkout_consumer -- --ignored --nocapture` extracts and runs these clients from a fresh package.
