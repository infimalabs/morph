# Powers and clocks

## [Turn addition and subtraction into powers](../recurrences/steps.md#when-addition-or-subtraction-is-a-shift)

$$\begin{aligned}
\phi>1:&\qquad \phi+1=\phi^2, & \phi-1&=\phi^{-1},\\
\rho>1:&\qquad \rho+1=\rho^3, & \rho-1&=\rho^{-4}.
\end{aligned}$$

On a history that obeys its law, not on an arbitrary input, the same identities are time shifts for every integer $j$:

$$\begin{aligned}
g_{j+2}=g_{j+1}+g_j:&\qquad g_{j+1}-g_j=g_{j-1},\\
p_{j+3}=p_{j+1}+p_j:&\qquad p_{j+1}-p_j=p_{j-4},\\
p_{j+m}-p_j=p_{j-k}:&\qquad (m,k)=(1,4),(2,1),(3,-1),(5,-4);\ \text{no such }k\text{ at }m=4.
\end{aligned}$$

The stride identities use $\rho^2-1=\rho^{-1}$, $\rho^3-1=\rho$ and $\rho^5-1=\rho^4$. At stride 4 the difference still sends integer triples to integer triples. But $\lvert\det(T^4-I)\rvert=5$: the map is injective and its image has index five. An output in that image uniquely recovers its integer input; an arbitrary integer triple need not have one. A signed time shift, by contrast, reaches every triple. [Endpoint derivation](../recurrences/totals.md#sum-a-history-from-two-boundary-states) · [exact stride check](../../../examples/frame_rulers/interval/sums.rs).

Status: proved for both roots and all integer ticks; the replays check the four root shifts, the plastic difference indices at strides 1–5 and the four shifts on basis seeds.

```sh
cargo run --locked --offline --release --example identities
```

```sh
cargo test --locked --offline --features experimental --example frame_rulers stripe_indices_and_shifted_plastic_endpoints
```

## [Cut a whole into powers; regroup without changing the pieces](../partitions.md#what-golden-and-plastic-contribute)

$$\begin{aligned}
1 &= \phi^{-1}+\phi^{-2},\\
1 &= \rho^{-2}+\rho^{-3}=\rho^{-1}+\rho^{-5}=\rho^{-3}+\rho^{-4}+\rho^{-5},\\
\rho^{-1} &= \rho^{-3}+\rho^{-4},\qquad \rho^{-2}=\rho^{-4}+\rho^{-5}.
\end{aligned}$$

Status: proved for both roots; replay checks both regroupings.

```sh
cargo run --locked --offline --release --features experimental --example atlas -- LOCAL.REWRITE
```

## [Read a reciprocal station at the same charge](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory)

$$\begin{aligned}
F_q(x)&=L_{0,-q}(x), & R_q(x)&=-x^3F_q(1/x)=L_{q,0}(x)\quad(x\ne0),\\
F_q(r)&=R_q(1/r)=0, & q&=r^2-1/r\quad(r>0).
\end{aligned}$$

$$\begin{aligned}
g=\mathrm{supergolden}>1:&\quad R_{-1}(g)=0, &g-1&=g^{-2},\\
s=\mathrm{supersilver}>1:&\quad R_{-2}(s)=0, &s-2&=s^{-2}.
\end{aligned}$$

In one frame $p(T)=0$ implies $a\,p(T)=0$ for any row $a$, not conversely. Seeds can hide more: $F_2=(x+1)(x^2-x-1)$ admits pure alternation. For affine counts subtract a fixed point or append a constant coordinate.

For invertible $T$ with $p(x)=\det(xI-T)$ in dimension $d$, the inverse law is $x^d p(1/x)/p(0)$. Reversing word coordinates conjugates that inverse; reversed data may refit another law or reveal noninvertibility. One reciprocal mode is not the inverse action. Golden's other forward mode is $-1/\phi$.

Status: proved for positive rests and finite linear frames; the first command checks integer charges $-3$ through $3$. The second proves the reflection and both rests in $q$, $x$ and $r$.

### Exact interpolation

The second command runs the [shared test](../../../tests/sheet_interpolation.rs). It clears denominators and checks the difference exactly. A polynomial in one variable of degree at most $d$ with $d+1$ distinct zeros vanishes identically. On a full grid this argument applies one variable at a time, each with its own degree bound. Radical identities use the root’s defining polynomial; branch and pole restrictions still apply. A variable exponent $x^a$ becomes a free variable once each geometric sum is multiplied by $x-1$.

```sh
cargo test --locked --offline --release --example identities family -- --nocapture &&
cargo test --locked --offline --test sheet_interpolation
```

## [Advance, undo or double a cubic clock step](../recurrences/steps.md#one-step-its-reverse-and-its-stride)

$$\begin{aligned}
T(u,v,w)&=(v,w,u-bv+aw), &\det T&=1,\\
T^{-1}(v,w,z)&=(z+bv-aw,v,w), &(a,b)&=(\operatorname{tr}T,\operatorname{tr}T^{-1}),\\
(\operatorname{tr}T^2,\operatorname{tr}T^{-2})&=(a^2-2b,b^2-2a).
\end{aligned}$$

Status: proved for every companion $L_{-a,b}$; replay checks nine clocks and their strides.

```sh
cargo test --locked --offline --release --features experimental --lib rank::clock::tests
```

## [Undo either tick using only forward switches](../recurrences/steps.md#what-can-forward-switches-undo)

For plastic $T(a,b,c)=(b,c,a+b)$ and padded golden $G(a,b,c)=(b,a+b,-c)$, read `TTGTGG` in time order:

$$D=G^2TGT^2,\qquad D^4=I.$$

Rotate the 24 letters to start with the tick to undo. The remaining 23 invert it on every signed triple. A switch $W$ carries an edge and its [opposite face](../recurrences/rulers.md#the-hankel-volume) as $(Ws,W^{-\mathsf T}f)$, preserving $s\cdot f$. Rebuilding the face from $Ws$ can reverse that sign.

Status: proved by conjugacy to a quarter turn. Exact search certifies the shortest nonempty return and all twelve spellings; the face replay compares carrying with restarting.

```sh
cargo test --locked --offline --example dimension_dial forward_switches
cargo test --locked --offline --features experimental --example atlas hankel_face
```

## [Separate a golden history from a plastic one](../recurrences/separation.md#when-one-law-can-read-through-another)

$$\begin{aligned}
(Ex)_j&=x_{j+1},\qquad G=E^2-E-1,\qquad F=E^3-E-1,\\
I&=(E-I)F-E^2G,\\
s=g+p,\quad Gg=Fp=0:&\qquad g=(E-I)Fs,\qquad p=-E^2Gs.
\end{aligned}$$

Status: proved for every sum of the two histories on the same clock; the replay reconstructs every five-word window over $\{-1,0,1\}$.

```sh
cargo test --locked --offline --features experimental --example frame_rulers any_five_words_reconstruct
```

## [Sum a plastic history from its boundaries](../recurrences/totals.md#sum-a-history-from-two-boundary-states)

$$\begin{aligned}
p_{j+3}&=p_{j+1}+p_j,\qquad n=r-l\ge0,\quad l,r,j\in\mathbb Z,\\
\sum_{k=0}^{n-1}p_{l+k}&=p_{r+4}-p_{l+4},\\
\sum_{k=0}^{n-1}(-1)^kp_{l+k}&=p_{l-3}-(-1)^np_{r-3}.
\end{aligned}$$

Status: proved on every finite interval, including the empty one; the replay compares both signs with direct sums for $0\le l\le r\le8$ on basis histories.

```sh
cargo test --locked --offline --features experimental --example frame_rulers balances_every_window
```

[All mathematical identities](README.md)
