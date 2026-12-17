# Salem ladders toward plastic and golden

Plastic and golden are limits of Salem numbers from either side. Lehmer’s number occurs on the lower plastic ladder. A shared factor puts the same number on two ladders; it does not put both limiting numbers in the same field.

## Two ladders for each landmark

Write $P=x^3-x-1$ and $Q=x^2-x-1$, and $B^*(x)=x^{\deg B}B(1/x)$ for the reversal. The rungs are $x^mB+B^*$ (upper) and $x^mB-B^*$ (lower).

**Cited.** The Salem construction (1945) gives, for every Pisot number, Salem numbers converging to it from both sides. Boyd proved that every Salem number arises from the construction applied to some Pisot number. Both results are in [Smyth, *Seventy years of Salem numbers*](https://arxiv.org/html/1408.0195v3), which also records the identity $x^8P-P^*=(x-1)L(x)$ for the Lehmer polynomial $L$. These limits of Salem numbers are distinct from [limits within the Pisot set](../../handbook/scales.md#pisot). [A family approaching plastic](exchange.md#a-family-approaching-plastic) proves the upper plastic ladder by Rouché.

A root outside the unit circle need not be Salem: at $m=1$ the upper golden rung factors as $(x+1)(x^2-3x+1)$. The expanding root has a reciprocal conjugate but no unit-circle conjugate. Remove factors that do not belong to the expanding root before counting its modes.

**Cited.** The lower plastic ladder is the $E_n$ family. [Gross, Hironaka and McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf) give $(x-1)E_n(x)=x^{n-2}P+(x^3+x^2-1)=x^{n-2}P-P^*$, with $E_{10}$ the Lehmer polynomial. From $n=10$ on, the Salem factor of $E_n$ is a Salem polynomial.

For reflection diagrams see the [plastic identities on the ladder](../../../math/plastic/reflections.md#every-catalogued-plastic-identity-read-on-the-ladder), the [forest obstruction](../../../math/plastic/reflections.md#can-a-diagram-carry-plastics-sixth-turn) and the [ordered cycle proofs and search bounds](../../../math/plastic/reflections.md#does-a-diagram-with-a-cycle-carry-plastic).

**Cited.** [McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf), Theorem 7.6, classifies the *irreducible* Coxeter systems with $1<\beta(W,S)<\rho$: exactly $Y_{2,4,5}$ and $Y_{2,3,r}$ for $r\ge7$. Here $\beta$ is the bicolored eigenvalue, the Coxeter spectral radius for these trees. In Corollary 7.7 the infimum of $\beta$ over higher-rank systems is $\rho$; “higher rank” means at least two negative directions of the form, not merely a tree with many nodes.

### Which part of a Salem center can feed a turning packet?

Run `cargo test --locked --offline --features experimental --example pump_entry salem_trace_exchange -- --nocapture`. For the Salem factors of $E_{10},E_{11},E_{12}$, write $S(x)=x^dT(x+x^{-1})$. Remove the $x+1$ factor at eleven and $\Phi_3$ at twelve; neither belongs to the growing eigenvalue. Exact rational sign brackets give $d-1$ roots of $T$ in $(-2,2)$ and one $y_*>2$, with no roots left over. Here all three Salem factors have degree ten.

On tick $n$, the companion trace $t_n$ is an integer. With $D_0=2$, $D_1=y$, $D_{n+1}=y D_n-D_{n-1}$, the negative sum of the rotation contributions is exactly $D_n(y_*)-t_n$ in $\mathbb Z[y_*]$. The replay prints its coefficients modulo $T$ for ticks 0–12 and checks the integer trace independently by Newton identities and companion powers. Each unit pair contributes at most 2 in absolute value, so the negative rotation sum is bounded by $2(d-1)=8$. For $n>0$, adding $\lambda^{-n}<1$ gives $|\lambda^n-t_n|<9$. At $n=0$ equality holds: $t_0=10$ and $\lambda^0=1$. This is a trace identity, not a positive budget or a channel between embeddings.

To actually exchange a packet, use the three-beat factor $B=\Phi_3$ of $E_{12}$ as the marked port. Advance both centers by multiplying by $x$ in their respective quotients, then add the source remainder modulo $B$ to the receiver $\mathbb Z[x]/B$. The receiver starts empty. From source preparations $a+bx$, every partner residue is reachable: 4, 9 and 25 states modulo 2, 3 and 5 respectively, versus just zero with the edge cut. A source consisting solely of the same turning packet reaches the identical set. A pure Salem perturbation in the native source is a multiple of $B$, so the port is blind to it at all strides. Lehmer, the stripped $E_{12}$ law, the $E_8$ turning law and the golden law are all coprime to $B$; none admits a nonzero rational relay into this marked port that commutes with the tick.

The one-way packet addition leaves both diagonal ticks unchanged, so the composite law is their product and its trace sums are additive. Matching a real expanding rate, or belonging to the same plastic ladder, supplies neither a shared factor nor a launch rule. This obstruction is for a commuting relay, not an arbitrary cross-coordinate impulse; compare the [native rung's boost and interior coordinates](../../../math/ladder/star.md#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane).

### Can a stride open a relay that the native tick forbids?

Yes, for a marked $E_8$ source and a three-beat receiver. On native ticks the source law is $\Phi_{30}$ and the receiver law is $\Phi_3$, so a commuting relay is zero. Read both clocks every ten native ticks and the receiver still advances by one turn, since $10\equiv1\bmod3$. The source becomes four copies of the same rational two-dimensional rotation: its characteristic law is $\Phi_3^4$, but its annihilator is $\Phi_3$, not its fourth power.

In the integral cyclic basis $v,Cv,\ldots,C^7v$ of the marked $E_8$ simple-root lattice, write $z=C$, $\omega=z^{10}$ and $\eta=z^3$. Then $z=-\omega\eta^2$, $\Phi_3(\omega)=0$ and $\Phi_{10}(\eta)=0$. Reduce in the basis $1,\eta,\eta^2,\eta^3$ over $\mathbb Z[\omega]$ and read the constant $\eta$ coefficient. This projection commutes with $C^{10}$ and the receiver tick at those marks. The native states $1$ and $z^{10}$ read as $1$ and $\omega$, so the integral image is all of $\mathbb Z[\omega]$, of index one. No denominator or rational-lattice assumption is needed.

Allow one exchange at physical tick 10, then let the receiver evolve until tick 30. Against an edge cut, it adds 3, 8 and 24 nonzero states modulo 2, 3 and 5. The relay does not recover the intermediate marks: zero and $\eta$ agree at physical ticks 0, 10, 20 and 30; their tick-2 readings differ by $-\omega^2=1+\omega$. These are observations of a finite turning source, not evidence of a transferred Salem stretch. Replay the native basis and edge controls with `cargo test --locked --offline --features experimental --example pump_entry e8_stride_packet_relay -- --nocapture`.

## Which ladder can reach supersilver?

Let $\beta$ be the real root of $P=x^3-2x^2-1$. Both critical values are negative, $2<\beta<9/4$, and the other two roots are conjugates of modulus $1/\sqrt\beta$. Use the lower Salem construction $D_n=x^nP-P^*$ with $P^*=1-2x-x^3$. For $n\ge3$, $D_n(1)=0$, $D'_n(1)=4-2n<0$, and $D_n(\beta)=-P^*(\beta)>0$. Hence there is a root $1<r_n<\beta$.

It is the **only** exterior root, counting multiplicity. On $|x|=1$, $|P^*|=|P|>0$, so for $0\le t<1$ Rouché gives $x^nP-tP^*$ the same interior root count as $x^nP$: all but one. Continuity as $t\uparrow1$ precludes a second strictly exterior root. Anti-reciprocity gives the interior root $1/r_n$; all others lie on the circle. Every monic irreducible factor has unit constant, so the factor containing $r_n$ must contain $1/r_n$ too. It cannot be quadratic: $2<r_n+1/r_n<3$. Thus $r_n$ is Salem; the remaining factors are cyclotomic by Kronecker. This is the classical construction cited above, not a new star family.

At the root $D_{n+1}(r_n)=(r_n-1)P^*(r_n)<0$, hence $r_{n+1}>r_n$. Now $P(r_n)=r_n^{-n}P^*(r_n)\to0$: the limit is $\beta$. The exact divisions and rational sign checks below separate repeating turns from the growing factor.

| $n$ | All cyclotomic factors (with multiplicity) | Bracket for $r_n$ |
|---:|---|---|
| 3 | $\Phi_1\Phi_2$ | $(7/4,2)$ |
| 4 | $\Phi_1\Phi_4$ | $(2,17/8)$ |
| 5 | $\Phi_1\Phi_2\Phi_3$ | $(17/8,35/16)$ |

Already $D_4(2)=11-2^4<0$, so the fourth rung exceeds the [unweighted three-arm ceiling](../../../math/ladder/trees.md#can-three-arms-pass-2). The [broom](../../../math/ladder/trees.md#which-tree-reaches-supersilver) realizes the lower ladder without edge weights. Start with $m+1$ two-node arms at a hub and grow a path of $r$ nodes from the inner node of one arm. For $P_m=x^3+ux^2-1$, $u=-m$, its Coxeter law is
$$ (x-1)C=\Phi_2\Phi_3^{m-1}(x^{r+2}P_m-P_m^*). $$

To see the factorization, write $A_j=(x^{j+1}-1)/(x-1)$ for the path law. Removing the hub leaves $m$ copies of $A_2=\Phi_3$ and one $A_{r+2}$. The vertex expansion gives $C=\Phi_2\Phi_3^{m-1}[(\Phi_3-mx)A_{r+2}-x\Phi_3 A_r]$; substituting the path laws gives the identity. The ceilings for $m=1,2,3$ are respectively Narayana ($1.46557$), supersilver ($2.20557$), and the reciprocal of the charge $-3$ rest ($3.10380$).

**Matching only the rate.** On three identical infinite paths, give just the three hub edges weight $g>0$. Take hub amplitude 1 and amplitude $gq^j$ at depth $j\ge1$. The tail requires $\mu=q+q^{-1}$; the hub requires $\mu=3g^2q$. A decaying positive mode exists for $3g^2>2$, with stretch $\lambda=q^{-2}=3g^2-1$. Choosing $g^2=(1+\beta)/3$ **uses** supersilver; it does not construct its integral law.

Cut each arm at depth $L$. At each tip the truncated vector lacks one neighbor of amplitude $gq^{L+1}$. Pairing the residual with the positive finite Perron vector gives $\mu_L<\mu$; the truncated vector's Rayleigh quotient gives
$$0<\mu-\mu_L\le\frac{3g^2q^{2L+1}}{1+3g^2\sum_{j=1}^Lq^{2j}}.$$
For a lower endpoint above 2, apply the increasing map $u\mapsto((u+\sqrt{u^2-4})/2)^2$ to both endpoints to bracket the finite stretch. For $g=1$ the limit is 2, not supersilver. Replay: `cargo test --locked --offline --features experimental --example pump_entry supersilver_limit`.

## Which law does a marked end repeat?

The **mark**, not just the number of nodes, selects the law. Write $L^*(x)=x^{\deg L}L(1/x)$ without making it monic. In the table $T_{p,q,k}$ counts the hub in each arm length: there are $p-1,q-1,k-1$ nodes beyond it. The identity in **every** row is $(x-1)C=x^{k+1}L-L^*$, including finite and affine rungs. Only the first row tends to plastic.

| Family | Fixed forward law $L$ (the return is $-L^*$) | Minimal polynomial of the limiting stretch |
|---|---|---|
| $T_{2,3,k}$ | $x^3-x-1$ | $x^3-x-1$ |
| $T_{2,4,k}$ | $(x+1)(x^3-x^2-1)$ | $x^3-x^2-1$ |
| $T_{3,3,k}$ | $(x^2+x+1)(x^2-x-1)$ | $x^2-x-1$ |
| $T_{2,5,k}$ | $x^5-x^3-x^2-x-1$ | same quintic |
| $T_{3,4,k}$ | $x^5-x^3-2x^2-2x-1$ | same quintic |
| $T_{2,2,k}$ | $x^2-1$ (finite $D$ rungs, no growth) | $x-1$ |
| $T_{3,5,k}$ | $x^6-x^4-2x^3-2x^2-2x-1$ | same sextic |
| $T_{4,4,k}$ | $(x+1)(x^2+1)(x^3-x^2-x-1)$ | $x^3-x^2-x-1$ |
| $T_{4,5,k}$ | $x^7-x^5-2x^4-3x^3-3x^2-2x-1$ | same septic |
| $T_{5,5,k}$ | $(x^4+x^3+x^2+x+1)(x^4-x^3-x^2-x-1)$ | $x^4-x^3-x^2-x-1$ |

This covers every pair $2\le p\le q\le5$. The finite $T_{2,2,k}$ has radius 1 for every rung. The nine expanding endpoints are certified by exact cyclotomic division and a Pisot root count in `cargo test --locked --offline --features experimental --example pump_entry golden_pisot_ladders`.

**Two marked ends, still one delay.** Now $k$ counts the *intervening* nodes; $k=0$ is a direct join. For an end with polynomial $B$, deleting its marked node gives $\widehat B$. Extract $B-\widehat B=x^s L$; reciprocity then gives $x\widehat B-B=-L^*$. These entries cover *every* vertex of $A_m$ and $B_2$, not only inequivalent small examples. Write $S_j=1+\cdots+x^j$, with $S_0=1$.

| Mark | $s$ | $L$ | Limit contributed by this end |
|---|---:|---|---|
| End vertex of $A_m$ (including $m=1$) | $m$ | $1$ | $1$ |
| Interior of $A_m$, leaving arms $a,b\ge1$, $a+b=m-1$ | $1$ | $P_{a,b}=(S_m-S_a S_b)/x$ | largest root of $P_{a,b}$; $1$ when $a=b=1$ |
| Either vertex of $B_2$ | $1$ | $x-1$ | $1$ |

For any pair of rows with entries $(s,L),(t,M)$, the complete lookup rule is
$$ (x-1)C_k=x^{k+1+s+t}LM-(LM)^*. $$
This is [Gross–Hironaka–McMullen, Props. 4.2 and 4.4](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf), not a new presentation of the reflection group. An end vertex supplies only delay; a $B_2$ end supplies $x-1$, whose reversal is $1-x$. Cancelling it gives the [opposite-sign plastic row](#which-end-flips-the-sign) if the other mark leaves arms $1,2$.

The limiting radius is the **larger** of the two end limits, not their product: outside the closed unit disk division by the delay power gives locally uniform convergence to $LM$. Each outside zero attracts zeros with multiplicity, and none can escape to infinity (the monic blends have uniformly bounded coefficients). If neither end grows, the limiting radius is 1, minimal law $x-1$. Otherwise take the winning end's $P_{a,b}$ with all cyclotomic factors removed, counting multiplicities; this gives its minimal Pisot polynomial. Indeed the one-ended stars have at most one root outside the unit disk (the positive arms leave at most one negative Cartan direction; use [McMullen, §5–7](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf)). The same root-count bound passes to their limit. A unit-circle conjugate of its expanding root would force a reciprocal irreducible factor and hence a common off-circle zero of $B-\widehat B$ and $x\widehat B-B$, impossible since $B=S_m$ has only unit roots. All remaining monic factors are cyclotomic by Kronecker, as the constant term is nonzero. Thus the two-ended limit is plastic exactly when one end leaves arms $1,2$ and the other contributes no larger root. Equal expanding end laws can occur twice in $LM$; that is not a repeated factor in the *minimal* polynomial.

**Two independent delays.** Moving the two ends apart is not the same as growing *two arms*. Keep one arm at one node and vary the other two lengths $b,r\ge1$ independently. Substitution of $(x-1)P_{1,b}=x^b(x^2-x-1)+1$ in the one-arm formula gives
$$ (x-1)^2 C=x^{r+b+2}(x^2-x-1)+x^{r+2}+x^{b+2}+1-x-x^2. $$
Equal sums $b+r$ need not give equal polynomials. As both lengths tend to infinity, the normalized polynomial tends to $x^2-x-1$ outside the disk, and the stretch tends to golden. Holding $b=2$ instead gives plastic. This illustrates the [Salem (1945) construction and Boyd's limit-point questions](https://arxiv.org/html/1408.0195v3#S3.SS1), not a classification of Salem limit points; see also Hironaka, *Salem–Boyd sequences and Hopf plumbing* (2006).

**Independent integer check.** In black/white order let $U,V$ be the two off-diagonal adjacency blocks (opposite Cartan entries $-1,-2$ on a double edge). The reflection products have blocks $\left(\begin{smallmatrix}-I&U\\0&I\end{smallmatrix}\right)$ and $\left(\begin{smallmatrix}I&0\\V&-I\end{smallmatrix}\right)$. A block row operation on $xI-w$ gives diagonal blocks $(x+1)I$ and off-diagonal blocks $-xU,-V$ up to simultaneous sign changes. On a tree only disjoint edge transpositions occur in this determinant: an unused vertex contributes $x+1$, a used edge $-xU_{ij}V_{ji}$. The [Rust witness](../../../../examples/pump_entry/decorated_paths.rs) uses that determinant, not the delayed polynomial, on the five named stars for $1\le k\le20$, and on every unordered pair of marks from $A_1,\dots,A_6,B_2$ for $0\le k\le20$. The deletion identity above covers arbitrary $m$; the finite replay also checks unequal and coincident arm delays.

### Which cubic laws come from a weighted seed?

Take a four-node path with successive edge products $a,b,c\ge0$, and mark node 2 (counting from 1). An edge product is the product of its two opposite reflection coefficients; zero means the edge is absent. These are real weighted reflections, not necessarily maps of an integer root lattice. Write $B$ for the seed's characteristic polynomial and $\widehat B$ for the polynomial after deleting the mark. The matching determinant above gives
$$
B=(x+1)^4-(a+b+c)x(x+1)^2+acx^2,\qquad
\widehat B=(x+1)^3-cx(x+1).
$$
Compare $B-\widehat B=xL_{u,v}$ with the [signed cubic](../../../math/pump/unified.md) $L_{u,v}=x^3+ux^2+vx-1$. The weights satisfy $a+b=2$, $c=1-u$ and $ac=2-u+v$. For $u<1$, exactly $u-2\le v\le -u$ is possible, with unique weights
$$a=\frac{2-u+v}{1-u},\qquad b=\frac{-v-u}{1-u},\qquad c=1-u.$$
At $u=1$ only $v=-1$ works, and every $c=0,\ a+b=2$ gives it. No $u>1$ is possible with nonnegative edge products. The slice $u=0$ gives $(2+v,-v,1)$, including the ordinary plastic seed at $v=-1$.

For either mark write $L=(B-\widehat B)/x$. Reciprocity gives $x\widehat B-B=-L^*$, so $(x-1)B=x^2L-L^*$. After appending one unit-edge node the determinant is $(x+1)B-x\widehat B=xB-L^*$. Each further leaf satisfies the path recurrence, giving the rank-$n$ law
$$(x-1)E_n=x^{n-2}L-L^*.$$
This extends the reflection law, not the Newton trajectory.

**Move the mark, rather than reverse the law.** Attaching at node 3 interchanges $a$ and $c$ in the deleted polynomial but leaves $B$ alone. The new law is $L+(a-c)(x+1)$. It leaves the plane of cubics with constant $-1$ unless $a=c$, in which case nothing changes. Reversing the pump law, by contrast, takes $(u,v)$ to $(-v,-u)$ and keeps the constant term $-1$.

The seeds $(1/2,3/2,0)$ and $(3/2,1/2,0)$ both give $L_{1,-1}$ at node 2, so their whole ladders agree there. At node 3 their laws differ by $x+1$ (second minus first). The bare seed still cannot distinguish them: the two contributions of $x+1$ cancel at rank 4. One appended node is enough: the difference of the rank-5 lap polynomials is $x^2(x+1)$.

Run `cargo test --locked --offline --features experimental --example pump_entry either_mark_closes_the_correct_seed_law` for exact local reflection sweeps at ranks 4–8, including both marks of an asymmetric fractional seed and both collapsed seeds.

## Which end flips the sign?

**Both plastic ladders have a reflection diagram.** Keep the near end and the cubic fixed. A free unweighted path gives the [usual $E_n$ sweep](../../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem). Giving the far end a double edge instead yields the *opposite* sign. Write $F=x^3-x-1$ and $R=-F^*=x^3+x^2-1$. This second sweep has characteristic polynomial

$$P_m=x^mF-R=x^mF+F^*.$$

Here $m$ is the **delay**, not the rank: the new lattice has $m+3$ sites. For $m\ge2$, draw a four-site path $A_4$. Attach a tail of $m-1$ new sites to its second site. Only the last edge of the tail has Coxeter label 4 (Cartan entries $-1,-2$); all other edges have label 3. One tick applies each simple reflection once. This gives an integer action; it is not a Newton step.

**Derivation.** Use [Gross–Hironaka–McMullen, Propositions 4.2 and 4.4](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf). A hat deletes the marked site. For the pointed $B=A_4$ above, $B-\widehat B=xF$ and $x\widehat B-B=R$. At the other end choose $C=B_2$, with $C=x^2+1$, $\widehat C=x+1$. Hence $C-\widehat C=x(x-1)$ and $x\widehat C-C=x-1$. With $k$ path sites between the marked ends, the decoration formula becomes

$$ (x-1)\det(xI-w)
=x^{k+1}(xF)x(x-1)-R(x-1)=(x-1)P_{k+3}. $$

At $m=3$ the ends are joined directly. At $m=2$ the double edge attaches directly to $A_4$: leaf expansion gives $(x+1)B-2x\widehat B=(x+1)(x^4-x^3-x^2-x+1)$. Thus the [shared quartic and its alternating component](#does-the-parent-supply-its-own-alternating-clock) were already visible in a rank-five lattice. The remaining positive case $m=1$ is a four-site path with edge labels $3,4,4$: its matching expansion is $(x+1)^4-5x(x+1)^2+2x^2=P_1$. At $m=0$ the leading and constant terms cancel: $P_0=-x(x+1)$, **not** a Coxeter polynomial or a Salem rung. Reversal at formal grade 3 still fixes it; reversal at its actual degree does not.

For $m\ge1$, reversal at degree $m+3$ exchanges $x^mF$ and $F^*$, so the forward recurrence also runs backwards. At the positive zero $\rho$ of $F$, $P_m(\rho)=-R(\rho)<0$. Its growing root lies **above** plastic, unlike the $E_n$ root; as the delay grows the equation there is $F(x)=x^{-m}R(x)$. This is a diagram realization of the classical [Salem construction](https://arxiv.org/abs/1408.0195), not a claim of priority, an identification of whole groups, or a proof that two integral operators with the same spectrum are conjugate.

**Exact factor table, compressed by common factors.** For each $1\le m\le30$ start with $C_m=1$ and multiply **every** matching row. The Salem factor is exactly $(x^mF-R)/C_m$, of degree $m+3$ minus the indicated deductions. The one-pair root certificates are given [above](#two-ladders-for-each-landmark).

| Delays $m$ | Factor of $C_m$ | Deduct |
|---|---|---:|
| every even $m$ | $\Phi_2$ | 1 |
| 7, 15, 23 | $\Phi_8$ | 4 |
| 10, 22 | $\Phi_{12}$ | 4 |
| 14 | $\Phi_{18}$ | 6 |
| 21 | $\Phi_{30}$ | 8 |

For example $P_{10}/(\Phi_2\Phi_{12})$ has degree 8, while $P_{30}/\Phi_2$ has degree 32. These are exhaustive finite rows, not an extrapolation. `cargo test --locked --offline --features experimental --example pump_entry salem::upper` compares the characteristic coefficients from the actual local reflections with the delayed taps and divides out every possible cyclotomic factor through degree 33. `joining::plastic_return_next` needs only five tap accesses regardless of rank; retaining the history still costs $m+3$ samples.

## Star trees and their limits

$Y(p,q,r)$ is the tree with three arms joined at one node; the arms have $p$, $q$ and $r$ nodes, counting the shared center, so $Y(2,3,5)=E_8$.

**Proved.** Write $[s]=1+x+\cdots+x^{s-1}$. For fixed $p,q\ge2$, put $U=[p][q]$, $V=[p-1][q]+[p][q-1]$ and $A=U-V$. The arm identity, valid for all $r\ge2$, is

$$
 C_{r+1}-xC_r=A^*,\qquad (x-1)C_r=x^{r+1}A-A^*.
$$

To see why, order the tree vertices by color, with edge matrix $B$ between colors. Multiplying the two color reflections and eliminating the $BB^\mathsf{T}$ block gives a characteristic determinant with diagonal entries $x+1$ and off-diagonal blocks $-xB,-B^\mathsf{T}$. A tree has no cycles, so a determinant term selects disjoint edges (each contributes $-x$) and unmatched vertices (each contributes $x+1$). A path of $s-1$ vertices therefore contributes $[s]$, by the endpoint recurrence $[s+1]=(x+1)[s]-x[s-1]$. Splitting on whether the center is unmatched or matched to one of the three arms gives $C_r=((x+1)U-xV)[r]-xU[r-1]$. Substituting $(x-1)[s]=x^s-1$ yields the identities above, since $A^*=U-xV$.

The exponent is $m=r+1$: the lower plastic rung at index $m$ corresponds to $Y(2,3,m-1)$, so $m=8$ gives $Y(2,3,7)$. The polynomial identity alone does **not** guarantee a Salem number; for example $(2,2)$ gives $A=x^2-1$, with no expanding limit.

**Proved.** For $(2,q)$ the formula gives $A_q=x^q-[q-1]$, hence $(x-1)A_q=x^{q-1}Q+1$. For every $q\ge3$, $A_q$ has exactly one positive root $\lambda_q>1$ (one sign change and $A_q(1)<0$). It is Pisot: on the unit circle $|Q(e^{it})|^2=1+4\sin^2 t$. For $0\le a<1$, Rouché's theorem gives $x^{q-1}Q+a$ precisely one root outside the circle, as for $a=0$. By continuity at $a=1$ there cannot be a second root strictly outside; the only possible circle roots are $1$ and $-1$, neither a conjugate of $\lambda_q$.

Since $A_{q+1}=xA_q-1$, the positive roots increase from $\lambda_3=\rho$. At each root $Q(\lambda_q)=-\lambda_q^{1-q}$, so $\lambda_q<\phi$ and $|Q(\lambda_q)|\le\rho^{1-q}\to0$. Thus the roots increase to $\phi$.

### Can unequal partners ring identically at a shared hub?

Take two positive arm lengths $m,n$, and observe the actual hub after each two-color lap (hub color first). The [near-end recurrence](../../../math/ladder/observation.md#integer-recovery-on-a-marked-coxeter-star) recovers each detached arm from its near-end tape; on an arm of length $j$ the tapes range over exactly $\ker P_j(S)$, with $P_j=(x^{j+1}-1)/(x-1)$. For a silent hub the tapes must be $u,-u$; conversely these opposing detached solutions keep the coupled hub silent. Thus $u$ lies in the intersection, the kernel of $\gcd(P_m,P_n)$ by Bézout. Over the reals the common roots are the nontrivial roots of unity of order dividing both $m+1$ and $n+1$. The hidden dimension is **$\gcd(m+1,n+1)-1$**. A half-lap hub tap merely repeats a value: the second color never updates that node.

For lengths 2 and 5, initialize only the first arm at $(1,1)$ or only the second at $(1,1,0,-1,-1)$, in near-to-far order. Both preparations give the **same nonzero** center tape; their difference is silent there but nonzero at the first branch tap. The two-dimensional ambiguity is the shared period-three motion, not one entirely invisible partner. Lengths 1 and 3 share just the alternating motion (zero adjacency mode); lengths 2 and 4 share none, so in exact arithmetic even the single hub eventually distinguishes every start. Replay `cargo test --locked --offline --features experimental --example pump_entry unequal_arms`: it measures the center on the full coupled Cartan sweeps, rather than building a readout that discards either input.

### When can a twin-arm checkpoint discard two words?

For $T(2,2,c)$, reflect the hub and even depths first, then the odd depths. Keep the hub, the whole long arm, and the sums $s_N,s_F$ of the two labelled near and two labelled far coordinates. The hub reads $s_N$ once; the summed far update is $s_F'=s_N-s_F$, and the summed near update is $s_N'=2h'+s_F'-s_N$. The long arm only needs the updated hub $h'$. Thus even starts with opposite arm tilts give the same reduced state and the same hub tape under a shared hub drive.

If a checkpoint must restore labels, keep the initial signed differences $(d_N,d_F)$ and the elapsed lap modulo three. The differences evolve by $(d_N,d_F)\mapsto(-d_F,d_N-d_F)$, so the phase selects the current pair without evolving it every tick. At either depth restore $(s+d)/2,(s-d)/2$ only if $s$ and $d$ have the same parity. Equal arms supply $d=0$, which does not lift an odd sum. A sum or difference of two signed words may need an extra bit. This reduction preserves the specified hub readout; it is not a full-state checkpoint on its own or a measured storage or speed improvement.

Replay `cargo test --locked --offline --features experimental --example pump_entry twin_arm_checkpoint`.

### When does joining several infinite leads create a bound mode?

Attach a hub to identical semi-infinite unit-weight paths with first-edge weights $g_i\ge0$. Write $S=\sum_i g_i^2$. At every depth the hub couples only to the arm combination parallel to $g$; combinations perpendicular to $g$ have no hub signal and evolve as free paths. A hub pulse therefore gives the same hub tape for any such geometry with the same $S$, even if the number of arms differs. Individual arm taps can distinguish them.

For an adjacency mode above the path band $[-2,2]$, normalize the hub to one and write arm $i$ at depth $j$ as $g_i z^j$. Square summability requires $0<z<1$. The path gives $\mu=z+z^{-1}$, while the hub gives $\mu=Sz$. There is a unique positive bound eigenvalue exactly when $S>2$. Bipartite sign reversal gives its negative partner, and together they give **one** two-color lap pair $S-1,(S-1)^{-1}$, not one pair per arm. Two unit arms only reach the threshold; three unit arms give the pair $2,1/2$. Choosing $S=1+\rho$ instead gives the plastic pair.

At $S=2$ the infinite profile is bounded but constant along every coupled tail, so it is not a square-summable mode. A common finite cut at depth $L$ has a different threshold: at $\mu=2$ the zero beyond the tip forces the profile $g_i(1-j/(L+1))$, and the hub balance is $S=2(L+1)/L$. In particular, three unit arms of depth two have a unity shear, but extending them gives a bound pair. The finite [rank-nine unity shear](../../../math/ladder/growth.md#what-leaks-out-of-the-leading-pair-as-a-rung-is-coupled-in) and the infinite threshold resonance are different objects. With six equal unit leads the pair is $5,1/5$ and five arm combinations are dark at the hub. The number of modes seen at a port is not a count of geometric dimensions.

Replay `cargo test --locked --offline --features experimental --example pump_entry junction -- --nocapture`. It checks the finite thresholds by eliminating each path from its tip, advances both bound modes by local reflections before the cut can affect the probes, and compares a dark arm excitation and two different geometries with identical hub tapes.

**A change at a branch and its return to the hub are different reads.** Use adjacency moments $A^t$ on two equal unit paths from a shared hub. Exchanging the branches commutes with $A$. Swapped starts therefore have identical hub tapes, while their opposite interior reads distinguish them. A branch difference can keep evolving with the hub silent. A hub pulse starts in the symmetric sector and cannot excite that branch difference.

Now add an on-site term $\delta\ne0$ on one branch at depth $L$ and repeat the same hub pulse. In the walk expansion of $A^t$, a changed term must use the new self-edge. To change the read at that site takes at least $L$ edges out and one self-edge: the first changed moment is $L+1$. To change the hub read also takes $L$ edges back, so it first changes at $2L+1$. At either first moment the route is unique and the difference is exactly $\delta$ on unit edges. No hub change before then is a causal delay, unlike the exact blindness of a symmetric hub to an antisymmetric start.

Replay `cargo test --locked --offline --features experimental --example pump_entry junction_remote_detuning -- --nocapture` for two depths and both detuning signs, using local integer updates independent of the walk count. A moment here counts applications of a graph operator, not physical time.

### Can two centers communicate at the plastic limit?

**A matched rate is not a wire.** Take the star with one short arm of one edge, one of two edges, and one semi-infinite arm. Ask for a *stationary* adjacency mode: at every vertex the neighbors sum to $\mu$ times its amplitude. Set the center to one and the long arm to $t^j$ at distance $j$, with $0<t<1$. The path gives $\mu=t+t^{-1}$. The first sites on the short arms have amplitudes $1/\mu$ and $\mu/(\mu^2-1)$. The center balance is therefore
$$t^{-1}=1/\mu+\mu/(\mu^2-1),\qquad t^6+t^4=1.$$
Thus $t=\rho^{-1/2}$, where $\rho^3=\rho+1$. This is a localized mode: at every step away from the center its squared amplitude falls by $1/\rho$. The adjacency parameter is **$\mu$**, not the Coxeter multiplier $\rho$.

**The finite mode converges in a shared state space.** Embed the finite star with $c$ long-arm sites by keeping the same hub and short arms and putting zeros beyond the tip. For its growing lap multiplier $\lambda_c>1$, set $z_c=\lambda_c^{-1/2}$ and $\mu_c=z_c+z_c^{-1}$. The hub-normalized adjacency profile on the long arm is
$$a_j^{(c)}=\frac{z_c^j-z_c^{2(c+1)-j}}{1-z_c^{2(c+1)}}\qquad(0\le j\le c).$$
It is the unique two-exponential solution with $a_0=1$ and $a_{c+1}=0$. For the growing lap state $v_c$, keep the even depths and multiply each odd depth by $\mu_c/(1+\lambda_c)=z_c$. Use the same convention at infinity with $z=\rho^{-1/2}$ to get $v_\infty$.

The [fixed-charge gap](../../../math/ladder/star.md#fixed-charge-or-a-charge-shrinking-with-rank) gives $z_c-z=O(z^{2c})$. The geometric sequences $z_c^j,z^j$ therefore differ by $O(z^{2c})$ in $\ell^2$: the derivative sequence $j y^{j-1}$ has bounded norm on any closed range of $y$ strictly below one. The short-arm amplitudes and parity factors change by the same order. On the retained sites the reflected term has norm $O(z_c^{c+2})=O(z^c)$ by the geometric sum and $c(z_c-z)\to0$; the denominator correction is smaller. The missing infinite tail also has norm of order $z^c$, and it alone bounds the error from below. Thus fixed-site convergence is $O(z^{2c})$, while $\|v_c-v_\infty\|_2$ is bounded above and below by positive multiples of $z^c$. This concerns one normalized line in a shared coordinate space, not convergence of the whole lap operator. Replay `cargo test --locked --offline --features experimental --example pump_entry plastic_bound` for the native lap residual, both errors, and the separate contour and pulse check below.

**A moving contour is not a fresh signal.** Fix the clock: one lap reflects odd depths first, then even depths, including the center. If the adjacency profile above is $a$, a Coxeter mode with multiplier $\lambda\in\{\rho,\rho^{-1}\}$ uses $a$ on even depths and $\mu a/(1+\lambda)$ on odd depths. The odd reflection multiplies the odd profile by $\lambda$; the even reflection then does the same to the even profile because $\mu^2=(1+\lambda)^2/\lambda$.

Writing $u_j(k)$ for the tail amplitude after $k$ laps, on either fixed color $u_{j+2}(k)=u_j(k)/\rho$. The expanding mode therefore obeys $u_{j+2}(k+1)=u_j(k)$: an equal-amplitude contour moves out by **two edges per lap**, not by multiplying its distance by $\rho$. The contracting mode obeys $u_j(k+1)=u_{j+2}(k)$ and its contour moves inward. Both profiles are already nonzero at the far probe before any lap.

With only a unit center pulse at lap zero instead, each half-step can extend its support by at most one edge. At depth six the prepared mode is nonzero after two laps, but the fresh pulse reads zero; its first arrival is $+1$ at lap three. A cut ending at depth six agrees through arrival and changes the read one lap later, when the absent seventh site would have sent a contribution back. Replay `cargo test --locked --offline --features experimental --example pump_entry plastic_bound_contour` for this contrast. The mode check uses the infinite profile restricted to a long cut and probes only before the cut can affect them; it does not identify an exact finite-star eigenstate or a physical speed.

**Subtract the bound pair with two taps.** On either color both localized modes satisfy $u_{j+2}=u_j/\rho$, so the full-lap read $D=x_{j+2}-\rho^{-1}x_j$ is zero on every mixture of them, at every lap. The weights $1$ and $-\rho^{-1}=1-\rho^2$ lie in $\mathbb Z[\rho]$, and so does every entry of both modes. Because $\mu^2-1=\rho^4$, $1+\rho=\rho^3$ and $1+\rho^{-1}=\rho^2$, each entry is a power of $\rho$, so the replay is exact.

Mark the taps at depths 6 and 8 and cut the tail at depth 40. Add a unit center pulse to any mixture of the two modes: for 16 laps the read is exactly the pulse's own. It is zero before the pulse arrives, $-\rho^{-1}$ at lap three, and a smaller oscillating remainder afterwards. Meanwhile the near tap itself grows like the expanding mode that the pulse also excites. A cut at depth $n$ is first felt by the read at lap $n-3$, which bounds the comparison horizon.

Two controls keep this from being a permanent cancellation:
- A gain of $3/4$ leaves the mode itself, multiplied by $\rho^{\pm1}$ every lap.
- The growing mode of a finite star (cuts from 8 to 30 sites, growth below $\rho$) reads nonzero, shrinking as the cut moves out. No finite native mode is cancelled exactly.

The integer time filter $F(S)R(S)=S^6+S^5-S^4-3S^3-S^2+S+1$ also removes the pair at one tap, but it needs seven aligned laps. The two-tap read is a spatial subtraction at one fixed lap, not a golden or plastic time scheduler. It recovers no state and changes no dynamics. It is a new candidate, not an identification of the historical triple. Replay `cargo test --locked --offline --features experimental --example pump_entry tail_read`.

**A passive spring realization (model, not measured hardware).** Put a mass $m$ at each vertex, a scalar spring $\kappa$ along each edge, and a spring $k_0-\kappa\deg(j)>0$ from each mass to ground. Then $m\ddot x=-(k_0 I-\kappa A)x$, where $A$ is adjacency. Ordinary modes of the long lead have $\mu=2\cos k$; its band is $(k_0-2\kappa)/m\le\omega^2\le(k_0+2\kappa)/m$. The localized profile above has $\mu>2$, and alternating its sign on successive depths gives the partner at $-\mu$. One frequency is below the band and the other above it. Neither displacement grows in physical time. The conserved energy is the sum of kinetic energy, $\kappa(x_i-x_j)^2/2$ on each edge, and $(k_0-\kappa\deg j)x_j^2/2$ at each ground spring.

Run `cargo run --features experimental --example pump_entry -- --springs` for $m=1$ kg, $\kappa=1$ N/m and $k_0=4$ N/m. The rank-9 cut (long arm of length 5) puts the two modes at the band edges; the rank-36 cut puts them outside. A plain path with the same number of masses stays inside: its extreme adjacency eigenvalues are $\pm2\cos(\pi/(n+1))$. The replay reports the gaps in rad/s, two signed tail amplitudes relative to a 1 mm hub, and the energy. A hardware test would need both a resolvable frequency gap and this spatial profile: a single spectral line at the hub does not establish localization.

**A weighted telescope can retain a boundary at infinity.** Read one color at depths $0,2,\ldots,2N$, so the matched ratio per reading is $r=t^2=1/\rho$. Define the local contrast $d_j=a_{j+1}-ra_j$. After weighting it is a difference of consecutive normalized readings; hence
$$\sum_{j=0}^{N-1}r^{-j-1}d_j=r^{-N}a_N-a_0.$$
The endpoint vanishes only for $a_N=o(r^N)$. A bound tail $a_j=A r^j$ and the zero tail give identical local contrasts, but their normalized endpoints are $A$ and zero. Even square summability is insufficient: $a_j=r^{j/2}$ has finite squared norm and normalized endpoint $r^{-N/2}\to\infty$. Cutting a bound tail to zero at site $N$ changes the last weighted contrast by $-A$; truncating the **read** before that cut does not.

For three aligned bound tails the boundary is the signed sum of their amplitudes. In frames $I,P,P^2$, transport the three amplitudes before adding: three equal packets cancel, but changing just the last by $v$ leaves $P^2v$. This is a condition on the measured sum, not on any individual branch. A far-end sample error of $\epsilon$ becomes $r^{-N}\epsilon$ in the normalized reading; errors at both endpoints cost at most $(1+r^{-N})\epsilon$. A plastic unit here prices lost sensitivity, not travel distance.

**Keep six separate ends.** On six marked leads set $z=\rho^{-1/2}$ and choose the first-edge weights so that $S=1+\rho$. Represent depth $j$ on each lead by $r_j=(1-z^{2j})/(1+z^{2j})$, and append its own point at $r=1$. Each lead with its endpoint is compact, and the six share only the hub. This coordinate puts infinity at a finite **coordinate**, not at finite graph distance. The raw mode on a lead of weight $g$ tends to zero; divided by $z^j$ it retains the end reading $gh$ for hub amplitude $h$.

Hold the hub at $h$ and the adjacency parameter at $\mu=z+z^{-1}$ while moving a zero wall to depth $L+1$. This is a forced finite cut, not its native eigenvector. The path recurrence has solutions $z^j,z^{-j}$; the extrapolated first value $gh$ at depth zero and the zero wall select
$$z^{-j}a(j)=gh\,\frac{1-z^{2(L+1-j)}}{1-z^{2(L+1)}}.$$
At a moving probe $j=L-m$ with fixed setback $m$, the end reading tends to $gh(1-z^{2(m+1)})$. If both depth and setback tend to infinity, it instead tends to $gh$. A last-site reading on ever longer cuts therefore keeps a wall bias, even though the raw amplitudes go to zero in both experiments.

Run `cargo test --locked --offline --features experimental --example pump_entry junction_compactified -- --nocapture`. It advances the zero wall and compares the exact profile against finite path elimination. Swapping the larger and smaller couplings on opposite marked leads changes their signed end contrast but leaves both the scalar sum and $S$ unchanged. A single merged end reading cannot identify which direction carried the larger amplitude.

**A twisted ray keeps exactly its transported endpoint.** Give a single ray the twist $P(a,b)=(-b,a-b)$ per edge, with $P^3=I$, and read the packets $v_j$ through the twisted contrasts. Then
$$\sum_{j=0}^{N-1}P^j(v_j-Pv_{j+1})=v_0-P^Nv_N.$$
Let $S_N$ denote this partial sum. Since $P$ preserves $\|(a,b)\|=\sqrt{a^2-ab+b^2}$, its distance from $v_0$ is always $\|S_N-v_0\|=\|v_N\|$. If $P^Nv_N\to b$, the infinite sum is $v_0-b$ and the truncation error is $\|P^Nv_N-b\|$. If the transported endpoint does not converge, there is no infinite sum to measure error against.

The weighted scalar telescope above rescales its endpoint by $r^{-N}$; here the endpoint keeps its size and only its frame turns. For $w\ne0$:
- With a decaying plastic tail $v_j=\rho^{-j/2}w$, the partial sums converge to $v_0$, with error $\rho^{-N/2}\|w\|$.
- A constant tail $v_j=w$ leaves $w-P^Nw$: zero for $N\equiv0$, and $w-Pw$ or $w-P^2w$, both of norm $\sqrt3\|w\|$, for $N\equiv1,2\pmod 3$. These partial sums are quiet at every third cut and have no ordinary limit.
- A parallel tail $v_j=P^{-j}w$ makes every contrast zero. Its sum converges to zero, not to $v_0$, because the transported endpoint stays $w$.
- An outward-growing tail cannot be grouped away.

On one open ray the frames $u_j=P^jv_j$ turn each twisted contrast into the ordinary difference $u_j-u_{j+1}$. The twisted data $v$ and the untwisted data $u$ therefore give identical readings, so the ray alone does not measure the twist. Two controls do:
- **A separately marked far endpoint.** If $v_N\ne0$ is known in its own frame, exactly one power $P^k$ carries it to the transported end, and $k\equiv N\pmod3$.
- **A signed loop.** Only the loop's total twist survives a change of frames, as in [the triangle return](../../../math/readouts.md#can-one-center-detect-frustration-around-a-loop) (`cargo test --locked --offline --features experimental --example pump_entry a_three_edge_twist`).

Nothing here identifies a historical apparatus. Replay `cargo test --locked --offline --features experimental --example pump_entry twisted_ray`.

### What do two twisted clocks conserve?

**Two clocks can exchange a conserved quantity without locking.** Run `cargo run --locked --offline --release --features experimental --example pump_entry -- --coupled-clocks`. Transport both marked packets to a common frame. Local turns preserve $Q(a,b)=a^2-ab+b^2$. The reciprocal exchange $(u,v)\mapsto(3u+4v,-4u+3v)/5$ preserves $Q(u)+Q(v)$: the cross terms cancel and $3^2+4^2=25$. Neither local value need stay fixed. Flipping just the return sign breaks this proof. At a tie the joint update uses one snapshot, turns both packets, then exchanges them. Changing frame or clock labels does not change the return; changing the update order can.

Golden, plastic, supergolden, supersilver and their reciprocals are **supplied rates**, not derived locks: the right clock makes $\lfloor t r/4\rfloor$ turns and the left makes $\lfloor t/4\rfloor$. Exact polynomial comparisons determine every crossing. In the other arms these constants are absent: the rational free clocks and the bounded phase feedback are independent controls. The $\rho^{-j/2}$ tail above is a different use of plastic, not a rotation or a positive conserved norm for an expanding recurrence. The clock experiment tests 1:1 phase recovery after a kick separately from packet conservation; a shared drive can mimic phase agreement without any attraction.

For example, let the clocks advance by 3 and 4 phase units per tick, with
12 units to a turn. Start both at zero; add four units to the right clock
at tick 18. When the left clock drives both packets, they turn together
nine times by tick 36, but the two **native clocks** complete 9 and 12
turns. Their phases did not lock. With reciprocal feedback, each clock
adjusts its next step by one unit toward the other when their lag exceeds
one. They complete five turns each by the kick, six each at tick 22, when
their unwrapped lag returns to the two-unit band and stays there through
tick 36. A larger detuning (3 versus 6) still drifts. The test counts
crossings in the same observation tick; it does not locate events within
that tick. None of these outcomes changes the joint norm proof.

**Put in an actual bridge.** Join two such centers by a path of $L\ge1$ edges in place of their infinite arms. Hold their amplitudes at $u,v$ (external drives, not free eigenmodes). Read the first site from the left. Solving the interior recurrence with the two solutions $t^j,t^{-j}$ gives
$$f_1=h_Lu+g_Lv,\qquad g_L=\frac{(1-t^2)t^{L-1}}{1-t^{2L}},\qquad h_L=t-t^L g_L.$$
At one edge the reading **is** $v$. At every finite length, changing $v$ by one changes the reading by $g_L>0$. With the edge cut, changing $v$ has no effect. As $L\to\infty$, $h_L\to t$ but $g_L\to0$: the left center keeps its local plastic profile and loses all sensitivity to a bounded far-end drive. With absolute reading error at most $\epsilon$, baseline and unit-change readings are guaranteed distinguishable only when $g_L>2\epsilon$.

**The recursive fraction measures both effects.** Start at $(h_1,g_1)=(0,1)$. Add one edge on the left and eliminate its interior site: $\mu f_1=u+h_L f_1+g_L v$. Thus $h_{L+1}=1/(\mu-h_L)$ and $g_{L+1}=h_{L+1}g_L$. The nested fraction tends to a nonzero local reading; the product of its successive values is the diminishing through-reading. Keeping only the limit of the fraction loses that distinction.

**When does a pulse arrive?** On the [two-color joined tree](../../../math/ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends), the centers are $L=k+9$ edges apart for $k$ added nodes. Clamp the left center to zero, prescribe a unit pulse on the right, and start the interior quiet. The left instrument reads the value its center *would* take before the clamp resets it. In half-steps each active interior site obeys $w_j(s)+w_j(s-2)=w_{j-1}(s-1)+w_{j+1}(s-1)$. In the delay variable $z$, this is the same path recurrence with parameter $z+z^{-1}$. The incident read has one more half-step than the adjacent site, hence transfer $z\,g_L(z)=z^L(1-z^2)/(1-z^{2L})$. Its first coefficient is $+1$ at half-step $L$, never earlier. Substituting $z=t$ discounts the **whole signed echo tape**; attenuation of that sum does not mean the first arriving pulse is small. The [joined-path replay](../../../../examples/pump_entry/joined.rs) checks the fraction against closed form and the echo coefficients against local updates, with the bridge intact and cut.

**Can a vibration seem to jump between hubs?** Release the clamps and use the grounded springs above. Once the bridge has more than twelve edges, two modes lie below the frequency band. Prepare both across the tree and the vibration envelope can disappear at one hub and peak at the other. **Adding two edges multiplies the wait by $\rho$ in the long-bridge limit.** This is beating in physical time, not a reflection lap or a quantum jump.

For adjacency $\mu>2$ put $\mu=z+z^{-1}$ with $0<z<1$. Set the hub amplitudes to $(1,\pm1)$ for even and odd reflection symmetry. The two short arms and the bridge give

$$\mu=\frac1\mu+\frac{\mu}{\mu^2-1}+h_L(z)\pm g_L(z).$$

The right side decreases: each path contributes a quadratic form of $(\mu I-A_{\rm path})^{-1}$ on its endpoint drives, divided by the squared hub norm. A direct edge contributes a constant. At $\mu=2$ the bridge interpolates linearly, giving first values $1$ and $1-2/L$. The short arms supply $7/6$. Thus the even mode always clears two; the odd one touches two at $L=12$ and clears it only for $L>12$. These sectors exhaust the possibilities: deleting the hubs leaves paths with spectrum strictly inside the band.

At $\mu_* = t+t^{-1}$ with $t=\rho^{-1/2}$, the right side minus the left is $(\pm1-t^L)g_L(t)$. Near $\mu_*$ both right sides and their derivatives converge uniformly to those for the infinite lead: differentiating the geometric corrections costs at most a factor of order $L$ with $z$ bounded away from one. The limiting balance has a simple root since the left side increases. The mean value theorem therefore gives $\mu_+-\mu_-\sim C t^L$ for a constant $C>0$. The frequency gap $\Delta=\omega_--\omega_+$ has the same scaling since $\omega_\pm=\sqrt{(k_0-\kappa\mu_\pm)/m}$ has nonzero slope there.

Release half of each hub-normalized mode from rest. With $\bar\omega$ the mean frequency, the left and right displacements at time $s$ are

$$\cos(\bar\omega s)\cos(\Delta s/2),\qquad \sin(\bar\omega s)\sin(\Delta s/2).$$

At $s_L=\pi/\Delta$ the **envelopes** exchange, so $s_{L+2}/s_L\to t^{-2}=\rho$. The carrier can still give zero displacement. This is not transfer of all the energy. Resolving the pair requires frequency resolution finer than the gap and damping slow enough to see the beat.

The initially still right hub already has acceleration $\kappa(\mu_+-\mu_-)/(2m)$, itself exponentially small. Displace only the left hub by one instead, from rest: the first term on the right is $(\kappa/m)^L s^{2L}/(2L)!$ because the first matrix power connecting the hubs uses the unique shortest walk. [Shoot along the finite path](../../../../examples/pump_entry/springs.rs) with `cargo test --locked --offline --features experimental --example pump_entry joined_spring_beat`.

**Three bridges: cancellation or just out of range?** [The three-path experiment](../../../math/readouts.md#can-three-live-routes-sound-exactly-like-a-cut-wire) uses three receiver frames $I,P,P^2$, with $P(a,b)=(-b,a-b)$ and $I+P+P^2=0$. Keep the stationary boundary drive above: pin the source to a known packet $v$, pin the receiver to zero, and measure the signed sum **entering** it. Three paths of equal length $L$ give $g_L(I+P+P^2)v=0$ at every finite span, though each carries $g_Lv$ in its own frame. This port alone cannot tell that from a cut.

Lengthen the paths to $L,L+2,L+4$. Put $r=t^2=1/\rho$ and divide the raw transfer matrix by its common attenuation $t^{L-1}$. The exact normalized transfer and its limit are
$$
 B_L=(1-r)\sum_{j=0}^2\frac{r^jP^j}{1-r^{L+2j}},\qquad
 B_\infty=(1-r)(I+rP+r^2P^2).
$$
Unlike the matched sum, this one is invertible in the limit: $(I-rP)B_\infty=(1-r)(1-r^3)I$ since $P^3=I$. Before taking the limit, the correction to each summand of $B_\infty$ is that summand times $r^{L+2j}/(1-r^{L+2j})$. The twist preserves the packet norm $\|(a,b)\|=\sqrt{a^2-ab+b^2}$, so summing those bounds gives $\|B_L-B_\infty\|\le (1-r^3)r^L/(1-r^L)$.

The **raw** detuned reading is $t^{L-1}B_Lv$: nonzero at every finite span for $v=(1,0)$, but tending to zero, not to $B_\infty v$. Normalizing also multiplies a meter's error by $t^{1-L}$. With error at most $0.01$ per reading in packet norm, the matched and detuned predictions for that unit input have disjoint error balls at $L=8$, but not at $L=32$. Replay `cargo test --features experimental --example pump_entry three_long_bridges`. This compares marked stationary paths, not Salem time modes or the speed of a pulse.

### What if the stars share one hub?

Merging hubs moves the pole. Summing independent hub readings changes only its residue.

Use one arm rule throughout. At $\mu>2$ a unit path of length $c$ returns first-site amplitude $h_c$ per unit hub. Elimination from the tip, or decay on a ray, gives
$$h_0=0,\quad h_{c+1}=1/(\mu-h_c),\quad h_\infty=(\mu-\sqrt{\mu^2-4})/2.$$
For a star $T(1,2,c)$ write $H_c=h_1+h_2+h_c$ and $B_c=\mu-H_c$. Each nonempty arm response decreases, so $B_c$ increases from $1/(c+1)-1/6$ at 2 to infinity. Here $h_c(2)=c/(c+1)$ by induction, also in the limit. The infinite tail at 2 is constant, not square summable.

Identify the hubs of $k$ infinite stars. A unit drive in $(\mu I-A)x=f$ gives $1/(\mu-kH_\infty)$ instead of $k/B_\infty$ for independent unit drives summed. Since $H_\infty(2)=13/6$, the merged pole is unique above 2, increases with $k$ and has residue $1/(1-kH_\infty')>0$. A silent hub leaves only paths with spectrum in $[-2,2]$; bipartite symmetry mirrors the pole below. A graph ball of integer radius $R\ge2$ counts $1+k(R+3)$ sites, still linear.

`cargo test --locked --offline --features experimental --example pump_entry junction_identified_hubs -- --nocapture` checks adjacency sweeps, squared mode overlaps (residues) and breadth-first counts for $k=1,2,3$ at two cuts.

If the long arm's length is unknown, [read the first site and hub together](../../../math/ladder/observation.md#can-one-edge-tell-two-ranks-apart). They still work when $h_c$ would divide by zero. Modulo 23 three settings distinguish 3,036 consecutive lengths, or twice that range if the gain keeps its square class between 2 and 3.

### What does a new junction hear from three ladder copies?

Instead connect three distinct $T(1,2,c_i)$ hubs to a new vertex by spokes $w_i>0$. Drive only this junction with unit amplitude. The hubs $a_i$ and junction $j$ satisfy
$$B_{c_i}a_i=w_i j,\qquad \mu j-\sum_i w_i a_i=1.$$
Thus the stationary transfer is $R=j=(\mu-\sum_i w_i^2/B_{c_i})^{-1}$ where defined. At 2 only rank nine ($c=5$) has $B_c=0$. With no match the reading is nonzero or, if the denominator vanishes, no solution exists.

**A zero detects alignment; its slope can count it.** With $k>0$ matches every solution has $j=0$. Unmatched hubs vanish; matched hubs share $\sum w_i a_i=-1$, leaving $k-1$ free contrasts. The full inverse fails for $k>1$, but the scalar transfer extends through 2. Differentiating the recursion gives $B'_5(2)=1+1/4+5/9+55/36=10/3$, so $R'(2)=-10/(3\sum_{c_i=5}w_i^2)$. Equal spokes give the count even for unknown $w$: the $\mu^{-3}$ coefficient of $R$ at infinity is $(A^2)_{jj}=3w^2$. With spokes $(3,4,5)$ even the **entire** transfer misses the count: cuts $(5,5,4)$ and $(4,4,5)$ both load the center by $25/B_5+25/B_4$.

**Identical copies, equal spokes.** Two independent hub differences resolve each old hub-visible mode's sum-zero sector, invisible at the junction. Cutting all spokes gives $R=1/\mu$. Otherwise the common pole solves $\mu B_c=3w^2$: the left side increases strictly for $B_c>0$ since each $h$ decreases. Rank eight reaches 2 at $w^2=1/45$; rank nine exceeds 2 for any $w>0$; rank ten moves its upper pole higher. The two-color lap has $\mu^2=(1+\lambda)^2/\lambda$, a [shear](../../../math/ladder/star.md#can-one-pump-charge-hold-the-same-stretch-across-ranks) at 2. Weighted stretches need not be Salem. These are response poles, not singularities of space.

On infinite arms $B_\infty$ vanishes at $\sqrt\rho+1/\sqrt\rho$; the common pole again lies strictly above it. Check native adjacency, finite cuts and exact transfer ratios: `cargo test --locked --offline --features experimental --example pump_entry three_copy_junction`.

### Can three centers keep just one localized upper mode?

Join three infinite stars in a triangle with links of weight $g>0$. The hub gains are $2g$ on the common line and $-g$ on the sum-zero plane. Compare each with $B_\infty(2)=-1/6$.
Only the common upper mode survives for $g\ge1/6$: at equality the other tails no longer decay. On a cut the contrasts reach 2 at $g=1/6-1/(c+1)$. An average misses both contrasts. [Add a fourth hub](../../../math/ladder/strips.md#can-a-ring-carry-a-current-without-changing-the-pitch) and two waves can carry opposite currents at the unchanged star pitch. The same replay checks the triangle and shows when two real probes can tell the waves apart.

### Which motions does a six-port center hide?

Put infinite plastic stars on ports $\pm x,\pm y,\pm z$. Join perpendicular hubs with weight $g>0$ (the octahedral graph $K_{2,2,2}$). The following six signed readings invert the hub amplitudes. Each sector has a localized upper mode per direction exactly when its gain exceeds $B_\infty(2)=-1/6$.

| Read | Gain | Upper modes |
| --- | ---: | --- |
| Common mean | $4g$ | One |
| Three opposite differences | $0$ | Three at the uncoupled pole |
| Two independent differences of pair means | $-2g$ | Two for $g<1/12$ |

Each hub receives both members of the other two pairs. Opposite differences cancel; on sum-zero pair means the other two sum to minus the omitted mean. The doublet reaches 2 on a cut at $g=-B_c(2)/2$. At $g=0$ all six share one eigenvalue but the reads still separate them.

An added center with equal spokes $h$ reads $h\sum(\text{hubs})/\mu$. It misses both contrast sectors and adds $6h^2/\mu$ to the common gain, raising that pole. Unequal axis weights such as $1:\rho:\rho^2$ preserve opposite cancellation but mix the common and pair-mean sectors. Replay `cargo test --locked --offline --features experimental --example pump_entry octahedral_hubs -- --nocapture`. These are couplings, not spatial dimensions.

#### Can two motions hidden from the center show a CHSH correlation?

Use the same six grounded spring stars with lead cut $c=32$, perpendicular hub springs of weight $g=1/24$, and equal center spokes of weight $h=1/2$. Fix the axis basis $U=(1,-1,0)/\sqrt2$, $V=(1,1,-2)/\sqrt6$, and the common axis $(1,1,1)/\sqrt3$. Within each axis fix the odd and even sign vectors $o=(1,-1)/\sqrt2$ and $e=(1,1)/\sqrt2$. The directional mode $U\otimes o$ and pair-imbalance mode $V\otimes e$ each have unit hub norm; extend each into the arms using its own eigenvalue. Their hub sums vanish separately, so their superposition leaves the center at rest at every time. The modes use $\mu_d$ solving $f=0$ and $\mu_i$ solving $f=-2g$, both above $2$ at this cut. Their frequencies are $\omega_j=\sqrt{4-\mu_j}$.

In the ordered bases $(U,V)$ and $(o,e)$, $Z$ reads the difference and $X$ interchanges the coordinates. Use $A_0=Z,\ A_1=X,\ B_{0,1}=(Z\pm X)/\sqrt2$. For each joint setting take the signed sum of squared output amplitudes and divide by the **same total over all six ports** for that snapshot. The two common-axis outputs score zero, but their power stays in the denominator. An experiment with losses must also account for unregistered power in the input total, not renormalize the survivors; zero total gives no score. Combine the four signed reads with signs $(+,+,+,-)$ to obtain $S$.

The equal sum of the two modes scores $2\sqrt2$. The product control $U\otimes o$ scores $\sqrt2$ at those settings. For any product the joint reads factor as $a_i b_j$ with $|a_i|,|b_j|\le1$, so $|S|\le |b_0+b_1|+|b_0-b_1|\le2$. Mixtures of product powers obey the same bound. The replay also adds a common-axis signal that doubles the total without changing the numerator, halving the score.

Release both modes from rest. A displacement snapshot has coefficients $a=\cos(\omega_d t)$ and $b=\cos(\omega_i t)$. With $C=2ab/(a^2+b^2)$ the fixed score is $\sqrt2(1+C)$. The per-snapshot maximum is $2\sqrt{1+C^2}$: the two largest singular values of the correlation matrix are $1,|C|$, and the sign analyzer angles $\pm\arctan C$ attain the maximum. It reaches $2$ at a single-mode node and $2\sqrt2$ at equal magnitudes. A node is a product, not residual non-separability. These snapshots contain both carrier frequencies, not just the beat.

A phase-resolved read adds each mode's velocity divided by its own $\omega_j$ as the quadrature. The resulting complex amplitudes $e^{-i\omega_j t}$ stay of unit magnitude. The fixed analyzer reads $\sqrt2[1+\cos((\omega_d-\omega_i)t)]$ with beat period $2\pi/|\omega_d-\omega_i|$. It passes through $2$ and can go all the way to zero. Correcting the relative phase in the analyzer restores $2\sqrt2$ at every time without altering the spring state. This distinction needs phase access; hub powers alone do not give it.

This is non-separability of two coordinates of **one classical field** in a declared basis. The analyzers jointly mix one object's amplitudes; there are no separated parties choosing settings independently or recording single-trial outcomes. Contrast the [same settings on two prepared qubits](../switching-notch.md#can-the-same-correlation-volume-give-opposite-chsh-answers). For classical wave precedents see [Spreeuw (1998)](https://doi.org/10.1023/A:1018703709245) and [Qian and Eberly (2011)](https://opg.optica.org/ol/abstract.cfm?uri=ol-36-20-4110). Replay `cargo test --locked --offline --features experimental --example pump_entry octahedral_hubs -- --nocapture`.

### Can a still center hide loaded springs?

This static test asks the same question with ordinary springs. Put a free carriage on a low-friction straight guide and connect three equal **bilateral** springs: each must push as well as pull without slack or buckling. Measure the carriage position $x$ in a common signed coordinate. Independently find each spring's zero-force carriage position $d_i$ and calibrate its stiffness $k$ over both signs of travel. Then the force on the carriage from branch $i$ is $k(d_i-x)$. With no other axial load, equilibrium gives $x=(d_1+d_2+d_3)/3$ and stored spring energy $U=\tfrac12 k\sum_i(d_i-x)^2$.

Use $k=100\,\mathrm{N/m}$ and set the three zero-force positions to $(-2,0,+2)\,\mathrm{mm}$. The connected carriage rests at zero with branch forces $(-0.20,0,+0.20)\,\mathrm{N}$ and stores $0.40\,\mathrm{mJ}$. Release all three connections for the baseline and verify that the right-hand load sensor reads zero when unloaded. The disconnected carriage has no spring-selected position; it could also sit at zero. Measure the right branch in both configurations on the same calibrated force scale. With error at most $\epsilon=0.05\,\mathrm{N}$ per reading, including the zero calibration, the disconnected interval is $[-0.05,+0.05]\,\mathrm{N}$ and the connected interval is $[+0.15,+0.25]\,\mathrm{N}$.

For symmetric offsets $(-D,0,+D)$ these intervals are disjoint precisely when $|kD|>2\epsilon$. At $D=1\,\mathrm{mm}$ the connected interval is $[+0.05,+0.15]\,\mathrm{N}$: a read of $+0.05\,\mathrm{N}$ fits both, so leave that result undecided.

Reconnect at the $2\,\mathrm{mm}$ setting and move only the right anchor by $+3\,\mathrm{mm}$, shifting its zero-force position by the same amount. After settling, the model predicts a carriage shift of $+1\,\mathrm{mm}$, forces $(-0.30,-0.10,+0.40)\,\mathrm{N}$ and stored energy $1.30\,\mathrm{mJ}$. With the stated calibration in place, a settled connected right-branch reading outside $[+0.35,+0.45]\,\mathrm{N}$ or a shift inconsistent with $+1\,\mathrm{mm}$ within the displacement error falsifies the model for that setup. These are predictions, not hardware measurements.

### What can an observer at the center of six or eight objects distinguish?

Place all the objects at geodesic radius $R$ in one curvature-$-1$ space $\mathbb H^3$. Use the six axial directions $\pm e_x,\pm e_y,\pm e_z$, or the eight unit directions to a cube's corners. If two rays meet at angle $\theta$, set $C=\cosh^2 R$. The hyperbolic cosine law gives $\cosh d=C-(C-1)\cos\theta$. Opposite points are $2R$ apart, just as in flat space. At right angles the distance is $\operatorname{acosh}C$, longer than the flat $\sqrt2 R$. The observer itself is at an ordinary point, not a curvature singularity.

Geometry supplies distances, not a law of motion. For one test, assign the lateral weight $K(d)=1/\cosh d$ to distinct sites, with no self-weight, and couple every site to a single center coordinate with the same gain. On each tick apply that symmetric matrix to the previous state. This is a discrete readout model, not a wave or force law.

- **Six sites:** write $a=1/C$ for orthogonal neighbors and $b=1/(2C-1)$ for opposites. The lateral matrix acts by $4a+b$ on the uniform channel, $-b$ on the three opposite-pair differences, and $b-2a$ on the two ways of trading equal axis pairs against each other.
- **Eight sites:** label the corner signs by three bits. The weights $a,b,d$ at Hamming distances $1,2,3$ are $3/(2C+1),3/(4C-1),1/(2C-1)$. A sign pattern given by the parity of a subset of the bits is a mode. Subset sizes $0,1,2,3$ give lateral eigenvalues $3(a+b)+d,\ a-b-d,\ d-a-b,\ 3(b-a)-d$, respectively.

Only the uniform channel couples to the center; the full matrix there acts on the center coordinate and uniform site amplitude together. Start with zero at the center. A nonzero opposite-pair difference in the axial case, or a corner pattern signed by one bit in the cube case, yields the same center tape as a zero start. An opposite-port difference distinguishes them. Doubling the gain at one positive port gives the formerly dark drive a nonzero center reading on the very next tick. The arrangement changes what the observer can see, not the dimension of the space.

Replay `cargo test --locked --offline --features experimental --example pump_entry hyperbolic_center` for the exact coupling and tap controls at $C=2,5$ and the same-radius flat distance comparison.

**Do unequal radii let the center hear more?** Set three positive radii $R_i$, one for each opposite pair, still in curvature $-1$. Across perpendicular axes $\cosh d_{ij}=\cosh R_i\cosh R_j$; opposite points on axis $i$ remain $2R_i$ apart. Keep the stipulated $\operatorname{sech}$ coupling, now also for the center spokes $w_i=\operatorname{sech}R_i$. Each opposite difference is still dark at the center because both members have the same gain; it evolves by $-\operatorname{sech}(2R_i)$. An opposite-port tap sees it, and moving only one member makes that difference visible at the next center tick.

The axis **means** $s_i$ obey $s'=Ds+w(z+z')$ with center read $z'=2w^\mathsf{T}s$ and $D_{ii}=d_i=\operatorname{sech}(2R_i)-2w_i^2$. Thus four center samples $z_0,\ldots,z_3$ give $z_0$ and, after subtracting the known center terms, the three moments $\sum_i w_i d_i^k s_i(0)$ for $k=0,1,2$. The $d_i$ are strictly increasing in positive radius: with $v=\operatorname{sech}^2 R$, they are $v/(2-v)-2v$, decreasing in $v$. The moment matrix is a Vandermonde with column factors $w_i>0$, so the center reads one, two, or three independent combinations as the number of distinct radii grows. Repeated radii preserve only the sum for that group, not the individual means.

With distinct radii the inverse for mean $i$ has denominator $w_i(d_i-d_j)(d_i-d_k)$ for the other two axes $j,k$. Near a repeated radius, exact recoverability need not give a usable meter. Set $R_i=R+(0,\log\rho,\log\phi)_i$ for one marked plastic/golden placement, then compare plastic-only, golden-only, and generic distinct gaps. They all have the same rank; neither number is required. The [same replay](../../../../examples/pump_entry/hyperbolic_center.rs) checks exact rational fixtures and measures last-sample error amplification before and near a repeated radius.

**Keep the sky as marked directions.** In the centered Poincaré ball the same geodesic radius $R$ has coordinate radius $\tanh(R/2)$. Each fixed unit direction approaches its own point of the boundary sphere, while the proper distance $R$ still diverges. For two distinct fixed marks $u,v$, write $S=\sinh^2 R$ and $\delta=1-u\cdot v=\|u-v\|^2/2$. The chosen lateral weight is $K=(1+S\delta)^{-1}$. The raw weight vanishes, but $SK$ approaches the inverse chord-square weight $1/\delta$ with exact deficit
$$\frac1\delta-SK=\frac1{\delta(1+S\delta)}.$$
This limit describes fixed distinct marks, not a bounded kernel on the whole sphere. If the angle closes so that $\delta=1/S$, the raw weight stays at $1/2$ and the scaled one grows like $S/2$. Taking a dense set of directions is not the same limit as sending a fixed six or eight marks outward.

The same `hyperbolic_center` replay compares the raw uniform response and scaled uniform and signed responses at two radii, and checks the closing-angle control. Only the lateral entries are rescaled. Adding a sphere of sky directions does not identify them as a single endpoint, glue separate spaces, or turn this chosen kernel into a physical interaction.

**What changes if each of the six sites is a ladder hub?** Attach the same $T(1,2,c)$ arms to each site. Above the band, use [the arm rule](#what-if-the-stars-share-one-hub) in place of the bare $B=\mu$. Equal center spokes $g>0$ excite only the uniform pattern $\nu=4a+b$. Its center response $(B_c-\nu)/[\mu(B_c-\nu)-6g^2]$ has a higher top pole since the arms lower $B_c$. For $g=1$ at both sample radii this pole lies above 2 and rises to the infinite-arm pole as the cut grows.

A balanced pattern of gain $\nu$ gives zero at the center but $1/(B_c-\nu)$ at a matching port. On rays the upper pole requires $\nu>-1/6$. At $C=2$ neither $-1/3$ nor $-2/3$ qualifies. At $C=5$ the three opposite differences ($-1/9$) qualify but the two even contrasts ($-13/45$) do not. On cuts $B_c(2)=-1/9$ at $c=17$; only longer arms put that pole above 2.

`hyperbolic_center_loaded_axial_ports` compares bare, cut and infinite loads and checks common and opposite drives against the finite vertex equations. Lateral triangles preclude a two-color lap.

### What do six compactified directions leave out?

In the Poincaré ball with curvature radius $\ell$, geodesic distance $R$ corresponds to $r=\tanh(R/(2\ell))$. The boundary factor $s=e^{-R/\ell}=(1-r)/(1+r)$ tends to zero at the visual sphere. For a prepared plastic tail $U_j=A_i t^j$ on ray $i$, $t=\rho^{-1/2}$, choose the edge spacing $a=\ell\log(\rho)/2$ and set $R_j=ja$. Then $U_j/s_j=A_i$, although the raw signal vanishes. The interpolation $U=A_i(1-r)/(1+r)$ has outward $r$-derivative $-A_i/2$ at $r=1$. This fixes a calibration, not a metric or a detector at infinity. Dividing by $s$ also amplifies additive meter error by $1/s$; for other tails [the endpoint must be checked](#can-two-centers-communicate-at-the-plastic-limit).

Assume a quadratic angular field on one sphere: $A(\omega)=\alpha+\sum_i b_i\omega_i+\sum_i c_i\omega_i^2+\sum_{i<j}d_{ij}\omega_i\omega_j$, with $\sum_i c_i=0$. The average of the three axial pair means gives $\alpha$; subtract it from each pair mean to get $c_i$. Half the signed pair differences give $b_i$. All three mixed terms vanish at the six probes: adding $\omega_x\omega_y$ changes the field without changing any of those readings.

In each of the $xy,xz,yz$ planes add one unit direction with components $3/5,4/5$. Subtract the already known part of its reading and divide by $12/25$ to get that plane's coefficient. Nine scalar linear reads are minimal for these nine independent coefficients, not sufficient for an unrestricted field. Even eight cube corners would miss diagonal contrasts there because the three squared components are equal at every corner.

Replay `cargo test --locked --offline --features experimental --example pump_entry compactified_axes` for the finite radial read and exact rational angular reconstruction.

### Do two landmarks on one bearing keep a depth difference?

Put two landmarks on the same marked bearing at depths $d_i(n)=a_i+n\ell\log m_i$, with $m_1=\rho$ and $m_2=\varphi$. Each boundary factor is $h_i=(1-r_i)/(1+r_i)=e^{-a_i/\ell}m_i^{-n}$. Both approach the same ideal point, but the signed depth gap $\Delta=d_1-d_2=-\ell\log(h_1/h_2)$ stays exact at every tick. With $\ell=1.7$, $a_1=1$, $a_2=0.3$, the coordinate radii differ by only $0.0039$ at tick 20, while $\Delta=-6.10$. Equal ideal points say nothing about equal depth or equal speed. Two synchronized reads, at ticks 2 and 7, recover each slope $\log m_i$ and intercept $a_i$ separately, and so the slope $\ell\log(m_1/m_2)$ and intercept $a_1-a_2$ of $\Delta$.

A common rescaling cannot keep both factors between fixed positive bounds. Their ratio grows by $\varphi/\rho$ every tick, from $0.66$ at tick 0 to about $1976$ at tick 40, and two values inside $[L,U]$ have a ratio inside $[L/U,U/L]$. Multiplying each factor by its own $m_i^n$ keeps the calibrated offset $e^{-a_i/\ell}$, but only because the rate was supplied. Applying the plastic rate to the golden landmark leaves $3.4\times10^{-4}$ of its offset after 40 ticks. When both rates equal $\rho$, one common rescaling keeps both offsets.

For independent closed intervals $[l_i,u_i]$ around each $h_i$, the sharp gap interval is $[\ell\log(l_2/u_1),\ell\log(u_2/l_1)]$; the corners $(u_1,l_2)$ and $(l_1,u_2)$ attain it. A sign is read only when the interval excludes zero. With absolute error $10^{-3}$ the replay reads $[0.695,0.705]$ at tick 0 and $[-1.035,-0.965]$ at tick 5. With equal rates the gap stays $0.7$, but the interval widens from $0.010$ to $0.169$ by tick 10. Intervals $[0.2,0.25]$ and $[0.25,0.3]$ touch the threshold, with lower bound exactly 0, so the sign stays open. At tick 20 the golden factor $5.5\times10^{-5}$ is below the error, its lower endpoint is zero, and no finite two-sided gap is reported. Nothing here is a signal from infinity: every read is taken at a finite coordinate. Replay `cargo test --locked --offline --features experimental --example pump_entry marked_boundary_rays`.

## Rungs shared by plastic and golden

Here are five common factors, without a claim of exhaustive search. In each row multiply the factor by the indicated cofactor to obtain the plastic or golden rung of the stated delay. The sign applies to the reversed term. Run `cargo test --features experimental --example pump_entry plastic_and_golden_delays_share_five_explicit_factors` for exact division on both sides.

| Plastic | Golden | Common factor | Plastic cofactor | Golden cofactor |
|---|---|---|---|---|
| $7,+$ | $5,-$ | $x^6-x^4-x^3-x^2+1$ | $x^4+1$ | $x-1$ |
| $4,+$ | $6,-$ | $x^6-x^5-x^3-x+1$ | $x+1$ | $x^2-1$ |
| $3,+$ | $8,-$ | $x^6-x^4-2x^3-x^2+1$ | $1$ | $x^4-x^3+x-1$ |
| $2,+$ | $5,+$ | $x^4-x^3-x^2-x+1$ | $x+1$ | $x^3+1$ |
| $1,+$ | $2,+$ | $x^4-x^3-2x^2-x+1$ | $1$ | $1$ |

The first factor is the degree-six Salem polynomial identified with $Y_{3,3,4}$ by [McMullen, §7](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf). Its membership here is an identity; the minimality of its expanding root among degree-six Salem numbers is the cited result.

### Which checksum can you recover after the bits are gone?

Send bits most significant first, starting from zero. Each tick multiplies the state by \(x\) and adds the incoming bit. For a clock with monic law \(H\), the final coefficients therefore represent \(r=W\bmod H\), where \(W\) is the message polynomial. The binary integer that went in was \(W(2)\). Since \(W-r\) is a multiple of \(H\), evaluating the stored coefficients at 2 gives **the original integer modulo \(|H(2)|\)**. For the shared quartic \(F=x^4-x^3-x^2-x+1\), the plastic parent \(H_p=(x+1)F\), and the golden parent \(H_g=(x^3+1)F\), those moduli are **3, 9 and 27**.

Could a different decoder extract a stronger checksum from the same state? The following pairs have equal lengths and need only ordinary bits, including the leading zeros. Write \(q=x^2-x+1\), so \(H_g=H_pq\).

| Words, left versus right | Difference of message polynomials | Difference at 2 | Clocks with identical full states |
|---|---|---:|---|
| `10001` / `01110` | \(F\) | 3 | quartic |
| `10000001` / `01100110` | \(H_pq\) | 27 | quartic, plastic, golden |
| `100001110` / `011100001` | \(H_p(xq-1)\) | 45 | quartic, plastic |

The same endpoint must give the same checksum. Thus a modulus recoverable for **every** binary input must divide 3 for the quartic, 27 for golden, and both 27 and 45 for plastic, whose gcd is 9. The converse implication about *states* is false: `100` and `001` have the same checksum modulo 3, but their quartic states are \(x^2\) and \(1\).

For these three clocks the result holds at any integer base \(b\ge2\), still using only digits 0 and 1. Evaluating \(r(b)\) recovers \(W(b)\bmod |H(b)|\). The quartic and golden witness differences are their laws themselves. For plastic, multiply the second row's polynomial difference by \(x\) and subtract the third's: what remains is \(H_p\). Any modulus dividing both differences at \(b\) must therefore divide \(H_p(b)\).

Can you replay the same bits through another clock without the bits? From any of these three endpoints you can recover every word's remainder under a new monic integer law \(K\) exactly when \(K\) divides the old law \(H\). If it divides, reduce \(r\) modulo \(K\). Otherwise at least one of the binary differences above that vanishes under \(H\) does not vanish under \(K\): if all vanished, their polynomial combinations would vanish, including \(H\) itself. In particular, the last row rules out upgrading a plastic endpoint to golden.

If the only question at intake is the residue modulo \(m\), keep one integer and update it as \((2s+\mathrm{bit})\bmod m\). The clock is useful here because it was **already recorded**, not because it is a cheaper checksum or authenticates a message. Replay the endpoint comparisons against that one-integer baseline with `cargo test --locked --offline --features experimental --example salem_exchange binary_checksum_from_endpoint`.

### Can the endpoint play the bits backward?

Yes, if you kept the word length. These three laws are reciprocal and have constant term 1: \(x\) is invertible modulo \(H\), and substituting \(x^{-1}\) for \(x\) preserves equality modulo \(H\). For a nonempty word of length \(n\), its reverse polynomial is \(x^{n-1}W(x^{-1})\). So the reversed endpoint is **\(x^{n-1}r(x^{-1})\bmod H\)**, using only the forward endpoint \(r\) and the length. Applying the same mirror twice restores \(r\); the empty word stays zero. This recovers a clock state, not the bits.

For just the backward checksum, use \(2^{n-1}r(2^{-1})\bmod m\), where \(m=H(2)\) and \(2^{-1}\) means the *modular* inverse. The full length is no longer needed: modulo 3, 9 and 27 the orders of 2 are respectively **2, 6 and 18**. Those phase marks are sharp for arbitrary binary words. Prepending \(k\) zeros to `1` leaves its whole endpoint unchanged, but its reverse reads \(2^k\): two lengths cannot share a universal phase label unless their difference is a multiple of the order.

The full endpoint can answer more than the forward checksum. At length five, `00001` and `11100` both read 1 modulo 27; backward they read 16 and 7. But not even a full state that equals its own mirror proves a palindrome. The eight-bit strings `10000001` and `01100110` are palindromes with the same golden endpoint (the second row above). Append `10000001` to each. Their endpoints still agree at length sixteen; only the first message is palindromic.

If you know both checksum questions in advance, keep the ordinary forward checksum and add each incoming bit times \(2^t\bmod m\) to a second accumulator, starting at \(t=0\). No native clock is needed for that job. `cargo test --locked --offline --features experimental --example salem_exchange reverse_checksum_from_endpoint` compares these direct readings and reversed-bit replay with the endpoint calculation.

## Can one Salem coefficient contain golden and plastic exactly?

**Golden, yes in a suitable field. Plastic, no in any real Salem number field.** “Contain” here means *obtain the exact number by rational arithmetic on one Salem number* $s$: an element of $K=\mathbb Q(s)$, in the real embedding with $s>1$. This is stronger than lying on a common ladder, converging to plastic, or working beside it in a larger system. The original golden-in-a-cubic example is [a quadratic factor and an invariant plane at charge 2](../../response.md#one-cubic-three-different-operations), not a golden subfield of the irreducible plastic cubic at charge 1.

**Why the obstruction holds at every degree.** Put $t=s+s^{-1}$. Every conjugate of $t$ is real: the expanding and contracting roots give the same real sum, and every unit pair gives $2\cos\theta$. Thus $T=\mathbb Q(t)$ is *totally real* (all its embeddings have real image). The reciprocal minimal polynomial gives $K$ a nonidentity automorphism $\sigma:s\mapsto s^{-1}$, whose image is in the same real field. It fixes $T$. Since $s$ solves $X^2-tX+1=0$, $K/T$ is exactly quadratic and $T$ is the fixed field. This also explains the **even** minimal degree of a Salem number. A fifth coordinate can carry a fixed mode; it does not make an irreducible fifth-degree Salem number.

Even **all the conjugates of finitely many Salem numbers together** cannot supply a plastic root by rational arithmetic. Start with the field generated by all their pair sums $z+z^{-1}$. It is still totally real: every embedding sends each sum to another real sum. The cubic $X^3-X-1$ stays irreducible there. Otherwise it would have a root there, necessarily $\rho$, but $\rho$ has two nonreal conjugates (no rational root, discriminant $-23$). Adjoin the individual $z$ next. Each satisfies a quadratic over the trace field, so the total degree over that field is a power of two. A root of degree three cannot enter. This rules out literal containment, not approximation or a separate plastic state.

**A quartic where the coefficient really is golden.** Choose the trace $t=1+\phi=(3+\sqrt5)/2$, whose conjugate $u=(3-\sqrt5)/2$ lies strictly between −2 and 2. Solve $s+s^{-1}=t$ with $s>1$. Eliminating $t$ gives

$$S(X)=X^2\big[(X+X^{-1})^2-3(X+X^{-1})+1\big]
=X^4-3X^3+3X^2-3X+1.$$

$t^2-4$ cannot be a square in $\mathbb Q(\sqrt5)$: at its other real embedding it becomes $u^2-4<0$. So $s$ has degree four. Its conjugates are $s^{-1}$ and the pair with sum $u$, product one. This is a Salem unit and **$\phi=s+s^{-1}-1$ exactly**. One coefficient specifies expansion by $2.153721375542$, contraction by $0.464312613208$, and a conjugate turn of $78.989843166^\circ$ (orientation must be chosen). Changing $s$ to its inverse leaves golden fixed and reverses the turn. This quartic is an example constructed from the desired trace, not one of the two shared quartics in the preceding table. The rotating component preserves its amplitude under unforced multiplication; an error on the expanding line still grows as $s^n$. There is no restoring force or automatic transfer between those modes.

**What it costs to use native plastic as well.** Over this real quartic field the plastic cubic is still irreducible: a reducible cubic would have a root there, and its only possible real root was just excluded. The joint field therefore has rational dimension $4\cdot3=12$. A basis is $s^i\rho^j$ for $0\le i<4,\ 0\le j<3$. The same argument gives $3[K:\mathbb Q]$ for any real Salem field. These are coefficient counts for *arbitrary joint field elements*, not a lower bound on physical sensor channels or bits. Two independent registers need only four plus three rational coordinates for arbitrary elements of their respective fields; separate registers do not by themselves represent arbitrary sums of mixed products.

For either affine update $x\mapsto ax+b$ in this joint field, $a\ne0$ gives the inverse $y\mapsto(y-b)/a$. Undo a sequence in reverse order with the multipliers and translations known. A phase reading alone does not provide those labels.

**What the roots can supply instead.** The [rank-32 reflection law](../../../math/plastic/reflections.md#can-the-salem-roots-specify-plastics-turn-without-supplying-a-root) gives the coefficient of plastic’s root cycle from marked reciprocal pairs, not the growth rate. In the resulting quadratic field the two primes over 2 let a caller [choose an ideal class and a direction together](../../../math/plastic/reflections.md#how-long-to-reach-a-class-and-point-its-shortest-line).

## A shared quartic that spins and scales a point

**Proved.** Take the 1.72208 rung above and call its quartic \(F=x^4-x^3-x^2-x+1\). The exact identities are \(x^2P+P^*=(x+1)F\) and \(x^5Q+Q^*=(x^3+1)F\). This is a common **factor of the constructed rungs**, not an embedding of the plastic cubic as a factor of the quartic. Dividing \(F\) by \(x^2\) gives \(y^2-y-3\) at \(y=x+1/x\). The two traces \(a,b=(1\pm\sqrt{13})/2\) determine both parts of a move:

- \(a>2\): choose expansion \(\lambda=(a+\sqrt{a^2-4})/2\) or its reciprocal.
- \(-2<b<2\): choose a rotation \(\theta=\arccos(b/2)\) or its negative. The polynomial does not pick a handedness, axis or expansion direction. The inverse negates the turn **and** reciprocates the scale.

Here is a realization in 3D conformal geometric algebra, not an inference from polynomial degree. Let \(o,i\) be null origin and infinity vectors with \(o\cdot i=-1\), both orthogonal to Euclidean space. Lift a point \(p\) to \(X(p)=o+p+\|p\|^2i/2\). Map \(o\mapsto o/\lambda,\ i\mapsto\lambda i\), rotate the \(e_1,e_2\) plane by \(\theta\), and fix \(e_3\). These commuting actions are the vector sandwich by the unit rotor
\[
R=\exp[-\theta e_1e_2/2]\,\exp[(\log\lambda)(o\wedge i)/2].
\]
The vector action preserves the bilinear product: the reciprocal factors cancel on \(o\cdot i\), and the rotation preserves Euclidean dot products. Its characteristic polynomial is \((x-1)F\). The fifth vector is fixed, not a fifth conjugate: Salem minimal polynomials have even degree because the roots occur in distinct reciprocal pairs.

The unnormalized result is \(R X(p)\widetilde R=X(\lambda\,\mathrm{Rot}_\theta p)/\lambda\). Reading a physical point requires dividing by its origin coefficient. So although the vector \(e_3\) is fixed, a point's measured **height scales** by \(\lambda\), just like a distance. An ordinary homogeneous matrix with spatial block \(\lambda\,\mathrm{Rot}_\theta\) and last coordinate 1 gives exactly the same points. It is a projective transformation, not a Euclidean PGA rigid motor: it changes distances.

This gives a reversible choice of scale and angle from one polynomial. It does **not** stabilize a sensor: a discrepancy in position grows by the same factor as the signal. Nor does this rotor write the expanding amplitude into the rotating plane. That would require a stated coupling or observation; it is not a consequence of preserving a conformal product.

A [separate rotation of reciprocally stretched log readings](exchange.md#can-a-prescribed-rotation-keep-reciprocal-stretch-bounded) reuses the same gain and angle. That specified coupling preserves an ellipse; the conformal rotor itself does not.

### Which Lorentz screw does the integer rule itself carry?

The rotor above is one model with the polynomial \(F\). The integer step also preserves a Lorentzian form: let \(M\) multiply by \(x\) on coefficients in the basis \((1,x,x^2,x^3)\) modulo \(F\). Its characteristic polynomial is \(F\). For the root power sums \(p_0,\dots,p_3=4,1,3,7\), take \(B_{ij}=p_{|i-j|}\):
\[
B=\begin{pmatrix}4&1&3&7\\1&4&1&3\\3&1&4&1\\7&3&1&4\end{pmatrix},\qquad M^{\mathsf T}BM=B.
\]
As a form, \(u^{\mathsf T}Bv\) is the sum of \(u(r)\,v(1/r)\) over the roots \(r\). The roots are closed under \(r\mapsto1/r\), so multiplying both polynomials by \(x\) leaves the sum unchanged. The real pair contributes a plane of signature \((1,1)\). On the unit pair \(1/r=\bar r\), so that pair contributes \(2\operatorname{Re}u(r)\overline{v(r)}\), which is positive definite. Thus \(B\) has three positive directions and one negative: signature \((3,1)\), as in the [GA card](../../../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once), and \(-B\) is the same form in the \((1,3)\) convention of \(\mathrm{SO}^+(1,3)\). Its determinant is \(-507=-3\cdot13^2\).

The eigenvectors for \(\lambda\) and \(1/\lambda\) are null, since \(B(v,v)=\lambda^2B(v,v)\). They span the \((1,1)\) plane, where \(M\) is a boost of rapidity \(\log\lambda=0.54354\). On the orthogonal positive plane it turns by \(\theta=130.646^\circ\). \(M\) has determinant 1 and sends each null eigenvector to a positive multiple, so it keeps each half of the light cone and lies in \(\mathrm{SO}^+(B)\). In three-plus-one terms it is a boost along one axis composed with a turn about the same axis: a loxodromic [Möbius map](https://en.wikipedia.org/wiki/M%C3%B6bius_transformation#Loxodromic_transforms) through \(\mathrm{SO}^+(1,3)\cong\mathrm{PSL}(2,\mathbb C)\). The null rays of \(B\) form the celestial sphere. In a chart with the two fixed rays at \(0\) and \(\infty\), the rule moves them by \(\zeta\mapsto k\zeta\), \(|k|=\lambda\), \(\arg k=\pm\theta\). On these rays the integer step therefore induces the point map of the [stereographic closure](exchange.md#do-two-points-meet-at-the-stereographic-pole).

**The spin trace.** Let \(A\in\mathrm{SL}(2,\mathbb C)\) be a lift with eigenvalues \(\mu^{\pm1}\), \(\mu^2=k\). The four eigenvalues of \(M\) are \(|\mu|^{\pm2}\) and \((\mu/\bar\mu)^{\pm1}\), so \(\operatorname{tr}M=|\operatorname{tr}A|^2\). For any quartic Salem polynomial \(x^4-ax^3-bx^2-ax+1\), let \(t_1=\lambda+1/\lambda\) and \(t_2=2\cos\theta\), the roots of \(y^2-ay-(b+2)\). Then \(z=\operatorname{tr}^2A=k+2+1/k\) has \(z+\bar z=4+t_1t_2=2-b\) and \(|z|=|\operatorname{tr}A|^2=a\):
\[
z^2-(2-b)z+a^2=0,\qquad |z-4|^2=a^2+4b+8.
\]

**What four readings see.** For a null \(u\), write \(g_n=B(u,M^nu)\). Split \(u\) into a boost-plane part and a turn-plane part \(w\), and let \(P=B(w,w)\). Since \(u\) is null, \(g_n=\tfrac P2(s_n-t_n)\) with \(s_n=2\cos n\theta\) and \(t_n=\lambda^n+\lambda^{-n}\). From \(s_2-t_2=(s_1-t_1)(s_1+t_1)\) and \(s_3-t_3=(s_1-t_1)\big((s_1+t_1)^2-s_1t_1-3\big)\),
\[
g_2=a\,g_1,\qquad g_3=(a^2+b-1)\,g_1.
\]
Off the two fixed rays \(P>0\) and \(s_1<2<t_1\), so \(g_1\ne0\). With \(\operatorname{Sym}X=X+X^{\mathsf T}\), the replay checks the same fact as two integer identities:
\[
\operatorname{Sym}(BM^2)-a\operatorname{Sym}(BM)=bB,\qquad \operatorname{Sym}(BM^3)-(a^2+b-1)\operatorname{Sym}(BM)=a(b+2)B.
\]
For null vectors in one half of the cone, \(B\) is minus their squared chordal distance on the sphere times a positive factor for each vector. Those factors cancel in the moduli of a cross-ratio. For four consecutive points and \(C=\frac{(z_3-z_1)(z_4-z_2)}{(z_3-z_2)(z_4-z_1)}\),
\[
|C|^2=\frac{g_2^2}{g_1g_3}=\frac{a^2}{a^2+b-1},\qquad |1-C|^2=\frac{g_1^2}{g_1g_3}=\frac1{a^2+b-1},
\]
whatever the seed. These fix \(C\) up to its mirror image. Then \(J=C/(C-1)\) has \(|J|=a\) and \(\operatorname{Re}J=(2-b)/2\). So four consecutive readings recover \(\operatorname{tr}^2A\), from integers alone.

**The shared quartic draws a regular tetrahedron.** At \(a=b=1\), \(g_1=g_2=g_3\): the six numbers \(B(M^iu,M^ju)\), \(0\le i<j\le3\), are equal, and \(|C|=|1-C|=1\), so \(C=e^{\pm i\pi/3}\), the equianharmonic value. The sum \(T=u+Mu+M^2u+M^3u\) is timelike, \(B(T,T)=12g_1<0\). In its rest frame the four rays have equal energies, since \(B(T,M^iu)=3g_1\) for each \(i\), and equal pairwise angles. Their momenta sum to zero, so they point at the vertices of a regular tetrahedron. This holds for every window of four consecutive ticks and every null seed off the fixed rays; on a fixed ray the four points coincide. No other quartic Salem clock does this: \(C=e^{\pm i\pi/3}\) needs \(a^2=a^2+b-1=1\).

**Which arithmetic group holds it.** A Salem quartic has \(2-2a<b<2+2a\): one root of \(y^2-ay-(b+2)\) lies above 2 and the other in \((-2,2)\). A unit spin trace, \(a=1\), therefore leaves \(b\in\{1,2,3\}\). Their \(\operatorname{tr}^2A\) are roots of \(\Phi_6=z^2-z+1\), \(\Phi_4=z^2+1\) and \(\Phi_3=z^2+z+1\); their stretches are 1.7220838, 2.0810190 and 2.3692054, and their turns 130.646°, 141.332° and 153.591°. Each spin trace is a root of unity, of order 12, 8, and 6 or 3 according to the lift's sign. Yet each map is loxodromic: an elliptic map needs a real trace.

For the shared quartic, \(\operatorname{tr}A=\pm e^{\pm i\pi/6}\) has degree 4 over \(\mathbb Q\). Traces in \(\mathrm{PSL}(2,\mathbb Z[\omega])\), \(\omega=e^{2\pi i/3}\), lie in \(\mathbb Q(\omega)\), of degree 2, so no conjugate of \(A\) lies in that group. Equivalently, a trace of modulus one in \(\mathbb Z[\omega]\) is one of six units, whose squares are cube roots of unity and never roots of \(\Phi_6\). The extended group does hold the screw. The map \(z\mapsto(z+1)/(\omega z)\) has matrix \(\begin{pmatrix}1&1\\\omega&0\end{pmatrix}\) of determinant \(-\omega\), a unit, and \(\operatorname{tr}^2/\det=1+\omega=e^{i\pi/3}\), a root of \(\Phi_6\). A Möbius map that is neither parabolic nor the identity is fixed up to conjugacy by \(\operatorname{tr}^2/\det\). So the screw is conjugate to this element of \(\mathrm{PGL}(2,\mathbb Z[\omega])\), or to its complex conjugate in the mirror orientation. Its square times \(\omega^2\) is \(\begin{pmatrix}-\omega&\omega^2\\1&1\end{pmatrix}\in\mathrm{SL}(2,\mathbb Z[\omega])\), with trace \(1-\omega\), so the double tick lies in \(\mathrm{PSL}(2,\mathbb Z[\omega])\) up to conjugacy.

**Why the determinant has the spin-trace discriminant’s square class.** For the general Salem quartic above, the same root-sum form is \(B=V^{\mathsf T}PV\), where \(V\) evaluates the monomial basis at the four roots and \(P\) exchanges the two roots within each reciprocal pair, so \(\det P=1\). Thus \(\det B=\operatorname{disc}F\). In the two factors \(x^2-t_i x+1\), the within-pair squared differences are \(t_i^2-4\); the product of the four cross-pair differences is \((t_1-t_2)^2\), by evaluating one factor at the roots of the other. Hence
\[
\det B=(t_1^2-4)(t_2^2-4)(t_1-t_2)^4
      =\big((2-b)^2-4a^2\big)(a^2+4b+8)^2 .
\]
For \(a=b=1\) this is \(-3\cdot13^2\). Neither the square class nor the Möbius class decides whether the action on \(\mathbb Z^4\) is integrally conjugate to the Eisenstein action on a Hermitian lattice. For prior art on Salem numbers and translation lengths, see [Emery, Ratcliffe and Tschantz](https://doi.org/10.1090/tran/7655).

**Replay.** Run `cargo run --locked --offline --example salem_exchange -- --screw`. [The tests](../../../../examples/salem_exchange/screw.rs) check these in integers: \(M^{\mathsf T}BM=B\); the signature, by Descartes' rule on the characteristic polynomial of \(B\); both null-cone identities and the square classes on all 46 polynomials; and the Eisenstein element, in \(\mathbb Z[\omega]\) arithmetic. Binary64, to \(10^{-9}\), reads the windows in one stated chart: \(B=LDL^{\mathsf T}\) in monomial order, coordinates \(\sqrt{|D|}\,L^{\mathsf T}u\), the negative pivot as time \(\tau\), the other three in order as \((x,y,z)\), \(\zeta=(x+iy)/(\tau-z)\), and seed \((\tau,x,y,z)=(1,0.6,0.8,0)\). In this chart every window of the shared quartic reads \(C=e^{-i\pi/3}\) and \(C/(C-1)=e^{i\pi/3}=1+\omega\); the mirror chart, \(y\mapsto-y\), conjugates both. At \(b=2\) and \(b=3\) every window reads \(\operatorname{Re}C=1/2\), with \(|C|^2=1/2\) and \(1/3\) respectively.

### Does the parent supply its own alternating clock?

**Yes, if the history contains the extra mode.** Write $E$ for the shift by one sample. The plastic upper rung obeys $(E+1)F(E)S=0$, so the five-sample reading

$$h_n=S_n-S_{n+1}-S_{n+2}-S_{n+3}+S_{n+4}$$

obeys $h_{n+1}=-h_n$. A host can label $h_n>0$ direct, $h_n<0$ reciprocal, and $h_n=0$ **no clock**. The parent supplies the timing; the host supplies the labels. No change of Newton law, reversal of time, or estimate of the Salem angle is involved. The conformal rotor above has the *other* factor, $x-1$: its extra axis is fixed, not alternating.

**Four readings can hide the difference.** Start the parent with $(1,1,1,1,2)$ or $(1,1,1,1,3)$. The first history moves but its residual stays zero; the second reads $1,-1,1,-1,\ldots$. This inference needs the stated parent law: five samples from an unknown process cannot certify what the sixth will be.

Since $F(-1)=3$, the actual alternating part of $S_n$ is $h_n/3$, not $h_n$. Subtracting that alternating sequence leaves a pure quartic history: applying $F(E)$ to the remainder gives zero. Thus even whole-number samples can split into fractional parts. They split into two **integer** histories exactly when $3$ divides $h_0$. The sign selector needs no division.

`joining::salem_clock_residual` widens each `i64` sample before summing. Replay the two seeds and the pure alternating control with `cargo run --locked --offline --features experimental --example atlas -- HARM.SALEM`.

### What does degree seven add to the sign clock?

The upper golden rung $(E^3+1)F(E)$ contains the entire upper plastic quintic $(E+1)F(E)$ and adds the factor $E^2-E+1$. This is divisibility of recurrences, not containment of the plastic number in the quartic. Now $h=F(E)S$ satisfies $h_{n+3}=-h_n$. A single residual need not alternate; it can even pass through zero on a running six-tick clock.

Use seven samples to form three consecutive residuals $(x,y,z)$. One tick sends them to $(y,z,-x)$. The two clocks separate without division:

| Reading | Next tick | What it detects |
|---|---|---|
| $k=x-y+z$ | $-k$ | alternating component of the **residual**, with current amplitude $k/3$ |
| $(u,v)=(x+y,y+z)$ | $(v,v-u)$ | exactly six ticks per return for every nonzero pair |

If both readings vanish, the entire history follows the quartic. Otherwise they describe the periodic part, not a period of the full history. To recover the residuals, $3(x,y,z)=(k+2u-v,\ u+v-k,\ k-u+2v)$. Thus integer readings are compatible exactly when $k\equiv u+v\pmod3$; the three output coordinates cannot be chosen independently over the integers.

**Why take the seventh sample?** Give three histories the same first six samples $(0,0,0,0,1,0)$. With last sample $2$, the sign clock alone runs; with $-1$, only the six-tick phase runs; with $0$, both run. No six-sample decision separates these cases. `cargo test --locked --offline --features experimental --lib salem_clock_split` replays them plus a moving pure-quartic control against the expanded degree-seven recurrence. These are observable clocks: neither switches a representation until a caller uses it.

### Which shared edits leave the private clock untouched?

A shared factor is a common readout, not a promise that every integer edit fits both parents. Use coefficient states modulo \(FG\), with \(G=x+1\) for plastic and \(G=x^3+1\) for golden. A clean write of \(p=c_0+c_1x+c_2x^2+c_3x^3\) reduces to \(p\) modulo \(F\) and to zero modulo \(G\). Its test is \(p=0\) in \(\mathbb Z[x]/(F,G)\): a lift has the form \(p+Fh\), so it vanishes modulo \(G\) exactly when \(p\) lies in the ideal generated by \(F,G\). The two residues together determine the full native state, since \(F,G\) are monic and coprime over \(\mathbb Q\).

For plastic, \(F(-1)=3\), so the test is \(p(-1)=0\bmod 3\). For golden, reduce \(F\) modulo \(x^3+1\) to \(2-2x-x^2\), then put \(y=x+1\). The relations become \(y^2=3,\ 6y=9\). Multiplying the second by \(y\) gives \(18=9y\); combining the two linear relations gives \(9=0,\ 3y=0\), which conversely imply \(6y=9\). The additive coordinates are exactly the constant modulo 9 and the coefficient of \(y\) modulo 3: multiplication by \(y\) sends \(9\) to \(9y\) and \(3y\) to \(9\), so it imposes no further relation. Reducing \(p\) in those coordinates gives the two tests

$$c_0-c_1+4c_2-c_3=0\bmod 9,\qquad c_1+c_2=0\bmod 3.$$

Plastic uses just the first expression modulo 3. The clean constants are multiples of 3 on plastic and of 9 on golden; the restriction is not coefficient by coefficient. For example, \(x^2+2x-2\) is clean on both: it is \((x-1)(x^3+1)\) modulo \(F\).

To try a write, start from zero and on each tick send \(s\gets xs+u\), with signed integer input \(u\). At the end of the word, turn off the input and read the highest coefficient of each native state on consecutive ticks. Morph's five- and seven-sample residuals read the private motion from those windows. The same five inputs \((-1,1,1,1,2)\) write \(+3\) in both shared sectors, but the plastic residual is zero and the golden split is \((0,(3,3))\): only the latter runs a private phase. No word produces a clean \(+1\). Both parents accept \(+9\) cleanly.

**Fewest ticks and smallest peak are different questions.** A word of length \(L\) represents a polynomial of degree at most \(L-1\); its reduced native representative is unique. The clean plastic \(+3\) lift has degree 4 and the clean golden \(+9\) lift has degree 6, so their shortest words take five and seven ticks. For a word of positive peak \(M\), evaluation at the contracting root \(0<\beta<2/3\) of \(F\) gives \(|s(\beta)|<M/(1-\beta)<3M\); here \(F(0)=1\) and \(F(2/3)=-17/81\). A constant \(+3\) cannot use peak 1, and \(+9\) cannot use peak 3, however long the word. The five-tick word above attains peak 2 for \(+3\) on plastic. For the common \(+9\), these three chronological words reach the same full state in each parent:

| Ticks | Inputs | Peak |
|---:|---|---:|
| 7 | \((-2,1,1,5,1,1,7)\) | 7 |
| 8 | \((-4,2,5,1,5,5,5,3)\) | 5 |
| 12 | \((1,-2,0,1,-3,0,4,3,4,4,4,4)\) | 4 |

The eight-tick word subtracts four times the monic golden parent polynomial from the seven-tick word. This changes neither endpoint: the golden parent is also a multiple of the plastic parent.

**Why peak 4 needs twelve ticks.** On the golden coefficients in ascending power order, take the linear reading \(\ell=(4,2,1,1,0,1,0)\). It reads \(37\) on the target. Applying it to the reduced powers \(1,x,\ldots,x^{10}\) gives \((4,2,1,1,0,1,0,0,0,0,0)\). A word of at most eleven ticks can be padded with leading zeros. By linearity and the triangle inequality its absolute reading is at most its peak times the sum \(9\) of the absolute weights. At peak \(4\) the cap is \(36<37\), even with real inputs. This rules out every shorter peak-4 word without searching them.

The table is the complete integer duration/peak frontier. Below seven ticks the target degree is too high; at seven ticks the unique word needs peak \(7\); from eight through eleven ticks the linear reading forces integer peak at least \(5\); after that the contracting root still forces peak at least \(4\).

Run `cargo run --locked --offline --features experimental --example salem_exchange -- --native-write` to check the exact terminal residues, readouts, and bound. This specifies native coefficient inputs, not how a physical link would realize them.

### Can an extra tick look exactly like a clean write?

Yes, even if the reader saves **all** the native coordinates at turnaround. Write $F=x^4-x^3-x^2-x+1$, and take the shared turnaround state $z=9(x^3-x-2)$ with both private residues zero. Since $(x-1)(x^3-x-2)=F+1$, an unrecorded passive tick changes the shared state by exactly $+9$. It leaves the zero private residues zero. So does the admissible clean $+9$ write. The matched shared and private residues determine each entire native state, not just one tap; taking more readings after turnaround cannot separate the histories if the subsequent steps also match.

An unknown **static** middle does not invalidate a matched unwind. In the replay, with passive native map $T$, a starting state $s$ and an unchanged middle offset $m$, the nominal terminal state is $Ts+m$. The inverse removes the same stored $m$ and applies $T^{-1}$, recovering $s$ without the reader needing to know $m$. If the terminal state has an added edit $d$, the returned change is then $T^{-1}d$. In the collision, unwinding one scheduled tick gives that same nonzero change for either history. The argument cancels the unchanged offset with the actual reverse operation; it does not cancel a moving middle, or authorize treating a terminal tap as a record of elapsed ticks.

An independent tick mark distinguishes the two particular histories: the clean edit is at the nominal turnaround, while the extra-tick run reaches the same state one tick later. The nominal no-write run has the same mark as the clean edit but a different state, so the mark alone does not identify a write. An ordinary reversible cyclic shift shows the same ambiguity under the same read choices (the full endpoint, then the endpoint plus a tick mark); the special feature of the native example is that the colliding edit is clean and admissible on **both** parents. This is a timing control, not authentication.

Run `cargo test --locked --offline --features experimental --example salem_exchange native_write::` for the clean constants, exact collision, unchanged-middle control and marked/ordinary shift comparisons.

### Can two readings upgrade a stored plastic endpoint?

Suppose the whole plastic endpoint is saved, and the golden parent ran the **same** signed inputs from zero. Let \(H_5=(x+1)F\), \(S=x^2-x+1\), and \(H_7=SH_5\). The golden endpoint \(X\), written in ascending powers through degree six, has a unique integer division
\[
X=r+H_5(a+bx).
\]
The five-word remainder \(r\) is exactly the saved plastic endpoint, because \(H_5\) divides \(H_7\). It does not determine \(a,b\). Read the highest golden coefficient at the matched terminal tick and again after one unforced tick. Those readings are \(b,a+b\): \(H_5\) is monic with zero coefficient at degree four, and a golden tick adds the old highest coefficient to the one below it to form the new highest. Subtract the first reading from the second to get \(a\); substitution recovers all seven coefficients, with no division or rounding. On the unrestricted integer states any single integer-linear reading on the two missing coefficients has a nonzero integer kernel.

**The carry moves.** Write \(t=r_4\) for the highest plastic coefficient. Under the next input \(u\), the plastic part becomes \(xr+u-tH_5\); the discarded \(tH_5\) goes into the quotient. Since \(x^2=x-1\bmod S\), the pair \((a,b)\) advances to \((t-b,a+b)\). These are quotient coordinates, not the independent residue \(X\bmod S\). Even starting with zero quotient, a nonzero \(t\) can feed it.

**One reading really can tie.** The eleven inputs \((-2,2,3,-3,-1,4,3,4,4,4,4)\) reach the same *full plastic state* as the clean \(+9\) word above (pad the shorter word with leading zeros). They do not beat the clean-write frontier: their golden endpoint differs by exactly \(-H_5\). The first golden tap agrees; the next differs by \(-1\). Morph’s golden split reads \((0,(3,-3))\): the alternating part is quiet but the six-tick part is not. Run `cargo test --locked --offline --features experimental --example salem_exchange two_taps_lift` for this collision, reconstruction and the carry update. Without access to the matched golden readings, the saved plastic endpoint alone still cannot be upgraded.

### Which record remembers a three-tick burst?

Drive both parents from zero with a `1` at each listed tick and `0` elsewhere in ticks 0–15:

| Arrivals | Ticks | Ever three in a row? |
|---|---|---|
| A | 0, 5, 6, 9, 10, 15 | No |
| B | 1, 2, 3, 12, 13, 14 | Yes |

Both records have six arrivals, tick sum 45 and three even-tick arrivals. At the end of tick 15 the shared quartic and the **full** plastic parent states agree: the difference of their input polynomials is divisible by \((x+1)F\). The golden parent still distinguishes the pair. A tick \(t\) contributes \(x^{15-t}\), so count the arrivals in six exponent classes and subtract opposite bins. Since \(x^3=-1\) in the private factor \(x^3+1\), these differences are its three coefficients: \((0,-1,-1)\) versus \((0,2,2)\). Starting at that same terminal state, sample the highest golden coefficient and coast six ticks. Morph's split reads \((0,(-2,-1))\) and \((0,(4,2))\). The extra clue is a residue-class count, not a general burst detector.

**Two fixed taps miss the difference on different laps.** Subtract A from B at the same terminal tick. The golden difference is \(H_5(-1+x)\), with no shared or alternating component. A difference of the form \(H_5(a+bx)\) has \(a,b\) as its coefficients of degrees 5 and 6. Read both on **every** native tick without changing the clock. Coasting updates \((a,b)\mapsto(-b,a+b)\) and preserves \(a^2+ab+b^2\). From \((-1,1)\) the degree-five tap misses the contrast on laps 2 and 5, while degree six misses on laps 1 and 4, counting the terminal read as lap 0. Neither tap can lose the nonzero contrast permanently. This is a unit-circle mode of the golden parent, not a growing Fibonacci mode or a mode located at a spatial edge.

One bit per 16-tick block chooses A or B. Relative to all-A, every block ends at the same full plastic state, although intermediate reads may differ. The previous golden contrast advances by \(x^{16}=x^4\) in the six-tick factor, and a B block adds \((-1,1)\) there. Three consecutive B blocks cancel their contrast at the third checkpoint because \(1+x^4+x^8=0\) in that factor. B–A–B instead leaves \((-1,0)\), which will keep cycling if the drive stops. Thus the same native clock and the order of the hidden choices decide what each tap sees. These are distinct inputs with equal plastic checkpoints, not different responses to an identical complete input tape.

Replay `cargo test --locked --offline --features experimental --example salem_exchange chronology_golden_taps -- --nocapture` for the full native coefficient updates and the two block schedules.

**The port decides what survives.** Instead of a raw unit input, start the same seven-tick clean \(+9\) word at each arrival, adding its signed inputs wherever words overlap. Flush six ticks after the last possible arrival. Each arrival now writes only to the common sector: the full states tie in both parents and the private readings are zero. The burst labels did not change.

**Even the raw golden endpoint can forget a burst.** Put \(G=(x^3+1)F\) and take the positive and negative coefficient positions of \(G(1-x^8)(1-x^{16})\) as two arrival records of length 32, with exponent \(31-t\). Add an arrival at tick 3 to both. Their counts (13), tick sums (189) and full golden states agree, but only the negative-side record ever has three consecutive arrivals. The cheaper observation for that question is a run-length counter with a flag set at three, not a reconstruction of the stream.

**Any fixed number of timing moments can tie, too.** The 32-tick pair is \(m=2\) of a construction that uses \(8\cdot2^m\) ticks:
\[
D_m(x)=G(x)\prod_{j=0}^{m-1}(1-x^{8\cdot2^j}),\qquad m\ge1.
\]
The product selects one signed copy of \(G=x^7-x^6-x^5-x^2-x+1\) per eight-tick block. Its sign is the parity of the number of ones in the block index in binary (the Thue–Morse signs). Take positive and negative supports as before. In either history a block has arrivals at offsets \(\{0,7\}\) or \(\{1,2,5,6\}\). Neither contains a triple, and only isolated block ends can touch across a boundary. Add tick 3 to both records; it completes a triple only on the side with ticks 1 and 2. The added pulse cancels in the difference.

Divisibility by \(G\) makes the full endpoints agree. The same difference has a zero of **exact order \(m\)** at \(x=1\): \(G(1)=-2\), and each factor has one simple zero there. Derivatives at 1 take differences of falling-factorial sums of the exponents. These span polynomial moments of the same degree, and the tick is an affine reversal of the exponent. Thus \(\sum_t t^r a_t=\sum_t t^r b_t\) for every \(r<m\). In degree \(m\) the raw tick moments first differ, by \(2m!\,8^m\,2^{m(m-1)/2}\) in magnitude. This gives a counterexample to any predeclared finite moment budget as histories grow, even with the full clock endpoint available.

Run `cargo test --locked --offline --features experimental --example salem_exchange chronology -- --nocapture` to replay the native taps, clean writes, burst decisions and moment checks for \(m=1,\ldots,4\).

### When does a repeated reading mean a return?

Choose one root $\alpha$ of the shared quartic and advance $z\mapsto\alpha z$. This is multiplication on one scale or rotation mode, not the Newton pump. Three ways of looking at its orbit answer different questions:

- [Stereographic projection](../../recursive/gamma-and-places.md#what-stereography-preserves) puts the extended complex plane on a sphere without identifying distinct states. For sphere coordinates $(U,V,H)=(2\Re z,2\Im z,|z|^2-1)/(1+|z|^2)$, reciprocation sends $(U,V,H)$ to $(U,-V,-H)$. This is a half-turn fixing $z=\pm1$, not the antipodal map. Zero and infinity are opposite poles. For $|\alpha|>1$ a nonzero finite orbit approaches the north pole but never lands there; for a unit-circle conjugate the orbit is dense on its latitude, without a finite return. Its angle is irrational in turns: a root of unity could not have the expanding root as a conjugate.
- On the projective line the same state is $[X:W]$, with $z=X/W$. The tick is $[X:W]\mapsto[\alpha X:W]$. It fixes both poles separately. A change between these coordinates and the sphere does not create a return.
- The **reciprocal reading** $\tau([X:W])=[X^2+W^2:XW]$ does identify states. On finite nonzero inputs it reads $z+1/z$. Two inputs give the same reading exactly when they are equal or reciprocal: they solve the same quadratic $z^2-\tau z+1=0$. At the boundary both poles read infinity, forever.

**Exact echo.** After $k$ ticks, a finite nonzero state itself returns only if $\alpha^k=1$. If $\alpha^k\ne1$, the *reading* still repeats precisely at $z^2=\alpha^{-k}$: the state landed on its reciprocal. For example, start at $\alpha^{-1}$ and write $t=\alpha+\alpha^{-1}$, so $t^2=t+3$. The first five states and readings are

| Tick | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| State | $\alpha^{-1}$ | $1$ | $\alpha$ | $\alpha^2$ | $\alpha^3$ |
| Reading | $t$ | $2$ | $t$ | $t+1$ | $t+3$ |

Ticks 0 and 2 look identical, but their next readings disagree: $2$ versus $t+1$. This holds for **both** choices of trace $(1\pm\sqrt{13})/2$. It also shows why there is no single next-reading rule from the current reading alone.

**What recovers the branch?** Keep two ordered readings, $u=\tau(z)$ and $v=\tau(\alpha z)$, at a **known** gain. Subtraction gives $z=(v-\alpha^{-1}u)/(\alpha-\alpha^{-1})$. At $\alpha=\pm1$ the second read is just $\pm u$ and all subsequent reads still tie a reciprocal pair. Near either gain the division can amplify measurement error; uniqueness here is exact, not a precision guarantee. For a known gain, consecutive readings also predict the next one without dividing: $u_{n+2}=t\,u_{n+1}-u_n$ for finite nonzero states. None of these readings distinguishes the two fixed poles. See [Salem exchange](exchange.md) for the separate question of what an observer can see at the boundary.

Replay the table and the recovery identity with exact integer coefficients: `cargo test --example salem_exchange reciprocal_trace_echo`.

### How long until noise can no longer hide the branch?

Suppose the only two candidate states are **known**, $z$ and $1/z$, finite and nonzero. The first trace is identical. After a known stride $g=\alpha^k$, subtract the two predicted traces:

$$\tau(gz)-\tau(g/z)=(g-g^{-1})(z-z^{-1}).$$

Let $D_k$ be the magnitude of this difference. With absolute error at most $\epsilon$ in each complex trace, the two possible readings are closed disks. They are disjoint **iff** $D_k>2\epsilon$: otherwise the midpoint is a reading consistent with both. At equality they touch. Thus one delayed read can suffice given the two candidates. If keeping a whole sequence of reads with independently bounded errors, there is guaranteed separation as soon as *any* sampled stride passes the threshold; otherwise the sequence of midpoints is ambiguous. Later overlap cannot erase a saved separating read.

For a dyadic control, take $z=2$, $1/z=1/2$, $g=2$. The later traces are $17/4$ and $2$. With radius $1$ the disks are disjoint; at radius $9/8$ they meet at $25/8$. At $z=\pm1$ the candidates are the same state. At $g=\pm1$ even distinct reciprocal candidates have equal readings at that stride. At the two projective poles every later trace is infinity: no finite-disk test applies.

For the shared quartic, use the same pair and radius $1$. The expanding root gives $D_1=1.71209$ (overlap) and $D_2=3.94255$ (disjoint), so the first separating tick is 2. The unit root $e^{i\theta}$ gives $D_k=3|\sin(k\theta)|$: tick 1 separates ($2.27623$), but a read delayed to tick 51 does not ($0.15504$). There $51\theta$ is only $0.0517$ radians past $37\pi$. A longer wait need not be a better measurement.

**Recovering an unknown state is a different question.** If the errors in $u=\tau(z)$ and $v=\tau(gz)$ are $e_0,e_k$, the two-read inverse above has error $(e_k-g^{-1}e_0)/(g-g^{-1})$. Its absolute error is at most $(\epsilon_k+|g|^{-1}\epsilon_0)/|g-g^{-1}|$ for $g\ne\pm1$. This worst case is attained by aligning $e_k$ and $-g^{-1}e_0$; no probabilistic cancellation is assumed. A near half-turn can thus amplify both read errors even on a bounded orbit. This is conditioning of a readout, not stabilization of the dynamics.

Replay the noise cases and the original exact echo: `cargo test --example salem_exchange reciprocal_trace`.

## Settling against rattling

Let $T_n$ be the sum of the $n$th powers of the roots of the **minimal polynomial**, an integer computed exactly by Newton identities. Write $\lambda^n=T_n-c_n$. For plastic, $c_n=2|\beta|^n\cos(n\arg\beta)$ with $|\beta|=\rho^{-1/2}$. For a Salem number, $c_n=\lambda^{-n}+\sum_j2\cos(n\theta_j)$ over its conjugate pairs on the circle. Thus $\lambda^n$ and $-c_n$ have the same fractional part; taking distance to the nearest integer discards which side of the integer the power lies on.

For the [line, plane area and volume identity](../../identities/stations.md#how-the-other-two-solutions-move-a-point), distinguish plastic’s **damped** circle coordinate from a Salem conjugate of modulus one. A fixed split scales each mode; it does not feed one into the other.

**Proved.** For plastic, $|c_n|\le2\rho^{-n/2}$, so the powers settle geometrically onto integers. For a Salem number with $k$ conjugate pairs on the circle, $|c_n|\le1+2k$, and those terms never decay. **Cited.** Salem powers are dense but not uniformly distributed modulo one. Their limiting law *modulo one* is that of $2\sum\cos\theta_j$ reduced modulo one, for independent uniform angles ([Smyth](https://arxiv.org/abs/1408.0195), section 3.4, citing Salem, *Algebraic Numbers and Fourier Analysis*, Theorem V).

A time shuffle preserves the histogram of a finite correction sequence but not its order. Neither a histogram nor an identifiable cosine component certifies detection of unknown faults.

## Can the rattling reveal a fault in an audio filter?

The drive $T_n-\lambda^n-\lambda^{-n}$ is already the sum of the unit-pair cosines. Playing those same tones with the same phases gives the same input, not an independent comparison. Detecting a fault requires exciting its band and measuring the response against a healthy reference. No coverage rate follows from the trace identity.

## What this does not claim

No new morphic number: $\phi$ and $\rho$ are the two **positive real** morphic numbers ([morphic numbers](../morphic-numbers.md)). No statement on whether Lehmer's number is the smallest Salem number; it is the smallest known ([Smyth](https://arxiv.org/abs/1408.0195)). No physical mechanism, sensor benefit or scheduling rule follows from the ladders. No library interface, kernel or default changes.
