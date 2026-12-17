# Can a deal at rests grow without changing its figures?

**Measured: widening the two windows by different factors steadies typical distances, not the worst cases.** From 90,759 to 1,029,638 dots, the median neighbour and the median local sheet gap each change by at most .005 of a spacing for all seventeen starting ratios. The crystal, which keeps equal widths, changes by .011 and .009 respectively. Over all three counts, including 8,000, the distinction is weaker: the crystal's sheet gap also stays within .015.

Over the three counts, no starting ratio keeps its closest pair within .015 of a spacing and just one keeps its largest hole that steady. The crowded count grows by less than five times a step while the dots grow eleven times, at every ratio and for the crystal. **No ratio beats the crystal on both crowded count and largest hole at all three steps.**

The comparisons use the measured values printed to three decimals below. A change over three steps means the largest minus the smallest, not just the change between endpoints. For the corresponding flat lattice see [why seven and fourteen by powers trade places with the count](trading-places.md).

## The deal

Let $c$ be the heptagon's greatest rest. A dot is a pair of whole numbers $(a,b)$ standing for $ac+bc^2$. Its *reach* is the second reading less the first and its *climb* the third less the first. Keep the first $n$ pairs in order of nonnegative climb whose reach lies in $[-0.5,W-0.5)$. The turn is the first reading modulo one, the height is the reach across this window, and the order is the midpoint of the dot's rank slot.

The lattice of reach and climb has area seven per point. Thus the **nominal** climb width is $H=7n/W$. The last climb kept need not equal $H$: the dealer stops by rank, not at a second edge. The [crystal](ball-bands.md) keeps $W=H=\sqrt{7n}$. Each other row names the **starting** ratio $R=W_0/H_0$, so $W_0=\sqrt{7\cdot8000R}$.

For the unit $u=c^2-2$, write $u_1,u_2,u_3$ for its three readings. At step $j=0,1,2$ use

$$W_j=W_0|u_2/u_1|^j,\qquad n_j=\operatorname{round}(8000\,|u_1|^{-3j}).$$

Before rounding the count, the reach width grows by 4.0489 and the nominal climb width by $|u_3/u_1|$, about 2.8019, since $|u_1u_2u_3|=1$. So the count grows by 11.3448 and the **current** ratio $W_j/H_j$ by 1.4450 per step. The counts are 8,000, 90,759 and 1,029,638.

The replay uses binary64 readings. It refuses a deal if a tested reach lies within $10^{-9}$ of a window edge or if the last climb kept lies within $10^{-9}$ of the next. These are numerical margins, not a proof of exact membership. With equal widths it agrees with the library's crystal to $10^{-9}$ in every share at 5,000 dots.

## The typical figures repeat

The median neighbour is the median, over all dots, of the distance to the nearest other dot. The **sheet gap** is a sampled median, not the widest gap in the ball. Starting at the first dot, the replay samples every $\max(1,\lfloor n/4000\rfloor)$th dot. It fits a lattice to neighbours within three spacings, skipping failed fits, including those whose cell volume differs from one cubic spacing by more than a quarter. Each accepted fit contributes its widest plane gap found with dual coefficients from −3 through 3. Both figures use spacings.

| Starting ratio | Median neighbour at 8,000 | at 90,759 | at 1,029,638 | Sheet gap at 8,000 | at 90,759 | at 1,029,638 |
|---|---:|---:|---:|---:|---:|---:|
| .250 | .927 | .933 | .937 | 1.037 | 1.047 | 1.052 |
| .297 | .929 | .936 | .940 | 1.046 | 1.051 | 1.051 |
| .354 | .934 | .941 | .945 | 1.048 | 1.052 | 1.055 |
| .420 | .944 | .947 | .950 | 1.057 | 1.056 | 1.058 |
| .500 | .946 | .950 | .952 | 1.059 | 1.061 | 1.060 |
| .595 | .943 | .948 | .950 | 1.055 | 1.058 | 1.060 |
| .707 | .935 | .941 | .943 | 1.049 | 1.054 | 1.055 |
| .841 | .931 | .936 | .939 | 1.055 | 1.050 | 1.051 |
| 1.000 | .929 | .934 | .938 | 1.051 | 1.051 | 1.050 |
| 1.189 | .930 | .936 | .939 | 1.050 | 1.052 | 1.051 |
| 1.414 | .935 | .940 | .943 | 1.055 | 1.054 | 1.056 |
| 1.682 | .944 | .946 | .949 | 1.058 | 1.063 | 1.062 |
| 2.000 | .951 | .954 | .956 | 1.063 | 1.067 | 1.068 |
| 2.378 | .950 | .956 | .960 | 1.060 | 1.064 | 1.065 |
| 2.828 | .948 | .954 | .958 | 1.055 | 1.059 | 1.059 |
| 3.364 | .944 | .948 | .950 | 1.046 | 1.052 | 1.053 |
| 4.000 | .938 | .943 | .946 | 1.038 | 1.045 | 1.045 |
| Crystal | .929 | .941 | .952 | 1.051 | 1.055 | 1.064 |

Across all three counts, all seventeen rows stay within .011 for the median neighbour and .015 for the sheet gap. The crystal fails the first comparison (.023) but passes the second (.013). The .250 row has the largest sheet change (.015); the other sixteen change by at most .007. Comparing only the last two counts at tolerance .005, all seventeen pass both comparisons (changes at most .004 and .005), while the crystal passes neither.

At the largest count the median runs from .937 to .960 and the sheet gap from 1.045 to 1.068. The extremes need not occur at the same starting ratios from step to step. The smallest sheet gap is at .250 for the first count and 4.000 for the last.

The equal-width crystal corresponds to a different **starting** ratio at each step: 1, .692 and .479. Its medians, .929, .941 and .952, match those of the nearby rows 1.000, .707 and .500 at those steps. Its sheet gaps, 1.051, 1.055 and 1.064, are within .004 of theirs. **Inferred:** the crystal's changing position among the rows may explain much of the change in its typical figures. This comparison does not isolate the effect of the ball chart.

## The extremes do not

| Starting ratio | Closest pair at 8,000 | at 90,759 | at 1,029,638 | Crowded at 8,000 | at 90,759 | at 1,029,638 | Largest hole at 8,000 | at 90,759 | at 1,029,638 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| .250 | .395 | .349 | .344 | 16 | 44 | 123 | 1.163 | 1.177 | 1.167 |
| .297 | .359 | .390 | .362 | 16 | 35 | 114 | 1.088 | 1.384 | 1.276 |
| .354 | .408 | .374 | .375 | 15 | 36 | 114 | 1.103 | 1.114 | 1.167 |
| .420 | .404 | .398 | .351 | 11 | 34 | 118 | 1.165 | 1.112 | 1.223 |
| .500 | .406 | .406 | .365 | 12 | 29 | 112 | 1.131 | 1.243 | 1.133 |
| .595 | .431 | .398 | .375 | 18 | 33 | 122 | 1.279 | 1.099 | 1.318 |
| .707 | .440 | .406 | .342 | 16 | 34 | 115 | 1.245 | 1.208 | 1.285 |
| .841 | .426 | .412 | .357 | 17 | 32 | 116 | 1.147 | 1.260 | 1.179 |
| 1.000 | .413 | .414 | .388 | 18 | 35 | 116 | 1.088 | 1.126 | 1.167 |
| 1.189 | .400 | .450 | .371 | 12 | 32 | 107 | 1.098 | 1.102 | 1.200 |
| 1.414 | .388 | .472 | .400 | 19 | 24 | 118 | 1.102 | 1.100 | 1.286 |
| 1.682 | .377 | .483 | .461 | 11 | 28 | 108 | 1.100 | 1.220 | 1.169 |
| 2.000 | .367 | .476 | .477 | 12 | 33 | 116 | 1.099 | 1.094 | 1.201 |
| 2.378 | .357 | .499 | .483 | 8 | 34 | 107 | 1.126 | 1.130 | 1.244 |
| 2.828 | .347 | .483 | .419 | 13 | 35 | 127 | 1.125 | 1.121 | 1.164 |
| 3.364 | .338 | .382 | .483 | 11 | 41 | 118 | 1.183 | 1.108 | 1.176 |
| 4.000 | .442 | .489 | .424 | 15 | 49 | 119 | 1.111 | 1.128 | 1.170 |
| Crystal | .413 | .391 | .377 | 18 | 32 | 107 | 1.088 | 1.170 | 1.247 |

A dot is *crowded* when another lies nearer than three quarters of a spacing. Pairs and holes are in spacings.

Along a row the closest pair moves by .026 to .145 and the largest hole by .014 to .296. One row, ratio .250, keeps its hole within the .015 that the typical figures keep; its closest pair moves by .051. The crystal's pair moves by .036 and its hole by .159. Across the ratios the largest hole runs from 1.088 to 1.279 at the first step, 1.094 to 1.384 at the second and 1.133 to 1.318 at the third.

The crowded count is a count, not a share: 8 to 19 at the first step, 24 to 49 at the second and 107 to 127 at the third, beside the crystal's 18, 32 and 107. As a share of the dots it falls at every ratio. At the largest count no ratio has fewer crowded dots than the crystal.

At 8,000 two rows match the crystal's hole of 1.088: the equal-width start 1.000, with the same 18 crowded dots, and .297, with 16. At 90,759 the .297 row is worse on both measures, 35 against 32 and 1.384 against 1.170. Ratio 1.189 ties the crystal's crowded count at the two larger counts with a smaller hole each time, 1.102 and 1.200 against 1.170 and 1.247. At 8,000 it has fewer crowded dots, 12 against 18, but a larger hole, 1.098 against 1.088.

## What this says

- Holding the growth rule fixed while changing the width ratio keeps the two typical figures steady between the larger counts. This needs only the heptagon's three readings.
- Across starting ratios at the largest count, the median neighbour and the sheet gap each span .023 of a spacing. Crowded counts range from 107 to 127.
- **Inferred:** the crowded dots belong to the ball's chart, not to the ratio. Most of the crystal's lie in the caps: 16 of 18, 25 of 32 and 89 of 107.

## Limits

- One unit, three steps, seventeen ratios and counts to 1,029,638. Other units and larger counts are unread.
- The first step is small. Its rows differ most from the later two.
- The deal is made on the test side. The library deals only equal windows.
- Largest hole and closest pair are single extremes. Changing one dot can change either.

## Replay

```sh
cargo test --release --features experimental --lib -- --ignored windows_widened_along_a_unit --nocapture --test-threads=1
cargo test --release --features experimental --lib bands::widen
```

The first prints every row above with the body's sheet gap and the caps' crowded count beside it, in about four minutes. The second checks the test-side deal against the library's crystal.
