# The crystal's identities restated for the 14-gon's law

The crystal's law is the heptagon's, $H(x) = x^3 + x^2 - 2x - 1$. The 14-gon's law is $G(x) = x^3 - x^2 - 2x + 1$. This page takes each identity the tree states for the crystal's law or its rests, restates it for the 14-gon's law, and asks three things: is the restated form shorter, does any computation in the library get cheaper, and is anything faster.

**The answer.** Of the fourteen identities below none is shorter and none is longer. The reason is one line, proved in the next section. No computation in the library gets cheaper. What the 14-gon's law adds is not a shorter identity but three relations between the two laws: one halving, a reversal that is a move by one, and a whole-number shear between their turns. Read by powers the 14-gon's law is dealt faster than the crystal, and so is the heptagon's own law read the same way; its neighbours then take longer to find than the crystal's.

Every law is written $x^3 + a x^2 + b x + c$. The whole-number identities are held by this test, and the measured figures are printed by the replay [further down](#is-anything-faster):

```sh
cargo test --release --features experimental --lib the_fourteen_gons_rest_is_the_heptagons_one_halving_down
```

## Why no identity changes length

**Proved.** $G(x) = -H(-x)$, coefficient by coefficient. So $s$ is a rest of $G$ exactly when $-s$ is a rest of $H$. Take any identity among the rests of $H$ and whole numbers that uses sums and products, and put $-x$ for each rest. It becomes an identity among the rests of $G$ with the same terms: only the signs of the odd powers change. No such identity can gain or lose a term.

Write $t_1 > t_2 > t_3$ for the heptagon's rests $2\cos(2\pi k/7)$, about $1.247$, $-0.445$ and $-1.802$, and $s_1 > s_2 > s_3$ for the 14-gon's. Then $s_1 = -t_3$, $s_2 = -t_2$ and $s_3 = -t_1$, because $2\cos((2k-1)\pi/7) = -2\cos(2\pi(4-k)/7)$. The order reverses.

A fact about the field cannot change at all, since the two laws have one field and one ring of whole numbers: $k + i\,s + j\,s^2$ is $k - i\,t + j\,t^2$. That $\Phi_{14}(x) = \Phi_7(-x)$ [adds a half-angle and no field](../../math/plastic/two-and-three.md#what-do-the-reductions-modulo-2-and-3-share) is the same statement one level up.

What can differ is whatever is not kept by changing signs: which rest is greatest, a reciprocal, a move by one, and whole turns. Those are the [relations between the two laws](#what-the-14-gons-law-adds).

## Each identity

Terms are the summands written on both sides together, each bracket of a product counted by its summands; a sign is not a term. Every row is **proved** by the substitution above unless a note below says more.

| | Identity, and where the tree states it | For the crystal's law | For the 14-gon's law | Terms | |
|---:|---|---|---|---:|---|
| 1 | The law, as $a, b, c$ | $1, -2, -1$ | $-1, -2, 1$ | 4 / 4 | same |
| 2 | The rests ([cyclic laws](../../math/pump/unified.md)) | $2\cos(2\pi k/7)$ | $2\cos((2k-1)\pi/7)$ | 1 / 1 | same |
| 3 | Discriminant, and the room of one whole number ([two indices](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)) | $49$; $\lvert(t_2-t_1)(t_3-t_1)(t_3-t_2)\rvert = 7$ | $49$; $\lvert(s_2-s_1)(s_3-s_1)(s_3-s_2)\rvert = 7$ | 8 / 8 | same |
| 4 | The floor under every squeeze ([identities](../../math/identities/patterns.md#bound-the-spacing-of-whole-numbers-by-their-norm), [its proof](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)) | $\sqrt3/\sqrt[3]7 \approx 0.905$ | $\sqrt3/\sqrt[3]7 \approx 0.905$ | 1 / 1 | same |
| 5 | What the chart reads (the same proof) | $\lvert u(x+u)(y+u)\rvert \ge 1$ | $\lvert u(x+u)(y+u)\rvert \ge 1$ | 6 / 6 | same |
| 6 | The turn of the rests ([one ring](one-ring.md#one-ring-gives-two-covers-or-six)) | $t \mapsto t^2 - 2$ | $s \mapsto 2 - s^2$ | 3 / 3 | same |
| 7 | The same turn as a quotient ([the cyclic line](../../math/pump/unified.md)) | $(1+x)(x^2-2) = -1$, so $x \mapsto -1/(1+x)$ | $(1-x)(2-x^2) = 1$, so $x \mapsto 1/(1-x)$ | 5 / 5 | same |
| 8 | The line of laws with that turn (the same page) | $a - b = 3$ with $c = -1$ | $a + b = -3$ with $c = 1$ | 3 / 3 | same |
| 9 | The law modulo two ([reductions](../../math/plastic/two-and-three.md#what-do-the-reductions-modulo-2-and-3-share)) | $x^3 + x^2 + 1$ | $x^3 + x^2 + 1$ | 3 / 3 | same |
| 10 | The seventh power ([other binary clocks](../../math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock)) | $t^7 = 9 + 14t - 14t^2$ | $s^7 = -9 + 14s + 14s^2$ | 4 / 4 | same |
| 11 | First return on words of $h$ bits (the same passage) | $7\cdot2^{h-1}$ | $7\cdot2^{h-1}$ | 1 / 1 | same |
| 12 | The heptagon's long diagonal over its side ([a cubic stretch](../../math/ladder/higher-degree.md#can-a-stretch-be-cubic)) | $1 + t_1 = -1/t_2 \approx 2.247$ | $1/s_2$ | 2 / 1, or 1 / 1 | same |
| 13 | The law of that diagonal's square, with $x^2$ put for $x$ (the same passage) | $H(x-1)\cdot G(x+1)$ | $G$ reversed times $H$ reversed | 8 / 8 | same |
| 14 | The first turn by powers, one over the greatest rest ([a share from each of three laws](one-ring.md#a-share-from-each-of-three-laws)) | $1/t_1 = t_1^2 + t_1 - 2$ | $1/s_1 = -s_1^2 + s_1 + 2$ | 4 / 4 | same |

Notes on the rows that need more than the substitution.

- **Rows 3 to 5.** The three differences change sign together, so their product changes sign and its size does not. The proof of the floor uses two facts only: the product of a whole number's three readings is a whole number and not zero, and one whole number takes room 7. Both are facts of the ring.
- **Row 7.** Multiplied out, $(1+x)(x^2-2) + 1$ is $H(x)$ and $(1-x)(2-x^2) - 1$ is $G(x)$. Each law is its own turn written as one product.
- **Row 8.** Negating $x$ sends the coefficients $a, b, c$ to $-a, b, -c$.
- **Rows 10 and 11.** $s^7 = 1 + 2B$ with $B = -5 + 7s + 7s^2$, which is $1 + s + s^2$ modulo two: neither zero nor one in the field of eight. So the crystal's induction applies unchanged. The test also counts the return directly for every width from 1 to 12 bits.
- **Row 12.** The crystal's two-term form $1 + t_1$ equals its own one-term form $-1/t_2$ by row 7, so the 14-gon's $1/s_2$ drops a sign and no term. It is marked the same.
- **Row 14.** The page linked writes the 14-gon's turn as $t_1^2 - 1$, two terms, in the heptagon's rest. The heptagon's own turn is as short in the 14-gon's rest: $1/t_1 = s_1 - 1$. Each law's turn takes three terms in its own rest and two in the other's.

The cover each law deals at its rests is a different matter, [settled with the laws of one discriminant](one-ring.md#which-cover-a-law-deals): the two laws deal the ring's two covers.

## What the 14-gon's law adds

Four relations join the two laws. All are **proved**; the first three are checked in whole numbers by the test above.

**One halving.** Since $x \mapsto x^2 - 2$ sends $2\cos\theta$ to $2\cos2\theta$, doubling the angles $\pi/7,3\pi/7,5\pi/7$ gives the heptagon's rests in the order

$$s_1^2-2=t_1,\qquad s_2^2-2=t_3,\qquad s_3^2-2=t_2.$$

Here $\cos(10\pi/7)=\cos(4\pi/7)$. As laws,

$$H(x^2 - 2) = H(x)\,G(x) = x^6 - 5x^4 + 6x^2 - 1,$$

because the six rests on the left are the three pairs $\pm s_1,\pm s_2,\pm s_3$, and the negatives of the 14-gon's rests are the heptagon's. One more halving does not split:

$$G(x^2 - 2) = x^6 - 7x^4 + 14x^2 - 7$$

has no factor with whole coefficients, by Eisenstein's test at 7. So the 14-gon's law is one level below the heptagon's and the last level that is a cubic.

**Reversal is a move by one.** Read backwards, $G$ is $x^3 - 2x^2 - x + 1 = H(x - 1)$. So one over a rest of the 14-gon's law is one more than a rest of the heptagon's: $1/s_1 = 1 + t_2$, $1/s_2 = 1 + t_1$ and $1/s_3 = 1 + t_3$. Likewise $H$ read backwards, with its sign turned, is $x^3 + 2x^2 - x - 1 = G(x + 1)$, and $1/t_1 = s_1 - 1$. Taking reciprocals therefore adds no third field and one more law that can be dealt by powers: $x^3 - 2x^2 - x + 1$, already read as [the crystal moved up one](ball-bands.md#is-supersilver-the-crystal-shifted). The other reversed law has rests $0.802$, $-0.555$ and $-2.247$, none above one, and `cover::powers` returns `None` for it.

**The turns are one pair under whole-number shears.** By powers a law turns dot $i$ by $i/r$ and $i/r^2$ for its greatest rest $r$. Less whole turns, and using $t_k^2 = 2 + t_{k+1}$ and $t_1 + t_2 + t_3 = -1$:

| Law, as $a, b, c$ | Greatest rest | The two turns, less whole turns | As decimals |
|---|---:|---|---|
| Heptagon's, $1, -2, -1$ | $t_1 \approx 1.247$ | $-t_3$ and $t_3 - t_2$ | 0.8019, 0.6431 |
| 14-gon's, $-1, -2, 1$ | $s_1 \approx 1.802$ | $t_2$ and $2t_2 + t_3$ | 0.5550, 0.3080 |
| 14-gon's reversed, $-2, -1, 1$ | $1 + t_1 \approx 2.247$ | $-t_2$ and $t_3$ | 0.4450, 0.1981 |

Each pair is a whole-number combination of $t_2$ and $t_3$ of determinant $\pm1$. The heptagon's pair $(\alpha, \alpha')$ goes to the 14-gon's as $(-\alpha - \alpha',\ -3\alpha - 2\alpha')$, of determinant $-1$, and to the reversed law's as $(\alpha + \alpha',\ -\alpha)$, of determinant $+1$. So in the square of the two turns, with exact turns, dot $i$ of one law is dot $i$ of another under a shear that maps the wrapped square onto itself. The shear to the 14-gon's law reverses handedness and the shear to its reversed law keeps it. The ball's chart is not kept by a shear, so the covers on the ball differ. The reversed law has the plainest pair: two of the heptagon's own rests.

This is why [a third law adds no third turn](one-ring.md#a-share-from-each-of-three-laws), stated for the three laws that matter here.

**Which rest is largest.** The 14-gon's greatest rest $s_1 \approx 1.802$ is also its largest in size. The heptagon's greatest rest $t_1 \approx 1.247$ is not: $t_3 \approx -1.802$ is larger in size. So the sums of the $n$th powers of the 14-gon's rests grow as $s_1^n$, the rest it is dealt by, where the heptagon's are led by $t_3^n$ and change sign with $n$. Nothing in the library reads that difference.

## Does any computation get cheaper?

**No computation in the library uses an identity marked shorter, because none is.** Two computations name the laws, and both were read for a saving. These counts are read from the code, not instrumented.

- **`cover::powers`.** Moved up by one, the three laws that can be dealt are $x^3 + 4x^2 + 3x - 1$, $x^3 + 2x^2 - x - 1$ and $x^3 + x^2 - 2x - 1$. Each has one change of sign, so each takes the same route: no chain of remainders, then 120 halvings of the reciprocal, each halving one reading of the law's sign. After that a dot costs one wrapping multiplication for each turn, whichever law. The saving is nothing.
- **`cover::crystal`.** Its three forms are built from $t_k$ and $t_k^2$. For the 14-gon's law the squares are the same numbers and the first powers are negated, in the reversed order of rests. The saving is nothing.

## Is anything faster?

```sh
cargo test --release --features experimental --lib the_fourteen_gon_prints_its_neighbour_work_beside_the_crystal -- --ignored --nocapture
```

The same count is dealt three ways and placed on the still ball. The replay times dealing and `fill::ball_radii` separately and counts candidate neighbours and cells that reach beyond the tentative cut. Fewer multiplications in the dealer do not give a bound on the reader's cost.

**Proved, for finitely many distinct sites in the unit ball.** `ball_radii` first gathers the other sites within $2R$ of the site $p$, with $R$ equal to 1.05 spacings. It sorts them by distance and cuts a tentative cell from the ball. If that cell fits within $R$ of $p$, it is the whole cell: by the triangle inequality no omitted site can cut within $R$. The converse fails. If all sites lie close together on one radius, the origin can have every other site in its list and still own the opposite pole.

What holds both ways is that the tentative cell reaches past $R$ exactly when the whole cell does. The whole cell lies inside the tentative one. For the other direction, join $p$ to a point of the tentative cell beyond $R$. The segment stays in that cell by convexity. With any sites omitted, half the least distance from $p$ to one of them is strictly greater than $R$, so a piece of the segment just past $R$ survives every omitted cut. With none omitted the cells already agree.

**How the replay counts.** A tentative cell past $R$ sends the reader to the polytope. The replay counts neighbours within $2R$ from the positions and cells past $R$ from the returned radii. These are geometric counts, not counters inside the reader. The proof concerns exact distances, not rounding at a cutoff.

**Measured, not a bound.** For both larger counts the crystal has the fewest gathered sites per cell and the fewest cells that reach beyond $R$. The two laws by powers need different amounts of neighbor work despite using the same dealer operations per dot. The counts do not on their own order elapsed time.

## What this page does not settle

- Which of the three shears covers the ball best at a given count is a measurement and not an identity; [the 14-gon by powers](ball-bands.md#the-14-gon-by-powers) is read beside the crystal there. The shears are proved for exact turns; the stored step words are odd whole numbers nearest to them.
- Whether the handedness seen by eye between the 14-gon's law by powers and the crystal at its rests is the determinant $-1$ above. That determinant relates the 14-gon's law to the heptagon's by powers, not to the crystal's reading at its rests.
