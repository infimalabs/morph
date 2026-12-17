## DIAL.ENTRY.M

For a positive state `x` and any real [drive](https://github.com/infimalabs/morph/blob/HEAD/docs/math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) `q`, let `b = −q`, `f(x) = x³ + bx − 1` and `m = 3x² − q`. The unique positive rest `r` satisfies `q = r² − 1/r`: the right side is strictly increasing from −∞ to +∞. The unit-gain Newton tick is `N(x) = x − f(x)/m = (2x³ + 1)/m`. Its numerator is strictly positive, so the sign of `m` distinguishes positive entry, the pole, and a throw. This is not a test for a subsequent negative lock.

For `m > 0`, eliminating `q` at the rest gives the exact identity

`m (N(x) − r) = (x − r)² (2x + r)`.

Thus the first landing is at least `r`, even if it started below `r`. For `y ≥ r`, the slope `3y² − q ≥ 3r² − q = 2r² + 1/r > 0` and `f(y) ≥ 0`. Hence `r ≤ N(y) ≤ y`: holding this charge gives a decreasing or stationary sequence bounded by `r`. Its limit is fixed by continuity, hence is `r`. Changing charge, adding noise or rounding the arithmetic invalidates that exact iteration proof.

The entry ceiling from a positive rest is `3r²`, evaluated at the **old** charge, compared with the **new** one. For old charges −3, −2, −1, 0, +1, +2, +3 the ceilings are approximately 0.3114, 0.6167, 1.3967, 3, 5.2646, 7.8541 and 10.5963. Unity enters −π safely, sits on the +3 pole, and is thrown at +π. The sign read is many-to-one: two safe starts need not have the same landing or settling time. No inverse state or route follows from the label.

### Bracketing the held positive rest

Set $s=1/r$. It solves $R_q(s)=s^3+qs^2-1=0$, so $s+q=1/s^2$. Write $z'$ for the reciprocal-family Newton step from $z$. Factoring $R_q(z)=(z-s)[z^2+(s+q)z+s(s+q)]$ gives the companion to the forward overshoot identity above:

$$z(3z+2q)(z'-s)=(z-s)^2(2z+s+q).$$

For positive $z$ the last factor is positive at every charge, not just below the signed-root fold. Thus on positive starting slopes one step gives $x'\ge r$ and $z'\ge s$, with equality on either side exactly when that register started at its root. Neither step may be taken at a pole. Thereafter $z\ge s$ implies $3z+2q\ge s+2/s^2>0$ and $R_q(z)\ge0$; the next Newton correction is nonnegative. As for the forward register, the bounded decreasing sequence has its positive root as its only possible limit.

For $k\ge1$ this proves $1/z_k\le r\le x_k$. The nonnegative log errors $\log(x_k/r)$ and $\log(z_k/s)$ add to $\log B_k$, where $B_k=x_kz_k$. Each overshoot identity bounds the new error by a constant times the squared old error near its root: its slope tends to a positive limit. Since $B_k-1=z_k(x_k-r)+r(z_k-s)$ has nonnegative terms and positive limiting coefficients, $B_{k+1}-1=O((B_k-1)^2)$. No rounding enclosure follows from this real-arithmetic argument.

### Changing charge: an invariant lower bound

Let each charge lie in `[a,b]`, let `r(q)` denote its unique positive root, and start at `x ≥ r(a)` (in particular, at the positive rest of any charge in that interval). Suppose **`b < 3r(a)²`**. Then `3x²−q ≥ 3r(a)²−b > 0`. Apply the single-tick identity above with the *current* `r(q)`: the landing is at least `r(q) ≥ r(a)`, since `q = r²−1/r` increases with `r`. Induction works for any sequence of charges, including repeated reversals. It proves positivity at every step, **not convergence to one rest**. Strict inequality matters: at `x=r(a), q=3r(a)²` the tick has a pole rather than a positive landing.

For `a=−1`, `r(a)` solves `r³+r=1`; at `2/3` the left side is `26/27 < 1`. Thus `2/3 < r(−1) < 1`, and `3r(−1)² > 4/3 > 1`. Starting from unity, *every* drive with charges in `[−1,1]` is therefore free of throws. This band is convenient, not maximal.

Entry and the fold answer different questions. Starting from unity, charges `−3/2,+3/2` give first `x=2/3`, then margin `−1/6` and a negative landing. Yet at any fixed `q < 3/∛4` there is no negative root: for `q ≤ 0` the cubic increases, and for positive `q` its negative local maximum has value `2(q/3)^(3/2)−1`, strictly negative below the fold. Absence of a negative root is not a guarantee of prompt return; nonconvergent iterations are possible. At equality the negative maximum is a double root and `tick` is undefined there in exact arithmetic. Above the fold, two simple negative roots permit a negative lock but do not require one.

On the [mode-envelope reversal tape](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/mode.md#model-result-no-go), the first charges `−2,−1,−2` take unity to `x ≈ 0.482952`. Applying `+2` then gives margin `≈ −1.300271` and landing `≈ −0.942335`. **Holding** `+2` from there settles to `−1`, an exact fixed point (`cargo test --locked --offline --features experimental --example pump_entry reversal_prefix`). The actual tape does *not* hold `+2`: its suffix `+1,+2,−2,0` keeps the first two landings negative and then releases the state. These are two different experiments. No decoder, threshold or reset policy follows from either. The proof concerns real arithmetic; the library still refuses a zero represented denominator or nonfinite arithmetic.

The replay checks the three quoted prefix values to absolute error below $5\times10^{-7}$ and the held state to within $10^{-12}$ of $-1$; only the tick at $-1$ itself is tested for exact equality.

## DIAL.ENTRY.G

Use the dual plane projective geometric algebra over ℝ, with orthogonal line basis `e₀, e₁, e₂` of squares `0,+1,+1`. The grade-one line `a e₁ + b e₂ + c e₀` has coordinates `(a,b,c)`; the grade-two point `X e₂₀ + Y e₀₁ + W e₁₂` has homogeneous coordinates `[X:Y:W]`. Exterior incidence is `(aX+bY+cW)e₀₁₂ = 0`. With these orders, the join of two points (regressive product using exterior duality) and the meet of two lines (outer product) have ordinary cross-product coordinates. No inverse of the degenerate pseudoscalar is needed.

Encode the curve point `P=[x:f(x):1]` and its ideal tangent direction `D=[1:m:0]`. The join `P ∨ D` has line coordinates `(-m,1,xm−f(x))`. Meet the horizontal axis `(0,1,0)` with this line, in that order: the result is `[xm−f(x):0:m] = [2x³+1:0:m]`. For `W ≠ 0`, the reader `X/W` gives exactly the ordinary tick. Fixing the representative by the positive numerator makes `W`'s sign meaningful; it would not be an invariant sign of an unnormalized projective point. At `m=0` the intersection is the ideal point `[1:0:0]`, not the zero blade or a finite coordinate. The affine read changes sign through infinity as the proposed charge crosses the ceiling. This construction gives one tick, not the fate of a thrown state.

Both cards describe the same operation: `DIAL.ENTRY.G` feeds its normalized affine reading back to `DIAL.ENTRY.M` only off the pole and within the latter's positive domain. The Rust guard reads the represented margin used by `tick`, refuses nonpositive states and nonfinite margins, and does not test whether a subsequent numerator or division will overflow. A rounded zero margin is a machine pole, not a certificate of exact real equality. Run `cargo run --locked --features experimental --example pump_entry` for an integer join/meet certificate on a dyadic grid, a trial tick on the same inputs and the station table. Routing and physical measurements are not outputs of either card.
