# What the dealers round, and what a unit does to an address

Conformal geometric algebra adds two dimensions so that points are null and motions are linear. This page asks whether the heptagon's ring already gives the dealers something of that kind. It reads the two dealers of [the cover at rests](one-ring.md#one-ring-gives-two-covers-or-six): the crystal's own, and the walk that deals any law at its rests. The laws are the heptagon's `1 -2 -1` and the 14-gon's `-1 -2 1`.

The answer has three parts.

- A dot's address is whole numbers and every step adds whole numbers. Which whole numbers a deal holds is decided by whole-number comparisons. Put to the ring itself, every such decision of both dealers agrees at 1,048,576 dots for both laws.
- What the dealers round is the rests, the calculations that set up the walk, and the shares they show. Two readings are kept from that rounding at no added step for a dot: the turn's steps come from the law's whole coefficients, and a wide height is read from its top 64 bits.
- A unit of the ring moves a full address by a whole-number table and stretches each reading by its own factor. In logarithms that is one fixed shift. It is not a motion of the dealers' dots: they drop whole turns, and a unit does not respect that.

**Limit of the comparison.** The ring's norm is a cubic form, so it gives no inner product and no null cone of points. A unit stretches its three readings unequally, so it is not a conformal motion. What the ring has in common with the conformal model is that moves are exact and linear. For the conformal model itself, [the null lift in a solid ball](vector-cells.md#does-the-null-lift-save-digits-in-a-solid-ball) finds that the gain there comes from moving the origin to a site, with no added coordinate to store.

```sh
cargo test --locked --offline --lib clocks::tests::exact -- --nocapture
cargo test --locked --offline --release --lib every_decision_agrees_with_the_ring_to_1_048_576 -- --ignored --nocapture
```

## How a decision is put to the ring

Write $t = 2\cos(2\pi/7)$, so $t^3 = 1 + 2t - t^2$. The heptagon's rests are $t$, $t^2-2$ and $1-t-t^2$; the 14-gon's are those negated. Every reading of a whole number of either law is $c_0 + c_1 t + c_2 t^2$ with whole $c$.

**Proved.** The replay bounds $t$ between two whole numbers of units $2^{-60}$ by bisecting the law in whole numbers, and the window's width $\sqrt{7n}$ between two whole numbers of units $2^{-52}$ by a whole-number root. A reading then lies between two whole numbers, and its sign is settled when both have one sign. No rounding enters. A decision the bounds cannot settle is counted as open, and none was.

**Proved.** The ring has no ties. A reach is a number of the cubic field, and the window's edges are half a unit below zero and $\sqrt{7n}$ less that half. A reach of minus one half would be a root of a whole-number law that is not whole. A reach on the far edge would put $\sqrt{7n}$ in the field: where $7n$ is not a square that is a square root in a field of degree three, and where it is a square the reach would again be a half. So every decision has an answer, and a dealer can differ from the ring only by rounding.

## Every decision, both laws

**Measured.** The dealers' decisions against the ring's. "Differ" counts decisions the ring makes the other way.

| Deal | Dots | Is a reach in the window? | Differ | Nearest to an edge | Dealt reach off by at most |
|---|---:|---:|---:|---:|---:|
| Crystal | 100,000 | 152,412 | 0 | $9.4\times10^{-4}$ | $1.07\times10^{-13}$ |
| Seven at rests | 100,000 | 304,596 | 0 | $9.4\times10^{-4}$ | $1.07\times10^{-13}$ |
| Fourteen at rests | 100,000 | 304,596 | 0 | $2.8\times10^{-3}$ | $2.63\times10^{-14}$ |
| Crystal | 1,048,576 | 1,380,020 | 0 | $9.4\times10^{-4}$ | $3.47\times10^{-13}$ |
| Seven at rests | 1,048,576 | 2,974,998 | 0 | $9.4\times10^{-4}$ | $3.47\times10^{-13}$ |
| Fourteen at rests | 1,048,576 | 2,975,018 | 0 | $1.1\times10^{-3}$ | $8.5\times10^{-14}$ |

The replay checks one or two edges per crystal dot and both edges of each step the walk tries, even when the first answer alone rules it out. Distances are in units of the reach, of which the window at 1,048,576 dots is about 2,709 wide.

A decision can differ only if it falls within the rounding of an edge. The nearest came nine orders of magnitude outside it. **Inferred**, taking reaches as evenly spread: about four deals in ten thousand million of this size would hold one such decision. That is a count of chances, and no count of dots is proved free of them.

**Proved for these deals.** The crystal starts at zero. Its two steps each climb, one reaches forward and one back, each by less than the exact width, and the two magnitudes together exceed that width. The [replay](../../../src/clocks/tests/exact.rs) checks these strict inequalities in the ring, and that the determinant on the two free coefficients is $\pm1$. The walk at rests starts at zero too. Its first two steps pass the same checks and its third is their sum. It tries them in increasing order of climb.

Why that checks the search: every possible step is a whole combination of the two. Opposite signs would take the reach outside the strip, and two nonpositive coefficients cannot climb. At most one single step fits, and if one fits any pure multiple climbs at least as far. If neither fits no pure multiple fits, but their sum does: it backs off the overshoot on either side by less than a width. Every mixed forward combination climbs at least as far as the sum. Thus these steps suffice regardless of which basis the search tried. Agreement at the edges proves the same first $n$ pairs in the same order, not that a square window contains exactly $n$ pairs.

| Deal | Dots | Decision | Asked | Differ |
|---|---:|---|---:|---:|
| Each of the three | 1,048,576 | On which side of the seam is the turn? | 1,048,576 | 0 |
| Crystal's window | 1,048,576 | Is the climb below the width? | 1,048,582 | 0 |
| Seven's window at rests | 1,048,576 | Is the climb below the width? | 1,048,582 | 0 |
| | | Which whole turn brings the first reading nearest zero? | 1,048,581 | 0 |
| Fourteen's window at rests | 1,048,576 | Is the climb below the width? | 1,048,575 | 0 |
| | | Which whole turn brings the first reading nearest zero? | 1,048,574 | 0 |

The same holds at 100,000 and at 1, 7, 100 and 4,096.

## Every rounding the dealers hold

The dealers are in [clocks.rs](../../../src/clocks.rs). “Real” means an output share, not a decision about whether an address belongs. It must be displayed in binary64 even when its exact value has no finite binary expansion.

| What is rounded or fixed | What it decides | In whole numbers | Measured |
|---|---|---|---|
| The rests, each the nearest binary64, and the reach and climb built from them by products and differences that each round | Which whole numbers lie in the window | The sign of a ring number between whole bounds | No decision differs, tables above |
| The binary grids for reach and climb, chosen separately | Keep the binary64 forms and inset exactly when they fit | Clear the binary denominators | Reach has $2^{52}$ ticks per unit for seven and $2^{51}$ for fourteen; both laws fit |
| The coarser grid taken when the exact one does not fit, rounded by half a grid unit | The same decisions, for laws with far larger coefficients | The same | Neither law takes it |
| The room one whole number takes, 7 | The window's width | The root of the discriminant, 49 from the law's coefficients | Both dealers hold 7 exactly |
| The width $\sqrt{7n}$, rounded once, then raised to the next grid unit | The window's far edge | The whole-number root | The edge is $1.29\times10^{-13}$ too far at 1,048,576; no decision differs |
| The half unit below zero where the window starts | The near edge | Half a unit is a whole number of grid units | Exact for both laws |
| Each step of the turn: a place of the circle's $2^{64}$ within $2^{-65}+2^{-70}$ of a turn of a power of the law's own rest. A first rest that is not the binary64 nearest a rest of its law keeps the binary64 number's powers, cut at 64 places | The turn | The law's rest held between two numbers where the law, read in whole numbers, changes sign | Each step of both laws is the place nearest the ring's power, [below](#the-turns-steps-come-from-the-law) |
| The turn's share: the top 53 of the 64 places | The shown turn, and its side of the seam | The whole part of the first reading | No side differs; the share is real |
| Height and window depth: convert a grid reading to binary64, divide by the width times the scale, cap at the float below one | Display only | Real: even with a whole width the quotient need not be dyadic | No dealt height needed the cap |
| Order: convert rank and count, add a half to the rank, divide, cap a valid slot rounded to one | Display only | Real: a ratio of whole numbers | Only the division can round through $n=2^{52}$; no cap there |
| The window's depth: the climb against the width on the climb's grid | Where a window stops | The sign of a ring number | No decision differs |
| The whole turn the window at rests takes out: the first reading in binary64, rounded | The constant of the address | The nearest whole number between whole bounds | No address differs |
| The walk's reduction, search box and limits, detailed below | Which addresses to try and whether to refuse setup | Check the returned basis and sum in the ring | Neither law refused; no failed step checks |
| The width's root for a law of four rests or more, by a library power | The far edge of each reach | Compare cubes or higher powers | Not read here: neither law uses it |

### What can change the search but not the answer

**Measured.** At each of 1, 7, 100, 4,096, 100,000 and 1,048,576 dots the crystal, seven at rests and fourteen at rests all opened. Of these 18 setups, none was refused and none failed the whole-number checks above. The crystal's square-window start and basis also passed at all six sizes. The counts in the edge tables are separate. The check is on the steps the search actually returned, not on whether an exact reduction would choose the same intermediate columns.

- **Room.** The crystal takes the absolute determinant of its two rounded forms, or the supplied 7 for the square window. The general walk multiplies absolute rest differences. For product $P$ it sums $(|a|+|b|)/|a-b|+2$ over pairs and multiplies by $4\epsilon P^2$, where $\epsilon=2^{-52}$. Only if this allowance is below a quarter and covers the gap from $P^2$ to its nearest integer of at least one does it use that integer's square root. Otherwise it keeps $P$. The law gives the independent answer: both discriminants are 49. The width uses at least one dot even for empty input.
- **Grids.** Exact scaling requires finite inputs and scaled coefficients below $2^{62}$ in magnitude. Only the crystal can fall back: put the leading bit at 61 with scale at most $2^{1023}$ and round to nearest, ties even. Its inset is $\min(1,\sqrt{\text{room}})/2$, rounded the same way on the grid. The walk takes $\min(1,W)/2$ on each reach and zero on climb. Both give the exact half on reach here. The crystal requires positive finite scaled width below $2^{127}$, rounds up for the exclusive bound and checks the same upper limit on window depth. Its integer strip reduction needs no tolerance. A floating inverse of the grid forms bounds the coefficients through one extra step; nonfinite extents or extents reaching $2^{61}$ refuse the deal.
- **Depth.** For degree $d$ the walk starts at $4\,\text{room}/W^{d-2}$, truncates the scaled depth to a whole tick and doubles the depth after each unsuccessful search, with 64 attempts. Widths rounded up on the grids and the scaled search depth must stay below $2^{100}$; a zero first slope also stops setup. The inverse polynomial weights bound coefficients with a half-turn allowance, rounded out and padded by one. The final check extends to four widths plus the search depth. Coefficient magnitudes must stay below $2^{52}$.
- **Basis.** [The step search](../../../src/clocks/window_basis.rs) scales its sides to at least one tick and lowers the working height by factors of 256 down to the target. It rounds a projection to the nearest integer for subtraction when its magnitude exceeds 0.501. It swaps columns when the next squared orthogonal length falls below $0.75$ minus the squared projection coefficient, times the previous squared length. These are choices of work: the actual column operations are whole subtractions and swaps. Nonpositive or nonfinite squared lengths, $4096d$ rounds exhausted, or a multiplier or coefficient reaching $2^{52}$ can stop reduction.
- **Box.** A positive row scale applies to both sides. Integer conversions and interval arithmetic expand out by one float; a pivot interval containing zero refuses. Back substitution takes the ceiling of the lower end and the floor of the upper. Extents and reconstructed coefficients must stay below $2^{52}$ in magnitude; at most $2^{24}$ visits are allowed. Admission then uses integer products, not the projected intervals. Those limits can refuse work, not admit an extra step.

The [order guard](../../../src/turn.rs) matters even before integer ranks lose precision. At $n=2^{52}+2$ the final rank is odd and adding a half rounds to $n$. The replay checks that this slot returns the float below one. Above $2^{53}$ even the rank and count conversions can round.

**Measured: the shown turn is the ring's to its last place.** At 1,048,576 dots the turn before its cut is within $5.57\times10^{-18}$ of the ring's for both laws. The shown share is the ring's own 53 places for 1,022,551 of the heptagon's dots and 1,022,522 of the 14-gon's. Each of the other 26,025 and 26,054 is one unit of the last place off, and none is further: a share is cut, not rounded, so a turn that near the edge of a place can fall on either side of it. The replay bounds the ring's turn on a circle of $2^{100}$ places, and its bounds settled the ring's share for every dot.

**Measured: a wide window leaves 63 bits.** On a grid of $2^{52}$ to a unit, readings can exceed the signed range once the width passes 2,048, first possible at 599,187 dots. At 1,048,576 dots 255,925 of the heptagon's heights exceed it, at 4,194,304 dots 2,609,002 and at 16,777,216 dots 13,606,616. The 14-gon's reach grid is $2^{51}$ and none of its heights do at 1,048,576.

## How the dealers round

### The turn's steps come from the law

**Proved.** A binary64 rest between one and two has 52 places below the point, and the circle holds 64. So a step is not taken from the binary64 rest. One step of Newton's rule from that rest finds the law's own, which is then held between two numbers where the law, read in whole numbers of $2^{-96}$, takes opposite signs by more than the reading can have lost. Where that holds power $k$ of the rest to within $2^{-70}$ of a turn, step $k$ is the circle's place nearest what is held: within $2^{-65}+2^{-70}$ of the power itself. Where it does not, the law's steps are not taken. A turn adds each step as often as its coefficient is large, so before its cut it is within that much times the sizes of its coefficients. At 1,048,576 dots those sizes sum to at most 1,834 (measured), which gives $5.13\times10^{-17}$: under one unit of the 53rd place, $1.11\times10^{-16}$. The cut to 53 places can then differ from the ring's by one unit and by no more.

**Proved: the step is the nearest place for these two laws, and not for every law.** A power within $2^{-70}$ of a turn of the middle of two places can take either. The replay bounds each power of the heptagon's rest and of the 14-gon's on its own circle of $2^{100}$ places, and the whole of each bound lies within half a place of the step taken: `what_the_dealers_fix_once_is_exact_for_both_laws`. For $x^2-60{,}020{,}683\,x+243{,}676$ the greater rest's turn lies under the middle of two places by less than $2^{-70}$, and the step taken is the upper, the farther of the two: `a_law_s_step_is_within_its_bound_and_can_be_the_farther_of_two_places`, in whole numbers. Either place is within $2^{-65}+2^{-70}$ of the power, so the bound on a turn stands; what fails for such a law is only the word nearest.

**Proved: only the first rest is checked.** The walk rounds the coefficients of the polynomial built from all the supplied rests to get a candidate law. Both ends of the bracket around a root of that law must round to the supplied first rest. If this fails, the walk uses the binary64 powers of the first rest, cut toward zero at 64 places.

In `a_turn_takes_its_law_s_steps_only_where_the_first_rest_names_the_law_s`, moving the heptagon's first rest one binary64 place either way leaves the candidate law unchanged but fails that check. So does supplying $(1.25,-0.5,-1.75)$: the coefficients round to the heptagon's, but $1.25$ is not its nearest binary64 first rest. Taking only the first two heptagon rests gives the candidate $x^2-x-1$, whose roots match neither.

The check does **not** establish that the remaining rests belong to the law. Add $1/16$ to the heptagon's second rest alone. The sum is no longer whole, yet the polynomial changes by $-(x-t_1)(x-t_3)/16$. Since both unchanged rests have magnitude below two, every coefficient changes by less than a quarter. The rounded law and first rest still match, so the turn still takes the heptagon's steps.

**Proved: the crystal and the walk still deal the same turn.** At the heptagon's rests the walk recovers the crystal's law and first rest, so the two take the same steps and every turn they deal is equal bit for bit. The replay checks the steps equal, and each against a second bound on the ring's rest, by bisection on $2^{100}$ places.

The heptagon's steps are worked out as the crate is compiled. At a deal the crystal, and the walk handed the heptagon's rests, compare their numbers with the heptagon's own and look the steps up. Another law's are worked out once a deal. The arithmetic for a dot is the same two multiplications and one sum around the circle. The reach and the climb are untouched, so no decision of the tables above can move: the whole numbers dealt and their order are the same at every count read here.

### A wide height is read from its top 64 bits

On the heptagon grid, a height numerator fits an unsigned 64-bit word through 2,396,745 dots, before the width passes 4,096. For a wider numerator keep its top 64 bits and set their low bit if anything below was lost. This preserves the leading 53 bits, the next bit and whether any later bit is set, exactly what rounding to binary64 needs. Restore the omitted power of two.

`cargo test --release --lib every_share_is_the_whole_reading_s_to_16_777_216 -- --ignored --nocapture` compares every share against direct 128-bit conversion through selected counts up to 16,777,216. The [turn control](../../../src/clocks/tests/probe.rs) zeros the two turn steps and checks that each height and rank survives.

For a shorter check, `cargo run --release --example deal_work` reports separate sums of turn, height and rank for both dealers. For WebAssembly build the same example with `--target wasm32-unknown-unknown` and call `main(0, 0)` with `env.millis` and `env.report` as in the [ball replay host](../../../viz/tests/ball/index.html). Compare the three sums at the same count. Matching sums do not establish pointwise equality or a speed advantage.

## What a unit does

**Proved**, and replayed in whole numbers by `a_unit_moves_an_address_by_whole_numbers_and_shears_the_dealers_readings` on 343 addresses and the units $t$ and $1+t$.

1. *The address.* Multiplying $a_0 + a_1 t + a_2 t^2$ by $t$ gives $a_2 + (a_0 + 2a_2)t + (a_1 - a_2)t^2$, and by $1+t$ gives $(a_0+a_2) + (a_0+a_1+2a_2)t + a_1t^2$. Each is a table of whole numbers. Their determinants are $+1$ and $-1$.
2. *The readings.* Reading at a rest keeps sums and products, so each reading of the product is the reading of the whole number times the unit's reading there. For $t$ the three factors are 1.2470, −0.4450 and −1.8019.
3. *The norm.* The product of the three readings is a whole number. It is zero only for zero: the law does not factor, so no reading of a nonzero whole number is zero. A unit's norm is $\pm1$, the determinant above, so a unit keeps the size of every norm and $1+t$ reverses its sign.
4. *The dealers' readings.* Write $z_1$ for the first reading with its whole turns, and $u_1, u_2, u_3$ for the unit's. The reach $z_2 - z_1$ becomes $u_2(z_2 - z_1) + (u_2 - u_1)z_1$, and the climb likewise with $u_3$. Each takes a share of the first reading: a shear.
5. *Dots.* A whole number and the same plus one are one dot: one turn, one reach, one climb. After the unit they differ by $u$, whose reach $u_2 - u_1$ is not zero. So a unit other than $\pm1$ is not a map of dots at all.

Item 4 with one representative chosen for each turn is the argument of [why the crystal is different](nested-centres.md#why-the-crystal-is-different), which shows that it is still a shear and never a similarity. Item 5 says the choice cannot be avoided.

**Proved: in logarithms a unit is one shift.** By item 2 the logarithms of the sizes of the three readings each gain the logarithm of the unit's reading. The three gains sum to zero, because the norm is $\pm1$. The replay finds the shifts of $t$ and $1+t$ as

$$(0.220724,\,-0.809587,\,0.588863)\qquad(0.809587,\,-0.588863,\,-0.220724),$$

the same for all 342 nonzero addresses. The second is the first with its entries carried round and negated. Carrying the rests round is a third of a turn of the plane of zero sum, so the shifts form a triangular lattice there.

**Cited.** The two span an area of 0.525455 in the first two coordinates, which is the field's regulator, [0.525454682123](https://www.lmfdb.org/NumberField/3.3.49.1). So $t$ and $1+t$ with $-1$ give every unit. The same source gives the powers of a rest as a basis of the field's whole numbers, so the ring is all of them.

So the nonzero whole numbers, drawn by the logarithms of their readings, repeat exactly under that lattice: self-similar has become periodic.

**Inferred: what that would let a dealer choose.** Not the present windows. They are cut in reach and in turns less whole turns, and by items 4 and 5 a unit carries neither into itself. Showing whole readings instead lets a unit stretch the readings and scale the window, though unequally. In logarithms a dealer could keep one representative **per unit orbit** in a half-open cell of the shift lattice, resolving the sign separately. The sum of the three logs is the log of the absolute norm. Shifts cannot change that sum: for instance 1 and 2 have norms 1 and 8, so no unit moves one to the other. Ordering the representatives by norm would still need a rule for ties. Neither deal was built or measured here.

## Which units give a midpoint?

**Nine pairs, but only one reaches into the body of the window.** About eleven per cent of the crystal's dots have an exact midpoint address. This says little about crowding: in the million-dot ball, just two dots have a neighbour within three quarters of a spacing **by a link in one of these triples**.

**Proved for the full ring.** This is not a search along powers of a single clock. For any nonzero address $m$ write the two distinct endpoints as $(1-z)m,(1+z)m$ with $z\ne0$. Both multipliers are units exactly for the following $z$, their two conjugates each, and their negatives. Negation just exchanges ends.

| Difference from one | Endpoint multipliers |
|---|---|
| $t$ | $1-t,\ 1+t$ |
| $t^2-1$ | $2-t^2,\ t^2$ |
| $3t+2t^2$ | $1-3t-2t^2,\ 1+3t+2t^2$ |

**Why no others?** Distinct rational units cannot average to one. So $z$ has degree three. Write its polynomial as $X^3-AX^2+BX-C$. The two norms $1+B\pm(A+C)$ must each be $1$ or $-1$. Thus $B=0,-1,-2$; take $A+C=1$ for $B=-1$ by exchanging ends, and otherwise $A=-C$ with $C>0$. The discriminant $\Delta$ must be **49 times a square**: the change from $1,t,t^2$ to $1,z,z^2$ multiplies the discriminant by its squared integer determinant.

Substitute in $\Delta=A^2B^2-4B^3-4A^3C-27C^2+18ABC$. The table puts it strictly between $L^2$ and $(L+1)^2$ whenever $|C|\ge31$. The last column is the entire remainder passing the discriminant test for $0<|C|\le30$.

| $B$ | $L$ | $\Delta-L^2$ | $(A,B,C)$ left |
|---|---|---|---|
| $0$ | $2C^2-7$ | $C^2-49$ | $(-7,0,7)$ |
| $-1$ | $2C^2-3C-2$ | $3C^2-36C+1$ | $(2,-1,-1)$ |
| $-2$ | $2C^2+3$ | $C^2+23$ | $(-1,-2,1)$ |

Each cubic gives at most three roots. The [whole-number replay](../../../src/clocks/tests/exact/midpoints.rs) finds all nine distinct unordered pairs above among $\pm t^i(1+t)^j$, $-14\le i,j\le14$. This attains the bound without assuming this box exhausts the units.

### Which other fractions occur?

**Proved for the full ring.** From $x$ towards $y$, the ordered pairs of distinct units with one at fraction $p/q$ are as follows, up to reversing the ends for $1-p/q$. Each listed $z$ gives three pairs, one per conjugate. Only halves discard the reverse order, so $2/4$ gives the same nine as $1/2$.

| Fraction | Possible $(A,B,C)$ | $z$ | Pairs |
|---|---|---|---:|
| $1/3$ | $(-1,-2,1),\ (-2,-1,1)$ | $t,\ 1-t^2$ | 6 |
| $1/4$ | none | | 0 |
| $1/5$ | $(4,3,-1)$ | $1-t$ | 3 |
| $2/5$ | none | | 0 |

Take $r=q-p>p$ with $p,r$ coprime. Since $r(1-x)=p(y-1)$, Bézout gives $x=1-pz$, $y=1+rz$ for a ring number $z$. Again $z$ has degree three: rational units are just $\pm1$ and no distinct pair of them straddles one. Use the same polynomial as above. The norms $s,u$ of $x,y$ give

$$\frac{s-1}{p}=-A+pB-p^2C,\qquad \frac{u-1}{r}=A+rB+r^2C.$$

Thus $k=((s-1)/p+(u-1)/r)/q$ is whole, $B=(p-r)C+k$ and $A=-prC+pk-(s-1)/p$. Trying both signs for each norm leaves only two cases:

- **Both positive.** Put $M=prq$ and $H=(r-p)(4(r-p)^2+18pr)$. Then $\Delta/C^2=M^2C^2+HC-27$ must be a whole square, since it is a rational square and an integer. Multiply by $(M/2)^2$ to get

  $$L^2-(H/4)^2-27(M/2)^2,\qquad L=M^2C/2+H/4.$$

  Here $M$ is even, $4$ divides $H$, and in the four rows $M\ge6$, $0<H\le18M$. For $|C|\ge31$ the amount subtracted is at most $27M^2$, less than the gap $2|L|-1\ge31M^2-9M-1$ to the next square down.
- **Both negative, only at a third.** Now $9\Delta=(18C^2-C+6)^2-C^2-96C+9$. The remainder cannot vanish since $2313$ is not a square. For $|C|\ge31$ its size is at most $C^2+96|C|+9<2(18C^2-C+6)-1$, again too small to reach another square.

The same [integer replay](../../../src/clocks/tests/exact/midpoints.rs) therefore suffices: for $0<|C|\le30$ keep only positive discriminants that are 49 times a square. This gives the table's second column, an upper bound of three pairs per cubic. The listed roots attain it by substitution. **Measured check:** the exponent box above finds every one by looking up $y=(q-rx)/p$ exactly. It also finds 42 units whose complement to one is a unit.

### Which midpoints does the crystal keep?

Use the [window's convention](../../../src/clocks.rs): lift each dealt pair $(i,j)$ to the unique $m=k+it+jt^2$ with first reading in $[-1/2,1/2)$. The replay takes **exactly the requested count in climb order**, not a square crop. It brackets the first reading in whole numbers to decide $k$, and requires both full endpoint addresses in that same set. No wrapping an endpoint back into the set. Dropping $k$ before multiplying would ask a different question. Exclude the zero triple and count each middle once, even if several pairs fit.

**Measured.** The last two columns test rank arithmetic and the least distance of a placed middle from the average of its endpoints, in ball radii.

| Dots | Distinct middles | Share | Triples | Of these by $-t,2+t$ | Evenly spaced ranks | Least miss |
|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | 11,012 | 11.012% | 11,089 | 10,975 | 2,070 | .0108061 |
| 1,048,576 | 115,335 | 10.9992% | 115,572 | 115,208 | 10,530 | .0034557 |

**Why one pair dominates.** Write $t_1>t_2>t_3$ for the rests. The last two readings are at least $-1$: add the centred turn to reach and climb. For eight pairs one of the endpoint factors at one of these rests is below $-1/12$ (checked by whole bounds). The middle reading there is therefore at most 12. The exception is $z=1+t$, a conjugate of $t^2-1$. Both $-t$ and $2+t$ are positive at **both** hidden rests.

**Proved limit for ideal readings.** With width $W=\sqrt{7n}$, first cut climb at $W$. In the three readings this differs from a box of sides $1,W,W$ by bounded shifts of the hidden faces, since reach and climb subtract the centred turn. To keep both ends for the exceptional pair, divide the three widths by the larger absolute factor on each axis: $2+t_1,2+t_2,-t_3$. Thus the limiting share is

$$\frac{1}{(2+t_1)(2+t_2)(-t_3)}=\frac{2+t_3}{-t_3}=0.109916\ldots,$$

since $2+t$ has norm one. To justify volume counting, use the [two independent logarithmic shifts](#what-a-unit-does) to balance a box of sides proportional to $1,W,W$. Solve for equal lengths in log space and round the two exponents. This preserves the lattice and leaves all sides within constant factors of $W^{2/3}$. Cells of volume seven meeting the boundary contribute $O(W^{4/3})$ against volume of order $W^2$. Squeezing between boxes with hidden faces shifted by constants gives the same limit, and the eight bounded strips contribute zero limiting share. The square cut therefore differs from the first $n$ by $o(n)$ dots. Changing one dot affects at most three roles per pair since each multiplier is invertible. This argument does not take a fixed-precision machine to infinite count.

**On the ball.** At 100,000, ranks 2, 10 and 18 (from zero) have middle $101-25t-45t^2$ and multipliers $t^2,2-t^2$. Even the ranks average, but the two lengths are .024783 and .025768 radii and the middle misses by .012811. The [cube root of volume](trading-places.md#does-the-midpoint-return) alone rules out an exact midpoint when distinct ranks average. For the other triples the misses above are measurements. Testing all three links of every triple against the [crowding threshold](turn/pairs.md) accounts directly for ranks 2, 10, 18 of 33 crowded dots and ranks 35, 61 of 121 respectively. Their shortest links are .714 and .716 spacings, not the closest pairs (.404 and .371). These triples explain some close links, not the general crowding or the worst pair.

```sh
cargo test --release --features experimental --lib clocks::tests::exact::midpoints -- --include-ignored --nocapture
```

## What is not read

Laws other than the two. Deals above 1,048,576 dots. The 128-bit limit is separate: the radicand $7n\,2^{104}$ fits through $n=\lfloor(2^{24}-1)/7\rfloor=2{,}396{,}745$. What a walk at a law other than the heptagon's pays once a deal to work its steps out.
