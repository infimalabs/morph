# Anonymous port replays

[Stream replays](stream.md) · [Contrast replays](contrast.md) · [Calendar replays](calendar.md) · [Stream controls](views.md#stream)

Run from the project root. For the measured checks set `dir` to the [verified Rennes recording](../../README.md#recorded-inputs) of Pierre Haessig's transformer voltages (CC BY 4.0).

## Can a scalar law name the phases?

`cargo test -p morph-viz --lib scalar_three_phase -- --nocapture --test-threads=1` runs Stream with default laws then only `-1 1; 1 0 1`. It scores prior predictions: hits, misses, withheld words, first miss and first full correct period under one law. Offsets start at zero per stage.

Delay `20 10 -10 -20 -10 10` by 0, 2 and 4. For 60 ticks the sum matches three disconnected wires: zero, identical verdicts and predictions. Double A for 60 more: only the live sum shows $x^2-x+1$. On a fresh run add repeating `1 3 -2 2 -4` to that sum. Stream learns the sixth turn times $1+x+x^2+x^3+x^4$. This reveals periods, not sources.

Instead interleave A, B, C. Run five 48-tick stages without resets: balanced, double B, keep B doubled with 7 added to the first A, zero B, restore all. Each position advances every third word. Thus $x^6-x^3+1$ fits even with B disconnected and predictions can recover before B does. Deleting a zero would shift alignment.

**Measured motion.** The [contrast replay](contrast.md#can-the-reader-choose-the-sign-and-age) tries Padovan ages 1, 2, 3, 4, 5, 7, 9, … and a plastic zone: switch from loss $b$ to $a$ only if $b^3>ba^2+a^3$. At ceiling 1,000 the ladder cuts scores per tick from 2,001 to 47. The zone alone saves no search. On Rennes the ladder with the zone cuts switches from 513 to 16 but raises loss from 5.722 to 5.765 billion. The ladder skips age 1,000. Keeping every age with the zone gives 5.615 billion and 30 switches. All four recover 70 ticks after six slows to nine.

## Can one more reading decide which part moved?

`cargo test --features experimental --test surprises ties:: -- --nocapture`

**Exact replay.** Feed just the sum of a six-tick turn, a four-tick turn and an alternation to `stream::Reader`. At ticks 36–38 add 5, 0, −5 to either turn. All 39 sums agree. Both $x^2-x+1$ and $x^2+1$ explain those changes. The next changes would be −5 and 0. Can we decide before that next sum?

Use the reader's projected parts, not the generating labels. Try one common delay of 0 to 2 ticks, fitting all exact affine mixes with `ports::read` on equal overlaps before tick 36. Freeze them. For each possible move, add the observed departure from the old sum to just that part and check the three withheld second readings. Require a unique training alignment and a single surviving move.

- Twice the sum plus 31, one tick late, preserves both stories. Giving just the alternation weight four makes the ports independent even with a constant column but **still** preserves both.
- Now give the turns weights two and three. The second port reads **78 or 83** at tick 37. One observation separates the moves.
- Allow delays through seven and send that mix seven ticks late. Both delays one and seven fit: six ticks preserve two parts and negate the four-tick turn. Neither move has reached the later alignment. Wait for a reading that distinguishes the alignments or ask for a port that weights the rivals differently.

**Counts without turns.** A Fibonacci count and a linear count can each change by 1, 2, 3 before diverging at 5 versus 4. A delayed mix with weights two and five separates these changes by the same test. This distinguishes single changes under the frozen model, not physical sources.

## What does another port add?

`cargo test -p morph-viz --lib anonymous_ports -- --nocapture` hides the roles of five simulated ports. A duplicate, silence and an unrelated feed cannot predict the target exactly. Another port carries it three ticks early: zero error on 88 unseen readings. A second machine gives exactly the same four visible histories but runs the fifth independently. Applying the first machine's frozen prediction now fails. The replay also breaks the lead and removes seven frames; a missing frame is not a measured zero. A six-tick repeat matches at offsets −6, 0 and 6, so matching alone does not recover the clock.

For each target compare its own past, each added port, all ports and each removal. On the training prefix list exact copies at offsets −8 through 8. For forecasts allow **only past** delays 1 through 8. Try copying that level or fitting the target's next change as a straight line in the level by least squares. Minimize total absolute error on the prefix, reporting ties (prefer self, shorter delay, then input order). Freeze before scoring. All choices wait for eight complete past rows after each start or gap. Compare total absolute error on the same observed ticks in each target's own units. A gain shows predictive information under these rules, not a wire or a cause.

Use the verified Rennes `dir` above and the [UCI Occupancy recording](../../docs/research/occupancy.md) (CC BY 4.0). Take the first 2,500 Rennes frames to predict the second half in counts. For the office take the 8,143 training rows to predict the 9,752 later rows. Check the 59–61 second spacing within each file, never across the break. Only the four raw sensor columns enter, not time, derived humidity ratio or the occupancy label.

```sh
cargo run --locked --offline --example corpus -- sync ROOT occupancy
office=$(cargo run --quiet --locked --offline --example corpus -- path ROOT occupancy)
cargo test --locked --offline -p morph-viz --lib anonymous_rennes -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
cat "$office/datatraining.txt" "$office/datatest2.txt" | cargo test --locked --offline -p morph-viz --lib anonymous_office -- --ignored --nocapture
```

**Measured.** For the three Rennes targets, admitting the other ports lowered total absolute error from 10.57, 10.51 and 11.39 million counts to 5.56, 5.18 and 5.72 million over 2,492 forecasts each. On the office recording, three targets kept their own last value. The only change, using light two rows back to predict the change in CO₂, **raised** error from 54,131 to 54,525 over 9,744 forecasts. Each run withheld eight readings per target. A better fit on the prefix did not guarantee a useful extra port.

The same `anonymous_office` run reports `counts` and `errors` for **unchanged rows first, then changes**. Each error triple compares zero change (persistence), own history and all ports in that sensor's units. Only training rows set the slopes and offsets. `first_difference` is the one-based test row where admitting other ports first changes the own-history forecast, not a fault time. The two partitions start with fresh histories.

Controls permute the ports and then scramble the later rows together, preserving simultaneous readings but destroying time order. An added duplicate and a copy three rows late test the clock comparison. The original predicts the delayed copy exactly, even though that copy adds no new source. A constant stretch matches **every** tested offset: it cannot locate a delay.

### Is another port better than another reading?

Run `cargo test -p morph-viz --lib validated_ports -- --nocapture`. For the recordings use the same pipes above with `validated_rennes` and `validated_office`. Nothing from the final partition enters selection.

Keep the eight-row history. For the target alone and for each other port, also try adding its last change to the target's last value ($2b-a$ on the target itself). Try that change at delays 1–7, directly or fitted to the next target change by least squares with an intercept. Also fit the delayed change and level together, a recurrence on two successive readings. Skip singular fits. No predictor sees a current port reading.

Split the earlier partition in half: 1,250 / 1,250 rows for Rennes and 4,071 / 4,072 for the office. On the first part choose the lowest absolute error separately for own history and for a single other port, with the tie order above. Allow the other port only if it wins **both** there and on the second part, without refitting. Every partition starts fresh. The replay prints training ties and each validation comparison.

**Measured.** Total absolute errors on the same final rows as above. Each method withholds eight rows per target, then scores 2,492 or 9,744. Names enter only here. “Other” is the training winner among external ports, even if rejected.

| Target | Own last change | Own choice | Other | After validation |
|---|---:|---:|---:|---:|
| Rennes 1 | 1,583,502 | 1,545,635 | 2,207,139 | 1,545,635 |
| Rennes 2 | 1,598,047 | 1,566,395 | 2,265,513 | 1,566,395 |
| Rennes 3 | 1,821,585 | 1,761,597 | 2,185,205 | 1,761,597 |
| Temperature | 308.30 | 175.84 | 176.46 | 175.84 |
| Humidity | 1,220.70 | 741.94 | 749.32 | 741.94 |
| Light | 54,581.08 | 36,655.97 | 36,782.43 | 36,655.97 |
| CO₂ | 75,507.37 | 55,920.72 | 60,262.35 | 60,262.35 |

On Rennes, keeping two past readings beats the case for another port under these rules. On the office feed, only humidity's last change earns a place, to predict CO₂. It wins validation 16,509 to 16,726 but loses on the later file. Even the chosen own rule loses there to persistence (54,131).

On synthetic data a three-tick lead predicts all 79 scored readings across a gap. Remove the lead only during validation and the rule is vetoed despite its later success. On a ramp the same lead adds nothing; the last change suffices. A simultaneous duplicate also ties. The test concerns access to earlier readings, not physical causation.

### Can another port correct the local forecast?

Run `cargo test -p morph-viz --lib residual_ports -- --nocapture`. For the two pipes above use `residual_rennes` and `residual_office`. Keep the own choice fitted on the same first half of the earlier partition. Divide the unused half equally between fitting corrections and checking them, with eight fresh rows at each start.

Fit the **error** of that frozen forecast by the same straight line in one delayed level, at delays 1–8. Compare no correction, mean error alone, one more own reading and one external reading. A repeated own delay can recalibrate its coefficient. For each of the last two take the lowest absolute error on the correction fit, preferring shorter delays then input order. Report ties. Recommend the external reading only if it strictly beats all three alternatives on both fit and check. Never refit on the final rows.

**Measured.** Total absolute error on the same 2,492 or 9,744 later readings per target, including rejected corrections:

| Target | Frozen | Mean error | Own delay | External delay |
|---|---:|---:|---:|---:|
| Rennes 1 | 1,545,635 | 1,589,493 | 1,587,180 | 1,550,552 |
| Rennes 2 | 1,566,395 | 1,568,698 | 1,626,404 | **1,560,699** |
| Rennes 3 | 1,761,597 | 1,798,010 | 1,833,608 | 1,784,319 |
| Temperature | 175.84 | 185.47 | 210.78 | 192.98 |
| Humidity | 741.94 | 759.55 | 761.58 | 775.34 |
| Light | 36,655.97 | 37,188.36 | 38,609.19 | 60,612.10 |
| CO₂ | 55,920.72 | 55,922.42 | 284,719.53 | 55,925.50 |

Only Rennes 2 admits a correction, from Rennes 3 eight rows back. Its check error falls from 430,592 to 430,059. Adding that reading helps where replacing the forecast lost. Eight is the search limit, not an identified delay. On CO₂ the own correction fails the check. See [graded corrections](corrections.md).

### What does it cost to change forecasts?

Run `cargo test -p morph-viz --lib online_ports -- --nocapture`. For the recordings replace `anonymous_rennes` and `anonymous_office` above with `online_ports_rennes` and `online_ports_office`. Start fresh at each file, rounding office readings to thousandths and keeping Rennes counts unchanged.

For each target issue all predictions before reading the row, then charge and update even the losers. Try the same copies and fitted changes as above (last 60 available pairs, no line at zero variance), the target's straight-line continuation and the exact block reader of order at most eight. Keep 68 past rows and 60 losses per candidate, with $16n+2$ candidates for $n$ ports. Divide absolute error by the mean of up to 60 preceding absolute changes, at least one count, then cap at two. Silence costs one plus persistence error (one at the start). Start on persistence. Change only when the drop in trailing loss exceeds the switch fee of 0.25, paid on each change. Keep the incumbent on ties, otherwise take the first minimum.

**Measured.** Compare total charges with persistence, the cheapest single method and the cheapest path with at most one paid change, all on the same issued forecasts. For each method the last comparison takes the lesser of its previous path cost and the cheapest fixed prefix plus the fee, then adds its current loss. Neither hindsight comparison guides the choice. The replay prints misses, refusals, switches and excess costs per target.

| Target | Chosen | Persistence | Fixed | One change | Switches | Withheld |
|---|---:|---:|---:|---:|---:|---:|
| Two hidden changes of lead, 360 ticks | 65.47 | 348.63 | 122.41 | 116.79 | 3 | 1 |
| Rennes first channel, 5,000 ticks | 1,388.52 | 5,056.76 | 1,327.32 | 1,315.14 | 136 | 1 |
| Later office CO₂, 9,752 ticks | 8,954.61 | 8,630.36 | 8,630.36 | 8,625.12 | 828 | 5 |

The hidden lead changes from three ticks on one port to two on another and back. The reader recovers each time without a reset. On unrelated inputs it loses to the best fixed method. On Rennes it beats persistence on all three channels despite **zero exact hits**, but not the best fixed choice. It loses to persistence on all four later office channels. Changes can cost more than they buy: [margins](fees.md).

### Which port gets one extra read?

Run `cargo test -p morph-viz --lib budget_ports -- --nocapture`. Use the same pipes with `budget_ports_rennes` and `budget_ports_office`. Always read the target. Its online trial above gives the base forecast (last value on refusal). Omit the first tick from loss. Score clipped error in rounded thousandths, without switch fees.

Before each row, buy the first optional port, rotate, or split one unit by past savings. For each port at lags 1–8, group its bought level as below, equal to or above the base forecast. Over the last 60 ticks, `price_read` compares leaving the forecast alone or moving one scale down or up, with and without this grouping. Use the cheapest action for the group only if grouping helps. This is an empirical quote, not calibrated odds. Skipped and absent readings supply no pair.

Score each proposed correction on fresh targets. Rank by positive total saving over base divided by observed pairs plus four, rounded down. Take the best available correction with positive rank. Each port gets weight one for exploration plus one per 50 points of its best rank. Partition 65,536 shares and carry `credit::serve` balances through changes.

| Target | Own | First | Rotate | Earned | All |
|---|---:|---:|---:|---:|---:|
| Changing lead | 268142 | 199895 | 272751 | 258234 | 189401 |
| Rennes 1 | 1349319 | 1349319 | 1349319 | 1349319 | 1349319 |
| First office CO₂ | 7299777 | 7299777 | 7299792 | 7302481 | 7301298 |
| Later office CO₂ | 8667922 | 8667922 | 8672725 | 8681677 | 8672032 |
| Changing lead, readings | – | 240 | 320 | 308 | 960 |
| Changing lead, ticks to first gain | – | 10, never, 11 | 18, 63, 48 | 30, 83, 67 | 10, 51, 12 |

**Measured.** On the hidden switches above add a target copy and disconnect the first lead in the middle. Each policy buys 360 units, All 1,080; none go unspent, by construction. A first gain is the first tick the true lead and delay beat the base. Earned beats rotation on loss but finds each lead later. **Inferred.** More information need not lower loss. Office counts mix unlike units.

## When one strand breaks

`cargo test -p morph-viz --lib blind_strides_keep -- --nocapture` uses the [blind stride race](stream.md#channel-order-and-interleaving). No reader gets a width, a boundary, a wire name or a restart. The joint choice needs 45 net hits in the previous 60 words. The local choice takes that same first winner but asks for three quarters on the due position alone. It keeps the width while any position passes. Every stride keeps trying the last 20 readings of its due position even in silence. The library's `Chain` independently tries to learn a shared law, not a vote over those same fits.

Each line scores a receiving position: right / wrong / withheld, then how many of its receipts preceded the final unbroken run of at least nine hits (`-` if none). The first four entries give all strides including unsplit. Only the scorer groups by position and knows the interventions.

**Measured on synthetic counts.** Three nine-tick waves admit stride three after 105 words; stride six also predicts them. Add one to four counts to the middle strand for 90 rows. The joint vote keeps just 29 of the 180 sound forecasts. Local scoring and `Chain` keep all 180.

| Middle position | Joint | Local | Chain |
|---|---:|---:|---:|
| Dirt: right / wrong / withheld | 0 / 1 / 89 | 0 / 1 / 89 | 0 / 90 / 0 |
| Wait on clean return | 23 | 33 | 6 |
| Wait when stuck at zero | 12 | 27 | 6 |
| Wait on release | 23 | 33 | 6 |

Local scoring takes longer to trust the restored strand. `Chain` keeps trying the old law even when every prediction misses. A stuck zero becomes predictable despite the fault. A simultaneous phase jump and deleting one scalar without a marker both interrupt all three positions. Recovery is evidence for a useful ordering of received words, not the physical cause or the original alignment.
