# Three readers: share the bits or duplicate the record?

These are choices for storing a known record, not another measurement of the [rank-twelve relay](lattice.md#a-relay-using-the-shared-four-coordinates).

## How many bits let any two readers recover a point number?

**Six bits for 16 choices, eight for 17.** Here the sender already knows the local point number. Three identified readers each store a fixed number of bits. One reader can go missing, and the other two must recover the number without side information.

For $M\ge1$ choices put $k=\lceil\log_2 M\rceil$. Each pair of widths must sum to at least $k$: otherwise two numbers give that pair the same record. Adding the three bounds counts each bit twice. The total must therefore be at least $\lceil3k/2\rceil$ bits.

Write the index from $0$ through $M-1$ in $k$ bits. Split it into a high part $a$ of width $\lfloor k/2\rfloor$ and a low part $b$ of width $\lceil k/2\rceil$. Store $a$, $b$ and $a\oplus b$, padding $a$ on the left with zeros only for XOR. The first two parts concatenate directly. With either one missing, XOR the other with the third and discard any padding. These widths attain the bound, even for the single choice that needs no bits.

[Rabin’s information dispersal](https://doi.org/10.1145/62044.62050) stores $n$ pieces of length $L/m$ for a file of length $L$ recoverable from any $m$. The factor $3/2$ fits a four-bit index exactly: widths $(2,2,2)$. For 17 choices a five-bit index needs $(2,3,3)$, a factor of $8/5$ rather than $3/2$. Only 17 of the 32 bit patterns are inputs. Two full copies and an empty third reader would cost ten bits.

**Can two labels wait for each other?** Two separate 17-way records cost 16 bits. Joining two five-bit indices before splitting costs 15. Instead rank the pair as $17i+j$: the 289 choices fit in nine bits, so widths $(4,5,5)$ cost **14** and no less will do. Divide by 17 for $i$ and take the remainder for $j$. Use this when both labels are ready together. If the first must survive a loss before the second arrives, it still needs eight bits on its own.

Knowing **which** reader is missing matters. With 17 choices, a report of $(0,0,1)$ leaves three possible indices if one share is wrong: **8** if the first is wrong, **1** if the second is wrong, **0** if the third is wrong. The scheme offers neither secrecy nor correction of an unidentified error.

Replay every index and missing reader: `cargo test --locked --offline --test research_witnesses any_two_readers`.

[The Lean proof](../../../proofs/lean/TwoOfThree.lean) derives the pair capacities
from the decoders, then checks the lower bound and all three tagged erasure inverses
for any number of valid labels, including odd widths. It does not certify the Rust
implementation. From the checkout root:

```sh
(cd proofs/lean && lean -DwarningAsError=true TwoOfThree.lean)
```

### Does recovering from lost shares also keep a secret?

**Not for the point number above.** Any two shares recover its two
pieces, and either of the first two shares already reveals its piece.
[Shamir’s threshold scheme, §2](https://doi.org/10.1145/359168.359176)
asks a different question. Over a prime field with more elements than
readers, use distinct nonzero evaluation points and a polynomial of
degree at most $k-1$. Its constant term is the secret; the other $k-1$
coefficients are independent uniform draws. Any $k$ genuine indexed
values interpolate the polynomial. For $k-1$ observed values and
each candidate secret, adding the value at zero gives exactly one
interpolant. Hence the observations have the same likelihood for each
secret: they do not change its prior probabilities.

For a three-out-of-three bit, draw two independent fair bits $a,b$
and store $(a,b,a\oplus b\oplus s)$. Each pair sees all four values
once under either secret; the XOR of all three recovers $s$. Fix $a$
instead and readers of the last two shares can learn $s$ from their
pair. The deterministic point code uses the even-parity triples
with $(a,b)$ as data, not as random masks; a pair recovers that data,
exactly what the privacy comparison must forbid.

Keep the point encoding for known erasures. Use a different contract
if smaller groups must learn nothing. Neither comparison corrects a
wrong share, grants authority to combine shares or prices delivery.
The [finite replay](../../../tests/research_witnesses.rs) also checks
degree-two sharing modulo five: all 25 pair values occur once for
each secret and the three values recover the constant term.

## When do two full copies cost less than three shares?

**If the shortest side is less than a quarter of the perimeter, duplicate at its two ends.** This is a distance-weighted rank price, not storage size or measured network cost. The host knows a positive even number $2k$ of input bits, uses binary linear shares, permits an empty third share, and must recover from any two. For triangle perimeter $P$ and opposite sides $s_i$, charge $w_i=P/2-s_i$ per independent bit at site $i$. These nonnegative prices solve $w_i+w_j=d_{ij}$. Charge actual writes, delivery and delay separately.

If each share rank is at least $k$, the bill is at least $kP/2$, attained by two halves and their XOR. Otherwise take the smallest rank $m<k$ at site $i$. Recovery forces each other rank to be at least $2k-m$, since any two ranks must sum to at least $2k$. The bill is at least $m w_i+(2k-m)s_i$, linear between the costs at $m=0$ and $m=k$. Both extremes are realizable: the first makes two full copies, the second uses XOR. The minimum is $\min(kP/2,2k\min_i s_i)$.

For 16 labels on unit sides, six bits cost **3** and two copies cost **4**. On sides $1,2,2$, the same six bits cost **5**; eight bits duplicated at the closest pair cost **4**. At $\min_i s_i=P/4$ the costs tie. A host paying only for storage should not switch.

### Does the replay pay for distance?

**No.** The [Rust replay](../../../tests/research_witnesses.rs) runs in
one process. Its three sites are labelled slots, not machines. The writer
knows the four-bit index and can split, XOR or copy it locally. The decoder
gets only the two surviving slots and their identities. It may not read
the writer’s index again. The storage test charges one per logical bit,
not per byte allocated. No message crosses a network, and the test
neither measures delay nor supplies a distance tariff.

Keep XOR for that test: write six bits and read four, with one decoding
XOR if a half is missing. Two copies at the closest pair write eight bits
and leave the third slot empty. Every surviving pair contains a full
copy, so read four bits without XOR. The sides $1,2,2$ reverse the
choice under the example rank prices, not on this host. If each reader
already knows the index, neither scheme needs to send it. Otherwise a
deployment needs separate charges for writes and actual deliveries, and
a deadline or price for delay. The replay cannot choose that placement.

Nor is the storage test a wire lower bound. To use
[*Arithmetic tensor geometry*, §1, Corollary 1.2](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf),
first exhibit a fixed product $Y$ of shared indices and $n$ independent
copies. Write $Y^{\otimes n}=Z_n+G_n+L_n$, where $Z_n$ sums $2^{o(n)}$
wire products after site-local linear maps. Require entries of $Z_n$ in
$2^{-b_n}\mathbb Z$, entries of $G_n$ in $2^{q_n}\mathbb Z$ with
integers $q_n\ge1$, $b_n\ge0$, $b_n=o(q_n)$, and
$\|L_n\|_F/\|Y\|_F^n\to0$. The largest weighted wire length among
summands is then at least $n\,w(Y)-o(n)$ for shared-index price $w(Y)$.
Recovering one label from any pair does not by itself specify such a
target or justify either error allowance.

### What does the cut rank see?

[*Arithmetic tensor geometry*, Appendix A, Theorem A.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf) gives the flattening rank of the indicator of a finite abelian subgroup $C$, or a translate, as $|\pi_S C||\pi_{S^c}C|/|C|$. At a cut, rows and columns separate into matching coset classes; each nonzero block is all ones, and different blocks have disjoint supports. For a singleton share the pair opposite determines the input, so the cut rank is $2^{r_i}$ for single-site bit rank $r_i$. For two-bit halves the ranks are **4, 4, 4**. In the paper's three-point cut integral every separating interval isolates one site. The integrated weights for isolates of $i$ and $j$ sum to $d_{ij}$, so the price above is the corresponding spectral value for these linear shares, not a tariff inferred from running the relay.

At the middle gap of the [modulo-three return tape](lattice.md#a-relay-using-the-shared-four-coordinates), both sides have $3^6$ distinct projections and $3^{11}$ legal tapes; the cut rank is **3**, unchanged if the required residue moves from zero to one. Remove just the zero tape instead: the projections stay the same, but the rank becomes **4**. The subgroup formula no longer applies. With the promised linear constraint the same three prefix residues suffice to check membership; neither the rank nor the residue reconstructs the discarded prefix. The cut model alone does not justify changing the record format or estimating delivery cost.

Replay the tariff bounds and indicator-matrix ranks independently:
`cargo test --locked --offline --test research_witnesses reader_placement_minimizes_weighted_pair_capacity`
and `cargo test --locked --offline --test research_witnesses relay_cut_rank_matches_subgroup_projections`.

The [four-reader digit experiment](../../research/phase/switching-notch.md#can-four-readers-discard-a-digit-before-choosing-a-basis)
adds a coherent preparation and a choice of basis. The subgroup alone
does not decide which operations can preserve that later measurement.

### Does the source use least memory or leave greatest uncertainty?

**Two copies can separate the predictions, but a hidden coin can erase
the distinction.** Fix one pure four-qubit preparation. Reading $abcd$
in the ordinary ($Z$) basis gives each even-parity word with probability
$1/8$ and nothing else. Also give both rules the same correlation
$t=\langle X_a X_b\rangle=1/2$, where $X$ flips a bit. Now compare
two independent emissions. At $a$ measure whether the two local qubits
are symmetric ($+1$) or antisymmetric ($-1$) under exchange; do the same
at $b$. Predict the mean **product** of these signs before seeing it:

| Rule at the cut $ab$ versus $cd$ | Predicted mean |
| --- | ---: |
| Minimize exact Schmidt rank (coherent memory dimension across this cut) | $1/2$ |
| Maximize von Neumann entropy of $ab$ | $5/16$ |
| Neither: one parity block aligned, the other cancelling | $3/8$ |

The printed words have three bits of Shannon entropy in **every** case.
The whole pure state has zero von Neumann entropy. Neither selects a
preparation. We are testing rules about a **part** of that state, not
claiming that nature optimizes either quantity.

**Which states actually fit?** Write the amplitudes as a matrix $M$,
rows $ab$, columns $cd$. As in the [indicator cut](#what-does-the-cut-rank-see),
order each side by parity: $(00,11)$ then $(01,10)$. Each matching block
has four entries of magnitude $1/\sqrt{8}$, now with arbitrary phases.
Tracing out $cd$ gives $MM^\dagger$ with two blocks

$$
\rho_j=\frac14\begin{pmatrix}1&\bar z_j\\ z_j&1\end{pmatrix},
\qquad j=0,1,\qquad \operatorname{Re}(z_0+z_1)=2t.
$$

Indeed $X_aX_b$ exchanges the two rows in each block. Each $z_j$ is the
average of the two unit phasors for second-row phase minus first-row
phase in the same column. Every point $r e^{i\theta}$ of the closed
unit disk occurs: take those differences to be $\theta\pm\arccos r$.
Choose the blocks independently. This gives pure sources, not just
positive matrices passing the observed tests.

The eigenvalues per block are $(1\pm|z_j|)/4$. Their nonzero count
equals the rank of $M$: an exact factorization through $k$ intermediate
amplitudes has rank at most $k$, and a singular value decomposition
attains equality. Both blocks must contribute. **All** minimum-rank
sources have $|z_0|=|z_1|=1$ subject to the real-sum constraint, and
conversely. For any $-1\le t\le1$ take both phases $\arccos t$.

For [von Neumann entropy](https://cs.uwaterloo.ca/~watrous/TQI/TQI.5.pdf)
take the Shannon entropy of these four eigenvalues. It is one bit plus
the average of $h_2((1+|z_j|)/2)$, with $h_2$ binary entropy. Removing
any imaginary part strictly improves this score; on the real diameter
$h_2((1+x)/2)$ is strictly concave and even. Thus **all** maximizers
have $z_0=z_1=t$, and every phase assignment giving these values wins.
This fixes the reduced state, not the whole source.

**Check the withheld reading.** The two local exchanges together swap
$ab$. The [two-copy purity method](https://arxiv.org/abs/1205.1521)
uses $\operatorname{tr}[S(A\otimes B)]=\operatorname{tr}(AB)$ for
exchange $S$ (expand in a product basis). With $A=B=\rho_{ab}$ the mean is

$$
P=\frac14+\frac{|z_0|^2+|z_1|^2}{8}
\quad\in\quad\left[\frac{1+t^2}{4},\frac12\right].
$$

Every intermediate value occurs: take $z_0=z_1=t+iy$ from the real
axis to the circle. The lower bound follows by averaging squares, the
upper from the unit disks. Equality picks exactly the entropy and rank
winners respectively. They tie only at $t=\pm1$. At $t=1/2$ the
interior example $(1,0)$ rules out both. Each single qubit is maximally
mixed (flipping just one bit leaves the support), so each swap alone
has mean $1/2$. The joint probabilities in order $++,+-,-+,--$ are
$(2+P,1-P,1-P,P)/4$.

**What does it cost to decide?** For exact $t$, absolute error strictly
below half the gap, $(1-t^2)/8$ ($3/32$ here), separates the two
predictions if one holds. Otherwise compare the uncertainty interval
with each prediction; it can miss both. Allow for uncertainty in $t$
as well if estimated. One setting needs two synchronized copies and
joint operations across them. No such coupling is necessary if the
source repeats: on fresh single copies add three calibrated product
settings. With $Y|0\rangle=i|1\rangle$, writing $z_j=x_j+i y_j$,

$$
(\langle YY\rangle,\langle YX\rangle,\langle XY\rangle)
=\tfrac12(x_1-x_0,y_0+y_1,y_0-y_1)
$$

on $ab$. Together with $t$ these recover both complex numbers. The
vector length is zero for maximum entropy and $\sqrt{1-t^2}$ for
minimum rank; a Euclidean error below half that distance suffices.
Neither comparison prices one setting as one exact observation.

**Change only how long a choice lasts.** Multiply every amplitude of
the unsigned source by $e^{i s a\pi/3}$ with a fair sign $s$. Each
choice minimizes rank, with both $z_j=e^{i s\pi/3}$. Whether the sign
is drawn per emission or once per pair, the full one-copy averages
agree. On $ab$ they match the entropy winner exactly. Redrawing
independently therefore mimics even its entire paired swap table:
the two-copy reduction is the product of the averages. Sharing a sign
within each pair gives $1/2$ instead. More generally equal signs give
$1/2$ and opposite signs $1/8$ by the overlap identity, so the mimic
needs agreement probability $1/2$. No meter on $ab$ alone can separate
the independent lottery from that fixed entropy winner, even across
copies. This does not say their four-site states agree.

Replay the model, not a device measurement:
`cargo test --locked --offline --test research_witnesses swap_mean`.
The test projects the paired amplitudes onto all four sign outcomes,
including both ties and the hidden-sign controls, without using purity
to compute the probabilities.

### Can one paired measurement decide the entropy inequality?

**Yes, for a fixed pure source with equal probabilities on the eight
even words.** Measure exchange on the two copies at each of \(a,b,c,d\).
Keep only the three means \(P_{ab},P_{ac},P_{ad}\) of the products of
local signs with \(a\). They decide whether the three pair entropies sum
to at least four bits, even when they do not determine the individual
spectra. The [tripartite information](https://arxiv.org/abs/1512.03751)
of \(a,b,c\) is four minus this sum: each singleton is maximally mixed,
and purity equates the entropies of complementary cuts.

**Why the cuts are linked.** Pair each even word with its bitwise
complement. The phases of the four amplitude products, in representative
order \(0000,0011,0101,0110\), can be written
\[
A+B+C,\quad A-B-C,\quad -A+B-C,\quad -A-B+C
\]
after subtracting a common phase. Conversely, put these phases on the
representatives and zero on their complements to realize any \(A,B,C\).
For cut \(ab\), each parity block of the coefficient matrix has two
rows and two columns. The relative phases of its two row-interference
terms differ by the phase difference of the two complementary products
in that block. Those differences are \(2(B+C)\) and \(2(B-C)\).
Thus the two squared coherence magnitudes in the reduced blocks are
\(\cos^2(B+C),\cos^2(B-C)\); the other cuts use \(A,C\) and \(A,B\).
For squared magnitude \(q\) a block contributes the eigenvalues
\((1\pm\sqrt q)/4\).

By the [two-copy exchange identity](#does-the-source-use-least-memory-or-leave-greatest-uncertainty),
the product mean is the purity of the corresponding pair. For each cut
with squared magnitudes \(q_+,q_-\) it is \(1/4+(q_++q_-)/8\).
Writing \(x=\cos(2A),\ y=\cos(2B),\ z=\cos(2C)\) gives the full joint
constraint:
\[
(8P_{ab}-3,\ 8P_{ac}-3,\ 8P_{ad}-3)=(yz,xz,xy).
\]
Every point of the cube \([-1,1]^3\) for \((x,y,z)\) is realizable by the
phase construction above. This does not make the three **products**
independent.

**Exact decision.** For nonzero products \((p,q,r)=(yz,xz,xy)\), take
\(x=\sqrt{qr/p},\ y=r/x,\ z=q/x\). A feasible triple has positive
radicand and all three coordinates in the cube; the other choice changes
all signs. For the two cosines \(u,v\) of a cut the unordered pair of
squared magnitudes is
\[
Q_\pm(u,v)=\frac{1+uv\pm\sqrt{(1-u^2)(1-v^2)}}2.
\]
The simultaneous sign change leaves these unchanged. Write
\(g(Q)=h_2((1+\sqrt Q)/2)\), where \(h_2\) is binary entropy with the
continuous endpoint values. Sum \(g(Q_+)+g(Q_-)\) over the three cuts:
the entropy inequality holds exactly when this sum is at least two.

If any product is zero, at least one cosine is zero, say \(x=0\).
For either cut involving \(x\), the two squared magnitudes are \(Q\) and
\(1-Q\). Strict concavity of \(g\) and its values \(g(0)=1,\ g(1)=0\)
give \(g(Q)+g(1-Q)\ge1\), with equality only at the endpoints.
Indeed \(g(Q)=1-\sum_{n\ge1}Q^n/[2n(2n-1)\ln2]\), by expanding the
binary entropy. If both cuts attain equality, the other cosines
must also vanish, where the third cut contributes one. Otherwise at
least one of the two is already strictly above one. **Every feasible
zero-product triple strictly satisfies the inequality.** No division
or numerical zero threshold is needed. Exactly two nonzero products
are impossible; with one nonzero product its magnitude must be at most one.

**What spectra are identified?** All three are determined in the nonzero
case and when the lone nonzero product has magnitude one. With a lone
product of smaller magnitude, vary either participating cosine from unit
magnitude to the square root of the product magnitude and choose the
other to keep the product fixed. This changes both magnitudes and
the square-root term in \(Q_\pm\); none of the three spectra is determined.
When all products vanish, at most one cosine can be nonzero. Varying
that cosine can change any specified pair spectrum. For instance, take
\(A=B=\pi/4\) and \(C=0\) or \(\pi/4\). Both read \(P=3/8\) on every pair.
For \(ab\) the first has two equal nonzero coherence magnitudes
\(1/\sqrt2\), the second has magnitudes \(0,1\). A single purity does not
give even a single pair entropy here.

### Price the decision, not three exact numbers

Use one simultaneous setting with \(N\) independent pairs of emissions:
\(2N\) preparations and four local two-copy exchanges per pair, with
no gates between sites. Predeclare the budget and calibration allowance.
For each product, put each missing sign product at \(-1\) in a lower
stream and \(+1\) in an upper stream, keeping the total attempt count
in both. Subtract and add \(\sqrt{2\ln(6/\delta)/N}\) to the respective
sample means and widen for bounded calibration bias. The six one-sided
Hoeffding bounds cover all three ideal means together with confidence
at least \(1-\delta\); products on the same shot need not be independent.
This does not rely on losses being representative.

For uncertain means, transform their intervals by \(8P-3\). Subdivide
the cosine cube into boxes. Discard a box only if a product interval
misses its measured interval; on the others enclose \(Q_\pm\) and \(g\)
with outward-rounded interval evaluation (clipping \(Q\) to \([0,1]\)).
Report satisfaction if all surviving lower bounds on the six-term sum
are at least two, violation if all upper bounds are below two. No
surviving box rejects the promised model at that allowance; a budget
exhausted with neither sign certified is **inconclusive**. Do not turn a
noisy near-zero product or a near-equality result into an exact claim.

**A hidden lottery changes the question.** Start with the unsigned even
state and, with equal probability, do or do not apply a phase flip at
site \(a\). Each branch has purity \(1/2\) on all three measured pairs;
the one-copy mixture has all three of these pair states maximally mixed.
Redrawing for each copy gives exchange means \(1/4\). Sharing the choice
within each pair gives \(1/2\), the same as the fixed unsigned pure source,
although their one-copy entropies differ. Neither the pure-source
premise nor independence within pairs is verified by these three means.

Run `cargo test --locked --offline --test research_witnesses parity_entropy`.
The [replay](../../../tests/research_witnesses/parity_entropy.rs) changes
the two-copy basis on all four local pairs, and independently forms
and diagonalizes the reduced matrices from amplitudes. The unsigned
state gives a sum of 3, and \((A,B,C)=(0,0,\pi/2)\) gives 5. For equality
use \((0,0,\arccos(2p-1))\) where \(p\in(1/2,1)\) uniquely solves
\(h_2(p)=1/2\): two pair entropies are \(3/2\), the third is 1.
The replay approximates that parameter, checks the ambiguous spectra
and lottery, and compares within \(2\cdot10^{-13}\), not by an exact
floating-point sign test. This is a finite model, not a device result.

### Can exchange decide the same sum for a mixed source?

**Saving all four exchange signs is not enough. A second setting on
the same meters is.** Keep the uniform diagonal on the eight even
words, but allow any fixed density matrix on that support. Use
independent preparations, also within each pair. The question is
whether \(S_{ab}+S_{ac}+S_{ad}\ge4\); for mixed sources this is not
the pure-state tripartite-information or graph test.

**The entire first table can tie.** Pair each word \(x\) with its
complement and write \([x]\) for the class. Set
\(\rho_{xy}=G_{[x],[y]}/8\) on the even words. The real Gram matrix
\(G\) has diagonal 1, entry \(a\) from the `0000` class to the
other three, and entry \(b\) between those three. Compare
\((a,b)=(1/\sqrt2,1)\) and \((\sqrt3/2,\sqrt3/2)\). The first uses three
copies of one unit vector and a fourth at overlap \(1/\sqrt2\); the
second has \(G=(1-b)I+b\,\mathbf1\mathbf1^\mathsf T\). Thus both states
are positive and trace one: their matrix on the normalized complement
pairs is \(G/4\), with zero on the orthogonal subspace.

By the [exchange identity](https://arxiv.org/abs/1205.1521),
the mean of a product of signs is the purity on that subset.
The empty product is 1 and each singleton is \(I/2\). Each pair has
even and odd blocks with diagonal \(1/4\) and off-diagonal \(a/4,b/4\)
respectively: each surviving off-diagonal adds two entries of \(\rho\).
Each triple has two parity blocks, each a reordered \(G/8\), since
fixing the discarded bit selects exactly one word per class. The full
purity is \(\operatorname{tr}(G^2)/16\). In both sources
\(\operatorname{tr}(G^2)=4+6(a^2+b^2)=13\); the means by subset size
are therefore \(1,1/2,7/16,13/32,13/16\). Expanding the indicator for
any four-sign word as a product of four factors \((1\pm s_i)/2\)
shows why all sixteen probabilities tie, not just the three pair means.

The entropy sums do not tie. Each cut contributes
\(1+[h_2((1+a)/2)+h_2((1+b)/2)]/2\). The first sum is in
\((3.90,3.91)\) bits and the second in \((4.06,4.07)\). These strict
brackets can also be obtained from
\(\ln v=2\sum_{j\ge0}z^{2j+1}/(2j+1)\), \(z=(v-1)/(v+1)\):
after 128 terms the absolute remainder is bounded by
\(2|z|^{257}/(257(1-z^2))\). Use the zero-probability entropy term
by continuity. These are two fixed mixed sources, not a hidden draw
shared by the copies.

**Change the phase on copy two.** For any supported source, a pair
has the same parity blocks and diagonal, with possibly complex
off-diagonals \(u/4,v/4\). Apply \(\operatorname{diag}(1,i)\) at all
four sites of copy two, then repeat the local exchanges. On the pair
the phase is \(\operatorname{diag}(1,i,i,-1)\) in bit order:
it negates the even coherence and leaves the odd one alone. On the
discarded sites its effect cancels in the trace. The ordinary and
rotated pair means \(P,R\) are therefore the purity and the overlap
with the rotated pair state:
\[
P=\tfrac14+(|u|^2+|v|^2)/8,\qquad
R=\tfrac14+(-|u|^2+|v|^2)/8 .
\]
In particular \(R=5/16\) on the first source and \(1/4\) on the second.
For every source in the promise the squared magnitudes are
\(4(P-R),\,4(P+R)-2\). The four eigenvalues are
\((1\pm|u|)/4,\,(1\pm|v|)/4\); the phases need not be recovered.

**If only single-copy meters are available**, use `XXXX`, `YYYY`,
`XYYY` and `YXXX` with \(a\) first, and retain the *pair* means with
site \(a\), not the four-site products. With the usual convention
\(Y|0\rangle=i|1\rangle\), the pair means give
\[
u=\langle XX\rangle-\langle YY\rangle
  -i(\langle XY\rangle+\langle YX\rangle),\qquad
v=\langle XX\rangle+\langle YY\rangle
  +i(\langle XY\rangle-\langle YX\rangle).
\]
This recovers more than the spectra but requires four settings rather
than two. At \(N\) independent attempts per setting both use \(4N\)
preparations. Exchange uses \(8N\) local two-copy measurements and
\(4N\) phase turns on second copies. The other route uses \(16N\)
single-site Pauli measurements and no two-copy coupling. Compare with
the same support, source and calibration budget; these counts do not
rank devices or optimize over other meters.

**With uncertainty, bound the decision.** Use the all-attempt
missing-sign bounds from the [pure test](#price-the-decision-not-three-exact-numbers).
For \(m\) scored means use radius \(\sqrt{2\ln(2m/\delta)/N}\)
on the lower and upper streams, plus their calibration allowances
(\(m=6\) for exchange, \(12\) for Pauli). The two exchange intervals
propagate linearly into squared magnitudes; the Pauli intervals give
rectangles in the complex plane whose nearest and farthest distances
bound magnitudes. Intersect with the physical ranges and bound the
entropy: it decreases as either magnitude increases. Report
**inconclusive** when the bounds straddle four. For instance with
centers at the first source's exchange means and total allowance
\(1/16\) per mean, the same intervals contain both sources.

Run `cargo test --locked --offline --test research_witnesses mixed_parity_entropy`.
The [replay](../../../tests/research_witnesses/mixed_parity_entropy.rs)
projects both density matrices onto the local two-copy eigenbasis,
checks every subset moment by partial traces, and compares spectra
from both readout routes against direct diagonalization, including a
complex-coherence control. These are model predictions, not measurements.

### What must survive between two undos?

**Keep one running sum modulo three, not eleven copies of it.** Take
one right-and-middle edit at turnaround, arbitrary initial registers and
the matched differences of $L_7-L_0$ at undos 1 through 12. For
[unbounded edits observed modulo $m$](lattice.md#a-relay-using-the-shared-four-coordinates),
if $3\nmid m$ every tape lifts. One state suffices and every cut has
rank one. Otherwise start at zero and add $h_i y_i$ modulo three, with
$h=(1,-1,-1,1,0,-1,0,-1,-1,0,0,1)$. Accept exactly zero at the end.

At **every** internal gap, the first entry alone can set the prefix
sum to any $r$. A suffix zero except for $-r\bmod 3$ in the last
position accepts that class and rejects both others. Equal sums allow
exactly the same suffixes. Thus the membership matrix consists of three
disjoint all-ones blocks pairing opposite sums, of total rank three.
Even the shortest prefix with two active entries loses information:
`00` and `11` have the same sum.

This is the [Forney–Trott minimal state](https://doi.org/10.1109/18.259635).
In their [one-sided quotient (§V.A, Theorems 5.1–5.2)](https://arxiv.org/abs/cs/0408038),
take the subgroup of legal tapes. Divide its prefix projection by
prefixes extendible by zeros. Here the projection is full and that
subgroup is the kernel of the prefix sum; all projections are finite
and closed. The quotient counts states **at a known gap**, not a cursor,
the outward references or a reconstruction buffer.

At unit spacing the sum of log ranks is $11\log_2 3$ bit-length units.
One reader needs only two fixed bits of working state for the sum;
separate fixed-width handoffs would send 22 bits. If measurements can
be rearranged before placement, group the eight nonzero weights together.
Only seven gaps then separate active sites, the minimum span of eight
distinct unit slots. This does not shorten the recorded undo sequence.
After the last active site a zero-sum test still has to report its
verdict: a rank-one cut can include entirely forbidden rows.

In the plane a line cut has rank three exactly when it splits the
active sites. For each unit normal the offsets doing so span the
projected width of their hull. Integrate that width over half a turn
and divide by two: the result is half the perimeter, since twice
the width is the sum of absolute edge projections and each integrates
to twice its edge length. Multiply by $\log_2 3$ for the cut price.
For the eight boundary lattice points of a $2\times2$ square this is
$4\log_2 3$, even if an inactive site is arbitrarily far away.
Neither this price nor a count of states fixes a network protocol.

## Does adding a reader on the line increase the price?

**Not for the same label inside the existing span.** The price in [*Euclidean geometry in the asymptotic spectrum of tensors*, Theorem 1.1, Figure 1 and §1.1](https://raw.githubusercontent.com/openai/math/92b516ef8e2abf66c3db7aa31438d3010bc7956f/preprints/Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026/paper.pdf)
is the span times $\log_2 q$ for a $q$-valued label on a line. For readers at
0, 1 and 3, the cuts in gaps of length 1 and 2 each have rank 4 for one
common four-valued label. Three independent four-valued labels, one per pair,
have rank 16 at each cut: two independent labels cross it. Rows and columns
with the same crossing tuple form one all-ones block; distinct tuples have
disjoint row and column sets. The length-weighted log ranks are **6 and 12**.

Forwarding attains both prices under the same line rules: start each label
at its leftmost reader, with no copies elsewhere or outside channel. Send
the common two bits once across each gap; for the pair labels, forward two
bits along each of the spans of lengths 1, 2 and 3. With the labels on the
right held fixed, the right side must distinguish every crossing tuple,
so a fixed-length message across each gap needs two bits or four, respectively.

Removing the reader at 1 leaves the common label's span and price unchanged.
Moving it to 4 instead raises the price to 8, although the two nonempty cuts
still have rank 4. The geometry prices a requested placement, not permission
to drop a reader or replace three independent labels with one. These are
different requests, not a compression ratio or a measured delivery cost.

## Which digits pay when a wrapping tap moves?

For the full-support record $r_i=j_i x\bmod m$ of one held opening
$x\in\mathbb Z/m$, **each visible prime-power digit is an independent
shared label**. At an exact prime power $p^e\parallel m$, remove the unit in $j_i$ after factoring
out its power of $p$. The local alphabet then records
$x\bmod p^{h_i}$, where $h_i=e-\min(e,v_p(j_i))$ and $v_p(0)=\infty$.
Chinese remaindering makes the prime factors independent, and a
base-$p$ expansion makes the digits independently range from $0$ to
$p-1$. Thus the indicator, after local relabeling on the observed
alphabets, is the tensor product of $p$-valued diagonals on
$I_{p,d}=\{i:h_i\ge d\}$. Omit unobserved digits; multiple openings with
the same complete report create one indicator entry, not a multiplicity.
By [*Arithmetic tensor geometry*, §1.1 and Theorem 1.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
the exact planar log spectral value is
$\sum_{p,d}\Delta(I_{p,d})\log_2 p$, with $\Delta$ the hull's
half-perimeter (span for collinear sites, zero for one point).

To count a cut rank independently, put $g_S=\gcd(m,\{j_i:i\in S\})$.
The projected image has $m/g_S$ labels, since its kernel consists of
multiples of $m/g_S$. For the full image subgroup $C$, in the cut matrix
each nonzero row is a column coset of the subgroup paired with the
zero row. Two such cosets are equal or disjoint; each contains
$|C|/|\pi_S C|$ columns. Therefore the rank is
$|\pi_S C||\pi_{S^c}C|/|C|=m g_{\rm all}/(g_Sg_{S^c})$.
Equivalently, from the product above, count one factor $p$ per
digit whose sites straddle the cut.

At modulus 12, taps $(1,2,3,6)$ placed at $(0,1,3,4)$ have cut ranks
$(12,4,2)$ across gaps of lengths $(1,2,1)$. The low binary digit
spans four units, the high binary digit spans three and the ternary
digit spans one: the price is $7+\log_2 3$. Full support matters.
At modulus 6, taps $(2,3)$ have the two CRT alphabets of sizes
3 and 2; their indicator is all ones. Removing only the opening zero
leaves both alphabets intact but changes rank from one to two.

Now put the first three modulus-12 taps at $(0,0),(1,0),(0,1)$ and
the last at $(s,0)$, $s\ge0$. Only the low binary digit sees the
moving tap. For $a=\max(1,s)$ the price is
$$1+\log_2 3+\frac{a+1+\sqrt{a^2+1}}2.$$
It is constant up through $s=1$. After that it rises even though
the least number of independent domains distinguishing two
openings remains two: the high binary digit and the ternary
digit each have two domains. In general, an opening difference of
order $o$ is invisible at tap $j_i$ exactly when $o\mid j_i$. The
order-$p$ differences therefore attain the domain counts for the
top digit of $p$, and an order divisible by $p$ cannot see fewer
domains. The smallest of these prime counts is the distance between
openings, zero if the whole record aliases two of them.

Conversely, place two full reads at 0 and 2 and a third independent
full read at 1. The span and spectral price are unchanged; distance
rises from two to three, so one arbitrary substitution is now
correctable. Having an existing domain copy its value to the midpoint
does not raise domain distance. Neither spectral price settles what
it costs to operate, timestamp or deliver the extra measurement.

`cargo test --locked --offline --test research_witnesses cyclic_placement -- --nocapture`
checks the actual indicator matrices, literal tap fibers and all
single substitutions in the independent three-read control.

## Does copying a bit cost the same as computing parity?

**No, and the two prices answer different questions.** Put readers at
$0,1$ with a common bit $s$ and separate private bits $a,b$. Add a reader
at $z=1/2+ih$. Keep all old records in every one of the eight assignments.
[*Simultaneous adelic comparison*, p. 4, “The cost of a record”](https://raw.githubusercontent.com/openai/math/b114a055eff859a44125453ac48797b1e16702db/preprints/Simultaneous-adelic-comparison-and-arithmetic-tensor-geometry-December-14-2026/paper.pdf)
prices the new tensor minus the old, not transmission of a message.
Divide that difference by $\log 2$ here.

Initially the shared binary diagonal has value $1$, and summing the
independent private factors gives a product of value zero. Recording
$s$ at $z$ enlarges that diagonal to the triangle, leaving the product
unchanged. The flat diagonal law gives value
$C=\tfrac12+\sqrt{\tfrac14+h^2}$ (half the perimeter, or the span when
flat). The increment $C-1$ is an equality for these particular
diagonals; [*Arithmetic tensor geometry*, Corollary 4.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
only bounds a general readable label's copying increment from above.

Recording $a\oplus b$ leaves the original shared diagonal in place.
With $u=e_0+e_1$ and $v=e_0-e_1$, the extra factor is
$$\sum_{a,b}e_a\otimes e_b\otimes e_{a\oplus b}=(u^{\otimes3}+v^{\otimes3})/2.$$
Each even entry gets $(1+1)/2=1$ and each odd entry gets $(1-1)/2=0$.
Over $\mathbb C$ the basis changes and nonzero scale are invertible,
so the factor is equivalent to a binary diagonal. Theorem 4.2 gives
value $C$ for it; additivity of the log value under tensor product
gives $1+C$ for the whole record. The two **increments** are $0,1$
at the midpoint and $1/2,3/2$ at the equilateral corner.

For exact simultaneous deterministic messages of fixed lengths, with
no other links, a reader who lacks $s$ needs one transmitted bit to
copy it. If it already caches $s$, none is needed. Parity needs two
bits in either case: fix $s$ and one private bit, and vary the other.
If its sender cannot distinguish the two cases in its message, the
receiver cannot either. Sending the two private bits attains the bound.
Thus even a zero geometric increment need not be a free host update.

### Where does the sum-and-difference conversion fail?

The matrix with columns $u,v$ squares to $2I$, so it is invertible
over $\mathbb F_3$ and over the $2$-adic field $\mathbb Q_2$. Its
inverse divides by two and does not act on all of $\mathbb Z_2^2$;
modulo two both columns are $(1,1)^\mathsf T$. Parity itself survives.
Fixing the last bit gives slices $I$ and $S=\left(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\right)$.
Over $\mathbb F_2$ the only nonzero combinations are $I,S,I+S$, of
ranks $2,2,1$, so two independent rank-one matrices cannot span them.
Over $\mathbb F_3$, $I+S$ and $I-S$ are both rank one and span the
slices. This obstruction is to a change of representation in the
specified ring or field, not an adelic price or a communication tariff.

## Can a shared price detect a reflection or authorize a joint operation?

**Neither.** For sites $0,1,1/2+ih$, one common binary label has price
$C=1/2+\sqrt{1/4+h^2}$ by [*Arithmetic tensor geometry*, §1.1 and Theorem 4.2](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf).
This is 1 at the flat midpoint and $3/2$ at the unit equilateral corner.
For smooth $h(t)$ the reflected path $-h(t)$ has the same $C(t)$ and
$C'(t)=hh'/\sqrt{1/4+h^2}$, but the signed area is $h/2$ and reverses.
At $h=0$ even the areas tie; on the promised pair $h(t)=\pm t$, one bit
naming the departure suffices if the reader cannot take another sample.
Like the equal dot product in the [transported-reader test](../recurrences/steps.md#did-the-reader-take-the-same-step),
the price alone misses a disagreement. If each site already knows the
branch $s$, the separate maps $e_s\mapsto e_s\otimes e_s$ write the
local tag without another wire; this does not provide $s$ to a site
that lacks it.

For a target that really requires one common bit at all three sites,
join the moving site to each endpoint with a binary wire. At the
moving site apply $e_i\otimes e_j\mapsto [i=j]e_i$; elsewhere use
identity maps. This produces $\sum_{s=0}^1 e_s^{\otimes3}$ exactly for
wire price $2\sqrt{1/4+h^2}$. The spectral value $C$ is a lower bound
on any such exact wire-product construction by restriction monotonicity
(§3.1), not a proof that this construction is cheapest or that a host
must send $C$ bits.

**Separate sites cannot make a shared bit from a product input.**
At one site the joint linear map $1\mapsto e_0\otimes e_0+e_1\otimes e_1$
is allowed. At distinct sites, two separate maps on a product give
one outer product, of rank at most one, whereas the target matrix is
the rank-two identity. A binary wire supplies that identity at price
$d$, the exact distance (§3.2). The price tends to zero, but the rank
obstruction persists for every $d>0$; at contact the model permits
grouping because the sites are now one point.

The [four-round walk](../../research/phase/README.md#what-survives-a-contact)
puts vertices 7 and 9 at exactly $1/2+3i/4$ when $h=1/2$. When $h=1/4$
they are $(113+84i)/256$ and $(143+84i)/256$, so the wire costs $15/128$.
Both lie in the pixel $[3/8,5/8)\times[1/8,3/8)$, but the separate maps
still cannot make the identity. Group only when the operation really
shares a site; a display tie is not permission, and even physical
contact does not supply a joint operation outside this model.
