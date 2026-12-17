# Layers by choice: a third turn from inside the ring

Take longitude and height from two turns of the heptagon's ring. When one and those two turns form a whole basis, every third turn in the ring is a whole combination of them up to whole turns. The dots then lie on one wrapped plane. Independence alone would allow a divisor and several planes, as [laws of one discriminant](one-ring.md#a-share-from-each-of-three-laws) explains. Here the combination sets how many layers there are, how they lean and how far apart they sit, and the layer of every dot is a whole number read from its three turn words.

```sh
cargo test --release --features experimental --lib rings::layers -- --include-ignored --nocapture --test-threads=1
```

For the populations alone replace `rings::layers` with `rings::layers::a_dots_layer` in the command. It prints the counts in increasing layer order at both sizes, the same for cube and ball.

Five relations are read. Write $\alpha$ for the heptagon law's first turn and $\beta$ for the 14-gon's.

| Name | Longitude | Height | Third turn | Third word |
|---|---|---|---|---|
| laws 1 −1 | $\alpha$, law `1 -2 -1` | $\beta$, law `-1 -2 1` | $\alpha-\beta$, law `-3 -4 -1` | the law's own step |
| seven 1 1 | $\alpha$ | $\alpha^2$ | $\alpha+\alpha^2-1$ | carried |
| seven 2 1 | $\alpha$ | $\alpha^2$ | $2\alpha+\alpha^2-2$ | carried |
| seven 3 2 | $\alpha$ | $\alpha^2$ | $3\alpha+2\alpha^2-3$ | carried |
| seven 18 18 | $\alpha$ | $\alpha^2$ | $18\alpha+18\alpha^2-26$ | carried |

The first row is the existing same-ring row. In the other four, $\alpha$ and $\alpha^2$ are the two steps of `cover::powers([-1, -2, 1])`, and a carried third word is $q$ times the first step plus $r$ times the second on the $2^{64}$ circle.

Both pairs give whole bases. The one-ring page proves this for $1,\alpha,\beta$, and $\alpha^2=2-\alpha-\beta$ exchanges the last register reversibly. So `seven 2 1` and `laws 1 −1` have the very same exact third turn, but different heights and different rounding of the third word.

## The surface, its layers and their lean

**Proved for exact turns.** Let $\theta_1$ and $\theta_2$ be two turns of the ring with $1,\theta_1,\theta_2$ independent over the rationals, $q$ and $r$ whole numbers not both zero, and $\theta_3=q\theta_1+r\theta_2-k$ with $k$ the whole number that puts $\theta_3$ between 0 and 1. Dot $i$ has shares $x$, $y$, $z$, the fractional parts of $i\theta_1$, $i\theta_2$, $i\theta_3$. Since $i\theta_3=q\,i\theta_1+r\,i\theta_2-ik$ and $q$, $r$, $ik$ are whole,

$$z=\operatorname{frac}(qx+ry),\qquad L=qx+ry-z=\lfloor qx+ry\rfloor .$$

Every dot lies on that surface, and $L$ is its layer.

- **Count.** Write $a=\min(q,0)+\min(r,0)$ and $b=\max(q,0)+\max(r,0)$. On the open square $qx+ry$ runs through $(a,b)$. The $b-a=|q|+|r|$ layers of positive area have labels $a$ through $b-1$. All positive indices lie in the open square by irrationality and reach every such layer by density. Dot zero has label 0. When neither coefficient is positive this adds one label with a single dot: for $(-1,0)$ the origin has label 0 and every other dot has label $-1$. In the separate constant case $q=r=0$ the entire square lies on $z=0$, one horizontal layer with label 0 and no gap.
- **Lean.** Layer $L$ is the piece of the plane $z=qx+ry-L$ inside the cube. Every layer has the normal $(q,r,-1)$: it leans from the floor by the angle whose tangent is $\sqrt{q^2+r^2}$.
- **Gap.** Neighbouring planes are $1/\sqrt{1+q^2+r^2}$ of the cube's side apart. At $n$ dots that is $n^{1/3}/\sqrt{1+q^2+r^2}$ spacings. For a fixed relation it grows with the count, and it is one spacing when $1+q^2+r^2=n^{2/3}$.
- **Share of the dots.** The pairs $(x,y)$ are equidistributed, so a layer's share of the dots tends to the area of the square between the lines $qx+ry=L$ and $L+1$.
- **Equal shares.** Among positive-area layers the limiting shares are equal exactly when one of $q$, $r$ is zero or both are $\pm1$. With one zero the layers are equal strips. With both non-zero the first layer is a triangle of area $1/(2|qr|)$, and equal shares would need that to be $1/(|q|+|r|)$, which holds only for $|q|=|r|=1$. A label held only by the origin has limiting share zero.
- **Inside a layer.** The lift $(x,y)\mapsto(x,y,qx+ry-L)$ keeps lengths across $(q,r)$ and stretches them by $\sqrt{1+q^2+r^2}$ along it. A layer is therefore the flat two-turn cover of its piece of the square, stretched one way. Take a layer's own spacing as the side of a square holding one dot's share of the sheet. Then every distance inside a layer, in own spacings, lies between $(1+q^2+r^2)^{-1/4}$ and $(1+q^2+r^2)^{1/4}$ times its flat figure in flat spacings: at most 1.32 for `1 1`, 1.57 for `2 1`, 1.94 for `3 2` and 5.05 for `18 18`.

| Relation | Layers | Shares of the dots, proved | Dots in a layer at 16,384 | at 1,048,576 |
|---|---:|---|---:|---:|
| laws 1 −1 | 2 | ½, ½ | 8,190 to 8,194 | 524,284 to 524,292 |
| seven 1 1 | 2 | ½, ½ | 8,188 to 8,196 | 524,285 to 524,291 |
| seven 2 1 | 3 | ¼, ½, ¼ | 4,092 to 8,193 | 262,140 to 524,288 |
| seven 3 2 | 5 | 1, 3, 4, 3, 1 twelfths | 1,361 to 5,464 | 87,381 to 349,525 |
| seven 18 18 | 36 | 1, 3, …, 35, 35, …, 3, 1 over 648 | 26 to 885 | 1,618 to 56,638 |

The last two columns are **measured**, least to most.

## A dot's layer from its three turn words

Dot $i$ has words $X$, $Y$, $Z$: $i$ times the three step words on the $2^{64}$ circle. Its layer is

$$L=\left\lfloor\frac{qX+rY-Z+2^{63}}{2^{64}}\right\rfloor,$$

the whole number of turns nearest $qX+rY-Z$. The formula uses signed 128-bit arithmetic in the replay. A sufficient bound is $|q|+|r|\le 2^{63}-2$: even including $Z$ and the rounding offset, the magnitude is less than $(|q|+|r|+1)2^{64}+2^{63}<2^{127}$. Larger coefficients may need wider arithmetic. No float enters this word rule until a share is shown, and a shown share is the top 53 bits of its word.

**Proved: a carried third word keeps every dot on the plane at every count.** If the third step is $q$ times the first plus $r$ times the second on the circle, then $Z\equiv qX+rY$ modulo $2^{64}$ for every $i$, because multiplying by $i$ on the circle distributes. So $qX+rY-Z$ is an exact multiple of $2^{64}$, the word dots lie exactly on the wrapped plane of the $2^{64}$ grid, and $L=\lfloor(qX+rY)/2^{64}\rfloor$ with no limit on the count. What is lost is the third step's nearness to its exact turn: it is within $|q|+|r|$ units instead of one, and it is even when $q+r$ is even.

**Proved: a law's own third word drifts.** Each law's step is the odd word nearest its exact turn, so $q$ times the first plus $r$ times the second less the third is a small whole residue $e$ instead of zero. Dot $i$ then misses the plane by $ie/2^{64}$ turns, and the nearest whole turn is still its layer while $i|e|<2^{63}$. For the laws row $e=1$.

**Proved: the count below which the words' layer is the exact turns' layer.** The two agree when each word wraps where its exact turn does. A word within $\varepsilon$ units of $2^{64}\theta$ can wrap differently at dot $i$ only if $i\theta$ comes within $i\varepsilon/2^{64}$ of a whole number $p$. The difference $i\theta-p$ is a non-zero number of the ring, so the product of its three readings is a non-zero whole number. Its other two readings are at most $iD'+\tfrac12$ and $iD''+\tfrac12$ in size, where $D'$ and $D''$ are the gaps between $\theta$'s first reading and its other two. So $|i\theta-p|\ge 1/((iD'+\tfrac12)(iD''+\tfrac12))$, and no word wraps differently while

$$\varepsilon\, i\,(iD'+\tfrac12)(iD''+\tfrac12)<2^{64}$$

for each of the three turns, with $\varepsilon=1$ for a law's own word and $|q|+|r|$ for a carried one.

| Relation | Residue a dot | Words' layer is the exact layer below |
|---|---:|---:|
| laws 1 −1 | 1 | 1,529,170 dots |
| seven 1 1 | 0 | 1,589,689 |
| seven 2 1 | 0 | 1,060,267 |
| seven 3 2 | 0 | 1,324,216 |
| seven 18 18 | 0 | 88,316 |

**Measured.** The replay compares with the layer from the whole parts of $i\theta$. It estimates each reading in binary64 and uses the sign of a whole norm within a millionth of an integer. It checks every dot below 1,048,576 in all five relations and checks that every layer is reached. For `18 18` the dots from 88,316 to 1,048,576 lie past the proved count and agree by measurement only.

## Measured in the cube

Spacings are the cube root of the volume a dot has. The gap is from each of 256 dots spread through the deal to the nearest dot of another layer. Pairs are exact for the shown places. For holes the replay samples the sheet a third of an own spacing apart, or the cube a twelfth of the plane gap apart, capped at 128 samples per cube axis. It climbs from the six largest samples in each search. The holes are lower bounds, not certified maxima.

At 16,384 dots:

| Relation | Planes apart, proved | Gap, least and median | Pair in a layer | Hole in a layer | In own spacings | Pair, whole deal | Hole, whole deal |
|---|---:|---:|---:|---:|---:|---:|---:|
| laws 1 −1 | 14.664 | 14.664, 14.664 | 0.158 | 0.542 | 0.607, 2.076 | 0.158 | 14.664 |
| seven 1 1 | 14.664 | 14.664, 14.664 | 0.203 | 0.345 | 0.778, 1.322 | 0.203 | 14.664 |
| seven 2 1 | 10.369 | 10.369, 10.369 | 0.188 | 0.672 | 0.605, 2.165 | 0.188 | 10.371 |
| seven 3 2 | 6.788 | 6.789, 6.790 | 0.259 | 0.761 | 0.675, 1.983 | 0.259 | 6.790 |
| seven 18 18 | 0.997 | 1.106, 1.229 | 0.427 | 2.300 | 0.426, 2.296 | 0.427 | 1.831 |

At 1,048,576 dots:

| Relation | Planes apart, proved | Gap, least and median | Pair in a layer | Hole in a layer | In own spacings | Pair, whole deal | Hole, whole deal |
|---|---:|---:|---:|---:|---:|---:|---:|
| laws 1 −1 | 58.655 | 58.655, 58.655 | 0.067 | 0.164 | 0.512, 1.254 | 0.067 | 58.655 |
| seven 1 1 | 58.655 | 58.655, 58.655 | 0.077 | 0.185 | 0.590, 1.414 | 0.077 | 58.655 |
| seven 2 1 | 41.475 | 41.475, 41.475 | 0.087 | 0.244 | 0.557, 1.573 | 0.087 | 41.476 |
| seven 3 2 | 27.152 | 27.152, 27.152 | 0.120 | 0.385 | 0.623, 2.008 | 0.120 | 27.152 |
| seven 18 18 | 3.988 | 3.992, 3.992 | 0.329 | 2.698 | 0.658, 5.387 | 0.329 | 4.009 |

- For the low relations the sampled gaps approach the plane separation. Discrete dots need not sit exactly opposite one another.
- In these rows the closest pair of the whole deal is a pair inside one layer.
- The whole-deal hole found for the low relations is close to one plane gap, not half of one. The search does not establish where the maximum lies. For `18 18` at 16,384 the hole found is already 1.831 against a plane gap of 0.997.
- `18 18` at 16,384 dots has $1+q^2+r^2=649$ against $n^{2/3}\approx645$. Its layers are about one spacing apart and the whole deal reads pair 0.427 and hole 1.831. At 1,048,576 dots the same relation is sheets four spacings apart with holes of at least four.

## Measured in the ball

In the ball longitude closes, so the surface runs on across the seam while the layer number steps by $q$. The gap here is to the nearest dot that is not on the same sheet with longitude taken the short way round. A layer is still its number: pair and hole in a layer are among dots of one number. Spacings are the cube root of the ball's volume a dot. The whole deal's hole is the library's largest empty ball; the hole in a layer is a lower bound as in the cube.

At 16,384 dots:

| Relation | Gap, least and median | Pair in a layer | Hole in a layer | Pair, whole deal | Hole, whole deal |
|---|---:|---:|---:|---:|---:|
| laws 1 −1 | 0.422, 9.110 | 0.093 | 3.311 | 0.093 | 6.436 |
| seven 1 1 | 0.674, 9.130 | 0.075 | 2.508 | 0.075 | 6.374 |
| seven 2 1 | 1.170, 8.178 | 0.108 | 2.510 | 0.108 | 5.695 |
| seven 3 2 | 0.637, 6.558 | 0.190 | 2.507 | 0.190 | 4.473 |
| seven 18 18 | 0.429, 1.459 | 0.152 | 5.511 | 0.152 | 1.551 |

At 1,048,576 dots:

| Relation | Gap, least and median | Pair in a layer | Hole in a layer | Pair, whole deal | Hole, whole deal |
|---|---:|---:|---:|---:|---:|
| laws 1 −1 | 0.907, 36.045 | 0.054 | 1.241 | 0.054 | 25.403 |
| seven 1 1 | 0.733, 35.842 | 0.056 | 3.771 | 0.056 | 25.400 |
| seven 2 1 | 0.617, 32.774 | 0.060 | 1.735 | 0.060 | 22.553 |
| seven 3 2 | 0.486, 26.254 | 0.073 | 2.011 | 0.073 | 17.640 |
| seven 18 18 | 0.333, 5.613 | 0.234 | 3.770 | 0.205 | 4.244 |

- The laws row at 16,384 dots repeats the pair 0.093 and hole 6.44 already on [the one-ring page](one-ring.md#a-share-from-each-of-three-laws).
- The least gap is under 1.2 spacings in every row. The layers meet at the ball's centre, where every third share is zero, and along the pole axis, where every longitude is one place.
- Nine of the ten holes in a layer sit on the pole axis: height share 0 or 1, with the longitude share within 0.0013 of the seam. The tenth, `18 18` at 16,384 dots, is in its last layer of 26 dots. `1 1`, `2 1` and `3 2` share the longitude and height of every dot and read nearly one figure, 2.51, at the same pole at 16,384 dots. **Inferred:** on the axis every longitude is one place, so a layer's dots near a pole are spread along the axis by their third share instead of around it, and the area of sheet a dot has grows without bound toward the axis.

## Which relations give even layers

- **Equal shares of the dots: proved** among positive-area layers for exact turns as the count grows. Only a relation with one of $q$, $r$ zero, or both $\pm1$. Measured: `1 −1` and `1 1` hold within 4 dots of half at both counts; `2 1`, `3 2` and `18 18` follow their unequal areas.
- **Even inside a layer in the cube: proved** to within the factor $(1+q^2+r^2)^{1/4}$ of the flat two-turn cover. **Measured** in own spacings at 1,048,576 dots: the pair is 0.51 to 0.66 in every relation; the hole is 1.25 to 2.01 for the four low relations and 5.39 for `18 18`. Low relations give even layers; a steep one stretches each layer into rows.
- **Even inside a layer in the ball: measured, none.** Every relation has a hole of 1.2 to 5.5 spacings in a layer, on the pole axis in nine cases of ten.
- **Even as a whole deal: measured**, only where the planes are about one spacing apart. `18 18` at 16,384 dots is the one such row.

## What is not read

Third turns outside the ring, which break the plane, are on [what the next half angle breaks](one-ring.md#what-the-next-half-angle-breaks). Relations over other rings, a relation with one of $q$, $r$ zero, and a layer rule that follows the sheet across the ball's seam are not measured here. Nothing here changes the library or the viewer.
