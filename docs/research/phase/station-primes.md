# Five stations over finite fields

Selecting the positive real root discards the other roots. Counting roots over a finite field and tracing powers require the **integer polynomial**, not a rounded `LogScale`. Two different questions result: how does a known prime split, and can a trace disqualify a candidate from being prime?

```sh
cargo run --offline --release --example station_primes -- 271441
```

`271441 = 521²` passes the plastic test despite being composite. Change it to `671 = 11 × 61`: now the negative-one station passes and plastic does not. Use `--all` to expand the entire census; unity alone prints 174,003 numbers. [Rust source](../../../examples/station_primes.rs).

## Counting the roots of a known prime

For $f_q(X)=X^3+bX-1$ with [drive](../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$, the discriminant is $D=-4b^3-27=4q^3-27$. The only possible integral roots are $\pm1$; evaluating them proves irreducibility in the three indicated cases. At zero the positive root generates only $\mathbb Q$, not a cubic field; at two it generates the golden quadratic field. The table counts distinct roots by direct substitution for every prime $p<2000$ **not** dividing $D$. There are 302 such primes in each row.

| $q$ | $D$ | Factorization over $\mathbb Q$ | Counts with 0 / 1 / 3 roots | Limiting fractions | Excluded prime: roots |
| ---: | ---: | --- | --- | --- | --- |
| −2 | −59 | irreducible | 102 / 155 / 45 | ⅓ / ½ / ⅙ | 59: 2 |
| −1 | −31 | irreducible | 103 / 153 / 46 | ⅓ / ½ / ⅙ | 31: 2 |
| 0 | −27 | $(X-1)(X^2+X+1)$ | 0 / 154 / 148 | 0 / ½ / ½ | 3: 1 |
| 1 | −23 | irreducible | 99 / 157 / 46 | ⅓ / ½ / ⅙ | 23: 2 |
| 2 | 5 | $(X+1)(X^2-X-1)$ | 0 / 156 / 146 | 0 / ½ / ½ | 5: 2 |

A squarefree cubic modulo $p$ cannot have exactly two roots there: the remaining factor would be linear. For an irreducible cubic with nonsquare discriminant the Galois group is $S_3$. Away from $D$, Frobenius fixes as many roots as the polynomial has roots modulo $p$. The two 3-cycles, three transpositions and one identity give the three densities by Chebotarev. For the reducible rows one linear factor is always present; the quadratic splits or stays irreducible with density one half each. These are asymptotic densities, not predictions for each six consecutive primes. [Dokchitser and Dokchitser on identifying Frobenius elements](https://msp.org/ant/2013/7-6/ant-v7-n6-p02-p.pdf).

**An independent prediction for negative discriminants.** Put $F_a(x,y)=ax^2+xy+((1-D)/(4a))y^2$. For each unramified prime, the principal form $F_1$ means three roots. For $D=-23,-31$ use $F_2$ for zero roots and for $D=-59$ use $F_3$. Otherwise there is one root. For $D=-27$ there is no nonprincipal primitive reduced class: either $F_1$ represents the prime (three roots) or it does not (one). The program checks the form without enumerating cubic roots: $4ap=(2ax+y)^2+|D|y^2$. All **1,208** predictions matched.

The classical explanation for $D=-23,-31,-59$: reduced primitive positive forms satisfy $|b|\le a\le c$, so $a\le\sqrt{|D|/3}$. Enumeration gives the principal class and the two conjugate nonprincipal classes, with the same represented integers under $y\mapsto-y$. The cubic splitting field has cyclic degree three over $\mathbb Q(\sqrt D)$. Squarefree discriminant means ramified inertia is a transposition, hence becomes trivial over the quadratic subfield; no infinite place ramifies there. The degree-three unramified extension therefore exhausts the Hilbert class field. A split principal prime has trivial Frobenius; a split nonprincipal prime gives a 3-cycle. An inert prime gives a transposition. At $D=-27$ the quadratic **order** has conductor 3 and one primitive form class; the explicit cyclotomic factor splits precisely at $p\equiv1\pmod3$ away from 3. This case is not an $S_3$ field. [Stevenhagen on primes represented by forms and class fields](https://websites.math.leidenuniv.nl/algebra/Stevenhagen-Primes.pdf).

**A third prediction at $D=-23$: one infinite product.** Expand
$$q\prod_{n\ge1}(1-q^n)(1-q^{23n})=\sum_{n\ge1}a_nq^n=q-q^2-q^3+q^6+q^8-q^{13}-q^{16}+q^{23}-q^{24}+q^{25}+\cdots.$$
Then the plastic cubic $X^3-X-1$ has exactly $1+a_p$ roots modulo each prime $p$. The coefficient is $a_p=2$ for three roots, $0$ for one root and $-1$ for none. Euler's pentagonal series $\prod(1-q^n)=\sum_{j\in\mathbb Z}(-1)^jq^{j(3j-1)/2}$ turns each coefficient into a short signed count of pentagonal pairs: no cubic and no form appear. The reason is that this product is the weight-one newform [23.1.b.a](https://www.lmfdb.org/ModularForm/GL2/Q/holomorphic/23/1/b/a/). Its Galois representation is the two-dimensional irreducible representation of $S_3$ on the splitting field above, and $a_p$ is the trace of Frobenius there for $p\ne23$; LMFDB also lists the plastic number as its Stark unit. Permuting the three roots is the trivial representation plus this one. So a Frobenius fixes $1+\operatorname{tr}$ roots: $1+2$ for the identity, $1+0$ for a transposition and $1-1$ for a 3-cycle. The program checks all 303 primes below 2000; at 23 too, $a_{23}=1$ matches the two roots. The root count also bounds how a [plastic counter modulo $p$ repeats](../../math/plastic/counters.md#how-long-a-wrapping-counter-takes-to-repeat).

### Does a double root mean the field ramifies?

**Not always.** Extend the integer charge beyond the five stations. Charges $-33,-8,17$ give the same polynomial modulo $25$, with a simple root $4$ and a double root $3$ modulo $5$. Yet over $\mathbb Q_5$ the pair splits, gives an unramified quadratic, or ramifies, respectively.

For $p>3$ dividing $D$, write $D=p^e u$ with $p\nmid u$. A triple root is impossible: the missing square term would force it to be zero. The simple root $a$ lifts uniquely one digit at a time since its derivative is a unit. Over $\mathbb Z_p$ write $f_q=(X-a)g$. Then $D=g(a)^2\operatorname{disc}(g)$ with $g(a)$ a unit. Completing the square turns $g(X)=0$ into $Y^2=D$ by the invertible change $Y=g(a)(2X+a)$. Divide $Y$ by $p^{\lfloor e/2\rfloor}$:

- Odd $e$ leaves a square root of $pu$, of valuation $1/2$: ramified.
- Even $e$ leaves a square root of $u$. A square modulo $p$ gives two simple lifts; a nonsquare gives residue degree two, hence no ramification.

For the three examples $(e,u\bmod 5)$ is $(2,4),(2,2),(3,2)$. At $q=-8$ the polynomial discriminant $-2075=5^2(-83)$ thus gives [index](flat/fields.md#which-side-of-the-form) $5$ and field discriminant $-83$. The first nonzero digit of $D$ suffices, but no fixed precision works for all charges: $D'(q)=12q^2$ is a unit here, so after any run of zero digits the next digit of $q$ can make the next digit of $D$ arbitrary.

**Check by counting lifts.** Besides the simple root, modulo $p^n$ there are $p^{\lfloor n/2\rfloor}$ roots while $n\le e$ (solve $Y^2=0$). After that only the split case contributes, with $p^{e/2}$ free lifts per sign. The three examples give **11, 1, 6** roots modulo $125$ and **11, 1, 1** modulo $625$. `cargo test --locked --offline --example station_primes colliding_roots` compares direct substitution through $5^4$ for all $125$ charge classes reducing to $2$ modulo $5$.

## Traces screen candidates; they cannot certify primes

Let $S_m$ be the sum of the $m$th powers of **all three** roots counted with multiplicity. Newton sums give $S_0=3,S_1=0,S_2=2q$; the cubic gives $S_{m+3}=qS_{m+1}+S_m$. In characteristic $p$, $S_{mp}=S_m^p\pmod p$ by Frobenius. In particular a prime $p$ always has $S_p=0\pmod p$. A nonzero residue therefore certifies compositeness. The converse is not a theorem. Taking a reciprocal station would replace the roots with their inverses; it is not the same test by label alone.

To reach index $n$, square the companion matrix modulo $n$, storing its powers on $I,A,A^2$ and reducing by $A^3=I+qA$. The trace of $aI+bA+cA^2$ is $3a+2qc$. Cost $O(\log n)$ modular operations. The example compares against the scalar recurrence for every $2\le n\le200$ at all stations, then compares every candidate below 300,000 to a sieve. At zero the closed form $S_n=3$ if $3\mid n$, else zero, avoids matrix arithmetic altogether.

| Charge | Passing composites below 300,000 | First example |
| ---: | ---: | ---: |
| −2 | 41 | 4 |
| −1 | 374 | 121 |
| 0 | 174,003 | 4 |
| +1 (Perrin) | 1 | 271,441 |
| +2 (Lucas plus $(-1)^n$) | 97 | 4 |
| All five | 0 | none in this interval |

The negative-one column has structure, not just bad luck. The integer recurrence gives $S_{11}=0$ **over the integers**. For every prime $p\ne11$, Frobenius gives $S_{11p}\equiv0\pmod p$ and $S_{11p}\equiv S_p\pmod{11}$. Iterating the three-register recurrence modulo 11 returns to its initial state after exactly 60 terms, with zero residues at indices $1,11,20,24,40$ modulo 60. For $p>5$, $p\ne11$, only 1 and 11 are coprime to 60. Thus **$11p$ passes this station exactly when $p\equiv1$ or $11\pmod{60}$**. For instance $671$ passes; Dirichlet's theorem already guarantees infinitely many such false positives. The square $121$ is checked separately; divisibility by $11$ twice does not follow from the distinct-prime argument.

**Decision:** keep this as a reproducible arithmetic exhibit, not a primality API. Combining five congruences rejects every composite in the stated interval, not every composite. The plastic test alone has infinitely many pseudoprimes ([Grantham](https://arxiv.org/abs/1903.06825)). The real selector, finite-field factorization, and integer trace are three readings of the same polynomial with different guarantees.
