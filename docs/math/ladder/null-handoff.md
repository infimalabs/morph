# Can a null direction pass from center to center?

Only one incoming null line leaves a quiet end unchanged. To reuse it at the next end, reflect the outgoing line back to the incoming one. Use the [shared middle and marked basis](lattice.md#what-can-two-rank-eight-inputs-share-at-rank-twelve) throughout. Here a quiet end has all eight coefficients zero.

The null boundary of a rank-twelve copy consists of the real lines $[m]$ with $m\ne0$ and $(m,m)=0$. It is a sphere, not one point: for a form of signature $(p,1)$, normalize the negative coordinate to one and the positive coordinates lie on $S^{p-1}$. The two copies identify the $S^2$ in their common $B=U\oplus A_2$ by matching the four marked basis vectors, not by matching growth rates. This identification alone does not send a packet.

Start with a quiet end and middle $(a,b,c,d)$. Put $t=a-b-c$, the coefficient of $\delta$ in simple-root coordinates. In a descending lap $C$, nodes 10, 9, 8 and 7 end at $c-d,-b-d,t-d,2t-d$, respectively. Relative to $t\delta$, node 7 changes by $t-d$; that change propagates once down nodes 6 through 0, while the branch was already reflected. Subtracting $(2t-d)\delta$ to read the marked end gives
$$
\operatorname{end}(C(0,m))=(t-d)(-1,-3,-5,-4,-3,-2,-1,-3).
$$
So the lap stays in $B$ exactly when $a=b+c+d$. On that hyperplane the square $2ab+2(c^2-cd+d^2)$ becomes
$$
\tfrac12\big((2b+c+d)^2+3(c-d)^2\big).
$$
Its only nonzero null direction is the line of $v=(1,-1,1,1)$, and $Cv=\delta=(1,0,0,0)$. The outgoing and incoming lines are **different**. Giving the next quiet end $\delta$ unchanged produces the nonzero end vector above.

Let $r=v-\delta$. This integral vector has square two and $(\delta,r)=-1$, so the interface reflection $s_r(m)=m-(m,r)r$ exchanges $\delta$ and $v$ and fixes the private ends. Start a quiet center with $kv$; its native lap sends out $k\delta$. At each selected neighbor, apply $s_r$ before that neighbor's native lap. The same signed $k\delta$ comes out indefinitely, with every visited end still quiet. Reverse the order of laps and invert each lap to unwind, using the same involution at each interface. Skipping the reflection at a receiving center instead gives that end the displayed nonzero response times $k$.

This sequence acts on a chosen **integer lift**: the projective direction itself cannot tell $v$ from $kv$ for nonzero $k$, and the zero packet has no such direction. Repetition adds no independent word or fractional gain. More generally an integral automorphism mapping one primitive line to another sends primitive generator to primitive generator up to sign.

**What if one center keeps recycling its own output?** The corrected lap $T=Cs_r$ fixes $\delta$ and changes the clock on the whole carrier. In native root coordinates $r=\alpha_8+\alpha_9+\alpha_{10}$, so $s_r=s_{10}s_9s_8s_9s_{10}$. Multiply from the right and commute $s_{11}$ past the tail reflections: the result is
$$
T=(s_0\cdots s_7s_{11})(s_9s_{10}).
$$
On $W=\delta^\perp$ this is the affine $E_8$ clock and the finite $A_2$ clock, on disjoint sets of roots. In particular neither factor includes node 8. The affine factor has polynomial $(x-1)^2\Phi_2\Phi_3\Phi_5$; its fixed space is just the radical $\mathbb R\delta$, since each reflection updates only its own coordinate and a fixed state must have every pairing zero. On $W/\mathbb R\delta$ the form is positive definite and the eigenvalues have orders dividing $30$. The quotient outside $W$ also has eigenvalue one because $T$ preserves the pairing with $\delta$.

Write $N=T^{30}-I$. Then $N$ sends the full space into $W$, $W$ into $\mathbb R\delta$ nontrivially (the affine factor has a double root at one but only one fixed direction), and $\delta$ to zero. For a vector $z$ with $(z,\delta)=-1$, preservation of $(z,w)$ for $w\in W$ gives $Nw=(Nz,w)\delta$. Hence $N^2z=(Nz,Nz)\delta\ne0$: $Nz$ cannot be in the radical, or $N$ would vanish on $W$. Thus $N^3=0$, but $N^2\ne0$. On thirty-lap samples the update is $I+jN+\binom j2 N^2$ after $j$ samples. The prepared null packet is exactly fixed; other inputs can drift quadratically, **not** exponentially as in the uncorrected lap.

Replay the basis, omitted reflection, three centers, reverse order, and quadratic drift with `cargo test --locked --offline --features experimental --lib shared_middle::tests::null_`.

## How much of a near miss does the growth order see?

Near $[v]$ fix $b=-1$, and set $p=c-1,\ q=d-1$. The null equation determines the remaining coordinate:
$$
m=v+(p+q,0,p,q)+Q(p,q)\delta,\qquad Q(p,q)=p^2-pq+q^2.
$$
The first-order term lies in the quiet hyperplane $a-b-c=d$; only the quadratic term leaves it. The end response to $m$ is **exactly** $Q(p,q)$ times the response to $\delta$, not just a bound. The direction is quiet only at $p=q=0$.

For a real Laurent series in $\epsilon$, let $\nu$ denote its lowest exponent (possibly negative), with $\nu(0)=\infty$. If $k=\min(\nu(p),\nu(q))$ is finite, factor out $\epsilon^{2k}$ from $Q$. The remaining leading pair is nonzero, and $Q=(p-q/2)^2+3q^2/4$ is positive on every such real pair. So the response has order **$2k$**, even when the two transverse orders tie; if both vanish identically, the end stays quiet. When $p,q$ tend to zero, the four original coordinates all have order zero, with the same leading coefficients as $v$. Those four orders cannot distinguish silence from a response of arbitrarily high even order (take $p=\epsilon^k,\ q=0$ for $k>0$). In this sense a tropical read, which keeps orders rather than full series, works in the transverse chart and loses the signal in the original one.

The residue field matters. This is the same [Eisenstein norm](../../research/recursive/gamma-and-places.md#one-triangular-lattice-seen-at-every-prime) after changing the sign of one coordinate. At the split prime seven, $Q(1,3)=7$ has order one even though both input orders are zero.

The native integer replay clears denominators by $h^2$ for $p=P/h,\ q=Q_0/h$: the resulting end vector has multiplier $P^2-PQ_0+Q_0^2$. Run `cargo test --locked --offline --features experimental --lib shared_middle::tests::null_chart` for the quiet, single-axis, tied, and unequal-scale inputs.

## Can three tilts cancel but still disagree?

Combine normalized null inputs $m(x_i)$, with tilts $x_i=(p_i,q_i)$, at the **same** marked middle. Use positive weights $\lambda_i$ totaling one and let $\bar x=\sum_i\lambda_i x_i$. Linearity of the first-order term and expansion of the quadratic term give
$$
\sum_i\lambda_i m(x_i)=m(\bar x)+D\delta,\qquad
D=\sum_i\lambda_i Q(x_i)-Q(\bar x)
 =\sum_{i<j}\lambda_i\lambda_j Q(x_i-x_j).
$$
The mean has square $-2D$: it is timelike whenever the tilts disagree and null exactly when they all agree. The end responds with coefficient $Q(\bar x)+D$ times the response to $\delta$. Read the mean tilt as well as the end coefficient to isolate $D$; the end coefficient on its own can equally come from a single tilted null input.

**All first-order tilts vanish, but not the response.** Take equal weights and tilts $(\epsilon,0),(0,\epsilon),(-\epsilon,-\epsilon)$. They are one orbit of the order-three map $(p,q)\mapsto(-q,p-q)$, which preserves $Q$. The mean tilt is zero while $D=\epsilon^2$, so the end sees $\epsilon^2$ times the response to $\delta$. Cycling the labels leaves that result unchanged. Three copies of the aligned $v$ instead give silence.

**Two can look exactly like three.** The two opposite tilts $(\epsilon,0),(-\epsilon,0)$ with equal weights give the *same entire middle* $v+\epsilon^2\delta$ as the triple. Even a single prepared timelike input can reproduce it. No later read of this merged state can count the senders or tell how the sum was assembled. This is a local measurement of disagreement under the null-input assumption, not a signal before the inputs meet. The [native replay](../../../src/experimental/shared_middle.rs) clears denominators and matches the total weights before comparing: `cargo test --locked --offline --features experimental --lib shared_middle::tests::null_mixture`.
