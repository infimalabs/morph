# Trading poles for folds on the ball

**Measured.** Away from the folds both deals by powers keep a wider closest pair on the square at all four counts. That does not cure crowding. At 262,144 dots the 14-gon's caps improve from 8,999 crowded dots to 1,310, yet the whole ball goes from 13,684 to 36,186. The closest pair lies at a fold. Most crowded dots do not.

The [replay](../../../src/experimental/fill/tests/bands/folds.rs) deals each set of shares once. **Height** is the usual ball, with longitude and height from the first two shares. **Square** folds those same shares into eight spherical triangles. Both keep the cube root of the third share as radius. The 14-gon (`-1 -2 1`) and plastic (`0 -1 -1`) use powers; crystal (`1 -2 -1`) uses its three rests. The entries give $a,b,c$ in $x^3+ax^2+bx+c$. This compares charts, not two ways of reading one law.

```sh
cargo test --release --features experimental --lib the_poles_and_folds_beside_each_other -- --ignored --nocapture
```

## A square with no infinite stretch

**Proved for the direction map.** Centre the first two shares on $[-1,1]^2$. Call the absolute coordinates $a,b$ here. In each quadrant take

- $(p,q)=(a,b)$ above the equator, where $a+b\le1$;
- $(p,q)=(1-b,1-a)$ below it.

Put $r=p+q$, $t=q/r$. Height is $h=\pm(1-r^2)$, positive above. The two horizontal coordinates are $r\sqrt{2-r^2}$ times the cosine and sine of $\pi t/2$, with the original signs restored. At $r=0$ use the pole itself. Each triangle fills one octant once in its interior: height fixes $r$, angle fixes $t$. The two rules agree on the equator. The centre gives the north pole and the four corners give the south pole. Each outer edge meets its own reflection across its midpoint, not the opposite edge.

Sphere area is height times angle in differential form, so its element is $\pi r\,dr\,dt=\pi\,dp\,dq$ in magnitude. The original unit square therefore gives area $4\pi$ at constant density. For radius $R$ and volume share $w=R^3$, $R^2\,dR=dw/3$ gives constant volume density $4\pi/3$ as well.

For stretch, put $B=2-r^2$. The sphere's squared length element $dh^2/(1-h^2)+(1-h^2)\,d\theta^2$ becomes

$$\frac4B(dp+dq)^2+\frac{\pi^2 B}{4}\big((1-t)dq-t\,dp\big)^2.$$

Thus the two principal stretches have product $\pi$ in the centred square. The sum of their squares is at most $8/B+\pi^2 B/4$, since $(1-t)^2+t^2\le1$. This convex function on $[1,2]$ is largest at 1. The larger stretch divided by the smaller, $k\ge1$, satisfies $k+1/k\le8/\pi+\pi/4<10/3$, so **$k<3$**. Scaling back to the unit square leaves the ratio alone. This bounds each smooth piece right up to its edges, not distances across a fold. Two far-apart shares can even have the same image. Nor does the bound cover radial stretch.

## Which dots crowd

**Measured.** Use the [band reader](ball-bands.md#what-is-read) in space, before any camera projection. Caps on **both** charts mean absolute height above 0.9 times the dot's radius, not a cut on the second input share. A crowded dot has a neighbour nearer than 0.75 spacings. The replay prints band size, closest pair, crowded count, median neighbour, largest hole and sheet gap. Each dot competes against the full ball, not just its band. Each entry below reads **height → square**.

| Law | Dots | Crowded in caps | Crowded in ball | Largest hole in ball |
|---|---:|---:|---:|---:|
| 14-gon | 4,096 | 154 → 31 | 271 → 641 | 1.338 → 1.187 |
| | 16,384 | 390 → 140 | 5,075 → 1,190 | 1.436 → 1.178 |
| | 65,536 | 466 → 628 | 5,151 → 9,151 | 1.243 → 1.317 |
| | 262,144 | 8,999 → 1,310 | 13,684 → 36,186 | 1.249 → 1.223 |
| Plastic | 4,096 | 63 → 39 | 571 → 291 | 1.125 → 1.236 |
| | 16,384 | 348 → 128 | 3,896 → 581 | 1.125 → 1.253 |
| | 65,536 | 1,287 → 312 | 10,893 → 4,840 | 1.232 → 1.246 |
| | 262,144 | 2,720 → 1,557 | 16,659 → 12,589 | 1.126 → 1.250 |
| Crystal | 4,096 | 7 → 31 | 8 → 837 | 1.118 → 1.186 |
| | 16,384 | 14 → 91 | 16 → 2,226 | 1.149 → 1.257 |
| | 65,536 | 25 → 261 | 29 → 11,896 | 1.113 → 1.164 |
| | 262,144 | 43 → 754 | 51 → 26,232 | 1.273 → 1.198 |

Plastic crowds less at every count but leaves a larger hole each time. Crystal is the control: the same change makes its crowding worse every time, even in the caps. At 262,144 the median neighbour in the caps changes from .817 to .905 for the 14-gon, .886 to .910 for plastic and .940 to .882 for crystal.

## What the joins cost

**Measured at 262,144.** Follow the square boundary through all radii. It traces four quarter disks below the equator, each between the south axis and one of the four equatorial axes. **Fold** means within one spacing of their union; **away** is its complement. With vertical coordinate $y$, squared distance to the union is $\min(x^2,z^2)+\max(y,0)^2$. The height chart has no such joins: its column measures the same places as a control. Corners and edge midpoints are read separately within one spacing of the south ray and of the four equatorial rays respectively; both are subsets of the fold band.

| Law | Band | Square dots | Crowded, height → square | Pair, square | Hole, height → square |
|---|---|---:|---:|---:|---:|
| 14-gon | Fold | 9,977 | 1,513 → 3,672 | .135 | 1.233 → 1.223 |
| | Away | 252,167 | 12,171 → 32,514 | .622 | 1.249 → 1.217 |
| | Corners | 125 | 92 → 45 | .390 | 1.229 → 1.132 |
| | Midpoints | 490 | 98 → 217 | .308 | 1.025 → 1.214 |
| Plastic | Fold | 9,986 | 1,091 → 3,034 | .159 | 1.125 → 1.250 |
| | Away | 252,158 | 15,568 → 9,555 | .676 | 1.126 → 1.250 |
| | Corners | 134 | 50 → 47 | .375 | 1.125 → 1.002 |
| | Midpoints | 482 | 175 → 163 | .401 | 1.105 → 1.126 |
| Crystal | Fold | 9,998 | 31 → 3,703 | .093 | 1.104 → 1.198 |
| | Away | 252,146 | 20 → 22,529 | .520 | 1.273 → 1.198 |
| | Corners | 128 | 28 → 62 | .304 | 1.104 → 1.022 |
| | Midpoints | 498 | 5 → 275 | .448 | 1.030 → 1.154 |

All twelve square covers have their closest pair in the fold band. But at 262,144 even discarding every fold dot from the tally leaves more crowded dots for the 14-gon and crystal than the entire height chart has. For the 14-gon the caps away from folds improve from 7,812 crowded dots to 530. The loss is mainly in the body. Bounding angular stretch does not by itself select a better ball chart.

## A floor away from the folds

**Measured.** Minimum distance in spacings from an away dot to any other dot, **height → square**. All eight minima rise, but a floor below .75 leaves room for many neighbours under .75. At 262,144 the 14-gon's minimum rises from .470 to .622 even as its away count under .75 rises from 12,171 to 32,514.

| Dots | 14-gon by powers | Plastic by powers |
|---:|---:|---:|
| 4,096 | .470 → .637 | .546 → .676 |
| 16,384 | .470 → .637 | .546 → .676 |
| 65,536 | .470 → .627 | .546 → .676 |
| 262,144 | .470 → .622 | .546 → .676 |

**Proved for the irrational steps, not the rounded words.** Bounded angular stretch leaves only one squeeze: radius scales both angular lengths together. The [simultaneous approximation bound for plastic](patch-layout.md) works for both cubics here. It bounds the larger of the two misses, not their product as [two independent squeezes](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers) would require.

Indeed let $u$ be the reciprocal of the greatest root and $h>0$ the index difference. Round $hu,hu^2$ to integers $p,q$ and call the larger absolute error $m$. For the monic minimal polynomial $x^3+ax^2+bx+c$ of $u$, let $C(x,y,z)=(y,z,-cx-by-az)$. Both reciprocal cubics are irreducible (neither has root $1$ or $-1$). Thus for $v=(h,p,q)$ the integer determinant of $v,Cv,C^2v$ has magnitude at least one: a dependence would annihilate $v$ by a polynomial coprime to the cubic. Subtract $uv,u^2v$ from the last two columns. Each remainder has length at most a constant times $m$, since $(1,u,u^2)$ is an eigenvector. Hence $hm^2$ has a positive floor depending only on the law.

Take a chord of length $d$ from an away dot, with larger endpoint radius $R$. If $d$ is below one spacing it misses all joins. If also $d<R/2$, its radius stays above $R/2$. The inverse direction map then carries the segment to a path of length at most a constant times $d/R$ in the share square: apply the stretch bound piece by piece, using continuity across the interior edges. Thus $m$ is at most this large. The difference in cubed radii gives $h\le3nR^2d$, so $nd^3$ has a positive floor. For $d\ge R/2$ this follows already from $nR^3\ge1/2$. This proves separation in spacings, not the particular minima in the table.
