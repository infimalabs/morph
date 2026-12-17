# Plastic bulk, golden annulus, unit rim?

Yes, on one marked ball, **as three different measurements**. A sphere's skin is a two-dimensional curved surface. Its face-on outline is a one-dimensional circle. Between two circles in the picture is a two-dimensional *flat annulus*. The annulus has two boundary circles; the proposed unit rim is the outer one. These are not three successive boundaries of the ball.

## Where the golden annulus comes from

Take a flat disk of radius one. A concentric hole of radius $a$ leaves the fraction $1-a^2$ of the disk's area. Its inner circle has $a$ times the circumference of the outer circle. Ask for the two **fractions** to agree. Then $1-a^2=a$, so $a=1/\phi$. No golden number went in: the choice was to equate an area fraction with a length fraction. Without that choice every hole size is possible.

The [face-on projected orbits](paired-turns.md#the-two-rings-repeat-the-plastic-split-in-area) have radii $1/\sqrt{1+m}$ and $m/\sqrt{1+m}$. Requiring the outer circle to meet the unit outline gives $m^2=m+1$. The inner radius is then $1/\phi$, and the band has $1/\phi$ of the disk's area, against $1/\phi^2$ for the hole. The area odds are golden. The rim's **radius** is one; its circumference is $2\pi$.

## What the receiver can distinguish

Look straight through the unit ball along a marked axis. Open a centered aperture of squared radius $t$. It occupies fraction $t$ of the picture. For each source, find the opening for which **the source fraction inside equals the flat disk area fraction outside**, $F(t)=1-t$. Normalize each source by its own total. Odds below mean larger divided by smaller, not a radius or a total mass.

| Uniform source | Source fraction inside | Squared radius at balance | Odds |
|---|---|---:|---:|
| Curved skin | $1-\sqrt{1-t}$ | 0.618034 | golden, 1.618034 |
| Whole flat disk | $t$ | 0.500000 | unity |
| Solid bulk | $1-(1-t)^{3/2}$ | 0.430160 | plastic, 1.324718 |
| Flat annulus with hole radius $a=1/\phi$ | $\max(0,t-a^2)/(1-a^2)$ | 0.618034 | golden, 1.618034 |

The first three laws come from [cap area, disk area and chord volume](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball). For the fourth, subtract the hole from the part of the disk covered, then divide by the area left after drilling. The crossing is $t=1/(2-a^2)$ and its odds are $1/(1-a^2)$. A hole of radius $1/2$ gives odds $4/3$, not golden. The inner rim ($r=a$) is **not** the balancing aperture ($r=\sqrt{t}$).

**One golden reading cannot identify the source.** Curved skin and the golden flat annulus give the same answer at the very same balancing aperture. Open the aperture instead to radius $1/2$. The curved skin delivers $1-\sqrt{3}/2$, about **13.40%**, from two polar caps. The flat band delivers **zero**: the opening is wholly in its hole. No inference about a hidden dimension is needed; a second measurement suffices in this idealized experiment.

There is also a limit to the proposed nesting. If one cylinder must divide the disk into a golden inner disk and complementary annulus, its squared radius can only be $1/\phi^2$ or $1/\phi$. Substituting into the bulk law gives bulk odds **1.058171** or **3.236068**, neither plastic. Plastic bulk and a golden band coexist on the same object, **not as these two odds at one cylindrical cut**. Shaped interior interfaces are a [different experiment](../recursive/ring/ball.md#give-every-physical-piece-its-golden-exterior-and-plastic-bulk).

A source living only on the outer rim gives zero to every centered aperture of radius less than one. At radius one, an open disk excludes the rim and a closed disk includes it all. There is no interior balance. For **unity odds** on that one-dimensional source, use an angular observation: an antipodal cut gives two arcs of length $\pi$. That is a symmetry of arclength, not a consequence of naming the radius one.

The bulk fractions follow by integrating the sphere’s vertical chords over the disk, and the surface fractions by integrating spherical bands in height. These are geometric measures, not a time evolution or an energy law.

## Which second reading should the scanner buy?

The first two-bin image need not identify the source. Suppose the skin and ring have equal prior odds and the unknown outer radius is either $1/2$ or $1$, independently of shape. At aperture $\sqrt{1/\phi}$ both small objects lie entirely inside; both large objects give inside fraction $1-1/\phi$. Thus a photon count here can inform **size**, but not shape.

For a candidate radius $R$, open to the ring’s inner edge $R/\phi$. An ideal ring contributes zero flux inside; the skin contributes $1-\sqrt{1-\phi^{-2}}>0$. An inside photon can rule out that ring at that size. No inside photons in a finite exposure do not establish an empty aperture. The choice of radius matters because it changes what can be distinguished, not because it contains a special number.

**When to say “cannot tell.”** For each possible size, cut the projected skin into radial bands at *all* allowed openings, including the first. Put each band's light on one flat circle strictly inside that band. This [flat ring-stack construction](fractional-shadows.md#match-every-aperture-with-flat-circles) preserves the probability of every possible first and second reading. Consequently it preserves even the joint distribution when the second aperture is chosen from the first count. Every method should report **indistinguishable**; if forced to name an object, all score exactly chance under equal priors. A tilt or a distance measurement is outside this receiver.
