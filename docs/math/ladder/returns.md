# Which backward three-arm stars return?

Start with [the negative arm and E's six returning laws](trees.md#what-does-a-negative-arm-length-give). A return means that the normalized backward law is a product of cyclotomic polynomials, not that every state of a realization repeats. The [classification](#which-returns-fill-the-degree) counts root orders with their multiplicities; it applies to every positive triple, including zero-law and unit-parameter exceptions.

## Why those six, and are they Fibonacci?

**Four follow from cotangent identities, and the last two are sporadic.** Every star $T(a,b,c)$ runs backward by the same leaf recursion. Put $[n]=1+x+\dots+x^{n-1}$ and $r(n)=[n-1]/[n]$, with arms of $p_1=a+1$ and $p_2=b+1$ nodes counting the hub. A star's law is $\prod[p_i]\,\bigl((1+x)-x\sum r(p_i)\bigr)$. At long arm $-(p+1)$ the third arm counts $-p$ nodes, and $x\,r(-p)=[p+1]/[p]=(1+x)-x\,r(p)$. So the backward law is, up to sign and a power of $x$,

$$[p_1][p_2][p+1]+x\bigl([p_1-1][p_2]+[p_1][p_2-1]\bigr)[p]-(1+x)[p_1][p_2][p],$$

and outside the cyclotomic brackets its roots solve $r(p_1)+r(p_2)=r(p)$. On the circle put $x=e^{2it}$. Then $r(n)=e^{-it}(\cos t-\sin t\cot nt)$, and the balance reads

$$\cot p_1t+\cot p_2t=\cot t+\cot pt.$$

Here a **return** means the law factors entirely into cyclotomic polynomials. This certifies periodic eigenvalues. A repeated factor means a Jordan shear: [the period and depth](#which-returns-turn-and-how-fast-do-the-others-drift) of every return say which laps turn and how fast the others drift. For E, $(p_1,p_2)=(2,3)$ and $p=m+1$. The following identities force returns by reducing the balance to equations whose solutions are rational multiples of $\pi$:

| When | The balance becomes |
| --- | --- |
| $p=p_1$ or $p=p_2$ | $\cot t=\cot p_2t$ or $\cot t=\cot p_1t$ |
| $p=p_1+p_2-1$ | $\sin((p_1+p_2)t)=0$ **or** $\cos((p_1-p_2)t)=\cos((p_1+p_2-2)t)$ |
| $p_1=2$, $p=2p_2$ | $\sin2p_2t=\sin2t$, since $\cot u-\cot2u=\csc2u$ |
| $p_1=2$, $p_2=2p$ | $\csc2t+\csc2pt=0$ |
| $p_1=p_2=2p$ | $\cos(p-1)t=0$, since $2\cot2u=\cot u-\tan u$ |
| $p_1=p_2=2$, any $p$ | $\cos(p-1)t=0$: the $D_n$ ladder never stretches |

In the second row, both cotangent sums have numerator $\sin((p_1+p_2)t)$. Away from poles, either this numerator vanishes or the denominators are equal; product-to-sum gives the cosine equality in the latter case. Neither branch can be dropped. At $(p_1,p_2,p)=(2,3,4)$ and $t=\pi/5$, both sums vanish without a pole, yet $\cos t\ne\cos 3t$. This is the primitive fifth root $x=e^{2\pi i/5}$ in the returning law.

For E the first three rows give $p=2,3$, $4$ and $6$, respectively, so $m=1,2,3,5$. For $T(1,b,\cdot)$ with $b\ge2$ the rows give $m\in\{1,b,b+1,2b+1\}$, plus $(b-1)/2$ for odd $b$. For example, $T(1,3,\cdot)$ returns at $m=1,3,4,7$ in the replay below, but the next sum $11$ stretches. At $b=1$ the last row applies instead: every backward $D$ rung in the range returns.

The replay checks every star with $1\le a\le b\le20$ through long arms $-3$ to $-81$. In that range exactly two returns fall outside the table, both on E: $m=8$ with law $\Phi_3\Phi_5\Phi_{12}$, and $m=13$ with law $\Phi_2\Phi_5\Phi_8\Phi_{18}$. It is the **exception to the table**, not the index, that distinguishes E: $T(1,8,\cdot)$ also returns at $m=8$, by the first row. [The next section](#which-vanishing-sums-make-a-backward-star-return) extends completeness to every long arm for these short arms, and [the degree count](#which-returns-fill-the-degree) to all $a$ and $b$. **Verdict:** the six E indices agree with the Fibonacci numbers through 13, but the identities predict four of them without a Fibonacci recursion, the other two remain unexplained by the table, and the next Fibonacci index $21$ stretches. Replay `cargo test --locked --offline --features experimental --example pump_entry every_star_run_backward`. For $a\le b\le8$ it checks the closed law against the leaf recursion from arms 1 and 0. Over the full range it tests every candidate $\Phi_m$ of degree at most $120$: a nonzero polynomial remainder mod 2 rules out divisibility; every survivor is divided out over the integers, with multiplicity.

[The comb of turn angles](trees.md#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung) gives one picture for all six, the two sporadic ones included: a return is a reversed stretch of the comb that holds a whole level.

## Which vanishing sums make a backward star return?

**Antipodal pairs cancel at every root of every table return and every unit-arm return; E's two sporadic returns are the only returns that need regular triangles.** Put $A=x^{p_1}-1$, $B=x^{p_2}-1$, $C=x^p-1$ and $X=x-1$. Since $x(x^{n-1}-1)=(x^n-1)-X$, multiplying the law above by $X^3$ gives $AB(C+X)-CX(A+B)$. Where $A,B,C,X\ne0$, the law therefore vanishes exactly when

$$\frac1A+\frac1B=\frac1X+\frac1C,$$

which is the cotangent balance, since $1/(e^{2int}-1)=-\tfrac12-\tfrac i2\cot nt$. Expanded, $-X^3$ times the law is

$$P=x^{p_1+p+1}+x^{p_2+p+1}-x^{p_1+p_2+p}-x^{p_1+p_2+1}+2x^{p_1+p_2}-2x^{p+1}+x^p+x-x^{p_1}-x^{p_2}.$$

Counting each coefficient $2$ as two terms, $P$ is a sum of twelve monomials with coefficients $\pm1$; coinciding exponents only merge or cancel terms. At a root of unity $\zeta$ of the law, $P(\zeta)=0$ is thus a vanishing sum of at most twelve roots of unity $\pm\zeta^e$. Swapping the pairs $\{p_1,p_2\}$ and $\{1,p\}$ negates $P$.

The shortest vanishing sum is an antipodal pair $w+(-w)$. At $\zeta_m=e^{2\pi i/m}$, write each of the twelve terms as a power of $e^{i\pi/m}$ and cancel every antipodal pair. Every cyclotomic factor of every returning law cancels completely this way except two, both on E. Each leaves regular triangles $1+\omega+\omega^2=0$ with $\omega=e^{2\pi i/3}$, the next shortest vanishing sum and [Mann's](https://www.cambridge.org/core/journals/mathematika/article/on-linear-relations-between-roots-of-unity/346C7FE8D77A7D987662F7310265271D) primitive sum of order 3:

- **$m=8$**, law $\Phi_3\Phi_5\Phi_{12}$: at $\zeta_{12}$ no pair cancels. The twelve terms are $1,\omega,\omega^2$ and $e^{i\pi/6}$ times these, each twice: four triangles.
- **$m=13$**, law $\Phi_2\Phi_5\Phi_8\Phi_{18}$: at $\zeta_{18}$ three pairs cancel, and the rest is $1+\omega+\omega^2$ plus $e^{5i\pi/9}(1+\omega+\omega^2)$: two triangles.

Their other factors cancel in pairs.

**Why every other return cancels in pairs.** By [the degree count](#which-returns-fill-the-degree), every other return is a table row or has a unit short arm. Along each such family $P$ is a sign times binomials, identically in the free parameters:

| Family | $P$ |
| --- | --- |
| $p=p_1$ | $(x-x^{p_2})(x^{p_1}-1)^2$ |
| $p=p_1+p_2-1$ | $(x^{p_1+p_2}-1)(x^{p_1}-x)(1-x^{p_2-1})$ |
| $p_1=2$, $p=2p_2$ | $(1-x)(x^{p_2}-1)(x^{p_2+1}+1)(x^{p_2}-x)$ |
| $p_1=2$, $p_2=2p$ | $(1-x)(x^p-1)(x^{p+1}-1)(x^p+x)$ |
| $p_1=p_2=2p$ | $-(x+x^p)(x^p-1)^3(x^p+1)$ |
| $p_1=p_2=2$ | $-(x^p+x)(x-1)^3(x+1)$ |
| $p_1=1$ | $(x^p-x^{p_2})(x-1)^2$ |

A root of the law zeroes one binomial $x^a\mp x^b$, so $\zeta^{a-b}=\pm1$. Read every exponent as an affine form in the free parameters. Two of the twelve terms whose forms differ by $k(a-b)$ then differ in value by $(\pm1)^k$. Group the terms by their forms modulo $a-b$. For every binomial with a root other than $\pm1$, each group's count, signed and weighted by $(\pm1)^k$, is zero as a formal identity, so at every parameter each term meets its negative. At $x=\pm1$ every term is $\pm1$, and a vanishing sum of signs pairs off. Swapping the short arms preserves $P$. Replay `cargo test --locked --offline --features experimental --example pump_entry star_pairs`. It rebuilds each family's terms from the balance and multiplies out the binomials exactly. It checks every group count, and confirms that the six rows, with short arms sorted, are exactly the table's triples for short arms through 30 and long arms through 60.

**For short arms through 20 nodes, the list holds at every long arm.** Write $P=x(x^{p-1}U-U^*)$, where $U=-x^{p_1+p_2}+x^{p_1+1}+x^{p_2+1}-2x+1$ and $U^*(x)=x^{p_1+p_2}U(1/x)$. At $(p_1,p_2)=(2,2)$ the table's last row applies. For every other pair $2\le p_1\le p_2\le21$, the replay chooses a dyadic disk $x=z+rw$ with $|z|-r>1$. In $U(z+rw)$ the linear term dominates the constant and higher terms on $|w|=1$, so exactly one zero lies inside. On the same boundary it proves $|x^{p-1}U|>|U^*|$ from a finite onset onward. Rouché then puts an off-circle zero of the law inside the disk. For $p$ from 81 up to that onset, Graeffe's root squaring refutes each law exactly. Squaring the roots of a cyclotomic product of degree $d$ reaches a fixed point within $\lceil\log_2 2d^2\rceil+1$ steps: orders have 2-part at most $2d^2$, and squaring permutes the primitive roots of each odd order. A fixed point over the integers stays one mod $2^{61}-1$, and none of these intermediate laws reaches one there.

**Fixed-pair bounds do not reach every short arm.** For one fixed pair, Theorem 2.1 of [Gross, Hironaka and McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf), which rests on Mann's theorem, bounds the order of every root of unity of $x^{p-1}U-U^*$ by $420(p_1+p_2)$ unless $U=\pm x^iU^*$. Here $U$ and $U^*$ have at most ten monomials between them, and the primes up to ten multiply to $210$. That bound and the Rouché threshold both grow with $p_1+p_2$, while the table's families let all three parameters grow together, so neither yields a degree count for all $p_1$, $p_2$ and $p$. **Verdict:** the balance is a vanishing sum of at most twelve roots of unity, and E's sporadic returns are its only triangle sums at any parameters. [The degree count](#which-returns-fill-the-degree) proves completeness for all short arms by other means.

Replay `cargo test --locked --offline --features experimental --example pump_entry every_star`. Durand–Kerner only suggests disk centers. The certificate uses integer arithmetic in units of $2^{-30}$. In a Horner step multiplying by $z+rw$, the constant and linear coefficients become $zc$ and $z\ell+rc$ before adding the next constant. A bound $T$ on the remaining tail becomes $(|z|+r)T+r|\ell|$. Integer square roots and outward bounds include the rounding of both coefficients. This gives a lower bound on $|U|$ and an independent upper bound on $|U^*|$; repeated multiplication by the lower bound on $|z|-r$, rounded down, certifies the onset without a logarithm.

### Unit parameters and why a finite list exists

The positive-parameter problem includes cases with no short arm beyond the hub. If $p_1=1$, substituting $A=X$ in the cleared law gives $(x^{p_2}-x^p)/(x-1)$. For $p_2\ne p$ it normalizes to $[|p_2-p|]$, a product of cyclotomics (the empty product for difference one). For $p_2=p$ it is **zero**, not a return. Interchange the short arms for $p_2=1$. If instead $p=1$ and both $p_i>1$, the two terms containing $[p_1][p_2]$ cancel in the bracket formula. What remains after removing $x$ is $[p_1-1][p_2]+[p_1][p_2-1]$, with leading coefficient 2. No product of monic cyclotomics equals it; normalization removes a sign and a monomial, not an integer content.

**Why a finite family list is possible.** Here is a uniform reduction, distinct from increasing the short-arm cutoff. Regard the ten terms of $P$ as a Laurent polynomial in four variables, specialized along the integer vector $v=(1,p_1,p_2,p)$. On a rational linear subspace of these directions use an integer basis of its lattice. First merge coincident monomials, and branch onto the finitely many hyperplanes where two *remaining* exponents specialize equally. On the rest, remove all factors $\Phi_k(Y^u)$ in primitive lattice directions $u$ (ordinary Laurent polynomial factorization). Their specializations contribute only roots of unity, except on $u\cdot v=0$, which is a separate lower-dimensional branch: there the factor is a scalar, possibly zero. A zero polynomial is never a return. A remaining monomial gives a whole family only for coefficient $\pm1$.

Suppose the remaining polynomial $G$ has $s\ge2$ terms. Write their specialized exponents as $e_i$, of width $W=\max e_i-\min e_i>0$. Again branch separately on exponent collisions in $G$. Each nonzero root has multiplicity at most $s-1$: the first $s$ Euler derivatives $(x\,d/dx)^j$ at a root of higher multiplicity would give a nonsingular Vandermonde system on the distinct $e_i$ with a nonzero kernel vector. For each torsion root, partition the terms into minimal rational vanishing sums. By Mann, its order divides $M g$, where $M$ is the product of primes through $s$ and $g$ is the gcd of all *within-block* differences $e_i-e_j$. There are at most $B_s$ partitions (the Bell number), and at most $Mg$ distinct roots per partition. To fill degree $W$ some partition must therefore have $W/g\le (s-1)MB_s$.

For that partition the within-block **exponent vectors** must span at least two directions. If they were parallel to a primitive $u$, collect the terms by cosets of $\mathbb Zu$. Each coset coefficient, a Laurent polynomial in $Y^u$, would vanish at the same root of unity. Its minimal cyclotomic polynomial would divide every coefficient and hence $G$, contrary to removing those factors. Choose two independent vector differences $d_1,d_2$. Both $h_i=(d_i\cdot v)/g$ are nonzero integers of absolute value at most $(s-1)MB_s$. Then $(h_2d_1-h_1d_2)\cdot v=0$. This gives a **finite list of proper rational hyperplanes**, specified by the support and a bound independent of the arms. Recurse on each, specializing the original polynomial so no factor or scalar is lost. Rank decreases at each branch. Intersecting the resulting cyclotomic subspaces with $v_1=1$ gives affine families and isolated triples, excluding the exceptional subspaces handled separately. This proves termination **in principle**, without an explicit list. [The degree count](#which-returns-fill-the-degree) runs a sharper form of the same recursion to completion, with gcds of exponent forms in place of Mann's bound.

### Which roots prime to the arms can a return use?

**Cleared, the law compares two binomial triples with one sum.** Since $X+C+XC=x^{p+1}-1$ and $A+B+AB=x^{p_1+p_2}-1$, the cleared law $AB(C+X)-CX(A+B)$ equals $AB(x^{p+1}-1)-CX(x^{p_1+p_2}-1)$, that is,

$$(x^{p_1}-1)(x^{p_2}-1)(x^{p+1}-1)-(x-1)(x^p-1)(x^{p_1+p_2}-1).$$

Both triples $\{p_1,p_2,p+1\}$ and $\{1,p,p_1+p_2\}$ sum to $p_1+p_2+p+1$. With $x=e^{2i\theta}$ each factor is $x^n-1=2ie^{in\theta}\sin n\theta$, and the equal sums make the phases agree. Away from $x=1$ the law therefore vanishes on the circle exactly where

$$\sin p_1\theta\,\sin p_2\theta\,\sin(p+1)\theta=\sin\theta\,\sin p\theta\,\sin(p_1+p_2)\theta.$$

Put $U_1,U_2,U_3=p_1\theta/\pi,\ p_2\theta/\pi,\ (p+1)\theta/\pi$ and $V_1,V_2,V_3=-\theta/\pi,\ -p\theta/\pi,\ 1-(p_1+p_2)\theta/\pi$. The two negated sines cancel in sign, so this is $\prod\sin\pi U_i=\prod\sin\pi V_i$ with $\sum U_i+\sum V_i=1$. That is equation (2) of [Poonen and Rubinstein](https://arxiv.org/abs/math/9508209), the trigonometric Ceva condition for three diagonals of a regular polygon to meet. A root of unity of the law is a rational solution of it, and their reduction to vanishing sums of twelve roots of unity matches the twelve-term sum above. Their Theorem 4 lists only **positive** solutions: a two-parameter trivial family, four one-parameter families and 65 sporadic solutions. E's return at $m=8$ is not among them. At $\theta=\pi/12$ the six values are $2,3,10,-1,-9,7$ twelfths. A positive solution with the same six sine magnitudes takes each value from $\{a,1-a\}$ for the corresponding twelfth $a$ modulo 1, so its sum is at least $(2+3+2+1+3+5)/12=4/3>1$. Their tables therefore do not finish this classification. Their method, run without the positivity filter, would.

**A root of order prime to the arms lies on a diagonal or zeroes both triples.** Let $\zeta$ have order $N\ge2$ with $\gcd(N,p_1p_2p)=1$. Then $\Phi_N$ divides the law if and only if $N$ divides one of

$$\gcd(p+1,\ p_1+p_2),\qquad \gcd(p_1-1,\ p_2-p),\qquad \gcd(p_1-p,\ p_2-1).$$

*Proof.* $\Phi_N$ is prime to $x-1$, so it divides the law exactly when every conjugate $\zeta^k$, $k\in G=(\mathbb Z/N)^\times$, is a root of the triple difference. By hypothesis only $x^{p+1}-1$ in the first triple and $x^{p_1+p_2}-1$ in the second can vanish there. If exactly one vanishes, the difference is a nonzero product. If both vanish, every conjugate is a root; this is the first gcd. If neither vanishes, the balance holds at every conjugate, and then $N\ge3$, since for $N=2$ the hypothesis makes $p+1$ and $p_1+p_2$ even. In cotangents, $\sum_r c(r)\cot(\pi kr/N)=0$ for every $k\in G$, where $c=\delta_{p_1}+\delta_{p_2}-\delta_1-\delta_p$ is a function on $G$. For an odd Dirichlet character $\chi$ modulo $N$, multiply by $\bar\chi(k)$, sum over $k$ and substitute $k\mapsto kr^{-1}$:

$$\hat c(\chi)\sum_{k\in G}\bar\chi(k)\cot\frac{\pi k}{N}=0,\qquad \hat c(\chi)=\sum_r c(r)\chi(r).$$

Summing $\cot\pi x=\frac1\pi\sum_n\frac1{x+n}$ symmetrically gives $\sum_{k\in G}\bar\chi(k)\cot(\pi k/N)=\frac{2N}{\pi}L(1,\bar\chi)$. If $\chi$ is induced from a primitive $\chi_f$, then $L(1,\bar\chi)=L(1,\bar\chi_f)\prod_{\ell\mid N,\ \ell\nmid f}(1-\bar\chi_f(\ell)/\ell)$. This is nonzero by Dirichlet's theorem and $\lvert 1-\bar\chi_f(\ell)/\ell\rvert\ge1-1/\ell$. So $\hat c(\chi)=0$ for every odd $\chi$. The odd characters span the odd functions on $G$, so $c(-r)=c(r)$. For $N\ge3$ no unit is its own negative, so after cancelling residues common to $\{p_1,p_2\}$ and $\{1,p\}$, negation must preserve what remains of each. One common residue leaves a single $\delta_a-\delta_b$, which negation cannot fix. No common residue forces $p_2\equiv-p_1$ and $p\equiv-1$, which makes both factors vanish, a case already treated. So $\{p_1,p_2\}\equiv\{1,p\}$, the second or third gcd. Conversely, $\zeta^{p_1}=\zeta$ and $\zeta^{p_2}=\zeta^p$ give $\zeta^{p_1+p_2}=\zeta^{p+1}$, so the triples agree factor by factor. $\square$

This holds for every positive $p_1,p_2,p$; it is a proof, not a scan. Every cyclotomic factor whose order is prime to the arms is forced by the three gcds and by nothing else. **What remains** are orders sharing a prime with $p_1p_2p$. There a term such as $\cot(\pi kp_1/N)$ lives at the lower level $N/\gcd(p_1,N)$. The character sums then keep only characters whose conductor divides that level, and the surviving terms carry Euler factors of the $L$-values at different levels, which need not cancel term by term. E's sporadic factors are of this kind. The order of $\Phi_{12}$ at $(p_1,p_2,p)=(2,3,9)$ shares 2 with $p_1$ and 3 with $p_2$ and $p$; the order of $\Phi_{18}$ at $(2,3,14)$ shares 2 with $p_1$ and $p$ and 3 with $p_2$. Table families need such orders too. With $p_1=2$ and $p=2p_2$, a root of order $2p_2+2$ has $\zeta^{p_2}=-\zeta^{-1}$, and both triples become $-(\zeta^2-1)(\zeta^{-2}-1)$, so $\Phi_{2p_2+2}$ divides the law; its even order shares 2 with $p_1$. The next subsection classifies these orders as well, through four cotangents instead of characters.

The `every_star` replay checks the triple form against the bracket law for every parameter through 12. It then checks the theorem exactly at every order $N$ from 3 to 40, for every triple of unit residues. Divisibility by $\Phi_N$ depends only on the exponents modulo $N$, so each of those orders is checked for all parameters prime to it; the proof covers the rest.

### Which roots can a return use at all?

**At a root of unity the law is a sum of four cotangents.** Put $a,b,c,d=x^{p_1},x^{p_2},x,x^p$. The triple form is then the balance

$$(a-1)(b-1)(cd-1)=(c-1)(d-1)(ab-1).$$

If one coordinate is 1, one side vanishes, so a second coordinate is 1 as well. For a root of order $N\ge2$, where $c=x\ne1$, this means $N$ divides two of $p_1,p_2,p$. Otherwise divide by $(a-1)(b-1)(c-1)(d-1)$. Since $cd-1=(c-1)(d-1)+(c-1)+(d-1)$, the balance becomes $\frac1{a-1}+\frac1{b-1}=\frac1{c-1}+\frac1{d-1}$. Then $\frac1{e^{2\pi iy}-1}=-\frac12-\frac i2\cot\pi y$ turns it, at $x=e^{2\pi it}$, into

$$\cot\pi p_1t+\cot\pi p_2t+\cot\pi(-t)+\cot\pi(-pt)=0.$$

Every root order of every law is therefore the common denominator of a rational zero of a four-term cotangent sum, with no positivity condition. That is the part of the Ceva solution set missing from Poonen and Rubinstein's list, and with four terms it is small.

**Four cotangents.** Let $y_1,\dots,y_4$ be nonzero in $\mathbb Q/\mathbb Z$ with $\sum_i\cot\pi y_i=0$. Then one of three things holds. The $y_i$ split into two antipodal pairs $y,-y$. Or they are $y,\ y+\frac12,\ -2y,\ -2y$, since $\cot\pi y-\tan\pi y=2\cot2\pi y$. Or, as residues modulo their common denominator $n$, they form one of 36 **sporadic** quadruples: 4 at $n=12$, 8 at $n=18$, 4 at $n=24$ and 20 at $n=30$. Multiplying every residue by a unit modulo $n$ maps relations to relations. Under it the 36 form seven orbits, of sizes 4; 6 and 2; 4; and 8, 8 and 4, one per identity:

$$\cot\tfrac{\pi}{12}=2\cot\tfrac{\pi}{4}+\cot\tfrac{\pi}{6},$$

$$\cot\tfrac{\pi}{18}=\cot\tfrac{\pi}{9}+\cot\tfrac{2\pi}{9}+\cot\tfrac{\pi}{6},\qquad\cot\tfrac{\pi}{9}+\cot\tfrac{4\pi}{9}=\cot\tfrac{2\pi}{9}+\cot\tfrac{\pi}{6},$$

$$\cot\tfrac{\pi}{12}+\cot\tfrac{3\pi}{8}=\cot\tfrac{\pi}{8}+\cot\tfrac{\pi}{6},$$

$$\cot\tfrac{\pi}{30}=\cot\tfrac{\pi}{15}+\cot\tfrac{\pi}{10}+\cot\tfrac{\pi}{6},\qquad\cot\tfrac{\pi}{15}+\cot\tfrac{7\pi}{15}=\cot\tfrac{\pi}{10}+\cot\tfrac{\pi}{6},\qquad\cot\tfrac{\pi}{15}=\cot\tfrac{\pi}{10}+\cot\tfrac{4\pi}{15}+\cot\tfrac{3\pi}{10}.$$

*Proof, moving families.* Suppose a relation moves along a coset $y_i=\alpha_i+u_is$ with $u\in\mathbb Z^4$ nonzero. Then $F(s)=\sum_i\cot\pi(\alpha_i+u_is)$ vanishes identically in complex $s$. As $\operatorname{Im}s\to+\infty$, a term with $u_i\ne0$ tends to $-i\operatorname{sign}u_i$. So the constant terms, none or two, cancel and are antipodal, and the moving terms split evenly between the two signs of $u_i$. By the multiplication formula $\sum_{j<m}\cot\pi(z+j/m)=m\cot\pi mz$, a moving term is $\operatorname{sign}u_i/\lvert u_i\rvert$ times the sum of $\cot\pi(s+\beta)$ over a coset $C_i$ of the subgroup of order $\lvert u_i\rvert$ in $\mathbb R/\mathbb Z$. Cotangents with distinct poles modulo 1 are linearly independent. Hence the uniform probability measures $\nu_i$ on the $C_i$ balance: $\sum_{u_i>0}\nu_i=\sum_{u_i<0}\nu_i$. Equal measures of opposite sign are antipodal terms, which settles one moving term per side. With two per side, let $C_1$ have the largest order $U$. If a coset on the other side equals $C_1$, those two terms are antipodal and so are the other two. If not, each other-side coset meets $C_1$ in a proper subcoset of at most $U/2$ points, and together they must cover $C_1$. So they are its two halves, each of order $U/2$, putting mass $2/U$ on every point of $C_1$, and the second same-side measure is $\nu_1$ as well. Undoing the multiplication formula, that is the doubling $y,\ y+\frac12,\ -2y,\ -2y$.

*Proof, isolated relations.* Clearing denominators, the balance is the ten-monomial polynomial $P=-2ab+2cd-acd-bcd+abc+abd+a+b-c-d$. At a torsion point $t=(a,b,c,d)$ its terms form a vanishing sum of roots of unity, which splits into minimal vanishing subsums. By [Mann](https://www.cambridge.org/core/journals/mathematika/article/on-linear-relations-between-roots-of-unity/346C7FE8D77A7D987662F7310265271D), inside a minimal subsum of $k\le10$ terms every ratio has order dividing the product of the primes up to $k$, hence dividing 210. Let $\Lambda\subseteq\mathbb Z^4$ be spanned by the differences of exponent vectors within blocks. If $\Lambda$ has rank below 4, a positive-dimensional subtorus fixes every within-block ratio and scales each block sum by one factor. The point then lies on a moving family, settled above. If $\Lambda$ has rank 4 and $\mathbb Z^4/\Lambda$ has exponent $E$, then $t^{Ev}$ is a 210th root of unity for every $v\in\mathbb Z^4$, and every coordinate has order dividing $210E$. Of the 115,975 partitions of the ten monomials into blocks, 17,722 have no single-term block, since one term cannot vanish. Of those, 16,901 span rank 4. Their $E$, the ratio $d_4/d_3$ of the last two determinantal divisors, takes only the values 1, 2, 3, 4, 5, 6 and 8. Each $210E$ divides 1050, 1260 or 1680.

*Proof, census.* For each level $n=1050,1260,1680$, discard a quadruple only when its cotangents cannot sum to zero. Use the prime $P=4294760401$ and $z=3383838633^{25200/n}\bmod P$. The replay proves primality by trial division and checks that the first positive power of $z$ equal to one is the $n$th. Thus $\Phi_n(z)=0$ in $\mathbb F_P$: no factor of $x^n-1$ belonging to a proper divisor of $n$ can vanish at $z$. Send $\zeta=e^{2\pi i/n}$ to $z$. For $0<r<n$, the denominator of $(\zeta^r+1)/(\zeta^r-1)=-i\cot(\pi r/n)$ remains nonzero. Every true four-term zero therefore gives two opposite pair sums in $\mathbb F_P$, including when both sums are zero. The replay matches all such pairs. Reduction can introduce false positives; after removing pairs and doublings, exact division of the cleared numerator by $\Phi_n$ decides every survivor. The three levels, reduced to the quadruples' own denominators, give exactly the same 36 sporadic relations as levels 12, 18, 24 and 30: the seven orbits above.

**Root orders of the star law.** Take $y=(p_1t,p_2t,-t,-pt)$ together with the coordinate case. For every positive $p_1,p_2,p$ and every $N\ge2$, $\Phi_N$ divides the law exactly when one of these holds:

1. $N$ divides two of $p_1,p_2,p$.
2. $N$ divides $\gcd(p+1,\,p_1+p_2)$, $\gcd(p_1-1,\,p_2-p)$ or $\gcd(p_1-p,\,p_2-1)$: an antipodal pairing.
3. $N$ is even and $(p_1,p_2,p)$ is congruent modulo $N$ to $(2,\,2,\,\frac N2+1)$, $(2,\,\frac N2-1,\,-2)$ or $(\frac N2-1,\,2,\,-2)$: a doubling.
4. $N$ is 12, 18, 24 or 30, and the residues of $p_1,p_2,-1,-p$ modulo $N$ form a sporadic quadruple.

Each condition is a congruence modulo $N$, so it holds at one primitive $N$th root exactly when it holds at all of them. A doubling needs two equal entries, and matching them against the four coordinates leaves only the three congruences listed. Since $-t$ has order $N$, a sporadic quadruple sits at level $N$ itself. The second condition is the coprime theorem's, now without its hypothesis; the zero law $p_1=1$, $p_2=p$ meets it at every $N$. Doublings carry the table rows $p_1=p_2=2$ and $p_1=2$, $p=2p_2$. The sporadic quadruples $(2,3,3,11)$ at 12 and $(2,3,4,17)$ at 18 are E's factors $\Phi_{12}$ at $(2,3,9)$ and $\Phi_{18}$ at $(2,3,14)$.

Replay `cargo test --locked --offline --features experimental --example pump_entry four_cotangent` for the theorem. It rebuilds the ten monomials from the balance and recomputes the partitions and their exponents. It then runs the census at all seven levels and matches it against the seven orbits. The `every_star` replay checks the root-order law against exact division by $\Phi_N$ for every residue triple at every order $N$ from 2 to 30, which covers all parameters at those orders.

### Which returns fill the degree?

**With all three parameters at least 2, every return is a table row or one of E's $(2,3,9)$ and $(2,3,14)$.** With the unit cases this lists every positive triple. The law is zero exactly when $\{p_1,p_2\}=\{1,p\}$, and zero is not a return. Otherwise a unit short arm always returns, and $p=1$ with $p_1,p_2\ge2$ never does. With all parameters at least 2, the returns are the six table rows, with the short arms in either order, and $(2,3,9)$, $(2,3,14)$, $(3,2,9)$ and $(3,2,14)$. The root orders alone do not decide this, because factors repeat: at $(4,4,2)$ the law is $\Phi_2^4\Phi_4$, and at $(3,4,3)$ it is $\Phi_3^3$. The proof bounds these multiplicities.

*Deficit.* Let $D$ be the triple form divided by $x$. It has degree $s-1$, where $s=p_1+p_2+p$, and it is $(x-1)^3$ times the law, whose value at $x=1$ is $p\bigl((p_1-1)(p_2-1)-1\bigr)+p_1p_2>0$. At a root of unity $\zeta\ne1$ let $k_1$ count the exponents $p_1,p_2,p+1$ with $\zeta^e=1$, and $k_2$ the exponents $p,p_1+p_2$. The two triples vanish there to orders $k_1$ and $k_2$. So $\zeta$ has multiplicity exactly $\min(k_1,k_2)$ in $D$ when these differ, and at least $k_1$ when they agree; any surplus is **excess**. Over all $\zeta\ne1$, $k_2$ sums to $s-2$, and the shared multiplicities fall short of that by the **deficit**

$$\Delta=\sum_{\zeta\ne1}(k_2-k_1)^+=s-g_1-g_2-g_{12}-G_1+\gcd(p_1,p_2,p)+c.$$

This counts $\mu_p\setminus(\mu_{p_1}\cup\mu_{p_2})$ and $\mu_{p_1+p_2}\setminus(\mu_{p_1}\cup\mu_{p+1})$ by inclusion–exclusion, with $g_1=\gcd(p_1,p)$, $g_2=\gcd(p_2,p)$, $g_{12}=\gcd(p_1,p_2)$, $c=\gcd(p_1,p_2,p+1)$ and $G_1=\gcd(p+1,p_1+p_2)$. The law has degree $s-4$, so it **returns exactly when the excess totals $\Delta-2$**.

*Where excess lives.* Assume all parameters are at least 2 and the triple is on no table row. Put $x=\zeta e^u$, and let $N$ be the order of $\zeta$. Since $D$ has rational coefficients, every condition below holds at all primitive $N$th roots at once.

**Shared roots**, $k_1=k_2=2$, are the $\gcd(p_1,p_2,p)-1$ roots $\zeta\ne1$ with $\zeta^{p_1}=\zeta^{p_2}=\zeta^p=1$. The triples begin $p_1p_2(\zeta-1)u^2$ and $p(p_1+p_2)(\zeta-1)u^2$, so excess needs the **quadric** $p_1p_2=p(p_1+p_2)$. On it the next coefficient is $p_1p_2p(\zeta+1)/2$, so each shared root other than $-1$ has excess exactly one.

**Single roots**, $k_1=k_2=1$, come in two kinds. If $\zeta^{p_1}=\zeta^p=1$, the first-order coefficients differ by $(p_1-p)(\zeta-1)(\zeta^{p_2}-1)$, so excess needs the row $p=p_1$; likewise for $p_2$. Otherwise $\zeta^{p+1}=\zeta^{p_1+p_2}=1$, so $\zeta^{p_2}=\bar\zeta^{p_1}$ and $\zeta^p=\bar\zeta$. Since $(w-1)(\bar w-1)=4\sin^2\pi y$ for $w=e^{2\pi iy}$, excess needs $(p+1)\sin^2(\pi p_1k/N)=(p_1+p_2)\sin^2(\pi k/N)$ for every unit $k$.

**Balance roots**, $k_1=k_2=0$, are zeros of $f(t)=\cot\pi p_1t+\cot\pi p_2t-\cot\pi t-\cot\pi pt$ at $x=e^{2\pi it}$, and near one $D$ is a nonvanishing multiple of $f$. So excess needs $f'(t)=0$:

$$p_1\csc^2\pi p_1t+p_2\csc^2\pi p_2t=\csc^2\pi t+p\csc^2\pi pt.$$

For the pairing $p_1\equiv1$, $p_2\equiv p$ modulo $N$ this is $(p-p_2)\sin^2\pi t=(p_1-1)\sin^2\pi pt$; the other pairing swaps the short arms. For the doubling $(2,2,\frac N2+1)$, the identity $\csc^2u+\sec^2u=4\csc^22u$ turns it into $4\cos^2\pi t=(4p-p_1-p_2)/(p-1)$. For $(2,\frac N2-1,-2)$ it gives $4\cos^2\pi t=(p_1-p+4p_2)/(p_2+1)$, and the third doubling swaps.

**Lemma.** Suppose $\sin^2(\pi ak/N)=r\sin^2(\pi k/N)$ for every unit $k$ modulo $N$, with $a\not\equiv0$. Then $r=1$ and $a\equiv\pm1$, or $(r,N,a)$ is $(2,4,2)$, $(3,6,\pm2)$ or $(4,6,3)$. *Proof.* Galois conjugation permutes the units, so $r$ is rational. Over the units modulo $M>1$, $\prod_k2\sin(\pi k/M)=\Phi_M(1)$. If $\gcd(a,N)=1$, multiplying over all $k$ gives $r^{\varphi(N)}=1$, so $r=1$ and $k=1$ gives $a\equiv\pm1$. Otherwise the left side depends only on $\pm k$ modulo $N'=N/\gcd(a,N)$. It takes at most $\max(1,\varphi(N')/2)$ values, against $\varphi(N)/2$ on the right. Hence $\varphi(N)\le2$, or $\varphi(N)=\varphi(N')$, which means $N=2N'$ with $N'$ odd. In the second case reduction modulo $N'$ is a bijection of units, so the products give $r^{\varphi(N)}=\Phi_{N'}(1)^2$, which is 1 or a prime squared. With $\varphi(N)\ge4$ and $r$ rational, $r=1$, and $k=1$ forces $a\equiv\pm1$, impossible for even $a$ and $N$. Among $N$ with $\varphi(N)\le2$, only orders 4 and 6 admit $\gcd(a,N)>1$, giving the three exceptions.

The second kind of single root has this form with $a=p_1$ and $r=(p_1+p_2)/(p+1)$, the pairing with $a=p$ and $r=(p-p_2)/(p_1-1)$. Ratio 1 is the row $p=p_1+p_2-1$. The exceptions give **nine planes**, at orders 4 and 6 only:

$$p_1+p_2=r(p+1),\qquad p-p_2=r(p_1-1),\qquad p-p_1=r(p_2-1),\qquad r=2,3,4.$$

In the doubling conditions $4\cos^2(\pi k/N)$ is the same for every unit $k$, so $\cos(2\pi/N)$ is rational and $N$ is 4 or 6. At order 4 the first doubling has $\zeta^{p+1}=1$ and is not a balance root; the second gives $p-p_1=2(p_2-1)$, already a plane. At order 6 the three doublings are one class $(2,2,4)$, and the first condition forces $p=p_1+p_2-3\equiv1$, not 4, so there is no excess. The sporadic orders 12, 18, 24 and 30 carry no excess at all; the replay below solves them exactly. Finally, the triple form is the ten-monomial polynomial of the four-cotangent proof, so by the Vandermonde argument above no nonzero root has multiplicity above 9.

*Counting.* Off the rows, the excess is thus at most one per balance root, one per shared root except up to 7 at $-1$, and up to 8 more at each of the four roots of order 4 or 6 on a plane. A pairing $p_1\equiv1$, $p_2\equiv p$ has its balance roots in $\mu_{G_2}$ with $G_2=\gcd(p_1-1,p_2-p)$, outside $\mu_p$ and $\mu_{p+1}$. These meet $\mu_{G_2}$ in $\mu_{a_2}$ and $\mu_{b_2}$, where $a_2=\gcd(p_1-1,p_2,p)$ and $b_2=\gcd(p_1-1,p_2+1,p+1)$, leaving $G_2-a_2-b_2+1$ roots. The other pairing leaves $G_3-a_3-b_3+1$, with $G_3=\gcd(p_1-p,p_2-1)$, $a_3=\gcd(p_2-1,p_1,p)$ and $b_3=\gcd(p_2-1,p_1+1,p+1)$. The doubling $(2,2,\frac N2+1)$ needs $\zeta\in\mu_{F_1}$ with $\zeta^{p-1}=-1$, at most $F_1/2$ roots for $F_1=\gcd(p_1-2,p_2-2,2p-2)$. The other two use $F_2=\gcd(p_1-2,p+2,2p_2+2)$ and $F_3=\gcd(p_2-2,p+2,2p_1+2)$. The sporadic orders hold at most $\varphi(12)+\varphi(18)+\varphi(24)+\varphi(30)=26$ roots. Setting the excess equal to $\Delta-2$, the $\gcd(p_1,p_2,p)$ terms cancel, and a return off the rows needs

$$s+c+a_2+b_2+a_3+b_3\le g_1+g_2+g_{12}+G_1+G_2+G_3+\tfrac12(F_1+F_2+F_3)+C,$$

with $C=35$ off the nine planes and $C=67$ on them.

*Stratification.* Every gcd in the inequality is a gcd of affine forms in $(p_1,p_2,p)$. On an integer affine stratum $(p_1,p_2,p)=Mt+v$, integer row reduction classifies each gcd in one of three ways: bounded by a constant, equal to $\lvert h\rvert$ for one affine form $h$, or **free**, when its forms span two directions. Exact gcds join an affine margin $\Lambda$, and the stratum splits where $h$ changes sign. The inequality then bounds $\Lambda$ by a weighted sum of free gcds. Without free gcds it cuts out a polyhedron, which is enumerated if bounded and must otherwise lie on a row. With them, let $\kappa$ be the least value of $\Lambda/s$ along the recession rays; if $\kappa\le0$ the stratum must lie on a row. Where $\Lambda\le\frac34\kappa s$ the region is bounded and is enumerated. Elsewhere some free gcd $g$ exceeds a fixed fraction of $s$. Two independent forms of it are then $f=ug$ and $f'=u'g$, with $u,u'$ bounded independently of the point. So the point lies on one of finitely many hyperplanes $u'f-uf'=0$, and the recursion continues on each with a unimodular basis of its integer points. The dimension drops each time, so the recursion stops.

Points off the planes are covered by one run over the octant with $C=35$, and points on a plane by that plane's run with $C=67$. The runs reach 443 and 4 unbounded strata, all inside rows, through 55,290 and 855 hyperplanes. They leave 28,093 and 6,140 bounded triples. Of these, 14,463 lie off the rows, all with $s\le188$. Exact division by every $\Phi_N$ the root-order law allows, with multiplicity, finds only $(2,3,9)$, $(2,3,14)$ and their swaps among them. Each step is an exact integer statement and the bounded list is decided, not sampled, so this covers every parameter.

Replay `cargo test --locked --offline --features experimental --example pump_entry star_degree`. Over $2\le p_1,p_2\le14$ and $2\le p\le40$, it finds every multiplicity by exact division. It confirms multiplicity 3 at $x=1$, $\min(k_1,k_2)$ where these differ, excess only on rows, the quadric and the nine planes, the closed form of $\Delta$, the degree criterion and the inequality. At each order $N\le30$, take each residue class with a single or balance root. There $\zeta D'(\zeta)$ is linear in $(p_1,p_2,p,1)$ with coefficients in $\mathbb Z[\zeta]$, and reduction modulo $\Phi_N$ makes it an integer system. The replay solves it exactly. Every solution set lies on a row or, at order 4 or 6, on a plane. Otherwise it breaks the residue class or pins a parameter below 2. This settles the sporadic orders and checks the lemma and the doublings through order 30. The replay then runs the stratification and decides the residual triples.

### Which returns turn, and how fast do the others drift?

**Every return's lap has a least period $h$ and a least depth $k$ with $(D^h-1)^k=0$. It turns exactly when $k=1$; otherwise its powers $D^t$ grow like $t^{k-1}$, and $k$ reaches 4.** A shift closed by its law has that law as minimal polynomial and one Jordan block per root, as long as the root's multiplicity. So $D^h-1$ is nilpotent exactly when $h$ is a multiple of the least common multiple of the root orders, and its index is then the largest multiplicity. The law has no root at 1, so the root 1 that a lap adds is simple. On each family of [the row table](#which-vanishing-sums-make-a-backward-star-return) the law is a sign times binomials divided by $(x-1)^3$. A root's multiplicity is the number of binomials it is a root of, counting a squared one twice. With $p_1\le p_2$:

| Family | Depth $k$ | Period $h$ |
| --- | --- | --- |
| $p_1=1$, $p_2\ne p$ | 1 | $\lvert p_2-p\rvert$ |
| $p=p_i$, other short arm $p_j$, all parameters at least 2 | 3 if $\gcd(p_i,p_j-1)>1$, else 2 | $\operatorname{lcm}(p_i,p_j-1)$ |
| $p_1=p_2=2p$, $p\ge2$ | 4 for even $p$, 3 for odd | $2p(p-1)$ |
| $p=p_1+p_2-1$ | 3 if $p_1$ and $p_2$ are odd; 1 if $\gcd(p_1-1,p_2-1)$, $\gcd(p_1-1,p_2+1)$ and $\gcd(p_2-1,p_1+1)$ are all 1; else 2 | $\operatorname{lcm}(p_1+p_2,\,p_1-1,\,p_2-1)$ |
| $p_1=2$, $p_2=n$, $p=2n$ | 1 if $n\equiv3\pmod4$, else 2 | $n(n^2-1)$, halved if $n\equiv1\pmod4$ |
| $p_1=2$, $p_2=2n$, $p=n\ge2$ | 1 if $n\equiv1\pmod4$, else 2 | $n(n^2-1)$, halved if $n\equiv3\pmod4$ |
| $p_1=p_2=2$, $p\ge2$ | 1 for odd $p$, 2 for even | $2p-2$ |
| $(2,3,9)$ and $(2,3,14)$ | 1 | 60 and 360 |

At $p=1$ the third, sixth and seventh families meet at $(2,2,1)$, the non-monic arm $-2$: its law is $2(x+1)$, so it does not return.

On $p=p_i$ the law is $\pm x[p_i]^2[p_j-1]$. Each root of $[p_i]$ is double, and triple when its order also divides $p_j-1$. On $p_1=p_2=2p$ it is $\pm x[2p][p]^2(x^{p-1}+1)$, so each root of $[p]$ is triple. For even $p$, $-1$ is also a root of $x^{p-1}+1$ and so quadruple. A root of $[2p]$ outside $[p]$ has $\zeta^p=-1$, which rules out $\zeta^{p-1}=-1$. On $p=p_1+p_2-1$ the law is $\pm[p_1+p_2][p_1-1][p_2-1]$. A root of all three has order dividing $\gcd(p_1-1,p_2-1,2)$, so it is $-1$ with both short arms odd. Also $\gcd(p_1+p_2,p_1-1)=\gcd(p_2+1,p_1-1)$. On $p_1=2$, $p=2n$ the law is $\pm(x^{n+1}+1)[n][n-1]$. The roots of $x^{n+1}+1$ meet those of $x^n-1$ only at $-1$, for even $n$, and those of $x^{n-1}-1$ only at $\pm i$, for $n\equiv1\pmod4$. On $p_1=2$, $p_2=2n$ the law is $\pm(x^{n-1}+1)[n][n+1]$; the meetings are at $-1$ for even $n$ and at $\pm i$ for $n\equiv3\pmod4$. In both, $[n]$ shares no root with $[n\mp1]$, so no root is triple. On $p_1=p_2=2$ the law is $\pm(x^{p-1}+1)(x+1)$, which repeats $-1$ for even $p$. Each period is the lcm of the binomials' orders, with $2n\pm2$ for $x^{n\pm1}+1$ and $2p-2$ for $x^{p-1}+1$. Since $\gcd(n\mp1,2n\pm2)=\gcd(n\mp1,4)$, a short computation gives $n(n^2-1)$, halved exactly when $4$ divides $n\mp1$. Triples on two families satisfy both descriptions. E's rungs fit. At $m=1$, $(2,3,2)$ has $\gcd(2,2)>1$, so $(D^2-1)^3=0$. At $m=2$, $(2,3,3)$ has $(D^3-1)^2=0$. Rungs $m=3,5,8,13$ turn with periods 10, 24, 60 and 360.

Replay `cargo test --locked --offline --features experimental --example pump_entry star_pairs`. For every return with $p_1\le p_2\le30$ and $p\le60$, it factors the law into cyclotomics with multiplicity, using the mod-2 screen and exact division. It matches the lcm of the orders and the largest multiplicity against the table. Depths 1, 2, 3 and 4 occur 1,981, 737, 435 and 7 times. It also confirms that $(2,2,1)$ does not return.
