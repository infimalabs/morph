# Pumps and landings

[exact interpolation]: clocks.md#exact-interpolation

## [Take one Newton step toward a held rest](../pump.md#drive-the-state-price-entry-before-settling)

$$\begin{aligned}
q\in[-2,2],\ x\in\mathbb R:\quad m_F&=3x^2-q,\qquad m_R=x(3x+2q),\\
N_q(x)&=x-F_q(x)/m_F=(2x^3+1)/m_F &&(m_F\ne0),\\
m_F[N_q(x)-r]&=(x-r)^2(2x+r) &&(F_q(r)=0,\ m_F\ne0).
\end{aligned}$$

Status: proved off poles for every rest; [exact interpolation] decides both lines in $q$, $x$ and $r$; the replay checks tangency and a negative landing.

```sh
cargo run --locked --offline --release --features experimental --example atlas -- DIAL.ENTRY
```

## [Drive a mirror station or read the reciprocal tick](../pump.md#drive-supergolden-and-supersilver)

$$\begin{aligned}
D_q(x)&=x-R_q(x)/m_R=(2x^3+qx^2+1)/m_R &&(m_R\ne0),\\
C_q(z)&=1/N_q(1/z)=(3z-qz^3)/(2+z^3) &&(z\ne0,\ qz^2\ne3,\ z^3\ne-2),\\
(D_{-1}(1),D_{-2}(1))&=(2,-1), &(C_{-1}(1),C_{-2}(1))&=(4/3,5/3).
\end{aligned}$$

Status: proved where defined; [exact interpolation] decides both maps in $q$ and $x$ and evaluates the four values; the replay checks both orders from unity.

```sh
cargo run --locked --offline --release --features experimental --example pump_entry -- --mirror
```

## [Name an unknown native law from two resets](../pump.md#drive-supergolden-and-supersilver)

$$\begin{aligned}
k&=2x^3+1,\quad s=x^4+2x &&(x>0,\ 3x^2\ne q,\ 3x+2p\ne0),\\
\bigl(N_q(x)-D_p(x)\bigr)(3x^2-q)\,x(3x+2p)&=p(s+qx^2)+qk,\\
q\,(k_1x_2^2-k_2x_1^2)&=k_2s_1-k_1s_2 &&(\text{both resets collide},\ q\ne0),\\
\frac{k_1}{9x_1^4}\cdot\frac{-s_2}{9x_2^4}-\frac{k_2}{9x_2^4}\cdot\frac{-s_1}{9x_1^4}&=\frac{k_2s_1-k_1s_2}{81x_1^4x_2^4},\\
(x_1,x_2)=(2,3)&:\ q^*=379/67>2, &(1,2)&:\ (q^*,p^*)=(9/5,-9/8).
\end{aligned}$$

Status: proved for admissible resets; [exact interpolation] decides the first and third lines, reaches the second through an elimination identity in $x_1,x_2,p,q$, and evaluates both pairs; the replay checks all pairs from $\{1,\ldots,6\}$.

```sh
cargo run --locked --offline --release --features experimental --example pump_entry -- --family
```

## [Find a shared landing at known charge](../pump.md#can-the-next-reading-recover-a-missing-family-label)

$$\begin{aligned}
u&=x+1/x, & m_Fm_R&\ne0,\\
N_q(x)-D_q(x)&=\frac{qx^2[(u+1)^2+q-3]}{m_Fm_R},\\
q=3-(u+1)^2\ne0:\quad N_q(x)&=D_q(x)=\frac{x^2}{2x+1} &&(2x+1\ne0),\\
N_2(-1)&=D_2(-1)=-1,\qquad &N_0(x)&=D_0(x)\quad(x\ne0).
\end{aligned}$$

Status: proved off poles; [exact interpolation] decides the difference and both landings in $q$ and $x$; the replay contrasts a fixed and a moving collision with a shared refusal.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry shared_landing -- --nocapture
```

## [Balance two residuals at a repeated root](../pump.md#can-two-simple-laws-balance-at-a-repeated-root)

$$\begin{aligned}
H_q(x)&=\tfrac12(F_q(x)+R_q(x))=(x-1)[x^2+(1+q/2)x+1],\\
H_2(x)&=(x-1)(x+1)^2.
\end{aligned}$$

Status: proved for real $q$; [exact interpolation] decides both lines; the replay checks the double root and both sides.

```sh
cargo test --locked --offline --release --features experimental --example pump_swap residual_balance
```

## [Multiply two landings or keep their labels](../pump.md#when-do-the-two-pumps-cancel)

$$\begin{aligned}
(A,B)&=(N_q(x),D_q(1/x)),\quad P=AB &&\bigl(x(3x^2-q)(3+2qx)\ne0\bigr),\\
P-1&=\frac{2F_q(x)^2}{x(3x^2-q)(3+2qx)},\\
x=1:\quad(A,B)_{q=1}&=(3/2,4/5), &(A,B)_{q=-3/4}&=(4/5,3/2),\\
P_{q=1}&=P_{q=-3/4}=6/5, &q&=3-3/A\quad(x=1).
\end{aligned}$$

Status: proved off poles; [exact interpolation] decides $P-1$ in $q$ and $x$ and $q=3-3/A$ in $q$, and evaluates both swaps; the replay checks the swap and its aftermath.

```sh
cargo run --locked --offline --release --features experimental --example pump_entry -- --encounter
```

## [Return to the same reading in two moving ticks](../pump.md#can-opposite-families-return-a-moving-state-to-unity)

$$\begin{aligned}
a=(\sqrt{15}-1)/2,\ q=3-3/a:\qquad (N_q(1),D_q(a))&=(a,1),\\
4b^3-4b^2-b-2=0,\ b>1,\ q=3(1-b)/(2b-1):\qquad (D_q(1),N_q(b))&=(b,1).
\end{aligned}$$

Status: proved for both orders from unity; [exact interpolation] factors the cleared return errors by $w^2-15$ for $w=2a+1>0$ and by the displayed cubic for $b>1$; the replay repeats each order eight times.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry serial_returns -- --nocapture
```

## [List possible starts of a known tick](../pump.md#retain-history-or-give-up-undo)

$$\begin{aligned}
\{x:N_q(x)=y\}&=\{x:2x^3-3yx^2+1+qy=0,\ 3x^2\ne q\},\\
\{x:D_q(x)=y\}&=\{x:2x^3+(q-3y)x^2-2qyx+1=0,\ x(3x+2q)\ne0\}\quad(x,y\in\mathbb R),\\
\{x:D_{-1}(x)=2\}&=\{(5-\sqrt{33})/4,\ 1,\ (5+\sqrt{33})/4\}.
\end{aligned}$$

Status: proved for real landings; [exact interpolation] checks both cleared equations and factors the entire cubic modulo $w^2-33$; the branches at $q=-1,y=2$ carry $\sqrt{33}$ and avoid both poles since $\sqrt{33}>5$.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry three_starts -- --nocapture
```

## [Change the origin and scale of a held orbit](../pump.md#can-different-initial-conditions-make-the-two-paths-agree)

$$\begin{aligned}
h^3&=1-2q^3/27,\quad T(x)=-q/3+hx,\quad Q=q^2/(3h^2) &&(q\in[-2,2],\ h>0),\\
R_q(T(x))&=h^3F_Q(x), & D_q(T(x))&=T(N_Q(x))\quad(3x^2\ne Q).
\end{aligned}$$

$$\begin{aligned}
0<q\le6/\sqrt[3]{59}:\quad k&=(1-4q^3/27)^{-1/3}, &q'&=-kq,\quad B(z)=k(z+2q/3),\\
R_{q'}(B(z))&=k^3 R_q(z), &D_{q'}(B(z))&=B(D_q(z))\quad(z(3z+2q)\ne0).
\end{aligned}$$

Status: proved on both domains; [exact interpolation] checks both laws and ticks modulo the defining cubics of the positive scales $h,k$, including the pairing endpoint. The replay checks five integer charges and a reciprocal pair.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry prescaled_orbits -- --nocapture
```

## [Find the lock windows near zero charge](../../research/phase/pump/starts.md#where-do-the-windows-go-near-zero-charge)

$$\begin{aligned}
N_q(-2^{-1/3})&=0, & -1/q_n&=b_{n-2}(q_n)\quad(N_q(b_{m+1})=b_m,\ b_0=-2^{-1/3}),\\
q_{n-1}/q_n&\to3/2, & q_n(3/2)^n&\to9/(4K)\approx2.21075,\quad K=\lim(2/3)^m|b_m(0)|.
\end{aligned}$$

Status: proved for $n\ge2$, $0<q<3/\sqrt[3]4$, predecessors left of $-\sqrt{q/3}$; replay estimates the limit and checks $n=2,\ldots,12$.

```sh
cargo run --locked --offline --release --features experimental --example pump_entry -- --locks
```

[All mathematical identities](README.md)
