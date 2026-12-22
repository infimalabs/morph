# Can a matched local reading predict pressure-driven shear?

**Matching the initial local velocity, even matching the global distribution of its local derivatives, does not fix the next shear.** Swapping two distant eddy strengths changes the initial pressure Hessian at a stationary interface. In a supplied hierarchy of marked strips the resulting shear can exchange two subleading distance poles. It does not generate the hierarchy. A real, level-addressed moment contrast can distinguish the two preparations without tracking poles, provided the measurement resolves the contrast.

## What is the same before motion?

On the flat $2\pi\times2\pi\times1$ torus write $u=(v,W)$ independent of the last coordinate. The equations reduce to planar incompressible Euler for $v$ and passive transport for $W$; the pressure is planar. Smooth periodic existence follows from classical Euler local well-posedness (see the introduction and Remark 2.3 in [Kukavica and Vicol](https://cims.nyu.edu/~vicol/KV02.pdf)). Work in one fixed frame. For $\Omega=\{W>0\}$ integrate $Z(s)=\int_\Omega d(x,\partial\Omega)^{s-3}\,dx$, initially for $\Re s>3$. This is an inner [relative distance zeta function](https://arxiv.org/abs/1603.00946), using torus distance; the small components lie in Euclidean charts. A pole below means a singularity of the actual continuation.

Let $v_0=(-\psi_y,\psi_x)$. Take four disjoint translates of the same bump $B(1-X^2)B(1-Y^2)$, where $B(q)=e^{-1/q}$ for $q>0$ and zero otherwise, $X=(x-b_x)/(2\delta)$, $Y=(y-b_y)/\delta$ at center $b$. Put their centers at $c,2c$ and their reflections in $y=0$, where $c=r(\cos(\pi/8),\sin(\pi/8))$ and the support diameter $d\ll r\ll1$. Add the four bumps positively to $W_0$. Weight them in $\psi$ by $(1,2,-1,-2)$ (balanced) or $(2,1,-1,-2)$ (swapped). Add the same fine mirrored supports in both preparations, with positive bumps in $W_0$ and opposite signs across the mirror in $\psi$. On each support $W_0$ is proportional to $\psi$, so frozen $v_0$ transports no marker; every interface is initially at rest. Translation matches the changed upper supports and their derivatives, while the lower supports and fine supports match in place. Thus all initial jet distributions agree (in particular energy and helicity), as does the set $\Omega$. The jets away from the swapped supports agree pointwise. This does not match subsequent histories or the spatially addressed initial field.

Write $A=D\Phi_t(0)$ for the derivative of the planar flow, $a=|Ae_1|$ and $H=(Ae_1\cdot Ae_2)/a^2$. Reflection makes $H=0$ in the balanced case by uniqueness. The initial velocity is flat at zero, so $A'(0)=0$ and differentiating the material acceleration gives $A''(0)=-D^2p_0(0)$. In the swapped case $H=-\kappa t^2+O(t^3)$, $\kappa=\partial_{xy}p_0(0)$.

To compute its sign use $\Delta p=-\partial_{ij}(v_i v_j)$. The periodic Green kernel near zero is $\log|x|/(2\pi)$ plus a smooth term (cut off the planar fundamental solution and solve the remaining smooth mean-zero equation by Fourier series). One eddy has integrated stress $E_{ij}=\int v_i v_j$, with $E_{12}=0$ by parity and $E_{11}=4E_{22}$ by stretch. Reflection makes the balanced mixed Hessian zero, including the fine pairs. The stress changes of the two upper eddies are $+3E$ and $-3E$. At $c$, differentiate the real part of $\log(x+iy)$: $\partial_{xxxy}\log|c|=-6/r^4$, $\partial_{xyyy}\log|c|=6/r^4$; at $2c$ divide the terms by 16. The fourth derivatives vary by $O(d/r^5)$ across each support. Hence

$$\kappa=\frac{135(E_{11}-E_{22})}{16\pi r^4}+O\left(\operatorname{tr}E(d/r^5+1)\right)>0.$$

Choose $r$ small and then $d/r$ small. This is a nonlocal cause: positions and strengths in the pressure convolution distinguish the preparations, their local histograms do not. Frozen transport and balanced Euler are different controls; the latter can evolve even though $H=0$.

## What was supplied, and what does distance see?

Choose $L=10^6$, $N=10^{11}$, $R=10^{20}$, $\rho=1/64$, and $0<\eta\le1/16$. At level $n$ set $\ell=L^{-n}$, $h=R^{-n}$ and $\epsilon=\eta\sqrt{6n}\rho^n$. Put $G_n=N^n T_n$ upper strips, plus reflected copies, at spacing $3h$ in $[0,\ell]\times[2\ell,3\ell]$, where $T_n$ counts monomer–dimer tilings ($T_0=T_1=1$). These fit from some level on because $N\varphi L/R<1$ for $\varphi=(1+\sqrt5)/2$. The level boxes are disjoint and avoid the coarse supports after dropping finitely many levels. In local $h$ units use $0<X<\ell/h$ and $F(X)<Y<1+G(X)$ with

$$F(X)=\epsilon\cos(MJX+\alpha),\qquad G(X)=\epsilon\cos(MKX+\beta).$$

Choose a fixed large integer $M$. Independently per upper strip, take $J$ uniform on $1,\ldots,6n$, phases $\alpha,\beta$ uniform on $[-\pi/2,\pi/2]$, and a uniformly drawn tiling of $n$. For each tile of length $d'$ draw $d'^2$ independent packets valued $1,3$ with probabilities $7/10,3/10$; their total is $K\le6n$. The bump is $e^{-(M+1)/h}B(X)B(\ell/h-X)B(Y-F(X))B(1+G(X)-Y)$. Use the same realization for the mirror. Any fixed derivative costs polynomial factors in $M,n,h^{-1}$; the prefactor beats these, also after division by any power of $\ell$. Disjoint supports and flat ends therefore give smooth fields flat at the origin, with bounded norms uniformly in $M$ and the realization. Take a common short time by smooth Euler estimates, in norms high enough for $C^2$ in space and three time derivatives of $A$. In particular the remainder in $H$ is uniform, and its differentiated remainder is $O(t^2)$.

An interior point's nearest boundary belongs to its component: a segment to anything beyond it must exit that component first. On a fine component every chord of the flow differs from the corresponding $A$ chord in length by a relative $O(\ell)$, by the uniform second derivative bound. Taking infima preserves that estimate. Since the flow preserves area, one may compare the distance moments with the affine image before summing. Rotate $A$ to columns $(a,0),(aH,1/a)$ and use distance units $h/a$. In those units the map is $(X,Y)\mapsto(a^2(X+HY),Y)$ and the moment per unscaled strip length has prefactor $\ell h^\sigma a^{1-\sigma}$, $\sigma=s-2$.

For periodic walls $P,1+Q$ with small combined $C^2$ norm $\delta_*$, put $w=1+Q-P$. At radius $r'$ an inward front uses the envelope of $P(x+u)+\sqrt{r'^2-u^2}$ or the corresponding minimum at the top. The maximizing offset satisfies $|u|\le 2r'\|P'\|_\infty$; replacing the wall by its tangent costs $O(r'^2\delta_*^3)$. Thus eroded width is $(w-r'm)_+$ up to $O(r'^2\delta_*^3)$, where $m=\sqrt{1+P'^2}+\sqrt{1+Q'^2}$. Integrate the radius moment against the negative derivative of this width. Integration by parts on the difference is valid for $\Re\sigma>0$ (the error is quadratic in radius at zero, and the maximal radius is bounded). The tangent model gives $m^{1-\sigma}w^\sigma/\sigma$. With zero means, the averaged expansion is

$$A_\sigma[1+B_\sigma\langle(Q-P)^2\rangle+C_\sigma\langle P'^2+Q'^2\rangle]+O(\delta_*^3),\quad
 A_\sigma=2^{1-\sigma}/\sigma,\ B_\sigma=\sigma(\sigma-1)/2,\ C_\sigma=(1-\sigma)/4.$$

This is a shortest-distance expansion, not a vertical thickness integral. Equal displacements of the two walls remove the width term without removing the slope term. Cutting off the ends and an incomplete period changes a region of length $O(h)$ in original units. For small layer radius $r h$, its area within that layer is $O(h^2r)$ from bounded slopes and end lengths. Its moment error is $O(h^{\Re\sigma+1})$, locally for $\Re\sigma>0$.

The sheared lower and upper walls have exactly zero averaged deviations since their changes of horizontal variable have Jacobians proportional to $1+HF'$ and $1+HG'$, and $\langle FF'\rangle=\langle GG'\rangle=0$. To first order in the ripple, in coordinate $x/a^2$ they are $F(x/a^2)$ and $G(x/a^2-H)$; inversion changes each by $O(\delta_*^2)$ in $C^1$. Here $\delta_*=O_M(n^2\epsilon)$. Mirroring sends $H$ to $-H$ and leaves $a$ unchanged in the affine calculation. The mirror-averaged width variance is $\epsilon^2[1-\mathbf1_{J=K}\cos(\beta-\alpha)\cos(KMH)]$; the slope sum is $\epsilon^2M^2(J^2+K^2)/(2a^4)$. The affine comparison, cubic remainder and end errors sum locally uniformly in $\Re\sigma>0$ because $N\varphi/L^2$, $N\varphi\rho^3/L$ and $N\varphi/R$ are each less than one. Omitted levels and coarse supports have a Lipschitz collar with area $O(r)$, so their contributions are holomorphic there.

## Which denominator actually moves?

Let $\tau=MH$, $\chi=.7e^{i\tau}+.3e^{3i\tau}$, $c_0=4/\pi^2$. Packet counts give $P_0(z)=1$, $P_1(z)=z$, $P_n=zP_{n-1}+z^4P_{n-2}$, since a dimer uses four packets. Equivalently,

$$P_n(z)=\sum_{j=0}^{\lfloor n/2\rfloor}\binom{n-j}{j}z^{n+2j},\qquad P(z,v)=\sum_n P_n(z)v^n=\frac1{1-zv-z^4v^2},\qquad P_n(1)=T_n.$$

The expected interference at fixed $\tau$ is $c_0\Re P_n(\chi)/(6nT_n)$: $J=K$ contributes probability $1/(6n)$, and the two independent phase means multiply to $c_0$. Write $Q_n(\tau)$ for the empirical mean of the interference over the upper strips. For each frequency $k$, its centered coefficient has variance at most $\Pr(J=K=k)/G_n$. Summing coefficient standard deviations bounds the $L^2$ norm of the uniform error by $1/\sqrt{G_n}$, since there are at most $6n$ coefficients of total match probability $1/(6n)$. The empirical slope statistic has error $\le 72n^2/\sqrt{G_n}$ in $L^2$. The expected sums of the absolute errors weighted by the level prefactors converge even at $\Re\sigma=0$ because $\sqrt{N\varphi}/L<1$. Thus on a probability-one set the error series is locally uniform after substituting the **random** shear; independence at that substituted value is not assumed.

Writing $w=(N/L)R^{-\sigma}$, $v=\rho^2 w$, $D=v\partial_v$, division by $2a^{1-\sigma}A_\sigma$ gives, modulo a holomorphic term on $\Re\sigma>0$,

$$P(1,w)+6\eta^2 B_\sigma D P(1,v)+\frac{3\eta^2M^2 C_\sigma}{a^4}\sum_n nT_n\mathbb E(J^2+K^2)v^n-\frac{\eta^2c_0B_\sigma}2\,[P(\chi,v)+P(\bar\chi,v)].$$

Here $\mathbb E J^2=(6n+1)(12n+1)/6$ and $T_n\mathbb E K^2=-\partial_\tau^2 P_n(\chi)|_{\tau=0}$. Using $D$ and differentiating $P$ before evaluating at $z=1$ proves the slope series is rational with the same real stationary reciprocal roots as $P(1,v)$. The identity starts on the convergence side and gives a continuation; no formal root count alone gives its poles.

Follow $u=M|H|$ from $u_0=\arccos(1/\sqrt6)$ to $\pi-u_0$. The swapped motion passes each value at $\sqrt{u/(M\kappa)}+O(M^{-1})$, monotonically there for large $M$. We use the upper-half-plane copy of the conjugate pair of generating functions. For $c=\cos u$,

$$\Re\chi=c(6c^2-1)/5,\qquad \Im\chi=.4\sqrt{1-c^2}(1+3c^2),\qquad |\chi|^2=.16+.84c^2.$$

The curve leaves $i\sqrt{.3}$ to the left, crosses the axis at $.4i$, then goes right and returns. On each side its height is strictly monotone as $c^2$ varies between zero and $1/6$. Hence the simple loop winds counterclockwise around $i/2$, not around zero or $-i/2$. The reciprocal roots $\lambda_\pm=\chi(1\pm\sqrt{1+4\chi^2})/2$ have squared gap $\chi^2(1+4\chi^2)$ of winding one. In fact $|1+4\chi^2|^2=(1-4|\chi|^2)^2+16(\Re\chi)^2<.16$: in $x=c^2$ the cubic $0.1296-1.7792x+3.6096x^2+23.04x^3$ is convex, and its endpoints suffice. Thus $\Im\lambda>0$ from $\Im\chi\ge .4$ and $|\chi|\le\sqrt{.3}$, and $|\lambda|>.073$.

In the band $0<\Im s<\pi/\log R$ the two poles are $s_\pm=2+\operatorname{Log}((10^5/4096)\lambda_\pm)/\log R$. The modulus bound gives $\Re s_\pm>2$. Neither stationary real reciprocal roots nor the conjugate term have poles in this band. The moving denominator has simple roots with numerator one; $A_\sigma B_\sigma\ne0$ there and $dv/ds\ne0$. Hence neither the slope, error, nor conjugate terms can cancel them. The divided difference of the logarithm is the segment average of $1/z$ in the upper half-plane, so it stays in the lower half-plane and returns with the pair; it adds no winding to the squared gap. Only the unordered selected pair returns, not the velocity or the whole distance moment. Keeping the endpoint pair alone loses the exchange.

For nearby packet probability $b$ instead of $.7$, replace $\cos^2 u_0$ by $(3-4b)/(4-4b)$, the endpoints by $i\sqrt{1-b}$ and the midpoint by $i(2b-1)$. The strict enclosure and pole separation persist for sufficiently small changes. Always drawing exactly $n$ packets instead gives reciprocal roots $\varphi\chi,-\chi/\varphi$ with global labels on the loop. Full-circle phases make the interference expectation zero and its series holomorphic by the same concentration estimate. Finite depth, or a regular positive threshold of $W$ in place of zero, leaves no moving pole here: only finitely many bumps exceed any positive threshold, and a regular level has a smooth collar. None of these controls claims absence of poles for all other markers.

## What can the caller actually measure?

Keep the level addresses and the scales $h,\ell,\epsilon$. For $j=2,3$ use the normalized moment $M_j=\int_{\text{level }n}d^{j-1}/(2G_n\ell h^j A_j)$ over both mirrors. Its stretch factor is $a^{1-j}$. In $M_3/M_2^2$ the stretch cancels exactly; $B_3-2B_2=1$ and $C_3-2C_2=0$ cancel the slope to the displayed order. Therefore

$$S_n=6n\left[1-\frac{M_3/M_2^2-1}{\epsilon^2}\right]
 =6n Q_n(MH)+O_M\left(n^7\epsilon+n\epsilon^{-2}(L^{-n}+(L/R)^n)\right)
 =c_0\Re P_n(\chi)/T_n+o_{L^2}(1).$$

The discarded ratio terms are bounded by the cubic wall error (including quadratic products of the second-order corrections). The other error terms are the relative affine and end estimates; each decays after rescaling. At the common deterministic time $t_* =\sqrt{\pi/(2M\kappa)}$, the balanced expectation tends to $c_0$, the swapped one to zero: $\tau$ is uniformly near $-\pi/2$ when $M$ is large and $|P_n(\chi)|\le T_n|\chi|^n$. For a fair mixture of arrangements the covariance between distinct large levels tends to $c_0^2/4=4/\pi^4$. Conditional on the arrangement it tends to zero by the conditional $L^2$ limits; level observations need not remain independent at finite $n$ after the shared evolution. The covariance is a common cause in the prepared field, not a scale-to-scale transfer.

For positive certified boxes $[L_j,U_j]$ propagate $[L_3/U_2^2,U_3/L_2^2]$ with outward arithmetic, then add the calibrated geometric and sampling allowances for the comparison in $S_n$. If only a threshold is needed compare products without first rounding a quotient near one. Return unresolved when the admissible cases overlap. In the reduced exact fixture $M_2=1$, $M_3=1+(6n-S)2^{-8-12n}$, compare $S=0,1$. At $n=3$ the two rounded boxes separate; at $n=4$ the readings are adjacent with a shared enclosure endpoint (one value hits the rounding midpoint); at $n=5$ both round to one. That loss occurs before the comparator. The fixture does not quantify a sensor's other errors, certify a braid from moments, or replace the proof about the infinite hierarchy.

```sh
cargo test --locked --offline --test research_witnesses pressure_shear::
```

The replay compares exact packet-count polynomials, independently samples the two squared gaps against the endpoint-only alias, and checks the rounded-moment refusal. It is not a fluid simulation or an asymptotic fit.
