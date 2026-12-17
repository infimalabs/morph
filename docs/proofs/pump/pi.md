## DIAL.PI.M — what changes between three and π?

**The unity entry changes from a pole to a throw; the positive rest changes smoothly.** No new integer station or special command appears. Run `cargo run --locked --offline --features experimental --example pump_pi` for the public chart, stable refusal and seven starting stations; `cargo test --locked --offline --features experimental --example pump_pi` exercises the same boundaries and recomputes the modal table below from the chart rest (`modal_table`).

The seven station entries and the neighboring values of π are chart checks, not independent trials of a sensor. They are not convincing performance evidence.

For a dimensionless charge `q∈ℝ` the forward positive rest `r` solves `q=r²−1/r`. The readback increases strictly (`2r+1/r²>0`) from negative infinity to positive infinity. Negating `q` is not taking the reciprocal of `r`. The share below means `r/(1+r)`. The other two **modal roots** solve `X²+rX+1/r=0`. Separately write `r=u+v`, with `u³+v³=1`, `uv=q/3`. Above the fold the chosen auxiliary pair is conjugate: `u=√(q/3) exp(iθ)`, `v=conj(u)`, `θ=acos(1/(2(q/3)^(3/2)))/3`. For `q<0`, `u=cbrt(1/2+√(1/4−(q/3)³))>0` and `v=q/(3u)<0`. Neither these two auxiliary numbers nor their cubes are the other two modal roots.

| q | Rest | Share | Other modes (rounded) | Auxiliary radii \|u\|, \|v\| | uv | arg(u) |
|---:|---:|---:|---|---|---:|---:|
| +e | 1.808641 | .643956 | −.389642, −1.419000 | .951890, .951890 | .906094 | 18.190° |
| +3 | 1.879385 | .652704 | −.347296, −1.532089 | 1, 1 | 1 | 20° |
| +3.1 | 1.903999 | .655647 | −.334673, −1.569326 | 1.016530, 1.016530 | 1.033333 | 20.525° |
| +π | 1.914162 | .656848 | −.329720, −1.584442 | 1.023327, 1.023327 | 1.047198 | 20.729° |
| +22/7 | 1.914470 | .656884 | −.329572, −1.584898 | 1.023533, 1.023533 | 1.047619 | 20.735° |
| +√10 | 1.919200 | .657440 | −.327317, −1.591883 | 1.026690, 1.026690 | 1.054093 | 20.828° |
| +3.2 | 1.928361 | .658512 | −.323034, −1.605327 | 1.032796, 1.032796 | 1.066667 | 21.003° |
| −e | .351855 | .260275 | −.175927 ± 1.676643i | 1.143938, .792083 | −.906094 | 0° |
| −3 | .322185 | .243676 | −.161093 ± 1.754381i | 1.173985, .851800 | −1 | 0° |
| −3.1 | .312716 | .238221 | −.156358 ± 1.781388i | 1.184843, .872127 | −1.033333 | 0° |
| −π | .308925 | .236015 | −.154463 ± 1.792531i | 1.189381, .880456 | −1.047198 | 0° |
| −22/7 | .308811 | .235948 | −.154406 ± 1.792869i | 1.189519, .880708 | −1.047619 | 0° |
| −√10 | .307071 | .234931 | −.153536 ± 1.798054i | 1.191643, .884571 | −1.054093 | 0° |
| −3.2 | .303743 | .232978 | −.151871 ± 1.808091i | 1.195773, .892031 | −1.066667 | 0° |

At −π the upper *modal* root has radius 1.799174 and angle 94.925°. The negative *auxiliary* factor instead lies on the negative real axis. At −3 the auxiliaries are exactly `φ^(1/3)` and `−φ^(−1/3)`: their product has unit magnitude but **neither factor does**. Only the +3 conjugate pair is on the unit circle. The entry test for a positive start `x` is the sign of `3x²−q`, not a test on the auxiliary roots. From unity this is `3−π<0`, `0` at +3, positive at +e and at every negative control. A first throw says nothing by itself about eventual recovery. The Rust example keeps first sign and final hold outcome separate, including drain to the configured step tolerance or refusal.

In the public `pump::hold` replay, the positive rests of +1, +2 and +3 enter +π without a throw and stop after **7, 6 and 4 successful ticks**. From the −1 station the first tick is negative but the hold returns positive in 10 ticks; from unity it settles negative in 14. All seven enter −π on the positive side and stop after 4–7 ticks. The last tick satisfies $|x_{\rm new}-x_{\rm old}|\le10^{-13}(1+|x_{\rm new}|)$, a movement tolerance rather than a bound on distance to a root.

**Arithmetic boundary.** For roots `r₁,r₂,r₃`, put `pₙ=Σ rᵢⁿ`. Newton sums give `p₀=3,p₁=0,p₂=2q`, then `pₙ=q pₙ₋₂+pₙ₋₃` for `n≥3`. Integer `q` therefore suffices for integer sums. Conversely `p₂=k=2q` and `p₄=2q²=k²/2` both integral force `k` even, hence `q` integral. This iff statement concerns **all** power sums; an isolated sum such as `p₃=3` is not a charge detector. At ±π there is no rational polynomial permuting the three roots nontrivially over `ℚ(q)`: transcendence of π identifies this field with the rational function field in an indeterminate. The generic splitting group is `S₃` (specialize at 1 and formally lift the three simple roots, DIAL.DEGREE.M). Such a permutation must commute with `S₃`, hence is the identity. This does not exclude a reader using additional coefficients or numerical root labels. At +3 one special cycle is `2−x²`; no claim of uniqueness among all other charges.

## DIAL.PI.G — circle and lattice refer to different measurements

In `Cl(2,0;ℝ)` with unit perpendicular axes and `I=e₁e₂`, the even coordinates `(a,b)` encode `a+bI`, `I²=−1`. The product of `(a,b)` and `(c,d)` is `(ac−bd,ad+bc)`. Repeated multiplication cubes the **phasor**; it is not a half-angle rotor acting by sandwich. In the turning regime reversion takes `u` to `v` and their scalar product as algebra elements is `q/3`; its square root is the circle radius. In the negative real regime both auxiliaries are grade zero and their signed product is still `q/3`, not the positive squared radius of a circle. Fix the branch before adding them for the positive readout; the modulus alone loses phase and sign. The `modal_table` test checks `u+v=r` on every control and `u³+v³=1` on the negative ones.

**Why π−3 shows up.** On the unit circle at +3, `u³=(1/2,√3/2)` and `v³` is its reflection, corners of the regular hexagon adjacent to 1. From 1 to either corner the arc is π/3 and the chord is 1. Three arc excesses give π−3, the difference between half the circumference and half the hexagon perimeter. Equivalently the inscribed regular 12-gon has area `(12/2)sin(2π/12)=3`, whereas disk area is π (unit radius). Moving the *charge* from 3 to π changes the turning radius **squared** by `(π−3)/3`; that identity uses the fixed binomial coefficient in `uv=q/3`. It does not predict a new stationary charge, and the auxiliary factors themselves have angles ±20°, not ±60°. A circumference gap and an area gap have different dimensions before setting the radius to one.

For the separate grade-one companion on `Cl(3,0;ℝ)`, take the ordered coefficient basis `1,X,X²` of the quotient by `X³+dX−1` at [drive](https://github.com/infimalabs/morph/blob/HEAD/docs/math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) `q = −d`. Multiplication by `X` sends `(a,b,c)` to `(c,a+qc,b)` with determinant one; inverse `(A,B,C)↦(B−qA,C,A)`. This preserves the standard integer lattice in both directions iff `q` is integral (test the third basis vector). In fact no invariant full-rank lattice can evade a nonintegral characteristic coefficient by choosing another basis: a lattice-preserving endomorphism has an integer matrix in a lattice basis. The signed grade-two trace `−tr(∧²C)=q` is basis invariant: of the three principal 2×2 minors of the matrix of `X`, only the one on `X,X²` is nonzero, and it equals `−q`. Preserving oriented volume alone does **not** imply exact integer storage. The ordinary shift recurrence gives the same obstruction. The joining window accepts integer samples and a fixed update, not a real charge parameter. The stable selector refuses charges outside `[−2,2]`; neither fact prevents the opt-in chart or pump entry from being evaluated here. No π-specific primitive is proposed.
