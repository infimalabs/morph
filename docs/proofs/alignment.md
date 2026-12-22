# What survives a paired capture?

Keep sample products for a later mix, step products for changes, and signed order for a turn. The [paired projection client](../rust.md#paired-projection) checks these readings against the original rows.

## SENSE.ALIGN.M and SENSE.ALIGN.G

For synchronized signed sample pairs `(xᵢ,yᵢ)`, the Gram `G=Σ [xᵢ,yᵢ]ᵀ[xᵢ,yᵢ]` retains the energy of every later linear projection: `uᵀGu`. On an orthonormal time basis, the scalar part of `XY` is `Σxᵢyᵢ`; `scalar((X+Y)²)` is the same answer for `u=(1,1)`. Marginal energies omit the cross term: `x=y=(1,−1)` gives 8; pairing the samples in opposite order gives 0. Mismatched timestamps must be refused: no projection repairs a missing common clock.

One fixed projection needs one accumulated squared sum. For any later two-record combination the three entries are independent: the two individual energies and $\|x+y\|^2$ give the cross term by subtraction and division by two. With three records, the three individual and three pair-sum energies recover the six symmetric entries by the same polarization, and every such entry affects some query. Positive definite Grams contain an open set of symmetric matrices, so arbitrary three-record queries cannot discard a linear coordinate of that space.

Quadratic tracks restrict the probes. Write a track as $F(t)=f_0+t f_1+t^2 f_2$ and its coefficient Gram as $M$. The marginal $\|F(t)\|^2$ is a quartic with coefficients $M_{00},2M_{01},M_{11}+2M_{02},2M_{12},M_{22}$. The marginal map has rank five (five distinct exact ticks suffice by polynomial interpolation); its one-dimensional kernel has paired evaluation proportional to $(s-t)^2$. In particular $A(t)=(t^2-1,2t)$ and $B(t)=(t^2+1,0)$ give the same squared magnitude at every tick, but $A(s)\cdot A(t)-B(s)\cdot B(t)=-2(s-t)^2$. One correctly paired distinct read observes the missing coordinate; a second marginal does not.

As successive unit-tick accelerations at $0$ and $1$, the two records have energies $1$ and $4$ in both histories. Their differences have squared norms $5$ and $1$; the sums have squared norms $5$ and $9$. The [archived projection control](../clients/budget-caller/tests/paired_projection.rs) also takes third differences directly on four signed positions and distinguishes the histories at squared limit $3$. It does not recover interpolation, a continuous jerk bound or a window peak.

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

Unlike a [constant translation](../../src/moment.rs), a correction $z_t\mapsto z_t+t d$ adds $d$ to **each step**. For a fixed direction $u$, keep the projected step energy $E=u^\mathsf{T}Mu$, the signed displacement $D=u\cdot(z_k-z_0)$ and the number $k$ of steps. The projected steps sum to $D$. Adding $s=u\cdot d$ to each and expanding the squares gives $E'=E+s(2D+ks)$. Equivalently $kE-D^2$ stays fixed since $D'=D+ks$. Check the arithmetic and refuse transfer without verified unit ticks, a shared frame and a known constant drift. If $u,d$ are known at capture, sum the corrected squared projections directly.

The peak needs different evidence. On the first axis, $(0,2,1,0)$ and its negative have identical endpoints, raw and difference Grams, peak $4$ and zero sweep. Adding one to every step gives $(3,0,0)$ versus $(-1,2,2)$: both energies rise from $6$ to $9$, but only the second peak stays within $8$. Replay the steps or withhold that decision at $8$.

**Some caps can still be certified.** For a squared length cap on the full step, keep the vector sum $D$ and total squared length $E$ of the $k>0$ verified unit steps, not just their projections. Under a constant correction $d$ per step, $D'=D+kd$ and $E'=E+2D\cdot d+k\|d\|^2$. The centered scatter $kE'-\|D'\|^2=kE-\|D\|^2$ is unchanged. For any corrected step $v$, Cauchy–Schwarz on the sum of the other $k-1$ centered steps gives
$$\|kv-D'\|^2\le (k-1)(kE-\|D\|^2)=B.$$
Indeed, the centered steps sum to zero, so the squared norm of one is at most $k-1$ times the sum of squared norms of the others. The triangle inequality then gives $k\|v\|\le\sqrt A+\sqrt B$ for $A=\|D'\|^2$. An inclusive squared cap $L$ passes if $Q=k^2L-A-B\ge0$ and $Q^2\ge4AB$; neither comparison needs a floating-point root. For one step the bound is exact. For $k>1$ equality is possible over the reals with one outlying step aligned with $D'$ and all other centered steps equal; this does not promise an integer extremizer.

Steps $(0,2,4)$ along one axis corrected by $-2$ give total $8$, but the squared bound is $16/3$, enough to clear a cap of $6$. Steps $(2,-1,-1)$ without correction attain their bound at $4$. The two mirrored histories above still cannot settle the cap of $8$. The [packaged replay](../clients/budget-caller/tests/paired_projection.rs) checks against direct corrected peaks. Withhold on an empty step window, unverified binding or correction, checked overflow, or an inconclusive bound. Failure to certify does not prove a violation.

**If the ordered block is still saved**, try one projection after an inconclusive scalar check. Put $p=D'$ and $w=kv-p$. The corrected and original centered steps agree, so centered Cauchy–Schwarz along $p$ gives $|p\cdot w|^2\le R=(k-1)(kM[p]-(p\cdot D)^2)$, where $M[p]=\sum_i(p\cdot d_i)^2$ is `Transitions::project(p)` on the original steps. Since $R\le AB$, expanding $\|p+w\|^2$ bounds it by $A+B+2\sqrt R$. Keep the same $Q\ge0$ check and compare $Q^2$ with $4R$ instead of $4AB$. Get $D$ through `endpoints()` and the projection from the **same** verified block; the caller supplies the count and verifies the correction. Keep a scalar success without attempting the projection: even two identical steps of size $2^{31}$ have a projected bill of $2^{127}$ along their sum.

The replay compares steps $((0,0),(3,1),(3,-1))$ and $((2,2),(3,-1),(1,-1))$. Both have $k=3$, $D=(6,0)$, $E=20$ and old squared peak $P=10$. After correction $(-2,3)$, both totals are $35$ but direct peaks are $17$ and $25$. At cap $22$, $Q^2=4761$ is below $4AB=15552$ but above $4R=3888$ for the first trace only (the second needs $11664$). The bound $P+\|d\|^2+2\sqrt{M[d]}$ starts at $23$ before the projection term, and even centering that term along $d$ gives $15+2\sqrt{28}>22$ on the safe trace. One extra query on the already retained step Gram clears the first cap and withholds on the second. It recovers neither peak. If the block was discarded, keep only the scalar record rather than retaining it by default; if the correction is already known, the direct raw peak needs no saved block.

### Does a saved sweep settle a later sampled repeat?

**For one known lag, sum squared differences directly.** The saved table
helps when the samples have expired and a caller already has a complete
cycle of signed lag sweeps. Bind the cycle length \(N>0\), ordered sample
identities and seam, equal cadence, units and calibration. Pair each
scalar \(x_i\) with \(x_{i+j}\), using indices modulo \(N\) and keeping
that channel order. The distance \(D_j=\sum_i(x_i-x_{i+j})^2\) is zero
exactly at a sampled repeat; it says nothing about motion between ticks
or the period of a continuous signal.

Let \(R_j=\sum_i x_i x_{i+j}\). Expanding squares gives \(D_j=2(R_0-R_j)\).
The sweep \(S_j\) sums \(x_i x_{i+j+1}-x_{i+1}x_{i+j}\) over the
**closed** path. Shifting the index by one in the second sum gives
\(S_j=R_{j+1}-R_{j-1}\), hence \(D_{j+1}=D_{j-1}-2S_j\).
An open `Transitions::signed_sweep()` omits the seam determinant from
last to first: add it from the verified endpoints before using the rule.

Starting at \(D_0=0\), steps of two visit all residues for odd \(N\).
For even \(N\) they visit only the even residues; one verified odd-lag
distance seeds the other cycle. If the complete ordered lag block
survives, `Transitions::project(1, 0)` sums the open squared first-channel
steps: add the squared first-channel seam to get \(D_1\). If the raw
`Gram` for an odd lag survives instead, `Gram::project(1, -1)` gives
that lag's distance. Neither shortcut can be applied to scalar sweeps
alone. Computing all sweeps in separate passes costs \(N^2\) paired
rows, versus \(N\) squared differences for one known lag. Retaining the
table costs \(N\) scalars plus the binding and, if needed, the anchor;
walking it costs at most \(N\) updates per late query.

The [client](../clients/budget-caller/tests/paired_projection.rs) checks
\((2,-1,-1,2,-1,-1)\) and the same sequence plus \((1,-1,1,-1,1,-1)\).
For the first sequence \(x\), \(x_{i+3}=x_i\), so its dot products
with the alternating sequence (at any lag) vanish in pairs. The added
sequence contributes \(6(-1)^j\) to \(R_j\), unseen by \(S_j\).
It preserves all even-lag distances but changes \(D_3\) from \(0\) to
\(24\). A sweep-only export cannot settle that repeat.

Widen before forming seams, and check products, differences and sums.
Withhold on overflow, an unknown binding, a missing required anchor, or
uncertainty that spans the cap decision. For a verified cap interval
\([l,h]\) and an exact \(D_j\), accept when \(D_j\le l\), reject when
\(D_j>h\), and otherwise withhold.
