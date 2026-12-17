# When is a change worth its fee?

[Anonymous port replays](ports.md) · [Stream replays](stream.md)

The [online port trial](ports.md#what-does-it-cost-to-change-forecasts) issues every candidate forecast before reading the row and then charges all of them, silence included. The policies here reuse those issued offers and charges. They differ only in which offer they issue. The tests are in viz/src/scene/stream/ports/online/fees.rs. Run them from the project root with `cargo test -p morph-viz --lib fees -- --nocapture`. `fees_rennes` and `fees_office` take the same pipes as `online_ports_rennes` and `online_ports_office`.

## Fee and margin

The **fee** is 0.25 per change. It is fixed outside every policy, and every policy pays it. The **margin** is the trailing loss, beyond the fee, that a candidate must save over the last 60 receipts before a policy changes to it. That is the policy's required confidence. Ties keep the incumbent; otherwise the first minimum wins.

- **Original:** margin 0, the rule on the ports page. The replay asserts that it makes the trial's own choice on every tick.
- **Persistence:** never changes and issues the target's last value.
- **Learned:** its margin is a step on the ladder 0, 0.25, 1, 4, 16. Each time the original rule asks for a change, taken or forgone, it opens that change. It then adds the abandoned candidate's loss minus the wanted one's over the next 60 receipts, or until its next taken change. If that saving falls short of the fee, the margin steps up; otherwise it steps down. Only one change is open at a time.
- **Selected:** the five fixed margins and persistence each follow their own path. The original rule, with the same fee, picks which path issues, using each path's last 60 costs including its own fees. The fee is charged when the issued offer changes.

The memory ceiling is one window of 60 receipts. It covers the candidates' losses (as before), each path's costs and the open change. Beyond the trial, Learned keeps a ladder step, one open change and its own path. Selected keeps six margin paths and its own, each holding at most 60 costs. No setting depends on the feed.

**Measured.** `fees_use_prior_receipts_within_one_window` checks causality: zeroing every row from tick 123 on leaves every choice through tick 123 unchanged, and the 123-row prefix reproduces them. At the end every path holds exactly 60 costs, and the open change is younger than 60 receipts. On a lone first row every policy issues the silent copy and pays 1.

## Measured totals

Each cell is prediction loss plus fees, with the number of changes in parentheses. All columns are scored on the same issued forecasts. Best fixed and one change are the trial's hindsight comparisons; neither guides any policy.

| Target | Original | Persistence | Learned | Selected | Best fixed | One change |
|---|---:|---:|---:|---:|---:|---:|
| Changing lead, 360 ticks | 65.47 (3) | 348.63 | 65.47 (3) | 65.47 (3) | 122.41 | 116.79 |
| Unrelated inputs, 360 ticks | 293.99 (4) | 347.56 | 295.70 (4) | 303.37 (7) | 289.61 | 280.81 |
| Rennes 1 | 1,388.52 (136) | 5,056.76 | 1,371.41 (35) | 1,374.59 (104) | 1,327.32 | 1,315.14 |
| Rennes 2 | 1,369.10 (126) | 5,056.74 | 1,332.57 (14) | 1,378.54 (120) | 1,325.82 | 1,313.71 |
| Rennes 3 | 1,449.05 (119) | 5,057.21 | 1,406.93 (6) | 1,450.21 (103) | 1,410.84 | 1,400.21 |
| First office CO₂ | 7,492.88 (622) | 7,504.51 | 7,287.69 (90) | 7,373.14 (381) | 7,259.19 | 7,200.71 |
| Later office CO₂ | 8,954.61 (828) | 8,630.36 | 8,715.96 (98) | 8,705.66 (341) | 8,630.36 | 8,625.12 |

On the changing lead, Learned judges three changes. Each saved its fee, so it never raises its margin. In the segments that start at ticks 0, 120 and 240, Original, Learned and Selected issue the leading candidate from 6, 33 and 31 ticks in until the segment ends. Learning the margin keeps the original's delay.

On all ten recorded channels Learned costs less than the original. It makes 6 to 35 changes on Rennes against the original's 119 to 136. Only on Rennes 3 does it beat the best fixed candidate. On the six other office channels (temperature, humidity and light, in both files) persistence is the cheapest of the four policies. There Learned removes 33% to 78% of the original's excess over persistence, and Selected removes 64% to 79%. Selected is cheaper than Learned on five of the ten channels, and dearer than the original on Rennes 2 and 3.

Adaptation loses on the unrelated inputs. Every policy pays more than the best fixed candidate. Learned pays more than the original, and Selected, with 7 changes against 4, pays more again.

**Inferred.** A change pays only if the candidate it reaches stays ahead long enough to recover the fee. Judging past changes estimates how often that happens from the feed itself, with no threshold set per feed. It cannot know about a change before the trailing window shows it.

## When to restart discovery

Use the [same rows and forecasts](contrast.md#when-does-curvature-beat-a-straight-line), pricing squared contrast error separately from discovery. The prefix costs $1999\times201=401799$ scores: persistence and both signs at ages 1–100. Only **Live** keeps the pool; **Fixed** retains the last contrast and the winning age's changes.

**Alarm** keeps the fixed rule and the local line. After each batch of 60 paired receipts, wake if the line cost strictly less. Clear the sums after each batch. **Clock** instead wakes every 1,200 ticks after the prefix. Neither sees the other policies' predictions. Each has 64,320 further discovery scores, enough for two full searches:

1. Seed a fresh pool with the wake reading alone. Keep issuing the incumbent. Charge 201 scores per next reading, including the persistence charges on ages too young to issue. No old samples are replayed.
2. After 160 updates even age 100 has 60 scores. Keep the winner for the next tick, discard the pool and start monitoring afresh. Launch only with a full round left. A gap clears histories and cancels an open round without refund; it does not erase the incumbent or shift Clock's schedule.

On the synthetic six → nine → six turn, all four readers score the same 3,000 targets. Error is **431,406 fixed / 58,653 live / 743,964 alarm / 2,162,724 clock**. Alarm wakes at 3,079 and 4,019; waiting for the second search costs more than never waking. With only ten slow ticks, Alarm does not wake and ties Fixed at **12,636**, beating Live's **73,467**. Fixed spends zero extra scores, Live 603,000 and Clock 64,320; Alarm spends 64,320 only on the long change and Rennes. A cold search can briefly hold more history than Live.

The Rennes replay favors Fixed (5.600 billion squared counts vs 6.027 live, 6.181 alarm and 5.813 clock). These rows do not select a policy for another feed.

Changing only the future leaves offers and spend unchanged through that tick. Omitting row 3,250 interrupts Clock after 50 paid updates: **10,050** charges remain spent. On the separate row-3,500 gap, refusals leave 2,987 shared Rennes targets. Run `cargo test --locked --offline -p morph-viz --lib learned::restart -- --nocapture` for the generated controls; the measured replay uses the verified input specified in [the contrast report](contrast.md#when-does-curvature-beat-a-straight-line).

**An invisible improvement.** After a constant prefix, cycle steps $(1,0),(0,1)$, with or without a third step $(-1,-1)$. Persistence always pays one. The line pays one then three each time on **both** tapes. Alarm never wakes. Yet adding the change two or three back respectively is perfect once warm. Live costs 3 or 4, Clock 1,360 and Alarm 3,000. The two monitored losses cannot identify which rival would help.

### Which turn did the losses hide?

Call the three steps above $A,B,C$ in order. With no adjacent repeats, a triple either **returns** ($ABA$) or **visits** the third direction ($ABC$). A forward pair has determinant $+1$, a backward pair $-1$. A return flips the sign; a visit keeps it. The signed forecast simply repeats the last answer: copy the step two back for a return, three back for a visit since $A+B+C=0$. That one bit matters: $ABCAB$ and $ACBAB$ reach the same point with the same tail $AB$ and identical alarm losses, but predict steps $C$ and $A$.

**Loss is 3 plus 3 per switch** between return and visit on an uninterrupted tape of at least three such steps. Persistence pays one on each warm-up step. The first forecast is for test tick 3 (overall tick 2,003). A switch costs three because any two distinct steps have squared distance three. Over 3,000 steps, repeating $AB$ or $ABC$ costs **3**; repeating $ABCB$ switches every time and costs **8,994**. Persistence and Alarm cost **3,000** on all three.

The signs describe ordered steps, not full turns between samples. After $ABC$, the forecast $A$ misses same-sign $2A$ by one and reversed $B$ by three. A zero step clears the pattern; a gap also clears the point, so three new steps need four new points. Run `cargo test --locked --offline -p morph-viz --lib learned::signed` for those two controls.

## Which ages does a short ladder never try?

Run the [signed motion replay](contrast.md#can-the-reader-choose-the-sign-and-age) with `cargo test --locked --offline -p morph-viz --lib learned::rungs -- --include-ignored`, Rennes CSV on stdin. The targets are the same 3,000, and the cost is squared contrast error. Four grids up to a ceiling compete through the same `lead`:

- the Padovan **ladder**;
- the ladder plus the **ceiling** itself;
- the ladder plus one **trial** slot;
- **every** age.

The trial slot takes off-ladder ages in increasing order, whatever the data. Each admitted age is scored only on later targets and competes once it has 60 scores. It then leaves unless it is the next forecast or the zone's incumbent. Counting every score from tick one, including warmups and departed trials, a trial costs exactly one more rung. At ceiling 1,000 that is 244,951 scores, against 234,953 for the ladder and 10,002,999 for every age.

**Measured, Rennes.** Each cell gives squared loss in billions / choice changes, plain then zoned.

| Feed, ceiling | Ladder, or ladder + trial | Ladder + ceiling | Every age |
|---|---|---|---|
| Rennes, 700 | 5.956/447, 5.765/16 | same as ladder | 6.027/529, 5.780/21 |
| Rennes, 1,000 | same | 5.708/415, 5.632/19 | 5.722/513, 5.615/30 |
| Rennes, 1,300 | same | same as ladder | 5.596/539, 5.551/36 |

- **The ceiling rung.** It helps only at ceiling 1,000, where it is age 1,000 itself: the subtraction that wins most in hindsight. At 700 and 1,300 it changes nothing, so the bonus belongs to that one age, not to the endpoint. On Rennes every age keeps improving from 1,000 to 1,300.
- **The trial slot.** It never changes a choice on these readings. In 5,000 ticks it scores 83 off-ladder ages, 6 through 98, whatever the ceiling. At ceiling 1,000, 894 ages never get a whole window, including every age near 1,000. They are excluded, not beaten.

**A hidden turn between rungs.** Points repeat a nine-tick loop, then from tick 1,000 a 23-tick loop. Age 23 lies between rungs 21 and 28, and no multiple up to 1,000 is a rung. Every grid is exact just before the turn.

- **Both ladders** never score age 23 and are never exact again. That is exclusion; the ceiling rung's 9,998 extra scores buy nothing.
- **Every age** is exact from 52 ticks after the turn, at age 23. That costs 8,840 extra scores at ceiling 100, or 101,608 at 1,000.
- **The trial slot** had scored age 23 on a whole window before the turn and lost to the nine-tick rung, so it had moved on. That is an admitted method losing. It is exact from 1,041 ticks after the turn, at age 46, for 2,082 extra scores at either ceiling.

## How much of a correction to use?

The [correction replay](corrections.md) keeps the proposals fixed and varies the fraction applied, with no switching fee. It compares a fixed fraction with one refitted on recent errors and measures what happens when that fraction arrives late.
