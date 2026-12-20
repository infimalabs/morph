# Experiments with a useful losing case

This page continues the [runnable menu](README.md), pairing each result with a losing case. `cargo run --offline --release --example tour` checks the quoted output.

From the repository root, define the shorthand once in your shell:

```sh
demo() { name=$1; shift; cargo run -q --offline --locked --release --example "$name" -- "$@"; }
```

| Try | What to look for | Where it stops working |
| --- | --- | --- |
| [Locate an excess with two aligned split rulers](../proofs/rulers.md) | `demo aligned_splits`: one event moves inside the old coarse bin; the second read places its excess in `[8,9)`. | A move from 0 to 1 is invisible to both. Forget the fine receipt and a past fine answer is no longer available. |
| `demo evidence` | Two failure-rate hypotheses reach a decision after a variable number of observations. | Reporting every event twice raises the measured false-alarm rate from 0.78% to 7.11% if both reports count as independent. |
| `demo drift` | At a share of 0.01, the angle coordinate gives a null alarm near 1% at 10,000 draws; a fixed log-odds distance alarms over 60% of the time. | Comparable false alarms do not mean comparable detection power at every share. |
| `demo learned_router` | On 60,000 jobs with shifting failure rates, learned weights plus most-owed service produce fewer failures than even weights. | On the predictive-opponent control every deterministic assignment fails; randomized routing no longer shares that fate. Fairness is not unpredictability. |
| `demo summary_basis` | Compare the best fixed tree with an adaptive tree before **and after** paying for its shape. | On the moving edge the paid tree beats the best fixed tree but loses to the adjacent predictor. On unrelated levels the paired sums are cheaper still. [Matched costs](../research/recursive/summary-basis.md#matched-costs-in-bytes). |
| `demo mixed_moment` | Retaining the mixed moment made 0 wrong decisions versus 5 for total energy, the cheapest summary; two marginals made 4. | Complex, real Gram and fixed-projection packages tie at 48 bytes and 3 reads. Frozen PCA is smaller but loses one wide-range decision. [Identity, controls and limits](../research/recursive/mixed/moment.md) |
| `demo joint_alert` | An ordinary joint table exactly identified planted lagged XOR and reduced 4,096 intermittent-coupling decisions to 519 errors. | The split and raw tables agreed on every prediction. [Chronology, prices, controls and the separate recording replay](../research/recursive/joint-alert.md) |
| `demo progressive_palette` | On a six-cluster synthetic image, the append-only Morph palette's worst-prefix RGB MSE was **5,386.216553**, below all four ordinary progressive streams at the same bytes. | It failed the all-family gate: octree and dyadic won the gradient and edge families. [Inputs, prefix accounting and limits](../research/palette.md) |
| `demo scratch_layout` | Across four wrapping sheet sizes and two patch areas, equal-capacity plastic and golden/root-two layouts beat balanced random on every worst-loss row. | Neither passed the unchanged-lattice transfer test. Plastic beat `x+2y` once, tied once and lost six times; golden/root-two tied once and lost seven times. The fixed `x+7y` layout matched plastic's one win. [Shapes, survival counts and limits](../research/recursive/scratch-layout.md) |
| `demo plastic_selector` | On equal one-scalar reads Halton detected 160 of 1,308 held-out channel/lag episodes; the plastic pair detected 141. | Plastic covered static grids quickly but left 2 moving-cut cells dark and lost on new, burst and shifted pulses. [Mappings, controls and limits](../research/recursive/plastic-selector.md) |
| `demo plastic_selector --onsets` | Two schedules reach the same maximum expected detections, but one misses every odd static target on even grids. | [Uniform starts and blind targets](../research/recursive/plastic-selector.md#which-targets-have-no-chance) |
| `demo plastic_selector --drifting` | With 256 reads under hidden moving cuts, ordinary Sobol is kept and no morphic schedule is: the plastic pair left up to 99 cells unread under integer drift versus 33 for Sobol. | The plastic ladder's worst moving darkness of 59 was matched by a doubling ladder with the same first span. On rattling cuts plastic left 18 versus 25 for Sobol, but on the permuted twin 21 versus 18 for scrambled Sobol. [Matched movement and scope](../research/recursive/plastic-selector.md#when-both-cuts-keep-moving) |
| `demo turn_gaps` | The golden turn's gap ratio stays below 2.6181 through 24,157,817 points. | Tighten that threshold to the exact $\varphi^2$ and the initial run ends at **five** on the represented integer grid. |
| `demo retry_slots 64 24` | Sixteen stable tickets retry at least two slots apart without knowing the count. Count-aware spacing gives four; independent jitter has an 87.1% collision chance. | Try `demo retry_slots 3 5`: the golden schedule can collide even before clients outnumber slots. [Spacing certificate and churn](../research/recursive/retry-slots.md) |
| `demo grant_words 32951280097` | Jump to the first grant at which the golden fixed-point word differs from its ideal Fibonacci word. | Agreement on billions of grants is not equality of infinite words. |
| `demo station_primes 271441` | Factor `271441` as $521^2$ and compare its traces with the five prime congruences. | A composite can pass a single station; even zero joint false positives below a search bound do not prove primality. |
| `demo dimension_dial 60` | Compare one cap on a sphere with the probability that *any* of 64 caps sampled independently hits a point. | Changing the number of looks changes the probability without changing the dimension. A projected disk is not the cap. |
| `demo shell_growth 30` | Cross the mirrors of a hyperbolic triangle: 905 of 5,951 chambers are in the newest layer (15.21%; limit 14.99%). | Try `demo shell_growth 1`: the same tiling gives 75%. The limiting share predicts neither a small ball nor its shape. [Count and proof](../research/phase/shell/growth.md) |
| `demo clock_packet --repair golden 8 65` | One label of the 13-tick word is lost. The unfilled ticks say which label; they leave 4 or 8 complete words. A position sum with 12 values restores all 2,520 losses over the 256 payloads. Try `plastic`, or a 64-bit payload. | The tag costs 6 more ticks; a book that repairs itself needs 17. Two lost A's read as one lost B and can restore a wrong word. A damaged tag is not detected. `golden-block` is refused: equal costs do not name the label. |
| `demo salem_exchange 16` | 128 steps forward and back restore each whole-number basis state exactly. At step 128 the plastic trace is about 1.62e-8 from a pure power; the Lehmer trace is still 3.14 away, because its other parts turn without shrinking. | Choosing ports by that surviving turn takes 38 contacts to reach all 16; a plain cyclic order takes 16. Try `demo salem_exchange 256`: 3,441 against 256. A factor above one cannot grow closed, positive bulk. |
| `demo refine` | Translate a white patch between two black quadrants while keeping their edges identical. The interior rule follows it. Then price every bit and cap the leaves instead: the flat square stays whole and the patch takes **130 leaves, 127 in its own quadrant**. | At seven leaves the boundary rule cannot make both optimal choices. A grid of the right depth beats the priced cut by its one shape flag. [Run on a real image and save the reconstruction](../research/recursive/boundary-refinement.md). |
| `demo cost_cut` | Compare worst and mean search costs when the two answers have different prices. Try `demo cost_cut find FILE NEEDLE 1 3` or `demo cost_cut table 3 4 40`. | [When does rounding lose?](../research/recursive/cost-cut.md#what-is-observed-not-proved) Compare with [halving at equal prices](../research/recursive/cost-cut.md#where-it-loses). |
| `demo three_answers 81` | Two ordered cuts, three answer costs. The golden and supersilver shares give a least-worst-cost search if an answer can be impossible. | Require three nonempty answers at every test and even sizes become unsolvable. At size 17 a parity-preserving golden split costs 8 instead of 7. [Capacity, proof and first misses](../research/recursive/three-answers.md) |
| `demo pace` | At half the deadline the same 16→80 ramp can have committed to size 35, 48 or 64. Skip three updates or reverse the target and still land at the new deadline. | A straight catch-up line also lands. No single notch makes a slow start **and** a slow finish; a missed final actuation cannot be recovered in time. [Deadline and restart law](../research/recursive/pace.md). |
| `demo tree_learn` | Run identical potential outcomes through a 64-leaf list and through three levels of pooled learning, each with 256 attempts a round. | With the best leaf inside the worst branch, only the flat learner put a majority on it. Conservation did not preserve its evidence. [Learning and rounding by depth](../research/recursive/tree-learning.md). |
| `demo stake` | At a 75% success chance a 3:1 split maximizes compounded log growth; the whole-unit replay covers 65,536 rounds. | If each round pays into a separate pot instead, everything on the favourite beats 3:1. [Proof, calibration range and integer account](../research/recursive/stake.md). |
| `demo spawn 32` | Under one tick of parent busy time and three of child warm-up, 32 ready workers take 11 ticks with local quotas, 15 with halving. | A delayed counter drains at 60 instead of 32; losing the first child's ten permits leaves 22. [Speed limit and reverse ownership](../research/recursive/spawn.md). |
| `demo coder` | A byte needs a nonempty integer cell. With that proviso, the previous-byte model packs the 143,780-byte field records into 68,645 bytes and recovers it exactly. | On one copy of every byte, global counts cost 2,191 code bits versus 2,050 for even weights. At range width four a positive-weight byte cannot be sent. [Packet format, proof and one-ulp disagreement](../research/recursive/coder.md). |
| `demo flow` | Pass 24,576 items at 3/8 per tick with at most one queued after service. Four initially primed links keep that rate without stop-and-wait. | A same-mean random receiver peaks at 361. On 846 synthetic file lines, pacing by bytes rather than line count cuts the post-service peak from 5,347 to 885 bytes and finishes 23 ticks earlier. [Buffer proof, rate changes and byte replay](../research/recursive/flow.md) |
| `demo forget` | Keep a checkpoint no more than one third older than any requested age at dial 12. Compare six policies at 32 checkpoints and print the surviving field-record lines. | At a million ticks even the best arrangement needs 45 checkpoints for that factor. The hard cap held, but lost the only line containing `manual review`. [Coverage proof and storage trade-offs](../research/recursive/forget.md). |
| `demo turns` | One worker gives 100,000 single turns to thirteen tasks on a chain of twelve forks, each 1 light to 15 heavy. One flat list keeps every task within 0.875 of a turn of its share; forks that each decide alone leave the deepest task 3.195 turns behind. | Let one share alternate in step with its parent's visits: fork by fork a task is 1,250 turns behind after 10,000, while the flat list stays inside its proved 5/6. The tested lottery opponent puts a task more than 1,437 turns behind with the right seed, and 7.5 with the wrong one. Change one branch and the flat list moves 19,910 of the other branch's turns; the other rules move none. [Proofs, figures and where each rule loses](../research/recursive/turns.md). |
| `demo ticket` | Read the high and low ends of one golden turn. In the first 512 tickets each shard gets 64, yet 295 slot/shard pairs go unused. A fixed striped grid covers every pair once. | Ticket balance is not byte balance: a periodic load sends 4,096 bytes to one shard and 64 to each other. Its next shard is predictable 511 times out of 511. [Block proof, real lines and controls](../research/recursive/ticket.md). |
| `demo sample` | Keep one event per four-event block and estimate bytes from the sample. | A 55-event pattern overestimates by 119,040 bytes even with exactly 1,024 keeps in 4,096 events. [Hard count budgets, byte-error bounds and exact search](../research/recursive/sample.md). |
| `demo budget` | Compare eight tasks at one million spent units. At costs 1–64, charging after service peaks at 44.6 behind / 50.9 ahead; equal turns fall 2,187.8 behind. A permanently expensive task gets 90.14% instead of 12.50% under equal turns. Both bounds are attained on twelfths for two, three and four tasks. | Reserving improves the lag bound (109.9 vs 165.1) but increases the unit-cost lead (17.6 vs 0.7). A turn of 640 puts its task 560.0 ahead. Stop task four at turn 15,000: all six finish, charging 5–24 extra units. A stopped task ranked with the rest stalls an owed-first run after 1,000 idle grants; left out of the pick, the run completes. [Proof and replay](../research/recursive/budget.md) |
| `demo throttle` | Eight tasks share 100 units a tick when no call knows its cost in advance. Starting a call only when the largest call is covered never passes the burst cap and holds back at most 63 units; starting whenever anything is left overdraws by at most 63 and holds back nothing. A fixed ten-tick window runs 2.03% over the rate and spends 2,098 units in ten ticks against 1,000 arriving. | A separate allowance for each task throws away 97,553 units while one task has nothing to do. An allowance for each of two teams passes the common limit by 59 and throws away 62,476 units; one allowance does neither. With a burst cap one unit below the largest call, reserving admits nothing in 10,000 ticks. Where work comes in bursts a burst cap of 163 lets it use 11.10% of the allowance. One call of 640 puts spending 576 over the cap and makes its own task wait 70 ticks instead of 9. The smallest share waits 52 ticks under the fair rule and 5 under strict rotation, which ends 263,988.1 units from the shares. Hand a pausing task's balance on and it ends 500.0 units behind after waiting through all 1,000 of its ticks with work; keep it and it stays within 0.5. [Proofs, meters and file run](../research/recursive/throttle.md). |
| `demo rates` | One branch starts at 16 units. Another starts at one and doubles each tick. The faster branch first gets more slots at tick 5 with 16 slots, tick 4 with one: it wins the tie. | Moving one slot between the ends of a row changes 31 owners instead of one. [Why rounding changes the crossover and how to supply demand samples](../research/recursive/rates.md). |
| `demo pool` | In bursts, six fixed workers finish all 640 calls and discard 2,944 units. | Several feedback rules finish as many calls, but occupy more worker-ticks. [Reservation ceiling and matched trials](../research/recursive/pool.md). |
| `demo two_limits` | Give two backlogged tasks equal shares of two resources. With costs `(1,1)` and `(1,2)`, even the best schedule misses a share by at least 100 units after 1,000 calls. On a second packing, waiting instead of skipping cuts first-resource error from 500 to 0.5 at the cost of 999 calls. | Obeying both caps is still possible. [Exactly optimal prefixes, wait costs and file replay](../research/recursive/two/limits.md). |
| `demo idle` | Keep a sleeping task's balance but exclude it from the pick. In 200 ticks the intermittent task gets 50 calls; handing its balance on gives it zero, or 100 when it is listed first. | A fresh meter at each wake hides the loss: both report half a unit since return. Handed sleeping balances and looking one unit ahead, the kernel first differs at tick 43 in the unequal control. [Bounds, wake policies, kernel check and paused file](../research/recursive/idle.md). |
| `demo band` | Let a pool's size sit within a tolerance of demand and choose where it goes when demand pushes it out. | Nearest changes size on 235 of 240 ticks of a steady rise where 27 would do. Against a demand built for each rule, the middle is forced to 999 changes where 250 would do. At this tolerance four is the sharp worst-case factor for deterministic rules without foresight; going back onto the demand makes 999 where one would do. With a change up costing half a change down, the kernel's share cut is a best place at every count of sizes to 4,096; at a third, only a band of size 3 has a suboptimal first cut, but using the cut recursively costs extra at 4,075 counts. [Five proofs, built demands and unequal costs](../research/recursive/band.md). |
| `demo redivide` | Share a cap among branches, each strictly within one worker of its exact share. On small fixed-weight walks the raw kernel cut misses quota on 2,835 ticks; the checked cut misses none. Letting the branch whose limit comes soonest absorb the change moves none on all 17,820 walks of five small weights. | With changing weights, soonest moves 312 more workers than the least of 4,527 over 1,000 small cases. Against weights built for each rule, every one of the five moves 600 workers where at most 4 would do. [Proofs and measurements](../research/recursive/redivide.md). |
| `demo hunt` | Divide a fixed pool each tick by the work each branch has left. On two equal branches under a pool of three it moves 1,335 where holding moves 7, and with a three-tick warm-up it takes 892 ticks where holding takes 672. | Moving fewer workers does not certify how soon their work ends. [Proofs, file runs and sweep rates](../research/recursive/hunt.md). |
| `demo ends` | Re-cut consecutive ranges on a line as their weights drift. Hold each end until it is more than a slack from its exact place, then move it just inside. On 1,000 small cases that moves the ends 4,831 slots, the least any schedule could in every case, where placing every end afresh moves 9,595. | Slots whose range changes are over the least in 40 of the small cases. Going back to the exact place instead put an end past the next in 46. [Order, movement and the slack bound](../research/recursive/ends.md). |
| `demo follow` | React to a queue of generated lines and compare rent with the cheapest fixed pool that waits no more. | A horizon shorter than warm-up asks for work to finish before new workers can help. [Model and steady controls](../research/recursive/follow.md). |
| `demo stateless` | Set a size from the input alone, or hold the current size while it is allowed. On a unit wobble at each of 64 positions, the fixed grid travels 7,200 slots; holding travels 64. | At width eight a steady rise of one per tick saves nothing, and two holders begun apart can disagree until the input spans the width. [Proofs and measured tradeoffs](../research/recursive/stateless.md). |
| [Replace the station constant](../research/recursive/station-sweep.md) | Run the comparison below. Keep the workload; change the rotation, share or notch. | Winning the circular gap test does not imply the best retry spacing, leaf service or checkpoint coverage. |

```sh
sh examples/stations/sweep.sh
```

On the same tree, golden's maximum lag is 3.609 turns versus 2.859 for supersilver. At a million candidates with answer costs 1:2, golden and 5/8 both cost 30 in the worst case. See the [sweep](../research/recursive/station-sweep.md) for the gap and ticket comparisons.

## Who chooses the next boundary?

The host can authorize a read, set a price, or demand a deadline. None of those is a fitted parameter. A selector can spend that grant using evidence already available at decision time. An encoder may see its entire input; a predictor may not. A family of examples can share an implementation without sharing the right to change its inputs.

**Results, not defaults.** Compare within a row. A saving in simulated waiting is not a saving in CPU, and a shorter retrospective description need not predict the next receipt.

| Choice and evidence available before the choice | What stays fixed; control | What the replay established |
|---|---|---|
| [Reserve, memory and review time](../research/recursive/lookback.md#let-the-evidence-set-the-menu-span-and-review): replay completed arrivals; keep the actual warm workers and queue | Same rent, arrival stream, move prices and warm-up; freeze one choice or leave one dimension fixed | Generating reserves helped on Helios; keeping the 240-minute memory cost less on **both** weeks before charging decision work. Daily review tied on the flat stream with less work. |
| [Time to release an idle worker](../research/coordination/readiness.md#can-the-worker-choose-its-own-hold-boundaries): use completed positive gaps to price hold endpoints | Same offered jobs, FIFO and tariff; compare the break-even hold and fixed rungs. The host still owns release authority. | A cheaper fit to past gaps does not bound the wait through the next change. The replay reports learning cost separately from service. |
| [Recurrence order, history depth and next fit attempt](../math/recurrences/separation.md): use exact residuals on received words | Same acquisition clock, arithmetic grant and time to answer; compare fixed maximum order and fixed retry stride | Earlier first forecast on doubling did not mean cheaper fitting. On the reported short retry comparison a fixed four-tick retry used 396 credits versus 1,546 adaptive. |
| [Quadtree depth and stopping](../research/recursive/boundary-refinement.md#letting-a-price-choose-the-cut): minimize squared error plus priced bits over legal cuts | All encoders see the pixels; same cap and price. Compare known-depth grid and exact split-count frontier; a grid owes no tree flags. | At the same price the flat raster needs one leaf and the hidden patch 130. The correct fixed grid wins on flat by one flag. |
| [Unequal-price region probes](../research/recursive/boundary-refinement.md#when-each-probe-has-to-earn-its-read): price each split's guaranteed reduction using only prior answers | Both locators use the same probe and tariffs; charge each interior pixel when a probe scans. Compare halving, exact finite minimax, offline priced quadrants and a full read. | At 64 sites and tariff `1:3`, the native region rule costs at most 13 credits versus halving's 18. With scanning, exact localization costs up to 75 versus 64 to read the image. |
| [Stream rank, separate components and backward taps](README.md#what-can-one-stream-predict): fit on completed receipts; check the issued forecast in original units before updating | Same timestamp, history, read budget and target. Keep persistence, unsplit and forward-only arms. Historical localization and future coverage are different scores. | On the recorded class pairs, splitting and not splitting issued identical forecasts. A backward tap located the return at 24 rather than 23 but took six ticks to reacquire versus five forward. Neither fact implies better forecasts from higher rank. |
| [Reads per source](../research/recursive/sample.md#when-the-caller-grants-reads-rather-than-source-rates): assign an extra read to the greatest reduction in observed staleness cost | One read per frame, a per-source floor per block. Compare equal quotas, golden-ordered slots and the same chooser with quotas rotated. | Adaptive had less absolute source-total error than fixed at all three seeds on shift-and-return and more at all three on periodic arrivals. Flat evidence left quotas equal. |
| [Lookup fences](../research/handbook/lookup.md#how-many-fences-earn-their-reads): use the last served block’s exact ranks and price add/drop/hold | At most 15 fences, one new key per review; compare ordinary search, fixed splits and first-byte index | On the edge switch a saving of 80,823 comparisons paid for analysis only below 0.246 comparison-equivalents per analysis operation. The first-byte index used fewer comparisons throughout this panel. |
| [Tolerance on crew movement](../research/recursive/classes.md#can-a-pool-learn-its-tolerance-without-restarting-its-crews): compare completed shadow bills | The host owns total workers and maximum distance; actual queues and crews never restart. Freeze after the first day or use fixed widths. | Reselection beat strict division on the quoted Google bill but freezing beat reselection at both prices. Class four waited longer despite the aggregate saving. |
| [Depth of pooled evidence](../research/recursive/tree-learning.md#can-the-host-choose-how-much-evidence-to-pool): compare depths on paid outcomes before spending the next grant | Same attempts; use flat, nested, frozen or inverse-golden retention controls. The hierarchy is supplied, not discovered. | On shift-and-return, continuing past round 40 bought 24,038 successes over freezing; on scattered and sparse it lost 1,022 and 47. |
| [Ages retained](../research/recursive/forget.md#can-past-requests-choose-which-ages-to-retain): weight eviction choices by past requests | Same payload slots; discarded payloads cannot be reread. Compare fixed lifetime, greedy coverage and frozen demand. | Adaptive, frozen and greedy tied on all three miss counts; greedy needed less chooser work. |
| [Byte context](../research/recursive/coder.md#what-if-the-useful-context-changes): both endpoints choose from discounted prediction costs using the decoded prefix | Same wire interval, range and exact output bytes; compare even, global, previous-byte and fixed mixture frames, charging the header and termination | Adaptive beat the smallest fixed frame on prose and on repeat–noise–repeat, tied on repeating bytes, and lost on pseudorandom bytes (8,223 versus 8,198). |

**Source families.** Each row names who chooses the boundary or stride. From the checkout, `cargo run --locked --offline --example check_catalog` compares the catalog with Cargo metadata and literal command spellings. The default tests run the same audit. Append `-- --list` to print the targets, features, literal modes, exported modules and tour sources.

Use `cargo run --locked --offline --example check_catalog -- --filters` to build the test targets cited in Markdown and list tests without running them. Each filter must select a runnable test, even in a group. A miss reports the file, line and command. This checks literal commands in code spans and fences, not shell templates or test results.

<!-- target groups -->
| Owner and scope | Source targets |
|---|---|
| The producer fixes the coordinate system, roster, budget or wire format. Preserve the address, sum, payment or decoded value; changing frames needs a new agreement. Use the [kernel contracts](../../src/lib.rs) and the matched controls above, not a learned cut in place of an existing address. | `aligned_splits` `budget` `budgeted_view` `clock_packet` `entitlement_resume` `font_offsets` `fork_views` `grant_ticks` `grant_words` `idle` `intersect_views` `ladder_ranges` `mixed_moment` `nested_slots` `ordered_readers` `packed_rank_sqlite` `port_meter` `recouple` `relay` `rim_return` `roster_cut` `round_trip` `ticket` `topic_slices` `turns` `two_limits` |
| A proof or fixture supplies a law, orientation, search domain or seed. Run the control with that input changed; do not interpret a different identity as a better fitted policy. The [math index](../math/README.md) separates multiplication, translation, recurrence and projection. | `anchored_zoom` `atlas` `control_cases` `coupled_turns` `curved_ball` `dial_chart` `dimension_dial` `eisenstein_rays` `identities` `inverse_pair_turns` `kernel_table` `oriented_shells` `phase_leftovers` `plastic_coils` `quantity_return` `rauzy_tiles` `scale_cards` `shell_growth` `six_parts` `split_identity` `station_primes` `three_answers` `towers` `turn_gaps` `turn_reach` `turn_sheet` `turned_grids` `two_and_three` `two_splits` `unity_clock` `which_mean` |
| The host fixes the arrival/service and actuation contract. The controller can spend or hold, route work or move a boundary from completed service; compare holding, redividing or fixed service on the same stream and bill. See the [pool and class replays](README.md#control-a-pool-then-try-to-break-it); `flux` delegates to its [route registry](../../examples/flux/command.rs). | `band` `branch_capacity` `classes` `common_dial` `day_ahead` `demand_split` `ends` `feedback_population` `file_headroom` `flow` `flux` `follow` `governor` `grant_hedge` `hunt` `matched` `night` `pace` `plastic_flow` `pool` `rates` `readiness` `readiness_advisory` `redivide` `replay` `response` `restraint` `spawn` `stateless` `throttle` `together` |
| Choose a reading, retained history, model or decision using the already acquired prefix or declared set of possible worlds. Keep the measurement map, read grant, loss and refusal semantics fixed; compare a single view, persistence, a fixed clock or no extra read under the [sensing contract](../math/sensing.md). Some programs only supply the instrument or counterexample. | `blind` `clearance_gauge` `conceal` `drift` `evidence` `extensible_sensor` `faults` `forget` `four_way` `frame_rulers` `harmonic_read` `joining_return` `joint_alert` `local_probe` `mode_envelope` `moving_reader` `notice` `occupancy` `paid_read` `phase_read` `pisot_neighbors` `plastic_selector` `pump_degree` `pump_entry` `pump_pi` `pump_swap` `question_character` `reader_reserve` `realign` `salem_exchange` `sample` `scale_tote` `session` `stream_closure` |
| Choose a representation, split, allocation or search layout. The caller supplies legal output, input rights and prices; compare a fixed layout, direct lookup or known-depth/shape rival at the same budget. E.g. [summary commands](../../examples/summary_basis/command.rs) measure or encode before sending a shape; decode cannot choose a new one. | `byte_archive` `coder` `cost_cut` `learned_router` `ordered_lookup` `progressive_palette` `refine` `retry_slots` `scratch_layout` `stake` `summary_basis` `tree_learn` |
| The operator chooses a fixture, verification recipe or notification delivery. Scheduling the checks or batching their notices does not retune the experiment. | `cell_work` `check_catalog` `corpus` `deal_work` `lab` `reach` `tour` |
<!-- end -->

**What the checks cover.** [`tour`](../../examples/tour.rs) verifies selected menu commands and excerpts in its [cited-page registry](../../examples/tour/cited.rs); it does not execute every subcommand. Cargo supplies the entry paths even for directory targets. [`src/lib.rs`](../../src/lib.rs) owns the default and core-only exports; [`experimental/mod.rs`](../../src/experimental/mod.rs) separates the isolated grants planner from the larger `experimental` family. `--list` shows each declared top-level module and its gate. An export is an available operation, not evidence that using it pays.

<details><summary>Command spellings reviewed against the source</summary>

This is the reviewed baseline, not a generated help listing. `check_catalog --list` shows spellings found in the source; the table lets the audit reject an unreviewed addition or a retired spelling. For invocation details use [Flux help](../../examples/flux/command.rs) or the [Rennes recipe with `--ignored` and stdin](../research/coordination/activity-counts.md#does-forecasting-the-readers-own-mistakes-help). The audit tracks literal options and arguments, not a CLI grammar: `tour` compares `md` as a file extension, not an option.

### When does a drifting scale need more than a tare?

Run `cargo run --locked --offline --example scale_tote -- --retare`.
The replay uses ADC bands to decide whether a tote is at or below mass 2.
At count 6, mass 2 with offset 2 and mass 3 with offset 0 need opposite
decisions even with an exact count. A fresh tare distinguishes them at
the old gain of 2. If the gain can change, mass 2 at gain 3 and mass 3 at
gain 2 still match at tare zero. Now the fresh mass-4 reference can help.
At each candidate gain, all same-exposure bands must permit one common
offset. The old gain bounds carry only under an explicit stability promise;
a tare does not check that promise.

Supply `--retare FILE` or `--retare -` with `gain MIN MAX`, earlier
`prior MASS LO HI` rows, then `case NAME CHANGE MASS GAIN OFFSET RADIUS
DELAY PORT` rows. `CHANGE` is the host's promise (`same`, `offset`, or `gain`);
the next four fields specify the hidden plant and its count-band radius.
Masses are integers 0–4, delay is 1–4 ticks, and the decision deadline
is tick 2 inclusive. `PORT` is `open`, `closed`, or `foreign` (a reply from
an incompatible exposure). The direct-mass control uses a separate
instrument with the same delay. Charges include replies delivered after
the cutoff; a denied purchase sends nothing. Fees are chosen units, not
device timings. The original `scale_tote FILE` still reads measured bands
for one settled exposure.

`cargo test --locked --offline --example scale_tote retare` compares the
gain intersection with an independent exact feasibility check.

### Which load evidence should travel to the diversion belt?

Run `cargo run --locked --offline --example scale_tote -- --belt`.
The scale seals zero, span and tote bands before it knows the lane.
At limit 2, masses 1 and 2 both pass; at limit 1 only the first does.
A nominal pass leaves 0–2 possible, overload 3–4 and a straddle 0–4.
All three clear limit 4. Empty means inconsistent, not light.

**Sixteen answers suffice and are necessary** for all limits on 0–4.
For nonempty support, the first limit not overloaded is the minimum;
the first safe limit is the maximum. Otherwise hold. All pairs occur:
use gain 1, radius 4 and just the endpoints as SKUs, weighing the lower one.
With gain fixed at 1, a bias of 16 gives empty. No threshold separates
`{1, 3}` from `{1, 2, 3}`.

After epoch, tote and kind, `Packed` sends one byte (empty, then pairs
in lexicographic order). Like `Verdict` it takes one four-byte tick.
`Bounds` uses five; `Direct` sends signed bands, SKU mask and gain range
in 18. None buys another reading. A restart reopens the stamped mailbox
at tick 2. Wrong stamps and duplicates cannot trigger another stroke.
Release by the deadline only if both possible motions land in the lane;
the stroke settles one tick later. Late replies still cost money.

Use `--belt FILE` or `--belt -` for replay input. Start with `gain MIN MAX`;
then give one independent tote per row:

```text
# epoch tote mass gain offset radius bias sku-mask limit lane centre velocity deadline link-delay delivery handoff
7 1 1 2 -3 0 0 31 1 right 8 -2 5 0 single restart
7 2 2 2 -3 0 0 31 1 right 8 2 5 0 single keep
```

Masses are 0–4; the SKU mask has bit `m` set for each permitted mass.
`bias=0` keeps the instrument promise; nonzero bias injects a displaced
tote band. Lanes are `left`, `straight` or `right`; velocity is `-2` or
`2`. Delivery is `single`, `duplicate`, `tote` (wrong tote), or `epoch`
(wrong exposure). The model bills three shared ADC reads, one per
transmitted byte, one per waiting and post-settlement tail tick,
stroke and switch charges, and hold or wrong-action loss separately.
At the unchanged limit `Packed` ties `Verdict` and saves one byte over
`Bounds`. These are fixture prices, not device timings.

`cargo test --locked --offline --example scale_tote belt` compares the
receiver against literal masses and carriage endpoints.

`file_headroom` takes [two local Git directories](../research/coordination/review.md#does-moving-file-allowances-pay-on-later-revisions)
or no arguments for generated changes. The flags below for that example
belong to Git, Cargo and the test harness, not the example's command
line. The [parallel edit replay](../research/coordination/review.md#hold-out-actual-merges)
uses a disposable checkout.

<!-- command spellings -->
```text
atlas: --card --report-bank
blind: --batch --cases --fickle --recommend
branch_capacity: --families --loan --resize --undo
budget: alarm files frame-tune reservations serial
cell_work: bent flat golden sphere
check_catalog: --filters --list --locked --no-deps --offline
classes: --adaptive
clock_packet: --bytes --decode --encode --repair --twist
coder: --adaptive-study adaptive even global pack previous unpack
conceal: --cache --fetch --untimed
corpus: list path sync
cost_cut: find table
day_ahead: --soaked
demand_split: --activity --censored
dimension_dial: --six-ranges
extensible_sensor: --carriage --refinement-audit --route-carriage --schedule --tune-archive empirical safe
feedback_population: --revision --state
file_headroom: --exact --first-parent --list --locked --no-abbrev --no-color --no-ext-diff --no-replace-objects --no-run --nocapture --offline --raw --reverse --target-dir --test
flow: --batch-range --flush-range --pulse-meter --pulses --range --repack --resume-range
flux: --adaptive-reserves --adjacent-menus --allowance --allowance-fixtures --beam-menus --changes --correct-backlog --daily-knobs --depth --derived-menus --example --exchange --executor-time --full-grid --generated-streams --grow-shrink --hash-cap --help --hint --history --jitter --live --live-clearing --live-facts --live-forget --live-hold --live-kept --live-measured --live-prices --live-restart --live-shifts --live-sizes --live-squared --live-stations --live-week --locked --look-when --lull-release --matched-placement --nasa-holdout --offline --order-utility --price-reserve --priced-confirmation --priced-menus --quiet --range --regroup --release --reserve-reach --reserve-review-trace --reserves --retune-spares --return-host --review-clock --sensor-inputs --sessions --set-once --shadow-delay --shadow-resize --shadow-starts --shapes --share-transitions --shared --soaked --soaked-flows --start-drift --start-limits --steady-spans --surprise --surrogate --three-kept --tick-time --unattended --unattended-facts cost instant0 lookbacks marginals query queued4 ranges seal show time wall
follow: --fixed --soaked
forget: --adaptive
frame_rulers: --block-identity --checkpoint --connector --coupling --cover --demix --diffraction --e6 --e8 --electrode --impulse-structure --interval --phase-ports --port-error --prefix-counts --recover --spacing --split-clock --three-ports parent plastic salem
governor: --polarity --relay-decision --relays
grant_ticks: --receipts
harmonic_read: --tone-prism
intersect_views: --late
joining_return: --counts --help --hex --inverse --launch-cost --limit --order --peek --register-walk --split-histories --super-ratio
joint_alert: --area --recorded
lab: --arrivals --centres --probe --steps --stream cylinder square
matched: --soaked
mode_envelope: reset
nested_slots: --files --help --joint --late --rejoin --third
night: --decode --encode
notice: --battery --chain --guide --help --price-grid --revision --scales --slots
occupancy: --audit --audit-receipts --fetch
ordered_lookup: --adaptive-fences --endpoints held trained
ordered_readers: --residual
oriented_shells: --handoff --order then
paid_read: --audit --audit-cadence --calibration --carousel --dispatch --dispatch-rejoin --drift --effort --guarded-dispatch --headroom --joint-queue --paired-audit --queue --shared-queue --stamped home jump late-half menu slide tune two-scan
phase_read: --episodes --gain-action --sign-action --trace --view-action
pisot_neighbors: --collisions --handoff --handoff-fibers --links --recorded --sliding
plastic_selector: --drifting --onsets --packets read send
pool: --coupled --tune bursts
progressive_palette: --held-out --recorded
pump_entry: --alias-cost --battery --calibration --closure --composite-laws --coupled-clocks --encounter --family --golden-clock --histories --leaf-weight --locks --memory --mirror --octonion --probes --rank-budget --return-gain --springs --switching
quantity_return: --centered --future
readiness: --blocks --echo --first --gap-boundaries --hold-echo --hold-panel --hold-warned --records --scales --warned doze-slack-cross doze-slack-ladder doze-slack-law golden plastic reset
realign: --adaptive --adaptive-grants --charges --law --len --order --seeds --specialized
recouple: --guard --phase-cover --plastic --refine --staged-phase --voltage --voltage-link contrast first mean moments read relative samples send
refine: --change --crop --locate --patterns --priced --raw all ask demo encode series tile
relay: --decode --encode golden plastic
restraint: --directional --picked --soaked --soaked-pairs --time-sizing
salem_exchange: --closure --folds --kept-warp --mediant --native-write --planar-return --reply --schottky --screw --shares
sample: --adaptive
scale_tote: --belt --retare grid ref
session: --clock-repair --crossings --energy-bill --feedback --meter --meter-menu --meter-release --reconnect --recovery --review --score --seattle revise
six_parts: --change --degrees --echo --echo-open --multiply --norm-open --norm-read --observe --parity-open --parity-read --product --report --spiral-open --spiral-read --spiral-repair --unit --walk joint
station_primes: --all
stateless: --files
stream_closure: --cadences --clock-consensus --clock-count --cold-depth --confirm-rank --depth --fragments --horizons --human-motion --recorded --rig --rig-clocks --signals --stdin --tail --taps
summary_basis: decode encode measure
throttle: files
topic_slices: --time-seeks
tour: --allowance-fixtures --bin --example --examples --features --keep-going --lib --list --locked --no-run --notices --offline --order --package --price-grid --release --test cargo md run test
tree_learn: --adaptive
turn_gaps: --cf
turns: files
two_splits: --control-streams
```
<!-- end -->

</details>
