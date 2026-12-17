# One static chart for the positive cubic rest

`experimental::dial::at(q)` describes the rest at a fixed charge; it does not drive the pump to that rest. `charge(r, orientation)` interprets a reading in the caller's calibration. All variables are dimensionless except that the turn is reported in radians. See `examples/dial_chart.rs` for the ordinary comparison.

The chart collisions and round trips derived below establish identifiability, not sensor performance; sampling nearby charges does not provide independent trials.

## DIAL.CHART.M — split and inverse

On the positive reals, the cubic `r³=qr+1` is equivalent to `q=Q(r)=r²−1/r`. Since `Q′(r)=2r+1/r²>0` and the limits at 0 and ∞ are −∞ and +∞, there is exactly one positive root for **every real charge**. Read a forward scalar by Q(r) and a reciprocal scalar by Q(1/r). These charges agree only at r=1 by injectivity; both are zero there. The scalar φ gives forward charge 2 and reciprocal charge 1−√5. This is not a way to infer the orientation of an unknown reader.

Write r=u+v with uv=q/3. Expanding the cube gives u³+v³=1 and u³v³=(q/3)³. Set t=u³ and c=t−1/2. Then t and 1−t solve the Cardano quadratic and `c²=1/4−(q/3)³=−(4q³−27)/108`. Conversely the paired cube roots below have that product and sum of cubes; their positive sum is the unique required root. Simultaneously permuting the two labels changes c to −c, not r. `Chart.center` is the nonnegative magnitude, with its real or imaginary axis identified by `height`.

Set k=√(|q|/3) and d=k³. These are the three interiors and two boundary cases:

| Charge | Cubes of the hidden pair, canonical labeling | Height and positive rest |
|---|---|---|
| q<0, overdrawn | d exp(h), −d exp(−h) | sinh h=1/(2d), h>0; r=2k sinh(h/3); c>1/2. The negative share is not an allocation probability. |
| q=0, unity | 1, 0 | r=1; c=1/2. The ratio has an infinite endpoint, not a finite rapidity. |
| 0<q<q*, ordinary split | d exp(h), d exp(−h) | cosh h=1/(2d); r=2k cosh(h/3); 0<c<1/2. Equivalently sinh h=c/d. |
| q*=3/∛4, fold | 1/2, 1/2 | h=c=0, r=∛4. The coincident hidden shares for the positive rest are not two new physical channels. |
| q>q*, turn | d exp(iθ), d exp(−iθ) | cos θ=1/(2d), 0<θ<π/2; r=2k cos(θ/3); c=(i/2)tan θ. Choose the positive branch before taking a third. |

The ratio m=t/(1−t) equals −exp(2h), exp(2h), or exp(2iθ) in the three interiors. At −3, sinh h=1/2, so h=log((1+√5)/2). At +3, θ=π/3: **the ratio**, not the individual cube, makes a third of a full turn. At 3/∛2, c=i/2. At ±π the same equations apply. These are static coordinates. None defines a pole of the Newton step without a current state x (its pole condition is q=3x²).

## DIAL.CHART.G — a calibrated null line, not a hidden actuator

Work over R in Cl(2,1) on an orthogonal basis e,e₊,e₋ with squares +1,+1,−1. Let o=(e₋−e₊)/2 and n=e₋+e₊. They are grade-one null vectors with o·n=−1. A real affine coordinate y lifts to `P(y)=o+y e+(y²/2)n`. Its square is zero and `P(y)·P(z)=−(y−z)²/2`. Homogeneous readback is `(P·e)/(−P·n)` when the denominator is nonzero. At the infinity ray n it refuses. The calibrated origin and infinity can therefore label m=0 and m=∞ at unity. They are choices of labels on one mathematical line, not two measured directions in a plant.

A finite-coordinate displacement a has even versor `U=1−a e n/2`, with `(en)²=0` and reverse `1+a e n/2`. Expanding `U P reverse(U)` sends `(w,x,z)` in basis `(o,e,n)` to `(w,x+aw,z+ax+a²w/2)`. In particular it sends P(y) to P(y+a); its inverse uses −a. To change charge, **compute the two calibrated coordinates first**, then translate by their difference (change charts at infinity). There is no claim of a constant gain per charge or a uniform translation across the fold. On the real branch with y=m, the ordinary inverse gives `q³=27y/(1+y)²` because t=y/(1+y). Under label exchange y↦1/y the cube of the charge is unchanged. Real y=1 is the fold. y=−1 is the pole of this **coordinate inversion**, not a finite-charge Newton pole. One may form the point pair P(1)∧P(−1) as a grade-two blade; its second point does not represent a universal pump event.

Above the fold m is generally nonreal: **it is not a real affine coordinate on this conformal line**. Use a separate real chart `y=(m−1)/(i(m+1))=tan θ`, with a turn label; now `q³=27(1+y²)/4`, and y changes sign under reciprocal relabeling. The same P(1) gives q³=27/4 on the real chart and 27/2 on the angular chart. This exact collision is why the chart label cannot be discarded. In the even subalgebra a unit bivector J=e e₊ has J²=−1; `exp(Jθ)=cos θ+J sin θ` represents the cube phase as a scalar plus a bivector. A boost generator K=e e₋ has K²=+1, so `exp(Kh)=cosh h+K sinh h` encodes a real rapidity. Taking one third of the labeled exponent reproduces the entries of card M by the power series. The J and K descriptions are not an identification of Euclidean angles with hyperbolic distances; a sign, scale k and branch are part of the calibration.

The cube of the charge stays rational along these charts for rational chart coordinates; taking its unique real cube root returns q.

## DIAL.CHART.C — one conic per charge

`Chart::curvature` reads κ=−4c²=(4q³−27)/27. Its sign is the regime: κ>0 past the fold, where the generator is J with J²=−1; κ=0 at the fold; κ<0 before it, where the generator is K with K²=+1, through unity (κ=−1) and the overdrawn charges. At q=3/∛2, where c=i/2, κ=1.

`Chart::place(s)` puts a share on the Cayley–Klein conic of that curvature, `x²+κy²=2y`. This conic passes through the origin with unit curvature there. With φ=π(2s−1), the point is (S_κ(φ), V_κ(φ)), where S_κ(φ)=φ·sin(√κφ)/(√κφ) and V_κ(φ)=(φ²/2)·(sin(√κφ/2)/(√κφ/2))². For κ<0, sinh replaces sin, and every factor is 1 at κ=0. Substituting S and V satisfies the conic for every κ.

**Which charge made this point?** Away from the origin, $y\ne0$ by the conic equation. An exact point determines $\kappa=(2y-x^2)/y^2$, hence the unique real charge $q$ with $q^3=27(\kappa+1)/4$. At share $1/2$ every charge gives $(0,0)$. Near that point, division by $y^2$ can magnify measurement error. Recovering the charge need not recover the share: an ellipse can wrap.

Read $r=|\phi|$ as disk radius on the simply connected surface of curvature κ. Up to the first antipode (no cutoff for κ≤0), circumference is $2π|x|$ and area is $2πy$: at the flat fold, share ¼ gives φ=−π/2 and circumference π², not −π². At κ=3, share 1 gives φ=π beyond the antipode π/√3. The conic continues, but the metric ball is the whole sphere, of area 4π/3 and zero circumference. The [rim–area identity](https://github.com/infimalabs/morph/blob/HEAD/docs/math/identities/measures.md#read-a-conic-point-as-a-disks-rim-and-area) derives C²=4πA−κA² and its `Bend::Cap` Lambert reading.

Both coordinates are entire functions of κ. A sweep across the fold therefore moves every point continuously, through:
- an ellipse: at κ=1 the unit circle about (0,1), whose ends s=0 and s=1 meet at (0,2);
- the parabola y=x²/2 at the fold;
- a single hyperbola branch with y≥0.

The share is an arc parameter in the conic's own metric, not a probability. The point refuses (`Unrepresentable`) when sinh overflows. It refuses (`InvalidInput`) for a nonfinite share. The curve is exactly the charge's discriminant sign drawn as a conic: an identity of signs and of the circle landmark, not a dynamical claim.

## Numerical delivery and limits

`at` uses the stable `CubicStep` positive factor on its original interval [−2,2]. Elsewhere it solves the same cubic by Newton from 1/|q| for negative q or √q+1 for positive q, both upper bounds: substitution gives positive residual and an increasing convex branch down to the root. The closed expressions above are comparison formulas, not a replacement for the solver. The feature adds no state to the stable selector.

**Which side is exact?** In `[1,2)` the binary64 value `FOLD_CHARGE` is `m/2⁵²` and its successor is `(m+1)/2⁵²`. The `dial_chart` replay extracts the significand and checks `m³ < 27·2¹⁵⁴ < (m+1)³` in integers. Dividing by `2¹⁵⁶` puts 27/4 strictly between the cubes. Cubing is strictly increasing and no represented charge lies between the endpoints, so a finite binary64 charge is below the fold exactly when `q <= FOLD_CHARGE`. Only `fold()` names coincidence on the chart; its returned rest is rounded.

**How far?** Subtracting rounded cubes can erase the separation. With a=fl(q²), `high=fma(a,q,−6.75)` and `low=fma(q,q,−a)*q` estimate q³−27/4 by their sum. The square residual in the second FMA is exact near the fold. The chart refuses a magnitude within `4·EPSILON·(|high|+|low|)` of zero rather than reporting a collapsed split or turn. This resolution check does not choose the side.

A finite charge can have an unrepresentable chart. Reject an overflowing cube, a nonzero charge whose rest would equal unity or whose real center would lose its distinction from 1/2, and a turn indistinguishable from π/2. Two explicit a posteriori budgets on **represented charge readback** also gate acceptance: from the positive rest, absolute error ≤32·EPSILON·max(1,|q|); from the interior height, relative error ≤2×10⁻¹² using the inverse in the table. These are measured round-trip bounds, not an all-input ULP theorem for libm. A centered share close to 1/2 is not a well-conditioned inverse by itself. Invalid inputs (nonfinite q or nonpositive/nonfinite rest) and valid real inputs with insufficient binary64 range/resolution have different errors. The division-free factorizations `(r−1)(r+1+1/r)` and `(1−r)(1+1/r+1/r²)` avoid subtracting nearly equal large terms around unity in oriented readback. Equality of a rounded readback with zero does not reconstruct an erased input.

Run `cargo test --locked --offline --features experimental --example dial_chart -- --nocapture` for the seven stations, analytic fold, imaginary-half landmark and ±π. The public example compares 4,001 interior charges against `CubicStep`, the outside grid against independent polynomial bisection, and the closed form against that same comparator. It also exercises adjacent fold inputs, the smallest signed nonzero charges, both finite extremes, invalid inputs, and two oriented histories of the same golden reading. This is an opt-in chart; no production selector extension or physical sensing claim follows from the comparison.

On that grid the chart must match the stable factor bit for bit inside $[-2,2]$ and differ from the binary64 bisection by at most four ULPs outside; neither comparison bounds the error for unsampled charges.
