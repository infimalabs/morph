# Viewer reference

[Lab](#lab) · [Stream](#stream) · [Credit](#credit) · [Paid](#paid)

Native replay: [Lab](sources.md#read-lab-addresses-without-a-browser) ·
[Stream](sources.md#stop-a-stream-replay-at-the-same-sample) ·
[Pixel checks](../README.md#check). Paths omit `morph::`.

## Addresses and guided pictures

`#view=stream&feed=ports&stop=12` opens three rows. Omit `view` for Lab.
An unknown view stops playback and discards its settings.
Links reset omitted controls. They keep nondefaults, not history, local
files or text over 512 bytes. Edit Samples to share text again.
Use `+` for space, `%` and two hex digits for punctuation, `1/0` for checks.

**Guide → Tour of every view** highlights the current address. Back revisits
the previous stop. The prompt tells you which control to change. A link
restores a recipe: it can load example rows or choose a demo step, but
does not restore a captured window or an issued turn.

Stops marked **supported** name operations from the Rust library.
[Set up the core client](../../docs/rust.md#run-either-client) for its
named replays; the viewer and its native scene tests need the matching
checkout. **Viewer comparison** labels a checkout illustration, not a
library contract; **experimental** names an opt-in operation.

In [Radius test](../README.md#can-a-radius-pick-out-just-the-eight-gold-dots),
**Next point here** cycles through arrivals at one centre, including the
pin. Picking afresh selects the earliest.
**Pin nearest now** resets the group. Links keep the pin, eight neighbours
and their starting distances. Changing source, count or Golden’s generation
method clears the pin.

## Camera, panel and labels

Drag to orbit, Shift- or right-drag to pan, scroll to zoom. Two fingers
pan or pinch. Tap the title to fold the panel; double-click the canvas
to refit beside it (above on phones). **Details** holds the summary and
graphics data; errors and connection status stay visible.

Click Z/Y/X for Front/Top/Side, hollow ends for Back/Bottom/Left,
the lit end to reverse or the centre for Iso. Click Ortho (parallel,
box ends) for Persp (`ortho=0`, cones). Links keep `pose=front`, `top`,
`side`, `back`, `bottom`, `left` or `iso` until you move the camera.
Views remember separate cameras. Dot placements open at Iso.

## Rate, keyboard and snapping

Lab Rate moves selected sliders together (still, then powers of two from
1/32 to 1 unit/s). For **Progress**, one Rate unit is one direct trip or one leg with **Via**.
Every whole unit gets a frame. Walks bounce, resume from edits and skip
unchanged charts and identity Transport. Hidden tabs pause walks and
replays; [live feeds](sources.md#start-a-live-stream) disconnect.

Arrows move 1%, Shift or Page keys 10%. Dragging snaps to ends and middle;
with **Via**, **Progress** also snaps to stops and leg midpoints.

Cantor shells hide and pause **Progress** without forgetting its tick or
amount. **Warp** and **Transport** can still move when Steps are set. A
shared address restores all three ticks. Empty walks and stopped, paused
or inactive feeds leave no frame queued.

## Stack and knife

Stack averages dot colors per pixel. Brightness is $2n/(g+2n)$ for
$n$ dots there and geometric mean count $g$ over covered pixels.

**Clip scene** hides dots, lines and labels before projection; it does not
change distances in the full scene. Across, up and depth
trim the high side (0 keeps all, ½ keeps half, flat axes unaffected).
Cut snaps to golden and both plastic turns.

Keep or remove a cylinder along depth, across or up. **Pick centre** faces
the bore; tap or enter percentages on the transverse axes. Reset gives
50% on each. Cut scales the farthest rim distance (half radius at ½ on a
centred ball) or the farthest corner for full boxes. Keep at 1 or remove
at 0 to keep all.

## Frame timing and scripting

Input queues one rebuild, camera motion only a redraw. Set a control,
dispatch `input`, wait for `morph.state().queued` to clear. Read vertex
counts, bounds, channel extrema and means, eight sample points, labels,
readout and Wasm bytes (`memory` capacity, `live` allocated).
Timing separates library (4,096 calls/sample), layout, upload and GPU
draw; playback samples every thirtieth rebuild. Failed startup stack
counts switch to additive drawing.

## Lab

[Compare sources and paths](lab.md) · [Add stops](sources.md#choose-intermediate-charts) · [Time a walk](sources.md#sample-progress-at-a-given-time)

Orbit changes the observer, not the dots or the state being measured.
By contrast the radius test changes the route through charts while
retaining labels, and **Twin shadows** advances the actual mixer.
Keeping the same eight labels does not guarantee a gap;
[compare the routes](lab.md#what-does-bend-keep) or run the
[checkout replay](sources.md#read-lab-addresses-without-a-browser).
The disk, sphere and square stops start with
[`cover::powers`](../../src/cover.rs); see [Dot placements](lab.md#dot-placements)
for which placements survive a count change. One sweep versus Straight
is a viewer path comparison, not a different cover.

### Twin shadows

**Can the mark predict its next move?** Open **Explore → Plastic · twin shadows** (`#experiment=shadows`). Two different ellipses put their marks at the same point on the Q ruler. Press **+**. Cyan stays put, orange moves. The marks alone can't tell you which will move.

The twin reflects $u$ across the plane perpendicular to $v$ at launch (no change if $v=0$ or **Right-angle launch**). This preserves $2u\times v$ and power $P=t^2+|u|^2+|v|^2$. Each step keeps the area vectors equal, but the powers can separate. The marks show $Q=2u\times v/P$. Drag the cyan ring to change phase (**Phase** if edge-on); drag elsewhere to orbit.

**What should software save?** Try **Detector pair**. The spokes are the real and imaginary parts of three channels, with reference $t$. Both inputs $(t,x,y,z)=(1,1,\pm1+i,0)/2$ give identical [quadrature port powers](../../docs/research/recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere). Press **+** to mix $(x,y,z)\mapsto(y,z,x+y)$. Power differences still agree. Total power is now 2 versus 1, so the same numerator gives radii ¼ and ½. Replay with [`morph_viz::scene::mixer::measure`](../src/scene/mixer.rs): pass $t$, the two triples and the played letters. Keep the ordered spokes to remake the twin; to forecast each mark separately, [keep its ellipse and oriented area](../../docs/research/recursive/dimension-dial.md#what-can-a-shadow-logger-discard), not Q alone.

For a different question, the [paired projection](../../docs/rust.md#paired-projection) keeps three sums to measure energy in a new direction after two channels’ samples expire. Those sums are unchanged if you reorder the pairs together. They cannot replay the mixer.

**Swap one step.** Reset, scrub to 3 and swap plastic T for padded golden G, $(y,x+y,-z)$. Only the underlined step changes. T turns G’s output a quarter turn about x. So before switching T to G, read $-Q_y$ to predict the new $Q_z$; in reverse read $Q_y$. Each radius stays fixed. Advance to 4: now even radii differ between schedules. A camera turn can’t do that. **Clock** replaces the schedule. The [return circuit](../../docs/math/recurrences/steps.md#what-can-forward-switches-undo) restores both pairs at 24.

**Which six coordinates?** With **Detector pair**, try `TG` then `GT` at tick 2. Cyan Q is $(1/4,0,0)$ versus $(0,-2/19,0)$. In the [six-slot register](../../docs/research/recursive/six/walk.md#six-coefficients-one-number) on $1,\rho,\rho^2,\phi,\phi\rho,\phi\rho^2$, multiplying by golden then plastic or plastic then golden gives the same result. No change of basis can make commuting steps depend on order.

**What would a six-ball lose?** Divide both spokes and lift $t$ by $\sqrt P$. Together they give a point on $S^6$. The spokes alone fill a **six-ball**: their squared lengths sum to $1-t^2/P$. This fixes the normalized lift up to sign, enough for every future Q but not the centres. Under **Shape the launch**, set a nonzero lift and **Flip sign**. The centres move. Neither trace changes. Q fills only a three-ball.

At launch, x takes a fraction of $1-t^2$, y a fraction of the rest and z the remainder. The offsets turn y and z relative to x. **Reset launch** restores the [stationary cyan example](../../docs/math/recurrences/steps.md#can-two-turning-triples-give-a-stationary-area). On T alone its power shares stay $\rho^{-3},\rho^{-4},\rho^{-5}$: the [two trees’ common cut](../../docs/research/phase/README.md#walk-one-split-forward-and-back) and the [open arm’s returns](../../docs/math/ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back) with the larger share split again.

### Send an arrow

**Frames · send an arrow** (`#experiment=register`). Each station
reports the gold mark’s last coordinate in its moving frame. Where
does the cyan tip land at R? Show **Station axes**. From Front, rivals
A and B share rings and volume but not outlines. Orbit. Reading 3
picks B. Drag gold or cyan at fixed depth; moving gold may rule out both.

**Carry mark** repeats reports; **Growth line** misses a plane.
**Reset** restores the puzzle. [When do reports suffice?](../../docs/math/recurrences/rulers.md#what-can-one-outside-mark-tell-two-moving-observers)

**Port an alarm.** Open `#experiment=register&reads=3`. S sends
$(1,0,0)$; R gets $(1,0,1)$. Copying $z\ge0.5$ turns it on.
Use $Z-X\ge0.5$ at R. White marks matching cuts, pink the copy.
Try **Alarm** 1 then 1.05: both white dots disappear. Equality
fires; **≈ limit** means a nonzero gap below half a displayed unit.

**Mix at R** goes from identity to $T^3$. Changing mix, mark or
reading count recalibrates; changing sample or **Score** does not.

Orbiting is reversible without new evidence; adapting the alarm to a
changed receiver needs the frame readings. The on/off result alone cannot
reconstruct those readings. This is a checkout example: run
`cargo test --locked --offline -p morph-viz --lib new_reports_retune_the_rule`.

**Drop Y?** At mix 0 use $Z$, at 1 use $Z-X$. At 0.5 try **Start
positions → Send** $(-1,2,0)$ then $(1,-2,1)$. Both give
$(X,Z)=(0,0.5)$ but **R adapt** flips. Save $X+0.5Y$ instead of $X$.

**Can you skip a reading?** At mix 0.5 these share $(X+0.5Y,Z)=(1,0.5)$:

- `#experiment=register&reads=3&receiver=0.5`
- `#experiment=register&reads=3&receiver=0.5&send-x=0&send-y=1`

Keep **Alarm** 0.5. Set **Score** to read past or future $z$.
Compare **S** and **R adapt**, not **R copy**.

| Steps | Score weights | First sample | Second sample |
| --- | --- | --- | --- |
| −4 | 1, 1, −1 | ON | ON |
| −2 | 1, 0, 0 | ON | off |
| −1 | 0, 1, 0 | off | ON |
| 0 | 0, 0, 1 | off | off |
| 1 | 1, 1, 0 | ON | ON |
| 2 | 0, 1, 1 | off | ON |
| 3 | 1, 1, 1 | ON | ON |

The pair settles −4 and 3 but not −1 or 2. At $(0.5,0.5,0)$,
−2 and −1 both reach 0.5. S fires; roundoff can put R at **≈ limit**.
[What to keep for every step](../../docs/math/recurrences/rulers.md#which-future-alarms-can-two-channels-predict).

**Ball → Sheet → Line → Point** and back: S and R adapt agree at
each stop, not necessarily across stops. Sheet and Line complement
each other. Keep labels to return: opposite tips can coincide on
Sheet but straddle the alarm on Ball.

### Plastic split tree

**A** and **B** both finish at ticks 3, 4, 5, but the gold key ⅓
finishes at **5** then **3**. [Replay](sources.md#which-plastic-leaf-owns-one-third):
`counts` alone cannot give `probe_tick`.

Tap a piece or choose its path. **Short** adds 2 and 3 ticks, **Long**
1 and 5. Switching preserves descendants; **Join** removes them.
Links keep the tree, not the selection. **Reset** restores two Short levels.

**Split the gold leaf.** Try Guide’s tick-8 links. **S →** gives
10 or 11 according as ⅓ lies at or before its leaf’s first third
(bit 0) or past it (bit 1). Both arrows forecast even at the depth
limit. Resume with tick and bit in [Lab `--probe`](sources.md#which-plastic-leaf-owns-one-third).

**Join leaf 6 to its sibling.** Guide’s `S.LS...` and `LL..S..`
agree even on ordered ticks 2, 6, 7, 8 and the ⅓ checkpoint. Join
**S 4** or **L 1**: 2, 4, 8 vs 1, 7, 8. Only the latter delivers ⅓ by tick 1.

This is the smallest such tie. Write $S(a,b)=z^2a+z^3b$ and
$L(a,b)=za+z^5b$. With the four leaves labelled in order,

$$S(a,L(S(b,c),d))=L(L(a,b),S(c,d))=z^2a+z^6b+z^7c+z^8d.$$

For real $t$, both weight sums at $z=\rho^{-t}$ decrease and equal 1
only at $t=1$. Adding $2\pi i/\ln\rho$ restores $z$; no phase separates the trees.

Given a leaf with a **known leaf sibling**, keep one bit: which neighbor?
Replace the pair by the earlier tick minus 2 for gap 1, minus 1 for
gap 4. A gap cannot certify siblinghood. Graft either tree at $k$
disjoint sites. Each prefix shifts both equally; all $2^k$ histories
tie. Joining at a differing site separates them, so choosing the site
later costs $k$ bits here. `cargo test -p morph-viz --lib ordered_ticks`.

**Intervals → Chords.** With endpoints and matching fixed, a uniform
fold minimizes motion for each tip: $\int_0^1 |v|^2dt\ge|\int_0^1 v\,dt|^2$,
with equality for constant velocity. One frame fits these straight paths.

The readout measures shape, not speed. At right angles each leaf's
squared length equals its width $m=\rho^{-k}$, with $m^2$ along the width axis.
Read arrivals at double speed once: $Q=\sum_k n_k\rho^{-2k}$ for
$n_k$ leaves at tick $k$. Fold $t$ maps $(m,y,z)$ to $(m,ty,tz)$,
so **Σ length²** is $Q+t^2(1-Q)$.

**Reach ½.** Reset. At 56% the sum falls short; 57% suffices.
For $Q<h\le1$ round $\sqrt{(h-Q)/(1-Q)}$ up to a whole percent.
At or below $Q$ start flat. A single leaf stays at 1.

The sum misses order. A uses ticks 4, 5, 3; B reorders the same vectors to 3, 4, 5.
[Three perpendicular axes](../../docs/research/phase/README.md#walk-one-split-forward-and-back)
suffice here. Deeper leaves need not be mutually perpendicular.

**Which way will it tilt?** Reset. At zero the middle strokes both
give $(\rho^{-5},0,0)$, ignoring position. Nudge the slider: one
tilts toward the first bend, one away. Keep the address (one bit here).

**Leaf rank** counts independent displacements before projection.
Only width remains at zero. Otherwise rank is min(3, leaf count):
children sum to their parent and the first two forks each add a normal.
Triple determinants scale by $t^2$: full rank need not look distinct.
`cargo test -p morph-viz --lib leaf_span`.

### Missing clock ticks

**Clock · missing ticks** (`#experiment=gaps`): eight blue squares pin
measurements. A dashed circle is forced. Drag other circles vertically
or press ↑/↓. **Lift tick** raises green and lowers orange; links pivot
to keep row and column sums zero.

Tap **4**. Badges count loops remaining after each possible trade.
Choose **0**: did the clock match your guess? All gaps are now forced.
Reverse, then trade **10 for 2** and **12 for 5**. Shared posts follow
the selected loop. Trades read the original clock and reset free values.

Read tick $t$ above height $(-1)^t y_t$. From **Y** the row is $t\bmod3$,
column $t\bmod5$. **Details** gives [eight launch coordinates](../../docs/math/golden/icosian.md#which-missing-ticks-still-let-us-detect-or-correct-a-bad-reading):
with a loop, one possibility, not recovered truth.

### Can a moving frame tell time?

In **Explore → Plastic · moving frame** (`#experiment=timing`), unlock
A, B, C and drag **Drift**. Each capture distorts all four arrows together.
Lock again: reading the fourth in the other three cancels that distortion.
Scrub **Capture** to follow the white arrow. The clock always uses locked
coordinates, not screen distances.

Orbit the pyramids. Tips 1 and 2 and the origin form their shared face.
Tips 0 and 3 complete them. Their signed volume ratio is $e^{-2Δ}$:
the references follow $-(I+T)$ and the fourth $-(I+T^2)$, giving
$T-T^2$ with trace $-2$. **Same law** freezes the locked arrow.

At the **Launch** limits volume vanishes. Compare lengths on the axis
(rate $r=ρ^2-ρ$), triangle areas on the plane (rate $2-r$). Separate
gain changes on the fourth arrow invalidate the clock. Beyond the slider,
a whole turn flattens both triangles. [Two calibrated tips](../../docs/math/plastic/modes.md#can-a-moving-frame-tell-time)
still tell time: the arrow points the same way but is shorter.

## Stream

Open `#view=stream&feed=ports&stop=11`. **+1** completes a row and breaks
the apparent copy. [Replay both stops](sources.md#stop-a-stream-replay-at-the-same-sample).

**Snapshot** holds guides on one reading while dots and scores advance.
A new law gets the next snapshot at its first visible forecast. Turn off
**Run** for the latest reading.

Drag the strip or use arrows. Gold brackets locate the reading, white marks
forecast inputs. **Stop here** rewinds a recording to that reading. Test
the dashed guess at the hollow ring with **+1**. **−1** replays one less
sample; **Continue** resumes.

In **Demo 495** the square marks the latest sample. Orbit the last three
readings. Step past **720**: the orange cross marks a miss in the new
frame. At **1296** follow all four inputs along the solid path. Retry
with Learn off.

Try **Waves → Six ticks**. **Turn** tests a proposed period, not a forecast.
Compare raw readings one turn apart: agreement and mean difference cover
the latest turn of pairs, never crossing gaps. Gold is newest.

Each dot averages three equal thirds of an uninterrupted turn ($A,B,C$,
newest first). **Wrap** moves from $A$ against time to
[two contrasts](contrast.md#joining-the-three-channels)
$((2A-B-C)/3,(B-C)/\sqrt3)$ and depth $(A+B+C)/3$ on a shared scale.
A matching sinusoid gives a circle (120° offsets), a constant one point.
Different waves can share these averages. After 32,768 ticks dots and
brackets disappear, but **Stop here** still uses the strip.

Use the generated demo (`experimental::rank::next_word` with `turn::golden`
noise between laws), the Ports demo, [text or a file](sources.md), or
[server-sent events](sources.md#start-a-live-stream).

`experimental::rank::Reader` checks ordered samples against Laws, oldest
coefficient first. It is not the supported [`moment::Gram`](#change-the-direction-after-capture)
reading in the same view. A new sample advances the forecast; a new
direction on a capture does not.

After a miss Learn tries the lowest law inferred on 20 samples (`*`),
then the shortest new [delay](tones.md) $x^q-1$ fitting Error for at least
$2q+24$ consecutive samples. Changing Laws, Error, Learn or weights replays
8,192 samples/frame. See [ports and law parts](sources.md#read-the-stream-summary)
and [switch costs](ports.md). Time draws block contributions as darker dots.

Auto advances from flat time to pairs (arrival in depth) at order two,
triples (newest in depth) at three or higher. Choose a fixed chart to
override. The path joins all $k$ inputs even if a point shows only three.
Chart changes and box doubling redraw all dots. Color by grant (`credit::serve`),
verdict (forecasting law) or owner (cell at `turn::rank(turn::golden(sample), total)`).

### Change the direction after capture

In the Guide, choose **Can two equal energies hide a difference?**
The stop loads four rows in **Stream**. Press
**Capture ports 1 & 2** and leave **Energy cap** at 10. Both port totals are
10. **Sum ÷ √2** gives 18, **Difference ÷ √2** gives 2. Select each to see
which crosses the limit. Lower the limit to 2 to see equality on the
difference. **Port 2 negated** replaces the input and clears
the read; capture again to see 18 and 2 trade places.

Both examples have the same total energy: the normalized sum and difference
split it between them. Alignment changes that split, not the total. The
limit applies to the sum of squares along one unit direction, not an average,
peak or forecast. The example addresses load the rows but do not save a
measurement. To supply your own, use **Feed → text**, leave **Rows** blank and
check **Aligned rows**.

Use the same clock and count units for both ports. A partial row, gap or
overflow withholds the reading. Changing the input or replay position
requires a fresh capture. For a known direction, one running sum suffices.
For a late choice, [`moment::Gram`](../../docs/rust.md#paired-projection)
keeps [three sums](../../docs/atlas/sense.md#sensealign--what-two-records-share).
Changing direction or limit reads only those sums, not the forecast.

### Does the order matter?

Choose **Capture with steps** on each four-row example below. The port
energies stay at 10 and 10, the normalized sum and difference at 18 and 2.
The **Step² cap** of 19 tests the largest squared jump between consecutive
rows, adding the squared changes on both ports.

| Load four rows | Peak step² | Open sweep | Better turn |
| --- | ---: | ---: | --- |
| Original | 20, over | +3 | +90° |
| Middle two swapped | 18, within | −9 | −90° |
| Reversed | 20, over | −3 | −90° |

Reversing keeps every jump length but swaps the two turn errors. Rotate
each row about zero and sum squared distances to its successor. The −90°
error minus the +90° error is four times the sum of consecutive determinants,
so a zero sweep means a tie, not a winding count. There is no closing step.
Only unit-tick acceleration rows give this peak a squared sampled jerk interpretation.

Stream keeps the rows for replay. `moment::Transitions` measures their
order only on request. One row can give energy but no step. If either
measurement overflows, the other can still answer. Neither cap changes
the replay.

Run the [packaged `paired_projection` test](../../docs/rust.md#paired-projection)
for a different window whose rows expire before the probe is chosen. For
the four viewer rows, run `cargo test --locked --offline -p morph-viz --lib paired_read_uses_the_whole_prefix`.

## Credit

Choose **Who gets the next turn after a restart?** in the Guide.
The cells, order and shares in this example stay fixed.
Cyan follows the balance of the next recipient; the dashed line marks a
grant from zero. **Carry** keeps the exact balances;
**Zero** discards them and repeats the original opening.
After one grant **Carry** picks cell 1 and **Zero** picks cell 0.
After two grants both pick cell 0. For `credit::serve`, preserve exact
balances with their cell order and units, not the rounded labels.
Replay this case with `cargo test --locked --offline -p morph-viz --lib credit_restart_repeats_the_opening`.

Choose **Are balances enough to undo an open turn?** and press **Next
step** twice to go from **At the cut** through cancellation and the next offer.
At the cut both histories show `(-4, 4)`, with both turns issued to cell 0.
Cancelling turn 1 at zero measured cost uses its original shares (9:1
versus 7:3); the same new 7:3 offer then picks cell 1 versus cell 0. The
[recipe and replay](../../docs/proofs/recipes.md#corerecipeentitle--resume-an-account-after-demand-changes)
show how to restore verified balances, open tickets and original terms
together. The demo link restores only the selected step, not an account.
Run `decisions::settle` in the [core client](../../docs/rust.md#core-client)
for the same comparison with `credit::Reservations`. The test also
withholds on a restart image with valid shape but changed issue terms.

With widths `5 3 1 1` on a grid of 10, the first unit goes to the first
cell. Its balance falls to −0.5; the others are owed 0.3, 0.1 and 0.1.
The sum stays zero. Each turn `credit::serve` adds the represented shares,
then subtracts one unit from the cell owed most.

Turn runs across, balance in units runs up, and depth separates cells.
Starting at zero on one fixed grid with the same $n$ cells competing every
turn, a cell can be at most $1/2+\cdots+1/n$ behind or $1-1/n$ ahead.
The [proof](../../docs/proofs/credit/serve.md) allows changing
shares. The [native check](#native-checks) follows these four cells for
2,000 turns; [putting cells to sleep](../../docs/research/recursive/idle.md)
changes the bound.

### Search cut after repricing

In **Credit**, open **Search cut after repricing**. With four candidates and
a pinned left size of two, enter prices `2:3`, `1:2`, then `2:5`. Cyan first
marks two, then the inclusive range two to three, then three. Gold stays
at two. Under the last quote, moving the first cut reduces the worst bill
from 10 to 9. Clearing a price withholds the comparison; changing the
candidate count does not move the pin.

[`search::joint_cut`](../../src/search/cut.rs) minimizes both the worst and
the uniform mean bill. At six candidates and prices `100:200`, pin five
to see the same worst bill as the best cuts but a larger mean. A pinned bill
prices the old first cut with fresh optimal continuations, not an old tree.
After an answer, recheck the reached count at the current prices. The
comparison does not include the cost of getting the quote or switching.

In the Guide, choose **Which cheapest cuts meet a motion limit?** Open
**Search cut after repricing** and press **Load 8-target example**.
It sets prices `2:3`, pin four and zero jerk limit. With observations
`4, 4, 4` only four is purple. Change **Oldest** to `5`: only five is
purple. Reprice to `1:1`: four remains best on price alone, but no best
cut meets both constraints. None of these changes moves the pin.

Return to `2:3` and enter `4..5` for **Oldest**. Neither cut is guaranteed
at zero; at one, both are. This intersects the cheapest interval from
`search::joint_cut` with the guaranteed interval from
[`motion::Jerk`](../../docs/rust.md#sampled-jerk); run the linked
`decisions::sampled_jerk` case for the same eight targets. One exact
candidate just needs its widened third difference. Keep the three verified
samples, oldest first, to advance at the next equal tick, not just the
interval. Edits don't advance time. Changing the count clears the
history; replace it if the order or cadence changes. The bound says
nothing about motion between ticks.

### Service horizon

Choose **Five units served. Who’s still active?** in the Guide.
At horizon 2, both batches have 12 total units and have received 5.
Two jobs are active just before 2. Just after, only C remains in the
first batch; B and C remain in the second. At 3, C
alone remains in both. Each job receives up to the horizon in parallel;
this is a forecast, not an allocation or a release.

Choose **bounded durations** and move from 2 to 3 to 8. Two jobs may remain
at 2; C must remain at 3; at 8 even C may already be finished. A question
mark means the job can finish exactly at that horizon. Reorder the bounded
jobs to check that the witnesses follow their names, not their ranks.

The viewer sorts the lower and upper durations separately, prepares
[`clip::Lengths`](../../src/clip.rs) and saves its readings for the ten
ruler positions. It prepares [`search::CapSummary`](../../src/search/cap.rs)
in job order for the identity decision. Replacing the record rebuilds the
readings; moving the ruler does not. For three jobs and one horizon a
direct scan is cheaper than preparing an index.

In the same comparison, switch **Service plan** to **Shared pool · longest first**.
Start over from the original durations, not the leftovers. Set **Extra work for A**
to 5: both batches spend a fresh pool of five divisible units on the longest
remaining jobs, splitting ties equally. A gets exactly one unit in the first
batch (**No**) and one and a half in the second (**Yes**). At 4 neither clears
one; at 6 both do. The horizon remains a separate control when you switch back.
This plan neither issues a grant nor releases work.

With A starting at one, giving it one unit after adding $T>0$ leaves it at
height $T$. The cost to get there is the original total minus the total
clipped at $T$, plus one for A. The five-unit pool must **exceed** that cost.
At zero, A cannot get more than its one unit of work. On the bounded record,
at 5 the cost can be either 4 or 5, even after reordering the jobs, so the
viewer cannot decide. Each endpoint uses its own total and clipped total.
The coincident record starts A at zero and does not offer this comparison.

For one plan, directly lower the longest jobs to the next tie or until the
pool is spent. The ruler instead reuses the prepared clipped totals
from the original jobs; the named A starts at one and only its added work
changes between queries.

Run `decisions::service` in the [core client](../../docs/rust.md#core-client)
for those same exact jobs and a direct scan. The
[rendered comparison](../tests/service.html) and
`cargo test --locked --offline -p morph-viz --lib scene::service::`
check both service plans, including bounded durations.

## Paid

Drag the ring across the grid or set **Prior** and **Correct**. The two
rates are counts out of 128. Compare the white bar (decide now) with
the reply’s loss in cyan plus its fee in gold. Orbit to see the saving
before the fee as a white gap in depth. **Try first buy** moves the
ring to the first worthwhile accuracy at this prior. Step **Correct**
down once to see the decision reverse. If even a perfect reply wouldn’t
pay, that prior has no point on the dashed edge.

Choose **Is a perfect reply worth buying?** in the Guide. It loads
equal priors, perfect accuracy and an error cost of 100 either way.
Acting without a reply costs 50 on average. A perfect reply saves all 50:
buy at **Fee** 49, stop at 50. A reply right half the time saves nothing,
even if free. [`paid_read::price_read`](../../src/paid_read.rs) requires a
strict saving; a quote does not authorize a purchase. Run
`cargo test --locked --offline -p morph-viz --lib no_table_is_bought`
for this fixture, or [run the packaged paid-read test](../../docs/rust.md#paid-read)
for a fee tie with a reply that can time out.

Across is the prior probability of world 1 (0 to 128 parts in 128), up
the reply's accuracy in either world (64 to 128). Each of the 8,385 tables
has two depths: best expected loss now (pale) and after the reply **before**
its fee (wide, green to buy or blue to stop). Their separation is the saving.

## Native checks

From the checkout root, run these checks of scene data, or keep just the
filter for one view. Check [rendered pixels](../README.md#check) separately.

```sh
cargo test --locked --offline -p morph-viz --lib -- \
  scene::lab:: scene::stream::tests:: scene::tests::credit_balances scene::paid::tests::
```
