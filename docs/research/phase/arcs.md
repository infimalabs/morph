# Do the arcs change direction near the poles?

**Measured.** At 100,000 dots the contrast is sharp. From nine tenths of the way up each hemisphere to its pole, the crystal changes its leading step three times in the belt between 0.80 and 0.95 of the radius, and twice in the shell outside it. The 14-gon by powers keeps one step in both, a jump of 5,377 dots. **At 1,048,576 dots that same reading changes leader three times at each pole.** The 14-gon at its rests changes leader at both counts, like the crystal. No law here forbids a change.

These are jumps between neighbouring centres, not lines traced on a particular screen. Compare [crowding at the poles](ball-bands.md#what-keeps-the-poles-even) and [the directions of the sheets](ball-bands.md#which-way-the-sheets-lie). A shortest step need not be perpendicular to the widest gap.

## What counts as a change?

**From the code.** By powers the [deal](../../../src/cover.rs) adds a fixed pair of turns at each tick. A family of links is a fixed absolute index difference. At their rests the two laws [walk a strip](../../../src/clocks.rs). The next step depends on which moves stay inside the window. A family here is the difference of the two integer coefficients of $t,t^2$, up to overall sign. A whole turn drops out. Two links with different rank differences can therefore belong to the same family.

**Proved.** A fixed tick does not imply a fixed nearest neighbour. At radius $r$ and signed axial height divided by radius $h$, the distance for a longitude difference $a$ alone is $2r\sqrt{1-h^2}|\sin(a/2)|$. For a change in $h$ alone the local length per unit change is $r/\sqrt{1-h^2}$. Near a pole the first cost falls and the second rises. The chart can thus exchange the lengths of two steps without changing either clock. Which actual families win is measured below.

For each centre find its nearest other centre, then the nearest of a different family, anywhere in the ball. Three candidates suffice: only two neighbours can differ by the same step up to sign. Break distance ties by earlier index. Within each band:

1. The **leader** is the family most often nearest. The **other** is the remaining family most often among the first two. Break equal counts by the lexicographically greatest step, first nonzero coordinate positive. No leader tied; a leader can have less than half the votes.
2. Project each link into the tangent plane at its starting dot. Measure pitch from the poleward meridian, positive toward east in [the neighbour frame](ball-bands.md#which-way-the-neighbours-lie). Average each family's pitches over its appearances in either place by doubling the angles, averaging the unit vectors and halving the resulting angle. Opposite ends of a line agree. A change from +89° to −89° would only turn the line by 2°.
3. Compare consecutive bands, not successive members of a single arc. A leader change marks the start of the new band, not an exact crossing height. Test for halving by doubling the new step and comparing it with the old one.

## Where the steps exchange

**Measured.** The tables show the northern belt $0.80\le r<0.95$. Height is the lower edge of $|h|$, in tenths up to 0.90 and then in steps of 0.005 through 1. Each entry gives leader/other pitch in degrees, rounded. **L** marks a new leader, **S** a change of the other family alone. Replay all four tracks per deal (each pole, this belt and the shell $0.95\le r\le1$) with:

```sh
cargo test --release --features experimental --lib polar_steps_and_pitch -- --ignored --nocapture
```

The replay prints heights in thousandths, step labels, nearest votes for the leader and top-two votes for the other, out of the printed number of dots. It also prints the previous leader's top-two votes in the new band. The smallest bands have 33 dots at the lower count and 371 at the higher. No band is omitted.

### 100,000 dots

| Height | 7 rests | 14 rests | 7 powers | 14 powers |
|---:|---:|---:|---:|---:|
| 0.000 | -39/+66 | +53/-25 | +24/-35 | +12/-63 |
| 0.100 | -38/+65 | +52/-25 | +24/-34 | +12/-63 |
| 0.200 | -37/+64 | +51/-24 | +23/-33 | +11/-62 |
| 0.300 | -35/+63 | +49/-22 | +22/-32 | +11/-60 |
| 0.400 | -33/+60 | +46/-21 | +20/-29 | +10/-58 |
| 0.500 | S -30/-65 | S +42/-54 | +18/-26 | +8/-54 |
| 0.600 | -26/-60 | +37/-49 | +15/-22 | L -49/+7 |
| 0.700 | L -53/+43 | S +32/+65 | S +12/-73 | -42/+6 |
| 0.800 | S -41/+67 | L +54/-29 | +8/-65 | S -31/+54 |
| 0.900 | -34/+61 | +46/-21 | L -56/+84 | L +83/+42 |
| 0.905 | L +60/-32 | +45/-20 | -55/+84 | +83/+41 |
| 0.910 | +59/-31 | S +44/+72 | -53/+83 | +82/+39 |
| 0.915 | +58/-30 | +43/+71 | -52/+83 | +82/+38 |
| 0.920 | +56/-29 | +41/+70 | -50/+83 | +82/+36 |
| 0.925 | +54/-27 | +40/+69 | -48/+82 | +81/+35 |
| 0.930 | S +52/-55 | +38/+68 | -46/+82 | +81/+33 |
| 0.935 | +50/-54 | +36/+67 | -44/+81 | +80/+31 |
| 0.940 | +48/-51 | +34/+65 | -42/+81 | +79/+29 |
| 0.945 | +46/-49 | +32/+63 | -41/+80 | +78/+27 |
| 0.950 | +43/-46 | +30/+61 | -40/+79 | +77/+25 |
| 0.955 | +40/-51 | L +59/+28 | L +78/-38 | S +76/+46 |
| 0.960 | +37/-49 | +57/+25 | +77/-36 | +75/+44 |
| 0.965 | S +34/+63 | +54/+23 | +76/-33 | +73/+41 |
| 0.970 | L +59/+30 | S +51/-45 | +73/-30 | +70/+37 |
| 0.975 | +54/+26 | +49/-41 | S +70/-40 | +66/+33 |
| 0.980 | +46/+21 | S +43/-56 | +66/-47 | S +60/-39 |
| 0.985 | S +42/-41 | +35/-47 | +58/-40 | S +51/+60 |
| 0.990 | S +37/+56 | L -49/+44 | +42/-31 | +36/+46 |
| 0.995 | L +45/+54 | L -46/+38 | S +21/+48 | +18/+48 |

### 1,048,576 dots

| Height | 7 rests | 14 rests | 7 powers | 14 powers |
|---:|---:|---:|---:|---:|
| 0.000 | -33/+61 | -57/+29 | -35/+68 | -29/+34 |
| 0.100 | -32/+60 | -57/+28 | -34/+67 | -28/+33 |
| 0.200 | -31/+59 | -55/+27 | -33/+66 | -27/+32 |
| 0.300 | -29/+58 | -54/+26 | -31/+65 | -26/+30 |
| 0.400 | L +55/-27 | -51/+24 | -29/+63 | -24/+28 |
| 0.500 | +52/-25 | -47/+21 | -26/+60 | S -21/+61 |
| 0.600 | S +46/-57 | S -42/-74 | L +55/-22 | -18/+57 |
| 0.700 | L -49/+39 | -35/-70 | S +47/+15 | S -14/+76 |
| 0.800 | L +61/-37 | L -59/-26 | S +35/-81 | L +68/-10 |
| 0.900 | +52/-27 | S -50/+40 | L -79/-41 | S +60/-37 |
| 0.905 | +51/-26 | -49/+39 | -78/-40 | S +59/-80 |
| 0.910 | S +49/+17 | -47/+38 | -78/-41 | +58/-80 |
| 0.915 | S +48/-57 | -46/+36 | -77/-40 | +56/-79 |
| 0.920 | +46/-56 | -44/+35 | -76/-38 | +54/-79 |
| 0.925 | +44/-54 | -42/+33 | -75/-37 | +53/-78 |
| 0.930 | +42/-52 | S -41/-72 | -74/-35 | +51/-77 |
| 0.935 | +41/-50 | S -39/+63 | -73/-33 | +49/-76 |
| 0.940 | +39/-47 | -36/+61 | -72/-31 | +46/-75 |
| 0.945 | +37/-45 | -34/+59 | -70/-29 | +44/-74 |
| 0.950 | +35/-42 | -32/+56 | S -69/+62 | +41/-73 |
| 0.955 | S +32/+66 | -29/+53 | -67/+60 | +38/-71 |
| 0.960 | +30/+63 | L +50/-26 | -64/+56 | L -69/+34 |
| 0.965 | L +60/+27 | S +48/-56 | S -61/+76 | -66/+32 |
| 0.970 | +56/+23 | +46/-52 | -56/+73 | S -62/+70 |
| 0.975 | +50/+20 | L -46/+41 | -51/+70 | -57/+66 |
| 0.980 | S +45/-70 | -39/+35 | -44/+66 | L +60/-51 |
| 0.985 | +39/-66 | L +57/-33 | -34/+58 | +51/-41 |
| 0.990 | L +54/+29 | +45/-25 | L +46/-27 | +43/-35 |
| 0.995 | S +42/-51 | L +50/+33 | L +90/+29 | L +89/+24 |

## Did a step split in half?

**Measured.** No leader was half its predecessor. Across 32 tracks and 2,242,020 centres, 117 adjacent bands changed leader. In 113 of those the old family still appeared among the two shortest at some centres in the new band. The four exceptions were all seven by powers: both poles at 0.900 in the belt at 100,000 and at 0.995 in the shell at 1,048,576. The leader's pitch changed sign 68 times, always when the family changed. In 32 of those changes the two printed pitches before rounding to whole degrees differed by more than 90°: the shorter rotation of the line passes through east–west rather than the meridian.

- At 100,000 the crystal's northern leader changes at 0.905 from $(4,-9)$ to $(9,-13)$. The new one wins 44 of 84 votes. The old one remains among the first two at **all 84** centres. Fourteen at its rests changes at 0.955, 0.990 and 0.995. Fourteen by powers holds its lead throughout the cap in both radial bands and both hemispheres.
- At 1,048,576 the northern belt of fourteen by powers goes from lag 27,148 to 21,771 at 0.960, to 5,377 at 0.980 and to 16,394 at 0.995. At 0.980 the new leader wins 689 of 906 votes and the old one remains among the first two at **all 906** centres. The southern belt makes the middle exchange at 0.975. Both shells change at 0.965, 0.990 and 0.995.

**Inference.** Two families trading places can account for a turn in the most visible row without either row breaking. These bands do not establish that a particular visible arc bifurcates, or that the exchange causes better coverage.
