# Which cubics cover the ball well

This page deals every law $x^3 + ax^2 + bx + c$ with whole $a$ and $b$ from $-4$ to 4 and $c$ of $-1$ or 1 on the still ball, and reads each cover as [supersilver beside the crystal](ball-bands.md#what-is-read) reads one: the same chart, the same four counts, the same body and the same five figures.

Enter `a b c` in the Lab's cubic field. Crystal's $x^3 + x^2 - 2x - 1$ is `1 -2 -1`; $x^3 - 2x^2 - 4x - 1$ is `-2 -4 -1`.

A law is read two ways. **By powers** is the Lab's reading: dot $i$ turns by $i/r$ and $i/r^2$ for the law's real rest $r$ above one, and the library refuses a law without one. **At rests** is the crystal's reading, `cover::rests` at the law's three real rests, greatest first, for a law that has three apart.

Run the full box survey in release mode:

```sh
cargo test --release --features experimental --lib every_cubic_in_the_box_prints_its_ball_cover -- --ignored --nocapture
```

## The box

The box holds 162 laws.

**Proved.** A cubic that factors has a rest that is a fraction. With whole coefficients and a leading one that rest is whole and divides the last term, so it is 1 or $-1$. A law of the box therefore factors exactly when $a + b + c = -1$ or $a - b + c = 1$. Thirty do and 132 do not.

**Measured.** Of the 132, the library reads 52 by powers and refuses 80, each of which has no real rest above one. Forty have three real rests apart, and the library reads every one of them at its rests at all four counts. Sixty-nine are read neither way. With the Lab's crystal that is 93 readings. A **place** below is one more than the number of distinct figures that print better among those 93; each list holds 66 to 78 distinct figures.

## A law that factors

**Proved for the real turns.** Let a law be $(x \mp 1)(x^2 + kx + e)$ with $e = \pm1$, and let $r>1$ be a rest of the quadratic. Then $1/r = -e(r + k)$ and $1/r^2 = kr + k^2 - e$. Up to whole turns the first is $-er$ and the second is $kr$, so the second turn is $-ke$ times the first. The directions lie on $|k|$ arcs from pole to pole, and the dots on the cones over them. For `-2 -4 -1` $= (x + 1)(x^2 - 3x - 1)$ the height share is $-3$ times the turn modulo one. The replay’s [`cover::powers`](../../../src/cover.rs) rounds each step independently to the nearest odd multiple of $2^{-64}$, so the relation need not hold exactly on the stored clock.

**Measured.** The Lab draws nothing for a law that factors. The replay marks each one and deals it at 4,096 and 16,384 dots, by powers where its quadratic has a rest above one and at its rests where it has three apart. Ten of the thirty are read neither way.

| `-2 -4 -1` | Closest pair | Crowded | Median neighbour | Largest hole |
|---|---:|---:|---:|---:|
| by powers, 4,096 | 0.222 | 4,091 | 0.244 | 6.564 |
| by powers, 16,384 | 0.157 | 16,377 | 0.213 | 10.416 |
| at rests, 4,096 | 0.048 | 4,062 | 0.075 | 3.569 |
| at rests, 16,384 | 0.038 | 16,273 | 0.059 | 4.119 |

Its median neighbour and its largest hole are worse than those of all 93 readings at both counts, in both of its readings, and so is its closest pair at rests. Its closest pair by powers is above two of the 93 at 4,096 dots and one at 16,384. By powers its hole grows by 1.587 as the count grows fourfold. That is the cube root of four, so the hole keeps its size as a share of the ball: the space between the cones never fills.

The other laws that factor read alike. At 16,384 dots their closest pairs by powers are 0.154 to 0.204 and their holes 7.9 to 13.8 spacings; at rests their closest pairs are 0.028 to 0.096 and their holes 3.0 to 15.9. No law that does not factor has a hole above 2.5 spacings at either count. A sheet gap is read only where a dot's neighbours hold one dot to a cubic spacing, which few or none of these dots do, so it is not a figure of these covers.

## The best three by powers

Whole ball:

| Figure | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Closest pair | `-1 -3 1` 0.584 | `0 -4 1` 0.576 | `0 -3 -1` 0.556 | `0 -1 -1` 0.532 |
| | `-2 0 -1` 0.579 | `0 -3 -1` 0.556 | `-2 1 -1` 0.546 | `1 -3 -1` 0.508 |
| | `0 -4 1` 0.576 | `1 -3 -1` 0.554 | `0 -1 -1` 0.532 | `0 -3 1` 0.503 |
| Median neighbour | `2 -4 -1` 0.941 | `1 -4 1` 0.955 | `-4 3 1` 0.925 | `-4 -1 1` 0.929 |
| | `-2 -2 -1` 0.890 | `-4 -1 1` 0.919 | `-4 -1 1` 0.900 | `-4 2 -1` 0.910 |
| | `-2 1 -1`, `-1 -1 -1` 0.885 | `0 -3 1` 0.901 | `-1 -1 -1` 0.873 | `-2 1 -1` 0.902 |
| Largest hole | `-4 -1 1` 1.116 | `0 -1 -1` 1.125 | `2 -3 -1` 1.136 | `0 -1 -1` 1.126 |
| | `-2 1 -1` 1.122 | `0 -4 1` 1.129 | `-2 1 -1` 1.141 | `-2 -3 1` 1.163 |
| | `0 -1 -1` 1.125 | `1 -3 -1` 1.133 | `0 -3 1` 1.157 | `-4 0 -1` 1.192 |
| Sheet gap | `-2 -2 -1` 1.044 | `1 -4 1` 1.049 | `-1 -4 -1` 1.051 | `-4 -1 1` 1.075 |
| | `-2 -3 1` 1.058 | `0 -3 1` 1.057 | `-4 3 1` 1.067 | `-4 2 -1` 1.086 |
| | `2 -4 -1` 1.068 | `-4 -1 1` 1.064 | `1 -4 1` 1.103 | `-2 1 -1` 1.087 |

Body:

| Figure | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Closest pair | `-1 0 -1` 0.712 | `-1 0 -1` 0.712 | `-1 0 -1` 0.701 | `-1 0 -1` 0.701 |
| | `-1 -2 1` 0.691 | `-1 -2 1` 0.691 | `-1 -2 1` 0.691 | `-1 -2 1` 0.691 |
| | `-1 -1 -1` 0.679 | `-2 1 -1` 0.671 | `-2 1 -1` 0.671 | `-2 1 -1` 0.671 |
| Median neighbour | `2 -4 -1` 0.944 | `1 -4 1` 0.972 | `-4 3 1` 0.934 | `-4 -1 1` 0.937 |
| | `-2 -2 -1` 0.911 | `-4 -1 1` 0.927 | `-4 -1 1` 0.905 | `-4 2 -1` 0.914 |
| | `-1 -1 -1` 0.903 | `0 -3 1` 0.911 | `1 -4 1` 0.882 | `-4 -3 -1` 0.910 |
| Largest hole | `-4 3 -1` 1.069 | `0 -4 1` 1.057 | `2 -3 -1` 1.038 | `-2 1 -1` 1.060 |
| | `-3 2 -1` 1.094 | `0 -3 1` 1.069 | `-1 -1 -1` 1.079 | `3 -4 -1` 1.076 |
| | `-4 2 -1` 1.101 | `-1 0 -1` 1.093 | `-3 -1 -1` 1.084 | `0 -4 1` 1.087 |
| Sheet gap | `-2 -2 -1` 1.035 | `1 -4 1` 1.046 | `-1 -4 -1` 1.048 | `-4 -1 1` 1.063 |
| | `-2 -3 1` 1.057 | `0 -3 1` 1.054 | `-4 3 1` 1.057 | `-4 2 -1` 1.079 |
| | `-2 1 -1`, `2 -4 -1` 1.067 | `-4 -1 1` 1.060 | `1 -4 1` 1.089 | `-2 1 -1` 1.080 |

Plastic is `0 -1 -1`, supergolden `-1 0 -1` and supersilver `-2 0 -1`. `-2 1 -1` is the law of plastic's square, and `-1 -2 1` is [the fourteen-gon's](#the-fourteen-gons-law).

**Proved** on the [closest pairs page](closest-pairs.md): read by powers, a larger count keeps every dot of a smaller one, so a closest pair in spacings can hold or fall and cannot rise. **Measured:** none of the 52 rises. Sixteen hold their whole-ball pair at all four counts, and plastic's 0.532 is the greatest of those; forty-six hold their body pair.

- **Closest pair, whole ball.** The lead changes at every count because each leader falls: `-1 -3 1` from 0.584 to 0.497, `0 -4 1` from 0.576 to 0.346, `0 -3 -1` from 0.565 to 0.484. Plastic holds and leads at 262,144. Supersilver falls from 0.579 to 0.459. `-2 1 -1` holds 0.546 to 65,536 and reads 0.331 at 262,144.
- **Closest pair, body.** Supergolden leads at every count, falling once from 0.712 to 0.701. The fourteen-gon's law holds 0.691 and `-2 1 -1` holds 0.671.
- **Median neighbour, largest hole and sheet gap.** No law keeps a place in the best three at all four counts on any of the three, whole ball or body. `-4 -1 1` keeps one at three counts for the median neighbour and two for the sheet gap, with a whole-ball closest pair that falls from 0.357 to 0.181. Plastic keeps one at three counts for the whole-ball hole, at 1.125 to 1.126, and reads 1.232 at the fourth. These figures swing as [supersilver's do with radius](ball-bands.md#why-the-sheets-move-together), so a law's place at one count says little about the next.
- **Crowded dots.** Every one of the 52 has at least 3,808 at 262,144 dots; that least is `-2 1 -1`.

## The best three at rests

Whole ball. The crystal is the Lab's crystal, `1 -2 -1` at its rests:

| Figure | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Closest pair | `-1 -2 1`, `1 -3 -1` 0.686 | `-4 -1 1` 0.656 | `3 -1 -1`, `-4 -1 1` 0.602 | `3 -1 -1` 0.633 |
| | `-4 -1 1` 0.656 | `3 -1 -1` 0.647 | `1 -3 -1` 0.581 | `4 -1 -1` 0.629 |
| | `1 -4 -1` 0.646 | `1 -3 -1` 0.612 | `-4 0 1` 0.568 | `1 -4 -1` 0.596 |
| Median neighbour | `-1 -2 1` 0.944 | `-1 -2 1` 0.944 | crystal 0.947 | `-1 -2 1` 0.946 |
| | crystal 0.937 | crystal 0.930 | `-1 -2 1` 0.938 | crystal 0.942 |
| | `3 -1 -1` 0.907 | `0 -4 1` 0.898 | `-2 -4 1` 0.933 | `4 0 -1` 0.908 |
| Largest hole | `0 -3 -1` 1.104 | `-1 -3 1` 1.104 | `-2 -3 1` 1.096 | `-2 -4 1` 1.110 |
| | crystal, `0 -3 1` 1.118 | `0 -3 1` 1.120 | `0 -3 1` 1.112 | `0 -3 1` 1.126 |
| | `-1 -3 1` 1.127 | `0 -4 -1` 1.122 | crystal, `-1 -2 1` 1.113 | `0 -3 -1` 1.128 |
| Sheet gap | `3 -1 -1` 1.033 | crystal, `-1 -2 1` 1.042 | `-2 -4 1` 1.041 | `4 0 -1` 1.047 |
| | crystal 1.037 | `-1 -3 1` 1.080 | `-1 -2 1` 1.049 | `-1 -2 1` 1.049 |
| | `-1 -2 1` 1.063 | `0 -4 -1` 1.082 | crystal 1.060 | crystal 1.055 |

Body:

| Figure | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Closest pair | `0 -3 -1` 0.794 | `1 -3 -1` 0.709 | `-3 -1 1` 0.719 | `0 -3 -1` 0.695 |
| | `-1 -2 1` 0.762 | `0 -3 -1` 0.707 | `1 -3 -1` 0.718 | `1 -4 1` 0.682 |
| | `-1 -3 1` 0.748 | `0 -4 1` 0.688 | `0 -3 -1` 0.702 | `-3 -1 1` 0.680 |
| Median neighbour | `-1 -2 1` 0.946 | `-1 -2 1` 0.945 | crystal 0.948 | `-1 -2 1` 0.947 |
| | crystal 0.938 | crystal 0.929 | `-2 -4 1` 0.947 | crystal 0.943 |
| | `3 -1 -1` 0.914 | `0 -4 1` 0.903 | `4 -1 -1` 0.945 | `4 0 -1` 0.916 |
| Largest hole | `2 -4 -1` 1.089 | `1 -4 -1`, `4 -2 -1` 1.079 | `-2 -3 1` 1.048 | `-2 -4 1` 1.067 |
| | `-3 -2 1` 1.092 | `-1 -3 1` 1.081 | `0 -4 1` 1.061 | `4 -1 -1` 1.075 |
| | `4 -2 -1` 1.094 | `-1 -2 1` 1.088 | `1 -4 -1` 1.083 | `1 -3 -1` 1.078 |
| Sheet gap | `3 -1 -1` 1.028 | crystal, `-1 -2 1` 1.042 | `-2 -4 1` 1.039 | `4 0 -1` 1.042 |
| | crystal 1.037 | `0 -4 -1` 1.077 | `-1 -2 1` 1.050 | `-1 -2 1` 1.050 |
| | `-1 -2 1` 1.067 | `-1 -3 1` 1.086 | crystal 1.061 | crystal 1.057 |

Some laws print the same figures as another at every count, and the tables name one law for each such set:

| Named | Prints the same |
|---|---|
| crystal | `1 -2 -1`, `4 3 -1`, `-2 -1 1`, `3 -4 1` |
| `-1 -2 1` | `-3 -4 -1`, `2 -1 -1`, `-4 3 1` |
| `0 -3 -1` | `-3 0 1` |
| `0 -3 1` | `3 0 -1` |
| `1 -4 1` | `4 1 -1` |
| `-1 -4 -1` | `-4 1 1` |

[Laws of one discriminant](one-ring.md) proves the two sets of discriminant 49: that ring's six orders of rests deal two covers, and a whole-number sign says which a law deals. The sets of discriminant 81 and 169, squares too, are measured here and not put through that proof. A row here is the greatest-first order alone. For a discriminant that is not a square the other five orders deal other covers, and the four laws of discriminant 148 print the figures of four of the six orders which that page reads from the ring of `1 -3 -1`.

A cover read at rests is dealt afresh at each count, so its closest pair can rise as well as fall.

- **Median neighbour and sheet gap.** Among the readings at rests the two covers of discriminant 49, the crystal and `-1 -2 1`, are first and second on the whole-ball median neighbour at every count, at 0.930 to 0.947, and both are in the best three on the sheet gap at every count. No other reading at rests is in the best three of either at more than one count.
- **Closest pair.** The crystal's own is 0.365 to 0.468 in the whole ball, places 28 to 55. `3 -1 -1` reads 0.634, 0.647, 0.602 and 0.633: it rises and falls and is in the best three at three counts. `-4 -1 1` holds 0.656 and falls to 0.602 and 0.583. In the body `0 -3 -1` falls from 0.794 to 0.695 and is in the best three at every count.
- **Largest hole.** `0 -3 1` reads 1.118, 1.120, 1.112 and 1.126 in the whole ball, second at every count. The crystal reads 1.113 to 1.273.
- **Crowded dots.** At 262,144 dots the counts jump from at most 267 to at least 13,369 between discriminants 148 and 169. The cutoff comes from the ring's norm, as follows.

## Why crowding jumps between 148 and 169

**Proved for the unsheared tangent lattice, not the counted ball.** Let a monic irreducible cubic with integer coefficients have three real roots, in the order used to deal the dots. Write $D$ for the polynomial discriminant. For a nonzero whole combination of $1,t,t^2$ let $u,v,w$ be its readings at the roots. Their product is a nonzero integer: it is the determinant of multiplication by that element in this basis. The product of the three root differences in absolute value is $\sqrt D$, so the strip width for $n$ dots is $W=\sqrt{n\sqrt D}$.

At radius $r>0$ and sine $p>0$ of the polar angle in the unit ball, let $s=(4\pi/(3n))^{1/3}$ be one spacing. The [local stretches](../../math/bend-motions.md) per turn, raw reach and raw climb are

$$A=2\pi rp/s,\qquad B=2r/(Wsp),\qquad C=1/(3r^2Ws).$$

Indeed one turn goes around a circle of radius $rp$, a height share changes the cosine twice as fast, and the volume share is $r^3$. Thus $ABC=1/\sqrt D$. Apply those stretches directly to the three readings. By the arithmetic–geometric mean,

$$\|(Au,Bv,Cw)\|\ \ge\ \sqrt3\,(|uvw|/\sqrt D)^{1/3}\ \ge\ L=\sqrt3/D^{1/6}.$$

The survey calls a dot crowded below $3/4$ spacing. **The floor first allows this when $D>4096/27=151.70\ldots$**. Up to four times that discriminant only a unit ($|uvw|=1$) can get through. This is a condition on the ring with its chosen basis of powers, not on how the library finds the next dot.

An actual unit gets through in the body at 169. For `1 -4 1`, multiplication by $10+t-6t^2$ has determinant $1$. **Measured** at $n=262{,}144$: its three readings are about $-0.00292335,9.82379,-34.82087$. Set $d=D^{-1/6}$, $r^2=|w|/(3Wsd)$ and $p=sd/(2\pi r|u|)$. These give $r=0.7661$, $p=0.7612$. All three stretched magnitudes then equal $d$, so the floor is attained there and an open region around it fits below the cutoff.

**Measured.** Before calling the strip walk, sample equal-volume midpoints in $r^3$ and absolute cosine. At each, take the shortest stretched ring step. Count the fraction below $3/4$, then compare it to the fraction of dots actually crowded, using the same [ball and neighbours](ball-bands.md#what-is-read) as the survey. No parameters are fitted.

```sh
cargo test --release --features experimental --lib the_crowded_threshold_at_rests -- --ignored --nocapture
```

The replay enumerates $h+jt+kt^2$ up to sign. For a step below one spacing each reading is bounded by the reciprocal of its smallest stretch on the grid. This forces $|u|<1/2$, fixing $h$ by rounding. Subtract the first reading from each of the other two and divide by the corresponding root difference to bound $j+k(t_1+t_2)$ and $j+k(t_1+t_3)$, hence $j,k$. The search uses floating roots; the table is not a bound on the continuous minimum.

Ranges over the 40 qualifying laws, greatest root first. The grid column is a percentage of the $192^2$ sample, the last column a count out of 262,144. The final four rows test additional laws outside the box. `-1 -4 2` is not a Lab entry: the constant is 2 and none of $\pm1,\pm2$ is a root.

| $D$ | Law if outside | $L$ | Grid below cutoff (%) | Crowded dots |
|---:|---|---:|---:|---:|
| 49 | | .9054 | 0 | 49–51 |
| 81 | | .8327 | 0 | 51–64 |
| 148 | | .7531 | 0 | 144–267 |
| 169 | | .7366 | 7.44–13.30 | 21,514–38,177 |
| 229 | | .7003 | 4.99–29.52 | 14,596–81,354 |
| 257 | | .6869 | 9.51–27.76 | 27,625–78,261 |
| 321 | | .6619 | 5.60–31.87 | 16,410–88,625 |
| 469 | | .6214 | 4.68–68.33 | 13,369–184,862 |
| 697 | | .5817 | 50.20–73.89 | 136,938–197,502 |
| 316 | `-1 -4 2` | .6637 | 14.37 | 43,569 |
| 361 | `-5 2 1` | .6491 | 55.46 | 152,207 |
| 404 | `-5 1 1` | .6370 | 49.12 | 133,695 |
| 473 | `-5 0 1` | .6205 | 38.29 | 104,548 |

**Where it fails.** The shortest step on the fine grid was within .00038 of $L$ for every law. But the floor says nothing about how much of the ball admits a short step. At 469 alone the crowded count varies nearly fourteenfold. The grid tracks that variation: changing from $128^2$ to $192^2$ moved the fraction by less than one percentage point. The finer grid **underestimated** every counted fraction, by at most 2.61 percentage points across the 44 laws.

The actual deal uses $v-u,w-u$ for reach and climb, replaces climb by rank, clips to the window and measures a chord, not a tangent. Thus even below the threshold some dots crowd. The jump already appears without the library's step list; this comparison does not separate the remaining errors or predict a count at another size.

## Discriminant 169 beside 49 at the poles

In the Lab `-1 -4 -1` at its rests looks as even as the crystal, at the poles too. It is not the crystal's ring. Its discriminant is $169 = 13^2$: `1 -4 1` is the cubic of the 13-gon's three periods, a known result not proved here, and `-1 -4 -1` is that law with the sign of $x$ turned. Both have three real rests. The box holds two covers of 169 at rests, `-1 -4 -1` and `1 -4 1`, and two of 49, the crystal `1 -2 -1` and `-1 -2 1`. A fifth law from outside the box, `1 -8 -1`, is read beside them: three real rests, discriminant $2233 = 7\cdot11\cdot29$, floor 0.479.

**Measured.** The caps are the two polar caps, a tenth of the dots; the body is the rest.

```sh
cargo test --release --features experimental --lib the_thirteen_gon_beside_the_crystal_at_the_poles -- --ignored --nocapture
```

Each cell is caps / body / whole ball.

| Closest pair | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| `1 -2 -1` | 0.468 / 0.468 / 0.468 | 0.365 / 0.365 / 0.365 | 0.406 / 0.551 / 0.406 | 0.436 / 0.551 / 0.436 |
| `-1 -2 1` | 0.686 / 0.762 / 0.686 | 0.419 / 0.419 / 0.419 | 0.374 / 0.633 / 0.374 | 0.396 / 0.609 / 0.396 |
| `-1 -4 -1` | 0.502 / 0.502 / 0.502 | 0.493 / 0.493 / 0.493 | 0.503 / 0.673 / 0.503 | 0.459 / 0.655 / 0.459 |
| `1 -4 1` | 0.636 / 0.620 / 0.620 | 0.549 / 0.585 / 0.549 | 0.540 / 0.540 / 0.540 | 0.520 / 0.682 / 0.520 |
| `1 -8 -1` | 0.478 / 0.490 / 0.478 | 0.479 / 0.477 / 0.477 | 0.478 / 0.480 / 0.478 | 0.469 / 0.477 / 0.469 |

| Median neighbour | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| `1 -2 -1` | 0.934 / 0.938 / 0.937 | 0.934 / 0.929 / 0.930 | 0.938 / 0.948 / 0.947 | 0.940 / 0.943 / 0.942 |
| `-1 -2 1` | 0.926 / 0.946 / 0.944 | 0.937 / 0.945 / 0.944 | 0.937 / 0.938 / 0.938 | 0.939 / 0.947 / 0.946 |
| `-1 -4 -1` | 0.779 / 0.849 / 0.840 | 0.802 / 0.823 / 0.821 | 0.821 / 0.832 / 0.831 | 0.786 / 0.801 / 0.800 |
| `1 -4 1` | 0.805 / 0.797 / 0.797 | 0.801 / 0.832 / 0.830 | 0.804 / 0.785 / 0.787 | 0.844 / 0.799 / 0.803 |
| `1 -8 -1` | 0.794 / 0.823 / 0.822 | 0.767 / 0.756 / 0.758 | 0.711 / 0.680 / 0.683 | 0.627 / 0.674 / 0.672 |

| Largest hole | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| `1 -2 -1` | 1.105 / 1.118 / 1.118 | 1.149 / 1.113 / 1.149 | 1.109 / 1.113 / 1.113 | 1.273 / 1.083 / 1.273 |
| `-1 -2 1` | 1.218 / 1.103 / 1.218 | 1.206 / 1.088 / 1.206 | 1.083 / 1.113 / 1.113 | 1.223 / 1.087 / 1.223 |
| `-1 -4 -1` | 1.156 / 1.103 / 1.156 | 1.109 / 1.148 / 1.148 | 1.133 / 1.167 / 1.167 | 1.217 / 1.130 / 1.217 |
| `1 -4 1` | 1.136 / 1.137 / 1.137 | 1.149 / 1.139 / 1.149 | 1.254 / 1.106 / 1.254 | 1.137 / 1.095 / 1.137 |
| `1 -8 -1` | 1.157 / 1.120 / 1.157 | 1.330 / 1.145 / 1.330 | 1.229 / 1.261 / 1.261 | 1.253 / 1.351 / 1.351 |

| Sheet gap | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| `1 -2 -1` | 1.025 / 1.037 / 1.037 | 1.037 / 1.042 / 1.042 | 1.054 / 1.061 / 1.060 | 1.042 / 1.057 / 1.055 |
| `-1 -2 1` | 1.030 / 1.067 / 1.063 | 1.041 / 1.042 / 1.042 | 1.046 / 1.050 / 1.049 | 1.046 / 1.050 / 1.049 |
| `-1 -4 -1` | 1.135 / 1.121 / 1.122 | 1.172 / 1.235 / 1.231 | 1.160 / 1.251 / 1.242 | 1.170 / 1.160 / 1.159 |
| `1 -4 1` | 1.151 / 1.193 / 1.188 | 1.140 / 1.206 / 1.202 | 1.147 / 1.172 / 1.175 | 1.145 / 1.169 / 1.167 |
| `1 -8 -1` | 1.106 / 1.134 / 1.131 | 1.139 / 1.192 / 1.189 | 1.257 / 1.482 / 1.451 | 1.395 / 1.662 / 1.648 |

Dots nearer than three quarters of a spacing to another, caps / body:

| Crowded dots | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| `1 -2 -1` | 7 / 1 | 14 / 2 | 25 / 4 | 43 / 8 |
| `-1 -2 1` | 3 / 0 | 12 / 2 | 18 / 11 | 37 / 12 |
| `-1 -4 -1` | 90 / 102 | 210 / 1,500 | 505 / 2,595 | 4,888 / 33,289 |
| `1 -4 1` | 53 / 509 | 190 / 1,015 | 860 / 9,629 | 1,370 / 20,144 |
| `1 -8 -1` | 179 / 669 | 737 / 7,230 | 3,807 / 41,853 | 18,075 / 216,259 |

### Where the close pairs sit

**Measured.** The dots within three spacings of the pole axis, which includes the centre, at 262,144 dots:

| | Dots there | Crowded there | Crowded in all | Median neighbour there |
|---|---:|---:|---:|---:|
| `1 -2 -1` | 2,235 | 51 | 51 | 0.923 |
| `-1 -2 1` | 2,248 | 49 | 49 | 0.927 |
| `-1 -4 -1` | 2,230 | 285 | 38,177 | 0.807 |
| `1 -4 1` | 2,245 | 322 | 21,514 | 0.797 |
| `1 -8 -1` | 2,237 | 1,221 | 234,334 | 0.723 |

- **Every closest pair of 49 and 169 is on the axis.** In those four covers at all four counts a dot of the closest pair lies within half a spacing of the pole axis, at radii from 0.03 to 0.99.
- **Discriminant 49 crowds only on the axis.** Every crowded dot of its two covers is within three spacings of the axis, at every count: 8, 16, 29 and 51 for the crystal, 3, 14, 29 and 49 for `-1 -2 1`. At 262,144 dots they lie along it by fifth of the volume, centre first: 27, 4, 10, 10 and 0 for the crystal, 18, 9, 11, 1 and 10 for `-1 -2 1`.
- **Discriminant 169 crowds in a band of the body that moves with the count.** Split the dots into ten equal parts by the size of the height's cosine, equator first, and five by volume share, centre first. At 262,144 dots `1 -4 1` has 19,079 of its 21,514 crowded dots in the four parts from cosine 0.4 to 0.8 and 14,221 in the middle fifth of the volume. `-1 -4 -1` has 31,755 of 38,177 in the equatorial half and 24,100 in the middle fifth. At 65,536 dots `-1 -4 -1` has them toward the poles and the centre instead: 2,463 of 3,100 above cosine 0.6, and 1,864 in the inner fifth.
- **The band is where the proof puts the unit.** The step of `1 -4 1` that [gets under the cutoff](#why-crowding-jumps-between-148-and-169) at 262,144 dots lands at radius 0.7661 and sine 0.7612. That is volume share 0.45, in the middle fifth, and cosine 0.65, in the part from 0.6 to 0.7 that holds the most crowded dots, 7,264.
- **A low enough floor sets the closest pair itself.** The closest pair of `1 -8 -1` is 0.477 or 0.478 at 4,096, 16,384 and 65,536 dots, within 0.003 of its floor, and sits 1.11 to 2.57 spacings off the axis; at 262,144 it is 0.469, on the axis. Of its 262,144 dots 234,334 are crowded, in every tenth and every fifth, and its sheet gap widens with the count from 1.131 to 1.648.

### What the floor says about the poles

**Proved**, by the argument above: the floor $\sqrt3/D^{1/6}$ on a step of the tangent lattice does not depend on the radius or the polar angle. It is 0.905 for 49 and 0.737 for 169 at every place, so it allows a step under three quarters of a spacing for 169 and for no smaller discriminant here, and it neither places such steps at the poles nor keeps them away.

**Measured:** on the axis the tangent lattice is not the cover. All sixteen closest pairs of 49 and 169 sit there and all are below their ring's floor: 0.365 to 0.686 against 0.905, and 0.459 to 0.620 against 0.737. Why the pairs of 169 there are the larger is not explained here.

### Which ring is the more even, and where

All **measured**, at these four counts.

- **The closest pair, which is on the axis.** At 16,384, 65,536 and 262,144 dots both covers of 169 have a larger closest pair than both covers of 49: 0.493 and 0.549, 0.503 and 0.540, 0.459 and 0.520, against 0.365 and 0.419, 0.406 and 0.374, 0.436 and 0.396. At 4,096 dots `-1 -2 1` leads with 0.686.
- **Dot for dot in the caps.** Discriminant 49: a median neighbour of 0.926 to 0.940 against 0.779 to 0.844, and 3 to 43 crowded dots against 53 to 4,888.
- **Dot for dot in the body.** Discriminant 49: a median neighbour of 0.929 to 0.948 against 0.785 to 0.849, 0 to 12 crowded dots against 102 to 33,289, and a sheet gap of 1.037 to 1.067 against 1.121 to 1.251.
- **The largest hole.** Neither: 1.083 to 1.273 in the caps for 49 and 1.109 to 1.254 for 169; 1.083 to 1.118 in the body for 49 and 1.095 to 1.167 for 169.

So at the three larger counts the covers of 169 lack the tight pair that each cover of 49 has on its axis. **Inferred:** that pair is what shows at the pole in the Lab. Away from it the covers of 49 are the more even at every count read, in the caps as in the body.

## Where the named covers stand

Whole ball / body, each with its place. Crystal is `1 -2 -1` at rests. Plastic `0 -1 -1`, supergolden `-1 0 -1` and supersilver `-2 0 -1` are read by powers.

| Closest pair | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Crystal | 0.468 (39) / 0.468 (52) | 0.365 (55) / 0.365 (72) | 0.406 (36) / 0.551 (35) | 0.436 (28) / 0.551 (32) |
| Plastic | 0.532 (25) / 0.595 (23) | 0.532 (17) / 0.595 (20) | 0.532 (10) / 0.595 (19) | 0.532 (8) / 0.595 (20) |
| Supergolden | 0.510 (29) / 0.712 (4) | 0.434 (39) / 0.712 (1) | 0.188 (68) / 0.701 (4) | 0.151 (72) / 0.701 (1) |
| Supersilver | 0.579 (13) / 0.579 (28) | 0.542 (16) / 0.579 (26) | 0.515 (13) / 0.579 (24) | 0.459 (21) / 0.579 (25) |
| `-1 -2 1` by powers | 0.469 (38) / 0.691 (7) | 0.469 (30) / 0.691 (4) | 0.469 (23) / 0.691 (5) | 0.469 (20) / 0.691 (3) |
| `-1 -2 1` at rests | 0.686 (1) / 0.762 (2) | 0.419 (42) / 0.419 (61) | 0.374 (44) / 0.633 (16) | 0.396 (37) / 0.609 (17) |

| Median neighbour | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Crystal | 0.937 (3) / 0.938 (3) | 0.930 (3) / 0.929 (3) | 0.947 (1) / 0.948 (1) | 0.942 (2) / 0.943 (2) |
| Plastic | 0.826 (26) / 0.823 (29) | 0.809 (37) / 0.808 (37) | 0.806 (35) / 0.805 (36) | 0.813 (32) / 0.807 (40) |
| Supergolden | 0.815 (31) / 0.818 (32) | 0.875 (11) / 0.885 (11) | 0.808 (34) / 0.819 (31) | 0.894 (11) / 0.902 (10) |
| Supersilver | 0.811 (32) / 0.825 (27) | 0.855 (17) / 0.870 (14) | 0.772 (44) / 0.783 (43) | 0.839 (22) / 0.847 (25) |
| `-1 -2 1` by powers | 0.849 (20) / 0.852 (21) | 0.787 (44) / 0.782 (44) | 0.853 (19) / 0.852 (21) | 0.895 (10) / 0.899 (12) |
| `-1 -2 1` at rests | 0.944 (1) / 0.946 (1) | 0.944 (2) / 0.945 (2) | 0.938 (2) / 0.938 (4) | 0.946 (1) / 0.947 (1) |

| Largest hole | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Crystal | 1.118 (3) / 1.118 (16) | 1.149 (10) / 1.113 (13) | 1.113 (3) / 1.113 (11) | 1.273 (37) / 1.083 (6) |
| Plastic | 1.125 (5) / 1.125 (20) | 1.125 (4) / 1.125 (19) | 1.232 (30) / 1.125 (14) | 1.126 (2) / 1.125 (16) |
| Supergolden | 1.283 (44) / 1.116 (15) | 1.423 (58) / 1.093 (7) | 2.013 (75) / 1.139 (21) | 2.612 (76) / 1.096 (11) |
| Supersilver | 1.146 (13) / 1.102 (7) | 1.268 (42) / 1.222 (43) | 1.204 (23) / 1.158 (28) | 1.249 (29) / 1.142 (27) |
| `-1 -2 1` by powers | 1.338 (50) / 1.243 (51) | 1.436 (59) / 1.243 (48) | 1.243 (34) / 1.243 (53) | 1.249 (29) / 1.243 (53) |
| `-1 -2 1` at rests | 1.218 (32) / 1.103 (8) | 1.206 (28) / 1.088 (5) | 1.113 (3) / 1.113 (11) | 1.223 (25) / 1.087 (8) |

| Sheet gap | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---|---|
| Crystal | 1.037 (2) / 1.037 (3) | 1.042 (1) / 1.042 (1) | 1.060 (4) / 1.061 (5) | 1.055 (3) / 1.057 (3) |
| Plastic | 1.140 (26) / 1.151 (30) | 1.196 (33) / 1.212 (40) | 1.166 (24) / 1.189 (32) | 1.162 (24) / 1.164 (25) |
| Supergolden | 1.174 (35) / 1.180 (33) | 1.078 (5) / 1.070 (5) | 1.215 (38) / 1.210 (36) | 1.098 (8) / 1.090 (8) |
| Supersilver | 1.099 (13) / 1.095 (11) | 1.108 (11) / 1.100 (13) | 1.234 (40) / 1.220 (42) | 1.207 (35) / 1.191 (34) |
| `-1 -2 1` by powers | 1.109 (15) / 1.110 (15) | 1.139 (19) / 1.145 (23) | 1.234 (40) / 1.258 (49) | 1.108 (9) / 1.096 (9) |
| `-1 -2 1` at rests | 1.063 (5) / 1.067 (5) | 1.042 (1) / 1.042 (1) | 1.049 (2) / 1.050 (3) | 1.049 (2) / 1.050 (2) |

Supersilver is a middling law of the box: places 13 to 21 on the whole-ball closest pair, 24 to 28 in the body, and 7 to 44 on the other figures. By powers plastic passes it on the whole-ball pair from 65,536 dots, and three laws lead it on the body pair at every count.

## The fourteen-gon's law

**Proved.** Putting $-x$ for $x$ in the crystal's law $x^3 + x^2 - 2x - 1$ gives $-(x^3 - x^2 - 2x + 1)$. So `-1 -2 1` has the crystal's rests with their signs turned: the fourteen-gon's real traces $2\cos(\pi/7) \approx 1.802$, $2\cos(3\pi/7) \approx 0.445$ and $2\cos(5\pi/7) \approx -1.247$. Greatest first, they are the negatives of the crystal's least first. Its whole numbers are the crystal's: fourteen sides give [another generator of the same ring](shell/growth.md#counting-the-triangles-twice), and the turned sign is the one that seven steps of the half angle leave there. Changing the constant gives a different law, `-1 -2 -1`, whose rest near 2.148 is supergolden's square.

**Measured.** Read at its rests it does not print the crystal's figures. The eight laws of discriminant 49 in the box print two sets of figures, four laws each, as the table above lists. The fourteen-gon's set has the crystal's kind of figures: a body median neighbour of 0.938 to 0.947, a body sheet gap of 1.042 to 1.067, and 3, 14, 29 and 49 crowded dots against the crystal's 8, 16, 29 and 51. Its closest pair is the greatest in the box at 4,096 dots, 0.686, and reads 0.374 to 0.419 at the three larger counts, beside the crystal's 0.365 to 0.436. Why the ring has two covers, and that turning the signs of the rests moves a law from one to the other, is [proved with the laws of one discriminant](one-ring.md#which-cover-a-law-deals).

**Measured.** Read by powers it has supersilver's kind of figures, as [the crystal moved up one](ball-bands.md#is-supersilver-the-crystal-shifted) has: a body median neighbour of 0.78 to 0.90, a body sheet gap of 1.10 to 1.26 and 13,684 crowded dots at 262,144. It holds a body closest pair of 0.691, second among the laws read by powers at every count, a whole-ball pair of 0.469 and a body hole of 1.243. Its sheet gap does not narrow steadily as the count grows: in the whole ball it reads 1.109, 1.139, 1.234 and 1.108.

## What each kind of law offers

**Measured**, within the box and the four counts. No law leads on every figure, and the leader of one trails on another: supergolden leads the body pair and has the least whole-ball pair but one at 262,144 dots; the crystal leads the median neighbour and places 28 to 55 on the whole-ball pair.

- **Dots that stay as the count grows.** Any law read by powers. Plastic holds the greatest whole-ball closest pair of those that hold one, 0.532, and a body hole of 1.125. The fourteen-gon's law holds a body pair of 0.691. `-2 1 -1` has the fewest crowded dots, 3,808 of 262,144.
- **Even spacing dot for dot.** A law of discriminant 49, 81 or 148 read at its rests: 49 to 267 crowded dots of 262,144, with a body median neighbour of 0.93 to 0.95, 0.89 to 0.90 and 0.81 to 0.91. Its dots are dealt afresh at each count.
- **A steady largest hole.** `0 -3 1` at its rests, 1.112 to 1.126 in the whole ball.
- **A large closest pair in a cover of that even kind.** `3 -1 -1` at its rests, 0.602 to 0.647 in the whole ball, and `0 -3 -1`, 0.695 to 0.794 in the body.

## What is not read

Coefficients beyond 4 are not tried. A law that factors is not read above 16,384 dots. The readings are of the still ball. No claim is made beyond 262,144 dots.
