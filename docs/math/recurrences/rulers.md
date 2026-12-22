# What a clock step preserves

Choose what is available: a fixed law, a known repeating schedule, a perturbation about the current state, or two independently read clocks. These do not support the same invariant.

## Which clock steps are versors

**GA card · no nonzero quadratic form survives the plastic step.** A versor acts on vectors as an isometry of its algebra's quadratic form. For a clock step $T$, a preserved symmetric form satisfies $T^\top BT=B$; a negated one satisfies $T^\top BT=-B$. Triangularize $T$ over the complex numbers: the map $B\mapsto T^\top BT$ on symmetric matrices has eigenvalues $\lambda_i\lambda_j$ ($i\le j$). Thus $T^\top BT=\mu B$ has a nonzero symmetric solution exactly when $\mu$ is one of those products. For real $T$ and real $\mu$, a nonzero real or imaginary part of a complex solution is a real solution. Plastic has $\rho\approx1.3247$ and a complex pair of modulus $\rho^{-1/2}$, so the six products have moduli $\rho^2$, $\rho^{1/2}$ (twice) and $\rho^{-1}$ (three times), never 1. No nonzero quadratic form, even a degenerate one, is kept or negated; the same argument applies to supergolden. On its own three-word state the plastic step acts on blades by an outermorphism, as in [DIAL.DEGREE.G](../../proofs/pump/degree.md), not by a versor for a nondegenerate metric.

**Which steps do keep a form.** Over the rationals the kept and negated forms have dimensions 0 and 1 for golden, 0 and 0 for plastic and for supergolden, 2 and 0 for drift, 1 and 0 for the period-6 tone and 2 and 0 for the period-10 tone. Golden negates the Cassini form $s_1^2-s_0s_1-s_0^2$, of signature (1,1), which alternates $\pm1$ on Fibonacci; two steps keep it, a boost. Drift keeps the discriminant $b^2-4ac$ of its quadratic history $at^2+bt+c$, of signature (2,1): it is 4 on $(t-1)(t-3)$ and still 4 one step later on $t(t-2)$. That step is unipotent, so it is a null rotation; it fixes the constants, whose discriminant is 0. The period-6 tone keeps the positive definite $s_0^2-s_0s_1+s_1^2$; the period-10 tone keeps the sum of the Gram matrices of its ten powers. A kept nondegenerate form makes $T^{-1}$ similar to $T^\top$, so the eigenvalues are closed under $\lambda\mapsto1/\lambda$ and the law equals its own reciprocal. Drift and the tones do, as does the Salem law of [HARM.SALEM](../../atlas/harm.md), a versor in signature (3,1); the reciprocal of plastic is the different law 1/plastic.

**GA card · a center can lose what the pair keeps.** In the
[two-center clock replay](../../research/phase/salem/ladders.md), put both
packets in the same transported frame with metric $Q(a,b)=a^2-ab+b^2$.
On the joint space let $J(u,v)=(v,-u)$ and $M=(3I+4J)/5$. Since $J^2=-I$,
the exchange alone obeys $5M^2-6M+5I=0$. In a $Q$-orthonormal packet
basis it rotates the left/right copies of each basis direction by the same
angle. Thus $M$ keeps $Q(u)+Q(v)$, not $Q(u)$ individually; replacing
the minus sign in the return path breaks conservation. This identity is
for the exchange, **not** for a whole clock tick that may include a local
twist or no exchange. A plastic rate can schedule these turns without
making $M$ the plastic companion or locking the native clock phases.

## Plastic's cubic Cassini identity

What plastic keeps on three words is a **cubic**, not a quadratic metric. In the power basis write $U=a+b\rho+c\rho^2$, $\rho^3=\rho+1$. One tick multiplies by $\rho$: $(a,b,c)\mapsto(c,a+c,b)$. The [determinant of multiplication by $U$](../../research/cameras/cubic-meanings.md#a-three-coordinate-arithmetic-transformation) is

$$N(a,b,c)=a^3+2a^2c-ab^2-3abc+ac^2+b^3-bc^2+c^3.$$

Norms multiply and $N(\rho)=1$, so the tick keeps this integer exactly. **Three consecutive readings are not the three power coefficients.** For a history $h_{n+3}=h_n+h_{n+1}$ put $(u,v,w)=(h_n,h_{n+1},h_{n+2})$. The coefficients $(w-u,v,u)$ become $(u,w,v)$ on the next tick, precisely multiplication by $\rho$. Hence the cubic Cassini identity at every $n$ is

$$N(h_{n+2}-h_n,h_{n+1},h_n)=
\begin{cases}1 & \text{Padovan, start }(1,1,1),\\23 & \text{Perrin, start }(3,0,2).\end{cases}$$

The two values come from $N(0,1,1)$ and $N(-1,0,3)$. The change from readings to coefficients sends the three Hankel columns to $U,\rho U,\rho^2U$ and has determinant $-1$. The [Hankel determinant](#the-hankel-volume) therefore has the opposite sign.

Over $\mathbb R$ evaluate $U$ at $\rho$ and at its lower-half-plane conjugate $\beta=(-\rho-i\sqrt{3\rho^2-4})/2$, obtaining $(x,z)\in\mathbb R\times\mathbb C$. Then $N=x|z|^2$ and the step is $(x,z)\mapsto(\rho x,\beta z)$. The axis stretches by $\rho$; the plane shrinks by $|\beta|=\rho^{-1/2}$ and turns by $-139.671923191730^\circ$. Choosing the upper conjugate reverses the angle, not the shrinkage. The real zero set is the plane $x=0$ together with the line $z=0$; on rational coefficient triples only the origin is null.

**Which real linear maps keep this cubic?** A norm-preserving map has trivial kernel: translation by a kernel vector would leave $x|z|^2$ unchanged at every point, which varying $x$ and $z$ rules out. It therefore permutes the zero set bijectively. The plane is its only plane, and the line is the span of the null points outside the plane, so both are invariant. The map has the form $(sx,Az)$ with $s|Az|^2=|z|^2$. Thus $s>0$ and $\sqrt{s}A$ is orthogonal on the plane. Equivalently $z\mapsto wz$ or $w\bar z$, with $s|w|^2=1$; conversely every such map keeps $N$. The plastic step uses $(s,w)=(\rho,\beta)$ without conjugation.

Supergolden keeps its **own** cubic field norm for the same reason: its monic law $X^3-X^2-1$ has root product one, but its coefficient tick is $(a,b,c)\mapsto(c,a,b+c)$. Neither preservation result identifies the clock with the exceptional determinant symmetry $E_{6(-26)}$ of the $3\times3$ octonionic Hermitian Jordan algebra. Whether that larger geometry supplies a distinguished realization of the clock is a separate question.

Replay: `cargo test --locked --offline --features experimental --example frame_rulers plastic_cubic_cassini`.

### When does a common clock correction need triples rather than pairs?

**The host's tolerance, not the roots, sets the number of openings
needed to disprove a common correction.** A real clock correction is
\((r,z,\bar z)\) in root coordinates. Conjugacy makes the last entry
follow the second; there are three real command coordinates, not
five. Fix one public support of possible openings. For each opening
the actuator specifies a set of permitted corrections, and the
controller must choose one command in their intersection without
knowing the opening. The cubic invariant above is not an error norm.

* **Real intervals: two.** The largest lower endpoint and the smallest
  upper endpoint determine the intersection; those two intervals
  already witness a gap. Contact is allowed for closed intervals.
* **Prefix-ultrametric balls: two.** Model a command as a full word
  and a constraint as a required prefix. Intersecting prefix balls
  nest: if one word starts with both prefixes then the shorter
  prefix starts the longer. So if all pairs intersect, extend a
  longest prefix to issue a common command. A pair of disagreeing
  first bits is already impossible.
* **Independent real intervals and complex disks: three.** Take the
  two intersections separately. An empty interval intersection is
  witnessed by two openings; an empty disk intersection by three
  (Helly's theorem in the plane). If both intersections are
  nonempty their product supplies a command.
* **Coupled Euclidean balls in \(\mathbb R\times\mathbb C\): four.**
  Helly's theorem in three real dimensions gives four. The hosts
  here count the complex mode once in \(r^2+|z|^2\); counting the two
  conjugate slots as separate errors would change the tolerance.

For the product's sharp case, make all real intervals identical.
Use disks of radius \(9/2\) about \(0,8,4+7i\). Every pair overlaps
strictly because the largest distance between centers is
\(\sqrt{65}<9\). The exact common radius is \(65/14\), reached at
\(4+(33/14)i\). This point is equidistant and is a positive weighted
mean of the centers (weights \(65,65,66\) before normalization).
The weighted mean squared distance to any other command increases
by the squared displacement from that mean. The maximum is no
smaller than the weighted mean, proving refusal at \(9/2\) and
success at equality with \(65/14\).

For the coupled sharp case, use the four sign triples in
\(\mathbb R^3\) with positive product, and radius \(5/3\). Any triple
fits at its mean, at squared distance \(8/3<25/9\) from each center.
Across all four, the mean squared distance from \(u\) is
\(3+\lVert u\rVert^2\), so no command meets the coupled tolerance.
With the **same centers and the same radius** in each factor
separately, the zero command fits: the real deviation is \(1\),
the complex deviation \(\sqrt2\). Only the host's tolerance changed.

A table of center distances that happens to be ultrametric is not
a prefix-ball model. Each triple of those four centers is
equilateral, but Euclidean balls of radius \(3/2\) around them
intersect pairwise and not jointly. Their actual command space
does not have the nesting rule. Likewise, in a controller with
ordered probes this calculation applies to the support at **one
leaf**; it does not pay for moving the probe or ensure every
reachable leaf fits a deadline.

Replay the rational distances, common commands, and literal
two-bit transcript enumeration:
`cargo test --locked --offline --test research_witnesses clock_correction`.

## What cell does a meter reading zero forever hide?

Let $(a,b,c)$ be the first three **readings**, not power coefficients.
One dot on the display means the closed bin $|s_j|\le1$ (equivalently
$s_j^2\le1$). Which real starting points keep showing that dot?

**An octagon.** Boundedness kills the expanding component above, so
$a+\rho^2 b+\rho c=0$. On this plane just the first four readings suffice:
$$|a|,|b|,|a+b|,|a/\rho+\rho b|\le1.$$
Indeed $-s_4=-(b+c)=(1+1/\rho-\rho)a+(\rho-1)(a+b)$.
Both weights are positive and sum to $1/\rho<1$. The shifted triple
stays on the plane, so the same argument works forever.

Write $q=\rho-1/\rho$, $h=1-q$. The last strip clips two corners of the
hexagon from the other three. In $(a,b)$ the vertices, in order, are
$$(1,-1),\ (1,0),\ (q,h),\ (-h,1),\quad\text{then their negatives}.$$
Every finite record gives rational cuts. The limiting vertices generate
the cubic field ($h=\rho^2-\rho$ is irrational), and the plane contains
**no nonzero rational seed** by independence of $1,\rho,\rho^2$.

**Five cuts for a long but finite record.** Through any tick $N\ge14$
keep only $0,1,2,3,N$. Write $s_N=Aa+Bb+Cc=y$. At ticks 14, 15, 16
the rows are $(9,16,12),(12,21,16),(16,28,21)$, so
$C-A,B-C,A+C-B$ are all at least one from then on by recurrence.
Consequently
$$Cs_4=y-(A+C-B)a-(B-C)(a+b),\qquad |Cs_4|\le1+A\le C.$$
Now discard tick zero and induct on the shorter record. For the base
$N=14$, eliminate $c$. A row $(u,v,w)$ has reading
$(Ua+Vb+wy)/C$ with $U=Cu-Aw,V=Cv-Bw$. On the hexagon the maximum
of $|Ua+Vb|$ is $\max(|U|,|V|,|U-V|)$. Adding $|w|$ gives
$10,8,9,10,8,6,8,9,11,12$ for ticks 4 through 13, all at most 12.
At $N=13$ the seed $(-1,0,8/9)$ passes the five cuts but $s_{12}=11/9$.

**What shrinks?** At fixed $y\in[-1,1]$, $|c|\le1$ removes triangles
at $(0,\pm1)$ of areas $(B-C\mp y)^2/(2A(B-A))$: along the adjacent
edges the linear reading falls from its extremum at rates $A,B-A$.
The three inequalities above keep both cuts on these edges. Integrate
the remaining area with $dc=dy/C$:
$$V_N=\frac2C\left(3-\frac{(B-C)^2+1/3}{A(B-A)}\right),\qquad V_{14}=37/81.$$
Since $\rho^{-N}(A,B,C)\to(1,\rho^2,\rho)/(1+2\rho^3)$ by the expanding
eigenprojection, the bracket tends to the octagon's coordinate area
$2+q+h^2$. Thus $\rho^N V_N\to 2(1+2\rho^3)(2+q+h^2)/\rho$.
The cell loses volume without collapsing to a point.

Keep **only the last three** instead and the cell is
$T^{-(N-2)}[-1,1]^3$. Volume stays eight by unimodularity, but its
diameter grows as $\Theta(\rho^{N/2})$: in the fixed real and complex
coordinates above the inverse expands the plane by $\sqrt\rho$ per
tick. The same displayed dot has different resolution depending on
which history survives.

Replay: `cargo test --locked --offline --features experimental --example frame_rulers central_bin`.

<a id="the-hankel-volume"></a>

## The Hankel determinant

The **Hankel determinant** $\det[s_{i+j}]_{i,j<n}$ is signed. A nonzero value certifies rank $n$; the rank records neither sign nor magnitude. A step multiplies the matrix by $T$ and the determinant by $\det T=\pm1$. For golden this is minus the Cassini form. For plastic, write $s_t=\operatorname{Tr}(\gamma\rho^t)$. The matrix is $V\,\mathrm{diag}(\gamma_1,\gamma_2,\gamma_3)V^\top$, with $V$ the Vandermonde matrix of the roots and $\gamma_i$ the conjugates. Its determinant is the discriminant times the field norm of $\gamma$. Perrin's seed $(3,0,2)$ has $\gamma=1$ and gives $-23$, the discriminant of $x^3-x-1$. This is the oriented volume of the three columns, not a quadratic form on the seed: doubling the seed multiplies the determinant by eight, not four.

**Reading the reciprocal clock from one history.** From three consecutive plastic counts form the signed area $D(x)_t=x_tx_{t+2}-x_{t+1}^2$. Five counts give three such areas, enough to start the reciprocal clock $y_{t+3}=y_t-y_{t+2}$. Why that clock? In a sum of root powers $x_t=\sum_i c_i\lambda_i^t$, the square terms cancel; each remaining term is $c_ic_j(\lambda_i-\lambda_j)^2(\lambda_i\lambda_j)^t$ for $i<j$. The three roots have product one, so these rates are precisely the reciprocal roots. This constructs a different history from the *same* observations, [not a second sensor](#when-one-clock-reads-another).

**Can the areas give back the counts?** Write $H(x)=\det[x_{t+i+j}]_{0\le i,j<3}$, constant on either clock, and let $E$ advance one tick. The three-by-three determinant identity (Desnanot–Jacobi) gives
$$D(D(x))_t=D(x)_tD(x)_{t+2}-D(x)_{t+1}^2=H(x)\,x_{t+2}.$$
The two products on the left use the four corner minors of the same Hankel matrix; the central entry is $x_{t+2}$. This holds even when that count is zero. Applying $D$ a third time, in the two possible groupings, gives $H(Dx)=H(x)^2$ for nonzero rational plastic histories: irreducibility makes the field norm above nonzero, so $Dx$ is not the zero tape. The same argument works with the orientations exchanged.

For a nonzero **lawful integer reciprocal** history $y$, two checks are necessary and sufficient: $H(y)=h^2$ for a positive integer $h$, and $h$ divides three consecutive entries of $Dy$. The only lifts are
$$x=\pm E^{-2}Dy/h.$$
Indeed $D(E^{-2}Dy/h)=E^{-2}D^2y/h^2=y$; the unimodular plastic clock propagates divisibility in both directions. The double-minor identity forces every lift to be one of this pair. Only zero maps to zero on integer plastic histories. The sign loss is real, not a tie convention.

The reciprocal seeds $(-1,2,-4)$ and $(-3,-1,0)$ both have Hankel determinant $25$ and rank three. Their next minors are $(0,-10,-5)$ and $(-1,3,-9)$, respectively. Only the first triple is divisible by five: the first seed lifts to $\pm(-1,-1,0)$; the second has rational lifts but no integer lift. Three observed minors suffice assuming the law; later observations may contradict it. [Signed replay](../../../examples/frame_rulers/symmetry.rs).

**Where does the cubic go in the split octonions?** It occupies one diagonal or the other, depending on the brackets. Take any $T\in\mathrm{SL}_3(\mathbb Z)$, $S=T^{-\top}$, and put
$$F(s)=\det[s,Ts,T^2s],\qquad c=Ts\times T^2s.$$
For plastic $T(a,b,d)=(b,d,a+b)$, $F(s)$ is the Hankel determinant and $c$ holds the same adjacent minors in order $(D_2,D_0,D_1)$, counting from zero. Write $U(x),V(f)$ for the upper and lower triples in [Zorn's product](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes), and $E_+,E_-$ for the two diagonal idempotents. Since $U(x)U(y)=V(x\times y)$,

$$
(U(s)U(Ts))U(T^2s)=F(s)E_-,\qquad
U(s)(U(Ts)U(T^2s))=F(s)E_+.
$$

At $F(s)=1$ the two products add to the unit $E_++E_-$, and their difference, the associator $E_- - E_+$, squares to the unit. In general $N(U(s)+V(c))=-F(s)$: a quadratic norm reads a cubic because $c$ is quadratic in $s$. No roots or extra observations enter. Advancing the history carries the face by $S$, since $Tx\times Ty=S(x\times y)$. For $\det T=-1$, instead $Tx\times Ty=-S(x\times y)$ and each tick negates $F$.
For a [shrinking plastic interval](../../research/phase/README.md#how-much-of-a-plastic-interval-is-still-unresolved), the fraction of that diagonal left after subdivision measures how much of the phase is still unresolved.

**Do three upper ticks generate all eight integer slots?** Exactly at $|F(s)|=1$. This uses the split product, not the clock alone. Starting with the upper columns of $M=[s,Ts,T^2s]$, allow integer linear combinations and freely bracketed products. Put $d=\det M$ and $C=\operatorname{cof}M$, whose columns are the cyclic crosses. The result is exactly
$$\{(da,Mx,Cy,db):a,b\in\mathbb Z,\quad x,y\in\mathbb Z^3\}.$$
Pairs give the lower columns and the two bracketings above give the diagonals separately. Nothing escapes: $M^\top C=dI$ controls mixed products and $\operatorname{cof}C=dM$ controls lower pairs. At $d=0$ neither diagonal appears.

For $d\ne0$ the index is $|d|^5$ since $\det C=d^2$. Supplying the identity for free lets the two diagonal entries agree modulo $d$ instead of both vanishing modulo $d$, giving index $|d|^4$. Over the rationals either construction then fills all eight slots.

**Does a zero Gram identify the generated space?** No. Use $U_i=U(e_i)$ and $V_i=V(e_i)$ for the marked axes. The triples $(U_1,U_2,U_3)$ and $(U_1,U_2,V_3)$ both have zero split Gram. The first generates the eight slots by the rule above; the only nonzero products within the second span are $U_1U_2=V_3$ and its negative in reverse order. It generates three slots, or four if the unit is supplied. The associator of the first ordered triple is $E_--E_+$, and of the second is zero. One calibrated signed diagonal distinguishes these two choices; a zero diagonal is not a general test of the generated space.

**Does an observed basis identify the next step?** Let $x_0,x_1,x_2$ be consecutive columns forming an integer basis, with one unknown fixed $T\in\mathrm{SL}_3(\mathbb Z)$. In that basis its first two columns are fixed by $Tx_0=x_1$ and $Tx_1=x_2$. The coefficient of $x_0$ in $Tx_2$ is its determinant, hence the exact possibilities are $x_3=x_0+p x_1+q x_2$ for arbitrary integers $p,q$. Conversely each such last column gives a fixed integral step with determinant one. A linear reading of $x_3$ agrees for every such step exactly when it vanishes on both $x_1,x_2$, that is, it is a multiple of the signed reader $x_1\times x_2$.

The next face $x_2\times x_3=x_2\times x_0+p(x_2\times x_1)$ fixes $p$, not $q$. The same prior reader on $x_4=x_1+p x_2+q x_3$ now reads $q\det[x_0,x_1,x_2]$. For $(x_0,x_1,x_2)=(e_1,e_3,e_2)$, the steps $(p,q)=(1,0),(1,1)$ both give face $e_1-e_3$ but later read $0$ and $-1$. If the step is supplied, advance directly (plastic uses $p=1,q=0$). With only the basis and face, measure the unresolved projection needed for the decision or withhold the forecast; an entire new frame is unnecessary.

The [ordinary Gray reader](../identities/frames.md#read-ordinary-octonions-in-gray-order) asks the inverse question: the bracketed steps are supplied but the starting state is not. With the real-part probe and two independent first letters, choosing the third inside their quaternion subalgebra leaves four directions blind. An orthogonal third letter can have the same triple Gram and recover all eight. Waiting with the same blind probe and steps cannot help; changing the probe can.

Replay: `cargo test --locked --offline --features experimental --example atlas imaginary_triple_generation_does_not_identify_the_step`.

More plastic ticks cannot help: $T^3=T+I$ keeps the upper lattice unchanged in both directions. Even equal determinants can require different repairs. Both primitive seeds below have $d=-25$. Count extra fixed upper vectors, not new clocks:

* For $s=(-2,3,0)$, one suffices: $Ts\times T^2s=(-1,-9,3)$, so $e_1,Ts,T^2s$ form an integer basis.
* For $s=(1,2,4)$, two are necessary and sufficient. Modulo five, $Ts=2s$. One extra vector leaves at most a plane above, hence at most one cross direction below. Lower pairs then vanish, so no product can complete the upper basis. Adding $e_2,e_3$ does.

**Carry or restart?** Through any [forward switch](steps.md#what-can-forward-switches-undo) $W$, carry just the edge and its opposite face:
$$ (s,c)\longmapsto(Ws,W^{-\mathsf T}c). $$
The pairing stays $F(s)$ because the face is the cross product of the other two transported columns. Rebuilding those columns from $Ws$ starts a different history in general. For plastic, $s=e_3$ has volume $-1$. Padded golden sends it to $-e_3$ with volume still $-1$, but a fresh plastic start there gives $+1$. The next inverse assumes the face and edge belong to the same fixed law.

**What if only the face survives?** The identity $(x\times y)\times(y\times z)=\det[x,y,z]\,y$ on $Ts,T^2s,T^3s$ gives
$$c\times Sc=F(s)T^2s,\qquad \det[c,Sc,S^2c]=F(s)^2.$$
For the second equality pair the first with $S^2c$. If $F(s)\ne0$, the face determines $|F(s)|$ and $T^{-2}(c\times Sc)/F(s)$ returns the seed once the volume sign is supplied. Opposite seeds give the same face. No division by the discriminant is needed; compare the [gradient reading](#three-inputs-inside-the-split-six). At zero volume the identities still hold but the inverse does not apply: for $T=I$ every face vanishes.

**Which direction is missing at zero volume?** For plastic, keep only projective directions (ignore nonzero scale). Work over a field where the cubic splits into three distinct roots $\lambda_i$. In the basis $r_i=(1,\lambda_i,\lambda_i^2)$ write $s=\sum x_i r_i$. For cyclic $(i,j,k)$ put
$$y_i=\frac{c\cdot r_i}{\det[r_1,r_2,r_3]\,\lambda_j\lambda_k(\lambda_k-\lambda_j)}=x_jx_k.$$
The equality follows by expanding $Ts\times T^2s$. This is the [plane Cremona inversion](../ladder/points.md#one-reflection-that-is-not-a-swap): on three active modes $[y]=[1/x_1:1/x_2:1/x_3]$. On just two, $[0:u:v]$ with $uv\ne0$, the face is always $[1:0:0]$. No later face distinguishes the ratios $[u:v]$: a tick multiplies $x_i$ by $\lambda_i$ and divides $y_i$ by $\lambda_i$.

Keep the pair $([x],[y])$ with $x_1y_1=x_2y_2=x_3y_3$. These equations are symmetric and survive a tick in either direction. At the pure mode $[1:0:0]$ the raw face is zero. Substitute $[1:tu:tv]$: cancelling $t$ gives $[tuv:v:u]$, so at $t=0$ **every** allowed face $[0:v:u]$ occurs. This is the blowup at that point: in the chart $x_1=1$ the extra coordinate $[y_3:y_2]$ records the direction $[x_2:x_3]$ even at the origin. Carry it by $[u:v]\mapsto[\lambda_2u:\lambda_3v]$. Cycle the indices for the other two points and exchange $x,y$ for the inverse. The ratio must be supplied, not inferred from zero. No nonzero rational plastic seed needs it.

**Can the tangent itself lose the face?** Yes, at the [double root modulo 23](../plastic/counters.md#which-factor-did-the-counts-see). In the basis $r(10),r'(10),r(3)$ for $r(z)=(1,z,z^2)$, take $w=Ts=(1,u,v)$ near the repeated mode. Then $Tw=(10+u,10u,3v)$, so the face $w\times Tw$ in the dual basis is, up to a common factor,
$$[-7uv:(7+u)v:-u^2].$$
All paths $v=ku^2$ have the same tangent but give different faces $[0:7k:-1]$ after cancellation. The missing coordinate is $[v:u^2]$, with $[1:0]$ giving $[0:1:0]$. A tick sends $(u,v)$ to $(10u,3v)/(10+u)$, hence $k$ to $3(10+u)k/100$, or $3k/10$ over the base point. Infinity stays fixed.

Here even the graph has a singularity. Since $7+u$ is a unit near the origin, the graph locally just records $[v:u^2]$. Its finite chart $v=ku^2$ is smooth, but the other chart $vb=u^2$ ($b=1/k$ on the overlap) is singular at the origin. Blow up that point: the $v$-chart has $b/v=(u/v)^2$, the $b$-chart exchanges $v,b$, and the $u$-chart has $(v/u)(b/u)=1$. All three are smooth. This is a local resolution over $\mathbb F_{23}$, not a lift to integers modulo $23^2$.

Replay both bracketings, the switch, the inverse, every transverse direction [modulo 59](../plastic/volumes.md#which-volumes-occur) and every limiting face at the double root modulo 23: `cargo test --locked --offline --features experimental --example atlas hankel_face`.

**What if the meter squares every reading? (Proved.)** For $s_{t+3}=s_{t+1}+s_t$ put $y_t=s_t^2$. Reading every *other* tick of $s$ would give just the three squared roots, with law $A=X^3-2X^2+X-1$. Squaring instead gives those roots **and** the three pairwise products, the reciprocal roots with law $B=X^3+X^2-1$. Thus $AB$ kills $y$. Neither cubic suffices for any nonzero rational seed:
$$\det[y_{i+j}]_{i,j<6}=8\det[s_{i+j}]_{i,j<3}^{\,4}.$$
Indeed, in $s_t=\sum c_i\lambda_i^t$ the six amplitudes are $c_i^2$ and $2c_ic_j$ for $i<j$, with product $8(\prod c_i)^4$. The squared Vandermonde is $(-23)^4$: each cubic has discriminant $-23$ and their resultant has magnitude 23 by $B-A=X(3X-1)$. Apply the Hankel factorization above. A unit volume becomes 8. This is a lower bound on **linear** model order, not six independent inputs.

The six coordinates are the entries on and above the diagonal of $vv^\top$ for $v=(a,b,c)^\top$ the seed. These matrices form a three-dimensional cone of rank at most one; the unit seeds give a projective plane ($v$ and $-v$ agree), not a six-sphere. The first three readings give the diagonal. The next three are $(a+b)^2,(b+c)^2,(a+b+c)^2$, giving $2ab,2bc,2ac$ by subtraction. Any nonzero column fixes the seed up to sign after division by the square root of its diagonal entry. Zero is unique. Five consecutive readings can miss the difference between $(1,0,1)$ and $(1,0,-1)$; the sixth gives 4 versus 0.

**Wait longer and five suffice.** At ticks $0,1,2,5,9$ the unsquared rows are the three coordinate rows, $(1,1,1)$ and $(2,4,3)$. Any three span: the last row has distinct nonzero entries. For two seeds giving the same squares each row kills either their difference or their sum, so three rows kill the same one. Four fixed linear readings squared can never suffice: partition the rows into pairs, take a nonzero kernel vector for each pair, and their sum and difference agree after squaring but are not equal up to sign. [Exact replay](../../../examples/frame_rulers/squares.rs): `cargo test --locked --offline --features experimental --example frame_rulers squares::`.

**One wrong square costs two more readings.** Add ticks 11 and 17,
with rows $(4,7,5)$ and $(21,37,28)$. Again any three span (all 35
determinants are nonzero in the replay). Thus two seeds unrelated by
sign agree at most four times. Any five surviving readings recover the
seed after two known erasures. With one arbitrary substitution, look
for six agreements: two such candidates would agree in at least five
places. To find one, omit each possible bad position in turn, try the
four signs up to overall reversal on the first three remaining square
roots, solve the three linear equations and check the other three squares.
Skip impossible square roots. This works over the reals; the integer
replay uses exact determinants even when a true reading vanishes.
Timing matters: replacing 17 with 13 fails because the row at 13
is the row at zero plus three times the row at nine. Take a nonzero
vector killed by those three rows and another killed by any two of
the other four. Their sum and difference agree on five squares.

Seven is minimal among **fixed** squared linear readings. For any
six, take the ambiguous pair above for the first four rows. Report
the fifth value from one seed
and the sixth from the other: either could explain the result with at
most one wrong square. For the first six scheduled ticks, $(1,-1,\pm1)$
give $(1,1,1,1)$ followed by $(1,4)$ or $(25,64)$. The report ending
in $(1,64)$ cannot distinguish them.

**How early can the correction finish?** For one square per chosen
tick, fixed in advance, the seven-reading example above need not wait
until 17. These are the earliest possible deadlines, counting from zero:

| Readings | Last tick | One schedule | Schedules by this deadline |
| ---: | ---: | --- | ---: |
| 7 | 12 | Every even tick from 0 through 12 | 4 |
| 8 | 10 | 0 through 6, then 10 | 2 |
| 9 | 9 | 0 through 6, then 8 and 9 | 2 |

Here is the finite certificate. Two inequivalent seeds agree precisely
on rows in the union of the two planes perpendicular to their sum and
difference. Conversely any two planes through zero work: take the sum
and difference of their nonzero normals as seeds. So correction fails
exactly when two planes cover all but at most two scheduled rows:
splice the disagreements as above. It suffices to try planes spanned by
two rows. A plane containing only one row direction can be replaced by
one through it and another direction, and the coordinate rows are available.
The replay takes all pairs from ticks 0 through 12 and checks every
subset of each indicated size through its deadline. Every passing
subset uses the last tick.

Even reading **every** tick through 8 cannot help. The seeds
$(1,-1,0)$ and $(-1,-1,2)$ disagree only at ticks 2 and 3, giving
$(0,0)$ versus $(4,4)$ there. A report of $(0,4)$ fits both with one
error. Thus nine readings buy the shortest wait; the eighth alone
buys two ticks over the cheapest schedule.

**What can an outside reference buy instead?** Use the same seven even ticks $0,2,\ldots,12$, now without faults. Add a constant real amplitude $h$ **before** squaring: keep each $(s_t+h)^2$, not their sum. The cross term $2hs_t$ carries the sign relative to the reference. Adding its power $h^2$ afterwards would leave opposite histories indistinguishable.

| Allowed inputs | Shortest sufficient prefix | What survives |
| --- | ---: | --- |
| Turning plane only, $h=0$ | 3 | History up to sign |
| Full plastic triple, $h=0$ | 5 | History up to sign |
| Full triple and unknown $h$ | 7 | Both up to simultaneous negation |
| Full triple and known $h\ne0$ | 6 | Signed history |

These are exact real readings. Recovering the seed gives every skipped odd tick by the recurrence. In the third row a known positive sign of $h$ selects one answer but still costs seven. Knowing just its nonzero magnitude buys six but leaves the common sign open.

For the first three rows this is [real phase retrieval](https://math.umd.edu/~rvbalan/PAPERS/MyPapers/AbsValFrame_ACHAarticle.pdf). In dimension $d$, if any $d$ of $2d-1$ rows span, the sum-or-difference argument above works. With $2d-2$, split into two groups of $d-1$ and combine their null vectors as above. Here is why the **same clock** supplies the required rows:

* On the turning plane $s_t=\Re(z\beta^t)$, with $\beta$ the upper plastic root. No two of the first three even probes are parallel because [the turn never closes](../../research/cameras/cubic-meanings.md#a-three-coordinate-arithmetic-transformation).
* For the full triple the even rows are $(1,0,0),(0,0,1),(0,1,1),(1,2,1),(2,3,2),(3,5,4),(5,9,7)$. Every three span. Append a 1 for $h$ and every four span: subtract one of the four from the others and take the three-row determinant. The [square replay](../../../examples/frame_rulers/squares.rs) checks all 35 choices of each kind.

With $h$ fixed and nonzero, two candidates matching six squares must have either three equal signed samples, determining the triple, or four opposite ones, forcing $h=-h$. This attains the [real affine bound](https://arxiv.org/abs/1608.06117). For the two shorter prefixes choose a state $u$ with offset 1 whose first three signed readings vanish. With five readings take a nonzero $v$ with offset zero annihilated by the last two rows. With six choose $v$ with offset 1 annihilated by the last three. The three-row determinants guarantee both solves. Then $u\pm\epsilon v$ give identical squares, with both offsets positive for $0<\epsilon<1$. Only the five-reading collision keeps the offset fixed; scaling it covers any known $h\ne0$.

Timing still matters. At **consecutive** ticks zero through six with $h=1$, both the zero seed and $(0,0,-2)$ give seven ones.

**Which Zorn reading needs that sign?** The face $Ts\times T^2s$ survives $s\mapsto-s$. The two bracket products above, $F(s)E_-$ and $F(s)E_+$, both reverse. So five unshifted squares determine the face but cannot orient a nonzero volume. A known nonzero reference and six squares determine both products. On the turning plane $F=0$ and both vanish. An unknown second plastic history added to the first cannot serve as the fixed reference: their sum is itself a plastic history, even before squaring.

**Can one grid handle arbitrarily many errors?** Yes. Read at any
distinct ticks $t+14n$, $n\ge0$. For $e$ substitutions and $r$ known
erasures the optimal fixed count is $5+2e+r$. This is about exact
recovery up to sign, not numerical stability or the shortest wait.

Let $D$ be the determinant of the three **unsquared** meter rows at
grid indices $i<j<k$. With $v_2$ counting factors of two,
$$v_2(D)=5+v_2\big((j-i)(k-i)(k-j)\big).$$
Here is why no triple can fail, even across long gaps. The step $T$
has determinant one, so translating all rows by $t$ does not matter.
From $T^3=T+I$ get $T^7=I+2S$ with $S=T+T^2$, hence
$T^{14}=I+4A$ with $A=S+S^2\equiv T^2\bmod 2$.
Write $u=(1,0,0)$ and $(n)_a=n(n-1)\cdots(n-a+1)$, with $(n)_0=1$.
The row at index $n\in\{i,j,k\}$ is
$$u(I+4A)^n=\sum_{a=0}^{k}(n)_a\,\frac{4^a}{a!}\,uA^a.$$

Expand the determinant, grouping equal sets of three distinct orders
$a<b<c$; repeated orders vanish. Each term is the product of the three
scalar factors $4^m/m!$ for $m=a,b,c$, the determinant of the three
$uA^m$ rows and the determinant of the falling factorials on $i,j,k$.
The last is an alternating integer polynomial, divisible over the
integers by the three differences above and hence by their product.
For orders $0,1,2$ it equals that product. The row determinant then is
odd: modulo two the rows are $u,uT^2,uT^4$, namely
$(1,0,0),(0,0,1),(0,1,1)$. The scalar factors have valuations $0,2,3$
at these orders and at least four thereafter, since
$v_2(m!)=\sum_{h\ge1}\lfloor m/2^h\rfloor<m$ for $m>0$. Only this term
attains the lowest valuation, proving the formula.

Thus any three span, so two inequivalent seeds agree at most four times.
After the erasures, any two fits with at most $e$ errors would agree
at least five times. Conversely, with one fewer reading choose seeds
agreeing on four as above, erase $r$ other readings and take $e$ of
the remaining $2e$ from each. This lower bound applies to any fixed
linear meters followed by squaring.

**Which of the six varies only because part of a sphere is hidden?** Start the plastic clock with the first three coordinates $v$ of a uniform point on $S^{d-1}$, $d\ge3$. This randomizes the start, not the clock. For $d>3$ the visible squared radius $R=|v|^2$ has law $\mathrm{Beta}(3/2,(d-3)/2)$: normalize a standard Gaussian and take the ratio of the first three squares' sum to the total. The two independent sums before division (visible and hidden) are Gamma variables of the same scale. Hence the volume density on the three-ball is
$$\frac{\Gamma(d/2)}{\pi^{3/2}\Gamma((d-3)/2)}(1-R)^{(d-5)/2}.$$
At $d=5$ it is uniform. At $d=7$ each interior point has a three-sphere of hidden choices of radius $\sqrt{1-R}$, collapsing at the rim. The density is **quadratic**, $15(1-R)/(8\pi)$.

For a symmetric three-by-three matrix $A$ write $Y_A=v^\top A v$. Its centered reading is a degree-two spherical harmonic: subtract $(\operatorname{tr}A)|X|^2/d$ from the polynomial on the full vector $X$ to make its Laplacian zero. In polar coordinates this gives spherical eigenvalue $-2d$, hence $-14$ on $S^6$. Sharing an angular eigenvalue does not mean sharing a time rate. By sign symmetry only paired indices survive the fourth moment. A 45-degree rotation gives $\mathbb E X_1^4=3\mathbb E X_1^2X_2^2$; expanding $|X|^4=1$ then gives
$$\operatorname{Cov}(Y_A,Y_B)=\frac{2}{d(d+2)}\left(\operatorname{tr}(AB)-\frac{\operatorname{tr}A\operatorname{tr}B}{d}\right).$$
In Frobenius coordinates the bracket has five eigenvalues 1 on traceless matrices and one $1-3/d$ on the identity. The six plastic readings above change basis with absolute determinant $(\sqrt2)^3$ (subtract the three diagonal readings, then isolate the three mixed terms). Their covariance determinant is therefore $8(1-3/d)[2/(d(d+2))]^6$. At $d=3$ the first three sum to one. From $d=4$ the sixth varying direction is precisely $R$, not a new independent input. Its variance $6(d-3)/(d^2(d+2))$ peaks at $(7+\sqrt{145})/4$ by differentiation. The integer maximum is five, but for a different reason from the [unit-ball volume peak](../../research/recursive/repeated-bands.md#why-five-and-seven-show-up-for-the-unit-ball).

**Does the Leech shell look round to this reader? (Counted.)** Take all 196,560 [shortest vectors](../leech/octad.md#one-coordinate-convention), divide by their length two, and keep the first three Golay coordinates. The six means and every covariance agree exactly with $d=24$. Even $\mathbb E R^j$ agrees through $j=5$. But $32R$ is integral, so the sixth moment cannot agree: the round value $\prod_{i=0}^5(3+2i)/(24+2i)$ has a factor 17 in its reduced denominator, absent from $196560\cdot32^6$. This agreement of measurements is not an isometric embedding of a growing clock. Rescaling changes the shortest length but not the [three-arm stretch limit](../ladder/star.md) of two.

**Can these six coordinates rotate like a triple and its dual?** No. The six root magnitudes are $\rho^2,\rho^{-1},\rho^{-1},\rho^{-1},\sqrt\rho,\sqrt\rho$. No two multiply to one, even allowing repeats. An invariant bilinear form pairs eigenvectors only when their eigenvalues multiply to one, so on this six-dimensional linear model every such form vanishes. By contrast a triple moving by $T$ and a covector moving by $T^{-\top}$ preserve their pairing.

For a nonzero rational seed, a fixed linear meter on a linear clock preserving a **nonsingular** quadratic form needs at least **twelve** coordinates to emit these squares. Its characteristic polynomial must contain $AB$ by the order-six result, and also all six inverse roots because the form conjugates the clock to its inverse transpose. Twelve suffice: move the six-reading window by its companion $C$ and a second six by $C^{-\top}$, preserving their pairing. This bound does not apply to the original nonlinear meter on three coordinates.

For a noisy scalar tape without a named law, [certify only a lower bound on its order](../sensing/fits.md#how-many-coordinates-must-one-channel-carry). That decision does not require the plastic invariant above.

### Does a unit change require another direction?

The Hankel test bounds scalar recurrence order. A different question makes sense for **exact returns of one marked inversion**. In the [null chart](../salem/port.md#can-a-second-probe-still-miss-which-arm-moved), start at $(0,0,1)$ and repeat
$$
(p,u,v)\longmapsto(Mp+bv,\ v,\ u+(b,Mp)+|b|^2v/2)
$$
with $M$ orthogonal on a positive space. Read only $u_1=1,u_2,\ldots$. Substituting $p_n=\sum_{i=1}^n u_i M^{n-i}b$ into the last coordinate gives, for $H=\sum_{n\ge0}u_{n+1}z^n$,
$$
H^{-1}=1-z^2-z(w_0/2+w_1z+w_2z^2+\cdots),\qquad w_j=(b,M^jb).
$$
Thus $u_2$ gives $w_0=2u_2$. Each later $u_{j+2}$ completes one more lag $w_j$, changing it one for one if the past is fixed.

The vectors $b,Mb,\ldots,M^jb$ have Gram entries $w_{|a-c|}$. Start with perpendicular square $p_0=w_0$. Until dependence, project the two endpoints off the intervening vectors. By reversal both residuals have square $p_{j-1}$. Write $\epsilon_j$ for their inner product. Projecting the last residual off the first leaves
$$
p_j=p_{j-1}-\epsilon_j^2/p_{j-1}=D_{j+1}/D_j,
$$
where $D_k$ is the Gram determinant of the first $k$ vectors, $D_0=1$. The ratio follows by multiplying successive perpendicular squares. [`rank::cusp_pivots`](../../../src/experimental/rank/cusp.rs) uses this Durbin–Levinson recursion with integer coefficients: scale the residual by $D_{j-1}$, subtract $\epsilon_j/p_{j-1}$ times its reversal, then rescale to $D_j$. These are cofactor rows, so division by the previous determinant is exact. Overflow refuses the reading.

- $|\epsilon_j|<p_{j-1}$ adds one direction. **Zero inner product gives the largest new square**, not closure.
- Equality closes the span: the shift now maps it into itself. The dependence must hold at every later shift. An initial zero square likewise requires every lag to vanish.
- A larger magnitude, a negative initial square or a broken dependence contradicts this model. More positive dimensions cannot help.

For example, after $1,1$ a third reading of $2,3,4,5$ respectively gives square $2,3/2,0$ or a contradiction. These tests suffice over the reals: realize the Gram vectors and extend the shift between the two equal-Gram sublists to an orthogonal map. They see only the cyclic span of $b$, not any unused rotation, integer lattice or particular word.

**Which next reading fits? (Proved.)** The next reading enters only $w_j$, and $\epsilon_j$ is $w_j$ minus terms fixed by the past, so they move one for one. Before closure the reading may lie anywhere within $p_{j-1}$ of the value giving $\epsilon_j=0$: inside adds a direction and either end closes the span. After closure the dependence fixes that value alone, integral or not. [`rank::cusp_next`](../../../src/experimental/rank/cusp.rs) returns the limits as reduced fractions with the integers they contain, from the same pass. After $1,2,6$ the fourth reading lies in $[25/2,20]$. After $1,4,19,81$ the span is closed and the fifth must be $695/2$, so no integer continues it. After the common $A_{24}$ prefix $1,1,2,\ldots,144$ below, the thirteenth lies in $[231,235]$, which holds both 233 and 234.

The square a reading $x$ adds is the product of its distances to both limits $\ell<h$ over half their gap: with $c$ the midpoint, $\epsilon_j=x-c$ and $p_{j-1}=(h-\ell)/2$, so $p_j=(p_{j-1}^2-\epsilon_j^2)/p_{j-1}=2(x-\ell)(h-x)/(h-\ell)$. That square is the Gram determinant's growth factor, largest at the midpoint and zero at either limit, and it is also the half-width left for the reading after. After $1,2,6$ a fourth reading of 16 adds $2\cdot\frac72\cdot4\big/\frac{15}2=\frac{56}{15}$. The square does not see the sign of $\epsilon_j$; readings mirrored about the midpoint add the same amount.

**How much room remains for several returns?** After $1,1$ the next
reading ranges from 0 to 4. At integer choices $0,1,2,3,4$ the widths
for the reading after that are $0,3,4,3,0$. The endpoints each force
one integer, not none: the five slices contain $1+4+5+4+1=15$ integer
pairs. The **area** of all real pairs is instead $32/3$.

Allow enough unused dimensions for $n$ more independent directions.
From any open prefix of half-width $p$, write the next reading as
$x=c+pr$, $-1\le r\le1$. Its slice has new half-width $p(1-r^2)$.
The next centre can change with $r$, but this only translates the
next interval. Integrating slices inductively, with $dx=p\,dr$, gives
the ordinary volume in the $n$ future reading coordinates:

$$V_n(p)=C_n p^n,\qquad C_0=1,\qquad
\frac{C_n}{C_{n-1}}=\int_{-1}^1(1-r^2)^{n-1}\,dr.$$

Every interior choice keeps the Gram matrix full rank and the shift
realizable as above. A first endpoint forces all subsequent readings,
so including it does not affect the integral. A compatible prefix
already closed has a single real future, of zero volume for $n>0$;
an incompatible prefix has **no** future.

The first three volumes are $2p$, $8p^2/3$ and $128p^3/45$.
After $1,2,6$ the half-width is $15/4$, leaving area $75/2$.
These measure room in the readings, not the Gram determinant, a
count of integer histories or the probability of a continuation.

**Checked.** The [contact replay](../../../examples/salem_exchange/holes.rs) applies the common inversion first, then every contact once. Both late unit changes below still add a direction.

| Diagram and cycle order | Reading | Lag | New square | Rank at closure | Last positive determinant |
|---|---:|---:|---:|---:|---:|
| $A_{24}$, 11 | $u_{13}=234$ | 11 | $3/2$ | 24 | 25 |
| $A_{24}$, 12 | $u_{13}=233$ | 11 | 2 | 24 | 25 |
| $A_{24}$, 10 | $u_{12}=145$ | 10 | $3/2$ | 20 | 3125 |
| $A_{15}+D_9$, 1 | $u_9=1950$ | 7 | $21/10$ | 22 | 508 |
| $2A_{12}$, 2 and 2 | $u_9=1949$ | 7 | $5/2$ | 12 | 53248 |

Replay `cargo test --features experimental --example salem_exchange holes` and `cargo test --features experimental --lib rank::cusp`.

### Where does the native square pattern break?

Read slot eight after each descending [reflection word](../../../src/experimental/reflections.rs) of rank $9+m$ on the affine mark $(2,4,6,5,4,3,2,1,0,\ldots,0;3)$ with the branch last. This is minus the pairing with the mark, which pairs only with node eight. At the first reading below that of a longer arm, the new square is **$(3m+1)/(2m)$ for $1\le m\le6$**, then **$16/7$**, not $11/7$. The visible ranks are $8,8,8,10,8,10,14$.

**Why the unit shortfall persists.** Write $x_0,\ldots,x_s$ for the chain, $s=7+m$, and $a$ for the leaf at node two. The leaf moves first: $a'=x_2-a$. Each chain reflection uses the old left and new right neighbor. Telescoping from the tip gives
$$
x_i'=x_{i-1}-x_s+\mathbf1_{i\le2}a',\qquad x_{-1}=0.
$$
The tip stays zero up to time $m-1$, then receives the initial $x_7=1$. Until that subtraction takes effect, $u_{t+1}=x_7(t)$. For a longer arm ($m\ge8$) this gives $1,2,3,4,5,6$ directly from the mark, then $x_2(1)=4+3=7$ and $x_2(2)=(2+3)+(7-3)=9$. Each shorter arm first loses one at tick $m+1$.

**Why the square changes.** The longer series starts like $(1-z)^{-2}$ with one extra at degree seven, so its inverse starts $(1-z)^2-z^7$ through that degree. Losing one at tick $m+1$ adds one to the inverse at degree $m$. For $m=1$ this gives initial square two. For $2\le m\le6$ the first $m$ vectors therefore have Gram diagonal four and neighbors $-2$, with a further $-1$ between the endpoints (also when they are neighbors).

Before that extra $-1$, realize the chain by $\sqrt2(e_i-e_{i+1})$, $0\le i<m$. Removing the middle span replaces the internal coordinates $1,\ldots,m-1$ by their average. Each endpoint residual has square $2m/(m-1)$ and their inner product is $-2/(m-1)$. Only the inner product drops by one. Substituting in the pivot formula gives the stated fraction. At $m=7$ the inverse terms at degree seven cancel instead: lag six is zero, the chain is unmodified, and the new square is $14/6-(-2/6)^2/(14/6)=16/7$. The missing unit still distinguishes the arms; it does not close the span.

### Can I time the arm without clearing it?

Yes, if you know which edge to read. Keep the descending word above, $m\ge1$ (at rank nine, slot eight is the branch). At the start of lap $t$ read the launch $L_t=x_7(t)-x_8(t)$. Keep that same $x_7(t)$ for the reply $R_t=x_7(t)-x_8(t+1)$. Using the old eight twice would report zero delay on every arm.

$$R_{t+m}=L_t,\qquad x_8(t)=\sum_{j=0}^{m-1}R_{t+j}.$$

Put a zero just beyond the tip. Subtract neighbouring updates above: the $m$ differences $y_i=x_i-x_{i+1}$ starting at slot eight shift one place toward the tip. The last, $x_s(t)$, leaves as $R_t$. Their sum is slot eight. Their sum of squares $E=\sum y_i^2$ changes by **$L_t^2-R_t^2$**. This counts what enters and leaves the arm, not the work of overwriting a site. The shift survives arbitrary writes at seven before each lap. It is not the [two-colour hub impulse](../ladder/observation.md#what-gets-back-to-the-center).

**Listening only to the two differences**, reject a candidate $m$ on the first failed delay equation. With unrestricted drive and initial arm, its first $m$ replies can be arbitrary. For $p<q$ still possible, the first forced split is reply $q+j$ where $j$ is the first index with $L_j\ne L_{j+q-p}$. With all differences initially one and unit launches, every length replies one forever.

**If you can set the launch**, write $x_7\gets x_8+L_t$ locally before each lap. This spends a local read and overwrite and changes the orbit. Fix the launches and export times in advance. Export only slot eight, at most once per lap. For $1\le m\le B$, after $B$ laps all old arm data have left. Constant ones give $x_8(B)=m$ in one exact word. For parity alone, launch one followed by zeros. The **last** odd reading through lap $B$ is at $m$; old data can spoil the first. No earlier deadline works for $B>1$: on the longest arm the unread initial differences can fit any slot-eight prefix before $B$.

**Eight lengths. Is a third symbol worth buying?** Set $S_0=0$ and $L_t=S_{t+1}-S_t$ modulo the meter size, using $0,\pm1$ for the actual launches. After the old data leave, $x_8(t)=S_t-S_{t-m}$ modulo that size. Subtract each reading from the scheduled $S_t$. Find the resulting word in the schedule: its start index is $8-m$.

| Schedule $S$ from index zero | Export laps | $\sum L_t^2$ |
|---|---|---:|
| `00010111000` | 8, 9, 10 in bits | 4 |
| `0011221022` | 8, 9 in trits | 5 |

The eight triples or pairs starting at indices zero through seven are distinct. Neither meter can use fewer reads. With that budget neither can start earlier: length eight alone could then give either first bit or all three first trits, leaving at most six records for the other seven lengths. At these deadlines the launch costs are minimal too. Four binary triples start with unequal symbols. At most three ternary pairs have equal symbols. Each change costs at least one. The single pulse still wins on launch cost and time if eight exports are cheap. Replay `cargo test --locked --offline --features experimental --lib native_arm` on every binary preload.

### Would you spend a pulse to turn a bit over?

With eight possible lengths, ask **which half** at lap eight, then **which quarter** with just one more bit. A pulse five laps before the first reading gives one for the upper half. The next fixed reading must wait **seven** laps. Spend a second pulse on the last lap instead of flipping the bit at the receiver. You learn exactly as much at eight, but now **two** more laps suffice.

[`reflections::arm_launches`](../../../src/experimental/reflections.rs) programs the parity of slot eight. Give it the answers $f(1),\ldots,f(B)$ you want for the possible lengths, not the reading you got. Put $f(0)=0$. Since the last $m$ launches add to the reading, the launch $j$ laps back must have parity $f(j)\oplus f(j-1)$. Each change costs one unit of squared launch, exactly. To ask $g$ after $0\le d\le B$ more laps, program its first $d$ changes in reverse order. The older launches still fit precisely when

$$g(d+j)=g(d)\oplus f(j),\qquad 1\le j\le B-d.$$

In other words, every old jump moves right by $d$ and only the first $d$ positions are writable. No reset or knowledge of the preload is needed. The call returns the new launch masks or `None` if the schedule cannot deliver that table.

For $B=4q$, the second bit must jump at $q+1$ and $3q+1$ to split both halves. A lone jump at $2q+1$ can reach the latter only after $q$ laps, too soon to write the former. So a fixed date needs $3q+1$ laps to write both. Let the first answer choose the date instead. Launch once immediately. Read the upper half after $q$ laps: the old jump splits it and the new pulse flips every bit there. Read the lower half after $q+1$ laps: the new jump now splits it.

**Inverting the first answer on the arm** starts jumps at $1,2q+1$. Both land exactly after $q$ laps, the first possible date. If nobody asks for quarters, the extra pulse was wasted.

For eight lengths, invert the quarter bit on the arm too. Its jumps at $1,3,7$ must supply jumps at $2,4,6,8$ to split every pair. Wait five laps: $1,3$ supply $6,8$ and two fresh pulses supply $2,4$. Earlier fixed dates fail: a wait of one misses $6$, a wait of three misses $8$, and even waits leave the old jumps odd. Five pulses buy three successive choices at laps **8, 10, 15**. If only the final address matters, the single-arm binary schedule above wins at lap ten.

**All three choices at eight?** Pack one bit per independently driven copy of the same length. Label $i=m-1$ by the reflected Gray code $i\oplus(i\gg1)$. Incrementing $i$ flips a suffix in binary, hence only the top bit of that suffix in Gray. Seven boundaries require at least seven pulses; Gray uses exactly seven, ordinary binary eleven. More generally the first $r$ high bits on $2^k$ lengths cost $2^r-1$ pulses for $2^r$ equal groups. Read them by running XOR from the top. Ordinary bits need no decoding, and one bad high bit there cannot spoil every lower bit. Each extra arm still costs a local read and write per lap. Replay `native_arm_delay_survives_unknown_preloads`.

**Composing lengths without a drive.** From the original mark write $H_m=\sum_{t\ge0}x_8(t+1)z^t$. The arm starts empty, so $(1-z)H_m=(1-z^m)\sum L_t z^t$. Inside the old rank-nine part, the update is its own descending word plus $x_8(t+1)$ at sites zero through seven. That word fixes the mark. Thus by linearity $\sum x_7(t)z^t=1/(1-z)+zK H_m$ for the same response $K$ at every length. Subtract $zH_m$ to obtain the launch series. Eliminating it against the infinite arm (no reply) gives
$$J_m=\frac{1/H_m-1/H_\infty}{(1-z)^2}=\frac{z^m}{1-z^m}.$$
So to concatenate two arms, multiply their $J/(1+J)$, not their returns. It is the same delay the two local differences read directly.

## The doubled state and reader

**A fixed linear functional can reveal a missing coordinate.** Let $f(x,y,z)=y$.
The states $(x,y,0)$ and $(x,y,1)$ give the same measurement $y$.
After [one plastic step](steps.md#did-the-reader-take-the-same-step)
$T(x,y,z)=(y,z,x+y)$, the same $f$ returns $0$ and $1$.
Transport the functional instead and $f\circ T^{-1}$ reads the first
coordinate of the new state. Both measurements are still $y$.

**What does transport preserve?** For any invertible $T$, the step
$(v,f)\mapsto(Tv,f\circ T^{-1})$ preserves the measurement because
$(f\circ T^{-1})(Tv)=f(v)$. On the doubled space $V\oplus V^*$ the
same cancellation in each term gives the **invariant bilinear form**
$$B((v,f),(w,g))=f(w)+g(v).$$
Its quadratic form is $2f(v)$, of signature $(n,n)$ for $\dim V=n$
over the reals. This gives a split-signature realization of every
invertible linear step ([Doran, Hestenes, Sommen and Van Acker 1993](https://davidhestenes.net/geocalc/pdf/LGasSG.pdf)).

**Why six dimensions for plastic?** In a linear embedding that makes
the step an isometry, the fixed metric restricts to an invariant form
on the original three dimensions. [That form must vanish](#which-clock-steps-are-versors).
The image therefore lies in its own orthogonal complement, so a
nondegenerate ambient metric needs at least six dimensions. The dual
coordinates supply no extra measurements. [Versor witness](../../../examples/frame_rulers/symmetry.rs)

### When does a mixed product need a second six?

**Multiply in six. Carry twelve if the whole moving register must
sit inside a fixed nondegenerate metric.** Changing the order of the
[six coefficients](../../atlas/frame.md#framereg--a-six-slot-register-for-two-rulers)
cannot close that gap. The plastic step acts on two cubic rows.
Even across rows no two eigenvalues multiply to one, so the same
pullback argument makes all six directions mutually orthogonal and
null. Projection onto either definite part must be injective: both
signs need at least six dimensions. Neither positive $E_8$ nor the
$(4,1)$ vector space of 3D conformal GA works. This does not forbid
using a conformal chart for a point read from the register.

For fixed $Y$, `SixRegister::checked_pairing` applies a linear functional
to $X$. Its measurement is the constant coefficient $c(XY)=X^\top JY$,
where $J$ swaps the last two slots of each row.
For either unit $u=\varphi,\rho$ advance $X$ and **undo** on $Y$.
This keeps the entire product. The quadratic form $2c(XY)$ is six
hyperbolic planes over the integers: use $X,JY$ as the two halves.
The steps have determinant one together and compose in
$\mathrm{SO}(6,6;\mathbb Z)$ for this split form. Embedding $X$ as
$(X,0)$ attains the bound; choosing what to measure is a separate decision.

**Cross to two copies of $E_8$ with opposite signs.** Use the
[Cartan matrix $A$ and Coxeter lap $C$](../ladder/star.md#unity-reads-the-lattice-determinant).
The graphs $(a,a)$ and $(b,Cb)$ are null since the lap is an isometry.
Both $I-C$ and $A$ have determinant one. Put $D=A(I-C)$.
For a split pair $a,w$ of length eight (append two spare pairs to
$X,JY$), use

$$
b=D^{-1}w,\qquad (x,y)=(a+b,a+Cb),\qquad
x^\top Ax-y^\top Ay=2a^\top w.
$$

Recover $w=A(x-y)$, then $a=x-D^{-1}w$. Leave the spare pairs
fixed. This preserves the **difference**, not each length or the two
root systems. Replacing $C$ by $-I$ would restrict $x-y$ to even
coordinates and miss $2^8-1$ of the $2^8$ parity classes.

**If only the product matters, cancel the moves first.** On any
number of factors moved by $\varphi^{m_i}\rho^{n_i}$, the product
passes unchanged for all inputs exactly when both exponent sums
vanish. Necessity follows by taking all ones: the quadratic and
cubic fields intersect only in the rationals, and a rational unit
here must be $\pm1$. For $M=$ `i64::MAX`, move $(M,1,1)$ to
$(M\varphi^2,\varphi\rho,\varphi^{-3}\rho^{-1})$. Each fits,
but the first two multiply to $M(1+2\varphi)\rho$, which does not.
Multiply the last two first to recover $M$. This shortcut does not
deliver intermediate factors or certify that a requested path fits.

[Replay both crossings](../../../examples/frame_rulers/symmetry.rs):
`cargo test --locked --offline --features experimental --example frame_rulers mixed_lift`.

## A positive ruler for a scheduled drive

For the [charge laws](steps.md#one-step-its-reverse-and-its-stride) and their [alternating pair](steps.md#chain-two-laws-on-one-clock), fix the tick phase.

Can a stretch on each tick give a rotation over a pair of ticks? **Yes, but the schedule and the phase matter.** A positive quadratic ruler is a squared length $Q(x)=x^\top Gx$ with $G$ positive definite. At a pair boundary $U=R_rF_p$ must preserve $Q_0$. This is equivalent to having two repeating raw-tick rulers: set $Q_1(y)=Q_0(F_p^{-1}y)$. Then $Q_1(F_px)=Q_0(x)$ and $Q_0(R_ry)=Q_1(y)$. Conversely those two identities imply $Q_0(Ux)=Q_0(x)$. Neither ruler requires a second port; the caller needs the rolling triple and the known phase.

**Exactly three of the 25 pairs qualify.** A matrix preserves a positive form iff it is diagonalizable over $\mathbb C$ with all eigenvalues on the unit circle: in coordinates making the form Euclidean it is orthogonal; conversely its real rotation blocks and $\pm1$ blocks give such coordinates. Here $\det U=1$ in three dimensions, so an orthogonal representative must have eigenvalue $+1$. But $L_{-p,r}(1)=r-p$, excluding every pair of unequal commands. At $r=p$ the law factors as $(S-1)(S^2+(1-p)S+1)$:

| $p=r$ | What happens at pair boundaries |
|---|---|
| $0,1,2$ | The quadratic is respectively $\Phi_3,\Phi_4,\Phi_6$; the three distinct roots give pair orders $3,4,6$. For order $m$, $Q_0(x)=\sum_{j=0}^{m-1}\lVert U^jx\rVert^2$ is positive and unchanged by cycling the sum. |
| $-1$ | The two roots at $-1$ have only one eigendirection. Indeed $U^2(a,b,c)=(a,b+c-a,c)$: a seed with $c\ne a$ grows despite every root having modulus one. |
| $-2$ | The quadratic is $S^2+3S+1$; one multiplier has magnitude $(3+\sqrt5)/2>1$. |

For **plastic followed by reciprocal plastic** ($p=r=1$), the pair sends $(a,c)$ to $(c,-a)$ and keeps $a+2b+c$. This gives a small positive ruler for each phase:
$$Q_0(a,b,c)=a^2+c^2+(a+2b+c)^2,\qquad Q_1(a,b,c)=(c-a)^2+b^2+(a+b+c)^2.$$
Substitute $F_1(a,b,c)=(b,c,a+b)$ or $R_1(a,b,c)=(b,c,a-c)$ to check the two identities above. The raw states $(0,1,0)\to(1,0,1)\to(0,1,0)$ read **4, 4, 4** with the scheduled rulers, but **4, 6, 4** with $Q_0$ throughout. This is not a fixed metric for [one plastic step](#which-clock-steps-are-versors).

**Being able to switch is not the same as knowing the schedule.** Write $U_q=R_qF_q$. Both $U_0$ and $U_2$ have finite order, yet $U_2U_0(a,b,c)=(b,2a+c,-3a-2c)$ has characteristic polynomial $(S-1)(S^2+3S+1)$. Repeating those four raw commands amplifies a mode rather than returning it. No finite menu of positive rulers can preserve a reading on *every* schedule: their smallest eigenvalues have a common positive lower bound, so a constant reading would bound the ordinary length on this unbounded orbit. [Raw-tick checks](../../../examples/frame_rulers/interval/switch.rs)

## A ruler read from the current state

The kept cubic $F(s)=\det[s,Ts,T^2s]$ still gives a quadratic ruler, but one attached to a state. For a cubic form, $Q_s(d)=F(s+d)+F(s-d)-2F(s)$ cancels the odd terms and equals $d^\top H(s)\,d$ exactly, where the Hessian $H$ is linear in $s$. Because $F(Tx)=F(x)$, $Q_{Ts}(Td)=Q_s(d)$: the ruler moves with the state. Raw example: $s=(1,0,0)$ steps to $Ts=(0,0,1)$, both with $F=-1$, and $H(s)=\left(\begin{smallmatrix}-6&-4&0\\-4&-2&3\\0&3&2\end{smallmatrix}\right)$. The same port $e_0$ reads $Q=-6$ at $s$ but $0$ at $Ts$; the carried perturbation $Te_0$ reads $-6$ again. Equal stored volumes hide different local readings, and comparing two states needs the perturbation carried by the law.

**A positive ruler needs a chosen norm.** Where $F(s)\ne0$, the columns of $K_s=[s,Ts,T^2s]$ form a basis. Write the perturbation as $d=w_0s+w_1Ts+w_2T^2s$. For integer $s,d$, Cramer's rule gives rational coefficients $w=K_s^{-1}d$ with reduced denominators dividing $\lvert F(s)\rvert$. Since $K_{Ts}=TK_s$, advancing both the base state and the perturbation leaves $w$ unchanged. The squared length $\lVert w\rVert^2$ is therefore a positive quadratic ruler that needs no clock log.

At $s=(1,0,0)$ the direction $e_0$ has $w=(1,0,0)$ and squared length 1. At $Ts$ the **same** direction has $w=(-1,0,1)$ and squared length 2; the **carried** direction $Te_0$ still has squared length 1. To make this comparison, specify $d$, read the current triple, and use the known law to compute $Ts,T^2s$. Those computed columns are not fresh observations, and the sum of squares is a choice, not a norm forced by $F$.

**The Hessian ruler is one fixed form in moving coordinates.** With $s\leftrightarrow\gamma$ [in the trace history](#the-hankel-volume), $T^ks\leftrightarrow\rho^k\gamma$, so $d=K_sw$ corresponds to $\gamma x$ with $x=w_0+w_1\rho+w_2\rho^2$. Because $F$ is the discriminant times the field norm, $F(s+td)=F(s)\,N(1+tx)=F(s)(1+te_1+t^2e_2+t^3e_3)$, where the $e_k$ are the symmetric functions of the conjugates of $x$. The centered difference keeps $2e_2=\operatorname{Tr}(x)^2-\operatorname{Tr}(x^2)$, so $Q_s(d)=F(s)\,w^\top Mw$ with $M_{ij}=p_ip_j-p_{i+j}$ and $p_k=\operatorname{Tr}\rho^k$. Hence $F(s)H(s)=\operatorname{adj}(K_s)^\top M\operatorname{adj}(K_s)$, an integer identity that also holds where $F=0$. For plastic the Perrin sums $3,0,2,3,2$ give $M=\left(\begin{smallmatrix}6&0&4\\0&-2&-3\\4&-3&2\end{smallmatrix}\right)$. At $s=(1,0,0)$, $K_s$ swaps the last two coordinates and $F=-1$, so $H(s)$ is $-M$ with those rows and columns swapped. With the same Vandermonde $V$, $M=V(J-I)V^\top$ for $J$ the all-ones matrix. So $\det M=2\,\mathrm{disc}$ and $\det H=F\det M=2\,\mathrm{disc}\cdot F$, which is $-46F$ for plastic. Writing the conjugates of $x$ as $a$ and $u\pm iv$ gives $e_2=2au+u^2+v^2$, of signature (2,1). By Sylvester's law of inertia, $H$ has signature (2,1) where $F>0$ and (1,2) where $F<0$: nondegenerate wherever $F\ne0$, never positive. Plastic's $F$ vanishes on no nonzero integer state, since a nonzero field element has nonzero norm. On the golden cubic $F$ vanishes on the alternating state $(1,-1,1)$ and on the Fibonacci state $(0,1,1)$. There $H$ is singular and the columns cannot express $e_0$. [Local ruler witness](../../../examples/frame_rulers/symmetry.rs)

### When does the cubic reading see a move the quadratic misses?

**A turn and a stretch can cancel to second order, even on integer inputs.** On the [mixed six](../frames.md#keep-the-whole-state-two-commuting-integer-steps), let $N$ be the determinant of multiplication, a degree-six form. At a nonzero base $s$ in the field, probe the line in direction $d$:

$$P(t)=N(s+td)/N(s)=N(1+tx)=1+\sum_{j=1}^6 c_j t^j,\qquad x=d/s.$$

The quotient is for the proof. Measure determinants before dividing; the inverse need not fit the register. Multiplying **both** $s,d$ by the same nonzero factor preserves the whole response, even when a golden tick reverses the sign of both determinants. Moving only the probe asks a new question.

**Compact and open together.** Over the reals the six embeddings give two real entries and two complex pairs. On a fixed nonzero norm level, fix the real signs. The four log magnitudes satisfy one linear constraint; the two angles are free. Thus each component is three open coordinates and two circles. In relative tangent coordinates write $x=(a,b,u+iv,w+ih)$, omitting complex conjugates. The real parts are log rates, the imaginary parts angular rates. Tangency means $c_1=\operatorname{Tr}x=a+b+2u+2w=0$. Expanding the six factors gives

$$2c_2=-\operatorname{Tr}(x^2)=2(v^2+h^2)-(a^2+b^2+2u^2+2w^2).$$

This is the curvature **along the straight probe**, not the change along a path constrained to the level. It has two positive and three negative directions. A zero reading need not mean rest.

Take $s=1$ and $x=-2-2\rho+3\rho^2+2\phi\rho$. The traces of $x,x^2,x^3$ are $0,0,72$, so $c_1=c_2=0$ but $c_3=\operatorname{Tr}(x^3)/3=24$. Negating the direction gives $-24$. Unlike the cubic ruler above, one symmetric pair generally mixes orders. With $D_j=(P(j)-P(-j))/(2j)=c_1+j^2c_3+j^4c_5$, three pairs suffice:

$$24c_3=-13D_1+16D_2-3D_3.$$

**When to change the probe.** Even all six orders cannot label the two golden embeddings. Replacing $\phi$ by $1-\phi$ in $x$ permutes the factors of $P$. For field inputs these are the only possible rivals: the polynomial gives the unordered conjugates, and only the two real embeddings can supply distinct real choices. Indeed an image $A+B\beta+C\beta^2$ at a nonreal plastic root $\beta$ is real only if $B=\rho C$ since $\beta+\bar\beta=-\rho$. With $B,C$ in the golden field this forces both zero.

For the displayed pair, multiply $d$ alone by $\phi\rho$: the two slopes now differ by $20$. In general three fixed slopes with multipliers $\phi,\phi\rho,\phi\rho^2$ separate every such pair. If $x=A+\phi B$ with cubic $A,B$, their differences are $5\operatorname{Tr}_{\rm cubic}(\rho^j B)$ for $j=0,1,2$. The trace matrix has determinant $-23$. For $B=4+9\rho-6\rho^2$ the differences are $0,0,115$. Any two fixed rational linear readings leave a nonzero $B$ in their common kernel on the differences $(2\phi-1)B$; if both candidates are already known, choose just one differing slope.

[Exact replay](../../../examples/six_parts/product.rs): `cargo test --locked --offline --features experimental --example six_parts cubic_probe`.

### When is a second ratio worth reading?

**If the first two slots are equal, skip tick nine.** Suppose a host sees only the second slot divided by the first on the positive plastic clock $T(a,b,c)=(b,c,a+b)$. The unit can change between readings. Can the starting frame have come from another strictly positive frame? If the host can compare $c$ with $a$ directly, do that: the predecessor is $(c-a,a,b)$. Otherwise keep the first ratio $r=b/a$. A read one tick later gives $c/b$, so their product settles the question.

What if the meter only reopens much later? For $r=1$ write the start as $(1,1,z)$. At tick nine the ratio is $(8+4z)/(6+3z)=4/3$ for **every** $z>0$. At ten it is $s=(11+5z)/(8+4z)$. Now $s<4/3$ means a positive predecessor. In fact the maximum number of consecutive positive steps back is

$$\begin{cases}
0 & s\ge 4/3,\\
3 & 21/16<s<4/3,\\
1 & s\le 21/16.
\end{cases}$$

Two is missing. The first four words restored in reverse order are $z-1,2-z,z-1,0$. The initial equality alone rules out four steps, even before paying for another read.

**Choose the date before taking the reading.** Advance $(1,r,1)$ and $(0,0,1)$ by the proposed delay $j$, keeping their first two entries $U,V$. These are computed, not measured. The actual pair is proportional to $Y=U+(z-1)V$, where $z=c/a$. If $D_j=\det(U,V)$ vanishes the ratio cannot depend on $z$. Otherwise compare the new ratio with $U_2/U_1$ (one-based), reversing the comparison for negative $D_j$, since $\det(U,Y)=(z-1)D_j$. For a longer history recover $z=1+\det(U,Y)/\det(Y,V)$ using **any** representative of the new ratio, then step back. This tests compatibility, not whether the clock actually ran that long.

Nine is the first possible blind delay: $D_0=0,D_1=r,D_2=-1-r$ and $D_{j+3}=D_j-D_{j+2}$ give no zero for $1\le j<9$ and $r>0$, then $D_9=r-1$. To see the recurrence, append the third unit column to the two full advanced columns and undo $j$ steps on all three. The determinant stays fixed and $T^{-3}=I-T^{-2}$. Blind dates cannot be consecutive: adjacent ratios give all three proportions there, and $T$ is invertible.

The [replay](../../../examples/frame_rulers/stride.rs) uses the kernel's `determinant_in_place` on integer pairs and experimental `joining::short_next` and `short_prev` for the clock. The host chooses the available dates. The rule assumes exact ratios; near a blind date even distinct readings can round together.
`cargo test --locked --offline --features experimental --example frame_rulers delayed_ratio`

### Can another reader recover the distinction in a different unit?

**One square measured at the source can beat every later ratio of sums.** Keep the first reading $r=1$. Suppose the host promises either $0<z\le1$ or $z\ge2$. At the handoff on tick nine the two closest cases $z=1,2$ give

$$x=(9,12,16),\qquad y=(12,16,21).$$

**Exchange the two ends of each allowed interval**, not just their common first ratio. At nine the intervals run from $(6,8,11)$ excluded to $x$ included, and from $y$ included to $(3,4,5)$ excluded (the limiting direction as $z\to\infty$). Keep slot order and endpoint inclusion. Each end may use its own positive unit. A linear step acts on both ends: intermediate rays are positive combinations and the image uses the same coefficients before rescaling. A ratio $A/B$ of linear forms with positive denominator lies between its endpoint values. A closed measurement band $[l,h]$ trims each interval by two linear cuts $lB\le A\le hB$, possibly to one point or nothing. Do not fill the gap between intervals.

**Fixed meter.** At tick ten, $4/3$ and $21/16$ bound the two answers from inside. Absolute error below $1/96$ suffices: compare with $127/96$. At equality this *same reply* fits both histories forever. Their ratios at ticks nine through eleven all lie in $[21/16,4/3]$. Each later ratio is a weighted mean of two earlier ones by the plastic recurrence. Waiting or resampling cannot guarantee an answer under bounded, possibly correlated errors.

**Choose the meter.** Each positive result $s$ now comes back in
$[s/g,gs]$, $g\ge1$. For positive frames $x,y$, write $m,M$ for the
extremes of $x_i/y_i$. For nonnegative weights $w_i$ not all zero,
the change factor $\sum_i w_i x_i/\sum_i w_i y_i$ is a mean of
$x_i/y_i$ with weights $w_i y_i/\sum_j w_j y_j$. Thus it lies in
$[m,M]$, and single-slot choices attain both ends. A ratio of two
such sums can change by at most $H=M/m$ in the better orientation.
[`ratio_probe`](../../../src/experimental/evidence.rs) finds the two
slots in one pass. Later nonnegative linear steps cannot improve $H$.
The sign condition matters: for $x=(2,3),y=(1,2)$ the signed row
$(3,-1)$ gives a change factor of 3, above the largest slot factor 2.

For exact meter values $s\le t$, the reports can coincide iff
$gs\ge t/g$. With $g=8/7$ and $s=1$, $t=64/49$ touches exactly
at $8/7$. Changing 64 to 63 gives overlap; 65 separates.
Only contrast **strictly greater** than $g^2$ guarantees separation
from this error bound alone.

Allow a ratio of two nonzero homogeneous polynomials of degree $d$ with nonnegative coefficients. Each product changes by a factor in $[m^d,M^d]$, and sums stay inside. The best contrast is **exactly** $H^d$: raise the selected ratio to that power. If $H^d\le g^2$, even an adaptive reader using at most that degree can receive a common answer at every request. Otherwise that single probe separates the two frames.

Here $H=64/63$. The last slot divided by the first decreases with $z$, so separating the boundary pair separates the promised ranges too. At $g=65/64$, degree one fails and degree two succeeds. This buys a product **before** measurement with the same relative precision. Squaring a noisy reply, or multiplying two such replies, gives no such guarantee. If an exact signed comparison is available, just test $3c-4b<0$ on the tick-nine slots. The host sets the menu and the error bound.

[Replay](../../../examples/frame_rulers/stride.rs): `cargo test --locked --offline --features experimental --example frame_rulers ratio`.

### How much precision does the spiral cost?

**Change the live frame before reading it.** At tick nine the meter
still says $4/3$ for every opening $(1,1,z)$, $z>0$. Keep that whole
family. All of it admits the [positive difference](#can-the-ruler-tell-when-to-shrink-itself):

$$
(6+3z,8+4z,11+5z) \xrightarrow{T-I=T^{-4}} (2+z,3+z,3+2z).
$$

Now the same meter reads $1+1/(2+z)$. Subtract one, invert and
subtract two to recover the missing $z$. At $z=1,2$ the gap is
$1/12$: absolute error below $1/24$ suffices, four times the allowance
at tick ten. Waiting one tick is simpler if its precision suffices.
The source must allow signed subtraction, not just ratios of
nonnegative sums. The difference changes the clock. Undo it by four ticks.
No calculation on the stored $4/3$ can take its place.

**Golden stretch, plastic step.** In ordinary slot lengths $T^\top T$
has block $\left(\begin{smallmatrix}1&1\\1&2\end{smallmatrix}\right)$
and a final one. The most stretched direction $(1,\varphi,0)$ gains
$\varphi$ in one step. It is not a repeating direction: $T$ sends it
out of that plane. The eigenvalues instead solve $X^3-X-1=0$.
No arithmetic in the rational cubic field alone supplies $\varphi$:
two does not divide three.

**What did the meter miss?** Let $\beta$ be the upper plastic root,
$q=\beta/\rho$. Divide the two [mode coordinates](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole)
to plot a positive triple up to scale:

$$
w=\frac{a+\beta^2 b+\beta c}{a+\rho^2 b+\rho c}.
$$

Its weights on the triangle $(1,q^2,q)$ are $(a,\rho^2 b,\rho c)$
normalized to sum one. The vertices are not collinear: the ratio
$(q^2-1)/(q-1)=1+q$ is nonreal. Interior points therefore recover
exactly the positive rays, not the common length. A tick multiplies
$w$ by $q$, turning and shrinking by $\rho^{-3/2}$. The difference
multiplies by $q^{-4}$, expanding distances by $\rho^6$. This is a
[loxodromic action](../../research/phase/spiral.md#the-step-and-the-ring)
in the chart, not a rank change. Multiplication by the unit
$\rho^{-4}$ takes any ideal of $\mathbb Z[\rho]$ onto itself.

A known $j$-tick advance has a positive inverse exactly inside the
triangle multiplied by $q^j$. Even $(1,1,1)$ has no strictly positive
one-step predecessor. And if the move itself is unknown, $(1,1,1)$
by sum and $(5,7,9)$ by difference coincide at $(2,2,3)$: even the
full new frame cannot distinguish those starts.

**What can the best ratio still see?** For two positive starts at
chart distance $d$, let $H_j$ be `ratio_probe`'s contrast after $j$
ordinary ticks. Write $D,h$ for the diameter and least altitude of
the triangle, and $m=1/[2(1+\rho+\rho^2)]$. For every $j\ge5$,

$$
\frac{4d}{D}\rho^{-3j/2}\ \le\ \log H_j\
\le\ \frac{2d}{mh}\rho^{-3j/2}.
$$

Indeed $T^5$ has only ones and twos, so every normalized weight is
at least $m$. For the two weight triples let $t$ be their total
variation distance. With three entries this is the largest absolute
change in one weight. A weight changes by distance normal to its
opposite side divided by altitude. Conversely moving mass $t$ between
vertices moves the point by at most $Dt$. Thus $ht\le d|q|^j\le Dt$.
Normalization leaves $H_j$ unchanged. The range of log weight ratios
is at most $2t/m$ by the mean value theorem. Group the increasing
weights against the rest: their sum goes from $u$ to $u+t$. The
change of $\log(u/(1-u))$ cannot exceed that range and is at least
$4t$ by differentiation. Equal rays give zero throughout.

For a fixed distinct pair the required precision therefore grows by
$\tfrac32\log_2\rho$ bits per tick up to a bounded remainder. That
is for a selectable pair of slots, not the fixed meter blind at nine.

### Can a midpoint be another whole address?

**Two distinct rational rays require rank two to carry their chart
midpoint.** This holds both for the triangle and the mixed
[six-slot register](../../atlas/frame.md#framereg--a-six-slot-register-for-two-rulers).
Use the basis column $B=(1,\rho^2,\rho)^\top$ in clock order or
$B=(1,\rho,\rho^2,\varphi,\varphi\rho,\varphi\rho^2)^\top$ in register
order. The latter is two cubic rows joined by $\varphi^2=1+\varphi$,
not the six entries of a symmetric square of one triple.
For example $(\varphi\rho)^2=\rho^2+\varphi\rho^2$.

Normalize a column $x$ by $Y(x)=B^\top x>0$. A midpoint lifts along
$x/Y(x)+y/Y(y)$, not generally along $x+y$. A rational lift would
have rational coefficients on $x,y$ (solve any nonsingular two-row
minor). Their ratio $Y(y)/Y(x)$ would be rational, forcing proportional
columns by independence of the basis. Keep the two ends instead.

Specifically, read a rational matrix $M$ as the direction of $MB$.
Its rank equals the number of rationally independent coordinates
of that direction: a rational relation on the readings holds exactly
when it holds on the rows, even after a common rescaling. Rank one
therefore gives only rational directions. Rank two suffices since

$$
(xy^\top+yx^\top)B=Y(y)x+Y(x)y.
$$

**Every rank up to six occurs.** Average any $k$ distinct register
basis rays after normalization. Their nonzero coordinates are
$1/(kB_i)$. Multiplying all six reciprocals by $\varphi\rho^2$ just
reverses the basis. So the rank must be $k$, attained with a one
at $(i,7-i)$ for each selected row (one-based), zeros elsewhere.

**Move only the columns.** Store each column as a `SixRegister` and
use [PhaseStep](../../../src/experimental/frame.rs) on the bank:
`FromGolden(0)` for golden, `FromUnity(6)` for plastic. Neither
permutes the columns. A step $U$ gives $UM$, already enough. Since
$U^\top B=sB$ with $s=\rho$ or $\varphi$, moving both indices
would give $(UMU^\top)B=sU(MB)$. The extra scale can overflow:
start with the full reversal matrix times `i64::MAX`. One golden
pass fits; the second on the other index doubles a nonzero entry.
For a bilinear form rather than a direction the two actions differ.

`advance` and `undo` leave the bank intact on refusal. Retrace
successful moves in reverse order. For a single midpoint the two
ends cost only two registers: move them directly. Scaling either
end by a positive integer only scales the whole outer-product sum,
whereas adding raw columns changes their relative weight. For a
known subset it may be cheaper still to send just the indices.

[Replay](../../../examples/frame_rulers/stride.rs):
`cargo test --locked --offline --features experimental --example frame_rulers spiral_ratio`.

### What can one outside mark tell two moving observers?

Two stations cannot see each other’s state. Both run the same known plastic step and can measure the same fixed vector $a$. Each reports just the **last signed coordinate** of the mark in its current basis $K_s$. Three consecutive reports per station recover the change between their starting frames, even if the receiver does not know $a$. This requires $K_a$ and both frames to be invertible and the reports aligned. Carrying the mark along with the frame instead would give a constant report.

Write $w=K_s^{-1}a$. Advancing the frame but not the mark sends $w$ to $(w_1-w_0,w_2,w_0)$ since $T^3=I+T$. The three reports are therefore $w_2,w_0,w_1-w_0$. **Two can fail even at equal volume.** Put $p=(1,1,1)$ and $a=T^3p=(2,2,3)$. Starting at $p$ gives $(0,1,0)$; starting at $a$ gives $(0,1,-1)$.

Set $P_w=w_0I+w_1T+w_2T^2$. It takes $s$ to $a$ and commutes with $T$, so $P_w K_s=K_a$. If the other station at $r$ reports the coordinates $v$ of the same mark, then

$$K_r K_s^{-1}=P_v^{-1}P_w.$$

The mark cancels. A calibrated $a$ also gives $s=P_w^{-1}a$. Without calibration even scaling both states and the mark together is invisible. This works for frames generated by one law, not arbitrary spatial frames.

Every nonzero rational mark qualifies by irreducibility. Over the reals the clock has one real component and one complex pair. A mark on the growth line misses the turning plane: $a=(T^2+\rho T+(\rho^2-1)I)s$ stays the same if we change only the turning part of $s$. The same $w$ then gives the same reports forever.

In [Frames](../../../viz/docs/views.md#send-an-arrow) the measurement map
$A=I+mT$ goes from identity to $T^3$, which preserves volume, not
length. For a filter $f$ use $f(A^{-1}y)$ at the receiver. For a
linear score carry the weights $A^{-\mathsf T}w$ once. The same cut
works on every shape: $K_{Av}=AK_v$ since $A$ commutes with $T$,
so $(A^{-\mathsf T}w)\cdot K_{Av}u=w\cdot K_vu$ for each label $u$,
even at zero volume. The grid's volume in unit balls is $|\det K_v|$.
Opposite unit labels along $(1,\rho^2,\rho)$ meet at zero on Sheet
by $\rho^3=1+\rho$, even after another tick; on Ball their opposite
$z$ values straddle $1/2$.

[`Transfer::from_pairs`](../../../viz/src/scene/lab/registration.rs)
needs three independent sample pairs; check a fourth. Only
`from_reports` requires the clock and fixed mark. Neither fits
offsets or noise. `cargo test --locked --offline -p morph-viz --doc Transfer`.

The count comes from the dimension, not odd parity. In a basis of $n$ successive states of an invertible clock, let $C$ be its step matrix. From the **last** frame the $n$ reports in reverse order read the last coordinate after $I,C,\ldots,C^{n-1}$. These rows are independent: $C$ shifts each basis vector except the last to the next, so each row reaches one place farther left with coefficient one. Fewer rows leave a kernel. For a fixed invertible $K_a$, small changes of $w$ along that kernel in the last frame still give invertible $P_w=\sum_{j=0}^{n-1}w_jT^j$, hence distinct compatible real states $P_w^{-1}a$. [Exact plastic replay](../../../examples/frame_rulers/symmetry.rs): `cargo test --locked --offline --features experimental --example frame_rulers fixed_mark`.

**Can the observers exchange Zorn products?** Let $A=K_r K_s^{-1}$ and $d=\det A=F(r)/F(s)$. Keep the [same multiplication table](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) at both stations. Pairing $A$ with $A^{-\mathsf T}$ preserves the split norm. But *any* product automorphism acting by $A$ on upper triples requires $d=1$: the bracket $U_1(U_2U_3)=E$ would send the nonzero idempotent $E$ to $dE$. For projective data use $C=A/\sqrt[3]d$ instead. This unique real rescaling keeps multiplication, but recovering the original gain costs the signed cube root. For rational $A$ it stays rational only if $d$ is a rational cube. [Transporting the table](../representations.md#which-hand-carries-the-volume) is a different contract.

Adding a fourth axis does not remove that constraint. On $\mathbb R e_0\oplus V$ the eight even slots are the scalar, the three planes $e_0\wedge V$, the three faces $\Lambda^2 V$ and the four-volume. **Exactly** $B=\pm\operatorname{diag}(1,C)$ with $\det C=1$ induce product automorphisms on them. Indeed the scalar $E$ stays fixed, so its upper and lower spaces must stay separate. The upper planes intersect in the added line and the lower planes span $V$, forcing $B=\operatorname{diag}(b,A)$. The other idempotent requires $bd=1$; the upper action requires $\det(bA)=b^3d=1$. Hence $b=\pm1$. Conversely the overall sign disappears in even grades, leaving the paired action. For example $A=2T$ and $b=1/8$ keep four-volume but send the upper triple by $T/4$, of determinant $1/64$.

**What escapes the shared mark?** Even with $A=T$, both stations could agree on every vector of $V$ and the four-volume but disagree on where $e_0$ went. After undoing the known paired tick, the remaining shear $e_0\mapsto e_0+y$ acts by $H(u,f)=(u,f+y\times u)$ on the six planes. A comparison of $E\,U(u)$ misses every $y$ parallel to $u$. Instead compare the two null inputs $X=U_1+V_2$ and $Y=V_1$, where $V_i$ denotes a lower axis. Since $XY=E+U_3$, the upper and lower parts of

$$H(XY)-H(X)H(Y)\quad\text{are}\quad (0,-y_2,-y_3),\qquad(y_2,-y_1,0).$$

One such **vector** discrepancy recovers all three missing entries. This saves no input actions: $H(Y)=Y$ is known, and exposing $H(X)$ and $H(XY)$ separately would already give two independent crosses. The point is that even if only the difference is reported, nothing about the shear is lost. [Exact replay](../../../examples/atlas/split_factors.rs): `cargo test --locked --offline --features experimental --example atlas fourth_axis`.

### Can the ruler tell when to shrink itself?

Keep three positive lengths $v=(a,b,c)$. Lay $Tv=(b,c,a+b)$ beside
them. **Use the differences if all three are positive. Otherwise use
the sums.** The result supplies both rows for the next comparison:
keep it and apply $T$ again. No outside length or tick count enters.
The host chooses the two moves and requires every length to stay
strictly positive.

Starting at $(1,1,1)$ the totals run
$3,7,16,5,12,4,9$ and the triple returns. With room for 15 units
you fail on the second move. No other order buys another tick.
With 16 you can keep going forever.

**Why is this the smallest at every move?** Use the [sum and difference as shifts](steps.md#when-addition-or-subtraction-is-a-shift), writing them as $T^n$ and $T^{-\ell}$. Put $P=n+\ell$. After any fixed number of moves all possible indices agree modulo $P$. The rule keeps the least reachable index: it takes the backward shift if allowed, and even a backward shift from one period higher only ties its forward shift. Subtract the two identities and multiply by $T^\ell$:

$$T^P v=v+2T^\ell v.$$

So any higher alternative is larger in **every** slot. Even separate
capacity limits that change each tick cannot favor another path.

**Does repeating the test force the shape to stay the same?** No.
Positive integer windows on one orbit have a first member: $T$
preserves positivity and strictly increases the total. Number them
from zero. Above the first $P$ windows the rule retreats by $\ell$
until it enters them. Inside it adds $n$ modulo $P$, visiting each
once since $n$ and $P$ are coprime. Golden gives $(1,1),(2,3),(1,2)$
from the unit pair. Plastic takes seven moves, not seven ordinary ticks.

Ask instead that the difference alone work **forever** on positive
real lengths. Now the shape is forced. All backward shifts must be
positive (fill the gaps with forward steps), hence bounded by the
starting total. Every root other than the positive one has modulus
below one: $-1/\varphi$ for golden, a conjugate pair of modulus
$1/\sqrt\rho$ for plastic. Their components would grow without bound
backwards in the eigenbasis. Only positive multiples of $(1,\varphi)$
or $(1,\rho,\rho^2)$ remain. Here the test always shrinks the same
shape. No finite run forces it: $T^{k\ell}$ applied to all ones
permits exactly $k$ differences.

**Restart or rewind?** The current window restarts the rule.
But both $(1,1,1)$ and $(5,7,9)$ give $(2,2,3)$ in one move.
To go back, save the net shift. For a known run of $t$ moves ending
at cycle index $i$, the possible starting indices are exactly

$$i+\ell t-Pg,\qquad 0\le g\le\lfloor(i+\ell t)/P\rfloor,$$

where $g$ counts sums. Each nonnegative candidate reaches the cycle
by then (until entry it only retreats), and its residue fixes the
endpoint. Above the cycle the only possible predecessor is $\ell$
steps higher. Thus after seven plastic moves ending on the cycle
there are five starts to distinguish, not a whole tape of signs.
These counts assume unbounded arithmetic.

[Replay the experimental `joining::positive_step`](../../../src/experimental/joining.rs)
with checked `i64` slots. If a positive run overflows, no other
choice of these moves from the same start fits through that tick.

`cargo test --locked --offline --features experimental --lib positive_step`.

### Can two moving rulers exchange a point without sending their moves?

With equal move counts modulo seven, each station compares its own current total with its starting total. One sum or difference sends the point into the common frame without reporting the private moves. If one station misses a move, the same rule can disagree. See [the exchange and its one-bit alternative](moving-frame-exchange.md).

### Which future alarms can two channels predict?

**Now, one tick ahead and three ticks ahead, but not two.** After
[calibration](../../../viz/docs/views.md#send-an-arrow), suppose a sample
$v=(x,y,z)$ follows $T(x,y,z)=(y,z,x+y)$ without further input.
Call its last coordinate at tick $n$ $z_n$. At the receiver
$(X,Y,Z)=(I+mT)v$, with known $0\le m\le1$, save just

$$U=X+(1-m)Y=z_1+m(1-m)z_0,\qquad Z=z_0+mz_1.$$

Recover $z_0=(Z-mU)/(1-m^2+m^3)$ and $z_1=U-m(1-m)z_0$.
The denominator is positive. Since $T^3=I+T$, $z_3=z_0+z_1$.
But the two samples $\pm(-1,1,0)$ both give $(U,Z)=(0,0)$.
Their last coordinates start $\pm(0,0,1,0,1,1,1)$; from tick 4
the positive sequence stays positive by $z_{n+3}=z_n+z_{n+1}$.
So the alarm at $1/2$ differs at tick 2 and every tick from 4 on.

**When must the mix be known?** If it arrives only after recording,
no two fixed linear readings of $(X,Y,Z)$ can decide even today's
alarm for all real samples at three distinct mixes. The receiver map
has determinant $1-m^2+m^3>0$, so every receiver triple is possible.
The normal to the alarm plane is $(-m,m^2-m,1)$ by the formula for
$z_0$. It must lie in the span of the recorded rows: otherwise moving
along an invisible direction crosses the plane. Three such normals
span all three dimensions, since a quadratic vanishing at three
distinct mixes is zero. For just two possible mixes, record both
normal projections and select the right one after calibration.

For the calibrated pair $(U,Z)$, keep $Y$ too if storage permits.
Otherwise read just $X$ at tick 1:
it equals the original $Y$ since the fixed mix commutes with $T$.
Then $z_2=Y+(1-m)z_0$ completes the recurrence. Another report
about the calibration mark cannot distinguish those two samples.

**Why three?** The first three signed scores give
$v=(z_1-z_2+z_0,z_2-z_0,z_0)$. All triples occur, so no two linear
readings suffice for *all* signed forecasts. This fixes the minimum
rank, not a preferred basis. Change the meter and the answer changes:
$(x+y)^2$ needs the cross term $2xy$. The
[squared meter](#the-hankel-volume) uses six linear coordinates
for the three squares and three products, still only three inputs.

**The change is itself an earlier reading.** For this unforced clock
$T^5-T^4=I$, so $T-I=T^{-4}$. Take two adjacent scores. Their sum
is $z_3$; their difference $z_1-z_0$ is $z_{-4}$. Apply those same
operations to whole windows: each sum steps three ticks forward and
each difference four back. Four sums and three differences, in any
order, return the starting window. That is a choice of moves, not a
period of $T$. Adding the two identities also makes every score the
[midpoint](../../research/phase/trading-places.md#does-the-midpoint-return)
of the scores five ticks behind and two ahead.

If the host can choose two linear channels, any two of
$(z_0,z_1,z_2)$ can be read together. Omit one; setting just
that score to 1 rather than 0 leaves the chosen pair unchanged
but flips the omitted alarm at $1/2$. No other fixed pair escapes:
every two-row map has a nonzero kernel, and reprocessing identical
outputs cannot split them.

**Which rule needs no origin?** Translate every position by the
same amount. The midpoint moves with it; a difference stays put
like a displacement, while a sum takes twice the shift. For a
position rule on both [plastic splits](../../research/phase/README.md#walk-one-split-forward-and-back),
first remove growth: $p(t)=\rho^{-t}z_t$. Apply the two identities
above at shifted times, one coordinate at a time:

$$p(t)=\rho^{-a}p(t-a)+\rho^{-b}p(t-b),\qquad (a,b)=(2,3)\ \text{or}\ (1,5).$$

Both pairs of weights sum to 1. So any mixture of these forks in a
finite tree gives the same position, translated once. A leaf $k$
ticks back carries weight $\rho^{-k}$. The join also minimizes
$\rho^{-a}|x-p(t-a)|^2+\rho^{-b}|x-p(t-b)|^2$: moving it by $d$
adds $|d|^2$. This prices the join, not the speed of the path.
Translation here is **after** normalization; changing the time
origin rescales the unit.

**Two changes suffice without a position.** Let $d_t=p(t+1)-p(t)$
and $h=\rho^{-3}$. Subtract $p(t+2)$ from the short split for
$p(t+3)$:

$$d_{t+2}=-d_{t+1}-h\,d_t.$$

Run it either way from two successive changes. They are independent
because three successive positions are arbitrary. One anchor gives
all positions on that tick grid; without it, a common translation
is invisible. A composite reading makes the decay exact:

$$E(a,b)=(b+a/2)^2+(h-1/4)a^2,\qquad E(b,-b-ha)=hE(a,b).$$

Since $1/4<h<1$, this is positive except at rest. This measures
the size of a pair of changes, not actuator effort. Backwards,
each tick magnifies errors in $\sqrt E$ by $\rho^{3/2}$. Thus
even though each leaf's weight shrinks, the backwards path need
not give a bounded infinite boundary.

**Does it switch sides each tick?** Put $k=\sqrt{h-1/4}$ and
$C=b+a/2+i k a$. Then $|C|^2=E$ and the next pair gives
$$C'=(-1/2+i k)C=\sqrt h\,e^{i\theta}C.$$
This multiplier is the upper plastic root divided by $\rho$.
There is a sign flip **and** a slip: stripping off $(-1)^n$ leaves
a turn of $-(\pi-\theta)$ per tick. Even the two changes can have
the same sign. At rest there is no phase. Otherwise the directions
are [dense, not periodic](../plastic/coils.md#the-limit-no-stretch-keeps-a-fixed-pair-of-turns-even).
No extra clock is needed. Both components are readable together,
but they cannot **both** carry more than half the squared magnitude.
At exactly half they tie.

**Can another leg use the same rule?** Yes for the second-order
reduction, not necessarily the rotation or the positive split.
Hold one [dial law](../../../src/cubic.rs) for the window. At charge
$j$ let $m$ be its selected scale. Normalize the raw history by
$p_n=m^{-n}z_n$ and now set $h=m^{-3}$. For integer ticks:

| Direction | Raw next $z_3$ | Position $p_3$ | Change $d_2$ |
| --- | --- | --- | --- |
| Forward | $z_0+jz_1$ | $h p_0+(1-h)p_1$ | $-d_1-h d_0$ |
| Reciprocal | $z_0-jz_2$ | $h p_0+(1-h)p_2$ | $-h(d_0+d_1)$ |

The weights always sum to one. They are both positive for $m>1$,
give just $p_0$ at unity and extrapolate for $m<1$. This is a
history law, not the use of $m$ as odds for a positive split.
Read the reciprocal in reverse to apply the forward phase test:
[seven of nine](../sensing/shape.md#a-held-frame-on-either-side-of-the-pump-fold)
have a rotating pair. At charge 2 the forward $h<1/4$, so $E$
is indefinite and the two remaining roots are real.

Change the scale on that same window and only **one** contrast
survives. [Which reading restarts a changed leg?](#which-reading-restarts-a-changed-leg)

**Keep the interval and its label.** Suppose the caller admits the
whole segment between the guide samples: $v=(1-w,w,0)$, $0\le w\le1$.
The pair alone does **not** give that bound. Four ticks back the
score is exactly 1; three back it is $w-1$. The next two are
$1-w$ and $w$. Each ranges over $[0,1]$ but their sum is exactly
1, not the full $[0,2]$. If both are reported at most $1/2$, only the
shared endpoint $w=1/2$ fits. Smaller upper bounds on both conflict.
Intersect constraints on the same label **before** projecting again.

The whole segment stays a segment under the invertible clock, even
when its score collapses. A closed score range $[L,H]$ is certainly
ON at threshold $b$ if $L\ge b$, off if $H<b$, otherwise undecided.
This is not [exclusive ownership](../../../README.md#which-record-owns-this-byte):
both endpoints are possible, but equality belongs only to ON.

**One more chance between ticks.** On the principal real power
$T^t$, the pair determines the score at exactly one additional
nonnegative time, near $3.07728$ ticks. This is a return of
predictability, not a period. The [spiral](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole)
returns to its direction after one revolution, but shrinks; the
growth mode stretches. No nonzero state returns.

**Shift the clock, keep the weights.** From any start $u$, three
scores suffice for *every* delay. Interpolate the function
$\lambda^t$ at the three distinct roots of $\lambda^3=\lambda+1$.
Write the upper complex root as $r e^{i\theta}$, where
$r=\rho^{-1/2}$, $0<\theta<\pi$, and advance its angle by $t\theta$
without extra windings. The line $a+b\lambda$ matching the complex
pair has $b=r^{t-1}\sin(t\theta)/\sin\theta$ and
$a=r^t\cos(t\theta)+\rho b/2$. To match $\rho$ too, add
$c(\lambda^2+\rho\lambda+1/\rho)$, zero at both complex roots.
Applying this polynomial to $T$ after $T^u$ gives

$$z_{u+t}=a z_u+b z_{u+1}+c(z_{u+2}+\rho z_{u+1}+z_u/\rho),\qquad c=\frac{\rho^t-a-b\rho}{3\rho^2-1}.$$

The three scores are independent, so the receiver can skip the
third exactly when $c=0$. At delay 3 this gives
$z_{u+3}=z_u+z_{u+1}$. In general, put $q=\rho/r$, $s=\sin\theta$.
Since $\cos\theta=-q/2$, the condition is

$$q^t=g(t):=\cos(t\theta)+\frac{3q}{2s}\sin(t\theta).$$

Here $5/4<\rho<4/3$ by substitution, so $3/2<q=\sqrt{1+\rho}<1.53$
and $2\pi/3<\theta<5\pi/6$. For $t\ge4$, $q^t>4>|g(t)|$
by the sinusoid's amplitude. On $[0,4)$ there are only two positive
arcs of $g$. On each, $\log g(t)-t\log q$ is strictly concave,
so has at most two zeros. The first has 0 and 1. On the second,
3 is a zero with positive slope:
$g'(3)=\theta(3-\rho^2)/(2s)>11/6>q^3\log q$
using $s<2/3$ and $\log q<1/2$. Hence one more crossing follows.

**Infinitely many returns into the past.** Let $P=2\pi/\theta$.
For every integer $k\ge1$, centre one turn at $-kP$. There
$g=1>q^{-kP}$; half a turn either side $g=-1$. Hence exactly
one crossing on each side of the centre, by the same concavity
on the single positive arc. The remaining half-turn before zero
has none: its positive arc already has 0 and 1. These are returns
of *predictability*. Integer samples miss the times between ticks.
Shifting a crossing by $P$ cannot give another: $g$ repeats but $q^t$ changes.

For any finite starting interval of width $W$ in the missing score,
the width at delay $t$ is exactly $|c(t)|W$; reverse the endpoints
when $c(t)<0$. Even a slightly mistimed return may be useless if
the starting uncertainty is unbounded.

The integer law alone does not choose a winding between ticks.
For $v=(1,-1,0)$, $Tv=(-1,0,0)$. Both a straight interpolation
and the shortest spherical arc of their directions stay in $z=0$.
The principal clock gives $z_{1/2}>1/2$. One extra spiral turn
per tick agrees at every integer but reverses the spiral contribution
at the half tick. The exact midpoint above does not force a straight path.

### Which reading restarts a changed leg?

**If you can keep one more number, keep the first raw reading.**
Otherwise one well-timed sample suffices in exact arithmetic. Usually
take the very next one, but at unity there are two traps. Start with
either $(1,1,1)$ or $(-1,-1,-1)$: both report two zero changes.
Switch to forward charge $-1$. The next two raw readings are zero
in **both** cases. The third is $+1$ or $-1$. No processing of those
zeros can tell you which side of zero the third will fall on.

Hold three real readings fixed, with the first at tick 0. Only future
readings use the new [dial law](#which-future-alarms-can-two-channels-predict).
At old scale $m$ the saved changes $a,b$ leave just $x$ unknown:
$(z_0,z_1,z_2)=(x,m(x+a),m^2(x+a+b))$. At new scale $n$, put $r=m/n$.
The new changes $A,B$ satisfy

$$A=ra+(r-1)x,\qquad B-rA=r^2b-ra.$$

Unchanged scale, including either unity label: continue without a read.
Otherwise $x$ moves the pair along $(1,r)$, so the displayed contrast
is all the pair fixes up to taking functions of it. Both next-change
rules above vary along that line. To recover $x$, read **once** at the
first tick with nonzero gain and subtract the known part:

| New leg, charge $j$ | Tick | Raw reading |
| --- | ---: | --- |
| Forward | 3 | $(1+jm)x+jm a$ |
| Reciprocal | 3 | $(1-jm^2)x-jm^2(a+b)$ |
| From unity to forward $-1$ | 5 | $x+2a+b$ |
| From unity to reciprocal $+1$ | 4 | $x+2a+b$ |

The last two rows replace the first two when the gain vanishes.
Indeed $m$ and $1/m$ are algebraic integers (monic cubics with unit
constant). If $1/m$ or $1/m^2$ equals a named integer charge in
magnitude, that integer is a unit, hence 1. At unity the two
exceptions give $z_3=-a,z_4=-b$ and $z_3=-a-b$ respectively.
Continue from the original phase; a read cannot rescue an earlier
deadline. If the raw triple is still available, just rescale it.

**Nonzero can still be too small.** Switch from forward $-1$ to
reciprocal $+2$ with raw words $\pm(1,m,m^2)$. The old changes vanish.
For the positive start, $0.68<m<0.69$ by substitution, so
$z_3=1-2m^2$ lies between 0 and 0.08, $z_4=m-2z_3>0.52$ and
$z_5=m^2-2z_4<0$. The other start negates them. To decide the sign
of $z_5$ with one read at error at most 0.1, skip tick 3 (overlapping
reports) and buy tick 4 (disjoint).

**Which tick is worth buying?** For the alarm $z_D\ge L$, keep the
two changes exact and allow any real anchor $x$. Write $z_i=o_i+g_i x$:
run the new law with $x=0$ for the offsets and on $(1,m,m^2)$
for the gains. If $g_D=0$ the answer costs no read. Otherwise a
blind tick ($g_i=0$) cannot help. A report $y$ at $3\le i<D$
with absolute error at most $e_i$ gives exactly

$$z_D\in[c_i-R_i,c_i+R_i],\qquad
c_i=o_D+\frac{g_D}{g_i}(y-o_i),\quad R_i=\left|\frac{g_D}{g_i}\right|e_i.$$

Both ends occur: solve for $x$ at $y\pm e_i$. At equal cost choose
the smallest radius. Say **on** if the lower end reaches $L$, **off**
if the upper end is strictly below it, otherwise **cannot tell**.
No positive radius guarantees a verdict for all anchors. If the host
promises $|z_D-L|\ge\delta>0$, discard the open gap $(L-\delta,L+\delta)$
first. An empty result contradicts the promise or error bound. A valid
report always settles the alarm exactly when $R_i<\delta$: the reports
possible at $L-\delta$ and $L+\delta$ touch at equality, and farther
alternatives only separate more.

For example, switch from unity on $(x,x+1,x+1)$ to forward $-2$.
Ticks 3 through 7 read $-x-2,-x-1,3x+5,x,-7x-11$. Decide whether
$z_7\ge-11$ with one read accurate to $\pm1$. **Buy tick 5**: its
radius is $7/3$, versus $7$ everywhere else. With margin 7 the nearest
opposing starts are $x=\pm1$; only tick 5 separates them in the worst
case. Without a margin, a tick-5 report of 4 settles **on**; 6 still
admits both answers. Only above 6 is **off** certain.

**One comparison across many records.** For fixed laws, read tick
and deadline, each offset is linear in the two saved changes
$(a,b)$. Run the law on the two unit changes with $x=0$ once to get
its coefficients. Then $c_i$ is one weighted sum of $(a,b,y)$.
With no margin the undecided region is the slab
$L-R_i\le c_i<L+R_i$. This saves rebuilding each history, not the
setup or the read. For tick 5 above, use

$$3c_5=2a-5b-7y,\qquad 3R_5=7.$$

Stack the triples as rows of $X$, one per site. The same array
records data, maps a clock rule $k$ to a field $Xk$, and maps a
spatial question $w$ to three sums $X^\top w$. This last map is a
transpose, not an inverse. For a shared clock, either order works:

$$w^\top(Xk)=(X^\top w)^\top k.$$

Take the first site minus the second on rows $(1,0,4),(0,1,6)$.
Keep just $(1,-1,-2)$ for that question. For deadline 6,
$3k=(-5,11,1)$ since $z_6=x+4b$. For deadline 7, $3k=(2,-5,-7)$.
With errors at most 1 the difference goes from $(-18\pm2)/3$ to
$(21\pm14)/3$: **the order reverses without a new read**. Threshold
each site at zero first and both tick-7 alarms are off, even if the
rows are exchanged. The order is then lost.

Combine weights on the **same** report before bounding errors.
For a weighted sum of records with independently attainable errors,
the sharp radius is $\sum_k |w_k|R_{i,k}$: choose each error sign
to reinforce the others. Take three records with $(a,b)=(1,0)$
and reports $4,5,6$. Is the first final score at least the last?
Adding two adjacent difference intervals gives $14/3\pm28/3$,
inconclusive. The middle report cancels: the actual difference is
$14/3\pm14/3$. **Yes**, including equality. If this is the only
question, skip the middle read.

**Which line should cross the switch?** An ordinary pair lifts to
the homogeneous line $[1:a:b]$; divide by the first coordinate to
return. The direction $[a:b]$ alone loses signed scale and is
undefined at rest. On a fixed forward rotating leg, however, these
directions carry a measure. For two nonzero change pairs $u,v$,

$$\sin^2\angle(C_u,C_v)=
\frac{(h-1/4)\det(u,v)^2}{E(u)E(v)}.$$

This is the squared area of the two $C$ vectors divided by the product
of their squared lengths. Independent nonzero rescalings cancel.
Each tick multiplies the determinant and each $E$ by $h$, so the
angle between lines survives even as the slope goes through infinity:
$[1:0]\to[0:1]\to[1:-1]$.

On a switch, even equal old pairs $(0,1)$ at $x=0,1$ give distinct
new directions when $r\ne1$. If $r^2b-ra\ne0$, **every** different
$x$ gives a different direction: the line of possibilities misses
the origin, so a line through the origin meets it at most once.
If the contrast vanishes, only $[1:r]$ or rest is possible.

For arbitrary switches, carry $[x:a:b]$ instead: one extra ratio,
the anchor in units of a nonzero change. The rule above sends this
line to $[x:A:B]$ even at $x=0$. A constant nonzero **normalized**
start (raw $x(1,m,m^2)$) has line $[1:0:0]$; keep the all-zero
triple separately. Re-expressing twice
multiplies the scale ratios, so the inverse recovers the old lines
and their angle. These are changes of chart on one frozen window,
not elapsed ticks. Signed readings still need a signed scale.

[Replay all ordered leg pairs](../../../examples/frame_rulers/charge_bank.rs):
`cargo test --locked --offline --features experimental --example frame_rulers normalized_leg`.

### Can you steer a score you cannot see yet?

**Start** at either $h=(-1,1,0)$ or $-h$. Both give the receiver
$(U,Z)=(0,0)$. **Finish** at $(1,0,0)$ on tick 5, with scores
**1, 0, 0** at ticks 3, 4, 5. Keeping $Y_0$ lets you do it from
either start. Reading its exact value one tick later can be too late.

The sender must be able to transfer a signed amount $d$ from $x$ to
$y$: add $dh$ with $|d|\le1$. This leaves the current pair unchanged
at every mix. It changes the sample, not the calibration or camera.
Since $h$ starts with scores $0,0,1$, the same coefficient $c(t)$
above measures both what you can learn and what you can change.

- **Read:** Given the exact pair and no inputs, a later *score*
  (not just ON or off) recovers the missing $z_2$ when $c(t)\ne0$.
  Subtract the known terms and divide by $c(t)$. An error bounded
  by $\epsilon$ becomes at most $\epsilon/|c(t)|$.
- **Write:** A transfer made now changes the score at delay $t$ by $c(t)d$.
  With $|d|\le1$ the largest change is $|c(t)|$. A known nonzero
  gain need not be useful: at delay $3.01$ the replay cannot move
  the score by even $0.01$. At delay 3 the gain is exactly zero.
  To set an absolute target you also need the unadjusted score.

**Why the deadline matters.** Read before each transfer $d_n$,
then step: $v_{n+1}=T(v_n+d_nh)$. A transfer first affects the
score two ticks later, by exactly its amount. At three ticks it
contributes nothing. Thus $z_{n+3}=z_n+z_{n+1}+d_{n+1}$.

Start at $\sigma h$, $\sigma=\pm1$. Pick the intermediate score
$w=z_2$. The targets force all four transfers:

$$(d_0,d_1,d_2,d_3)=(w-\sigma,1,-w,-1-w).$$

No later transfer affects these scores. Set $d_4=0$ so that
$v_5=(z_3,z_4,z_5)$. Without $Y_0$ the first move must work
for either sign. Only $d_0=0$ keeps $|w|=|\sigma+d_0|\le1$ for
both. Now $X_1=Y_0=\sigma$ tells you which sign you had, but
for $h$ you need $d_3=-2$.

**Least effort with the sign in hand.** Instead of an instant
transfer, spread it over the tick. At fraction $r$ follow
$T^r(v_n+a(r)h)$ with $a(0)=0$, $a(1)=d_n$. This preserves the
tick endpoints, not every intermediate reading. Charge squared
transfer rate in the tick’s starting frame, not world-space speed.
The minimum uses $a(r)=r d_n$: for absolutely continuous $a$,
$\int_0^1(a')^2\,dr=d_n^2+\int_0^1(a'-d_n)^2\,dr$.

**Price both sides of the same waypoint $w$.** The first two
transfers cost $(w-\sigma)^2+1$; the last two cost $w^2+(1+w)^2$.
The first part prefers $\sigma$ with weight 1, the second $-1/2$
with weight 2. Adding quadratic costs gives another quadratic:
add the weights and take their weighted mean. Here the joint
minimum $w=(\sigma-1)/3$ respects every bound.

From $h$ the cheapest choice cancels the sample first:
$(-1,1,0,-1)$ costs 3. From $-h$, cancelling first still costs 3.
Making the cheapest opening move instead, $(0,1,1,0)$ costs 2.
Pricing both sides gives $(1/3,1,2/3,-1/3)$ at only $5/3$.
Wait until the second half of each tick to make those same transfers
at twice the rate: the cost doubles. From $-h$ the first half-tick
score now passes $1/2$; the even transfer stays below it.

[Replay](../../../viz/src/scene/lab/registration.rs):
`cargo test --locked --offline -p morph-viz --lib two_channel_alarm -- --nocapture`.

### Three inputs inside the split six

There is a way to supply the dual triple in the [six-dimensional split form](#which-clock-steps-are-versors) without a second sensor. Use the plastic history $s=(a,b,c)$, its Hankel cubic $F$ and its gradient $g=\nabla F$. Send

$$s\longmapsto (s,g(s)),\qquad Q(s,f)=2f^\top s.$$

Differentiating $F(Ts)=F(s)$ gives $g(Ts)=T^{-\top}g(s)$. So the graph moves under the linear split step. It has just **three independent coordinates**, but spans all six: subtract the images of $s$ and $-s$ to isolate $2s$, and add to isolate $2g(s)$. The three gradients at the coordinate vectors have determinant $-23$.

The same fixed form reads two different things. On points Euler's identity gives $Q(s,g(s))=6F(s)$. On a tangent to the graph it gives

$$Q(d,H(s)d)=2d^\top H(s)d=2Q_s(d).$$

That is the moving quadratic ruler above. It is indefinite, not a round metric. The [Gamma maxima](../../research/recursive/repeated-bands.md#why-five-and-seven-show-up-for-the-unit-ball) concern unit solids of dimensions five and seven. The latter has boundary $S^6$ in **seven** coordinates. Neither maximum forces this split space, and squaring $\rho$ alone still gives a cubic unit: $\rho^2(\rho^2-1)^2=1$.

**What gets pinched?** In real embedding coordinates $F=-x(y^2+z^2)$, with the covector expressed in the matching dual basis. The quadratic observation alone is

$$-g=(y^2+z^2,2xy,2xz)=(A,B,C).$$

If $F\ne0$, then $x^2=(B^2+C^2)/(4A)$ and the choice of sign fixes $y,z$. At $x=0$ each circle of positive radius collapses to one reading. The entire $x$-axis goes to zero. Those are all the nonempty fibres. No nonzero rational history lies on this zero set, so the quadratic triple loses exactly the overall sign there.

**The arithmetic price of this reading.** For the [adjacent minors](#the-hankel-volume) $m_j=s_js_{j+2}-s_{j+1}^2$, differentiating the three-by-three determinant gives

$$g(s)=\begin{pmatrix}0&2&3\\3&2&2\\2&3&0\end{pmatrix}
\begin{pmatrix}m_0\\m_1\\m_2\end{pmatrix}.$$

The determinant is 23. At that prime the loss is larger than a sign: $X^3-X-1=(X-10)^2(X-3)$ modulo 23, so evaluating the norm of $(c-a)+bX+aX^2$ gives $F=-(7a+10b+c)^2(8a+3b+c)$ there. The gradient vanishes on the whole repeated-root plane. For example $(1,-3,0)$ gives $g=(0,-23,0)$ but minors $(-9,6,-4)$.

**How do we recover the history without finding the roots?** Put $S=T^{-\top}$ and $G(f)=\det[f,Sf,S^2f]$. The gradient reads the volume of a unit history as **23** on this dual clock, not one:
$$G(g(s))=23F(s)^2,\qquad \nabla G(g(s))=23F(s)\,s.$$
Thus for a nonzero rational reading $f$, seek a positive rational $h$ with $G(f)=23h^2$. If none exists there is no rational lift. Otherwise the histories are exactly $\pm\nabla G(f)/(23h)$; the sign of $F$ selects one. For integer histories require integer $h$ and $23h$ dividing every entry of $\nabla G(f)$. Even [at $h=1$](../plastic/volumes.md#which-volumes-occur) these tests differ. Zero has just the zero rational lift.

To see the factor, pair the columns of $K=[s,Ts,T^2s]$ with those of $L=[g,Sg,S^2g]$. Differentiating $F((I+tT^k)s)=\det(I+tT^k)F(s)$ at zero gives
$$K^\top L=F(s)\left(\operatorname{tr}T^{i-j}\right)_{i,j=0}^2
=F(s)\begin{pmatrix}3&-1&1\\0&3&-1\\2&0&3\end{pmatrix}.$$
The first column also explains the difference from the [cofactor](#the-hankel-volume) $c_0=Ts\times T^2s$: $g=(3I+2T^\top)c_0$, since $c_0$ reads $(F,0,0)$ on $K$ and $T^3=T+I$. The change has determinant 23.

Taking determinants gives the first identity. For the second, $\nabla G(g)$ pairs with $S^jg$ as $G(g)\operatorname{tr}S^j$ by the same differentiation. So does $23F(s)s$ by the first row. These columns span when $F\ne0$, and the polynomial identities extend through zero. Interchanging the clocks transposes the trace matrix, so $\nabla F(\nabla G(f))=23G(f)f$, proving the converse.

For any determinant-one three-dimensional clock with distinct roots the factor is **minus the characteristic polynomial's discriminant**. The trace matrix factors into the Vandermonde on the roots times the transpose of the one on their reciprocals. Inverting the roots reverses three differences and divides by the squared product of the roots, one. This gives $31$ for $X^3-X^2-1$ but $-49$ for $X^3+X^2-2X-1$.

**Changing clocks is not changing coordinates.** Any invertible three-word move $A$ preserves the split reading if the covector moves by $A^{-\top}$. A change of chart also writes the cubic as $F\circ A^{-1}$, so the transported covector is still its gradient. But switch the actual step to reciprocal plastic, $(a,b,c)\mapsto(b,c,a-c)$, while keeping the original cubic. It takes $(1,1,1)$ to $(1,1,0)$. Transporting the gradient keeps $Q=-6$; recomputing it gives $Q=-30$. The common frame survives, the plastic graph does not.

Replay `cargo test --locked --offline --features experimental --example frame_rulers plastic_gradient`.

### Is a midpoint a tangent contact?

**No.** The seven-tick chord crosses the equal-volume surface exactly where its second derivative vanishes. This distinguishes a zero Hessian reading from a direction tangent to the surface.

Use the [plastic modes](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole) $A=(y,z)$ and $N(A)=y|z|^2=C>0$. The history determinant is **$F=-N$**: `pole` sends $(a,b,c)$ to $(c-a,b,a)$, reversing orientation. Parameterize each [chord](../../research/phase/trading-places.md#does-the-midpoint-return) by $S(t)=A+tT^jA$. Its normalized norm is cubic with leading coefficient one because $N(T^jA)=C$. Subtract one: the three known intersections determine it completely.

| End tick | $j$ | Parameters of the three intersections | $N(S(t))/C$ | Zero of the second derivative |
|---:|---:|---|---|---:|
| 7 | 4 | 0, 1, 2 | $1+t(t-1)(t-2)$ | 1 |
| 14 | 9 | 0, 3, 4 | $1+t(t-3)(t-4)$ | $7/3$ |

On the first chord set $t=2u$. The norm divided by $C$ is $1+4u(1-u)(1-2u)$, with slope $-2$ at $u=1/2$. The excess factors into a [two-qubit correlation volume times an imbalance](../../research/phase/switching-notch.md#can-the-same-correlation-volume-give-opposite-chsh-answers) if $u$ is chosen as a Schmidt probability. On the second chord, even the midpoint $t=2$ is off the level. Neither test measures spacing in a cover.

**Which zero directions are tangent?** Put $z=re^{i\theta}$. Divide a tangent displacement by its base point componentwise: $x=(-2a,a+i b)$ with $a=d\log r$, $b=d\theta$, since $yr^2=C$. Its trace vanishes. Thus the ambient Hessian of **$N$**, restricted to tangent vectors, gives

$$-C\operatorname{Tr}(x^2)=2C(b^2-3a^2).$$

This is not the derivative of the constant function on the surface. At the identity it is minus the cubic trace form. The blind plane in [FRAME.NULL](../../proofs/frame/README.md#framenull--exact-split-signature-optional-real-chart) multiplies this trace-zero plane by $\sqrt5$ and takes both golden readings, so its trace form is **ten times** the cubic one. The sign and scale change no null lines. Normalize their real component to one: $J_\pm=(1,-1/2\pm i\sqrt3/2)$. The form has constant coefficients in $(\log r,\theta)$, so its straight null paths lift to $A\exp(sJ_\pm)$ and project to $w_0\exp((-3\pm i\sqrt3)s/2)$ on the pole screen.

**Cited obstruction.** Two plastic field points on one such path would have a ratio with algebraic readings $(L,M)$, $L>0$, and $M/|M|=L^{\pm i\sqrt3/2}$. The left side is algebraic. For $L\ne1$ the right side is transcendental by [Gelfond–Schneider](https://mathworld.wolfram.com/GelfondsTheorem.html), even allowing all windings. For $L=1$ injectivity gives the same point.

**Reaching the interior is different.** Allow $|d\theta|\le\sqrt3\,|d\log r|$ with radius decreasing. Each tick shrinks radius by $\rho^{-1/2}$, so the allowed angle grows by $d=(\sqrt3/2)\log\rho$. At 13 ticks every endpoint angle has a strictly interior route after wrapping; at 12 not every angle does. Indeed $1.324<\rho<1.325$ by substitution. For $v=(\rho-1)/(\rho+1)$ the odd power series gives

$$0.28<2(v+v^3/3)<\log\rho<2v/(1-v^2)<0.29.$$

With $1.73<\sqrt3<1.74$ this gives $12d<3.14<\pi<22/7<13d$. This is an endpoint test, not a claim about the path followed by the ticks.

[Whole-number replay](../../../examples/frame_rulers/symmetry.rs): `cargo test --features experimental --example frame_rulers plastic_chords_cross_the_volume_level` checks both polynomials and the determinant sign at $C=1,23$ for integers $-1\le t\le5$. Starting entries are at most 3 in magnitude; each tick at most doubles them. Even allowing fourteen ticks, a factor six for the chord and two further ticks for the determinant, entries stay below $2^{21}$, so six triple products fit in signed 128 bits.

## When one clock reads another

Take two **simultaneously observed** triples, not [the alternating phases of one tape](steps.md#chain-two-laws-on-one-clock): $x=(a,b,c)$ advances forward at charge $p$, while $y=(d,e,f)$ advances reciprocally at charge $r$. Their joint reading is $S(x,y)=af+bd+ce$. Give their newest counts additive errors $h,k$ respectively. Direct substitution gives
$$S\big((b,c,a+pb+h),(e,f,d-rf+k)\big)-S(x,y)=(p-r)bf+hf+kb.$$
Thus one fixed permutation $Jy=(f,d,e)$ makes the second clock the moving reader of the first: $S=x^\top Jy$ and $F_q^\top J R_q=J$ for **every** common charge $q$, even if it changes on each tick. For example $(2,-1,3)$ and $(4,1,-2)$ under common commands $1,-2$ reach $(3,1,-7)$ and $(-2,6,13)$; the joint reading stays $-5$.

**What does a change diagnose?** Without additive faults, different charges are visible exactly when $bf\ne0$. With a known commanded charge $q$, four counts from each channel also give two ordinary residuals $d_x=x_{\rm new}-(a+qb)$ and $d_y=y_{\rm new}-(d-qf)$. The joint change is just $f d_x+b d_y$: no extra information, but one scalar check even if the common command is unknown. On the example's starting triples and commanded $q=1$, forward $+1$ against reciprocal $-1$ gives residuals $(0,-4)$ and joint change $4$. Errors $(h,k)=(1,-2)$ at the correct charge give change zero; so does a common wrong charge $-1$, despite residuals $(2,-4)$. A nonzero change rejects clean common evolution; zero cannot authenticate it.

**Read a terminal quantity instead.** For known forward commands, let $P=F_{q_{N-1}}\cdots F_{q_0}$. A specified final reader $w_N$ has initial weights $w_0=P^\top w_N$: apply the single-step transpose $(u,v,w)\mapsto(w,u+qw,v)$ in reverse command order. On the example, final weights $(2,-1,1)$ pull back to $(-1,0,0)$ and predict $-2$. Replaying the forecast at both ends cannot validate it. An *independently acquired* terminal count one higher in the last coordinate changes that read by one; an error perpendicular to $w_N$ is invisible. Neither transporting weights nor permuting stored data creates that acquisition. [Paired raw-clock checks](../../../examples/frame_rulers/interval/switch.rs)

[All recurrence and plastic-number proofs](../algebra.md).
