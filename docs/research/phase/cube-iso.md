# Seven and fourteen in the Lab cube

**Measured.** At 100,000 dots ISO looks nearly along the widest sheets of the 14-gon by powers and nearly straight at the face of the crystal's sheets. At 1,048,576 dots it looks along **both**, and it comes closer to the crystal's. The 14-gon at its three rests shows neither alignment. The difference is real at the first count, not a rule about the two clocks.

The largest hole changes sides too. Crystal leaves the smallest hole at 100,000; the 14-gon by powers leaves the smallest at 1,048,576. That result holds from every view. The cube has no poles: for the ball see [the readings by height](ball-bands.md).

```sh
cargo test --release --features experimental --lib cube_from_iso -- --ignored --nocapture
```

The [replay](../../../src/experimental/fill/tests/bands/iso.rs) lays each deal out once with `Chart::Cube.place` in $[-1,1]^3$. Crystal reads $x^3+x^2-2x-1$ at all three real roots, called rests. For $x^3-x^2-2x+1$, **14 powers** uses `cover::powers([1,-2,-1])` and **14 rests** uses `cover::rests` on the three roots of that same law. The library takes the constant first. No dot moves when the view changes.

## Which sheets show edge-on?

The Lab's [`Pose::Iso`](../../../viz/src/camera.rs) turns the eye from $+z$ by a pitch of $-\arctan(1/\sqrt2)$ about $x$ then a yaw of $\pi/4$ about $y$. This gives the direction from the target to the eye $v=(1,1,1)/\sqrt3$ in chart coordinates. For a sheet of unit normal $n$, orthographic projection multiplies area by $|n\cdot v|$: the projected area is the component of the oriented area along the view, taken without its sign. Count a sheet as edge-on when this factor is at most 0.1, within 5.74° of looking along the plane. This measures orientation, not dot size, perspective, colour or occlusion.

**Measured.** Angle is the median angle from looking along the sheet at ISO, so 0° is edge-on and 90° face-on. ISO and nearby give the percentage of sampled sheets edge-on at ISO and the mean percentage over views within 10° of it. The last two columns count views with fewer, equally many or more sheets edge-on than ISO, in that order.

| Dots | Deal | Angle | ISO | Nearby | Nearby views (512) | Whole sky (2,048) |
| ---: | :--- | ---: | ---: | ---: | ---: | ---: |
| 100,000 | crystal | 80.639° | 0% | 0% | 0 / 512 / 0 | 0 / 1,844 / 204 |
| | 14 powers | 5.483° | 100% | 51.17% | 250 / 262 / 0 | 1,844 / 204 / 0 |
| | 14 rests | 26.853° | 0% | 0% | 0 / 512 / 0 | 0 / 1,838 / 210 |
| 1,048,576 | crystal | 3.481° | 100% | 62.70% | 191 / 321 / 0 | 1,848 / 200 / 0 |
| | 14 powers | 4.467° | 100% | 57.62% | 217 / 295 / 0 | 1,850 / 198 / 0 |
| | 14 rests | 27.510° | 0% | 0% | 0 / 512 / 0 | 0 / 1,834 / 214 |

Front, side and top each gave zero in all six cases. At 100,000 the 14-gon by powers lies only about a quarter degree inside the cutoff. A small turn can take it out. The all-or-none readings count dots, not independent planes: many dots can share one family of sheets.

**Control.** Take the centres of 64 equal azimuth intervals and 8 equal intervals of cosine from ISO to 10°, or 32 from ISO to its opposite. These bins have equal solid angle within each survey. For a uniform view the cosine to any fixed normal is uniform on $[-1,1]$, so the expected fraction is 10%, even if every normal is the same. The whole-sky means ranged from 9.67% to 10.45%. The grids sample directions; their counts are not exact solid angles.

Use the [ball survey's sheet fit](ball-bands.md#what-is-read) on cube distances. Take one dot per equal stratum of deal indices, then shift the pick half a stratum, wrapping within it. Both samples of 8,192 gave the same figures shown. Equal step lengths keep box order. Opposite normals are one line; distinct lines whose squared lengths tie within a relative $10^{-12}$ contribute a gap but no angle. Neither sample had a tie or a failed fit in any deal. Agreement tests sensitivity to the sample, not to the total dot count.

## What stays when the camera turns?

**Measured** in spacings $2/N^{1/3}$. Pair is the closest pair, crowded counts dots with a neighbour strictly nearer than 0.75, hole is the greatest distance anywhere in the closed cube to the nearest dot, and gap is the median widest sheet spacing in the samples above.

| Dots | Deal | Pair | Crowded | Hole | Gap |
| ---: | :--- | ---: | ---: | ---: | ---: |
| 100,000 | crystal | 0.954753 | 0 | 1.32070 | 1.075262 |
| | 14 powers | 0.973756 | 0 | 1.52844 | 1.066621 |
| | 14 rests | 0.955456 | 0 | 1.32138 | 1.075153 |
| 1,048,576 | crystal | 0.913224 | 0 | 1.60806 | 1.021998 |
| | 14 powers | 0.960561 | 0 | 1.45791 | 1.063777 |
| | 14 rests | 0.913263 | 0 | 1.60474 | 1.022005 |

The 14-gon by powers keeps the closest pair farthest apart at both counts. At the smaller count this costs a larger hole. At the larger it wins both distances but leaves the widest sheet gap. Seeing a sheet, spacing sheets widely and leaving a large hole are three different tests.

**Why the search includes the walls and corners.** Every dot found a neighbour within three spacings in its box or an adjoining box, so the pair and crowded counts use all dots. For the hole, split the cube into eighths. If the centre of a box lies $d$ from its nearest dot and its half-diagonal is $h$, every place in it lies within $d+h$ of that dot. A dot farther than $d+2h$ from the centre cannot win there. Keep the greatest centre distance seen and split only where the upper bound can improve it by more than $10^{-7}$ spacings. This bounds the missed distance in exact arithmetic by that allowance, including at the boundary. The figures use binary64, not certified rounding.
