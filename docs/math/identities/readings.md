# Signals and forecasts

## [Keep a shunt read at one frequency, not its slope](../readouts.md#what-does-a-shunt-split-preserve)

$$\begin{aligned}
q&=f/f_0,\quad t=\rho^{-1},\quad t^2+t^3=1,\quad b>0,\\
b(q)&=\tan(q\arctan b),&H(b)&=b'(1)=(1+b^2)\arctan b,\\
M(b)&=I+bN,\quad N^2=0,&M(t^2b)M(t^3b)&=M(b),\\
H(t^2b)+H(t^3b)&<H(b).
\end{aligned}$$

Status: proved for all $b>0$ (normalized at $f_0$), shortest lossless open stubs, one plane; replay checks four masks.

```sh
cargo test --locked --offline --release --features experimental --lib reference_matrix_survives
```

## [Match a pulse read and its derivatives without matching parity](../plastic/modes.md#which-pulse-histories-agree-even-when-the-weight-is-detuned)

On one schedule let $Q$ count signed changes from $S=z^2+z^3$ to $L=z+z^5$. Put $D=1-S$, $t=1/\rho$.

$$
\Delta=(L-S)Q=z(1-z)D Q,\qquad
\Delta^{(j)}(t)=0\ (0\le j<m)\ \Longleftrightarrow\ D^{m-1}\mid Q,\qquad
\Delta(-1)=-2Q(-1).
$$

For $Q\ne0$ the minimum span is $3(m-1)$ ticks by degree, attained by $D^{m-1}$ with contrast $-2$.

For nonzero integer $P=D^\nu B$, $D\nmid B$, [`factor_order`](../../../src/polynomial.rs) returns $(\nu,B)$ or `ArithmeticLimit` on `i128` overflow. The [first difference](../recurrences/register.md#how-many-local-weighting-reads-agree) satisfies

$$\begin{aligned}
P^{(j)}(t)&=0 &&(0\le j<\nu),\\
\frac{P^{(\nu)}(t)}{\nu!}&=D'(t)^\nu B(t)\ne0 .
\end{aligned}$$

Order zero means unequal values; identical tapes have no finite order.

At [fixed contrast](../recurrences/register.md#can-more-time-buy-fewer-than-25-launches) $\Delta(-1)=-2$, four reads require **at least 25 changed launches**, however long we wait. Folding modulo $z^3+1$ preserves parity and the sixth-turn plane without raising cost. At 25 only even rotations of $7-6z-12z^2$ survive. $D^3$ works; its fold does not.

The [minimal linear register](../recurrences/register.md#the-least-linear-state-for-those-reads) has reversible tick $T$; dropping a derivative loses information.

$$\begin{aligned}
P&\longmapsto P\bmod D^m,\qquad \mathrm{rank}_{\mathbb Q}=3m,\qquad T(P)=zP\bmod D^m,\\
\big[\mathbb Z[t]^m:\operatorname{im}(P\mapsto (P^{(j)}(t)/j!)_{j=0}^{m-1})\big]
&=23^{m(m-1)/2}.
\end{aligned}$$

For [distinct minimal polynomials](../recurrences/register.md#can-two-individually-legal-reads-describe-one-integer-tape) the joint rational kernel is $(f^mh^n)$; for conjugates it is $(f^{\max(m,n)})$. Golden $f=x^2-x-1$ and supersilver $h=(x-1)f-2$ residues $A,B$ lift together iff $B\bmod f\equiv A\pmod2$ coefficientwise. The index is 4, or 16 with the golden value/slope **remainder**. Golden/plastic values have index 1.

Status: proved for integer tapes, $m,n\ge1$; replay checks orders 1 and 2, minima at $m=2,4$ and the joint indices.

```sh
cargo test --locked --offline --release --features experimental --example joining_return -- first_differing_read launch_cost::report --nocapture &&
cargo run --locked --offline --release --features experimental --example atlas -- LOCAL.REWRITE
```

## [Tell whether an exact fragment identifies a forecast](../../atlas/sense.md#sensefiber--is-the-reading-enough-to-decide)

For integer states, consistent same-tick reads $Ax=b$ in compatible units and $x'=Tx+c$ (rational coefficients and row $q$), the reads determine $qx'$ iff
$$qT\,\ker_{\mathbb Z} A=0.$$
Subtract two solutions or add any integer kernel vector. Clearing denominators gives $qT\in\operatorname{row}_{\mathbb Q}A$. Append a proposed row to test sufficiency for any compatible reply. Full recovery is unnecessary.

For $(x',y')=(x+1,2y)$, $x$ settles $x'$ but not $y'$. An echo $2x$ fails; $x+2y$ works iff its difference from $x$ is even. The linear law $(z-1)(z-2)$ is not a station law. Changing to $y'=2y+1$ defeats even the unique forecast.

Status: proved for such affine models; replay includes incompatible reads and a changed target.

```sh
cargo run --locked --offline --release --features experimental --example stream_closure -- --fragments
```

## [Recover an oriented phase; combine its real harmonics](../readouts.md#oriented-harmonic-versus-summed-moments)

$$\begin{aligned}
g_n&=z^n,\quad |z|=1, &z&=g_5^3/g_7^2,\\
D_n(z)&=z^n+z^{-n}=D_n(1/z), &D_{n+1}&=D_1D_n-D_{n-1}.
\end{aligned}$$

Status: proved for every held unit gain with compatible oriented samples; the replay recovers a turn and its reverse at $20^\circ$ despite equal scalar readings.

```sh
cargo run --locked --offline --features experimental --example atlas -- HARM.READ
```

## [Find the standing modes missed by several pickups](../ladder/observation.md#standing-modes-on-a-uniform-open-path)

Let $A$ be the adjacency matrix of a uniform open path on $N$ sites, and let $P$ read the amplitudes at the one-based sites in $I$. For hopping $J\ne0$ and $g=\gcd(N+1,\{i:i\in I\})$,

$$\begin{aligned}
v_j(i)&=\sin\!\frac{\pi i j}{N+1}, & Pv_j=0 &\iff (N+1)\mid gj,\\
\bigcap_{t\in\mathbb R}\ker(Pe^{-itJA})&=\operatorname{span}\{v_{k(N+1)/g}:1\le k<g\}, &\dim &=g-1 .
\end{aligned}$$

Adding a pickup at $h$ replaces $g$ by $\gcd(g,h)$. On eight sites, pickup 3 misses modes 3 and 6. Adding 6 still misses both; adding 4 resolves both. This is all-time invisibility, not single-sample identification. Detuning can change the eigenvectors.

Status: proved for every uniform open path with the stated hopping; the replay checks every pickup mask through eight sites.

```sh
cargo test --locked --offline --features experimental --lib hidden_path_modes_match_all_pickup_masks
```

## [Read a qubit through one fixed binary port](../readouts.md#how-much-can-one-binary-port-distinguish)

$$\begin{aligned}
E&=\tfrac12(sI+d\cdot\sigma), & p(r)&=\tfrac12(s+d\cdot r),\\
(d\cdot\sigma)^2&=\|d\|^2 I, & (p_{\max}-p_{\min})^2&=\|d\|^2,\\
E\mapsto I-E &: (s,d)\mapsto(2-s,-d), & 0\le E\le I &\iff \|d\|\le\min(s,2-s).
\end{aligned}$$

The [dark junction](../../research/phase/dark-junction.md#operators-and-ideal-controls) derives the logical effect $E=V^\dagger U^\dagger MUV$ and shows why detuning the tip removes the shared arm eigenvalues. Contrast alone does not decide whether a reference stays entangled.

Status: proved for every fixed binary qubit effect; the replay checks contrast bounds and shared-sum feasibility, not junction dynamics.

```sh
cargo test --locked --offline --features experimental --lib experimental::binary_port::
```

[All mathematical identities](README.md)
