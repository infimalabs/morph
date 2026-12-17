# Laws of one discriminant: one ring, and the covers it gives

Several cubics share the crystal's discriminant, 49. This page asks what a shared discriminant gives: a cover for each law, fewer, or a cover built from several of them. Each law $x^3 + ax^2 + bx + c$ is written `a b c` as in the Lab, with $c=\pm 1$.

The twelve such laws with $a,b$ from −8 to 8 are one ring, the heptagon's. Read at their rests they deal two covers between them, and a whole-number sign says which. A ring without the heptagon's symmetry gives six. Dealt by index, two laws can give two independent turns, and a third law's turn is always a combination of those two and whole turns.

The first survey uses the band reader and the terms of [supersilver beside the crystal](ball-bands.md). The larger counts below have a separate replay.

```sh
cargo test --release --features experimental --lib one_ring_prints_its_orders -- --ignored --nocapture
```

## The laws of discriminant 49 are one ring

Write $t = 2\cos(2\pi/7)$ for the heptagon's rest, so $t^3 = 1 + 2t - t^2$. The heptagon's ring is the whole combinations of $1, t, t^2$.

**Proved** in whole numbers by the test `a_law_of_discriminant_49_deals_the_order_its_determinant_signs`: each of the twelve laws has a rest $u$ in that ring, and the change of basis from $1, t, t^2$ to $1, u, u^2$ has determinant $+1$ or $-1$. So the powers of $u$ span the same ring.

| `a b c` | A rest $u$ | Determinant | Cover, greatest rest first |
|---|---|---:|---|
| `1 -2 -1`, the heptagon's | $t^2 - 2$ | +1 | crystal |
| `4 3 -1` | $t^2 - 3$ | +1 | crystal |
| `-5 6 -1` | $t^2$ | +1 | crystal |
| `-2 -1 1` | $t^2 - 1$ | +1 | crystal |
| `3 -4 1` | $2t^2 + t - 4$ | +1 | crystal |
| `6 5 1` | $2t^2 + t - 5$ | +1 | crystal |
| `-1 -2 1`, the 14-gon's | $t^2 + t - 1$ | −1 | the other |
| `2 -1 -1` | $t^2 + t - 2$ | −1 | the other |
| `-3 -4 -1` | $t^2 - t - 1$ | −1 | the other |
| `-6 5 -1` | $t^2 - t$ | −1 | the other |
| `-4 3 1` | $t^2 + t$ | −1 | the other |
| `5 6 1` | $t^2 + t - 3$ | −1 | the other |

No claim is made about coefficients outside that box.

## One ring gives two covers, or six

The reading at rests takes a whole number $z$ of the law's ring and reads it at the three rests in the order given. The first reading, less whole turns, is the turn. The second less the first is the reach, and the third less the first is the climb. The dots are the whole numbers whose reach lies in a window, in order of climb.

**Proved**, for a law with three real rests that does not factor, and exact rests. Call a map of the ring onto itself a *turn of the rests* when it keeps sums and products; it then carries the three readings round among themselves.

1. If $\tau$ is a turn of the rests, an order of the rests and that order carried round by $\tau$ give $z$ and $\tau z$ the same turn, reach and climb. So they deal the same dots.
2. If two orders give the same set of turn, reach and climb over all whole numbers, they differ by a turn of the rests. Two whole numbers with one triple differ by a number whose reach and climb are zero, so whose three readings are equal: a whole constant. So matching equal triples matches each whole number $z$ of the second order to one $\psi z$ of the first, once that constant is chosen to make the first readings equal and not only their turns. Then each reading of $\psi z$ in the first order is the same reading of $z$ in the second. So $\psi$ is one reading followed by another undone, and it keeps sums and products.

So the covers number six divided by the number of turns of the rests, the idle one counted.

For the heptagon $t \mapsto t^2 - 2$ is a turn of the rests. It sends $2\cos\theta$ to $2\cos 2\theta$, so it carries the greatest rest to the middle one, the middle to the least and the least to the greatest; its inverse is $t \mapsto 1 - t - t^2$. That makes three turns and two covers. The crystal reads the rests greatest, middle, least; that order and its two turned orders are one cover, and the reversed order with its two turned orders is the other. The test `the_heptagons_rests_turned_together_deal_the_same_whole_numbers` checks at 4,096 dots that the three turned orders open the same whole numbers in the same order of climb, and that the reversed order does not.

**Cited** ([Conrad, Galois groups of cubics](https://kconrad.math.uconn.edu/blurbs/galoistheory/cubicquartic.pdf)): a cubic that does not factor has a turn of its rests, other than the idle one, only when its discriminant is a square. 49 is a square. The discriminant of `1 -3 -1`, $x^3 + x^2 - 3x - 1$, is 148, which is not, so its ring gives six covers.

**Measured.** The heptagon's six orders print two sets of figures at every count, three orders to each. Whole ball / body:

| Heptagon's ring: `1 -2 -1` and `-1 -2 1` | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Closest pair, crystal | 0.468 / 0.468 | 0.365 / 0.365 | 0.406 / 0.551 | 0.436 / 0.551 |
| Closest pair, the other | 0.686 / 0.762 | 0.419 / 0.419 | 0.374 / 0.633 | 0.396 / 0.609 |
| Median neighbour, crystal | 0.937 / 0.938 | 0.930 / 0.929 | 0.947 / 0.948 | 0.942 / 0.943 |
| Median neighbour, the other | 0.944 / 0.946 | 0.944 / 0.945 | 0.938 / 0.938 | 0.946 / 0.947 |
| Largest hole, crystal | 1.118 / 1.118 | 1.149 / 1.113 | 1.113 / 1.113 | 1.273 / 1.083 |
| Largest hole, the other | 1.218 / 1.103 | 1.206 / 1.088 | 1.113 / 1.113 | 1.223 / 1.087 |
| Sheet gap, crystal | 1.037 / 1.037 | 1.042 / 1.042 | 1.060 / 1.061 | 1.055 / 1.057 |
| Sheet gap, the other | 1.063 / 1.067 | 1.042 / 1.042 | 1.049 / 1.050 | 1.049 / 1.050 |

Neither cover leads at every count. The other cover has the larger closest pair in the body at all four counts and on the whole ball at the two smaller ones.

The six orders of the ring of `1 -3 -1` print six sets. Rests are named greatest (g), middle (m) and least (l), in the order turn, reach, climb. Whole ball, closest pair / median neighbour:

| Ring of `1 -3 -1` | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| g, m, l | 0.686 / 0.823 | 0.612 / 0.819 | 0.581 / 0.899 | 0.515 / 0.858 |
| m, l, g | 0.507 / 0.853 | 0.524 / 0.816 | 0.441 / 0.827 | 0.521 / 0.879 |
| l, g, m | 0.512 / 0.805 | 0.530 / 0.793 | 0.551 / 0.891 | 0.564 / 0.937 |
| l, m, g | 0.541 / 0.878 | 0.599 / 0.840 | 0.432 / 0.862 | 0.417 / 0.840 |
| m, g, l | 0.616 / 0.787 | 0.573 / 0.846 | 0.538 / 0.834 | 0.525 / 0.834 |
| g, l, m | 0.634 / 0.907 | 0.647 / 0.838 | 0.602 / 0.832 | 0.633 / 0.897 |

For a ring without the symmetry the order is a choice as large as the choice of law: at 262,144 dots the closest pair runs from 0.417 to 0.633. Five of the six orders keep a closest pair above the crystal's at all four counts, and all six have a lower median neighbour than the crystal's at all four. No order has the largest closest pair at every count.

### Five rings without a turn of the rests

**Proved above** ([why two covers or six](#one-ring-gives-two-covers-or-six)): for exact rests, the heptagon's three turns identify the six orders in triples. An irreducible cubic of non-square discriminant admits only the idle turn, so each of its six orders gives a distinct reading. This concerns the complete sets of readings, not the distance between two finite deals.

**Selection.** In the same box, discard laws with a root at $1$ or $-1$ (the only possible rational roots), then keep positive, non-square discriminants. Take the five smallest distinct values. Different discriminants guarantee different rings: changing an integral basis multiplies the discriminant by the square of its determinant, which is one. For each value choose a law minimising, in order, $\max(|a|,|b|)$, $|a|$, $-a$, $b$ and $c$. No distance enters this choice.

**Measured.** Each triple of columns gives the closest pair and largest hole in [ball spacings](ball-bands.md), then the number of centres with a neighbour closer than .75 spacings. All three refer to the whole ball, including the caps. The order gives the rests for turn, reach and climb: greatest (g), middle (m), least (l). Crystal is the reference at both counts.

| Discriminant | Law | Order | Pair, 100,000 | Hole | Crowded | Pair, 1,048,576 | Hole | Crowded |
|---:|---|---|---:|---:|---:|---:|---:|---:|
| Crystal | `1 -2 -1` | gml | 0.4043 | 1.2244 | 33 | 0.3705 | 1.1446 | 121 |
| 148 | `1 -3 -1` | gml | 0.5482 | 1.1272 | 140 | 0.4530 | 1.1569 | 365 |
| 148 | `1 -3 -1` | mlg | 0.4584 | 1.1696 | 109 | 0.4549 | 1.1479 | 605 |
| 148 | `1 -3 -1` | lgm | 0.5549 | 1.1285 | 66 | 0.5502 | 1.1323 | 238 |
| 148 | `1 -3 -1` | lmg | 0.5012 | 1.2798 | 208 | 0.3325 | 1.2054 | 347 |
| 148 | `1 -3 -1` | mgl | 0.5317 | 1.1651 | 155 | 0.5032 | 1.1556 | 281 |
| 148 | `1 -3 -1` | glm | 0.5990 | 1.1751 | 104 | 0.5550 | 1.1402 | 335 |
| 229 | `0 -4 -1` | gml | 0.4320 | 1.2728 | 7,599 | 0.4512 | 1.2854 | 503,635 |
| 229 | `0 -4 -1` | mlg | 0.5945 | 1.1396 | 23,950 | 0.5869 | 1.1945 | 121,237 |
| 229 | `0 -4 -1` | lgm | 0.4369 | 1.1709 | 9,257 | 0.4280 | 1.1496 | 145,181 |
| 229 | `0 -4 -1` | lmg | 0.4890 | 1.1564 | 5,200 | 0.4715 | 1.1955 | 269,216 |
| 229 | `0 -4 -1` | mgl | 0.5698 | 1.1517 | 10,310 | 0.5157 | 1.1496 | 69,073 |
| 229 | `0 -4 -1` | glm | 0.4142 | 1.2782 | 8,848 | 0.3811 | 1.1605 | 46,004 |
| 257 | `2 -3 -1` | gml | 0.4102 | 1.1709 | 14,985 | 0.4243 | 1.1529 | 390,986 |
| 257 | `2 -3 -1` | mlg | 0.3458 | 1.2068 | 25,296 | 0.2939 | 1.2333 | 541,048 |
| 257 | `2 -3 -1` | lgm | 0.3997 | 1.1395 | 31,176 | 0.3950 | 1.2365 | 357,642 |
| 257 | `2 -3 -1` | lmg | 0.3238 | 1.2496 | 8,059 | 0.3127 | 1.4139 | 171,310 |
| 257 | `2 -3 -1` | mgl | 0.4733 | 1.1626 | 23,957 | 0.4468 | 1.3614 | 619,996 |
| 257 | `2 -3 -1` | glm | 0.4634 | 1.1695 | 20,761 | 0.3836 | 1.2336 | 79,465 |
| 321 | `1 -4 -1` | gml | 0.6159 | 1.1933 | 28,229 | 0.5676 | 1.1580 | 358,893 |
| 321 | `1 -4 -1` | mlg | 0.5903 | 1.2013 | 22,281 | 0.4950 | 1.2094 | 576,866 |
| 321 | `1 -4 -1` | lgm | 0.3501 | 1.2005 | 70,403 | 0.2884 | 1.3337 | 142,019 |
| 321 | `1 -4 -1` | lmg | 0.5181 | 1.1983 | 11,006 | 0.3405 | 1.1865 | 436,429 |
| 321 | `1 -4 -1` | mgl | 0.3362 | 1.2136 | 65,568 | 0.2964 | 1.1789 | 389,025 |
| 321 | `1 -4 -1` | glm | 0.5229 | 1.1975 | 11,824 | 0.5157 | 1.1570 | 343,547 |
| 404 | `1 -5 1` | gml | 0.5541 | 1.1435 | 45,156 | 0.5388 | 1.2124 | 184,545 |
| 404 | `1 -5 1` | mlg | 0.4476 | 1.1960 | 17,296 | 0.4279 | 1.2309 | 259,874 |
| 404 | `1 -5 1` | lgm | 0.5534 | 1.1899 | 4,103 | 0.4881 | 1.2680 | 42,122 |
| 404 | `1 -5 1` | lmg | 0.4632 | 1.2104 | 6,740 | 0.4855 | 1.2101 | 698,448 |
| 404 | `1 -5 1` | mgl | 0.5128 | 1.2176 | 41,486 | 0.4440 | 1.2218 | 309,553 |
| 404 | `1 -5 1` | glm | 0.5036 | 1.1600 | 64,076 | 0.4778 | 1.1699 | 272,125 |

**Measured verdict.** No order beats crystal on all three measures at either count. At 100,000 dots, 22 orders improve both the closest pair and the largest hole. At 1,048,576, only two still do: lgm and glm of discriminant 148. The less crowded of these, lgm, has 66 crowded centres against crystal's 33 at the smaller count and 238 against 121 at the larger. Breaking the symmetry buys a choice, not a uniform improvement.

**Why the jump after 148 is worth noting.** The [ideal separation under a squeeze](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers) is bounded below by $\sqrt{3}/D^{1/6}$ spacings. This bound crosses the survey’s crowding threshold of $3/4$ at $D=4096/27$, between 148 and 229. At 100,000 dots the six orders at 148 have 66 to 208 crowded centres; all 24 orders beyond it have at least 4,103. This is a comparison, not a proof of the jump: the ball maps climb to rank and squeezes longitude at the poles, so the ideal bound does not apply to every pair of centres.

```sh
cargo test --release --features experimental --lib six_orders_beside_crystal -- --ignored --nocapture
```

## Which cover a law deals

**Proved.** Let $u$ be a law's rest in the heptagon's ring and $u_1, u_2, u_3$ its readings at the heptagon's rests, greatest first. The table with rows $1, u_i, u_i^2$ is the table with rows $1, t_i, t_i^2$ times the change of basis, so their determinants differ by that of the change of basis. Each is the product of the three differences down its middle column: negative when the column falls, and of the other sign after two rows are exchanged. So the change of basis has a positive determinant exactly when sorting the $u_i$ greatest first takes an even number of exchanges, and for three rests the even orders are the turned ones. A law of determinant $+1$ read greatest rest first deals the crystal's cover, and a law of determinant $-1$ deals the other.

**Measured.** Each of the twelve laws was dealt from its own rests, bisected from its own coefficients, at 4,096 and 16,384 dots. The six of determinant $+1$ print the crystal's figures and the six of $-1$ the other's, to the places printed.

**The 14-gon's law** is the heptagon's with $x$ negated, $x^3 - x^2 - 2x + 1$. Its rest $s = 2\cos(\pi/7) = t^2 + t - 1$ is another generator of the same ring, as the [half-angle passage](shell/growth.md) shows. Three things attach to it, and they are different.

- **A sign.** That passage proves that seven half-angle steps bring every line back but reverse every vector, and that fourteen restore both. In the ring this is $s = -2\cos(6\pi/7)$: the 14-gon's rests are the heptagon's negated.
- **A cover.** **Proved.** Negating $x$ in a law negates its rests and multiplies the determinant above by $-1$. So a law and its negated partner deal different covers, and the twelve laws of the table are six such pairs. The 14-gon's law is the heptagon's partner and deals the ring's other cover. Seven and fourteen share the ring; negating the rests is what moves a law from one of its two covers to the other.
- **A parity of step words.** Read by powers on the circle of $2^{64}$, the passage finds the 14-gon's step word even when carried from the heptagon's words and odd when rounded directly. It keeps this apart from the sign, and so does this page. The same parity shows in [the three-law comparison](#a-share-from-each-of-three-laws).

## Split either deal by the same two bits

Seven and fourteen can give a dot the **same name and longitude** without giving it the same place. At 16,384 dots they have 16,337 names in common. Split either ball into four pieces by those names and the shared dots stay in corresponding pieces. No nearest neighbour or local sheet fit decides which piece.

**Proved for the ring.** Name a dot by $p=(i,j)$ in $k+it+jt^2$, dropping the whole turn $k$. For fourteen write $s=t^2+t-1$, so $s^2=t+2$. Its native pair $(a,b)$ names $(a+b,a)$ in seven's basis, with inverse $(j,i-j)$. This change works on the low bits too: native `00, 01, 10, 11` become `00, 10, 11, 01`. Use the latter, common coordinates before splitting.

Keep $k$ to ask [which unit multiples average to a dealt address](rounding.md#which-units-give-a-midpoint). Nine pairs work in the ring; only one can put the middle far from both lower edges of the window.

Write $T,R,C$ for seven's first reading, reach and climb, taking $k=0$. At seven's greatest, middle and least rests, $s$ takes fourteen's greatest, **least** and **middle** values. Thus fourteen reads the same turn modulo one but exchanges $R$ and $C$. A square $0\le R,C<W$ would admit exactly the same addresses in either order. The actual deals start the reach half a unit below zero and stop at a count along the climb, not at the far edge of a square. That is where the sets can differ.

### Where golden and plastic enter

**Golden on the address pair.** The change $(a,b)\mapsto(a+b,a)$ is the Fibonacci step. Its square is itself plus the identity, so its growing factor is golden. This is an integer change of coordinates, not multiplication by golden in the cubic. Iterating the matrix in a fixed basis would move the dot; returning from seven's basis to fourteen's uses its inverse.

**Plastic on the three bits.** Reduce the full address modulo two. The law becomes $t^3+t^2+1$, an irreducible cubic since it has no binary root. These eight addresses form a field. Put $r=1/t=t^2+t-2$ and $f(x)=x^3-x-1$. Then $f(r)=-2r^2$, so on the bits alone $r$ follows plastic's law. Multiplication by $r$ fixes zero and cycles the seven other addresses: their group has prime order and $r\ne1$. The constant bit matters. Multiplying 0 and 1 by $r$ sends the same free pair to two different pairs.

The two links meet on the split. Modulo two, $s=t^4$ and $s^2=t$, so replacing $t$ by $s$ takes every field element to its fourth power. Also $r=s+1$ and $r^2=s^2+1$ on these bits. Thus reading the same coefficients in the plastic basis $1,r,r^2$ or fourteen's basis $1,s,s^2$ changes only the constant bit. Both send free bits $(a,b)$ to $(a+b,a)$ modulo two, cycling the three nonzero tags. That three-cycle is a change of names, **not** the seven-cycle of multiplication.

**What repeats past one bit.** The unaltered $r$ fails plastic's law already modulo four. But there is a unique correction at each depth once the first root is chosen. Given $f(y)=0\bmod m$ with $m=2^l$, $l\ge1$, take

$$
y'=y+m e,\qquad e=r\,\frac{f(y)}m\bmod 2.
$$

Indeed $f(y')/m=f(y)/m+e f'(y)\bmod 2$, and $r f'(y)=r(r^2+1)=1\bmod 2$. The first lift gives $y'=3t+3t^2\bmod 4$. At every depth, substituting the corrected root for plastic preserves sums and products modulo $m$. It is reversible: $1,y,y^2$ are independent modulo two, hence their determinant is odd and invertible modulo $m$. Reducing the answer to fewer bits gives the earlier answer. The [whole-number check](../../../src/experimental/fill/tests/rings.rs) `plastic_and_fourteen_give_the_same_first_split` tries all eight bit patterns and lifts through sixteen places.

This matches **finite address arithmetic**, not real roots or distances. The heptagon field cannot contain golden by degree, or plastic because every embedding is real whereas plastic's other two readings are complex. The arithmetic map sends constants to constants, so one can forget them after conversion; multiplication still needs them.

### What the pieces inherit

**The same rule at every depth.** Write $p=2q+d$ with both entries of $d$ zero or one, using remainders even for negative integers: $-1=2(-1)+1$. The child keeps $q$ and the two bits $d$. After $l$ splits this is just $p=mq+d$ with $m=2^l$ and each entry of $d$ in $[0,m)$. Joining restores the address exactly. In the unwrapped readings each piece of the infinite address lattice is an exact translated copy at scale $m$: for any of the three linear readings $F$, use $mF(q)+F(d)$. No further shape or step table is needed.

For either order, call its reach and climb $X,Y$, put $W=\sqrt{7n}$ and let $L$ be the last admitted climb. The child reads

$$
\frac{-1/2-X(d)}m\le X(q)<\frac{W-1/2-X(d)}m,\qquad
\frac{-Y(d)}m\le Y(q)\le\frac{L-Y(d)}m.
$$

If $L$ is unknown, merge the four streams by the restored climb and stop at $n$. Climb has no ties: equality would give two equal conjugates of the difference, hence a rational number in this cubic, the same free pair. Keep the restored turn modulo one, height share $(mX(q)+X(d)+1/2)/W$ and **merged** rank for volume. Even `00` at the first split starts its quotient reach at $-1/4$, not $-1/2$. The turn doubles and wraps; the rank is not local to the piece. This is not the usual smaller deal or a rule of similarity for its drawn ball. A name keeps its piece across counts whenever admitted, not its radius.

**Selecting sheets.** For an integer row $(u,v)$ the parallel lines $ui+vj=h$ in address space extend to planes when the whole turn is included. A tag fixes $h\bmod m$ by the same row on $d$. At the first split, keeping `00` and `11` takes the even sheets of $i+j$; keeping `00` and `01` takes those of $i$. These are choices of direction, not a score against sheets. For a row $wk+ui+vj$ the choice survives wrapping the turn exactly when $m$ divides $w$: changing the representative by one changes the sheet number by $w$. Otherwise retain the wrap count modulo $m/\gcd(m,w)$. On a torus the same test must hold for every identified translation. A curved chart need not show these planes as flat sheets.

**Measured** by `cargo test --release --features experimental --lib split_by_address_and_join_by_climb -- --ignored --nocapture`. The [replay](../../../src/experimental/fill/tests/rings.rs) enumerates quotient pairs separately for each tag up to climb $W+1$. This suffices here: the inverse reach and climb matrix has maximum absolute row sum below $4.75/7$, so $|i|,|j|<(W+1)4.75/7$ in this box, and each merge fills the count. The enumeration uses binary64. Every restored integer address agrees in order with the walk at rests; turn and height agree within $10^{-12}$ of a turn and $10^{-14}$ of a height share. Common counts compare addresses, not rounded places.

Each piece keeps the original centres. Pair and largest closed-ball hole are in **that row's own** spacings $(4\pi/(3N))^{1/3}$ for its $N$ dots. In absolute lengths deleting dots cannot shorten the closest pair or shrink the largest hole.

| Parent | Piece | Seven dots | Pair / hole | Fourteen dots | Pair / hole | Common |
|---:|:---:|---:|---:|---:|---:|---:|
| 4096 | all | 4096 | .468 / 1.118 | 4096 | .686 / 1.218 | 4075 |
| | 00 | 1025 | .492 / 1.209 | 1023 | .563 / 1.175 | 1021 |
| | 01 | 1023 | .569 / 1.208 | 1023 | .561 / 1.193 | 1016 |
| | 10 | 1023 | .569 / 1.209 | 1025 | .574 / 1.205 | 1017 |
| | 11 | 1025 | .570 / 1.204 | 1025 | .575 / 1.266 | 1021 |
| 16384 | all | 16384 | .365 / 1.149 | 16384 | .419 / 1.206 | 16337 |
| | 00 | 4097 | .383 / 1.219 | 4093 | .556 / 1.224 | 4087 |
| | 01 | 4097 | .558 / 1.209 | 4092 | .558 / 1.187 | 4080 |
| | 10 | 4094 | .560 / 1.219 | 4099 | .555 / 1.193 | 4081 |
| | 11 | 4096 | .477 / 1.235 | 4100 | .476 / 1.206 | 4089 |

Seven's `11` at 16,384 has exactly 4,096 dots. Its hole is 1.235 against 1.118 for a fresh 4,096. Equal count does not restore the parent's coverage. The guarantee is the reversible partition and the inherited readings, not equal budgets or extremal spacing.

## A share from each of three laws

By powers a law deals by index: dot $i$ turns by $i/r$ for its greatest rest $r$. Five of the eight laws with $a,b$ from −4 to 4 have a rest above one. Write $\alpha$ and $\beta$ for the first turns of the heptagon's law and the 14-gon's.

| Law | Greatest rest | First turn | In the ring | Step word less the carried one |
|---|---:|---:|---|---:|
| `1 -2 -1` | 1.2470 | 0.801938 | $\alpha$ | 0 |
| `-1 -2 1` | 1.8019 | 0.554958 | $\beta$ | 0 |
| `-2 -1 1` | 2.2470 | 0.445042 | $1 - \beta$ | 0 |
| `-4 3 1` | 2.8019 | 0.356896 | $\alpha + \beta - 1$ | −1 |
| `-3 -4 -1` | 4.0489 | 0.246980 | $\alpha - \beta$ | −1 |

**Proved** in whole numbers. $\alpha = t^2 + t - 2$ and $\beta = t^2 - 1$, and the change of basis from $1, t, t^2$ to $1, \alpha, \beta$ has determinant 1, so they are a basis of the ring; the replay finds each first turn as the whole combination shown. A ring of a cubic holds three independent numbers and no more, so any third turn $\gamma$ from it is $m\alpha + n\beta$ up to whole turns. The exact dots $(i\alpha, i\beta, i\gamma)$ then lie on the plane $z = mx + ny$ of the share cube, wrapped. From two other independent turns of the ring the same holds over a whole divisor, which gives that many planes. Three laws of this ring cannot give three independent turns. Three is the most the ring holds: one and two turns by index, or the three readings the crystal already uses.

The last column is the parity again. Every step word is odd. The sum or difference of two odd words is even, so the word carried from $\alpha$ and $\beta$ cannot be the law's own word; it is measured one unit off.

**Measured.** Three turns from `1 -2 -1`, `-1 -2 1` and `-3 -4 -1` with no order: closest pair 0.127 and largest hole 4.10 spacings at 4,096 dots, 0.093 and 6.44 at 16,384, with all but two dots crowded. Here $\gamma=\alpha-\beta$ exactly; the stored third word is one unit lower, so dot $i$ misses the wrapped relation by $i/2^{64}$ turns before conversion to a float. Two turns that mirror each other, `-2 -1 1` with `-1 -2 1`, lie on a curve: largest hole 13.8 spacings at 16,384 dots.

The same relation used on purpose sets the count of layers, their lean and their gap, and gives each dot's layer as a whole number of its turn words: see [layers by choice](layers.md).

Two turns from two different laws beside the order do cover. Over the eighteen such ordered pairs that are not mirrors, on the whole ball:

| | 16,384 | 65,536 |
|---|---:|---:|
| Closest pair | 0.428 to 0.494 | 0.428 to 0.490 |
| Median neighbour | 0.726 to 0.872 | 0.614 to 0.905 |
| Largest hole | 1.169 to 1.522 | 1.229 to 1.381 |

These are the figures of a law read by its own powers, not the crystal's. The best median at 65,536 dots is 0.905, from `-4 3 1` as the turn and `1 -2 -1` as the height: closest pair 0.453, largest hole 1.306, sheet gap 1.094, 5,946 dots crowded. Supersilver `-2 0 -1` there reads 0.515, 0.772, 1.204 and 1.234, with 27,456 crowded.

## What the next half angle breaks

**Twenty-eight gives a third independent turn. It breaks the wrapped plane, not the close pairs.** At 16,384 dots a single near return accounts for over four fifths of the centres being crowded.

**Proved for exact turns.** Write $w_n=1/(2\cos(2\pi/n))$. Keep $\alpha=w_7$ for longitude and $\beta=w_{14}$ for height. With $s=1/\beta=1+\alpha$, the [next halving](fourteen.md#what-the-14-gons-law-adds) gives

$$w_{28}=\frac1{\sqrt{2+s}}=\frac{\alpha+\beta}{\sqrt7}.$$

Indeed $s^3-s^2-2s+1=0$ gives $\alpha+\beta=1+2s-s^2$ and $(2+s)(1+2s-s^2)^2=7$. The cubic field cannot contain $\sqrt7$: two does not divide three. So $w_{28}$ lies outside it and together with the basis $1,\alpha,\beta$ gives four rationally independent numbers. The new field is exactly the old one with $\sqrt7$ adjoined. Divide the **unwrapped** sum by $\sqrt7$ before reducing modulo one; a discarded whole turn would matter.

### What tripling seven adds

**Proved.** Twenty-one also gives an independent turn, but it adds $\sqrt{21}$ instead of $\sqrt7$. Write $H(x)=x^3+x^2-2x-1$. Tripling the angle of $x=1/w_{21}$ gives $H(x^3-3x)=0$, and

$$H(x^3-3x)=H(x)(x^6-x^5-6x^4+6x^3+8x^2-8x+1).$$

The new rest exceeds all three roots of $H$. It is the greatest root of the sextic: the real field of the twenty-first roots of unity has degree $\varphi(21)/2=6$, and its conjugates are twice the cosines at the primitive angles. The turn itself satisfies the sextic with coefficients reversed.

To identify the extra reading, take a primitive seventh root $z$ and a primitive cube root $u$, both powers of a twenty-first root. The sum $A=z+z^2+z^4$ satisfies $A+\bar A=-1$ and $A\bar A=2$ by multiplication. Thus $(A-\bar A)^2=-7$. Multiply by $u-\bar u$, whose square is $-3$: the product of the two differences is real and squares to 21. The real field already contains the heptagon's cubic field by tripling, so adjoining this square root accounts for all six degrees. It cannot be the same extension as for twenty-eight: otherwise the two distinct quadratic fields together would have degree four inside a field of degree six. Hence $1,\alpha,\beta,w_{21}$ have rank four over the rationals, just as for twenty-eight. The [wave argument below](#which-limit) applies to either triple.

**Measured** in the whole unit ball, with the [band reader and units](ball-bands.md#what-is-read). Crystal is a separate control at rests. The other rows keep exactly the same labels and rays. They change only the volume share, whose cube root gives the radius: slot midpoint, the same-ring third turn above, or $i w_n$ modulo one for $n=21,28$. The replay prints the body and caps too.

| Dots | Volume | Closest pair | Crowded | Median | Largest hole | Sheet gap |
|---:|---|---:|---:|---:|---:|---:|
| 4,096 | Crystal | .468 | 8 | .937 | 1.118 | 1.037 |
| | Order | .467 | 2642 | .725 | 1.543 | 1.438 |
| | Same ring | .127 | 4096 | .237 | 4.097 | 1.796 |
| | Twenty-one | .060 | 3801 | .524 | 1.468 | 1.644 |
| | Twenty-eight | .300 | 3734 | .406 | 1.463 | 1.364 |
| 16,384 | Crystal | .365 | 16 | .930 | 1.149 | 1.042 |
| | Order | .467 | 3597 | .829 | 1.298 | 1.227 |
| | Same ring | .093 | 16382 | .189 | 6.436 | — |
| | Twenty-one | .057 | 14239 | .567 | 1.789 | 1.417 |
| | Twenty-eight | .177 | 16141 | .210 | 1.841 | 1.730 |

Twenty-eight improves all four distance and crowding figures over the same ring at both counts. Its sheet gap is smaller at the first; at the second no same-ring sample passed the local lattice test. Against order it narrows holes and sheet gaps only at the smaller count and crowds more centres at both. Crystal beats it on every column at both counts.

**Twenty-one is not a general improvement.** Against twenty-eight it reduces crowding and the largest hole only at 16,384. In the caps the crowding comparison runs the other way: 211 against 406 of 410, then 1,635 against 1,610 of 1,639. At both counts its closest pair is closer even than the same ring's. Neither independent turn beats order on crowding. These are counts of neighbours, not a test that any arc splits.

```sh
cargo test --release --features experimental --lib seven_fourteen_and_twenty_eight -- --ignored --nocapture
```

**Why so many close pairs?** The replay takes the first nearest-odd step of each law on the $2^{64}$ circle, including $x^6-7x^4+14x^2-7$ for twenty-eight. Longitude minus height minus volume advances by one grid unit per dot with the same-ring steps, but by $-4904598693236147991$ with twenty-eight. Yet after **8,361** steps all three shares of the latter advance by only .001409, .004942 and .009347 turns, rounded. One can find this lag by minimizing the sum of squared distances to the nearest integer over lags 1 through 16,383.

To find the lag and count its disjoint pairs directly from the stored words, without drawing the ball:

```sh
cargo test --features experimental --lib one_lag_crowds_four_fifths_of_the_twenty_eight_deal
```

**Counted in integers.** For $0\le i<8023$, take the height and volume words at $i$ divided by $2^{64}$. In 6,711 cases they lie in $[.05,.94]$ and $[.05,.99]$ respectively. Neither wraps at $i+8361$, and the pairs are disjoint. Even after taking only the top 53 bits, radius changes by at most $.0094/(3\cdot .049^{2/3})$, latitude by $.010/\sqrt{1-.91^2}$ radians and longitude by $.009$ radians on the circle. The squared chord is the squared radius change plus the product of the radii times the squared unit chord. Bounding that unit chord by the sum of the angles gives distance below .041, against the crowding cutoff .0476. Thus at least 13,422 centres have a close partner from this one lag.

**Twenty-one returns mostly in longitude.** The word is `9652191838241770227`. The same integer search gives lag **3,721** at both counts. The signed shifts in millionths of a turn are between 10,314 and 10,316, between −792 and −790, and between −266 and −264. That first shift matters less at small radius.

Count starts with a partner still in the deal, height share in $[.01,.99]$ and volume share in $[.01,1/3]$. Neither of those shares wraps. Even after truncation to 53 bits the two radii are at most $(1/3)^{1/3}$, the volumes exceed .009 and the absolute sines of latitude stay below .982. On the unit sphere, move linearly in latitude and longitude: squared speed is the squared latitude change plus the squared longitude change times the squared cosine of latitude. Bounding the chord by this path and using the radius identity above gives squared distance at most

$$\left(\frac{.00027}{3\cdot .009^{2/3}}\right)^2+ (1/3)^{2/3}\left(.065^2+\frac{.0016^2}{1-.982^2}\right)<.046^2.$$

Both crowding cutoffs exceed .047. **Counted on the stored words**, the union of starts and partners covers 238 and 5,201 distinct centres respectively. Chains can overlap, so twice the pair count would overstate the second figure. This is a lower bound from one lag, not a prediction of the closest pair.

```sh
cargo test --features experimental --lib twenty_one_returns_along_longitude_in_the_inner_ball
```

### Which limit?

**Proved.** Each further doubling of $n=14,28,56,\ldots$ adds an independent turn. The new field contains the preceding one by angle doubling. Its degree doubles: for a primitive $n$th root $\zeta$, the cyclotomic degree is $\varphi(n)$ and $\zeta$ is quadratic over the real field generated by $\zeta+\zeta^{-1}$, so the real degrees from fourteen on are $3,6,12,\ldots$. No new reciprocal lies in the span of the preceding ones.

At any fixed finite depth let $w$ list the exact turns starting at seven. For every nonzero integer vector $k$, $z=\exp(2\pi i\, k\cdot w)\ne1$. The mean of that wave over $N$ dots is $(1-z^N)/(N(1-z))\to0$. By Weyl's criterion the shares are uniform in the limit, including every fixed finite selection from the infinite ladder. This says nothing about gaps at a shrinking spacing. And the stored words repeat after $2^{64}$ ticks, not an infinite dense orbit.

Let the newest polygon grow **with** the count instead. Since $w_n=1/2+\pi^2/n^2+O(n^{-4})$, if $N/n^2\to0$ the first $N$ values on that clock approach just the even and odd half turns, uniformly. The second harmonic then tends to one, not zero. There is no uniform release from parity as rank grows.

**The link to the star.** Remove the one-node arm of [the rank-$n$ star](../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem) $T(1,2,n-4)$. The remaining path has $n-1$ nodes. Its positive sine vector $\sin(j\pi/n)$ gives top adjacency value $2\cos(\pi/n)$, hence top Coxeter trace $4\cos^2(\pi/n)-2=1/w_n$. The polygon therefore reads the **path**. Its trace approaches two from below. Restoring the branch gives determinant $9-n$: rotation at eight, unity with shear at nine, a Salem pair from ten on, with stretch tending to plastic. Halving the angle never crosses that threshold.

There is a sixfold turn already: the [reversed fourteen](fourteen.md#what-the-14-gons-law-adds) takes the two heptagon powers to $M(x,y)=(x+y,-x)$ modulo one. Substitution gives $M^2-M+I=0$, hence $M^3=-I$, and preserves $x^2+xy+y^2$. That is the triangular lattice metric on the share plane, not [staggered rows in the ball](ball-bands.md#half-a-spacing-between-rows). Neither this finite rotation nor translation by the new turn is a loxodromic screw: neither couples a turn to expansion.

## Can a delay give two clocks a third share?

**Yes if the clock remembers the sum, not if it just rocks between two labels.** A running sum gives uniform volume in the limit with no new number. It gives much worse separation than crystal at both counts tried.

**Proved for real turns.** Keep the rays $x=\{i\alpha\}$, $y=\{i\beta\}$ from seven and fourteen. Put $D=\alpha-\beta$. These rays are uniform in the share square by the wave argument above. Delay only the second label in the **volume** calculation:

$$v_i=\{i\alpha-(i-L_i)\beta\}=\{x-y+L_i\beta\}.$$

Negative labels mean running the same turn backwards.

- **Fixed.** Zero lag gives the original wrapped plane. Lag one translates it. Every constant integer lag gives the image of uniform square area on one such graph.
- **Rocking.** Take $+1$ at even labels and $-1$ at odd labels. Each subsequence is uniform in the square, since doubling the turns keeps them independent with one. The limit is half of each translated graph. More generally each residue class of a period $p$ contributes weight $1/p$ by the same argument. Repeated lags repeat a graph; distinct integer lags cannot give the same shift because $\beta$ is irrational. A plus and minus **half revolution**, in contrast, would coincide.
- **Crossings.** Count every wrap of the first turn, $L_i=\lfloor i\alpha\rfloor$. This lag grows without bound, yet $\beta L_i=i\alpha\beta-\beta x$ and $\alpha\beta=1-\beta$. Hence $v_i=\{(1-\beta)x-2y\}$. The limit is again uniform square area mapped to a graph, now tilted. The cuts where the formula wraps have area zero. All three rules have two-dimensional support, even though each volume share by itself is uniform.

**Accumulate instead.** Start at zero and add the current difference at each step:

$$v_i=\left\{\sum_{j=1}^i jD\right\}=\{i(i+1)D/2\}.$$

Take any nonzero integer wave on the three shares. If its volume frequency is zero it averages to zero as before. Otherwise the phase is quadratic in $i$ with irrational leading coefficient, a nonzero integer times $D/2$. For each fixed positive lag the phase difference is linear with irrational slope, so its wave averages to zero. Indeed, averaging the original wave over $H$ successive shifts changes its long mean by a vanishing boundary term. By Cauchy–Schwarz its squared mean is bounded by the mean square of that average. The cross terms just shown vanish, leaving $1/H$. Let $H$ grow. Thus every nonconstant wave vanishes in the limit, proving uniformity in all three shares and hence in the ball. This adds memory, not an independent frequency.

The sum even generates its two children from the current state. Modulo one,

$$v_{2i}=4v_i-(x-y),\qquad v_{2i+1}=4v_i+(x-y)+D.$$

These follow by expanding the two triangular numbers. Double the ray shares for the first child and add the two steps for the second. This repeats an arithmetic rule, not a similarity of [physical cells](nested-centres.md).

**Measured** with the [same ball reader](ball-bands.md#what-is-read). Each entry is **closest pair / crowded centres / largest hole** in the whole ball, distances in spacings. Order keeps the rays and uses slot midpoints. Crystal is a fresh deal at rests.

| Volume | 4,096 dots | 16,384 dots |
|---|---:|---:|
| Crystal | .467915 / 8 / 1.117734 | .365134 / 16 / 1.149475 |
| Order | .467430 / 2,642 / 1.543343 | .467430 / 3,597 / 1.298463 |
| Difference | .127411 / 4,096 / 4.097188 | .093096 / 16,382 / 6.435677 |
| Fixed | .126652 / 4,096 / 4.115465 | .084262 / 16,384 / 6.434689 |
| Rocking | .154561 / 4,093 / 3.507513 | .129588 / 16,383 / 5.505069 |
| Crossings | .104421 / 4,091 / 3.967766 | .078451 / 16,383 / 6.246901 |
| Accumulated | .094370 / 3,052 / 1.508947 | .083332 / 13,006 / 1.599153 |

Accumulation cuts holes and crowding against all four graphs. Against order it improves the hole only at the smaller count, crowds more centres and puts the closest pair nearer at both. Uniformity on fixed regions does not settle spacing as the regions shrink.

**Checked on words.** The [replay](../../../src/experimental/fill/tests/rings.rs) subtracts the two stored steps before reducing to a share. This difference is one grid unit above the independently rounded same-ring step. Crossings use the high half of the first label product. For accumulation the exact triangular product is halved before reducing modulo $2^{64}$. It agrees with adding wrapped differences through label 16,383 and with summing backwards from the end of the word circle. Both odd steps permute that circle, so their sums over a full circuit agree. The word sequence repeats; the infinite-limit proof concerns the real turns only.

```sh
cargo test --features experimental --lib accumulated_turn_matches_running_difference_across_wraps
cargo test --release --features experimental --lib delay_beside_accumulation -- --ignored --nocapture
```

## If the star sets the third turn

Keep the directions $(i\alpha,i\beta)$ above and use the fractional part of $i v_n$ for enclosed volume, $0\le i<N$. Here $v_n=1/\lambda_n$ is the reciprocal stretch of the star with arms $1,2,n-4$. Eight and nine are the last finite-type and the affine ranks, not two different arms. Start at ten, Lehmer's rung. Compare with $v=1/\rho$, reciprocal plastic. This is a translation in three shares, not [a unit turning and stretching one plane](spiral.md).

**Proved for exact steps.** The two orders of limits agree on the distribution and disagree on the worst phase error of dots with the same label.

- The field spanned by $1,\alpha,\beta$ is totally real. It contains neither $v_n$ (a Salem number's inverse has nonreal conjugates) nor $v$ (plastic's law has a complex pair). Thus each third step gives independence with the first two and one. By the same geometric sum as above each triple fills the share cube uniformly in the limit. The ball chart takes uniform shares to uniform volume: longitude and axial height on the unit sphere give equal area, and volume goes as radius cubed. The seams have measure zero.
- Put $\delta_n=v_n-v>0$. For fixed $N$, the largest circular phase error $D=\max_{i<N}\|i\delta_n\|$ is at most $(N-1)\delta_n$, tending to zero. Every nonzero label has nonintegral limiting volume before wrapping, so every position converges too. At fixed rank the difference is irrational: a rational difference would give the same field for a Salem number and plastic, impossible since their degrees are even and three. The multiples of the difference are dense, so $D$ tends to $1/2$. Sending rank to infinity afterwards leaves $1/2$; sending it first gives zero.
- Distribution agrees even if both grow together. For each fixed nonzero integer wave the denominator $1-z_n$ in the geometric sum tends to the nonzero denominator for plastic. The numerator stays bounded by two. This does not control a shrinking neighbourhood or imply good separation.

**When does a dot move a spacing?** By [the growth estimate](../../math/ladder/growth.md), $\delta_n=(\rho-\lambda_n)/(\rho\lambda_n)\sim\rho^{4-n}/(3\rho^2-1)$. Thus one turn of drift costs about $\log_\rho N$ ranks plus a constant. If $(N-1)\delta_n\to c$ with both parameters growing, the labels sample $[0,c]$ with mesh tending to zero, so $D\to\min(c,1/2)$. If the drift diverges the first half turn alone gives the limit $1/2$.

That is not a distance cutoff. Without a wrap the radius moves from $u^{1/3}$ to $(u+i\delta_n)^{1/3}$, at most $(i\delta_n)^{1/3}$, and at most $i\delta_n/(3u^{2/3})$ for $u>0$. Divide by $s=(4\pi/(3N))^{1/3}$ for spacings. Away from zero the bound scales as $N^{4/3}\delta_n$; even at the centre $N^2\delta_n\to0$ suffices for vanishing motion in spacings **if no label wraps**. Across the seam a tiny step can send a dot from the shell almost to the centre. No wrap occurs exactly when

$$v_n<\min_{1\le i<N}\frac{\lfloor i v\rfloor+1}{i}.$$

## What is not read

Laws of the other square discriminants in the box, such as 81, were not put through their orders. The full set of pairs was read at two counts. The survey through 1,048,576 dots covers only crystal and the six orders of each of the five selected rings.
