# Lab sources

Replay [Lab and Stream](views.md) without a browser, supply a cubic or compare the 7 + 14 rays.

## Read Lab addresses without a browser

Send one [fragment](views.md#addresses-and-guided-pictures) per line from
the checkout root. `#` resets. First value wins; `dots` overrides `count`.
`+` means space; `%2B` means plus. Read ordered JSON: `error` makes the
command exit nonzero after the batch, but doesn't affect the next line.
Ordinary [Lab](lab.md) links may drop malformed fields that the pipe rejects.

`pair` and `hole` are binary64 [spacings](lab.md#color-and-spacing).
`null` means unread, not zero. `--centres` adds ordered binary32 triples
before cuts or projection. Count distinct triples on the direct disk and
on the [return from the ball](lab.md#what-does-bend-keep): **128 then 8**.

```sh
rows=$(cargo run --quiet --locked --offline --release -p morph-viz --example lab -- --centres <<'ADDRESSES'
source=golden&dots=128&chart=disk&to=none
source=golden&dots=128&chart=ball&to=disk&compose=1&bend=1
ADDRESSES
) && jq '.centres | unique | length' <<EOF
$rows
EOF
```

Rounded equality alone cannot prove coincidence. To follow a dot, use its
zero-based index in `centres`, not its rank among distinct positions.

Try `#chart=cube&to=ball&compose=1&source=plastic&paint=spin&dots=8192&bend=0.5`.
`spin.mean_z` and `mean_y` average squared distance to each axis before cuts.
Only cube–ball on One sweep gives `spin.volume`. `spin.inertia_z` estimates
unit-density inertia as `volume * mean_z`; it is `null` without that volume,
on golden rays or with remapped turns. For your own function use `--centres`:
replace the squared distance by `f(x,y,z)` and take the same mean. Multiplying
by volume estimates the integral **only if the samples represent uniform
volume**. With `f = 1` it gives volume itself, regardless of coverage.

Add `--arrivals` to list the zero-based indices marked by Crowded, in order.
It does not switch the paint: `arrivals` is `null` without a reading and
`[]` when no dot crowds. It works with `--centres` too. To see the 58 dots
marked on the cylinder but not the square:

```sh
rows=$(cargo run --quiet --locked --offline --release -p morph-viz --example lab -- --arrivals <<'ADDRESSES'
source=plastic&chart=square&to=none&paint=crowded&dots=100000
source=plastic&chart=cylinder&to=none&paint=crowded&dots=100000
ADDRESSES
) && jq -sc '.[1].arrivals - .[0].arrivals | sort' <<EOF
$rows
EOF
```

### Choose intermediate charts

Under **Via**, add sphere between ball and cube. At ½ the
sphere hides depth; the cube still uses the original third share.

```text
#chart=ball&via=sphere&to=cube&dots=128&bend=0.5
#chart=ball&via=sphere+line&to=cube&compose=1&dots=128&bend=1&direction=-1&pace=6&elapsed_ms=1000
```

The second link runs back one leg to the line at ⅔. **Earlier**, **Later**
and **Remove** edit the order. Each leg takes the same time, not the same
distance. All stops share one camera box and one deal: even a later cube
makes Golden use rays from the start. A repeated chart holds for one leg.

Supply one `via` value with one to seven chart names separated by spaces
(`+` in a link). Use a moving source and ordinary endpoint charts.
**Method** changes every leg without changing the stops: **Straight** takes
each dot’s chord; **One sweep** blends the pair’s geometry. Remove all stops
to compare Tilt, shell constraints or a pair-specific clock.

### Sample Progress at a given time

In Lab, choose a **Progress mode** direction and set **Start Progress**,
**Elapsed (ms)** and **Rate**. Share these inputs, not the sampled position
shown by the arrow. **Live or manual** restores the ordinary controls.

```sh
run='#source=golden&chart=ball&to=disk&compose=1&dots=128&bend=0.5&pace=6'
printf '%s\n' "$run&direction=1&elapsed_ms=500" "$run&elapsed_ms=500" \
  "$run&direction=1&elapsed_ms=500" |
  cargo run --quiet --locked --offline --release -p morph-viz --example lab -- --centres
```

The first and third replies match: disk, outgoing rate −1. The middle
refuses the missing direction. At 1,000 ms from `bend=0`, the direct trip has
already reversed; with `via=sphere` it is halfway, on the sphere.

Start `bend` defaults to 0. Supply [Rate](views.md#rate-keyboard-and-snapping)
stop `pace` (0–6), `direction` (`1` or `-1`) and whole `elapsed_ms`
(0–4294967295). Divide outgoing `sample.rate` by `stages` for Progress/s;
it isn't FPS, dot speed or a frame difference. For circle sweeps Auto uses
Low energy to disk, Constant angular speed to ball (camera only).
A still doesn't record direction or travel owed. `pace` alone plays live
in Lab; a sample always recomputes from its stated start.

### Can a query replace the pipe?

Keep the offline pipe. Trunk serves HTML for `?`; a loopback trial returned identical JSON but needed a server and one replay per GET. Hosted queries add deployment, limits, caches and logs: even a refusal can log the input. Fragments stay in the browser. Replace the pipe only for a measured net saving and approved exposure.

### Which plastic leaf owns one third?

```sh
printf '#experiment=tree&tree=%s\n' SS..S.. SS... LS... |
  cargo run --quiet --locked --offline -p morph-viz --example lab
```

Preorder: `.` stops; `S` splits with delays 2,3 and `L` with 1,5. Default `SS..S..`, depth limit 8. `tree-fold`, `pose` and `ortho` only draw.

`counts[t]` counts leaves, not distinct times: the first tree needs two slots at 5. `parity` counts even minus odd arrivals. Neither follows from `value`, which is always `[1,0,0]` in the basis (1, ρ, ρ²) by the [plastic identities](../../docs/math/recurrences/register.md).

The last two trees have the [same counts but different routes for ⅓](views.md#plastic-split-tree). `probe` indexes `nodes` in preorder; `probe_tick` gives the leaf's time. Each node gives branch, depth, accumulated tick and zero-based leaf range `[first,end)`.

**Reuse a shard?** Try `S.SS... S.LS... SS.SS.... SS.LS....`. The first
pair agrees even on `probe_tick` (2). Put each on the left of a new `S`:
counts still match but ticks **9 and 8** straddle an eight-tick deadline.
The key within the shard is now $\rho^2/3$, past its first boundary.
In general, pass $(x-a)\rho^d$ into a shard starting at $a$ with delay
$d$ and add $d$ to the reply. Nesting $(b,e)$ gives $(a+\rho^{-d}b,d+e)$
at any depth since $\rho^{-2}+\rho^{-3}=\rho^{-1}+\rho^{-5}=1$.
For arbitrary keys retain ordered leaf ticks: the widths reconstruct
successive half-open intervals.

**Resume 1/3 without the tree.** `SLL....` and `SLS.S....` both reach
tick 8. Keep `above_third`: 1 if the mark lies strictly past the first
third of its leaf, 0 otherwise. Another `S` finishes at **10 vs 11**.

```sh
printf '%s\n' '8 0' '8 1' | cargo run --quiet -p morph-viz --example lab -- --probe
```

Feed either `S` or `L` reply `[probe_tick, above_third]` back as two
space-separated decimal fields. Impossible pairs and ticks overflowing
the host word give errors. Six `S` or nine `L` steps
return the mark to 1/3 at tick 13, and each clock phase has at most
one reachable position per bit. Without the clock, 22 states distinguish
all futures, three just the next delay. Neither recovers history.
To rewind, [keep the receiver too](../../docs/research/recursive/ring/transfer.md#can-i-pause-a-split-and-still-undo-it).
If neither end comes first, [take both cuts from both ends](../../docs/research/recursive/heartbeat.md#can-two-neighbors-split-an-edge-without-choosing-a-first-end).
See [`Third`](../src/scene/tree.rs); replay `cargo test -p morph-viz --lib scene::tree`.

### How can an empty shell light up?

```sh
printf 'to=cantor&source=crystal&dots=1024&detector=%s&rim=0.0625\n' across up depth |
  cargo run --quiet --release -p morph-viz --example lab
```

`radial` counts centres in the band (0 on all axes); `projected` counts
landings (22 across, 23 up, 18 in depth). Both use $2-3t < r \le 2-2t$,
with `rim` $t$ in units of the outer radius 2 (default 1/16, range 1/65536
to 1/2). [Follow a landing in Lab](lab.md):
a [visibility filter](../../docs/research/cameras/fractional-shadows.md#should-a-visibility-test-discard-any-landings)
would discard a counted dot.

`wide` and `narrow` count projected dots strictly outside the smaller and
larger circles. Their difference is `projected`; `ratio` is `wide/narrow`,
or `null` if `narrow` is zero. The viewer then shows **unresolved**;
`disk` is a separate area ratio for a uniform disk. Finite counts need not obey the
[infinite shell bound](../../docs/research/cameras/fractional-shadows.md#can-a-shell-shadow-pass-for-a-uniform-disk).

## Read the Stream summary

In the [ports demo](views.md#stream), row 3 breaks the copy but not the constant port or sum. Even with Error set, one mismatch cancels that advice.

Use **Aligned rows** only for simultaneous readings: 2–10 whole counts per tick. Forecasts read in arrival order.

**Rows** `clock 1 channels 2 3 4 scale 100000` picks one-based columns and scales before rounding. Blank Rows reads a number sequence. Missing or bad counts restart their channel; skipped ticks break all channels. Inspect skipped lines, off-clock rows and gaps before scoring.

Without a clock (`channels 1 2 3`), start at the first readable channel; every later nonblank line advances a tick. Commas, semicolons and tabs preserve empty fields. For spaces use `?`.

Supply fields once. The first forward step sets cadence; duplicate or decreasing times are off-clock. A row cannot take the run past 1,048,576 ticks, including gaps.

Verdicts and colors precede learning. **Issued/kept** counts forecasts after learning or a [delay return](tones.md#what-stream-learns), and matches on the next sample. Demo: the new third-turn law has issued one at 495 samples, two with one kept at 496. Fitting stored words never issues forecasts retroactively.

**Parts.** Open `#view=stream&stop=0&laws=-1+1+0+-1+1` to see a steady level, an alternation and a sixth turn. Each line gives the coprime parts of one law (`experimental::polynomial::CoprimeSplit`) and the first return of each within 12 ticks (`polynomial::cadence`). The sixth turn gives `3 ticks ×-1`: its sign flips after three ticks. A repeated factor returns only if its full power does. **Unsplit** means one block; **refused** means the search did not decide.

[Parts](views.md#stream) sum exactly to the newest sample within each window. Across windows, each follows its block’s law if the recurrence holds exactly. Passing **Error** is not enough. Stream reports how many samples split and when exact arithmetic runs out.

Try `-1 0 1` alone (repeat after two), **Learn** off, **Error** 1. Both `5 1 5 1 1 5` and `1 5 1 5 1 5` end at level 3 plus alternation 2 and predict 1. Append 2. Only the first run, returning from a delay shift, issues another forecast (5). Its parts are now `7/2` and `−3/2`: they sum to 2, but the level changed and the alternation did not simply flip sign.

**Direction.** `polynomial::reciprocal` reverses each law, not the run. One channel's pure turn cannot tell direction; a second port at a known offset could. Padovan's numbers teach x³ − x − 1 forwards and x³ + x² − 1 backwards. An oldest coefficient other than ±1 (doubling: x − 2) prevents a whole-number reverse led by 1.

Constant 7 fits x − 1, (x − 1)(x³ − x − 1) and (x − 1)(x − 2). Only the first is its own reverse. The other two establish neither time direction nor which channel leads.

To compare laws at a fixed [history budget](attention.md#what-if-only-the-history-size-is-known), use the library replay rather than a viewer control.

## Start a live Stream

In **Stream → Feed → events**, check **Address** and leave **Run** on. Only **Connect to events** opens `text/event-stream`, starting fresh so forecasts never score across a gap. Pausing, hiding the tab, navigating or changing feed or address disconnects.

## Stop a Stream replay at the same sample

**Stop after** counts samples, not rows. Open these fragments in [Stream](views.md#stream) or run:

```sh
printf '%s\n' '#view=stream&feed=ports&stop=11' '#view=stream&feed=ports&stop=12' \
  '#view=stream&stop=8&laws=-1+1&learn=0' |
  cargo run --quiet -p morph-viz --example lab -- --stream
```

Samples 11 and 12 bracket the broken copy.

`stop` takes decimal digits from 0 to 1048576. Clear it to continue. With no
`feed` the demo runs indefinitely, so the command requires a stop. As in Lab,
first value wins. Invalid bounds, bad or empty feeds, paused addresses, local
text and events give an error line, not a substitute feed.

Use the viewer’s Laws, Learn, Error, chart (`shape`), color (`hue`), weights,
total controls. Rate changes only pace. Read `count` and `summary`;
`--centres` adds points.

For the [wave chart](views.md#stream), `shape=wave&lag=6&wrap=100`
sets the turn in ticks (multiples of three from 3 to 2880, default 6) and
the fold percentage (0 to 100, default 100).

### Which delay comes closest to repeating?

Per channel, minimize the [mean square of a return](../../docs/research/phase/two-tones.md#the-mean-square-of-a-return) over the latest 4,096 ticks. Test delays 1 through half the length, capped at 512; ties favor shorter delays. Missing ticks keep their place but form no pair. `exact`: all pairs agree; `too few samples`: no pairs. Even extreme 64-bit counts cannot wrap.

**Measured** in `lab --stream` and the viewer:

| Address | Closest return |
|---|---|
| `#view=stream&stop=1` | delays 1 to 0: too few samples |
| `#view=stream&stop=100` | delay 6 exact over 94 pairs, the demo's sixth turn |
| `#view=stream&stop=1000` | delay 24, RMS 3.612 over 976 pairs |

It inspects a prefix; it is not a forecast test and counts no sources. `cargo test -p morph-viz --lib stream::closest` compares every window of a sliding feed, with gaps and extreme counts, against direct counting.

## Read a pair of turns given as two whole steps

No address names a pair of turns the library does not deal, such as plastic's
[rounder pair](../../docs/research/phase/flat/turns.md#the-best-pairs-found-in-each-ring).
With `--steps` the same command reads rows instead of fragments:

```sh
printf '%s\n' 'square 100000 11011127441783533340 4736543376140954879' |
  cargo run --quiet --release -p morph-viz --example lab -- --steps
```

A row is `square` or `cylinder`, a count from 16 to 4,194,304, then two whole
steps on the 2⁶⁴ circle in decimal, digits only. Dot `i` turns by `i` times
each step, cut to 53 bits as `cover::powers` cuts its own. The answer adds
`chart`, both `steps` as strings, and `arrivals`: every crowded dot's index
from zero, in increasing order. It measures the resting chart's binary32
centres, not the flat page's binary64 places.

Plastic's own steps answer figure for figure as its address does. The row
above answers 14,322 crowded dots and a closest pair of 0.6225 spacings, as
the flat page has them (measured by
`cargo test --release -p morph-viz --example lab -- --ignored the_rounder_pair_reads_as_the_flat_page_has_it`).

### How far apart are the drawn centres?

The [proved floors](../../docs/research/phase/flat/turns.md#stored-steps-at-the-edge) apply only to the unwarped square, with no transport, from 16 to 4,194,304 dots. They do not rank the pairs.

At norm 185 and 21 dots, reversing the first step blocks the origin's shortcut to dot 20: `pair` **.73764491** instead of **.60743955**. For all three leaders: `cargo test -p morph-viz --example lab the_drawn_square -- --nocapture`.

```sh
printf '%s\n' 'square 21 4493242186620726811 12020690135616782119' \
  'square 21 13953501887088824805 12020690135616782119' |
  cargo run --quiet --release -p morph-viz --example lab -- --steps --centres
```

## Custom cubics

Both layouts read the same signed 64-bit integers `a b c` for `x³ + ax² + bx + c`, with `c` equal to −1 or 1. The calls take `[c, b, a]`, lowest degree first.

- **Powers of one reciprocal root** (`cubic`) uses `cover::powers`. The turns come from powers of the reciprocal of the largest real root above 1. Try `#source=cubic&coefficients=-2+-1+1&chart=ball&to=none`. A rational root (`-2 -4 -1` has root −1) or failure to certify the turns stops the drawing.
- **Three distinct real roots** (`cubic-rests`) uses `cover::real_rests`, greatest first, then `cover::rests`. Evaluate each candidate’s integer polynomial at all three roots; enumerate in order of last value minus first, before wrapping. Try the 14-gon at `#source=cubic-rests&coefficients=-1+-2+1&chart=ball&to=none`. For `1 -2 -1`, the layout matched crystal’s shares at the ten counts tested from 1 to 1,048,576 and its ball positions at 1,024 dots. This does not replace the crystal preset.

At 64 dots, `0 -1 -1` draws by powers but has only one real root. The roots of `-1 -1 1` are all real, but 1 repeats. Both inputs clear the three-root drawing. For `0 -4294967296 1`, root certification succeeds; the finite-precision placement cannot certify the layout at that count. No refusal switches methods.

The laws `-2 -1 1` and `-1 -2 1` (the 14-gon's) share the crystal's discriminant 49 and its ring. See [laws of one discriminant](../../docs/research/phase/one-ring.md) for the difference.

## 7 + 14 rays

Try `#source=volume-order&chart=ball&to=none&dots=20`. Longitude and height use the first turns of seven and fourteen respectively. **Order** uses volume slot midpoints; `volume-21` and `volume-28` use another first turn, `volume-sum` the cumulative difference modulo one. These three start at the centre. All four coincide on the sphere.

## Fixed plastic disk

On the [fixed disk](lab.md) old dots hold position as **Dots** grows: `#source=plastic-disk&chart=disk&to=none&dots=4096&pose=top`. Plastic by powers uses the same cubic but places dots by two turns.

`experimental::quasicrystal::plastic_disk(n)` orders by the real root and places by the complex root of $x^3=x+1$. See [why a larger window keeps the old dots](../../docs/research/phase/nested-centres.md#a-cubic-dealt-in-the-order-of-its-hidden-reading) and [which centres a scaled disk retains](../../docs/research/cameras/cubic-meanings.md#a-three-coordinate-arithmetic-transformation).

Owner ranks the first coordinate across the diameter and Pair adds the second.

At 4,096 dots the fixed disk gives .704/1.304 for pair/hole against Golden’s .872/1.060 spacings. Golden won both at all five tested counts from 1,024 to 262,144. Replay `cargo test --release -p morph-viz --lib plastic_disk_beside_golden -- --ignored --nocapture`.
