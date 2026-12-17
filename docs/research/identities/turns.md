# Circles and turns

## The golden turn spreads points most evenly

[Three gaps](https://www.cambridge.org/core/journals/mathematical-proceedings-of-the-cambridge-philosophical-society/article/abs/gaps-and-steps-for-the-sequence-n-mod-1/D03A3F36A89E9E89D3F168CF855A0F73)
bound the number of different lengths, not their ratio. For the ideal
golden turn the widest gap is at most $\varphi^2$ times the narrowest
at every prefix; [Knuth, volume 3, hashing](https://www-cs-faculty.stanford.edu/~knuth/taocp.html)
records that no fixed turn improves this worst case.

[`turn::golden`](../../../src/turn.rs) steps on a **finite** circle.
Counting the start, six points already exceed that bound by exact gap
comparison. Through 2,000 points the worst ratio and $\varphi^2$ both
print as 2.618034; $\sqrt2-1$ reaches 3.414214.
[A looser decimal cutoff](../../proofs/turn.md#exact-circular-spacing-for-every-prefix)
fails much later. Neither plastic nor grouped ranks inherit the bound.
Golden had the [smallest worst excess tested at unknown counts](../recursive/blind.md#where-the-self-similar-pick-is-safest-ordinary-and-unsafe).
With [16 retries in 64 slots](../recursive/retry-slots.md), exact spacing
gives four slots between neighbors; golden's closest pair is two apart.

## The beat between the golden and plastic turns

The golden angle $360^\circ/\varphi^2\approx137.5078^\circ$ and the
[plastic conjugate angle](stations.md#how-the-other-two-solutions-move-a-point)
of $139.6719^\circ$ differ by $2.1642^\circ$ per step. At constant speed
one relative revolution takes about 166.35 steps. The lifted rotor reaches
$-1$ then and $+1$ after two beats. Tick 166 still misses by about
$0.75^\circ$. Hourly steps put the beat near a week; the
[hold comparison](../coordination/hold/public.md#does-the-golden-and-plastic-beat-show-in-the-bills)
uses **minute** steps. Neither establishes a weekly cause.

## On a circle of six, a half turn hides its direction

From a known start, $-2$ through $+2$ have distinct residues modulo six.
But $-3$ and $+3$ both land opposite the start. Endpoints cannot tell
which way the step went unless the caller already knows the direction.
Compare [Itoh's phase condition](https://doi.org/10.1364/AO.21.002470).
Even unique local steps need not give [one height on a periodic grid](../cameras/algebra-atlas.md#what-if-the-phase-picture-is-chosen-after-the-walk).
This ambiguity does not limit the cubic dial.

## Two ways to measure the same sphere

When exactly two turning planes tie for greatest positive strength,
the [best fits by two ordinary octonion multiplications](../../math/representations.md#root-spaces-rotations-and-higher-products)
form a sphere. Chord length in matrix coordinates divided by diameter
equals the sine of either middle angle between the corresponding
[split four-planes](../../math/recurrences/steps.md#where-is-the-riemann-sphere-in-these-angles).
Both measure [distance between complex lines](../../math/identities/frames.md#measure-the-same-sphere-with-two-different-products)
in matched coordinates. The [separate check](../../atlas/frame.md#frameturn--two-sided-numbers-and-half-turns)
neither recovers common phase nor exchanges the two products.

## A loop steering from a late reading has a strict upper limit on its push

For fixed integer delay $d\ge0$, every initial history of
$x_{t+1}=x_t-gx_{t-d}$ decays exactly when

$$0<g<2\sin\!\left(\frac{\pi}{4d+2}\right).$$

At equality an oscillation can persist. The upper bound is the chord
for one side of a regular $(4d+2)$-gon of unit radius (a diameter at
$d=0$). Thus clearing time $1/g$ must exceed one tick at delay one,
golden at two and one plus the [charge-three factor](stations.md#what-charges-of-three-would-add-and-why-the-range-stops-at-two)
at four. The replay checks delays zero through eight to five decimals.

- **First shown:** [Levin and May, 1976](https://doi.org/10.1016/0040-5809(76)90043-5); [Kuruklis, 1994](https://doi.org/10.1006/jmaa.1994.1457). The form used here is the first theorem of [Kaewong, Lenbury and Niamsup, 2005](https://doi.org/10.1155/IJMMS.2005.1007). The six-sided and ten-sided figures are Euclid, [*Elements*](https://mathcs.clarku.edu/~djoyce/java/elements), IV.15 and XIII.9.

The [pool comparison](../recursive/live/kept.md#a-stable-scalar-loop-can-cost-a-pool-more)
also has integer grants and worker limits. Pricing reading age and startup
delay into clearing time cost more than a fixed two ticks on all three
stream sets. Stability alone does not minimize the bill.

[All annotated identities](README.md)
