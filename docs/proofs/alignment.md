# What survives a paired capture?

Keep sample products for a later mix, step products for changes, and signed order for a turn. The [paired projection client](../rust.md#paired-projection) checks these readings against the original rows.

## SENSE.ALIGN.M and SENSE.ALIGN.G

For synchronized signed sample pairs `(xᵢ,yᵢ)`, the Gram `G=Σ [xᵢ,yᵢ]ᵀ[xᵢ,yᵢ]` retains the energy of every later linear projection: `uᵀGu`. On an orthonormal time basis, the scalar part of `XY` is `Σxᵢyᵢ`; `scalar((X+Y)²)` is the same answer for `u=(1,1)`. Marginal energies omit the cross term: `x=y=(1,−1)` gives 8; pairing the samples in opposite order gives 0. Mismatched timestamps must be refused: no projection repairs a missing common clock.

One fixed projection needs one accumulated squared sum. For any later two-record combination the three entries are independent: the two individual energies and $\|x+y\|^2$ give the cross term by subtraction and division by two. With three records, the three individual and three pair-sum energies recover the six symmetric entries by the same polarization, and every such entry affects some query. Positive definite Grams contain an open set of symmetric matrices, so arbitrary three-record queries cannot discard a linear coordinate of that space.

Quadratic tracks restrict the probes. Write a track as $F(t)=f_0+t f_1+t^2 f_2$ and its coefficient Gram as $M$. The marginal $\|F(t)\|^2$ is a quartic with coefficients $M_{00},2M_{01},M_{11}+2M_{02},2M_{12},M_{22}$. The marginal map has rank five (five distinct exact ticks suffice by polynomial interpolation); its one-dimensional kernel has paired evaluation proportional to $(s-t)^2$. In particular $A(t)=(t^2-1,2t)$ and $B(t)=(t^2+1,0)$ give the same squared magnitude at every tick, but $A(s)\cdot A(t)-B(s)\cdot B(t)=-2(s-t)^2$. One correctly paired distinct read observes the missing coordinate; a second marginal does not.

As successive unit-tick accelerations at $0$ and $1$, the two records have energies $1$ and $4$ in both histories. Their differences have squared norms $5$ and $1$; the sums have squared norms $5$ and $9$. The [archived projection control](../clients/budget-caller/tests/paired_projection.rs) also takes third differences directly on four signed positions and distinguishes the histories at squared limit $3$. It does not recover interpolation, a continuous jerk bound or a window peak.

### Can one sample be removed?

Fix a tolerated fraction $0\le a/b\le1$ with $b>0$. Removing a marked row is within budget if **every** linear projection loses at most that fraction of its original sum of squares, not its average. For one known direction compare the two scalar bills directly. For all directions keep the raw Gram $G$, the marked pair $x$ and its verified occurrence in the same window, order, units and calibrated frame. Neither a matching value nor a matrix inequality proves membership.

Let $C$ be the original Gram about the chosen center and $z$ the marked residual. Keeping the center loses $L=zz^\mathsf{T}$; at the supplied coordinate zero use $C=G,z=x$. For an empirical mean $\mu$ also keep the count $N$ and sum $s$ of the pairs. If the host **refits** after deletion, require $N>1$. The remaining residuals sum to $-z$ about $\mu$. Shifting each by $z/(N-1)$ to use the new mean therefore removes a further $zz^\mathsf{T}/(N-1)$ from their Gram. Total loss is $L=Nzz^\mathsf{T}/(N-1)$.

The budget says $u^\mathsf{T}(aC-bL)u\ge0$ for every $u$. In two dimensions this is exactly nonnegative diagonals **and** nonnegative determinant: complete the square at a positive diagonal; a zero diagonal requires zero cross term. This includes equality and singular captures. A silent direction loses zero, so an all-silent window passes without evaluating a ratio. For either mean policy clear denominators with $H=NG-ss^\mathsf{T}=NC$ and $\delta=Nx-s=Nz$. Test
$$
a k H-b\delta\delta^\mathsf{T},\qquad
k=N\ \text{(keep the mean)},\quad k=N-1\ \text{(refit)}.
$$
The [paired caller](../clients/budget-caller/tests/paired_projection/removal.rs) reads the axes and their sum, then recovers the cross term by polarization. Withhold on missing or stale evidence, undefined refit or checked overflow. A pass compares energy only; it does not authorize deletion.

For positive definite $C$, the worst **fixed-center** fraction is $z^\mathsf{T}C^{-1}z=C[(-z_y,z_x)]/\det C$, where $C[u]=u^\mathsf{T}Cu$. Apply Cauchy–Schwarz to $u$ and $C^{-1}z$ in the $C$ inner product; for nonzero $z$ equality holds along $\operatorname{adj}(C)z$. Expanding the two-by-two adjugate gives the perpendicular projection above. For zero residual the loss is zero. Refitting multiplies the empirical fixed-center fraction by $N/(N-1)$.

Drop the first $e_1$ from $(e_1,0,\pm e_1,0,e_2,-e_2)$. Both signs give $G=2I$ and identical open motion captures. With the minus sign the mean is zero: the worst fraction rises from $1/2$ to $3/5$ on refit. With the plus sign the mean is $e_1/3$ and $C=\operatorname{diag}(4/3,2)$: the fraction rises from $1/3$ to $2/5$. The first axis realizes each maximum. At an inclusive half budget, the refit decisions differ; the two captures cannot replace the sum.

### Choose between normalized probes

If the caller only needs to rank directions, keep $A=\sum_i(x_i^2-y_i^2)$ and $B=\sum_i x_i y_i$. Expanding the projected energy along a nonzero direction $(u,v)$ gives
$$
\frac{\sum_i(ux_i+vy_i)^2}{u^2+v^2}
=\frac{\operatorname{tr}G}{2}
+\frac{A(u^2-v^2)+4Buv}{2(u^2+v^2)}.
$$
The first term is common to all directions. Put $D=uq-vp$, $F=uq+vp$ and $H=vq-up$ for a second nonzero direction $(p,q)$. Multiplying the normalized difference (first minus second) by the positive product of the two squared norms gives
$$
D(AF+2BH).
$$
Comparing $uq$ with $vp$ gives the sign of $D$ without subtraction; parallel nonzero directions tie. For signed 64-bit directions, products lie between $-2^{126}+2^{63}$ and $2^{126}$. The sum $F$ can exceed signed 128-bit only with four minimum coordinates, an already handled parallel pair. The magnitude of $H$ is strictly below $2^{127}$, so $2|H|$ fits unsigned 128-bit. If $AF$ and $2BH$ have opposite nonzero signs, compare $|A|/|B|$ with $2|H|/|F|$ to see which term wins. Use unsigned magnitudes (including the signed minimum), compare integer quotients, and when they match compare the fractional remainders by reciprocating and reversing the comparison. A zero remainder settles an unequal pair or an exact tie. The remainders decrease the denominators, so the comparison terminates without multiplying the large terms. A zero term or two equal signs need no ratio comparison.

The two axes compare by the sign of $A$; the two diagonals compare by the sign of $B$. One linear contrast cannot replace both for arbitrary late directions: leaving any direction in the $(A,B)$ plane unmeasured permits opposite perturbations of an isotropic Gram, which reverse at least one of those comparisons. Adding the same isotropic energy changes no ranking. The Grams $\operatorname{diag}(4,1)$ and $\operatorname{diag}(8,5)$ rank every pair alike, but only the latter exceeds an absolute limit of 6 along the first axis.

In the [archived caller](../clients/budget-caller/tests/paired_projection/contrasts.rs), the rows $(L,0),(0,L),(1,\pm1)$ with $L=-2^{63}$ give both diagonal entries $T=2^{126}+1$ and mixed entry $\pm1$. Both Grams fit. For nonzero integer $u,v$ the unnormalized projection is at least $(T-1)(u^2+v^2)\ge2^{127}$, since $2|uv|\le u^2+v^2$. Every mixed `Gram::project` therefore refuses, but the saved contrasts pick opposite diagonals. This is a limit on checked projections, not equality of the underlying Grams. The replay compares against the two raw row-square sums in `u128`.

Keep the contrasts with the verified complete aligned window, frame, units and calibration. The comparison covers every nonzero `i64` direction after a successful `i128` contrast capture. A tie gives no strict winner; a failed capture, zero direction or unknown or changed binding gives no verdict. Compare two projections directly when they are available, or fold one signed gap if both directions are known at capture. This ranks the captured rows, not later observations.

### Ordered steps and signed fit

For a verified block $z_0,\ldots,z_{n-1}$ of planar pairs, put $d_i=z_{i+1}-z_i$. The ordered summary keeps $M=\sum_i d_i d_i^\mathsf{T}$, the maximum $\|d_i\|^2$ (absent if there is no step), and $S=\sum_i\det(z_i,z_{i+1})$ over the open path. A late direction reads $u^\mathsf{T}Mu$; normalization uses the same checked comparison as for raw pair energy. Neither maximum nor sum identifies where a step happened. If the rows are accelerations, squared steps are squared sampled jerk only for unit ticks in the stated units.

For consecutive nonempty blocks $L,R$, let $r$ be the last pair of $L$, $s$ the first of $R$, and $d=s-r$. The combined edges consist exactly of the left edges, $(r,s)$ and the right edges. Thus add $dd^\mathsf{T}$ to the sum of the two matrices, take the maximum over both peaks and $\|d\|^2$, and add $\det(r,s)$ to the two sweeps. Retain the outer endpoints; a verified empty block adds no edge. This partitions the same edges under any successful grouping, though checked signed arithmetic can refuse a different grouping. Both scans read $2n$ input scalars. For a single known query, retain only the previous pair and the relevant running value. The ordered summary retains nine numeric slots per nonempty block (four endpoint coordinates, three matrix entries, one peak and one sweep, with absence represented separately) plus the binding; join reads only the two summaries.

With $z=x+iy$, $\operatorname{Im}(\bar z_i z_{i+1})=\det(z_i,z_{i+1})$. Let $R_\pm$ rotate by $\pm90^\circ$ about the calibrated origin and $E_\pm=\sum_i\|z_{i+1}-R_\pm z_i\|^2$. Expanding each square gives $E_- - E_+=4S$: positive $S$ favors $+90^\circ$, negative favors $-90^\circ$, zero is a tie. This only compares two specified fits to the observed steps. Adding the same vector $h$ to every coordinate adds $\det(h,z_{n-1}-z_0)$ to $S$ by telescoping; moving the origin by $h$ subtracts that term. Reversal negates $S$ and leaves the difference Gram and peak unchanged.

In the [packaged replay](../clients/budget-caller/tests/paired_projection.rs), $a=(1,2), b=(2,1)$ give open orders $(a,-a,b,-b)$ and $(a,b,-a,-b)$ with the same endpoints and raw Gram, but squared change totals $58,22$ and peaks $20,18$. For the first order the two raw residuals are $24,36$; reversal swaps them. Adding $(2,0)$ to the first order changes $S$ from $3$ to $-3$ without changing a difference. Adding the last-to-first edge instead erases this particular open signal, not every signed sweep. No uncalibrated direction, winding, between-tick bound or forecast follows.

**Two rotations chosen later.** The quarter-turn comparison needs only $S$. For arbitrary supplied rotations also keep $A=\sum_i z_i\cdot z_{i+1}$, the real part of the same sum of complex products. Let $C$ sum both squared lengths on every step. Rotating $z_i$ with cosine $c$ and sine $s$ gives total squared error $C-2(cA+sS)$: rotation preserves lengths, and the cross term pairs the successor with $c z_i+sR_+z_i$. The larger score $cA+sS$ wins. Accumulate just $A,S$ for later comparisons; for joins keep the boundary pairs to include the missing dot product and determinant. If both candidates are known up front, sum the error difference directly.

Already captured both Grams? Each interior sample contributes twice to $C$ and each end once per incident step, so for a nonempty block $C=2\operatorname{tr}G-\|z_0\|^2-\|z_{n-1}\|^2$. The identity rotation costs $\operatorname{tr}M=C-2A$. After the rows expire, derive both squared norms from the same verified block’s `Transitions::endpoints()`. The two traces and the endpoint displacement cannot recover this correction. Compare numerator scores over one positive denominator, checking that each numerator pair has squared norm equal to the denominator squared. Withhold a strict choice on a tie, invalid rotation, changed binding or checked overflow.

The client checks $(1,0)\to(\pm2,1)$: both have $S=1$ but $A=\pm2$. Scaling the residual vectors by five before squaring gives errors $100$ versus $200$ for the two quarter-turns in both cases. Against $(c,s)=(3/5,4/5)$ the $+90^\circ$ error stays $100$ but the other error is $50$ or $170$, reversing the choice.

The closed axial paths $(1,7,1)$ and $(-5,1,-5)$ both have raw energy $51$, change energy $72$, squared peak $36$, and zero sweep and displacement. Their boundary norm sums are $2$ and $50$, so $A$ is $14$ and $-10$. Identity costs $72$ for both; a half-turn costs $128$ and $32$, respectively. The caller checks that opposite choice against the raw residuals.

**Uncertain origin.** Keep $S$ about nominal zero and derive the signed displacement $d=z_{n-1}-z_0$ from that same verified block’s boundary samples. The [translation rule on `Transitions::signed_sweep`](../../src/moment.rs) gives $S(o)=S-\det(o,d)$. For one fixed unknown origin $o$ in a certified closed box centered at $c$ with half-widths $h_x,h_y$, the linear correction attains its extremes at corners: the midpoint is $S-\det(c,d)$ and the radius is $|d_y|h_x+|d_x|h_y$. The score gap is four times this interval. Choose a strict winner only if the whole interval has its sign; $[0,0]$ is a guaranteed tie, while any other interval containing zero refuses a strict verdict. If discarding the block, keep just those three scalars and their binding; a single known-origin query can instead sum the two residuals directly. The caller verifies adjacency, shared units and frame, and a single common origin bound, not per-row drift. The packaged `a_fixed_origin_box_can_preserve_or_refuse_a_turn` replay checks the formula against raw residuals at every corner, including a closed return with $d=0$ and nonzero sweep.

For turns with different cosines, the same origin correction is not enough: moving the origin to $1$ on the first axis leaves the identity cost $8$ for both $(0,2,0)$ and $(0,-2,0)$, but their half-turn costs become $0$ and $32$. Before recentering, both summaries and endpoints agree. Updating $A$ also needs the sum of the endpoints of every edge projected along the shift (interior samples count twice). Keep that information if planned; otherwise replay or withhold.

#### Reprice directed switches

Give the complete open word a verified identity and encode its three modes as
$A=(0,0)$, $B=(1,0)$, $C=(0,1)$ before capture. Let $n_{ij}$ count adjacent
$i\to j$ edges, including holds $n_{ii}$. The step projections `project(1, 1)`,
`project(1, 0)`, `project(0, 1)` count the switches touching $A,B,C$ respectively:
each named indicator changes by $\pm1$ on exactly those edges. Write the counts
as $m_A,m_B,m_C$. The verified open sweep is $S=n_{BC}-n_{CB}$, since only
those two directed switches have nonzero determinants. So
$$
n_{BC}+n_{CB}=(m_B+m_C-m_A)/2.
$$
Split this total by $S$. For mode $i$, outgoing switches minus incoming switches
equal $[a=i]-[b=i]$ for the first and last modes $a,b$. Their sum is $m_i$.
Thus the outgoing count is $o_i=(m_i+[a=i]-[b=i])/2$ and incoming is $m_i-o_i$.
Subtract the known $B\leftrightarrow C$ counts to recover the four other directed
switches. The halves are exact on a verified word. For an asymmetric fee table,
sum each count times its own fee. Check arithmetic and do not add a closing edge.

This is the three-mode case of the open paired-product identity. Let
$L=\sum_t z_t z_{t+1}^{\mathsf T}$, $G=\sum_t z_t z_t^{\mathsf T}$ and let $M$
be the step Gram. Expanding each difference square counts interior rows twice
and endpoints once, giving $L+L^{\mathsf T}=2G-aa^{\mathsf T}-bb^{\mathsf T}-M$
and $L_{12}-L_{21}=S$, now with $a,b$ the endpoint vectors. Here $L_{12}=n_{BC}$
and $L_{21}=n_{CB}$. The specialized count recovery does not need $G$.

**Hold fees.** A nonempty word needs its verified row count $N$ to find the
number of holds, $N-1-\sum_i o_i$. `AB` and `AAB` have the same ordered capture
but zero and one hold. For different hold fees by mode, also keep the visits
$v_i$. Read $v_B,v_C$ from the same window's two raw axis energies and set
$v_A=N-v_B-v_C$. The hold count in mode $i$ is $v_i-[b=i]-o_i$: the final visit
has no outgoing edge. `AABC` and `ABBC` have identical motion and length but
different hold prices if staying at $A$ and $B$ costs differently. Verify the
complete window when sealing the count: a prefix such as `AB` shares the
trace and starting tick of `ABB` but misses the hold. Match visits to that
same window. Missing or mismatched extras do not invalidate a switch-only bill.

**Score the observed departures from $A$.** Let $a_0=n_{AA}$, $b_0=n_{AB}$,
$c_0=n_{AC}$, $s=b_0+c_0$, $d=b_0-c_0$ and $N_A=a_0+s$. On each successor
compare the squared residual of the sum versus the difference of its $B,C$
indicators. With the fixed reference of one third per indicator, the sum score
is $(4a_0+s)/9$ and the difference score is $s$. Their ordering is that of
$a_0$ and $2s$. If the references are instead fitted on these same departures,
the scores are $s-s^2/N_A$ and $s-d^2/N_A$. The sum is strictly lower only when
both $B$ and $C$ occur as successors, and otherwise ties. `AAAAAABAC` favors
the difference under the fixed reference but the sum under the fitted reference;
`AABBBBBAC` favors the sum under either. With no departures there is nothing to
score. These scores compare this word only, not next-mode probabilities.

The [archive replay](../clients/budget-caller/tests/paired_projection/switches.rs)
checks both orientations of `ABCA`, and `ABACA` versus `ACABA` shows that counts
do not recover chronology. Adding $D=(1,1)$ breaks the switch inference:
`ACBDA` and `ADBCA` have the same raw and ordered summaries but zero versus one
$B\to C$ switch. The host binds the alphabet, order, frame and window;
the summaries do not recognize them. For known fees, scan each adjacent pair
once and keep one bill. If future fees are planned, a direct count fold uses the
same input scan and keeps only the counts the menu can price. Recover from
`Transitions` when that capture already serves another question.

#### A later threshold on the middle sample

If the middle pair is available, compare it directly. Keep that pair for a
later direction or threshold, or just the answer if both are known.
If the rows have expired but `Transitions` survives, a verified open block
of exactly three pairs $A,B,C$ can still answer $v\cdot B>k$ when every
compatible middle pair gives the same answer. This reuses a saved
record; it is not a smaller way to store three pairs.

Let $E$ be the step Gram, $e=C-A$ and $h=2B-A-C$. The two steps are
$(e+h)/2$ and $(e-h)/2$, so on each axis $j$, $h_j^2=2E_{jj}-e_j^2$.
The axis reads give $E_{jj}$ without a mixed projection. Twice a
nonnegative `i128` energy fits `u128`; widened $|e_j|\le2^{64}-1$ so
its square also fits. Subtract with a check, take the exact integer
root, and try both signs (zero once). Keep only integral `i64` values
of $(A_j+C_j+h_j)/2$.

There are at most four middle pairs. Recapture each proposed triple
and keep exactly those that reproduce the whole `Transitions`, including
the mixed step product, peak and signed sweep. Both steps and the ordered
accumulation reproduce the same capture for the true middle, so filtering
can eliminate candidates but not the true one. Compare
$v_x B_x>k-v_y B_y$ in `i128`: each product has magnitude at most $2^{126}$,
and subtracting it from an `i64` threshold fits even when summing the
two products would not. Equality does not cross the threshold.

Withhold on an empty or split answer set, unavailable capture, or missing
or stale evidence for count, order, completeness, frame, origin or units.
This is a decision about exact sample coordinates, not about cadence,
between-sample motion or the next observation.

The [packaged replay](../clients/budget-caller/tests/paired_projection/middle_marker.rs)
compares against direct middle-row decisions grouped by saved summary.
With endpoints $(-2,0),(2,0)$ the collinear middles $(\pm1,0)$ have
identical summaries: both cross $-2$ on the first axis, but split at $0$.
Count matters: $(-1,0),(-1,-1),(1,-1),(0,1)$ and
$(-1,0),(1,-1),(1,1),(0,1)$ match even on both Grams, peak, sweep and
endpoints, but give opposite answers about the second sample.

#### Can sample error change the preferred turn?

Use the direct sweep for exact rows and the displacement correction above for one uncertain origin. **Equal displayed endpoints do not prove closure.** For example, take the corners of a side-10 square in positive order starting at $(0,0)$, first moving right. Allow each coordinate to be off by at most 4. Reusing the first sample for the return gives $8\le S\le648$, so $+90^\circ$ still wins. An independent fifth sample displaying $(0,0)$ instead permits
$(-4,4),(6,4),(6,6),(4,6),(4,-4)$ with $S=-56$, as well as the displayed $S=200$.

Let the true rows be $z_i+e_i$ about a fixed origin, with independent boxes $|e_{ix}|\le a_i$, $|e_{iy}|\le b_i$. Use cyclic neighbors only for verified reuse; on an open path substitute zero for a missing neighbor. Write $v_i=z_{i+1}-z_{i-1}$. Collecting the two linear terms at each row gives
$$S_{\rm true}-S=\sum_i\det(e_i,v_i)+\sum_{i\to j}\det(e_i,e_j).$$
The second sum uses only the actual edges. Thus a first pass needs only neighboring rows and running sums: bound the absolute error by
$$\sum_i(a_i|v_{iy}|+b_i|v_{ix}|)+\sum_{i\to j}(a_i b_j+b_i a_j).$$
For the closed square with uniform radius $r$ this gives $80r+8r^2$: at 2 it certifies positive sweep, at 3 it cannot. But for four true vertices $p_i$ the sum is exactly $\det(p_2-p_0,p_3-p_1)$. For $0\le r\le5$ both products after accounting for sign lie between $(10-2r)^2$ and $(10+2r)^2$. The inset and outset squares attain both bounds together, giving $[32,512]$ at 3.

For a general window, if the first pass withholds and the boxes remain, the exact extremes occur at corners: fixing every other row leaves an affine function of this row. Start with sweep zero at each first corner. At each new corner $q$, take the minimum of the four previous lower bounds plus their respective $\det(p,q)$; likewise maximize the upper bounds. This keeps exactly the extremes of paths ending at $q$, since the next edge sees only $q$. For a verified return, condition on each first corner separately and add the edge back to **that same corner** before taking extremes. Both methods read the same boxes and use constant working space; the second compares up to 16 edges per step per pass, one pass for open paths or four for closure. If an independent common origin box also applies, condition on each origin corner for the open path: the correction is affine in the origin for each **true** displacement. It cancels for closure.

Keep just the resulting bounds for the verified rows, order, frame, origin, closure and error model. Do not reuse them for wider errors. Refuse a strict fit if zero is possible, a binding is missing or stale, or checked arithmetic fails. The [caller check](../clients/budget-caller/tests/paired_projection.rs) compares the corner pass with both raw rotation errors on every short corner path.

#### Would a transfer around a ring lower squared load?

**A signed sweep can choose the better direction without showing that either beats doing nothing.** Bind a nonempty ring of simultaneous signed loads and signals $(x_i,y_i)$ in verified order, with matching identities, frame, units, cadence and last-to-first seam. Compare two allowed, equal-cost gains $\pm g$ with $g=p/d\ge0$, $d>0$. Use the original neighbors for every update, not a partially updated ring:

$$x'_i=x_i+g(y_{i-1}-y_{i+1}).$$

Indices are cyclic. The changes sum to zero. Shifting indices gives $\sum x_i(y_{i-1}-y_{i+1})=-S$, where $S=\sum(x_i y_{i+1}-y_i x_{i+1})$ is the **closed** sweep. Thus

$$\sum (x'_i)^2-\sum x_i^2=g^2 Q-2gS,\qquad Q=\sum(y_{i+2}-y_i)^2.$$

For $g>0$ positive $S$ favors $+g$, negative $S$ favors $-g$, and zero ties the signs. Reversal swaps the two costs. Compare $pQ$ with $2d|S|$ for the better sign: less improves, equal ties idle, greater makes both worse. Zero gain or a ring of one or two sites changes nothing. **If you require a strict improvement, stop at $S=0$.** Neither sign can help. Whether they tie idle or cost more can still depend on $Q$.

**Try the saved block first.** Close `Transitions::signed_sweep()` and `project(0,1)` once, adding the endpoint determinant from last to first and the squared signal seam respectively. The latter total is $V=\sum e_i^2$ with $e_i=y_{i+1}-y_i$. Since $Q=\sum(e_i+e_{i+1})^2$, we have $4V-Q=\sum(e_i-e_{i+1})^2$. Equality in $Q\le4V$ forces constant increments, hence zero around the ring. For $V>0$ and $p>0$, even $4pV=2d|S|$ therefore certifies strict improvement, as does a smaller left side. For $V=0$ nothing moves.

**For a verified binary signal**, use the switch count before multiplying Gram entries. Each step contributes either $0$ or $1$ to $V$. A lag-two mismatch occurs exactly where consecutive switch indicators differ. For $V>0$ each run of length at least two gives one block of zeros in the cyclic switch mask, and each such block contributes two mismatches. Thus $k=Q/2$ counts those runs, and $1[N>V]\le k\le\min(V,N-V)$: there are $V$ runs, and $N-V$ visits beyond their first samples on a ring of length $N$. If $V=0$, then $k=0$.

If the raw signal energy $Y$ also survives, it counts ones. Each symbol has $r=V/2$ runs. After assigning one visit per run, the remaining $m-r$ visits can extend between $1[m>r]$ and $\min(r,m-r)$ runs for a symbol with $m$ visits. Every intermediate count is possible by distributing the extras among that many runs. Add the two intervals for $m=Y$ and $m=N-Y$; this is exact for those counts alone, not necessarily with the other recorded products fixed. Compare $pk$ with $d|S|$ over the entire interval. A lower end at the threshold can rule out strict improvement without proving a tie. In the absence of a decision, keep the independent generic bounds below.

Bind the binary attestation to the complete signal window. With the verified integer law $y_i=x_i^2$ and $V>0$, the open peak squared step certifies binary exactly when it is at most $4$. Binary rows have $x_i\in\{-1,0,1\}$ and each squared step costs at most $4$. If the maximum square is at least $4$, the nonconstant open path must have an edge joining that maximum to a smaller square. Then $|\Delta x|\ge1$ and $|\Delta y|\ge3$, so the peak is at least $10$. No seam peak or raw Gram is needed. For $V=0$ the edit vanishes even for a constant nonbinary signal.

Under this same verified law on a binary ring, a run of ones contributes its first load minus its last load to $S$: edges to zeros contribute nothing, and the differences within the run telescope. A singleton contributes zero and every other one-run contributes at most $2$ in magnitude. Raise the lower bound on extended one-runs to at least $|S|/2$ before adding the contribution from zeros; if $Y$ is absent, raise the total lower bound instead. Binary $y$ alone does not bind the signs or magnitudes of $x$ to the signal.

**If the raw Gram also survives on this ring**, read its axes $X=\sum x_i^2$ and $Y=\sum y_i^2$. They bound the missing cost from opposite sides:

$$S^2\le XQ,\qquad YQ\le V(4Y-V).$$

Apply Cauchy–Schwarz first to the load and the edit vector, whose dot product is $-S$, then to $V=\sum y_i(e_{i-1}-e_i)$ using the squared difference norm $4V-Q$. Zero $X$ implies $S=0$; zero $Y$ means no edit. For $S\ne0$, $p|S|\ge2dX$ rules out improvement; strictly greater proves a loss. For $Y>0$, $pV(4Y-V)\le2d|S|Y$ rules out loss; strictly less proves improvement. Equality on one side alone does **not** prove a tie. When both bounds meet at the threshold, the tie is exact.

**For integer signals, round inward.** Let $u_i=y_{i+1}$ and $v_i=y_{i-1}$. Both have squared length $Y$, so $Q=2k$ with $k=Y-u^\top v$ an integer. Thus $k\le 2V-1$ for $V>0$, $k\ge\lceil S^2/(2X)\rceil$ and $k\le\lfloor V(4Y-V)/(2Y)\rfloor$ where the denominators are positive. Compare $pk$ with $d|S|$.

**If the axes leave a gap**, try the mixed products of those same two captures. For $z_i=(x_i,y_i)^\top$ let $L=\sum z_i z_{i+1}^\top$. Expand the **closed** step Gram $M$ to get $L+L^\top=2G-M$ with raw Gram $G$, and use $L_{12}-L_{21}=S$. Thus $P=(L_{12},L_{22})^\top$ and $R=(L_{21},L_{22})^\top$ give the dot products of $x,y$ with $u$ and $v$ respectively.

For $A=\det G>0$, project $u,v$ off the span of $x,y$. The projection coefficients are $G^{-1}P,G^{-1}R$. The residual Gram multiplied by $A$ therefore has diagonal $a,b$ and off-diagonal $c-Ak$, where
$$
(a,b,c)=(AY,AY,AY)-
(P^\top\operatorname{adj}(G)P,\ R^\top\operatorname{adj}(G)R,\ P^\top\operatorname{adj}(G)R).
$$
By Cauchy–Schwarz, $|c-Ak|\le\lfloor\sqrt{ab}\rfloor$. Use only conclusions common to the whole remaining integer interval; its endpoints need not be attainable. For $x=(-1,-3,-2,1)$ and $y=(2,1,0,1)$ the axes allow $3\le k\le6$, but $A=74$ and $(a,b,c)=(230,6,310)$ give $273\le74k\le347$, forcing $k=4$. Gains $3/2,2,5/2$ give preferred bills $9,15,25$ against idle $15$.

Only if the decision still needs it, get $Q$ directly or as $-2$ times the [closed lag-one sweep](#does-a-saved-sweep-settle-a-later-sampled-repeat) of **the signal**. Verify every reading belongs to the same ring. Withhold on a stale binding or missing seam. Check each comparison independently: an overflowing product need not erase another bound, an exact comparison or the sign ranking. For one fixed choice, compare the simultaneous updates directly. For this late menu alone keep just $S,Q$ and their binding. This compares one step, not stability or permission to execute.

In the [packaged replay](../clients/budget-caller/tests/paired_projection/sweeps.rs), $x=(0,-2,0,2)$ and $y=(1,0,-1,0)$ give $S=X=8,Y=2,V=4$. Both bounds force $Q=8$. Indeed $x'=(1-g)x$: gains $3/2,2,3$ improve, tie and worsen respectively. In contrast, $x=(0,0,0,0,1,0)$ and $y=(0,\pm1,0,1,0,1)$ give identical captures with $S=0$. At gain one the bills are $1$ or $9$ against idle $1$: skip either transfer for strict improvement, but withhold the exact comparison.

For $y_i=x_i^2$ the rings $(1,-1,0,1,0,-1,0,0,0)$ and $(1,-1,0,1,0,0,-1,0,0)$ have the same directed edge counts, endpoints and both Grams. Their saved peaks establish binary and $S=2,V=6,N=9$ give $k\le3$, enough at $1/2$ with no raw read. Adding $Y=4$ gives $2\le k\le3$, proving a loss at $3/2$. At $3/4$ the same readings admit $Q=4$ or $6$: the preferred bills multiplied by 16 are $52$ and $70$ against $64$ unchanged. Without the distinction, withhold. Negating both channels of the fourth pair in the first ring preserves the captures but violates the square law and the binary premise: $Q$ rises from $4$ to $12$ and the best bill at $1/2$ rises from $3$ to $5$ against idle $4$.

The verified square-law ring $(1,-1,0,1,-1,0)$ gives $N=6,V=4,S=4$, forcing $2\le k\le2$ before reading $Y$: gain $2$ ties idle. The independent binary signal $(1,1,1,0,1,0)$ on loads $(2,0,-2,0,0,0)$ gives the same $N,V,S$ but $k=1$ and a saving at gain $2$. For a nonbinary square-law boundary, use $(1,2,1,-1)$ followed by seventeen zeros. Its open peak is $10$, $V=20,S=2,Q=28$, and the half-gain bill is $12$ against idle $7$; applying the binary bound here would certify a false saving.

#### Compare two prescribed transfers

On a verified nonempty, ordered ring of signed loads, let $D(z)_i=z_{i-1}-z_{i+1}$ and $T_g(x)=x+gD(x^2)$, with pointwise squares and modular indices. The host chooses a nonzero rational gain, which sign goes first, and whether the first bill must also stay under a cap. Recompute the squared signal after the first simultaneous move; a frozen signal just cancels. No rounding or clipping. A one-step refusal at zero sweep does not decide the two-step terminal bill.

With the original rows, rehearse both updates before committing. For $g=p/d$, $d>0$, set $a=dx+pD(x^2)$ and $b=d^2a-pD(a^2)$. Then $a/d$ and $b/d^3$ are the prefix and terminal vectors. Compare $\sum_i(d^3x_i)^2,\ \sum_i(d^2a_i)^2,\ \sum_i b_i^2$ on the common scale $d^6$. The second update reads two neighboring first updates, so a rolling stencil needs only constant additional space. An intermediate observation after acting is not a free rehearsal. A failed prefix check is not a terminal comparison.

The [packaged replay](../clients/budget-caller/tests/paired_projection/two_transfers.rs) uses $(-1,0,0,1,0)$ and $(-1,0,1,0,0)$. The raw Gram and open transition records tie, as do the closed sweep ($0$) and lag-two squared signal steps ($2$). At $+1/3$ then $-1/3$, the bills on scale $729$ are idle $1458$, prefix $1620$, and terminal $1354$ or $1570$. Only the first ring improves under a terminal-only policy; neither can improve without exceeding idle along the way. Reversing the order swaps the terminal bills.

**Equal bills do not imply equal terminal loads.** Put $u=D(x^2)$. Expanding $(x\pm gu)^2$ gives the two endpoints $x-2g^2D(xu)\mp g^3D(u^2)$. They agree exactly when $D(u^2)=0$; with live rows compare $|u_{i-1}|$ and $|u_{i+1}|$ directly. Even equal endpoints permit a shared continuation only if the host treats the pair as atomic and no later decision reads its history or side effects.

**Try one saved signal sweep first.** With $y=x^2$ and $R_j=\sum_i y_i y_{i+j}$, the [closed sweep of lagged pairs](#does-a-saved-sweep-settle-a-later-sampled-repeat) is $S_j=R_{j+1}-R_{j-1}$, so $Q=\sum_i u_i^2=-2S_1$. Zero proves equality at any length. The condition $D(u^2)=0$ says that the increments $y_{i+2}-y_i$ have constant magnitude on each stride-two orbit. They telescope: on an orbit of odd length, equally large positive and negative increments cannot balance unless all are zero. When $4$ does not divide $N$, every orbit has odd length, so $S_1<0$ proves different endpoints without a binary premise. Any already verified nonzero first edit also suffices there; a strict terminal saving proves such an edit, since with $u=0$ neither step changes a load.

At $N=3$ with $x=(2,-1,-1)$ and gains $\pm1/3$, both prefixes cost $8$ against idle $6$ and both terminals cost $8/9$. The endpoints $(2/3,0,-2/3)$ and $(2/3,-2/3,0)$ differ, as the saved $S_1=-9$ already shows. Neither order passes a never-worse prefix.

**If $4$ divides $N$**, equality requires $Q=(N/2)(a^2+b^2)$ for the two integer orbit magnitudes $a,b$. Reject if $N/2$ does not divide $Q$, or equivalently if $N/4$ does not divide $|S_1|$. On a verified binary $y$, $a,b$ can only be $0$ or $1$; $Q$ counts the nonzero increments. Thus $Q=N$ already proves equality, and only $Q=N/2$ can require a further read after zero and divisibility.

A lag-four repeat suffices on **any** signal: the stride-two increments then alternate in sign. Its squared distance is $-2(S_1+S_3)$, so compare $S_1$ with checked $-S_3$ using reduced lags; no table is needed. For binary $y$, $(D(u^2))_i=(y_{i-2}-y_{i+2})(1-2y_i)$, so a lag-four repeat is also necessary. This converse fails in general. The two nonbinary load rings $(7,2,13,2,17,2,13,2)$ and $(7,7,7,7,13,13,13,13)$ both give $S_1=S_3=-28800$. The first has constant increment magnitudes on each orbit, the second does not. Those readings cannot settle equality there.

Bind the evidence to the same complete ring, seam, length, order, orientation, units, calibration and squared-signal law. Neither a stale nor a missing reading may supply a conclusion; a missing optional read or an overflowing calculation does not undo a conclusion from independent valid evidence. Keep comparisons checked. With live rows, use the direct local equality test; if equality was the planned query, keep its bound bit instead of preparing sweeps. This is endpoint equality for the specified opposite exact gains, not pricing, prefix permission or a reconstructed state.

#### Constant drift per step

Unlike a [constant translation](../../src/moment.rs), a correction $z_t\mapsto z_t+t d$ adds $d$ to **each step**. For a fixed direction $u$, keep the projected step energy $E=u^\mathsf{T}Mu$, the signed displacement $D=u\cdot(z_k-z_0)$ and the number $k$ of steps. The projected steps sum to $D$. Adding $s=u\cdot d$ to each and expanding the squares gives $E'=E+s(2D+ks)$. Equivalently $kE-D^2$ stays fixed since $D'=D+ks$. Check the arithmetic and refuse transfer without verified unit ticks, a shared frame and a known constant drift. If $u,d$ are known at capture, sum the corrected squared projections directly.

The peak needs different evidence. On the first axis, $(0,2,1,0)$ and its negative have identical endpoints, raw and difference Grams, peak $4$ and zero sweep. Adding one to every step gives $(3,0,0)$ versus $(-1,2,2)$: both energies rise from $6$ to $9$, but only the second peak stays within $8$. Replay the steps or withhold that decision at $8$.

**Some caps can still be certified.** For a squared length cap on the full step, keep the vector sum $D$ and total squared length $E$ of the $k>0$ verified unit steps, not just their projections. Under a constant correction $d$ per step, $D'=D+kd$ and $E'=E+2D\cdot d+k\|d\|^2$. The centered scatter $kE'-\|D'\|^2=kE-\|D\|^2$ is unchanged. For any corrected step $v$, Cauchy–Schwarz on the sum of the other $k-1$ centered steps gives
$$\|kv-D'\|^2\le (k-1)(kE-\|D\|^2)=B.$$
Indeed, the centered steps sum to zero, so the squared norm of one is at most $k-1$ times the sum of squared norms of the others. The triangle inequality then gives $k\|v\|\le\sqrt A+\sqrt B$ for $A=\|D'\|^2$. An inclusive squared cap $L$ passes if $Q=k^2L-A-B\ge0$ and $Q^2\ge4AB$; neither comparison needs a floating-point root. For one step the bound is exact. For $k>1$ equality is possible over the reals with one outlying step aligned with $D'$ and all other centered steps equal; this does not promise an integer extremizer.

Steps $(0,2,4)$ along one axis corrected by $-2$ give total $8$, but the squared bound is $16/3$, enough to clear a cap of $6$. Steps $(2,-1,-1)$ without correction attain their bound at $4$. The two mirrored histories above still cannot settle the cap of $8$. The [packaged replay](../clients/budget-caller/tests/paired_projection.rs) checks against direct corrected peaks. Withhold on an empty step window, unverified binding or correction, checked overflow, or an inconclusive bound. Failure to certify does not prove a violation.

**If the ordered block is still saved**, try one projection after an inconclusive scalar check. Put $p=D'$ and $w=kv-p$. The corrected and original centered steps agree, so centered Cauchy–Schwarz along $p$ gives $|p\cdot w|^2\le R=(k-1)(kM[p]-(p\cdot D)^2)$, where $M[p]=\sum_i(p\cdot d_i)^2$ is `Transitions::project(p)` on the original steps. Since $R\le AB$, expanding $\|p+w\|^2$ bounds it by $A+B+2\sqrt R$. Keep the same $Q\ge0$ check and compare $Q^2$ with $4R$ instead of $4AB$. Get $D$ through `endpoints()` and the projection from the **same** verified block; the caller supplies the count and verifies the correction. Keep a scalar success without attempting the projection: even two identical steps of size $2^{31}$ have a projected bill of $2^{127}$ along their sum.

The replay compares steps $((0,0),(3,1),(3,-1))$ and $((2,2),(3,-1),(1,-1))$. Both have $k=3$, $D=(6,0)$, $E=20$ and old squared peak $P=10$. After correction $(-2,3)$, both totals are $35$ but direct peaks are $17$ and $25$. At cap $22$, $Q^2=4761$ is below $4AB=15552$ but above $4R=3888$ for the first trace only (the second needs $11664$). The bound $P+\|d\|^2+2\sqrt{M[d]}$ starts at $23$ before the projection term, and even centering that term along $d$ gives $15+2\sqrt{28}>22$ on the safe trace. One extra query on the already retained step Gram clears the first cap and withholds on the second. It recovers neither peak. If the block was discarded, keep only the scalar record rather than retaining it by default; if the correction is already known, the direct raw peak needs no saved block.

#### Recover a running sum from a timed sweep

Use this only if the host already kept an **open** `Transitions` capture of $(z_i,i)$ for each coordinate, with verified consecutive unit ticks $0$ through $n$, including holds, and matching channel, frame, units and window bindings. Its sweep is $S=\sum_{i<n}((i+1)z_i-i z_{i+1})$. Collecting coefficients gives $S+(n+1)z_n-z_0=2\sum_{i=1}^n z_i$. Use checked wide arithmetic; division by two is exact and excludes the opening row. Add the increment to the verified opening sum, which already includes $z_0$. The [archive replay](../clients/budget-caller/tests/paired_projection/timed_sums.rs) keeps the same credit, endpoints, count and untimed summaries yet needs two different next moves because the holds came at different levels. It restores the sum for that host's next proposed move, not the schedule or permission to move. Plan a fresh capture with one running sum per coordinate instead; if only untimed summaries remain, the clocks or bindings disagree, or arithmetic fails, withhold rather than infer the missing sum.

**Only need the next move?** After a full permit, suppose the host chooses the point $p$ in the unit integer box around the last sample that uniquely maximizes $\det(m,p)$ for the updated running sum $m$. Only its signs matter: move by $(-\operatorname{sgn}m_y,\operatorname{sgn}m_x)$. A zero component ties. The earlier rows need not follow this policy.

An **untimed** open capture of the two coordinates may suffice if the host still verifies the same unit ticks, count and bindings. On one axis let $a=z_0,b=z_n$, $d_i=z_{i+1}-z_i$, $D=b-a$, $E=\sum d_i^2$ and $H=\sum_{i=1}^n z_i$. For $n>0$, step $i$ contributes to $n-i$ terms of $H$, so
$$
B=2H-(n-1)a-(n+1)b=\sum_{i=0}^{n-1}(n-1-2i)d_i,\qquad
3B^2\le(n^2-1)(nE-D^2).
$$
The weights sum to zero and their squares sum to $n(n^2-1)/3$. Subtract $D/n$ from each step and apply Cauchy–Schwarz. For opening memory $m_0$ on this axis, twice the new sum is $C+B$ with $C=2m_0+(n-1)a+(n+1)b$. Use the sign of $C$ only if $3C^2$ **exceeds** the bound on $3B^2$. Withhold unless both signs and the move fit checked arithmetic. With no steps the opening memory is unchanged.

The replay pairs $x=(0,0,1,3)$ and $(0,2,3,3)$ with constant $y=1$. The same ordered summary bounds $H_x$ between $4$ and $8$, both attained. Opening memory $(-3,1)$ certifies $(2,2)$; opening $x=-4$ admits a tie and $-5$ gives opposite vertical moves. This certifies one choice, not a checkpoint. If every grant moved one unit in a single known heading and all other ticks held, simply place the known grants first and last to bound the sum.

#### A cap on the squared sweep bill

For an open trace at verified unit ticks about one fixed calibrated origin, let $a_i=\det(z_i,z_{i+1})$ and $J=\sum_i a_i^2$. On each unit interval the linear interpolant has constant signed area rate $a_i$ with the no-half convention: $\det(z_i+t d_i,d_i)=\det(z_i,d_i)$. Thus $J$ integrates the squared rate for **that interpolant**, not for unknown between-tick motion. It is not angular speed.

If the caller already kept the raw Gram $G$, squared step peak $P$, endpoints and signed sweep $S$, then for $k>0$ verified steps,
$$
\frac{S^2}{k}\le J\le(\operatorname{tr}G-\|z_k\|^2)P.
$$
Cauchy–Schwarz gives the lower bound; each $\det(z_i,d_i)^2\le\|z_i\|^2\|d_i\|^2$ gives the upper one, which omits the final sample. An inclusive cap clears at or above the upper bound and fails strictly below the lower bound. The rows $(0,0),(1,0),(1,1)$ clear cap $1$ by the upper bound. A cap between the bounds may need a new capture.

The verified raw Gram alone can give an upper bound. In $\det G=G_{xx}G_{yy}-G_{xy}^2$, terms with the same sample index cancel; grouping the other terms by unordered pair gives
$$
\det G=\sum_{i<j}(x_i y_j-x_j y_i)^2\ge J.
$$
Every adjacent edge contributes once, so for two samples this is exact. For three or more samples with verified endpoints, subtract $\det(z_0,z_k)^2$ once: that pair is nonadjacent. The result is exact for three samples and only an upper bound for longer paths. The three rows $(1,0),(0,1),(2,0)$ and the same rows with the last two swapped have the same determinant $5$; the endpoint terms are $0$ and $1$, giving exact bills $5$ and $4$. At cap $4$, neither raw Gram alone settles the decision.

Read the diagonal with `Gram::project` on each axis, and obtain $2G_{xy}$ by subtracting those readings from `project(1,1)`. Check the products and differences. An unavailable optional bound must not erase a decision from another: repeated identical rows can clear cap zero by peak even when the determinant product overflows. Verify the clock, units, frame, origin and complete window even for a raw-only query. A query without an ordered record can use the raw Gram alone; a query that supplies a stale record must refuse it.

**Is the first channel the tick index?** For $k\ge2$, check $x_0=0$, $x_k=k$ and $M_{xx}=k$ on the same verified block. Then $\sum_i(\Delta x_i-1)^2=M_{xx}-2(x_k-x_0)+k=0$. Matching endpoints alone do not suffice. With $Y=G_{yy}$ and $U=M_{yy}$, expand each edge and sum:
$$
\begin{aligned}
a_i^2&=i(i+1)(\Delta y_i)^2+(i+1)y_i^2-i y_{i+1}^2,\\
J&=2Y-y_0^2-(k+1)y_k^2+\sum_{i=0}^{k-1} i(i+1)(\Delta y_i)^2.
\end{aligned}
$$

The squared increments total $U$ and each is at most $P-1$. At either end with value $v$, also cap its incident increment squared by $(|v|+\lfloor\sqrt{Y-y_0^2-y_k^2}\rfloor)^2$: the neighboring integer sample is among the interior rows. Allow any nonnegative amounts with these caps and total. Fill the earliest edges first for a lower bound, the latest first for an upper bound. Moving any available amount to an earlier unfilled edge can only lower the weighted sum. Only the end caps differ, so price a full interior run by subtracting two prefix sums $\sum_{i=0}^{m-1}i(i+1)=(m-1)m(m+1)/3$, with at most one partial edge. No scan over ticks is needed.

In the [packaged replay](../clients/budget-caller/tests/paired_projection/sweeps.rs), place $1,-1$ at positions $1,2$ or $2,3$ or $3,4$ in six otherwise zero samples. All three traces $(i,y_i)$ have raw Gram $(55,-1,2)$, step Gram $(5,0,6)$, peak $5$, endpoints $(0,0),(5,0)$ and sweep $0$. The raw Gram clears $109$; the peak bound is $160$. Filling six units under caps $(1,4,4,4,1)$ gives $18\le J\le78$. Reject $17$, clear $78$, and withhold at $30$: direct bills are $18,42,78$. Changing just the last trace’s first channel to $(0,2,4,5,6,5)$ keeps the endpoints and peak but gives $M_{xx}=11$ and $J=162$.

For a known cap, scan once with the previous pair and a running sum, without preparing either Gram. For exact late caps, keep that sum $J$; joins also need boundary rows and add $\det(r,s)^2$ for the missing seam. The replay checks the scan and every cut by direct midpoint-rate integration. An unknown binding or unrepresentable calculation gives no certificate; a changed origin needs another scan in the new coordinates.

### Does a saved sweep settle a later sampled repeat?

**For one known lag, compare shifted samples directly, or sum squared
differences if the distance matters.** Reuse the saved sweeps only if
they already exist. Bind them to the same complete nonempty scalar
cycle: length \(N\), sample identities and order, seam, cadence, channel
orientation, represented units and calibration. Pair each \(x_i\) with
\(x_{i+j}\) in that channel order, with modular indices. Require
\(0\le j<N\). The distance \(D_j=\sum_i(x_{i+j}-x_i)^2\) is zero at a
sampled repeat, not a claim about between-tick motion or physical period.

Let \(R_j=\sum_i x_i x_{i+j}\). Expanding squares gives \(D_j=2(R_0-R_j)\).
The sweep \(S_j\) sums \(x_i x_{i+j+1}-x_{i+1}x_{i+j}\) over the
**closed** path. Shifting the index by one in the second sum gives
\(S_j=R_{j+1}-R_{j-1}\), hence \(D_{j+1}=D_{j-1}-2S_j\).
An open `Transitions::signed_sweep()` omits the seam determinant from
last to first: add it from the verified endpoints before using the rule.

**Three reads can settle exact equality.** For \(y_i=x_{i+1}-x_{i-1}\),
expand its lag correlation:
$$
C_j=\sum_i y_i y_{i+j}=2R_j-R_{j-2}-R_{j+2}=S_{j-1}-S_{j+1},
\qquad C_0=-2S_1.
$$
Read those three sweep entries modulo \(N\), including when indices
coincide. The gap \(g=C_0-C_j=\tfrac12\sum_i(y_{i+j}-y_i)^2\) is
positive only when the original samples do not repeat. If \(g=0\), the
residual \(r_i=x_{i+j}-x_i\) obeys \(r_{i+1}=r_{i-1}\) and has zero
sum. It vanishes for odd \(N\), when stepping by two reaches every
index. For even \(N\) it is alternating; if \(j\) is even, sums within
each parity already cancel. For odd \(j\), its alternating sum is
\(-2\sum_i(-1)^i x_i\), so one verified zero/nonzero bit from that
complete cycle settles the tie. A missing or stale bit withholds only
in that branch. Do not combine shard flags: two nonzero signed
alternating sums can cancel after adjusting for the cut's parity.

For an inclusive distance cap \(c\ge0\), the squared differences of
the residual give \(2g=\sum_i(r_{i+1}-r_{i-1})^2\le4D_j\), since
\((a-b)^2\le2a^2+2b^2\). Thus \(g>2c\) rejects the cap. Equality or a
weaker bound does not decide it; use an exact distance or withhold.
The alternating bit is not an odd-lag distance.

Starting at \(D_0=0\), steps of two visit all residues for odd \(N\).
For even \(N\) they visit only the even residues; one verified odd-lag
distance seeds the other cycle. If the complete ordered lag block
survives, `Transitions::project(1, 0)` sums the open squared first-channel
steps: add the squared first-channel seam to get \(D_1\). If the raw
`Gram` for an odd lag survives instead, `Gram::project(1, -1)` gives
that lag's distance. Neither shortcut can be applied to scalar sweeps
alone. Computing all sweeps in separate passes costs \(N^2\) paired
rows, versus \(N\) comparisons or squared differences for one known
lag. Do not build a table just for this check. If it is already saved,
an exact distance walk takes at most \(N\) updates per late query.

The [archived client](../clients/budget-caller/tests/paired_projection/cyclic.rs)
compares \((2,1,0,2,1,0)\) with that sequence plus
\((1,-1,1,-1,1,-1)\) and minus a constant \(1\). They share \(R_0\) and
all sweeps: the constant contributes equally at both lags of \(S_j\),
and the alternating term contributes \(6(-1)^j\) to \(R_j\) on the
centered cycle, also unseen by \(S_j\). The gap rejects lag \(1\) for
both without the bit. At lag \(3\), the distances are \(0\) and \(24\);
only the bit distinguishes exact repeats from these sweeps. At lag
\(2\) on \((1,0,-1,0)\), \(g=16\) rejects cap \(7\), not cap \(8\).

Widen before forming seams; check products, differences and sums.
Withhold on a missing or stale binding or reading, an invalid lag,
a contradictory negative gap, or unrepresentable arithmetic.
Matching numbers do not establish their source. For a verified cap interval
\([l,h]\) and an exact \(D_j\), accept when \(D_j\le l\), reject when
\(D_j>h\), and otherwise withhold.
