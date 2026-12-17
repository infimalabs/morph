# The ball seen flat

Look at a round ball along one line of sight and it shows as a flat disk. Scatter points three ways: evenly over the ball's surface, its **skin**; evenly through its inside, its **bulk**; and evenly over the flat **disk** itself. Now draw a circle in the view, centered on the disk. The **inner disk** is what the circle encloses and the **annulus** is the ring outside it.

## Skin, disk and bulk follow the powers one half, one and three halves

If the annulus covers a fraction $s$ of the disk, it contains $s^{1/2}$ of the skin and $s^{3/2}$ of the bulk. Any one share fixes the other two, even at $s=0$ or $s=1$. At half the disk the shares are 0.707107 of the skin, 0.500000 of the disk and 0.353553 of the bulk. For $0<s<1$ their logarithms stand in the ratio 1.0000 : 2.0000 : 3.0000.

- **First shown:** Archimedes, [*On the Sphere and Cylinder*](https://archive.org/stream/worksofarchimede00arch), for the skin: bands of equal height on a sphere have equal area. The bulk follows by slicing.
- **In our record:** [A reversible surface and core coordinate](../recursive/ring/ball.md#a-reversible-surface-and-core-coordinate) · [One ball gives opposite biases at its skin and in its bulk](../handbook/transport.md#one-ball-gives-opposite-biases-at-its-skin-and-in-its-bulk)
- **Standing:** proved in our notes; checked here by the command.
- **Used for:** experiments only. Nothing in the library or the governor.

## Each dimension adds half a power, so skin and bulk sit two dimensions apart

Project a uniform ball in integer dimension $d\ge2$ onto a plane. If the annulus takes fraction $s$ of the disk, it catches $s^{d/2}$ of the bulk and, for $d>2$, $s^{(d-2)/2}$ of the skin. At $d=2$ the skin is all rim. From $d=4$ up, the skin reads exactly like the bulk two dimensions below. Under a circle over half the disk, the fraction inside is 0.646447 for both the three-dimensional bulk and the five-dimensional skin.

- **First shown:** Archimedes for the three-dimensional skin. For the higher-dimensional projection see [Chafaï on Archimedes’ theorem](https://djalil.chafai.net/blog/2024/03/18/archimedes-theorem-sphere-cylinder/), an exposition.
- **In our record:** [One plane, two missing coordinates](../recursive/dimension-dial.md#one-plane-two-missing-coordinates), with a [sampling check](../../../examples/dimension_dial.rs) that does not use the formula · [A dimension that selects the swap](../recursive/ring/ball.md#a-dimension-that-selects-the-swap)
- **Standing:** proved in our notes; the figures are checked here by the command.
- **Used for:** nothing.

## Skin and bulk lean opposite ways only with one direction out of view

In three dimensions the skin crowds toward the rim of the view and the bulk toward its center: under a circle over half the disk, 0.292893 of the skin is inside and 0.646447 of the bulk. In two dimensions the skin is all on the rim, 0.000000 inside, and the bulk does not lean. In four the skin does not lean, 0.500000 inside, and the bulk has 0.750000. In five both are above a half, at 0.646447 and 0.823223. So the two lean opposite ways only when the ball has exactly one more dimension than the view.

- **First shown:** follows from the powers in the entry above.
- **In our record:** [Golden on the skin and plastic in the core of the same 3-ball](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball)
- **Standing:** proved in our notes; the figures are checked here by the command.
- **Used for:** nothing.

## The balance cuts are golden and plastic

Choose the circle so that the share of the skin in the inner disk equals the share of the disk in the annulus. That happens where the circle covers 0.618034 of the disk, the reciprocal of golden, and both shares are then 0.381966. For the bulk, choose the circle so that the share of the bulk in the annulus equals the share of the disk in the inner disk. That happens where the circle covers 0.430160 of the disk, and both shares are then 0.430160. The larger part stands to the smaller as golden to one for the skin and as plastic to one for the bulk.

Against a uniform disk, guess skin in the annulus or, in the separate bulk test, guess bulk in the inner disk. At the **minimax cut**, the false alarm rate on disk points equals the miss rate on points from the other source. Moving the cut either way raises one rate. Among a thousand evenly spaced cuts, the larger rate is smallest at 0.618 for skin against disk and 0.430 for bulk against disk.

- **First shown:** [Ghosh, Chattopadhyay and Chakrabarti](https://arxiv.org/abs/1401.6951) introduced the Kolkata index in 2014; [Banerjee and colleagues](https://arxiv.org/abs/1905.03615) later analyzed its fixed point. Neither credit is for the ball classifier. For the bulk, the index counts area from the rim inward: it is the **complement** of the inner-disk cut.
- **In our record:** [Golden on the skin and plastic in the core](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball) · [the same in the handbook](../handbook/transport.md#one-ball-gives-opposite-biases-at-its-skin-and-in-its-bulk)
- **Standing:** the [proof](../recursive/ring/ball.md#a-known-concentration-measurement-for-the-receiver) covers any decision region, not just circular cuts. The command checks the cuts numerically.
- **Used for:** nothing in the library or the governor. Whether any real work is spread like the skin or bulk of a ball is untested.

## The five balance points are five of the nine factors, and not the five stations

Give every reading a **power**: one half for the skin, one for the disk, three halves for the bulk, two for the bulk of a ball in four dimensions, and two thirds for the reading that undoes the bulk's. The balance cuts of those five powers fall at the odds 0.618034, 0.754878, 1.000000, 1.324718 and 1.618034, in the order of the powers 0.500000, 0.666667, 1.000000, 1.500000 and 2.000000. They are one, the two numbers and their two reciprocals: the top three rows of the [table of nine](stations.md#the-five-stations-make-nine-factors-and-who-is-whose-inverse). Turning a power over turns its balance odds over, so each row of that table balances a power and its reciprocal.

The five stations are 0.453398, 0.682328, 1.000000, 1.324718 and 1.618034. Three of the five agree and two do not. The bottom two rows of the nine balance powers that are no simple fractions: 0.576424 and 1.734835 at charge minus one, 0.320978 and 3.115478 at charge minus two.

One near miss is worth knowing. Golden times plastic, 2.143439, balances the power 2.9911, which is close to three and is not three.

- **First shown:** not classical; a consequence of the entries on either side.
- **In our record:** [What the inverse family does to the balanced aperture](../handbook/transport.md#what-the-inverse-family-does-to-the-balanced-aperture)
- **Standing:** proved in our notes; the figures are checked here by the command.
- **Used for:** nothing.

## Power readings are the only ones that respect "a fraction of what is left"

Take a fraction, then take another fraction of what remains. Suppose a change of reading is continuous, preserves order, and pairs every fraction from zero to one with exactly one new fraction and back. If it respects successive takes, it must raise the **fraction remaining** to a fixed positive power. Two such changes multiply their powers; the reciprocal power undoes the change. Without reversibility the conclusion fails: a reading that always says “nothing taken” respects successive takes but has no inverse.

- **First shown:** it reduces to [Cauchy's equation](https://gallica.bnf.fr/ark:/12148/btv1b8626657t.image) for functions that turn sums into sums, 1821.
- **In our record:** [Which inverse does the family supply?](../handbook/transport.md#which-inverse-does-the-family-supply), under "Characterization"
- **Standing:** proved in our notes.
- **Used for:** nothing shipped.

## Only two balls give balance odds that obey a power rule

Ask that the bulk's balance odds also satisfy "a whole power of the odds is the odds plus one". Seen on a plane, only two balls qualify: the ball in three dimensions, whose odds are plastic, and the ball in four, whose odds are golden. This is the list above read the other way: power three halves balances at plastic and power two at golden.

- **First shown:** not classical; derived in our note.
- **In our record:** [A dimension that selects the swap](../recursive/ring/ball.md#a-dimension-that-selects-the-swap)
- **Standing:** proved in our notes.
- **Used for:** nothing.

## π enters once per turned plane and cancels from shares of one flat ball

For real $d\ge0$ take the Gamma continuation $V_d=\pi^{d/2}/\Gamma(1+d/2)$ of unit-ball volume. From zero dimensions to six the volumes are 1.000000, 2.000000, 3.141593, 4.188790, 4.934802, 5.263789 and 5.167713. Gamma gives the two-step rule below, not conversely: multiplying by a positive function of period two equal to one at the integers preserves every two-step ratio and every integer volume.

| Configuration | Exact form | What π does | Printed |
|---|---|---|---|
| Unit-ball volume ratio at **arriving** dimension $d\ge2$ | $V_d/V_{d-2}=2\pi/d$ | enters once per added plane | 1.047198 at six dimensions, 1.000000 at $d=2\pi=6.283185$, 0.897598 at seven |
| Radial mass density for $d>0$; boundary measure at integer $d$ | $\frac{d}{dr}(V_dr^d)=dV_dr^{d-1}$ for $r>0$ | differentiation retains the volume constant | $3V_3=4\pi\approx12.566371$ at unit radius |
| Share inside relative radius $0\le r\le1$, $d>0$ | $r^d$ | cancels, as in the projected shares above | 0.125000, or 12.5%, inside half the radius in three dimensions |
| Share of uniform rotations inside stereographic chart radius $\lvert p\rvert\le1$ | $(2\chi-\sin 2\chi)/\pi$ with $\chi=2\arctan\lvert p\rvert$ | survives as the half turn that normalizes the angle | 0.2847570 at chart radius one half |
| Largest class share $H$ of a binary split of depth $n$ at fixed weight $0<p<1$ | $1/(\sigma^2H^2)\to2\pi$ with $\sigma^2=np(1-p)$ | enters through the turn in the Gaussian integral | at depth 4,096: 6.283952 at weight one half, 6.285040 at golden’s 0.381966, 6.284057 at plastic’s 0.430160, 6.283725 at one tenth, 6.283761 at four fifths |
| The cubic family at charge π | $r^3=1+\pi r$ | typed in as the charge | rest 1.914162; auxiliary product $\pi/3=1.047198$ |

The weight changes how fast the peak statistic approaches 2π, not the limit. For integer $d\ge2$, project a uniform surface point onto a plane. The centered disk through its projected tip has mean area $2\pi/d$ in units of squared radius. The crossing at $d=2\pi$ uses the [continued beta law](../handbook/transport.md#angular-resolution), not a plane in a fractional-dimensional space.

**First hit is not frequency.** Search all $1+2(42)(43)=3{,}613$ signed integer pairs with $|a|+|b|\le42$, including $(0,0)$. A pair hits target $t$ at tolerance $\epsilon$ when $|\varphi^a\rho^b/t-1|\le\epsilon$. These counts describe this finite search, not probabilities or a physical coupling:

| Target | Least exponent sum (5%, 1%) | Hits out of 3,613 (5%, 1%) |
|---|---|---|
| π | 4, 42 | 10, 2 |
| 3 | 4, 31 | 11, 1 |
| e | 2, 9 | 12, 3 |

The six-dimensional volume step and the auxiliary product at charge π agree because each equals $\pi/3$.

- **First shown:** [Weisstein, *Hypersphere*](https://mathworld.wolfram.com/Hypersphere.html) explains the volume recurrence; the peak height follows from Stirling’s formula at a binomial mode, [as De Moivre found it](https://www.york.ac.uk/depts/maths/histstat/demoivre.htm); the angle law of uniform rotations is in [Shuster on uniform attitude distributions](https://malcolmdshuster.com/Pub_2001b_C_sb2_MDS.pdf).
- **In our record:** [Radial mass and composition](../recursive/gamma-and-places.md#a-ball-you-can-compose) · [The equal-volume step](../recursive/dimension-dial.md#one-plane-two-missing-coordinates) · [Repeat the split on the space of rotations](../recursive/README.md#repeat-the-split-on-the-space-of-rotations) · [A limit computed without angles](../recursive/spectral.md#a-limit-computed-without-angles) · [What changes between three and π](../../proofs/pump/pi.md)
- **Standing:** proved in the linked notes; the figures are checked here by the command.
- **Used for:** nothing in the library. No row ties π to golden or plastic beyond what a half weight gives.

[All annotated identities](README.md)
