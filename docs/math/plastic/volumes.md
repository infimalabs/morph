# Which volumes do integer plastic states realize?

Count integer plastic states up to ticks and sign. The number of distinct classes with a given volume is not the same as the number of volumes that occur at all.

## Which volumes occur

Because $\det C=-1$, [the coefficient map](modes.md#the-step-as-a-screw-about-the-growth-pole) makes integer states correspond one to one with $\mathbb Z[\rho]$. A tick multiplies $y$ by $\rho$, its inverse by $\rho^{-1}=\rho^2-1$, and $F(s)=-N(y(s))$. Three facts about $\mathbb Z[\rho]$ turn volumes into arithmetic. It is the whole ring of integers of $\mathbb Q(\rho)$, because the discriminant $-23$ is squarefree. Its ideals are all principal: every ideal class contains an ideal of norm at most the Minkowski bound $\tfrac4\pi\cdot\tfrac{3!}{3^3}\sqrt{23}\approx1.36$, hence of norm 1. Its units are $\pm\rho^k$ ([generator proof](../../proofs/frame/laws.md#what-changes-when-both-super-ratios-face-forward)). So two states of volume $\pm n$ differ by ticks and a sign exactly when their $y$ generate the same ideal, and the classes of such states correspond to the ideals of norm $n$.

Ideals are counted prime by prime from the roots of $x^3-x-1$ modulo $p$. Three roots give three prime ideals of norm $p$; one root gives one of norm $p$ and one of norm $p^2$; no root leaves $p$ inert, of norm $p^3$. At 23, the one prime dividing the discriminant, [the factorization $(X-3)(X-10)^2$](counters.md#two-readings-tell-whether-the-split-needs-fractions) gives $23=P^2Q$ with both of norm 23. Thus:

- Volume $\pm1$ is one class: every such state is $\pm T^k(1,0,0)$.
- An inert prime $2,3,13,29,31,\dots$ divides a volume only to a multiple of three, $v_p(F)=3\min_iv_p(s_i)$. Volumes 2, 3 and 13 never occur, and $(2,0,0)$ has volume $-8$.
- Volumes 5, 7, 11, 17 and 19 are one class each; 23 has two. The root $r$ at which $y\equiv0$ modulo 23 tells them apart, and ticks keep it because $\rho\equiv r$ is invertible mod 23. Perrin's $(3,0,2)$, whose $y=3\rho^2-1$ is the divisor of [the exact split](modes.md#growth-and-spiral-in-plastic-number-coordinates), vanishes at the double root 10; $(2,2,1)$ vanishes at the simple root 3.
- Volume 25 has two classes, the square of the prime of norm 5 and the prime of norm 25. The first prime with three roots is 59 (roots 4, 13 and 42), the smallest volume with three classes.

**Which class at 23 comes from a unit history?** The [gradient decoder](../recurrences/rulers.md#three-inputs-inside-the-split-six) gives the two classes different meanings. Write $S=T^{-\top}$ and swap the last two coordinates by $B(u,v,w)=(u,w,v)$. Then $BS^{-1}=TB$, so the dual volume $G(f)=\det[f,Sf,S^2f]$ equals $F(Bf)$: reversing the three columns cancels the sign of the swap. At $G=23$ this gives exactly two orbits under $S$, represented by the negatives of the two swapped states above.

| Dual reading $f$ | $\nabla G(f)$ | Histories of volume $\pm1$ |
| --- | --- | --- |
| $(-3,-2,0)$ | $(-23,0,0)$ | $\pm(1,0,0)$ |
| $(-2,-1,-2)$ | $(-25,17,-18)$ | $\pm(-25,17,-18)/23$ |

Only the Perrin orbit lifts to integer histories. In the swapped coordinates the cofactor-to-gradient map is $3I+2T=T\,p'(T)$ for $p(X)=X^3-X-1$. Up to a tick it multiplies by Perrin's $3\rho^2-1$, the factor at the double root. Waiting cannot clear the other denominator: both the tick and its inverse are integral.

Use the [growth and spiral coordinates](modes.md#the-step-as-a-screw-about-the-growth-pole) for the count below.

**How many classes there are on average.** Take $y>0$ to fix the sign, and write $u=y\lvert z\rvert^2=\lvert F\rvert$, $t=\ln y$ and $z=\lvert z\rvert e^{i\vartheta}$. Since $dy=y\,dt$ and $\lvert z\rvert\,d\lvert z\rvert=du/(2y)$ at fixed $y$, the volume element is $dy\,d^2z=\tfrac12\,dt\,du\,d\vartheta$. A tick adds $\ln\rho$ to $t$, keeps $u$ and turns $\vartheta$. So the bounded cone $u^{1/3}\le y<\rho\,u^{1/3}$, $0<u\le X$ meets each class exactly once and has volume $\tfrac12\cdot\ln\rho\cdot X\cdot2\pi$: one tick's stretch of every horn up to volume $X$. Integer states fill these coordinates with covolume $\sqrt{23}/2$, because $\det C=-1$ and $\mathbb Z[\rho]$ embeds with covolume $\sqrt{\lvert\mathrm{disc}\rvert}/2$. Lattice-point counting in the scaled cone gives
$$\#\{\text{classes with }0<\lvert F\rvert\le X\}=\frac{2\pi\ln\rho}{\sqrt{23}}\,X+o(X)\approx0.3684\,X,$$
the class number formula with class number one and regulator $\ln\rho$. The $\ln\rho$ is the clock's stretch per tick; the $2\pi$ is the full angular integral, not the per-tick turn. Summing the ideal counts gives 3675 classes up to volume 10000, against 3684.

**How often does an integer volume occur at all?** The $0.3684$ above counts *classes*, not occupied labels. A positive integer $n$ occurs as $\lvert F\rvert$ exactly when every inert prime has exponent divisible by three in $n$. This is sufficient as well as necessary: at each non-inert prime there is an ideal of norm $p$; at each inert prime there is one of norm $p^3$. Multiply their powers and take a generator. Through 60 there are **19 labels but 24 classes**; through 10,000, **2,312 labels but 3,675 classes**.

In fact the occupied labels have **natural density zero**. The irreducible cubic has nonsquare discriminant $-23$, so its splitting field has Galois group $S_3$. The inert primes correspond to the two 3-cycles; [Chebotarev's density theorem](https://math.mit.edu/classes/18.785/2021fa/LectureNotes28.pdf) gives them relative prime density $2/6$. In particular their reciprocal sum diverges. For any finite set $S$ of inert primes, omit just the integers with $v_p(n)=1$ for some $p\in S$. Modulo $p^2$ this discards $p-1$ classes, so by the Chinese remainder theorem the surviving fraction is exactly $\prod_{p\in S}(1-(p-1)/p^2)$. Every represented label survives, yet these upper bounds tend to zero. Thus the mean number of tick-and-sign classes **per occupied label** grows without bound: a count linear in $X$ divided by $o(X)$. This says nothing about the probability of a given history at a sensor.

**The same counts from one product.** Let $a_n$ be the coefficients of the [product that predicts root counts](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime), so $a_p=N_p-1$ with $N_p$ roots modulo $p$. Put $\chi(p)=\left(\frac p{23}\right)$; by quadratic reciprocity this is $\left(\frac{-23}p\right)$, which is $+1$ for three or no roots and $-1$ for one. The product is a Hecke eigenform with character $\chi$, so $a_{mn}=a_ma_n$ for coprime $m,n$ and $a_{p^{k+1}}=a_pa_{p^k}-\chi(p)a_{p^{k-1}}$, with $a_{23^k}=1$. Multiply each local factor of $\sum a_nn^{-s}$ by that of $\zeta(s)$:

- three roots ($a_p=2$, $\chi=1$): $(1-p^{-s})^{-3}$, whose coefficients $(k+1)(k+2)/2$ count ideals of norm $p^k$ built from three primes of norm $p$;
- one root ($a_p=0$, $\chi=-1$): $(1-p^{-s})^{-1}(1-p^{-2s})^{-1}$, primes of norm $p$ and $p^2$;
- no root ($a_p=-1$, $\chi=1$): $(1-p^{-s})^{-1}(1+p^{-s}+p^{-2s})^{-1}=(1-p^{-3s})^{-1}$, one prime of norm $p^3$;
- at 23: $(1-23^{-s})^{-2}$, the two primes of norm 23.

These are the local factors of the ideal-counting series $\zeta_K(s)$, so $\zeta_K=\zeta\cdot L$ for $\Re s>1$, with $L(s)=\sum a_nn^{-s}$. Hence **volume $n$ has $\sum_{d\mid n}a_d$ classes**: at 25, $1+a_5+a_{25}=1+0+1=2$; at 59, $1+a_{59}=3$. The cone count gives $\kappa X+o(X)$ classes up to $X$, where $\kappa=2\pi\ln\rho/\sqrt{23}$. Partial summation gives $(s-1)\zeta_K(s)\to\kappa$ as $s\to1^+$; dividing by $(s-1)\zeta(s)\to1$ yields $L(s)\to\kappa$.

**Why the ordinary sum works at 1.** Write $P(j)=j(3j-1)/2$. Euler's product expansion expresses $\sum_{n\le X}a_n$ as the sum of $(-1)^{j+k}$ over integer pairs with $1+P(j)+23P(k)\le X$. For each $k$, the allowed $j$ form an interval, so their alternating sum is $0$ or $\pm1$. Since $P(k)\ge k^2$, at most $1+2\lfloor\sqrt{(X-1)/23}\rfloor$ such intervals contribute for $X\ge1$. This $O(\sqrt X)$ bound gives convergence by partial summation for $\Re s>1/2$, locally uniformly there. In particular the ordinary series at $1$ equals its right-hand limit:
$$L(1)=\sum_{n\ge1}\frac{a_n}n=\frac{2\pi\ln\rho}{\sqrt{23}}\approx0.368409320716.$$
The clock's logarithmic growth per tick is the regulator $\ln\rho\approx0.281199574323$; the class density is that number **multiplied by** $2\pi/\sqrt{23}$. [LMFDB](https://www.lmfdb.org/ModularForm/GL2/Q/holomorphic/23/1/b/a/) lists the root of $x^3-x-1$ as the form's Stark unit. At $n=10000$ the ordinary partial sum is $0.368014020298$; weighting each term by $e^{-n/400}$ at the same cutoff gives a numerical check within $10^{-12}$ of $L(1)$.

**Twelve certified decimals without evaluating $\rho$.** Two errors matter: damping changes the infinite sum, and stopping drops its tail. Put $f(t)=\sum a_n e^{-nt}$, $D(t)=\sum a_n e^{-nt}/n$ and $c=4\pi^2/23$. The eta product gives $0<f(t)<e^{-t}$. Applying [eta inversion](https://dlmf.nist.gov/23.18#E5) to both factors gives $f(t)=(\sqrt c/t)f(c/t)$. Since $D'(t)=-f(t)$ and $D(0^+)=L(1)$ by ordinary convergence, substitution bounds the damping bias:
$$0<L(1)-D(t)=\sqrt c\int_{c/t}^\infty f(v)\,\frac{dv}{v}<\frac{t}{\sqrt c}\,e^{-c/t}.$$
For the tail, $|a_n|\le n$: each exponent in either pentagonal series has coefficient $0$ or $\pm1$, and there are at most $n$ pairs of exponents summing to $n-1$. With $q=e^{-t}=15/16$, the bias is below $1.4\cdot10^{-13}$ and the absolute tail after 512 terms is at most $q^{513}/(1-q)<6.7\cdot10^{-14}$.

The remaining finite sum is rational. In units of $10^{-18}$, start at $h=0$ and, for $n=512,\ldots,1$, replace $h$ by $\lfloor(15/16)(h+10^{18}a_n/n)\rfloor$. Round **down** even for negative terms. Each rounding loses less than one unit, discounted by $15/16$ at the next step, so the total loss is less than 16 units. The integer result is $368409320715692968$. Allowing for the signed tail, positive bias and roundoff puts $L(1)$ between **0.368409320715625968** and **0.368409320715899984**. Both endpoints round to **0.368409320716**; no floating-point agreement is needed.

The [volume-class check](../../../examples/frame_rulers/symmetry.rs) walks all $13^3$ states in $[-6,6]^3$. For every volume up to 60 its classes match the ideal count, and the vanishing roots separate distinct classes. Run `cargo run --features experimental --example frame_rulers -- --demix` for that comparison, the counts through 10,000 and the rational interval for $L(1)$.

## How tall is a moving plastic cell?

Move the flag $e_2,e_3,e_1$ by [one tick](../recurrences/steps.md#one-step-its-reverse-and-its-stride) $T(x,y,z)=(y,z,x+y)$, so after $n$ ticks the edges are $x=T^ne_2$, $y=T^ne_3$ and $z=T^ne_1$. Read three Euclidean heights:

- $h_1=|x|$;
- $h_2$, the distance from $y$ to the line of $x$;
- $h_3$, the distance from $z$ to the plane of $x,y$.

These are heights above the earlier spans. They are not stresses, and not the worst case over all spans.

**Gram law.** For any flag $v_1,\dots,v_d$, $h_k^2=G_k/G_{k-1}$, where $G_k$ is the Gram determinant of the first $k$ vectors and $G_0=1$. This is the [ruler recursion's ratio](../recurrences/rulers.md#does-a-unit-change-require-another-direction). Here:

- $G_1=A=|x|^2$.
- $G_2=|x\times y|^2$ by Lagrange's identity. Since $\det T=1$, the face normal moves by the dual step: $x\times y=T^{-\mathsf Tn}(e_2\times e_3)=T^{-\mathsf Tn}e_1$, so $G_2=B$, the squared length of the dual normal.
- $G_3=\det(x,y,z)^2=1$.

Hence
$$h_1^2=A,\qquad h_2^2=B/A,\qquad h_3^2=1/B.$$
Every tick ratio $A_{n+1}/A_n$ and $B_{n+1}/B_n$ is rational. The volume stays one and the edges never lose rank.

**Long run.** $T$ has the real eigenvalue $\rho$ and a complex pair of modulus $\rho^{-1/2}$, since their product is $\det T=1$. The cubic is irreducible, so no nonzero rational vector lies in an invariant line or plane. Thus $e_2$ has a growing component, and $A/\rho^{2n}$ tends to a positive constant. The dual $T^{-\mathsf T}$ has eigenvalues $\rho^{-1}$ and a pair of modulus $\rho^{1/2}$. On its expanding plane it is conjugate to $\rho^{1/2}$ times a rotation, so $B/\rho^n$ stays between two positive constants without needing to converge. Therefore $h_1$ grows like $\rho^n$, while $h_2$ and $h_3$ shrink like $\rho^{-n/2}$ with oscillating factors. Measured from tick 20 through 60: $A/\rho^{2n}$ stays within $10^{-3}$ of $0.563$, while $B/\rho^n$ keeps swinging between about $0.6$ and $1.7$.

**Which field measures them?** Three fields differ here.

- **Coordinates.** The coordinate field is $\mathbb Q$: every edge and normal stays integral.
- **Metric at one tick.** The instantaneous metric field is $\mathbb Q(h_1,h_2,h_3)=\mathbb Q(\sqrt A,\sqrt B)$, since $\sqrt{B/A}=\sqrt A\sqrt B/A$.
  - In general $h_k=\sqrt{G_kG_{k-1}}/G_{k-1}$. The classes of $G_kG_{k-1}$ in $\mathbb Q^\times/\mathbb Q^{\times2}$ generate the same group as $G_1,\dots,G_d$, and $G_d=\det^2$ is a square.
  - Its degree is $2^r$, where $r$ is the rank over $\mathbb F_2$ of the odd-exponent primes of $G_1,\dots,G_{d-1}$. Indeed, adjoin independent classes $c_1,\dots,c_r$ one at a time. Each automorphism fixes or negates a root of a rational, so the Galois group $(\mathbb Z/2)^{j}$ of $\mathbb Q(\sqrt{c_1},\dots,\sqrt{c_j})$ splits it into the eigenlines $\mathbb Q\sqrt{\prod_{i\in S}c_i}$. A further independent root lies on none of them, so each step doubles the degree.
  - At tick 2, $(A,B)=(2,3)$ gives degree four. At tick 5, $(9,5)$ gives degree two, with the same volume and rank. At tick 13, $(29^2,5^2)$ makes every height rational. Ticks 0 through 13 give degrees $1,2,4,4,4,2,2,2,4,4,4,4,2,1$.
- **Accumulated.** Adjoining every height seen so far never lowers the degree; by tick 13 it is $2^{10}$.

None of these fields meets the growth field $\mathbb Q(\rho)$ outside $\mathbb Q$: a cubic field has no quadratic subfield. The limiting ratio $\rho^2$ and the irrational heights live in different fields. The [height replay](../../../examples/frame_rulers/heights.rs) checks the volume, both Gram readings, the dual normal step and every square-class degree exactly. It reads the growth bands in binary64 for presentation only. Run `cargo test --locked --features experimental --example frame_rulers heights`.

[All recurrence and plastic-number proofs](../algebra.md).
