# Shares, disks and distances

## [Compose odds or swap the two shares](../../research/identities/numbers.md#compose-odds-or-swap-the-two-shares)

$$\begin{aligned}
P(x)&=\frac{x}{1+x}, &P(1/x)&=1-P(x),\\
M(x)&=2P(x)-1=\frac{x-1}{x+1}, &M(1/x)&=-M(x),\\
M(xy)&=\frac{M(x)+M(y)}{1+M(x)M(y)} &&(x,y>0).
\end{aligned}$$

Status: proved for positive odds by substituting $M(x)=\tanh((\log x)/2)$ in the addition law; the replay composes golden and plastic.

```sh
cargo run --locked --offline --example identities
```

## [Conserve whole units at rounded boundaries](../partitions.md#divide-once-round-the-boundaries)

$$\begin{aligned}
s_i&=\sum_{j=0}^{i-1}w_j,\quad W=s_n>0,\quad N,w_i\in\mathbb Z_{\ge0},\\
B_i&=\operatorname{roundEven}(Ns_i/W),\qquad |[B_i,B_{i+1})\cap\mathbb Z|=B_{i+1}-B_i,\\
\sum_{i=0}^{n-1}(B_{i+1}-B_i)&=B_n-B_0=N.
\end{aligned}$$

Status: proved for every such budget and weight list; the replay checks monotone ends and the final total on four lists, including zero weights.

```sh
cargo test --locked --offline --lib presets_equal_and_custom_weights
```

## [Read skin or bulk from the same disk cut](../readouts.md#shell-projected-disk-skin-and-bulk)

$$\begin{aligned}
D_{\mathrm{disk}}&=t,\quad S_{\mathrm{skin}}=1-\sqrt{1-t},\quad V_{\mathrm{bulk}}=1-(1-t)^{3/2}\quad(0\le t\le1),\\
D_{\mathrm{disk}}&=S_{\mathrm{skin}}(2-S_{\mathrm{skin}}),\qquad V_{\mathrm{bulk}}=1-(1-S_{\mathrm{skin}})^3.
\end{aligned}$$

Status: proved for every central cylindrical cut of a uniform ball; the replay reads $t=3/4$ and $15/16$.

```sh
cargo run --locked --offline --features experimental --example atlas -- FRAME.BALL
```

## [Read a conic point as a disk's rim and area](../../proofs/dial.md#dialchartc--one-conic-per-charge)

$$\begin{aligned}
C_K^2+K\,S_K^2&=1,\qquad V_K(r)=\int_0^r S_K(t)\,dt,\qquad 1-C_K=K V_K,\\
C&=2\pi S_K(r),\quad A=2\pi V_K(r)\ \Longrightarrow\ C^2=4\pi A-K A^2.
\end{aligned}$$

In the simply connected surface of constant curvature $K$, take a disk of radius $r\ge0$, up to the antipode $r=\pi/\sqrt K$ if $K>0$. Its rim is $C=2\pi S_K(r)$ and its area integrates that rim. For nonzero $K$, substitute $C_K=1-KV_K$ in the first line to get $S_K^2=2V_K-KV_K^2$. In the flat case $S_0=r$ and $V_0=r^2/2$ give the same identity without dividing by $K$.

The dial draws $x=S_K(\phi)$ and $y=V_K(\phi)$ for **signed** $\phi=\pi(2s-1)$. On the physical branch $r=|\phi|$, the rim is $2\pi|x|$ and the area is $2\pi y$. Thus $C^2=4\pi A-KA^2$ is exactly the dial conic $x^2+Ky^2=2y$. Beyond the spherical antipode the conic repeats, but a metric ball is already the whole sphere: its rim is zero and its area remains $4\pi/K$.

For $K\ge0$, `Bend::Cap` uses the Lambert address $\rho^2=2V_K(r)=A/\pi$, with $\rho$ the chord from the pole. For $K=-k^2$ that area address continues as $2\sinh(kr/2)/k$, not a Euclidean embedding.

Status: proved through the first antipode, with no cutoff for $K\le0$; independent polar integration checks both signs at seven radii up to $\pi$ for $K=-1,-1/4,0,1/2,1$ within $10^{-9}$.

```sh
cargo test --locked --offline --features experimental --lib a_disk_of_any_curvature
```

## [Measure between two points of a disk at any curvature by one chord](../bend-motions.md#how-far-apart-are-two-points-of-a-disk-at-any-curvature)

$$\begin{aligned}
&S_K''=-KS_K,\quad S_K(0)=0,\quad S_K'(0)=1,\qquad C_K=S_K',\qquad V_K(r)=\int_0^rS_K,\\
&X(r,\theta)=\big(S_K(r)\cos\theta,\ S_K(r)\sin\theta,\ V_K(r)\big)\ \text{ lies on }\ |x|^2+Ky^2=2y,\\
&|x_1-x_2|^2+K\,(y_1-y_2)^2=2V_K(d).
\end{aligned}$$

Here \(K\) is the curvature of a surface of constant curvature, and \((r,\theta)\) are distance and direction from a pole on it. \(X=(x,y)\) is the point's lift, with \(x\) in a plane and \(y\) a height, and \(d\) is the distance along the surface between the two points. The left side is the squared chord between the lifts. The lifted surface is the conic above turned about its axis: an affine picture of the sphere when \(K>0\), the paraboloid \(y=|x|^2/2\) when \(K=0\), and one sheet of a hyperboloid when \(K<0\).

Write \(\langle X,X'\rangle=x\cdot x'+Kyy'\), and \(S_i,C_i,V_i\) for the values at \(r_i\). The conic gives \(\langle X,X\rangle=2y\). Expand the squared chord as \(2y_1+2y_2-2\langle X_1,X_2\rangle\). For \(K\ne0\), use \(KV_i=1-C_i\) to get

$$2V_1+2V_2-2KV_1V_2-2S_1S_2\cos\Delta\theta=\frac2K\big(1-C_1C_2-KS_1S_2\cos\Delta\theta\big)=\frac2K\big(1-C_K(d)\big)=2V_K(d),$$

by the law of cosines \(C_K(d)=C_1C_2+KS_1S_2\cos\Delta\theta\) of a surface of constant curvature. At \(K=0\), where \(S=r\) and \(V=r^2/2\), the left side is \(r_1^2+r_2^2-2r_1r_2\cos\Delta\theta=d^2=2V_0(d)\) directly. With one point at the pole the identity is the conic itself.

Multiply by $\pi$ to get the area of the round patch from one point to the other. Differences of squared chords are affine in the lift, so bisectors are plane cuts. In the equal-area unit disk $y=p^2/2$ at flat radius $p$; the rim is $y=1/2$. See [cell corners, covering bounds and **Swing**](../bend-motions.md#from-chords-to-cell-radii) for the geometry and the separate spacing approximation.

Status: proved for any pair on the simply connected constant-curvature surface; the replay compares 64 cell radii with surface samples at $K=-1,2$ within $0.02$.

```sh
cargo test --locked --offline --features experimental --lib curved_readings_match_a_sampled_surface
```

## [Change a curved cut without changing the inherited shares](../../research/recursive/conditioning.md#change-the-shape-without-changing-the-shares)

In each ball band \(P\), use the current conditional radial CDF \(F_P\), not the original radius. Put \(t=F_P(r)\), \(x=t^{1/3}\), \(u=\phi^{-2}\), \(v=\rho^{-3}\), and \(\delta=v-u\). For an independent shape coefficient \(|\varepsilon|\le 0.1\) at that band:

$$\begin{aligned}
h_\varepsilon(x)&=u+4\delta(1-x)+\varepsilon(1-x)(x-3/5),\\
\int_0^x 3s^2(1-s)(s-3/5)\,ds&=-\tfrac35 x^3(1-x)^2,\\
G_\varepsilon(t)&=(u+4\delta)t-3\delta t^{4/3}-\tfrac35\varepsilon t(1-t^{1/3})^2,\\
F_{PL}(r)&=G_\varepsilon(t)/v,\qquad F_{PR}(r)=[t-G_\varepsilon(t)]/(1-v),\\
(S,B)_{\text{word with } k\ \text{lefts in } n\ \text{cuts}}
&=\big(u^k(1-u)^{n-k},\,v^k(1-v)^{n-k}\big).
\end{aligned}$$

The diagonal updates to inherited exterior $S$ and bulk $B$ commute; the child CDFs need not. After a positive root edit, using the stale left CDF for a baseline descendant gives $B_{LL}<v^2$ even though $S_{LL}=u^2$. The shares exclude new cut faces and imply no physical similarity.

One more moment need not identify the cut. For \(q=(1-x)(7x^2-8x+2)/2\), both \(\int_0^1 3x^2q\,dx\) and \(\int_0^1 3x^3q\,dx\) vanish, as does \(q(1)\), yet \(\int_0^{1/2}3x^2q\,dx=1/256\). These three scalar reads annihilate the edit direction; the partial-volume read does not. [Radial read and admissible odds](../../research/recursive/conditioning.md#which-extra-radial-read-sees-the-edit)

For [skin versus bulk from an address](../../research/recursive/conditioning.md#can-one-address-tell-skin-from-bulk), the square-root probability vectors have unit norm. Their inner product at depth $n$ is $H_n=(\sqrt{uv}+\sqrt{(1-u)(1-v)})^n$. Both measures have full support at every finite depth; for $u\ne v$ their limiting left frequencies separate them almost surely. At the native shares, 256 observed branches still leave an optimal equal-prior error of about 21.61%.

Status: proved for every finite frontier under the stated edits; the replay integrates two mixed frontiers, tries a stale CDF and checks the half-radius and address figures.

```sh
cargo test --locked --offline --features experimental --example frame_rulers curved_cut
```

[All mathematical identities](README.md)
