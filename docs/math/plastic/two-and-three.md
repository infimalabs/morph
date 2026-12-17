# Where do 2 and 3 meet plastic's law?

Plastic's law $x^3=x+1$ is charge 1 of the [cubic dial](../../atlas/core.md#corecubic--five-stations-chosen-by-a-charge) $x^3=qx+1$, whose discriminant is $4q^3-27$. Charges $-1$ and $-2$ give the irreducible cubics of discriminant $-31$ and $-59$, namely $x^3+x-1$ and $x^3+2x-1$. Read backward they are Narayana's $x^3-x^2-1$ and supersilver's $x^3-2x^2-1$. These two neighbors are the controls for every row below.

An appearance of 2 or 3 is **structural** when a proof or a cited theorem says why it must be there; each such row records which neighbors share it. It is a **coincidence** when it rests on one particular number and a neighbor shows the same rule failing. Rows that reduce modulo 2 or 3 use the dial orientation, because a reduction depends on the polynomial and not only on its field.

```sh
cargo run --locked --offline --example two_and_three
cargo test --locked --offline --features experimental --example two_and_three
```

The first command prints the neighbor table below; the second replays every row with the [dependency-free tests](../../../examples/two_and_three.rs). Here $d$ is the discriminant, $N=-d$, and $K=\mathbb Q(\sqrt d)$.

| Charge | $d$ | Class number | 2 in $K$ | 3 in $K$ | First broken norm | $\eta(z)\eta(Nz)$ starts at | Weber numerical match | Mod 2 | Mod 3 |
|---:|---:|---:|---|---|---|---|---|---|---|
| 1 | −23 | 3 | splits | splits | 2·3 | $q^1$ | yes | Hamming | shift |
| −1 | −31 | 3 | splits | inert | 2·2·2 | $q^{4/3}$ | yes | Hamming | root |
| −2 | −59 | 3 | inert | splits | 3·5 | $q^{5/2}$ | no | root | shift |

## The short answer

None of these arguments uses the gap of one between consecutive primes. Some use primality itself: the reductions take place in prime characteristic, and the unit-square test decomposes the modulus into prime powers.

1. **The degree is three.** The discriminant of $x^n+ax+b$ carries $n^n$ and $(n-1)^{n-1}$, which are $3^3$ and $2^2$ at $n=3$. In characteristic 3, $(x+1)^3=x^3+1$ makes plastic's law an Artin–Schreier polynomial.
2. **Two and three are the smallest triangle orders.** The $E$ ladder's fixed arms have orders 2 and 3, the only pair whose flat third order is their product, because $(2-1)(3-1)=2$.
3. **$24=2^3\cdot3$.** The two eta congruences for $\eta(z)\eta(Nz)$ both read $24\mid N+1$ because the exponents are equal. The fact that every unit modulo 24 squares to one extends the redundancy to other eta quotients at levels prime to 6.
4. **2 splits in $\mathbb Q(\sqrt{-23})$.** This permits a binary quadratic-residue code of length 23 and preserves the class number at conductor two. It does not identify a particular cubic unit: Weber's class polynomials do that at $-23$ and $-31$.
5. **Two and three are bond multiplicities.** Integral root reflections allow a double or triple bond; [folding two leaves](#why-does-the-sixth-backward-rung-need-a-double-bond) explains the double bond in the sixth returning backward rung. Neither requires non-unique factorization.

Three appearances are coincidences:
- $2\cdot3$ is the first broken product of $\mathbb Q(\sqrt{-23})$.
- The length-23 code is perfect.
- The dial's first three admissible charges give the three smallest fundamental cubic discriminants.

[Broken factoring](#is-broken-factoring-special-to-2-and-3) is not special to 2 and 3. These sources are distinct from the [two-sided power rule](../../research/identities/numbers.md#three-different-ones-that-are-easy-to-merge), which singles out golden and plastic without using the prime gap.

**Do 8 and 9 matter as powers of 2 and 3?** At charge 3 the [eighth reading distinguishes the three roots and the ninth merges them](../../proofs/harmonics.md#harmunity--an-aligned-cross-check-not-an-absolute-standard). That depends on what is being raised to a power. As [clock strides](../../proofs/unity.md#ordinary-proof-which-differences-survive), both have the same rank as every nonzero integer stride. As [bin counts](../../proofs/rulers.md#cost-and-resolution), they resolve as many intervals as 7 and 10. As [polynomial degrees](../../proofs/pump/degree.md#dialdegreem--recover-a-charge-from-a-rest), they introduce no new exception at charges $\pm1,\pm2,\pm3$: the factor $x+1$ at degree 9 and charge 2 occurs in every odd degree.

## Each appearance

| Appearance | Verdict | Discriminant $-31$ | Discriminant $-59$ | Test |
|---|---|---|---|---|
| (1) The $E$ ladder has triangle orders $(2,3,r)$. Plastic is its ceiling and $E_{10}$ stretches by Lehmer's number. $\frac12+\frac13+\frac1r$ crosses 1 at $r=6$. | Structural: [the flat triangle](#why-is-the-flat-triangle-at-two-times-three) | Ceiling of orders $(2,4,r)$, flat at 4, not 8 | Not a three-armed ceiling | `only_two_and_three_put_the_flat_triangle_at_their_product`, `three_armed_ceilings_are_plastic_narayana_golden_and_stop_below_two` |
| (2) $\mathrm{PSL}_2(\mathbb Z)=C_2*C_3$; Weber's $\mathfrak f(\sqrt{-23})=\sqrt2\rho$ | Structural: [Weber class polynomials](#why-does-webers-invariant-follow-the-prime-2) | $\mathfrak f(\sqrt{-31})/\sqrt2$ is Narayana's number | Degree obstruction: $\mathfrak f(\sqrt{-59})/\sqrt2$ cannot be cubic | `weber_class_polynomials_identify_the_two_split_examples` |
| (3) $\eta(z)\eta(23z)$ is a weight-one cusp form; 24 is the largest modulus whose units all square to one | Structural: [eta transformation and cusp orders](#where-does-24-come-from) | This eta pair fails; a theta difference works | This eta pair fails; a theta difference works | `units_square_to_one_exactly_modulo_the_divisors_of_twenty_four`, `levels_prime_to_six_merge_the_two_cusp_conditions`, `each_cubic_has_a_weight_one_form_and_only_plastic_an_eta_pair` |
| (4) $-23=2^2-3^3$ | Structural, from the degree: [discriminants](#why-do-the-discriminants-carry-4-and-27) | $-31=-2^2-3^3$ | $-59=-2^5-3^3$ | `trinomial_discriminants_carry_n_to_the_n_and_its_predecessor` |
| (5) Plastic modulo 2 is $x^3+x+1$, the Hamming generator; Padovan modulo 2 has period 7 | Structural for every odd charge: [reductions](#what-do-the-reductions-modulo-2-and-3-share) | Same reduction | Fails: $x^3+1$, period 3 | `modulo_two_every_odd_charge_reads_the_hamming_generator` |
| (6) Plastic modulo 3 is the Artin–Schreier polynomial | Structural for every charge $\equiv1\pmod 3$: [reductions](#what-do-the-reductions-modulo-2-and-3-share) | Fails: root $x=2$ | Same reduction | `modulo_three_frobenius_is_the_unit_shift_at_charges_one_mod_three` |
| (7) 2 is a square modulo 23 and 3 is a square modulo 11, permitting the respective quadratic-residue constructions | The construction is structural; Golay perfection does not follow from splitting: [Golay](#which-part-of-the-golay-link-is-structural) | 2 splits; radius three cannot tile, but the binary Hamming code is perfect at radius one | 2 is inert: the binary quadratic-residue construction fails | `two_is_a_square_modulo_l_exactly_when_it_splits_in_the_field_of_minus_l` |
| (8) $-23,-31,-59$ are the three smallest fundamental cubic discriminants, each of class number 3 | $3\mid h$ is structural; being the smallest three is a coincidence: [class fields](#does-class-field-theory-choose-the-dials-discriminants) | Class number 3 | Class number 3 | `the_dial_lands_where_class_field_theory_forces_three_to_divide_h` |
| (9) $6=2\cdot3=\alpha\bar\alpha$ in $\mathbb Q(\sqrt{-23})$ | Coincidence: [broken factoring](#is-broken-factoring-special-to-2-and-3) | $8=2\cdot2\cdot2$ | $15=3\cdot5$ | `small_split_or_ramified_primes_witness_every_class_number_above_one`, `the_first_broken_products_follow_the_discriminant_not_two_and_three` |
| (10) The sixth returning backward law uses a double bond. | Structural: [crystallographic restriction and folding](#why-does-the-sixth-backward-rung-need-a-double-bond) | Same restriction, independent of the cubic | Same restriction, independent of the cubic | `crystallographic_bond_labels_through_twelve`, `folding_the_d5_fork_into_a_double_bond_drops_one_sign_mode` |
| (11) Golden and plastic modulo 2 together give the field of 64. Its 21 classes modulo golden's three numbers are a plane, plastic cuts it into three sevens, and three added points give the 24 of the Golay code | Structural for every odd charge, and classical: [the plane of 21](#do-golden-and-plastic-read-together-modulo-two-reach-24) | Same reduction | Fails: no field of eight | the tests of `leech::plane` |

### Why does the sixth backward rung need a double bond?

**Allowed bonds.** For a finite rank-two Coxeter system with label $m\ge2$, the angle between simple roots is $\pi-\pi/m$. The product of the two off-diagonal Cartan entries is therefore $b=4\cos^2(\pi/m)$. Integral entries force this product to be an integer in $[0,4)$. Conversely, $b=0$ is realized by two orthogonal roots, and $b=1,2,3$ by Cartan entries $(-1,-b)$. Since $4\cos^2(\pi/m)$ increases strictly with $m$, the crystallographic labels are exactly $2,3,4,6$: no bond, single, double, triple. The label counts the order of the reflection product, not the number of bonds.

**Control against broken factoring.** For $m=4$ take the simple roots $1,-1+i$ of $B_2$ on the square lattice $\mathbb Z[i]$; their squared lengths are 1 and 2. For $m=6$ take $1,\omega-1$ of $G_2$ on $\mathbb Z[\omega]$, where $\omega=e^{2\pi i/3}$; their squared lengths are 1 and 3. These lattices have four and six units, respectively. They are the only imaginary quadratic integer rings with units beyond $\pm1$: such a unit is a root of unity of degree at most two, hence has order $3,4$ or $6$. Both rings are norm-Euclidean and have class number one. So double and triple bonds already occur **with unique factorization**; the [two factorizations of 6 at discriminant −23](#is-broken-factoring-special-to-2-and-3) do not explain them.

**Why this particular double bond?** “Sixth” is a position in the [list of returning backward rungs](../ladder/trees.md#what-does-a-negative-arm-length-give): its ladder index is 13 and its rank is 15. Its law is $\Phi_2\Phi_5\Phi_8\Phi_{18}$. The $E_7$ component uses the only $\Phi_2$ along with $\Phi_{18}$, and $A_4$ supplies $\Phi_5$. A simply-laced $D_5$ supplies $\Phi_8$ but also an unwanted second $\Phi_2$. Fold its two fork leaves together: in equal-leaf coordinates the parent sees twice the leaf, while on the antisymmetric line the leaves cancel at the parent and both change sign. The [double-edge realization](../../research/phase/salem/ladders.md#which-end-flips-the-sign) keeps the equal-leaf subspace, so the $B_4/C_4$ law is $x^4+1$ rather than $(x+1)(x^4+1)$. The missing factor is a sign-changing mode, not an arithmetic factorization failure.

Replay both bond checks with `cargo test --locked --offline --features experimental --example two_and_three bond`.

### Why is the flat triangle at two times three?

A star with $a$, $b$ and $c$ nodes beyond its centre has triangle orders $(p,q,r)=(a+1,b+1,c+1)$. The [$E$ ladder](../ladder/star.md#the-law) has arms $(1,2,c)$, so its orders are $(2,3,c+1)$, and [$E_{10}$ is Lehmer's polynomial](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem). A rung is spherical, flat or hyperbolic as $\frac1p+\frac1q+\frac1r$ is above, at or below 1. With $p$ and $q$ fixed, the flat order is

$$r=\frac{pq}{(p-1)(q-1)-1}.$$

It equals $pq$ exactly when $(p-1)(q-1)=2$, that is, only for $\{2,3\}$. The integral flat triples are $(2,3,6)$, $(2,4,4)$ and $(3,3,3)$, and only the first sits at the product. Here 2 and 3 are the two smallest orders above one; that they are prime plays no part.

**Why Hurwitz at rung ten?** It is a minimum, not a limit. Sort the integer orders $2\le p\le q\le r$ and let $d=1-1/p-1/q-1/r$. This shortfall increases strictly with any one order. For $p=2$, $q=2$ never gives $d>0$; $q=3$ first does so at $r=7$, with $d=1/42$. For $p=2,\ q\ge4$, any positive case has $r\ge5$, so $d\ge d(2,4,5)=1/20$. For $p\ge3$, positivity requires $r\ge4$, so $d\ge d(3,3,4)=1/12$. Thus $(2,3,7)$ alone, up to permutation, lies just $1/42$ past flat. Rung ten has this triangle and Lehmer's stretch; it is the **stretch** that tends to plastic as $r\to\infty$, not the triangle shortfall.

[Hurwitz's theorem (1892)](https://doi.org/10.1007/BF01443420) bounds the number of conformal automorphisms of a closed Riemann surface of genus $g\ge2$ by $84(g-1)$. These are the orientation-preserving isometries of its curvature $-1$ metric. Equality means the quotient by the group is a sphere with cone orders $(2,3,7)$, not merely that one can tile the surface by such triangles. The quotient then has area $2\pi/42$ (two mirror triangles); the surface has area $4\pi(g-1)$. Their ratio explains the factor $84=2\cdot42$. Replay: `cargo test --locked --offline --features experimental --example two_and_three hurwitz`.

The short-arm law of the star page, $P_{a,b}$ with $(x-1)^2P_{a,b}=x^{a+b+2}-2x^{a+b+1}+x^a+x^b-1$, is $[p][q]-[p-1][q]-[q-1][p]$ with $[n]=1+x+\dots+x^{n-1}$. Multiplying the latter by $(x-1)^2$ gives the former.
- Orders $(2,3)$ give $x^3-x-1$.
- Orders $(2,4)$ give $(x+1)(x^3-x^2-1)$.
- Orders $(3,3)$ give $[3]\,(x^2-x-1)$.

These are the [ceilings](../ladder/trees.md#which-ceilings-lie-below-golden) plastic, Narayana's number and golden. The $-31$ cubic is therefore a star ceiling too, with flat triple $(2,4,4)$, not one at $2\cdot4$.

No three-armed ceiling reaches 2. The law equals $[p][q]\bigl(1-[p-1]/[p]-[q-1]/[q]\bigr)$, and $[n-1]/[n]<1/x$ for $x>1$, so it is positive from 2 up. At 2 it equals $2^{p-1}+2^{q-1}-1$. Supersilver, $2.20557$, is out of reach; a [broom reaches it](../ladder/trees.md#which-tree-reaches-supersilver). The same bound is proved on the tree page as [three arms cannot pass 2](../ladder/trees.md#can-three-arms-pass-2).

### Why does Weber's invariant follow the prime 2?

$\mathrm{PSL}_2(\mathbb Z)$ is the free product of the order-two class of $z\mapsto-1/z$ and the order-three class of $z\mapsto-1/(z+1)$ (cited: Serre, *Trees*, §I.4.2). Weber's functions carry both primes as conditions. Yui and Zagier define the Weber class invariants for discriminants $d<0$ with $d\equiv1\pmod 8$ and $3\nmid d$: orders in which 2 splits and 3 is unramified. When 2 is inert, $d\equiv5\pmod8$, a different invariant is needed ([Yui and Zagier, *Math. Comp.* 66 (1997), condition (1) and §5](https://doi.org/10.1090/S0025-5718-97-00854-5)).

**Exact identification.** Set $v=\mathfrak f(\sqrt d)/\sqrt2$. In [Yui and Zagier, §2 and Table 1](https://people.mpim-bonn.mpg.de/zagier/files/doi/10.1090/S0025-5718-97-00854-5/fulltext.pdf), the principal class has Weber invariant $X=(-1)^{(d-1)/8}/v$: choose its form $[1,-1,(1-d)/4]$, so $2\tau-1=\sqrt d$. The table gives:

| $d$ | Weber class polynomial of $X$ | Substitution | Monic polynomial of $v$ |
|---:|---|---|---|
| $-23$ | $X^3-X^2+1$ | $X=-1/v$ | $v^3-v-1$ |
| $-31$ | $X^3+X-1$ | $X=1/v$ | $v^3-v^2-1$ |

Each polynomial in $v$ has only one positive root. The substitutions identify plastic and Narayana exactly; the independent product evaluation agrees within $10^{-14}$.

**What the degree alone decides.** The order $\mathbb Z[\sqrt{-n}]$ has discriminant $-4n$, so $j(\sqrt{-n})$ has degree $h(-4n)$ over $\mathbb Q$ by complex multiplication (Cox, *Primes of the Form $x^2+ny^2$*, §11). For odd fundamental $d<-4$, $h(4d)=h(d)(2-(d/2))$: conductor two preserves the class number if 2 splits. The resulting degrees $3,3,9$ do not identify either degree-three unit. But $j=(\mathfrak f^{24}-16)^3/\mathfrak f^{24}$ is rational in $v^{24}$, since $\mathfrak f^{24}=2^{12}v^{24}$. At $-59$, $\mathbb Q(v)$ therefore contains a degree-nine element. This rules out supersilver exactly; the product gives $v\approx1.93264$, versus $2.20557$ for supersilver.

### Where does 24 come from?

At level $N$, the two transformation congruences for an integer-weight eta quotient $\prod_{\delta\mid N}\eta(\delta z)^{r_\delta}$ require $\sum\delta r_\delta$ and $\sum(N/\delta)r_\delta$ to vanish modulo 24 (Ono, *The Web of Modularity*, Theorem 1.64). They give the transformation law with character, **not** holomorphy at the cusps. For example, $\eta(z)^{24}/\eta(2z)^{24}$ meets both but starts at $q^{-1}$.

For $\eta(z)\eta(Nz)$, both sums are $1+N$ at any level $N>1$. At $N=23$ the weight is one, and both exponents are positive, so the cusp-order formula (Ono, Theorem 1.65) gives positive order at every cusp. In fact, at prime level the two orders are the two sums divided by 24: both are one.

For **unequal** exponents there is a separate simplification at levels prime to 6. Every divisor $\delta$ then has $\delta^2\equiv1\pmod{24}$, so $N/\delta\equiv N\delta$ and the second sum vanishes whenever the first does. The replay checks every such level below 600.

That is the property "every unit squares to one", and the replay finds exactly the moduli $1,2,3,4,6,8,12,24$. Its proof uses 2 and 3:
- For odd prime powers the unit group is cyclic of order $p^{k-1}(p-1)$, which must divide 2. Only $3^1$ qualifies.
- A power of 2 qualifies only up to 8, since $3^2=9\not\equiv1\pmod{16}$.

Plastic's level passes, $1+23=24$. The neighbors fail: $\eta(z)\eta(31z)$ starts at $q^{4/3}$ and $\eta(z)\eta(59z)$ at $q^{5/2}$.

The weight-one form itself is structural for all three. For each cubic, $(\theta_{Q_0}-\theta_{Q_1})/2$ has prime coefficients equal to the number of roots modulo $\ell$, minus one. Here $\theta_Q$ counts representations by the principal form $Q_0$ and a nonprincipal form $Q_1$:
- $-23$: $Q_0=[1,1,6]$ and $Q_1=[2,1,3]$.
- $-31$: $Q_0=[1,1,8]$ and $Q_1=[2,1,4]$.
- $-59$: $Q_0=[1,1,15]$ and $Q_1=[3,1,5]$.

The replay checks every prime below 300 except the level. At $-23$ the difference equals $\eta(z)\eta(23z)$ coefficient by coefficient through $q^{299}$. The [station page](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime) gives the classical explanation and the matching form prediction.

The same congruence reappears in the broken-factoring row. $(N+1)/24$ is the norm $(N+1)/4$ of $(1+\sqrt{-N})/2$ divided by $6=2\cdot3$, so at $-23$ the integral exponent and the broken product $6=2\cdot3$ are one fact, $23\equiv-1\pmod{24}$. At the next prime level, 47, [the eta coefficient loses information](#what-does-a-zero-eta-coefficient-say-at-level-47).

### What does a Leech shell count modulo 23?

For every $n\ge1$, the number $N(2n)$ of Leech vectors of squared length $2n$ is congruent modulo 23 to the number $r(n)$ of integer pairs solving $2x^2+xy+3y^2=n$. The first nonempty shell illustrates the units: $196560\equiv2\pmod{23}$, and the two pairs for $n=2$ are $(\pm1,0)$.

1. **Proved, from the products.** Write $\Delta=\sum\tau(n)q^n=q\prod_{m\ge1}(1-q^m)^{24}$ and $\eta(z)\eta(23z)=\sum a(n)q^n$. Since $(1-X)^{23}\equiv1-X^{23}\pmod{23}$, splitting $24=23+1$ gives $\tau(n)\equiv a(n)$. Euler's criterion gives $d^{11}\equiv\chi(d)$ with $\chi(d)=(d/23)$, including zero for multiples of 23. Thus $\sigma_{11}(n)\equiv S(n)=\sum_{d\mid n}\chi(d)$.
2. **Cited, lattice side.** In the convention $q^{\|v\|^2/2}$, the Leech theta series is $E_{12}-(65520/691)\Delta$, so $N(2n)=(65520/691)(\sigma_{11}(n)-\tau(n))$. See Conway and Sloane, *Sphere Packings, Lattices and Groups*, [ch. 4, pp. 134–135](https://link.springer.com/chapter/10.1007/978-1-4757-2016-7_4); the [coefficient formula](https://oeis.org/A008408) uses the same indexing.
3. **Cited, binary forms.** Write $r_0(n)$ for the count for $x^2+xy+6y^2$. The class sum gives $r_0(n)+2r(n)=2S(n)$: there are two units, and the two nonprincipal forms differ by $y\mapsto-y$ ([Granville, *Binary quadratic forms*, §4.4, (4.4.2)](https://dms.umontreal.ca/~andrew/Courses/Chapter4.pdf)). The discriminant character is $\chi$ by quadratic reciprocity. The [level-23 theta difference](#what-does-a-zero-eta-coefficient-say-at-level-47) gives $r_0(n)-r(n)=2a(n)$.
4. **Proved, combining the counts.** Subtracting gives $S-a=3r/2$. Since $691\equiv1$ and $65520\equiv16\pmod{23}$, the shell count reduces to $16(3r/2)=24r\equiv r$. The two theta series also have the same constant term, one.

**Prime consequence.** By the [weight-one root count](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime), $\tau(p)\equiv\#\{x\bmod p:x^3-x-1=0\}-1$ for $p\ne23$. At 23 the eta product has $a(23)=1$ (the $q^{22}$ term of Euler's pentagonal series), and the [ramified factorization](counters.md#how-long-a-wrapping-counter-takes-to-repeat) has two distinct roots, so the same congruence holds.

**Derived, not replayed.** A positive-definite even unimodular rank-24 lattice with $24h$ roots adds $24h\Delta$ to the Leech theta series: their difference is a weight-12 cusp form of level one, hence a multiple of $\Delta$, fixed by the first coefficient. Its series therefore reduces to $\Theta_{[2,1,3]}+12h(\Theta_{[1,1,6]}-\Theta_{[2,1,3]})$. This is a congruence of counts, not an identification of vectors with cubic-field elements; it uses neither golden nor a choice of hand at the [cubic fold](../pump/unified.md#what-does-a-fold-do-to-the-label-of-a-pair).

**Second proof, from the Golay code.** A coordinate symmetry of order 23 [fixes a plane lattice inside the Leech lattice](../leech/shell.md#which-leech-vectors-does-the-turn-of-order-23-fix) whose squared lengths are $2(2x^2+xy+3y^2)$ and moves every other vector in an orbit of 23, which proves the Leech congruence with no modular form.

**One rank down and one rank up.** The same turn argument holds [at rank 8 with 7 and at rank 32 with 31](../leech/shell.md#does-the-same-turn-exist-at-rank-8-and-rank-32). The planes there have discriminant $-7$ and $-31$; the second is the discriminant of supergolden's law, and the rank-32 counts at a prime read that law's roots as the Leech counts read plastic's. The shell counts of rank 48 and rank 72 are read from the plane forms of discriminant $-47$ and $-71$ in the same way, and [rank 80 is the first where they are not](../leech/shell.md#how-far-does-the-rule-go-past-rank-32).

**Replayed.** `cargo test --locked --offline --features experimental --example two_and_three leech_shells` checks the two coefficient congruences through $n=400$, all primes in that interval, and the unreduced count at squared length four. The all-shell statement follows from the identities, not from the cutoff.

### What does a zero eta coefficient say at level 47?

It cannot distinguish the inert prime 5 from the principal split prime $83=5^2+5\cdot2+12\cdot2^2$. Each of the two normalized eigenforms reads **0 at 5 and 2 at 83**. Throughout this comparison $p$ is an unramified prime: **exclude $p=N$**.

**Identify the series first.** Write $E_N=\eta(z)\eta(Nz)$ and $\Theta_{[a,b,c]}=\sum_{x,y\in\mathbb Z}q^{ax^2+bxy+cy^2}$. For the following prime levels the two eta congruences above hold, the weight is 1, the character is the Kronecker symbol $\chi_{-N}=({-N}/\cdot)$, and the orders at both cusps are $(N+1)/24>0$. The binary theta theorem puts each listed theta in $M_1(\Gamma_0(N),\chi_{-N})$: its even Gram matrix has determinant $N$ and level $N$. Thus Sturm's bound $\lfloor[\mathrm{SL}_2(\mathbb Z):\Gamma_0(N)]/12\rfloor=(N+1)/12$ suffices for equality in each row. The last column gives **all** terms through that bound; the constants vanish in the differences.

| $N$ | $2E_N$ | $E_N$ through the bound |
|---:|---|---|
| 23 | $\Theta_{[1,1,6]}-\Theta_{[2,1,3]}$ | $q-q^2$ |
| 47 | $\Theta_{[2,1,6]}-\Theta_{[3,1,4]}$ | $q^2-q^3-q^4$ |
| 71 | $\Theta_{[3,1,6]}-\Theta_{[4,3,5]}$ | $q^3-q^4-q^5$ |

The coefficients come from counting lattice points for each theta and multiplying the two Euler products for eta. The [integer replay](../../../examples/two_and_three.rs) compares the latter two rows through $q^{399}$; the modular-space argument, not extrapolation, makes the identities exact. At 31 the initial exponent is $4/3$: the [cubic theta difference](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime) exists, but this eta product is not its integral-power series.

**Read the class characters.** In discriminant $-47$ the reduced forms are $P=[1,1,12]$, $A=[2,\pm1,6]$, $B=[3,\pm1,4]$ (letters also denote their theta series). There are five classes, hence a cyclic group generated by either class of $A$; $B$ is the other inverse pair. A class and its inverse have the same theta series. By Hecke's imaginary quadratic theta construction, a nonreal class character gives a normalized weight-one cusp eigenform: sum the character over integral ideals of each norm. In one class the ideal count at positive norm is half its theta coefficient, since the only units are $\pm1$. At an inert prime there is no ideal of norm $p$; at a split prime the two ideals give the sum of inverse character values.

Choose the character sending the generator to $e^{2\pi i/5}$, and put $\phi=(1+\sqrt5)/2$. On the two inverse pairs the sums are $\phi-1$ and $-\phi$. Its eigenform and the conjugate character-sum form (from the **square** character, not the inverse) are therefore
$$ f=(P+(\phi-1)A-\phi B)/2,\qquad f^*=(P-\phi A+(\phi-1)B)/2. $$
Both have first coefficient 1. Their difference divided by $\sqrt5$ is $E_{47}$, **not** a normalized eigenform: it starts at $q^2$. The induced representations have dihedral image of order 10.

| $p$ at level 47 | example | $a_p(f)$ | $a_p(f^*)$ | $a_p(E_{47})$ |
|---|---:|---:|---:|---:|
| Inert | 5 | 0 | 0 | 0 |
| Principal split | 83 | 2 | 2 | 0 |
| Split, $A$ | 2 | $\phi-1$ | $-\phi$ | 1 |
| Split, $B$ | 3 | $-\phi$ | $\phi-1$ | −1 |

Their sum distinguishes principal from inert but ties the two nonprincipal rows at $-1$. These two forms span the cusp space: dividing a cusp form by $E_{47}$ gives a function on $X_0(47)$ with at most a simple pole at each cusp, since eta never vanishes in the upper half-plane. If the first two coefficients of the form vanish, the quotient vanishes at infinity and has at most one simple pole at zero. A nonconstant such function would have degree one on a genus-four curve (the genus formula gives $1+48/12-2/2=4$, with no elliptic points). So the first two coefficients determine the form, and the two displayed independent forms exhaust the space.

**Controls.** At 23 the eta product has order one at both cusps: the same quotient has *no* poles and is constant. Thus $E_{23}$ is the unique normalized cusp eigenform. The order-three character gives $2,-1,0$ for principal split, nonprincipal split and inert, respectively. At 71 the seven reduced classes are the principal $[1,1,18]$ and the pairs $[2,\pm1,9]$, $[3,\pm1,6]$, $[4,\pm3,5]$. The eta difference reads $+1,-1$ on the last two pairs, but zero on the first pair **as well as** principal and inert. The nontrivial characters instead give $2\cos(2\pi k/7)$ on split classes. This separate level is a control, not a class-number progression.

The golden values above are character traces, not a value of Weber's function. The [Weber table and substitution](#why-does-webers-invariant-follow-the-prime-2) give $X^5+2X^4+2X^3+X^2-1$ at $-47$; setting $X=1/v$ gives $v^5-v^3-2v^2-2v-1=0$ for $v=\mathfrak f(\sqrt{-47})/\sqrt2$.

### Why do the discriminants carry 4 and 27?

$$\operatorname{disc}(x^n+ax+b)=(-1)^{n(n-1)/2}\bigl(n^nb^{n-1}+(-1)^{n-1}(n-1)^{n-1}a^n\bigr)$$

(cited: Swan, *Pacific J. Math.* 12 (1962), Theorem 2). The replay checks it against the Sylvester resultant for $2\le n\le7$ and $|a|,|b|\le3$. At $n=3$ the constants are $3^3$ and $2^2$, so the 2 and 3 are $n-1$ and $n$. On the dial this gives $4q^3-27=2^2q^3-3^3$:
- plastic $-23=2^2-3^3$;
- $-31=-2^2-3^3$;
- $-59=-2^5-3^3$.

The dial [folds where $2^2q^3=3^3$](../../proofs/dial.md#dialchartm--split-and-inverse). The quintic $x^5-x-1$ has discriminant $5^5-4^4=2869$: the pattern follows the degree, not the primes 2 and 3.

### What do the reductions modulo 2 and 3 share?

**Modulo 2.** For odd [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q$, $b=-q$ is odd and $f_q=x^3+bx-1\equiv x^3+x+1$, which has no root in $\mathbb F_2$ and is therefore irreducible. Since $2^3-1=7$ is prime, every irreducible cubic over $\mathbb F_2$ is primitive:
- The recurrence passes through all seven nonzero states, so Padovan modulo 2 has period 7.
- The cyclic code it generates is the perfect $[7,4,3]$ Hamming code: every 7-bit word lies one flip from exactly one codeword. The same holds for the reversal $x^3+x^2+1$.

At charge $-1$ the reduction is identical. At $-2$ it is $x^3+1$, so the step cycles the three coordinates: the nonzero constant state is fixed and the other six have period three. The odd-charge result says nothing specific to plastic.

**Modulo 8 (proved).** For integer charge $q$, the discriminant $D=4q^3-27$ is $1\bmod 8$ at odd charges and $5\bmod 8$ at even charges. Suppose $D<0$, equivalently $q\le1$. Then $K=\mathbb Q(\sqrt D)$ splits the ordinary octonions for **every such charge** and the Hamilton quaternions **exactly at even charges**.

Since $D$ is odd, [Frobenius at 2](https://msp.org/ant/2013/7-6/ant-v7-n6-p02-p.pdf) has cycle lengths given by the factor degrees above (Dokchitser and Dokchitser, §1). The Vandermonde product of root differences is a square root of $D$. At odd charge a 3-cycle fixes it, so 2 splits in $K$. At even charge a transposition negates it, so 2 is inert.

To see the algebra split, put $v=\sqrt D$. A pure rational element $h$ of norm $-D$ gives $(h/v)^2=1$, hence the two idempotents $(1\pm h/v)/2$. At even charge $-D\equiv3\pmod8$, so [the three-square theorem](https://link.springer.com/book/10.1007/978-1-4684-9884-4) (Serre, Ch. IV, Appendix) supplies $h$ in the three imaginary quaternion coordinates. At odd charge $-D\equiv7\pmod8$: [three rational squares cannot sum to $-D$](../representations.md#what-does-the-plastic-root-volume-split), but $-D-2^2\equiv3\pmod8$. Thus four squares suffice in the quaternion complement of the octonions. For plastic and the $-31$ cubic, the first split on the doubling ladder is at eight dimensions.

The replay `cargo test --locked --offline --example two_and_three modulo_eight` checks the residues, the reduction modulo 2 and, for negative discriminants, the three-square criterion over charges $-12$ to $6$.

**Where the heptagon clock meets plastic (proved).** In the [cubic family](../pump/unified.md), reduce $x^3+ax^2+bx-1$ coefficient by coefficient. Signs disappear modulo two, so these four rows exhaust the family:

| $a$ | $b$ | Binary law | Example |
|---|---|---|---|
| even | odd | $x^3+x+1$ | plastic $(0,-1)$ |
| odd | even | $x^3+x^2+1$ | reversed plastic $(1,0)$ and the heptagon $(1,-2)$ |
| even | even | $(x+1)(x^2+x+1)$ | the golden factor at $(0,-2)$ |
| odd | odd | $(x+1)^3$ | $(1,-1)$ |

The first two laws are reciprocals: inversion exchanges their roots in the field of eight. Beyond one bit the heptagon and reversed plastic need not give the same tick; what stays equal is their **first return**, $7\cdot2^{h-1}$ at every word width $h\ge1$. Golden returns after $3\cdot2^{h-1}$. The [word-lift proof](counters.md#reading-gain-and-lag-on-a-wrapping-clock) gives all widths; `binary_word_periods_of_plastic_heptagon_and_golden` independently counts the first returns for widths 1 through 12.

The plastic and heptagon cubics have isomorphic completions at two (both reductions are separable irreducible cubics, hence both give the unramified cubic extension). That does not identify their real roots or their number fields: the heptagon cubic has three real embeddings, plastic only one. Equal periods give no cover, spacing or fill rule.

**Which step turns the heptagon, and which reflects it?** Write $\zeta=e^{2\pi i/7}$.
The automorphism $g:\zeta\mapsto\zeta^3$ cycles the six nonzero exponents
as $1,3,2,6,4,5$. Its square doubles the exponent and has order three;
its cube negates the exponent and is complex conjugation. Thus it is the
*generator* that is squared or cubed, not the real coordinate. On
$x=\zeta+\zeta^{-1}$, doubling is $y=x^2-2$. The heptagon law gives
$(1+x)y=-1$: this is exactly the [cubic family's third turn](../pump/unified.md),
while conjugation fixes $x$. The neighbouring powers $8=2^3$ and $9=3^2$
read $1$ and $2$ modulo seven. Their being consecutive is not needed for
the group or field calculation.

The orbit $\{1,2,4\}$ has two different readings. As *exponents* of a
root $a$ of $a^3=a+1$ in the field of eight, it gives a Fano line:
$a+a^2+a^4=0$. Its seven translates give the seven lines. In Wilson's
marked octonion basis the corresponding ordered product is
$i_1 i_2=i_4$; reversing it changes the sign. This checks incidence and
orientation for the imaginary basis units, not a clock on the whole unit
seven-sphere. As exponents of $\zeta$ over the rationals, the same orbit
gives $A=\zeta+\zeta^2+\zeta^4$. For its conjugate $B$, $A+B=-1$.
In $AB$ the zero exponent occurs three times and each other exponent once,
so $AB=2$ and $(A-B)^2=-7$. The **full** seventh-root field contains
$\sqrt{-7}$, not the real cubic `Heptagon`. The two together have degree
$3\cdot2=6$ and give the whole field. Here the degree counts independent
rational coordinates; it is not a dimension of physical space.

Fourteen adds a half-angle but no field: $\zeta_{14}=-\zeta^4$.
Twenty-one is the first *multiple of seven* that enlarges the field:
$\mathbb Q(\zeta_{21})$ has degree twelve, and its real part adds
$\sqrt{21}$ to the heptagon cubic. The [exact shell replay](../../research/phase/shell/growth.md)
checks both real angle lifts. None of this supplies a cubic decision for
`fill`: the disk's line/circle intersections are quadratic, and the
independent radius reference compares those roots by exact signs. A cubic
clock may generate sites without changing how their cells are judged.

The generator cycle, third turn, marked products and seven coefficients of
$AB$ are checked with `cargo test --locked --offline --features experimental --example pump_entry seven_clock_turn_and_mirror`.
The degree and field statements follow by the identities above, not by
numerical evaluation or a new field type.

**Modulo 3.** In characteristic 3, $(x+1)^3=x^3+1$, so $f_q(x+1)-f_q(x)\equiv1-q$. For $q\equiv1\pmod3$, the Frobenius $x\mapsto x^3=qx+1\equiv x+1$ moves each root to the next. This is the Artin–Schreier polynomial $x^3-x-1$: irreducible, with recurrence period $13=(3^3-1)/(3-1)$ because the roots' product $r(r+1)(r+2)=r^3-r=1$.

Over the integers $F(x+1)-F(x)=3x^2+3x$, and only the prime 3 clears it, because the degree is 3. The $-59$ cubic, at charge $-2\equiv1$, has the same reduction. The $-31$ cubic has the root $x=2$ modulo 3, so 3 is not inert in its field.

The shape belongs to the polynomial, not to the field: reversed plastic $x^3+x^2-1$ is irreducible modulo 3 but its Frobenius is not a unit shift.

**The cycles do not tell you which way to step.** For $f_q=x^3-qx-1$, the step on successive readings is $(x,y,z)\mapsto(y,z,x+qy)$; its inverse is $(x,y,z)\mapsto(z-qx,x,y)$. Reversing the coordinates identifies the inverse with the companion step of $x^3+qx^2-1$. It reverses every cycle, not its length. The zero vector is fixed and omitted below.

| Charge $q$ | Cycles modulo 2 | Cycles modulo 3 |
| ---: | --- | --- |
| $1$ | one of length 7 | two of length 13 |
| $-1$ | one of length 7 | one of length 2, three of length 8 |
| $-2$ | one of length 1, two of length 3 | two of length 13 |

Modulo 3 at $q=-1$, the factors are $(x+1)(x^2-x+2)$. The line has multiplier $-1$; on the plane the quadratic root satisfies $\alpha^2=\alpha+1$, hence $\alpha^4=-1$ and its order is eight.

Congruent charges give identical steps everywhere in both directions. Otherwise the forward images agree only at $y=0$, and the backward images only at $x=0$. Every charge takes $(1,0,0)$ forward to $(0,0,1)$, but the previous reading $(-q,1,0)$ distinguishes the reduced charges. `cargo test --locked --offline --example two_and_three modular_cubic_cycles` checks every nonzero state in both fields.

### The rung law on the two binary seven-clocks

The [ladder](../ladder/star.md#the-law) gives $(x-1)E_n=x^{n-2}F+R$ for $n\ge3$, with plastic's $F=x^3-x-1$ and its reversal $R=x^3+x^2-1$. Modulo two, $F$ and $R$ are the two irreducible cubics in the table above, and $FR=\Phi_7$. On either clock $x+1$ is invertible. Since $R-F=x(x+1)$, cancel $x-1=x+1$ from the ladder identity:

$$E_n\equiv x^{n-1}\pmod{2,R},\qquad E_n\equiv x\pmod{2,F}.$$

On the heptagon clock $x$ has order seven, so the reading is one exactly for $n\equiv1\pmod7$. On plastic's clock it stays at $x$. Each nonzero residue rules out its **own** cubic factor; together they show $E_n$ is coprime to $\Phi_7$ modulo two. Equivalently its integer resultant with each cubic is odd.

**No root of order $7\cdot2^k$.** Such a root would force the monic cyclotomic polynomial $\Phi_{7\cdot2^k}$ to divide $E_n$ over the integers. For $k=0$ this divisor is $\Phi_7$ itself. For $k\ge1$, $\Phi_{7\cdot2^k}(x)=\Phi_{14}(x^{2^{k-1}})$ reduces to $\Phi_7(x)^{2^{k-1}}$ modulo two, since $\Phi_{14}(x)=\Phi_7(-x)$. Either divisor contradicts the residues. This agrees with the [classification of the ladder's returns](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem): orders $1$ (rank nine only), $2,3,5,8,12,18,30$. The binary argument alone does not exclude orders such as 21 or 35.

| Rank | Unity $E_n(1)$ | Half turn $E_n(-1)$ | Heptagon's clock | Plastic's clock |
|---:|---:|---:|---:|---:|
| 8 | 1 | 1 | 1 | $x$ |
| 9 | 0 | 0 | $x$ | $x$ |
| 10 | $-1$ | 1 | $x^2$ | $x$ |

The [unity reading](../ladder/star.md#unity-reads-the-lattice-determinant) is $\det A=9-n$; the half turn is $(-1)^n\det(I+C)$ and vanishes precisely when $C$ has eigenvalue $-1$. At rank nine the numerator $x^7F+R$ reads $F+R=x(x+1)$ on both clocks since $x^7=1$. At rank eight unity, half turn and the heptagon clock all read one. The [next section](#is-the-one-at-rank-eight-octonionic) reads the hours on the lattice and says how far that agreement goes.

`cargo test --locked --offline --features experimental --example pump_entry the_rung_law_on_the_two_binary_seven_clocks` checks both congruences in integers for ranks 3–400, the period-seven return and the three table rows.

### Is the one at rank eight octonionic?

**The clock's one is, exactly. The three ones together are not one fact.** Take the octonions in the [marked basis](#what-do-the-reductions-modulo-2-and-3-share), $i_ti_{t+1}=i_{t+3}$, and the lattice $B$ of [Wilson, §2](https://webspace.maths.qmul.ac.uk/r.a.wilson/pubs_files/octoLeech1rev.pdf): half the whole vectors whose parities are a word of the eight-bit code that $x^3+x+1$ generates on the hours $i_0,\dots,i_6$, the unit taking the parity bit. It is a copy of $E_8$ with 240 roots of norm one. The **turn** $i_t\mapsto i_{t+1}$ respects the table. It fixes $1$ and $s=\tfrac12(-1+i_0+\dots+i_6)$, a root of $s^2+s+2$, and the plane it fixes is the [plane of discriminant $-7$](../leech/shell.md#does-the-same-turn-exist-at-rank-8-and-rank-32).

Proved here by listing every class of $B$ modulo $2B$:

1. **Two halves.** $s\bar s=2$, and the 256 classes are the direct sum of those of $Bs$ and of $B\bar s$, sixteen each. $Bs$ is Wilson's $L$, and $(bs)\bar s=2b$, so his two halves $Ls$ and $L\bar s=2B$ are these two carried over by the product with $s$, which commutes with the turn. Their being a direct sum is also his statement $Ls+L\bar s=L$, $Ls\cap L\bar s=2L$.
2. **One clock on each.** The turn keeps each half and fixes one non-zero class in it, that of $s$ or of $\bar s$. On $Bs$ it obeys $(x+1)(x^3+x+1)$ and on $B\bar s$ it obeys $(x+1)(x^3+x^2+1)$: plastic's clock on one half and the heptagon's on the other. So $256=4\cdot8\cdot8$: the fixed classes $0,1,s,\bar s$ and one field of eight for each clock. Two splits as $s\bar s$ exactly as $\Phi_7$ splits into the two cubics. With $s$ on the left the two laws change places, and turning backwards exchanges a law with its reversal, so which clock sits on which half is a convention.
3. **The frame of the code reads the same two laws.** The code itself turns by the heptagon's law and the whole vectors by plastic's. $B\bar s$ meets every word of the code once. $Bs$ is not the whole vectors; the two share eight classes.
4. **The rung law at the turn.** At rank eight $E_8=\Phi_{30}$ evaluated at the turn moves every class of $Bs$ one hour and fixes every class of $B\bar s$. At rank $n$ the classes the turn moves go one hour in $Bs$ and $n-1$ hours in $B\bar s$; the fixed classes stay at even rank and vanish at odd rank, since unity reads $9-n$. So what the turn moves in the heptagon's half stands still exactly when $n\equiv1\pmod7$. Rank eight is the first such rank, and being even it keeps the fixed classes too.
5. **Why one.** In whole numbers, at a seventh root of one $\zeta$, the divisors of thirty read on the dial give $\Phi_{30}(\zeta)=\zeta^{-1}(1+\zeta)^3$: the pairs $(30,15)$, $(2,1)$ and $(5,6)$ are $(2,1)$, $(2,1)$ and $(-2,-1)$ modulo seven, and $10$ cancels $3$. That is a unit, not one. Modulo two, adding one is each clock's own law: $1+x=x^3$ on plastic's and $1+x=x^{-2}$ on the heptagon's. The readings are $x^{-1}x^{9}=x^{8}$ and $x^{-1}x^{-6}=x^{-7}$. The one at rank eight is $1+2\cdot3=7$ hours, and plastic's $x$ is $3\cdot3-1=8$.
6. **Eight and nine among the classes.** 120 classes hold a root. Each non-zero class of one half makes such a class with exactly eight of the other half's sixteen, so $120=15\cdot2^3$, and the other $135=15\cdot2^3+15=15\cdot(2^3+1)$ non-zero classes hold none. Eight and nine enter there by necessity, as $2^3$ and $2^3+1$.

**What stays a coincidence.** The three ones at rank eight have three reasons: unity reads $9-8$, the half turn reads one at every even rank, and the heptagon's clock reads $x^{-7}$. No one mechanism gives all three. They share a rung because eight lies between seven and nine. The path of seven nodes inside the diagram reads exactly one at a seventh root, $1+\zeta+\dots+\zeta^7=1$, but the rung law does not inherit it: the branch node turns it into the unit of item 5. That $2^3+1$ is the square $3^2$ is arithmetic, and the nine of $9-n$ is not derived from the nine of item 6. All of this is the lattice modulo two with the table's incidence and the product by $s$. It gives no cover, spacing or fill rule.

Replay: `cargo test --locked --offline --features experimental --example pump_entry the_seven_turn_reads_both_binary_clocks_on_the_octonion_halves`.

### Which part of the Golay link is structural?

For every prime $\ell\equiv3\pmod4$, 2 is a square modulo $\ell$ exactly when 2 splits in $\mathbb Q(\sqrt{-\ell})$: both say $\ell\equiv7\pmod8$. The replay checks every such $\ell$ below 3000. A binary quadratic-residue code of prime length $\ell$ needs 2 to be a square modulo $\ell$. At $\ell=23$ it is the binary Golay code $[23,12,7]$ (MacWilliams and Sloane, *The Theory of Error-Correcting Codes*, chapters 16 and 20; the repository builds it in [`leech::golay`](../../../src/experimental/leech/golay.rs)). The code's existence is the splitting of 2, so it is structural and shared with $-31$. At $-59$, 2 is inert, and no binary quadratic-residue code of length 59 exists.

Splitting does not imply perfection at radius three. A binary radius-three ball of length 23 holds $1+23+253+1771=2^{11}$ words. At length 31 it holds $1+31+465+4495=4992$, not a divisor of $2^{31}$, so such balls cannot partition the words. Radius **one** is different: the binary $[31,26,3]$ Hamming code is perfect. Its parity-check columns are the 31 distinct nonzero five-bit vectors, so each nonzero syndrome identifies exactly one bit to flip.

The ternary Golay code $[11,6,5]$ needs 3 to be a square modulo 11, and its radius-2 ball holds $1+22+220=3^5$ words. Its field $\mathbb Q(\sqrt{-11})$ has class number one, so no unramified cubic attaches to it. Over prime-power alphabets, a nontrivial perfect code that corrects more than one error has the parameters of one of these two codes; odd-length repetition codes are the trivial ones (cited: Tietäväinen, *SIAM J. Appl. Math.* 24 (1973)).

The tie to plastic that survives is through the Mathieu group $M_{24}$, the automorphism group of the extended Golay code. Its elements of order 23 have cycle shape $1\cdot23$ on the 24 coordinates. The eta product of that shape is $\eta(z)\eta(23z)$, plastic's weight-one form (cited: Mason, *Contemp. Math.* 45 (1985); [He and McKay, table of eta products](https://arxiv.org/abs/1308.5233)).

### Do golden and plastic read together modulo two reach 24?

**Yes. Add three points to the plane of 21 and the resulting octads span the extended binary Golay code.** Modulo two, roots $a$ of golden's $x^2+x+1$ and $b$ of plastic's $x^3+x+1$ generate the field of 64 elements. Their [joint return time](../../research/cameras/algebra-atlas.md#what-binary-addresses-and-local-arithmetic-can-actually-share) is 21. The replay enumerates the finite cases of the classical constructions below.

1. **A clock of 63 and a plane of 21.** The sum $a+b$ has order 63. Call two non-zero elements one *point* when they differ by a factor $1$, $a$ or $a+1$: the points are the hours modulo 21. There are 21 lines of five points, the shifts of the hours $\{0,1,6,8,18\}$, and every two points lie on exactly one. This is the projective plane over the field of four; that it is a clock is cited (Singer, *Trans. Amer. Math. Soc.* 43 (1938)).
2. **Three sevens of three kinds.** Multiplying by $b$ moves a point six hours and splits the points into three sevens, the hours 0, 1 and 2 modulo 3. Each meets seven lines in three points and fourteen in one, a copy of the [seven-point plane of the field of eight](#what-do-the-reductions-modulo-2-and-3-share). The plane holds 360 such sevens in three kinds of 120, two being of one kind exactly when they share an odd number of points. Plastic's are one of each kind, and one hour of the clock turns the kinds in a cycle.
3. **Twenty-four points.** Add one point per kind. Take a line with all three new points (21), a six with no three points on a line and the new points of the two other kinds (168; a six is of the kind whose sevens it meets evenly), a seven with its kind's point (360), and the points on exactly one of two lines (210). These 759 octads cover every five points exactly once. Remove one new point from the 253 octads containing it: the resulting sevens cover every four of the remaining 23 points once ([Cuypers, *The Mathieu groups and their geometries*, §§5–6](https://hansc.win.tue.nl/mathieu.pdf)). Plastic's three sevens with their points are disjoint octads: $24=3\cdot(7+1)$.
4. **A turn of 21.** One hour of the clock, the new points turning with their kinds, carries blocks to blocks. The turn of 23 fixes a plane of Leech vectors of discriminant $-23$; this turn [fixes one of discriminant $-7$](../leech/shell.md#which-leech-vectors-does-a-turn-of-21-fix).
5. **Which eight goes where?** Write row $i=0,1,2$ as the hours $7i+6j\bmod21$ for $j=0,\ldots,6$, then the point of that seven's kind. Multiplication by $b$ cycles the first seven places and fixes the eighth. This [six-hour step moves 18 Leech directions and fixes six](../leech/shell.md#what-moves-when-plastic-advances-six-hours). The [coordinate table and replay](../../../src/experimental/leech/plane.rs) send the rows in order to [`Trio::first`](../leech/octad.md#a-trio-reads-the-whole-census) in the [cyclic code](../../../src/experimental/leech/golay.rs), preserving parity, coordinate sum and each row's energy.

   In this order the block sums are exactly Turyn's words $(u+x,v+x,u+v+x)$ (construction: MacWilliams and Sloane, *The Theory of Error-Correcting Codes*, chapter 18). Generate $u,v$ by $X^3+X^2+1$ and $x$ by $X^3+X+1$ as length-seven cyclic words, extending each by even parity. Adding the rows recovers $x$, so all $16^3=4096$ words are distinct. The replay checks every one in both codes. Reading $j$ backwards swaps the two generators; using the same generator for all three instead admits 42 words of weight four.
6. **Wilson's octonion triples have the same shape.** On the lattice $B$ of the [octonion section](#is-the-one-at-rank-eight-octonionic), the Leech lattice is the triples of $B$ whose pair sums lie in $B\bar s$ and whose triple sum lies in $Bs$ ([Wilson, §5](https://webspace.maths.qmul.ac.uk/r.a.wilson/pubs_files/octoLeech1rev.pdf)). Modulo $2B$ in each block these are exactly the 4,096 triples $(a+u,\;b+u,\;a+b+u)$ with $a$ and $b$ in the half of $\bar s$, where the turn obeys the heptagon's law, and $u$ in the half of $s$, where it obeys plastic's. Proved by listing the classes; it also follows from the direct sum, since pair sums in one half make the three blocks share their part in the other. The halves are not the two codes in one frame of eight bits: the halves meet in zero, and the codes share the full word. The [comparison with the marked octads](../leech/octad.md#a-trio-reads-the-whole-census) uses Wilson's $L$ coordinates instead. Replay: `cargo test --locked --offline --features experimental --example pump_entry wilsons_three_blocks_modulo_two_have_turyns_shape`.

**Verdict.** The binary laws determine the three sevens, not a unique naming of Golay coordinates. The construction works for every odd charge as in row (5). It concerns the laws modulo two, not the real numbers $\phi$ and $\rho$, and gives no cover, spacing or fill rule.

Replay: `cargo test --locked --offline --features experimental --lib leech::plane`.

### Does class field theory choose the dial's discriminants?

It forces the class numbers, not the sizes.

**Structural: 3 divides the class number.** $4q^3-27\equiv1\pmod4$ for every charge, so a squarefree value is a fundamental discriminant and equals the discriminant of the cubic's field. The Galois closure of a cubic field of fundamental discriminant $d$ is unramified over $\mathbb Q(\sqrt d)$, so 3 divides $h(d)$ (cited: Hasse, *Math. Z.* 31 (1930); argued on the [station page](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime)). The replay finds 20 squarefree values for $-30\le q\le1$, all with $3\mid h$. The class number is exactly 3 at $q=1,-1,-2$ and $-4$ (discriminant $-283$), but 18 at $q=-5$ and 27 at $q=-7$.

**Coincidence: the dial hits the three smallest.** The fundamental discriminants with $3\mid h$ begin $-23,-31,-59,-83,-87$. No charge gives $-83$, since $4q^3=-56$ has no integer solution. The dial's first three admissible charges land on the first three only because small charges give small discriminants.

### Is broken factoring special to 2 and 3?

No. In $\mathbb Q(\sqrt d)$ with $d<-4$, an integer $(a+b\sqrt d)/2$ with $b\ne0$ has norm $(a^2+|d|b^2)/4$. That norm is at least $(|d|+1)/4$ for odd $d$, and at least $|d|/4$ for even $d$. A prime below that bound which splits or ramifies therefore lies under a nonprincipal ideal: an element of norm $p$ would be rational, with a square norm. Conversely, Minkowski's bound $(2/\pi)\sqrt{|d|}$ is smaller, so a class number above one forces such a prime. The replay confirms, for every fundamental discriminant down to $-5000$, that the class number exceeds one exactly when a prime below the bound splits or ramifies.

**Control.** The discriminants with class number one are $-3,-4,-7,-8,-11,-19,-43,-67,-163$. The replay finds them through $-5000$, and Stark proved there are no others (*Michigan Math. J.* 14 (1967)). For each, every prime below the bound is inert, as in Rabinowitsch's criterion. The first failures are $-15$, where 2 splits and 3 ramifies, and $-20$. In $\mathbb Z[\sqrt{-5}]$, $6=2\cdot3=(1+\sqrt{-5})(1-\sqrt{-5})$.

**2 and 3 come first only because they are the smallest primes.** The first broken product follows the discriminant:
- At $-23$ it is $6=2\cdot3=\alpha\bar\alpha$ with $\alpha=(1+\sqrt{-23})/2$, because $(23+1)/4=6$.
- At $-31$ it is $8=2\cdot2\cdot2=\alpha\bar\alpha$.
- At $-59$ it is $15=3\cdot5=\alpha\bar\alpha$.

For each, the replay checks that every factor splits and that no integer of the field has that prime norm.

**Without 2 or 3.** In $\mathbb Z[\sqrt{-5}]$,

$$7\cdot7=(2+3\sqrt{-5})(2-3\sqrt{-5}).$$

7 splits, $x^2+5y^2=7$ has no solution, so every factor (of norm 49) is irreducible, and 7 divides neither coordinate of $2\pm3\sqrt{-5}$. The two factorizations differ.
