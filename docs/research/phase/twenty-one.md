# Does the 21-gon supply a missing third piece?

**Measured: not as a better cover.** The 21-gon has six readings where the heptagon has three. Two deals were tried at 100,000 and 1,048,576 dots. In the library's own walk at rests, with three of the six readings left unread, between a half and four fifths of the dots have a neighbour nearer than three quarters of a spacing. In a direct deal, with no chart and no rank, the least crowded window found still leaves one dot in twelve that close, and one in twenty for the 28-gon. The [crystal](ball-bands.md) has 33 such dots in 100,000 and 121 in 1,048,576, and a smaller largest hole than every other row below.

**Proved for direct placement by field readings.** With the right three readings shown, one unit enlarges the direct deal 4.7913 times, equally in every direction, onto a part of itself. Six is the least degree that permits this with three coordinates shown and a shrinking window. There is a price for this split: for every round window about zero, some two dots of the full set lie nearer than 0.68 spacings. That bound uses the limiting density, not the count inside a finite cut.

**What is nested?** Dots, not balls packed inside one another. Write $S$ for the full set of dots whose hidden distance is below one and $u=(5+\sqrt{21})/2$. Then $S\supset uS\supset u^2S\supset\cdots$. Take a large visible ball of radius $R$ about zero. Enlarge just the patch of radius $R/u$ by $u$. Every dot lands on an existing dot. The ones it hits are precisely those in the large ball with hidden distance below $1/u$. “Round” means the same scale in every direction, not that the cells split into similar pieces. The replay zooms the visible cut into a unit ball **after** dealing the dots.

[Joining golden to seven instead](#golden-joined-to-seven) gives an exact golden enlargement. It also fixes the direction of every shortest link in the full set, at every window size.

## The law and its six readings

**Proved.** Let $C_n$ be the polynomial with $C_n(2\cos x)=2\cos nx$, so $C_0=2$, $C_1=x$ and $C_{n+1}=xC_n-C_{n-1}$. Every $2\cos(2\pi k/21)$ is a root of $C_{21}-2$. The value 2 occurs once, at $k=0$. Every other value occurs twice, at $k$ and $21-k$. Set aside the values that smaller polygons already have: $-1$ from the triangle and the three of the [heptagon](one-ring.md). What is left is $L$ in

$$C_{21}(x)-2=(x-2)\bigl[(x+1)(x^3+x^2-2x-1)\,L(x)\bigr]^2,\qquad L(x)=x^6-x^5-6x^4+6x^3+8x^2-8x+1,$$

an identity of whole-number polynomials, checked by multiplying out. The roots of $L$ are $2\cos(2\pi k/21)$ for $k=1,2,4,5,8,10$: **six readings, all real**. The replay takes them from `cover::real_rests`, which counts real roots by Sturm's theorem, and compares each with its cosine.

$L$ is the law of $t=2\cos(2\pi/21)$, and no law of smaller degree holds. Modulo two it is $x^6+x^5+1$. That has no root, and division by $x^2+x+1$, $x^3+x+1$ and $x^3+x^2+1$, the only quadratics and cubics there without factors of their own, leaves a remainder each time. A factor over the whole numbers would give one modulo two.

If the six readings came from the ten-register delay, setting the other four aside loses information. [Keeping all ten registers](nested-centres.md#keeping-all-ten-registers) gives the two congruences needed to put the pieces back. This is a split of whole addresses, not the round enlargement measured below.

Doubling the angle is the substitution $t\mapsto t^2-2$. It sends $t$ to another root of its own law, so it rearranges the whole numbers without disturbing their sums and products, and it carries the reading at $k$ to the reading at $2k$. Repeated, it runs through all six in the order $k=1,2,4,8,5,10$ and returns to 1, because $16\equiv-5$ and $20\equiv-1$ modulo 21 and the cosine is even.

## Where the seven's whole numbers sit

**Proved.** Tripling the angle gives the heptagon's number, $c=t^3-3t=2\cos(2\pi/7)$. Reducing by $L$,

$$c^2=t^5-6t^3+t^2+8t-1,\qquad tc=t^4-3t^2,\qquad tc^2=t^5-5t^3+7t-1.$$

Written in powers of $t$, the six numbers $1,c,c^2,t,tc,tc^2$ have determinant $-1$. So **every whole number of the 21-gon is $x+ty$ with $x$ and $y$ whole numbers of the heptagon, in exactly one way**, and the heptagon's own are those with $y=0$. The product is fixed by $t^2=(2-c^2)\,t+(c+c^2)$.

The six readings pair up. The readings at $k$ and $8k$ give $c$ the same value, since $3\cdot8k\equiv3k$ modulo 21. The pairs are $(1,8)$, $(4,10)$ and $(5,2)$. A whole number of the heptagon therefore has only three different readings among the six, each twice.

**So the crystal is not the part of a 21-gon deal with $y=0$.** The crystal shows the heptagon's three readings as turn, height and order. Take any deal of the 21-gon that shows three readings and windows the other three. If the three shown contain a pair, a heptagon number has the same reading twice among them and is not placed by three independent readings. Otherwise each windowed reading is the partner of a shown one. A heptagon number inside the window then has all three of its readings held to the window's size:

- in the direct deal below, only the heptagon numbers within the window's radius of zero appear, a few dozen dots at the centre;
- in the walk at rests, they fill a square of the window's width $w$ in two readings, about $w^2/7$ dots by area. The width is the fifth root of $673.64N$, so that is about 200 dots of 100,000 and 500 of 1,048,576. This is an estimate from areas, not a count.

The 21-gon deals a different arrangement, not the crystal with more added.

## The one split that is round

**Proved.** Add the readings at $k=1,4,5$ and subtract those at $k=2,8,10$. As a whole number of the law this is

$$r=2t^5+2t^4-10t^3-8t^2+12t+3,\qquad r^2=21,$$

checked by reduction. It reads $+\sqrt{21}$ at $k=1,4,5$, the readings reached from 1 by doubling twice, and $-\sqrt{21}$ at $k=2,8,10$. The unit

$$u=\frac{5+r}{2}=t^5+t^4-5t^3-4t^2+6t+4$$

therefore reads $(5+\sqrt{21})/2=4.7913$ at each of $k=1,4,5$ and $(5-\sqrt{21})/2=0.2087$ at each of $k=2,8,10$. The two values multiply to one.

Show the readings at $k=1,4,5$ as three coordinates at right angles, and keep the whole numbers whose readings at $k=8,10,2$ fall in a window. Multiplying by $u$ rearranges the whole numbers. It moves every dot to 4.7913 times its place and shrinks every windowed reading to 0.2087 of its size. With a window that contains its own shrinking, such as a ball about zero, **the enlarged set is a part of the original set**: an exact enlargement, the same in every direction. The replay confirms it: at 4,096 dots a window of radius 2 and one of radius $2\times0.2087$ give the same closest pair and largest hole to nine places.

Showing $k=2,8,10$ and windowing $k=1,4,5$ gives the same set with its coordinates exchanged, since doubling exchanges the two triples.

**No other split is round.** Any three positions on the six-step doubling cycle except the two alternating triples contain neighbours. Suppose a whole number $a$ has one size at two neighbouring readings. Then $a^2$ and its image under doubling agree at one reading, so they are equal, and $a^2$ is unchanged by doubling: an ordinary fraction. All six sizes of $a$ are then equal, and nothing is enlarged while the window shrinks. For $k=1,2,4$ the replay finds that the same shrinking of the window changes the figures. The twelve splits showing both readings of some pair were not dealt.

**No law of degree four is round.** Let a number of a degree-four field have one size $s$ at the three readings that place a dot and size $w$ at the reading that is windowed. An enlargement that keeps the window needs $s>1\ge w$.

- If the number lies in a smaller field, its four readings are one value four times or two values twice each. Three of one size then include every value, and $w=s$.
- Otherwise its readings are four different roots of one law with no smaller factor, and any root can be carried to any other by a rearrangement of the roots that respects sums and products.
  - Three real placing readings would be three different real numbers of one size, which do not exist.
  - One real placing reading $a_1$ and a complex pair $a_2,\bar a_2$ satisfy $a_1^2=a_2\bar a_2$. Carry $a_1$ to the windowed root $a_4$. The pair goes to two of the other three roots, each of size $s$. So $a_4^2$ has size $s^2$, and $w=s$.

This rules out a round enlargement for the [direct quartic ball](spiral.md). With fewer than four readings there is no room for a window beside three placing coordinates.

**Degree five also fails.** A nonrational unit in a field of prime degree five has degree five. Again, three distinct real roots cannot have one size, so the placing roots would have to be a real root and a complex pair with the same square-product relation as above. The group permuting the roots while preserving the field operations acts transitively, so its order is divisible by five. By Cauchy's theorem it contains a five-cycle. Label the roots in cycle order. Applying powers of this cycle to the relation gives

$$a_i^2=a_{i+j}a_{i+k}\qquad(i\bmod 5)$$

for fixed distinct nonzero offsets $j,k$. Start at a root of largest size. Both factors on the right must have that same size. Repeating the step $j$ visits all five roots, leaving none smaller for the window. A rational unit cannot enlarge either. This proves minimality for multiplication by a unit of one number field, not for arbitrary rules for subdividing space.

## What was dealt

**The direct deal.** A dot is a whole number $x+ty$. Its place is its three shown readings, unscaled. It is kept if its three windowed readings lie strictly inside a ball of radius $\rho$ about zero. Zero is a dot and reversing every sign preserves the full set. For the round split, doubling twice turns it a third of the way round the diagonal. The replay takes the $N$ places nearest zero and divides by the larger of their outer radius and the radius expected at the limiting density. Window and distance are decided in binary64. The last radius can be tied, so the finite cut need not keep all the symmetries.

**Density of the round split. Proved.** The room one whole number takes in all six readings is the product of the differences of the rests, $D=\sqrt{3^3\,7^5}$. To count dots within shown radius $R$, count lattice points in the product of balls of radii $R$ and $\rho$. A fixed thin window makes an ordinary volume estimate insufficient. Instead divide the addresses by $u^m$, choosing $u^m$ between $\sqrt R/u$ and $\sqrt R$ with $u=(5+\sqrt{21})/2$. This preserves both count and volume. The radii become $R/u^m$ and $\rho u^m$, **both growing without bound**. The lattice tiles space with cells of volume $D$ and bounded diameter. Only cells within that diameter of the boundary matter to the error, a vanishing fraction of the volume. Thus the count divided by the shown volume tends to $(4\pi\rho^3/3)/D$. One spacing at this density is $S/\rho$ with $S=(3D/(4\pi))^{1/3}\approx5.4381$.

By the unit, windows of radius $\rho$ and $4.7913\rho$ give the same set at two sizes. The sweep covers one such range in twelve equal ratios. One more radius, 3.4, was the least crowded in a sampled estimate at 96 radii that is not part of the replay.

The [test dealer](../../../src/experimental/quasicrystal/sextic.rs) `Round::ball(radius, n)` makes these balls for the 21-gon and the 28-gon below. It accepts radii from 0.25 through 5, enough for a full repeat of either deal.

**The walk at rests.** `cover::rests` accepts six rests. It returns a turn, four heights and an order. The ball chart takes three of them: the turn, one height and the order. The other three heights are left unread. With the rests in order, the turn is the reading at $k=1$, the heights are $k=2,4,5,8$ and the order climbs by $k=10$. A second walk takes $k=1,4,5$ as turn, first height and climb, the triple of the round split.

**Beside them.** The crystal and the direct quartic are dealt by the same replay; the degree-four Salem windows are measured on [the quartic's page](spiral.md). Three rests in a row are dealt directly at six radii. The 28-gon, the other polygon of six readings over the heptagon, is dealt directly with the triple that keeps $\sqrt7$. Its law is $x^6-7x^4+14x^2-7$, its whole numbers are again $x+ty$, and its unit $8+3\sqrt7=15.94$ makes its range of windows wider; six radii cross it.

## The figures

**Measured.** Closest pair and largest hole are in spacings. Crowded counts the dots with a neighbour nearer than 0.75. "In caps" counts the crowded dots inside the two cones about the second axis that hold a tenth of the ball, the crystal's polar caps.

| Deal | pair | hole | crowded | in caps | pair | hole | crowded | in caps |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| | **100,000** | | | | **1,048,576** | | | |
| crystal | 0.4043 | 1.2244 | 33 | 25 | 0.3705 | 1.1446 | 121 | 102 |
| direct quartic | 0.8212 | 1.2837 | 0 | 0 | 0.8213 | 1.2763 | 0 | 0 |
| plastic strip | 0.4827 | 1.3440 | 66,384 | 6,347 | 0.4933 | 1.5531 | 158,493 | 83,882 |
| 21 walked in order, height $k=2$ | 0.1565 | 1.4479 | 79,512 | 7,062 | 0.2342 | 1.5840 | 533,456 | 70,539 |
| 21 walked in order, height $k=4$ | 0.2176 | 1.4072 | 76,712 | 6,219 | 0.1540 | 1.5640 | 726,306 | 77,747 |
| 21 walked in order, height $k=5$ | 0.2264 | 1.4643 | 81,401 | 6,622 | 0.1893 | 1.5506 | 612,562 | 64,219 |
| 21 walked in order, height $k=8$ | 0.2718 | 1.8513 | 70,772 | 5,612 | 0.2913 | 1.5990 | 760,247 | 73,745 |
| 21 walked by $k=1,4,5$ | 0.1011 | 1.4948 | 78,427 | 6,627 | 0.0419 | 1.5943 | 615,673 | 65,570 |
| 21 direct, round split, $\rho=1.0000$ | 0.3185 | 1.4000 | 77,218 | 7,774 | 0.3184 | 1.3965 | 812,411 | 81,236 |
| $\rho=1.1395$ | 0.3625 | 1.3979 | 20,128 | 1,974 | 0.3629 | 1.4249 | 214,848 | 21,430 |
| $\rho=1.2984$ | 0.4133 | 1.4193 | 55,227 | 5,493 | 0.4135 | 1.4583 | 584,015 | 58,396 |
| $\rho=1.4795$ | 0.4711 | 1.4010 | 85,462 | 8,596 | 0.4712 | 1.4050 | 900,944 | 90,156 |
| $\rho=1.6858$ | 0.5366 | 1.4485 | 97,737 | 9,814 | 0.5369 | 1.4507 | 1,030,236 | 102,994 |
| $\rho=1.9210$ | 0.6117 | 1.4450 | 93,154 | 9,294 | 0.6117 | 1.4483 | 982,477 | 98,144 |
| $\rho=2.1889$ | 0.5133 | 1.4541 | 81,121 | 8,126 | 0.5132 | 1.4848 | 856,005 | 85,636 |
| $\rho=2.4942$ | 0.5844 | 1.5136 | 52,508 | 5,300 | 0.5848 | 1.5269 | 556,446 | 55,502 |
| $\rho=2.8421$ | 0.6664 | 1.4903 | 71,494 | 7,138 | 0.6664 | 1.6328 | 757,218 | 75,760 |
| $\rho=3.2385$ | 0.4873 | 1.3508 | 12,276 | 1,222 | 0.4873 | 1.4107 | 129,196 | 13,196 |
| $\rho=3.4000$ | 0.5116 | 1.3889 | 8,732 | 860 | 0.5116 | 1.4657 | 92,690 | 9,266 |
| $\rho=3.6901$ | 0.5549 | 1.3312 | 28,626 | 2,924 | 0.5552 | 1.3949 | 303,992 | 30,318 |
| $\rho=4.2048$ | 0.2795 | 1.3881 | 51,048 | 5,066 | 0.2795 | 1.4212 | 537,874 | 53,859 |
| 21 direct, $k=1,2,4$ shown, $\rho=1.0000$ | 0.3185 | 1.4739 | 57,143 | 5,622 | 0.3185 | 1.5239 | 601,322 | 60,138 |
| $\rho=1.2984$ | 0.4134 | 1.4269 | 49,524 | 4,902 | 0.4135 | 1.4369 | 523,082 | 52,276 |
| $\rho=1.6858$ | 0.5099 | 1.5874 | 97,756 | 9,774 | 0.5099 | 1.5026 | 1,030,370 | 102,932 |
| $\rho=2.1889$ | 0.3657 | 1.4933 | 88,867 | 8,868 | 0.3657 | 1.5255 | 938,379 | 93,804 |
| $\rho=2.8421$ | 0.4747 | 1.4858 | 49,908 | 5,006 | 0.4748 | 1.5580 | 527,368 | 52,634 |
| $\rho=3.6901$ | 0.4889 | 1.4595 | 71,438 | 7,178 | 0.4889 | 1.4638 | 755,058 | 75,690 |
| 28 direct, round split, $\rho=0.2500$ | 0.4670 | 1.4602 | 61,678 | 6,194 | 0.4672 | 1.4974 | 655,560 | 65,762 |
| $\rho=0.3966$ | 0.4618 | 1.4720 | 91,547 | 9,138 | 0.4616 | 1.4881 | 968,413 | 96,742 |
| $\rho=0.6291$ | 0.4761 | 1.3311 | 89,290 | 8,998 | 0.4761 | 1.4263 | 940,416 | 94,092 |
| $\rho=0.9980$ | 0.2753 | 1.4499 | 5,024 | 490 | 0.2752 | 1.4841 | 52,756 | 5,374 |
| $\rho=1.5832$ | 0.4367 | 1.3913 | 94,310 | 9,416 | 0.4367 | 1.4324 | 990,461 | 99,084 |
| $\rho=2.5116$ | 0.4759 | 1.5564 | 86,756 | 8,608 | 0.4761 | 1.5797 | 917,891 | 91,754 |

Reading the table:

- **The crystal has the fewest crowded dots after the direct quartic and the smallest hole of all.** No deal of the 21-gon or the 28-gon comes near either.
- **Six readings do not gain over four.** The direct quartic has a closest pair of 0.82 and no crowded dot. The best closest pair of the round split in the table is 0.67, its fewest crowded dots are 8,732 and 92,690, and its smallest hole is 1.33 against the quartic's 1.28.
- **A direct deal looks the same at both counts.** The crowded share at $\rho=3.4$ is 8.7 and 8.8 per cent, and the closest pair agrees within 0.0005 in every direct row. The hole is larger at the larger count in all but two of those rows.
- **A direct deal has no poles.** The cones hold a tenth of the ball, and between 9.7 and 10.3 per cent of the crowded dots in every direct row. In the crystal 25 of 33 and 102 of 121 crowded dots lie in them.
- **The crowded count swings with the window.** Dots are parted by a few fixed steps, and a step stops counting once it is 0.75 spacings long. A step of length 1.2087 reaches that mark at $\rho=3.374$; the row just past it, 3.4, is the least crowded of the round split.
- **The walk's closest pairs are 0.04 to 0.29,** and they shrink with the count in three of its five rows. About three quarters of its dots are crowded at 100,000 and a half to three quarters at 1,048,576.

## Why six readings crowd

**Proved for the full set, lengths checked in the replay.** A difference occurs exactly when its windowed length is **strictly less** than $2\rho$. Necessity follows from the triangle inequality. Conversely, the open window and its translate by the hidden difference then overlap in an open region. Hidden addresses are dense: the three hidden readings of $1,c,c^2$ give a basis by the distinct heptagon rests, and multiplying these addresses by $u^m$ shrinks the entire hidden basis to zero. Its integer combinations therefore meet every open ball for sufficiently large $m$. An address in the overlap supplies both ends of the step. This need not happen inside any prescribed finite cut.

Four steps suffice to bound the closest pair. The last column gives the excluded lower endpoint, rounded for display.

| whole number | shown | windowed | parts dots from $\rho$ |
|:--|--:|--:|--:|
| $1$ | 1.7321 | 1.7321 | 0.8660 |
| $(-1+c+c^2)+t\,(2-c-c^2)$ | 1.2752 | 3.9210 | 1.9605 |
| $(-1-c)+t\,(-2+c+c^2)$ | 1.2087 | 5.7912 | 2.8956 |
| $(-1-c)+t\,c$ | 0.8184 | 6.1099 | 3.0549 |

The first step, $1$, fits only for $\rho>\sqrt3/2$. Use each step **through** the next one's lower endpoint, including equality. The fourth ends at $u\sqrt3/2\approx4.1494$. Just above that radius $1/u$ fits, and multiplying the steps by any integer power of $u$ gives the same bounds over all smaller and larger scales.

For an exact check, square each step and add its readings at $k=1,4,5$ by applying $t\mapsto (t^2-2)^2-2$ twice, including the original. Reducing by $L$ gives shown and hidden squared lengths $(A\mp B\sqrt{21})/2$ respectively, with $(A,B)=(6,0),(17,3),(35,7),(38,8)$. The largest length in spacings over each interval is its shown length times the next lower endpoint divided by $S$. These four maxima are about 0.6244, 0.6790, 0.6790 and 0.6244; even using $4.58257<\sqrt{21}<4.58258$ and $\pi<22/7$ gives each below 0.68.

**Proved for densities.** Count distinct step vectors, not pairs of endpoints. They are exactly the projected addresses for the doubled open ball. Applying the density argument at $2\rho$ gives eight times the density of the dots. For a bounded open convex window the same proof works with its difference set in place of the doubled ball: the overlap is open, and the boundary layer still has vanishing relative volume. The Brunn–Minkowski inequality gives **at least** eight times the volume, with equality for a centrally symmetric window.

For the direct quartic's interval the difference interval has twice the length. The same volume argument works by multiplying by a slowly growing power of the [quartic unit that contracts all three shown directions](spiral.md): choose the power so even the shortest shown axis still grows without bound while the interval expands. In a lattice the difference set is just the lattice.

**Inference.** That count is the reason offered for the order measured here: the quartic's closest pair is 0.82 with twice the steps, and the 21-gon's is at most 0.68 with eight times. It is not a proved bound on any other measure, and no measurement here separates it from other causes.

## Golden joined to seven

**Proved.** Make two heptagon addresses $a,b$ and call their triples of readings $A,B$. Show $X=A+\varphi B$ and keep the dot when $Y=A-B/\varphi$ has length less than $\rho$. There is no counted coordinate. The same two-register rule on every axis,

$$ (a,b)\longmapsto(b,a+b),\qquad (X,Y)\longmapsto(\varphi X,-Y/\varphi), $$

is reversible by subtraction. So multiplying the full set by $\varphi$ gives **exactly** the set for window $\rho/\varphi$, inside the old one. This does not make a cut to a fixed count its own enlargement: the outer radius changes too, and cutting through a tie can discard a partner.

**Which lattice.** The [product basis](laws.md#three-joins-with-seven) has index one here. The dealer uses the sextic generator $t=(1-g)(c^2+c-1)$ with $g$ golden and $c$ the heptagon's number. Substitution in the two laws gives $(c^2+c-1)(c^2-1)=1$ and $g=1-(c^2-1)t$. Thus reading $x+ty$ over the heptagon gives exactly the addresses $a+gb$. For 21 the same dealer uses $t=2\cos(2\pi/21)$, **not** the quadratic $(1+\sqrt{21})/2$: the latter would keep just one address class out of seven.

**Measured.** With the [same units and cuts](#the-figures), use six radii $\varphi^{j/6}$ for $j=0,\ldots,5$ across one full period. The controls include 3.4, the least crowded of the 21-gon's round windows tried above. Replay with `cargo test --release --features experimental --lib golden_with_seven_in_the_ball -- --ignored --nocapture`.

| Deal | pair | hole | crowded | in caps | pair | hole | crowded | in caps |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| | **100,000** | | | | **1,048,576** | | | |
| crystal | 0.4043 | 1.2244 | 33 | 25 | 0.3705 | 1.1446 | 121 | 102 |
| 21 round, 3.4000 | 0.5116 | 1.3889 | 8,732 | 860 | 0.5116 | 1.4657 | 92,690 | 9,266 |
| golden with seven, 1.0000 | 0.3412 | 1.5176 | 95,300 | 9,512 | 0.3412 | 1.5830 | 1,005,593 | 100,506 |
| 1.0835 | 0.3697 | 1.4541 | 62,983 | 6,264 | 0.3697 | 1.4414 | 665,635 | 66,518 |
| 1.1740 | 0.4006 | 1.4356 | 72,817 | 7,220 | 0.4006 | 1.4711 | 766,094 | 76,580 |
| 1.2720 | 0.4340 | 1.4335 | 85,341 | 8,564 | 0.4340 | 1.4161 | 901,115 | 90,146 |
| 1.3782 | 0.4699 | 1.5295 | 68,796 | 6,884 | 0.4703 | 1.5070 | 729,188 | 72,856 |
| 1.4933 | 0.3149 | 1.4215 | 86,746 | 8,604 | 0.3149 | 1.5234 | 915,781 | 91,414 |

The least crowded golden row still crowds nearly two thirds of the dots. The pair length rises and then drops abruptly between the last two rows. The reason can be given exactly.

**One shortest direction, proved for every open ball window.** Scale by a power of the unit until $\sqrt3/2<\rho\le\varphi\sqrt3/2$. The step $1$ has length $\sqrt3$ on both sides. It occurs: its two open windows overlap and the hidden addresses are dense by the same shrinking-basis argument as for 21. For any nonzero step with shown length at most $\sqrt3$, the hidden length must be strictly below $2\rho$. Cancelling the cross terms gives

$$ \operatorname{Tr}_7(a^2+b^2)=\frac{\|X\|^2/\varphi+\varphi\|Y\|^2}{\sqrt5}
<\frac{3/\varphi+3\varphi^3}{\sqrt5}<7. $$

Each nonzero register contributes an integer at least three: the product of its three squared readings is a positive integer, so apply the arithmetic-geometric mean inequality. Equality requires all readings to have modulus one, hence the register is $1$ or $-1$. If both registers occur they must both attain equality. Like signs give a shown step longer than $\sqrt3$; opposite signs have hidden length $\varphi\sqrt3$, excluded even at the upper endpoint. A lone $b$ gives a shown step at least $\varphi\sqrt3$ long. That leaves precisely $a=\pm1$, so the shortest displacement is unique up to sign, **not** the pair of dots realizing it. Undoing the dilation keeps that direction, the body diagonal.

Using the density argument above with room $\sqrt{300125}$, the full-set pair in spacings is $\sqrt3\,\rho\,(4\pi/(3\sqrt{300125}))^{1/3}$ in the normalized interval. It rises from just above 0.2955 to 0.4781 (rounded), then drops by a factor $\varphi$. The bound concerns the full set, not the observed crowding fraction or every finite crop.

### Can two shortest links make a golden midpoint?

**No.** The embedded golden step $U(a,b)=(b,a+b)$ gives $U^2=I+U$, hence $I+U^3=2U^2$. This is not a step of the sextic generator $t$. Every nonzero admitted address starts a triple: the hidden length shrinks at each step, and the shown points at ticks 0, 2 and 3 are distinct, with tick 2 halfway. In a closed ball of radius $R$ the triple fits exactly when $\|X\|\le R/\varphi^3$. A count that splits a tie at equality must also keep the final point.

In the normalized window the only possible shortest neighbours of a dot are its translates by $1$ and $-1$. Their hidden distance from each other would be $2\sqrt3$, greater than the window diameter $2\rho\le\varphi\sqrt3$. So the shortest links form disjoint pairs. The origin has no such neighbour since $\rho<\sqrt3$. The reversible enlargement carries this result to every positive window radius. It concerns the infinite set: a crop that misses every such pair has a different minimum if it has at least two dots.

For example, at the upper window limit start at $\varphi$. Its neighbour $\varphi+1$ is admitted but $\varphi-1$ is not. The midpoint triple is $\varphi,\varphi^3,\varphi^4$; each half spans $\varphi^2$ shortest lengths.

## Limits

- The measured window was a ball about zero. No other shape was tried. The density inequality above covers bounded open convex windows; the bound of 0.68 uses a ball and the 21-gon's round split.
- Twelve radii span the round split's range and six each the others'. A radius between them may be less crowded than 3.4. The sampled estimate found none below about 9 per cent.
- The walk was read with one choice of turn and climb for each order of rests. Its three unread heights each span their whole window.
- The sheet gap was not read: its fit presumes a lattice, and the direct deals are not one.
- The by-powers reading of the 21-gon, a third turn on one index, is a different deal and is not measured here.

## Replay

```sh
cargo test --release --features experimental --lib bands::sextic -- --include-ignored --nocapture
```

For the polygon deals the tests check the rests, the two triples, the unit, the enlargement at 4,096 dots and the four steps. For the golden join they check the basis readings, the signed action and the midpoint example with whole coefficients. The two ignored measurements print the tables.
