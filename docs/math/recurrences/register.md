# What a permanent register remembers about repeated splits

The short route sends pulses at ticks 2 and 3. The long route sends them at 1 and 5. For the plastic number $\rho$ with $\rho^3=\rho+1$, both have value one at $z=1/\rho$. Yet the long route minus the short one gives $z(1-z)(1-z^2-z^3)$, which is $-2$ at $z=-1$. A parity read distinguishes the routes without [separating every source history](separation.md).

## Which changes survive in a walk?

Run `cargo run --locked --offline --release --features experimental --example joining_return -- --register-walk` for the [replay](../../../examples/joining_return/register_walk.rs). Put \(D(z)=1-z^2-z^3\), where \(z\) is one tick of delay. Both the short train and a native alternative \(A(z)\) have discounted value 1 at \(z=1/\rho\). If \(1-A=DC\), replacing the short train by \(A\) at tick \(t\) changes the full tape by \(z^tD(1-C)\). The replay divides by \(D\) exactly and reduces in each cyclotomic factor of \(C\); the signed contributions are then \(\pm z^t\). The forward laws \(x^5-x^4-1,\ x^5-x^2-x-1,\ x^{10}-x^9-x^4-1\) give causal lag sets \((1,5), (3,4,5), (1,6,10)\), respectively. Their cofactors are \(\Phi_6,\Phi_4,\Phi_2\Phi_6\Phi_{10}\). The short route against itself changes nothing.

The discounted value survives independently chosen edits at any finite depth: replacing a leaf by its two short children adds \(-z^tD\), and all such differences add even when arrivals overlap. The register keeps a projection of the difference, not an edit history; opposite edits at the same tick can cancel. Equality of this scalar read does not imply equality of the time tape or of any other interface measurement.

For ranks \(1,2,4\) each signed phase step moves basis coordinates by at most one, so \(k\) choices reach at most \((2k+1)^r\) points and an aligned walk reaches coordinate \(k\). The ten-turn counts start \(10,51,180,501\) and grow as \(\Theta(k^4)\): the orbit contains both signs of the four power-basis vectors, and zero-sum loops of lengths two and five can pad any path with at least four spare steps. Thus the reachable set contains the integer \(\ell_1\) ball of radius \(k-4\) for \(k\ge4\). A typical diffusive region is smaller than the full support. The seeded replay reports the fraction making a *first* return by ticks 32, 128 and 512, alongside biased and aligned controls. In the uniform full-orbit case the steps are centered and generate the respective lattices. The [lattice recurrence theorem](https://www.math.uchicago.edu/~lawler/srwbook.pdf) gives eventual return with probability one in ranks 1 and 2 and strictly less than one in rank 4; finite fractions alone cannot establish this.

The convolution counts paths exactly; only converting counts to entropy uses floating point. For the full uniform step \(W_1\) and final sum \(S_k\), the information \(I(W_1;S_k)=H(S_k)-H(S_{k-1})\) compares the same lattice walk with and without that step. The entropy asymptotes at ranks 1, 2 and 4 are respectively \(\tfrac12\log_2(2\pi e k)-1\), \(\log_2(2\pi e k/\sqrt3)\) and \(2\log_2(\pi e k)-\log_2(\sqrt{125}/4)\). The sign walk occupies a parity coset of spacing 2. The sixth- and ten-turn embeddings have covariance \(I/2\) and accessible covolumes \(\sqrt3/2\) and \(\sqrt{125}/4\); the full lattice is accessible as a difference lattice since \(\Phi_6(1)=\Phi_{10}(1)=1\). The leading information increment is \(r/(2k\ln 2)\). The entropy asymptote implies this slope by squeezing the nonincreasing increments (data processing) between secants on proportional windows. A bare sign carries **zero** information when its independent phase is uniform and unlogged: negation just permutes the orbit, so conditioning on any sign word leaves the law of \(S_k\) unchanged. The replay measures the full step, not that bare sign.

Two series alternators give denominator \((1+z)^2\). The long train \(z+z^5\) gives `0, 1, -2, 3, -4, 6, -8, …`; the short train \(z^2(1+z)\) cancels one pole and stays bounded, as does the long train read through the tap \(1+z\). Linear growth requires both numerator and tap to be nonzero at the doubled root. This is a statement about classical memory and the capacity of a stated read, not heat, entropy production or a material law.

### How many time pairs meet?

For two independent full-orbit walks from the origin, count the ordered pairs of positive times \(1\le i,j\le n\) with \(S_i=S'_j\). Repeated visits count repeatedly. By symmetry, \(S_i-S'_j\) has the law of one walk after \(i+j\) ticks, so the expected count is \(I(n)=\sum_{i,j\le n}p_{i+j}(0)\), where \(p_m(0)\) is the single-walk origin probability.

Neither one endpoint's entropy nor this mean gives the probability of no common visit. On the sign walk, \((1,2,3)\) and \((-1,0,1)\) never have equal tips at the same tick, but they share the positive-time point 1 at times 1 and 3. The two positive-time paths first intersect by horizon 3. If only the first walk's origin counts, the second already visits it by horizon 2; counting both origins makes every pair meet at launch.

**Exact return counts with 17 integer registers.** The [integer replay](../../../examples/joining_return/counts.rs) computes the numerator \(c_m\) of \(p_m(0)=c_m/10^m\) without a contour or a Bessel function. Run `cargo run --locked --offline --release --features experimental --example joining_return -- --counts --limit 16 --hex` for a small exact witness. Pass just `--counts` for the rounded report through step 32,768. `return m C` gives the base-16 origin numerator \(C\) over \(10^m\); `meeting n A B` gives the base-16 numerators of \(I(n)\) and \(I(n)-I(n/2)\), both over \(10^{2n}\) (the first increment is from zero). The rounded report prints decimal probabilities and means, plus hashes of selected exact return counts as unsigned big-endian bytes.

Change the signs of the alternating lift coordinates so that the quotient identifies vectors differing by a common shift. Let \(C_m(v)\) count paths to a **particular** endpoint, not to its orbit. Permutations, common shifts and simultaneous reversal preserve the count. A representative is obtained by sorting the coordinates, subtracting their median and choosing the lexicographically smaller of that vector and its sorted negative. Its radius is its minimum lift \(\ell^1\) length. There are \(1,1,3,4,8\) representatives at radii zero through four, and ten more at radius five. Last-step convolution uses all ten neighbors, **with multiplicity** even when two have the same representative.

Why can a fixed number of registers count arbitrarily long walks? Write \(t=m+1\) and \(D_i=C_m(v-e_i)-C_m(v+e_i)\). Path steps are exchangeable once the endpoint is fixed, and the difference between the net displacements in coordinates \(i,j\) is exactly \(v_i-v_j\) in *every* lift. Thus
\[
 (v_i-v_j)C_t(v)=t(D_i-D_j),\qquad C_t(v)=\sum_i[C_m(v-e_i)+C_m(v+e_i)].
\]
Substitute the second identity into the first at radius four. These give equations for the ten radius-five neighbors, not a boundary condition setting them to zero. For instance, at \(v=(-1,-1,0,1,1)\), write \(h=C_m(-2,-1,0,1,1)\), \(i=C_m(-1,-1,0,0,1)\), \(b=C_m(-2,-2,0,0,0)\). The two identities give \(4h+4i+2b=t(i-h)\), fixing \(h\) because \(t+4\ne0\). The replay generates the remaining equations from the same neighbor lists. Its triangular elimination checks that each row has just one still-unknown count, with pivot a nonzero constant or a nonzero multiple of \(t+4\). Starting from the single empty path, induction therefore determines all 17 next-step counts. This takes \(O(M)\) **big-integer updates** to step \(M\), not \(O(M)\) bit operations: each count can require \(O(M)\) bits. No minimality claim for 17.

Expected meeting pairs use integer arithmetic too: accumulate the two prefixes \(\sum_{m=1}^s p_m\) and \(\sum_{m=1}^s m p_m\) over \(10^s\). At \(s=2n\), the triangle weights are \(m-1\) up to \(n\) and \(2n+1-m\) thereafter. Lift the saved prefixes and the previous mean to the common denominator before subtracting. Small counts are independently checked by interleaving five one-dimensional walks with equal absolute winding. At selected larger steps there is also a modular check: in four free coordinates the step polynomial \(P\) has exponents in \([-1,1]^4\). For a prime \(p\), \(P^p(x)=P(x^p)\bmod p\); the only exponent of \(P^d\) componentwise divisible by \(p\) for \(0\le d<p\) is zero when present. Taking constant terms digit by digit gives \(c_m\equiv\prod_d c_d\pmod p\), with the product over the base-\(p\) digits of \(m\). These congruences check the recurrence; they are not how its integers are reconstructed.

## How many local weighting reads agree?

The [checked factor operation](../../../src/polynomial.rs) computes \(P=D^mQ\) for a nonzero difference tape \(P=A-B\), where \(D\nmid Q\). It separately reports an identically zero tape. For a simple root \(t\) with minimal polynomial \(D\), \(Q(t)\ne0\), and the first nonzero coefficient about \(t\) is \(D'(t)^mQ(t)(z-t)^m\). The value and derivatives below order \(m\) agree; order \(m\) differs. For a reducible supplied factor only divisibility is certified, not the order at one of its roots. No nearby floating-point weighting is needed.

This is a polynomial syndrome: the first \(m\) reads ignore the ideal \((D^m)\), so the remainder modulo \(D^m\) is the information they retain. Syndromes add and multiply modulo \(D^m\); for nonzero differences cascaded by polynomial multiplication the orders at the same minimal factor add. Cancellation can raise the order under addition. The read has no inverse on unbounded tapes: adding \(D^mQ\) changes the tape but keeps the reads. In filter terms this is a repeated zero at the chosen weighting, not a bound on a physical passband.

For \(S=z^2+z^3,\ L=z+z^5\), a single launch gives \(L-S=z(1-z)D\). At launch ticks \(0,2,3\), compare `LSS` against `SLL`: the difference is \((1-z^2-z^3)(L-S)=z(1-z)D^2\). Each train sends six arrivals. At \(t=1/\rho\) they agree on value and slope but not curvature; their parity reads at \(-1\) are \(-2\) and \(0\). The same `--register-walk` replay routes each tape before comparing and evaluates its derivatives independently in \(\mathbb Z[\rho]\). An identical pair has no first differing derivative. These are exact tape properties, not a hardware measurement.

### What does a matched pair of native launch schedules cost?

Use the same multiset of launch ticks for both tapes. At each tick, cancel pairs assigned the same route on both sides, and then cancel opposite changes against each other. The signed number \(q_i\) of remaining changes at tick \(i\) is positive for \(L\) versus \(S\); negative means the reverse. This cancellation keeps the difference and can only lower cost. Conversely \(|q_i|\) nonnegative pairs implement any \(q_i\) by routing all pairs in its indicated direction. Thus the least number of common launches for \(Q=\sum_iq_i z^i\) is \(\sum_i|q_i|\), with two arrivals per launch **on each tape**, including coincident arrivals.

Fix the epoch for the alternating read. Require a difference of \(-2\) at \(-1\) and equality of the first \(m\) reads (orders \(0,\ldots,m-1\)) at \(t=1/\rho\). The arrival difference is \(z(1-z)D Q\), so the constraints are \(Q(-1)=1\) and \(D^{m-1}\mid Q\). A common translation changes the alternating contrast by its parity; swapping the two tapes restores its sign if needed. The span is the last changed launch tick minus the first. A nonzero \(Q\) has normalized span at least \(3(m-1)\) by degree. At equality \(Q\) is a monomial times a constant multiple of \(D^{m-1}\). Since \(D(-1)=1\), the multiple has magnitude one. For two reads this costs three launches; for four reads,

$$D^3=1-3z^2-3z^3+3z^4+6z^5+2z^6-3z^7-3z^8-z^9$$

costs 25 launches. The control \(Q=(1+z)D^{m-1}\) still matches the first \(m\) reads and differs at order \(m\), but has zero parity contrast.

| Matched reads | Allowed launch span | Minimum changed launches | Arrivals per tape |
|---:|---|---:|---:|
| 2 | each of 3–6 | 3 | 6 |
| 4 | each of 9–12 | 25 | 50 |

The [bounded replay](../../../examples/joining_return/launch_cost.rs) certifies each of the eight windows twice: enumerate quotient digits from the constant end of \(Q=D^{m-1}R\), then independently enumerate the late route counts and force the earlier counts by the remainder. Both refuse a one-tick-short window or a one-launch-short budget. The replay routes the two tapes and checks arrival counts, parity and exact factor order. Run `cargo test --locked --offline --features experimental --example joining_return launch_cost` or `cargo run --locked --offline --features experimental --example joining_return -- --launch-cost`.

### Can more time buy fewer than 25 launches?

**No, at the stated contrast.** Reduce any signed schedule \(Q\) modulo \(z^3+1\). A launch three ticks later enters the same bucket with opposite sign. The three resulting integers \(a,b,c\) cost at most the original \(\|Q\|_1\) by the triangle inequality. The fold keeps both the alternating read \(a-b+c=1\) and the sixth-turn read at \(\omega=e^{i\pi/3}\), where \(\omega^2=\omega-1\).

Write \(Q=D^3R\). In the Eisenstein integers,
\[
D(\omega)=3-\omega,\quad D^3(\omega)=19-18\omega,\quad |D^3(\omega)|^2=343.
\]
At cost at most 25, \(|R(\omega)|^2\le25^2/343<2\). This squared norm is an integer; it cannot be zero since \(\Phi_6\mid R\) would make \(3=\Phi_6(-1)\) divide \(R(-1)=1\). Norm one gives just the six units \(\omega^j\) (solve \(x^2+xy+y^2=1\)). Sending \(\omega\) to \(-1\bmod 3\) gives \(1=R(-1)\equiv(-1)^j\bmod3\), so \(j\) is even.

Therefore \(Q\) and \(z^j D^3\) agree at \(-1,\omega,\bar\omega\), hence have the same quadratic remainder modulo \(z^3+1\). Directly,
\[
D^3\bmod(z^3+1)=(2-z^2)^3\bmod(z^3+1)=7-6z-12z^2 .
\]
Multiplication by \(z\) permutes the three buckets with one sign flip. Each allowed remainder thus costs \(7+6+12=25\). This excludes **every** schedule of cost below 25, without imposing a last tick. The unfurled \(D^3\) at span 9 reaches 25, or **50 arrivals on each tape**. For two reads the same evaluation gives \(\|Q\|_1\ge |D(\omega)|=\sqrt7\) since \(R(\omega)\ne0\); \(D\) attains the integer bound 3 at span 3.

The replay independently enumerates every triple inside the indicated budget with \(a-b+c=1\), testing divisibility of \(a+b\omega+c\omega^2\) by the appropriate \(D(\omega)^{m-1}\) in integer coordinates. The relaxation has no triple at budgets 2 and 24. Surviving the fold is **not** enough to match: the quadratic remainder \(7-6z-12z^2\) passes those two readings but is not divisible by \(D^3\). Feasibility comes from routing the actual witness. Neither the lower bound nor its units apply to arbitrary tapes without the identical-launch and fixed-parity contracts.

**Why a full remainder search is finite, even without the fold.** Read the digits high to low, updating the nine integer coefficients \(s\gets zs+q_i\bmod D^3\) from zero. A legal path ends at zero; keep the used cost and alternating read \(b\gets q_i-b\) too. For an explicit outward bound, the real root of \(D\) is \(0<t<4/5\) (evaluate the cubic at the endpoints); its two nonreal roots have modulus \(1/\sqrt t>10/9\). On the unit circle expand \((z-t)^{-3}\) in negative powers and each exterior \((z-\beta)^{-3}\) in nonnegative powers. Both expansions have coefficients weighted by \({j+2\choose2}\), **not** just geometric powers: the repeated root matters. Their absolute coefficient sums are respectively \((1-t)^{-3}\) and \((|\beta|-1)^{-3}\). These two-sided expansions use the zero continuation at both ends of a finished schedule; equivalently the contracting directions are bounded from the start and the expanding directions from the finish.

For \(B=\|Q\|_1\), convolution with this Laurent inverse bounds every coefficient of the exact quotient \(R=Q/D^3\) by \(405^3 B\), since \(5\cdot9^2=405\). At a cut before degree \(k\), split \(R=R_{<k}+z^k R_{\rm hi}\). Discard the low \(k\) coefficients of \(Q\) and shift down: the term \(D^3 R_{\rm hi}\) vanishes in the register. What remains is the shifted high part of \(D^3 R_{<k}\), of degree at most eight. Thus each register coordinate is bounded by \(25\cdot405^3 B\), and \(|b|\le B\). This gives a finite integer graph at fixed budget, not a practical box to enumerate. The three-bucket exclusion is what makes the all-window verdict cheap.

### The least linear state for those reads

Let \(D\) be irreducible and unit-leading of degree \(d\), with root \(t\), and retain the first \(m\ge1\) Taylor coefficients \(P^{(j)}(t)/j!\). Two rational tapes have equal reads exactly when their difference is a multiple of \(D^m\). The read is therefore injective on the \(dm\)-dimensional space of remainders of degree less than \(dm\). A rational linear register that suffices for the reads must be injective on that space, so fewer than \(dm\) rational coordinates cannot suffice. The remainder realizes the bound; this says nothing about nonlinear encodings, approximate reads, or a single chosen tape.

Division by the unit-leading law keeps remainder coefficients integral. On this register, one tick is multiplication by \(z\) modulo \(D^m\); it is invertible on the integer register when \(D(0)=\pm1\), since the relation expresses \(1\) as \(z\) times an integer polynomial there. Appending a known coefficient \(a\) in Horner order applies \(P\mapsto zP+a\), undone by subtracting \(a\) before undoing the tick. Forgetting the highest derivative reduces modulo \(D^{m-1}\) instead, which can lose a nonzero state such as \(D^{m-1}\). More time under the same delay or the same input on both histories cannot undo that loss.

Over the integers, raw divided derivatives need not be a unimodular coordinate change. Write the integral remainder in \(D\)-adic digits, \(P=\sum_{j=0}^{m-1}q_j(z)D(z)^j\), with \(\deg q_j<d\). This is an integer basis by unit-leading division. Modulo order \(j+1\), the first contribution from digit \(q_j\) is the coefficient \(q_j(t)D'(t)^j\) at order \(j\). The map to \(\mathbb Z[t]^m\) is block triangular with these multiplication maps on the diagonal. Its integer image index is consequently \(\lvert N_{\mathbb Q(t)/\mathbb Q}(D'(t))\rvert^{m(m-1)/2}\) in the power-basis lattice. This index measures the unavailable raw coordinate combinations; all the attainable vectors still retain the whole remainder.

For \(D=1-z^2-z^3\), \(t=1/\rho\), the rings \(\mathbb Z[t]\) and \(\mathbb Z[\rho]\) coincide: \(t=\rho^2-1\), \(\rho=t+t^2\). The norm has magnitude 23. Value alone needs three rational coordinates; value and slope need six, and the latter raw image has index 23. The [LOCAL.REWRITE card](../../atlas/local.md#localrewrite--two-legal-ways-to-cut-the-same-whole) checks the ranks, Smith index and six-coordinate reversible tick. In this case the shift's exterior volume is 1 while the coordinate change's is 23; neither is a claim about a physical meter's precision.

## Can two individually legal reads describe one integer tape?

Let two distinct monic irreducible laws \(f,h\) define the read points. Retain the first \(m,n\ge1\) divided derivatives there, starting at order zero. Over \(\mathbb Q\) the joint kernel is \((f^m)\cap(h^n)=(f^mh^n)\): each root is simple, so vanishing of its reads is exactly the stated divisibility. The Chinese remainder theorem gives rational dimension \(m\deg f+n\deg h\). A conjugate is not a second law: its derivatives are conjugates of the same coefficients. Two lists of lengths \(m,n\) at conjugate roots require only \(\max(m,n)\deg f\) rational coordinates.

Over \(\mathbb Z\), write each individually legal list as its monic remainder \(A\bmod f^m,\ B\bmod h^n\). A common **signed integer** tape exists exactly when \(A-B\in(f^m,h^n)\): equivalently \(P=B+h^nR\) can reach \(A\bmod f^m\). The kernel is still the product ideal by monic division. Rational rank alone does not decide integral membership, and the index in remainder coordinates excludes any local index for converting raw derivatives to those coordinates.

Take \(f=x^2-x-1\) (golden) and \(h=x^3-2x^2-1=(x-1)f-2\) (supersilver). For values alone the two coefficients of \(B\bmod f-A\) must both be even. If so, \(R=(B\bmod f-A)/2\) constructs a joint tape \(P=B+hR\). This map has Smith factors \(1,1,1,2,2\): four residue classes, not a factor-of-four loss on every coordinate. By contrast the plastic law \(g=x^3-x-1\) reduces to \(x\bmod f\), a unit since \(x(x-1)=1\bmod f\). Every pair of golden and plastic value residues lifts integrally.

**Which extra reading resolves a noisy report?** Suppose the signed tape
\(P=\sum_{i=0}^4 c_i x^i\) gives \(A=0\) exactly and \(B\) is known to be
constant. A meter reports 1 for \(B\), with absolute error at most 1.
The centre is legal by itself but fails the joint parity test. Do not
reject the whole interval: its endpoints 0 and 2 both lift, to \(0\)
and \(2+h=1-2x^2+x^3\). These are the only candidates because a difference
with both remainders zero is divisible by the degree-five product \(fh\).

Allow one more reading with the same error bound **after** combining
coefficients. No single coefficient suffices: even \(c_2\) can report
\(-1\) for either tape. With the same two inputs and one addition or
subtraction, \(c_0+c_2\) still permits a common reply of 0, but
\(c_0-c_2\) gives disjoint intervals \([-1,1]\) and \([2,4]\).
Choose the difference. Subtracting two separately noisy reports instead
allows error 2 and loses the guarantee.

**Count legal reports before pricing them.** If three readers each
report the same two-bit key, their three keys must all agree: only 4
of the 64 triples can come from one tape. If they report just
$a$, $b$, and $a\oplus b$, respectively, all four assignments at
each pair of readers can occur, but only 4 of the 8 triples can.
For example, $(0,0,1)$ passes every pair check and fails the joint
check. A caller who sees all these reports can compare keys or check
one XOR equation directly. Neither count prices distributed reads
or proves that a higher-order reading agrees.

Adding golden slope gives a sharper refusal. Write the golden remainder as \(A_0+fA_1\) with linear digits (degree less than two); the actual slope at \(\phi\) is \(A_0'(\phi)+f'(\phi)A_1(\phi)\). Write the supersilver residue \(B=B_0+fB_1\) with \(\deg B_0<2\) and \(B_1\) constant. Solve, in order,

$$R_0=(B_0-A_0)/2,\qquad R_1=\big((B_1+(x-1)R_0)\bmod f-A_1\big)/2.$$

Both divisions must be integral coefficient by coefficient; then \(B+h(R_0+fR_1)\) reconstructs the unique representative of degree below seven. These are the two digits of the same congruence modulo \(f^2\), not independent fits. For a golden zero value and slope, supersilver value 1 already fails the first division. Value 2 passes the first (\(2+h\) works for values alone) but fails the second. Value 4 works for both: \(4+h(2+(x-1)f)=(x-1)^2f^2\). The seven-dimensional remainder image has index 16: two coefficient parities at each division. This constrains simultaneous **readings**, not invertibility of time evolution or measurement precision.

The [LOCAL.REWRITE replay](../../../examples/atlas/local_joint.rs) builds each column by reading one source monomial in both power bases. The Smith factors describe the image up to a change of basis; they do not decode an ordered tuple. The experimental [`IntegerImage`](../../../src/experimental/integer_lift.rs) instead reduces columns without reordering the reads. Exact pivot divisions and zero residuals on dependent rows decide membership when the arithmetic fits. Undoing the basis change gives one attaining tape, which an independent Horner read checks. An `Overflow` in either preparation or lifting leaves the question open.

**Cost at the same read budget.** The joint value/slope lift takes seven reads; the [stride decoder](../../../examples/frame_rulers/mixed_stride.rs) takes five. Neither solver buys extra samples. Preparing the general solver scans the rows for pivots and runs Euclid on their remaining columns. For $s$ recorded column operations each affects at most $M$ coefficients. Storage is $MN$ reduced `i128` coefficients (49 or 25 here), $N$ pivot slots, and $s$ operations; $s$ and intermediate widths depend on the coefficients. Each subsequent full-rank square lift needs $N(N-1)/2$ multiply-subtractions (21 or 10), $N$ exact pivot divisions, and one reverse pass over the log, without allocating. The specialized solvers have no preparation or retained matrix: the jet uses two pairs of parity divisions, the fixed stride uses one mod-19 check and two scalar quotients. Keep those formulas for the fixed laws. Use the prepared map when the rows are supplied rather than hard-coded.

Changing the stride changes the map, not just its name: `(0,0,0,0,1)` has no lift at strides `(2,1)` but does at `(1,1)`. The replay prepares new rows, recovers the latter state, and reads it back. Run `cargo test --features experimental --example atlas joint_reads` and `cargo test --features experimental --example frame_rulers mixed_stride`.
