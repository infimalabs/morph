# Can bounded stretch rescue the heptagon pair at the poles?

**Measured: yes at the poles on the band of cube faces, no over the ball on any chart.** On the usual ball the [pair of turns](turn/pairs.md) has just one crowded dot outside the two caps at each count, and 739, 2,353 and 4,438 inside them. On the band of cube faces it has **none inside** either cap at any of the three counts. Patch leaves 37 there at each count and Fold 474, 1,303 and 2,372. Those are different placements. The band crowds 4,088 to 24,129 dots elsewhere, 1,961 to 13,100 of them away from the seams.

**Measured against the usual crystal.** Each entry is crowded dots in the whole ball. At a fixed count fewer dots means a smaller share. None of the nine changes of chart brings the pair down to the crystal on the usual ball. In fact every change crowds more dots than the same pair on the usual ball.

| Dots | Crystal on Axis | Pair on Axis | Pair on Fold | Pair on Patch | Pair on Band |
|---:|---:|---:|---:|---:|---:|
| 100,000 | 33 | 740 | 10,100 | 3,040 | 4,088 |
| 256,000 | 51 | 2,354 | 54,068 | 5,492 | 18,657 |
| 1,048,576 | 121 | 4,439 | 142,542 | 13,740 | 24,129 |

**Measured away from joins.** Even after dropping every owner within one spacing of a join from the tally, the pair exceeds the entire Axis crystal each time. The reason for the shortfall differs by layout:

- **Fold.** At 256,000 the pair crowds 54,068 dots. Of these 49,849 are neither at a fold nor in a cap. The local stretch alone predicts 19.473% crowded against 21.120% dealt.
- **Patch.** Just 231 crowded dots lie away from the seams at each count, including 37 in the caps. Inside the seam band the count grows from 2,809 to 13,509. At 1,048,576 dots the pair even beats the crystal **on these same faces**, 13,740 against 13,926. But the crystal there has no crowded dots away from the seams, and on Axis it has only 121 altogether.
- **Band.** With four seams continued, the pair has fewer crowded dots near seams than on Patch at the largest count, 11,029 against 13,509, but many more away, 13,100 against 231. The shortest distance from a cap dot is .7926 spacings there; the closest pair in the whole ball is only .0583 apart.

**Measured tradeoff.** All nine changes shorten the pair's closest distance. They do not always enlarge the hole: at 100,000 all three alternatives shrink it. At the largest count Fold has the smallest hole of the four charts for the pair, 1.2223, but crowds 13.594% of the ball. No claim is made here for other pairs, counts or cuts of the square. Plastic's two orders are [put through the same four charts](plastic-turn-pairs.md#on-charts-without-poles), where one of them crowds at the seams alone.

## What changes between columns

**Cited constructions.** The [turn search](turn/pairs.md#dealt-in-the-ball) supplies the pair. With $\alpha$ the reciprocal of the heptagon's greatest rest, take $\alpha^2$ for the first turn and $\alpha-4\alpha^2$ for the second, each step the odd whole number nearest $2^{64}$ times its turn, as the library's `cover::combinations` finds it, multiplied by the index. Seven and fourteen use their own powers. Crystal uses the heptagon at rests. Keep dot zero. At each count, pass exactly the same three shares of each deal to all four charts. Only the direction changes; the radius remains the cube root of the third share.

- **Axis** is the usual ball. The [folded square](folds.md) bounds the ratio of angular stretches below three on each smooth piece.
- Both [cube layouts](patch-layout.md) use the same equal-area face map. Patch cuts the shares into three columns by two rows. Band continues the shares across four equatorial seams and keeps separate top and bottom faces. All three alternatives bound angular stretch, not the radial derivative at the centre or distances across unrelated joins.

**Measured.** As in the [ball readings](ball-bands.md#what-is-read), a spacing is $(4\pi/(3n))^{1/3}$. A dot is crowded below .75 spacings to its nearest neighbour. Closest pair is the least such distance and hole the largest cell radius, both in spacings. A region selects **owners**, not competitors: every dot competes against the whole ball. Its hole need not be centred in the region. Caps are the two physical cones $|y|>.9\,\lVert p\rVert$ on every chart, not a cut on input shares.

**Proved geometry of the join band.** Count owners within one spacing of a join through all radii. For Fold use the [four lower quarter disks](folds.md#what-the-joins-cost). For either cube layout sort the absolute coordinates $a\ge b\ge c$. The nearest seam is $(a-b)/\sqrt2$ away: to change the leading axis it must tie another, and replacing the two largest magnitudes by their mean reaches the nearest tie without leaving the ball. Include all twelve seams, even the four continued ones on Band. Join and cap columns give crowded dots over population. **Both** counts crowded dots in their intersection. **Away** excludes the join band from the owners. Proximity alone does not attribute a collision to a discontinuity.

## How the model reads a chart

**Modelled, not a bound.** Use the [flat lattice of the shares](trading-places.md#where-the-crowding-comes-from). For index deals take the three shortest independent steps using the stored turn words. For the crystal use reach and climb divided by the nominal equal widths; actual orders are ranks. Check that the basis volume times the count differs from one by less than $10^{-9}$.

**Proved by differentiation.** Write the unit direction as $D(u,v)$ and the radius as $R=w^{1/3}$. On a smooth piece with $R>0$ the local image of a share step $(a,b,c)$ is

$$ R(aD_u+bD_v)+\frac{c}{3R^2}D. $$

**Modelled.** Count equal-volume samples where the reduced local lattice has a step shorter than .75 spacings. Axis uses the original 160 by 160 grid of height and volume. For each bounded chart use the midpoints of 48 by 36 by 160 divisions of the shares. The two angular derivatives are centred differences with increment $10^{-6}$ on the actual direction map, so the fit retains their angle as well as their lengths. At every angular sample the absolute scalar triple product of the derivatives with the direction agrees with $4\pi$ within $10^{-5}$. No local derivative models a neighbour arriving across a cut. The model percentage covers the whole ball, not just owners away from joins.

## Axis: longitude and height

| Dots | Deal | Model % | Dealt % | Crowded | Closest pair | Hole | Caps: crowded / dots | Cap pair | Cap hole |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | Pair | 0.625 | 0.740 | 740 | 0.4898 | 1.4608 | 739 / 10,001 | 0.4898 | 1.4608 |
|  | Crystal | 0.000 | 0.033 | 33 | 0.4043 | 1.2244 | 25 / 9,999 | 0.4043 | 1.2244 |
|  | Seven | 58.953 | 60.576 | 60,576 | 0.4855 | 1.2293 | 1,473 / 10,002 | 0.4855 | 1.2293 |
|  | Fourteen | 5.727 | 6.426 | 6,426 | 0.4687 | 1.2427 | 1,741 / 10,000 | 0.4687 | 1.2427 |
| 256,000 | Pair | 1.008 | 0.920 | 2,354 | 0.4898 | 1.2956 | 2,353 / 25,602 | 0.4898 | 1.2956 |
|  | Crystal | 0.000 | 0.020 | 51 | 0.3877 | 1.1748 | 43 / 25,605 | 0.3877 | 1.1748 |
|  | Seven | 35.773 | 37.174 | 95,166 | 0.4855 | 1.2596 | 6,065 / 25,599 | 0.4855 | 1.2293 |
|  | Fourteen | 5.023 | 5.253 | 13,447 | 0.4687 | 1.2427 | 8,762 / 25,601 | 0.4687 | 1.2427 |
| 1,048,576 | Pair | 0.336 | 0.423 | 4,439 | 0.4898 | 1.2419 | 4,438 / 104,859 | 0.4898 | 1.2419 |
|  | Crystal | 0.000 | 0.012 | 121 | 0.3705 | 1.1446 | 102 / 104,863 | 0.3705 | 1.1446 |
|  | Seven | 11.172 | 11.963 | 125,444 | 0.3704 | 1.4777 | 27,961 / 104,860 | 0.3704 | 1.4777 |
|  | Fourteen | 34.656 | 35.614 | 373,442 | 0.3506 | 1.4421 | 27,510 / 104,859 | 0.3506 | 1.4421 |

## Fold: eight spherical triangles

| Dots | Deal | Model % | Dealt % | Crowded | Closest pair | Hole | Caps: crowded / dots | Cap pair | Cap hole | Join: crowded / dots | Both | Away pair | Away hole |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | Pair | 8.294 | 10.100 | 10,100 | 0.1609 | 1.2286 | 474 / 10,003 | 0.2111 | 1.2249 | 1,847 / 5,261 | 375 | 0.6096 | 1.2249 |
|  | Crystal | 15.260 | 17.329 | 17,329 | 0.1960 | 1.1674 | 328 / 9,996 | 0.2378 | 1.1204 | 1,862 / 5,259 | 328 | 0.5347 | 1.1674 |
|  | Seven | 6.995 | 8.780 | 8,780 | 0.1517 | 1.2217 | 1,303 / 10,004 | 0.1517 | 1.2217 | 1,900 / 5,292 | 506 | 0.5847 | 1.2217 |
|  | Fourteen | 13.890 | 15.966 | 15,966 | 0.1345 | 1.2799 | 982 / 10,002 | 0.1345 | 1.2715 | 1,876 / 5,274 | 469 | 0.6221 | 1.2783 |
| 256,000 | Pair | 19.473 | 21.120 | 54,068 | 0.1493 | 1.3085 | 1,303 / 25,607 | 0.1493 | 1.2806 | 3,660 / 9,829 | 744 | 0.6055 | 1.2929 |
|  | Crystal | 8.594 | 10.096 | 25,845 | 0.1915 | 1.1941 | 697 / 25,599 | 0.2192 | 1.1594 | 3,545 / 9,848 | 658 | 0.5210 | 1.1910 |
|  | Seven | 7.815 | 9.406 | 24,079 | 0.1319 | 1.3876 | 1,733 / 25,600 | 0.1517 | 1.3804 | 3,106 / 9,863 | 810 | 0.5847 | 1.3876 |
|  | Fourteen | 12.332 | 13.927 | 35,653 | 0.1345 | 1.3563 | 1,298 / 25,597 | 0.1345 | 1.1974 | 3,613 / 9,824 | 768 | 0.6221 | 1.3563 |
| 1,048,576 | Pair | 12.697 | 13.594 | 142,542 | 0.1480 | 1.2223 | 2,372 / 104,847 | 0.1493 | 1.2010 | 9,309 / 25,083 | 1,751 | 0.6017 | 1.2223 |
|  | Crystal | 14.067 | 15.041 | 157,719 | 0.1165 | 1.1841 | 1,690 / 104,857 | 0.1626 | 1.1841 | 8,414 / 25,104 | 1,677 | 0.6314 | 1.1757 |
|  | Seven | 21.677 | 22.531 | 236,259 | 0.0965 | 1.1972 | 8,111 / 104,859 | 0.1204 | 1.1972 | 9,438 / 25,140 | 2,235 | 0.5828 | 1.1972 |
|  | Fourteen | 6.243 | 7.325 | 76,811 | 0.0833 | 1.2031 | 3,307 / 104,855 | 0.1345 | 1.2031 | 8,258 / 25,105 | 2,006 | 0.6221 | 1.2031 |

## Patch: six separate faces

| Dots | Deal | Model % | Dealt % | Crowded | Closest pair | Hole | Caps: crowded / dots | Cap pair | Cap hole | Join: crowded / dots | Both | Away pair | Away hole |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | Pair | 0.299 | 3.040 | 3,040 | 0.1141 | 1.3411 | 37 / 10,004 | 0.7352 | 1.0631 | 2,809 / 11,835 | 0 | 0.7352 | 1.3411 |
|  | Crystal | 0.000 | 2.857 | 2,857 | 0.0894 | 1.2167 | 2 / 10,014 | 0.6781 | 1.1098 | 2,856 / 11,853 | 1 | 0.7199 | 1.2167 |
|  | Seven | 31.549 | 35.413 | 35,413 | 0.0876 | 1.3901 | 3,103 / 10,008 | 0.6332 | 1.0675 | 5,681 / 11,857 | 0 | 0.6286 | 1.3901 |
|  | Fourteen | 0.556 | 3.349 | 3,349 | 0.1216 | 1.2622 | 69 / 9,993 | 0.7167 | 1.1556 | 2,808 / 11,867 | 1 | 0.7167 | 1.2417 |
| 256,000 | Pair | 0.122 | 2.145 | 5,492 | 0.0729 | 1.3316 | 37 / 25,605 | 0.7352 | 1.0849 | 5,261 / 22,349 | 0 | 0.7352 | 1.3316 |
|  | Crystal | 0.000 | 2.111 | 5,405 | 0.1017 | 1.3019 | 3 / 25,608 | 0.7329 | 1.0775 | 5,403 / 22,376 | 1 | 0.7329 | 1.3016 |
|  | Seven | 12.595 | 14.978 | 38,344 | 0.0863 | 1.4237 | 3,142 / 25,610 | 0.6332 | 1.1699 | 8,056 / 22,311 | 0 | 0.6286 | 1.4237 |
|  | Fourteen | 0.221 | 2.302 | 5,892 | 0.1170 | 1.2248 | 69 / 25,604 | 0.7167 | 1.0593 | 5,351 / 22,390 | 1 | 0.7167 | 1.2248 |
| 1,048,576 | Pair | 0.035 | 1.310 | 13,740 | 0.0729 | 1.2835 | 37 / 104,866 | 0.7352 | 1.0608 | 13,509 / 57,769 | 0 | 0.7352 | 1.2835 |
|  | Crystal | 0.000 | 1.328 | 13,926 | 0.1174 | 1.2240 | 2 / 104,851 | 0.5075 | 1.1182 | 13,926 / 57,807 | 2 | 0.8269 | 1.2064 |
|  | Seven | 2.969 | 4.451 | 46,670 | 0.0608 | 1.2647 | 3,142 / 104,867 | 0.6332 | 1.0591 | 16,382 / 57,739 | 0 | 0.6286 | 1.2647 |
|  | Fourteen | 3.750 | 5.150 | 53,997 | 0.0921 | 1.3012 | 3,293 / 104,860 | 0.7167 | 1.1445 | 15,237 / 57,804 | 1 | 0.7167 | 1.2848 |

## Band: four continued seams

| Dots | Deal | Model % | Dealt % | Crowded | Closest pair | Hole | Caps: crowded / dots | Cap pair | Cap hole | Join: crowded / dots | Both | Away pair | Away hole |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | Pair | 1.910 | 4.088 | 4,088 | 0.1389 | 1.2743 | 0 / 9,998 | 0.8061 | 1.0977 | 2,127 / 11,864 | 0 | 0.6951 | 1.2743 |
|  | Crystal | 0.000 | 1.912 | 1,912 | 0.1534 | 1.2265 | 0 / 10,002 | 0.8282 | 1.0561 | 1,912 / 11,850 | 0 | 0.8275 | 1.2265 |
|  | Seven | 52.595 | 55.308 | 55,308 | 0.1760 | 1.2553 | 0 / 10,012 | 0.7796 | 1.1046 | 6,885 / 11,842 | 0 | 0.5339 | 1.2553 |
|  | Fourteen | 9.737 | 13.193 | 13,193 | 0.1259 | 1.2344 | 0 / 10,000 | 0.7666 | 1.0522 | 3,928 / 11,857 | 0 | 0.6349 | 1.2277 |
| 256,000 | Pair | 5.090 | 7.288 | 18,657 | 0.1389 | 1.2488 | 0 / 25,603 | 0.7926 | 1.0935 | 5,667 / 22,392 | 0 | 0.6951 | 1.1876 |
|  | Crystal | 0.000 | 1.427 | 3,653 | 0.0545 | 1.2565 | 3 / 25,604 | 0.6862 | 1.1167 | 3,652 / 22,392 | 2 | 0.7345 | 1.2565 |
|  | Seven | 35.978 | 38.597 | 98,809 | 0.1471 | 1.3574 | 0 / 25,608 | 0.7796 | 1.1129 | 11,691 / 22,370 | 0 | 0.5339 | 1.3574 |
|  | Fourteen | 4.641 | 6.671 | 17,078 | 0.1259 | 1.2631 | 0 / 25,611 | 0.7666 | 1.0981 | 5,869 / 22,391 | 0 | 0.6349 | 1.2631 |
| 1,048,576 | Pair | 1.259 | 2.301 | 24,129 | 0.0583 | 1.2735 | 0 / 104,859 | 0.7926 | 1.0652 | 11,029 / 57,801 | 0 | 0.6951 | 1.2514 |
|  | Crystal | 0.000 | 0.882 | 9,249 | 0.0659 | 1.2970 | 5 / 104,856 | 0.6896 | 1.0833 | 9,244 / 57,821 | 0 | 0.6896 | 1.2970 |
|  | Seven | 11.855 | 13.282 | 139,273 | 0.1003 | 1.2395 | 0 / 104,865 | 0.7751 | 1.1144 | 19,203 / 57,812 | 0 | 0.5339 | 1.1675 |
|  | Fourteen | 26.539 | 28.518 | 299,036 | 0.0475 | 1.2902 | 0 / 104,870 | 0.7666 | 1.1074 | 21,351 / 57,858 | 0 | 0.6196 | 1.2902 |

## Replay

**Measured.** The [replays](../../../src/experimental/fill/tests/bands/shape/pairs/bounded.rs) print one line per count, deal and chart; two more of them deal [plastic's two orders](plastic-turn-pairs.md#on-charts-without-poles). After the name come model and dealt percentages, crowded count, pair and hole; then cap population, crowded count, pair and hole; then join population, crowded count, both, away pair and away hole. Axis has no join band.

```sh
cargo test --release --features experimental --lib bands::shape::pairs::bounded -- --ignored --skip joined --nocapture --test-threads=4
```
