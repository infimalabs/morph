# Which golden cross term does the eight-dimensional metric measure?

**Fix the frame first.** For an icosian quaternion let $N(q)=q\bar q=x+y\sqrt5$. The classical Euclidean squared norm is $x+y$ (Conway–Sloane, *Sphere Packings, Lattices and Groups*, Ch. 8; [Baez, *From the Icosahedron to E₈*, section on icosians](https://math.ucr.edu/home/baez/icosahedron.pdf)). A unit quaternion has squared norm one in this convention. Double the form below when normalizing an $E_8$ root to squared length two.

The field trace is nondegenerate. Writing $f(z)=\operatorname{Tr}(\lambda z)$, the conditions $f(1)=f(\sqrt5)=1$ determine $\lambda=(5+\sqrt5)/10=\phi/\sqrt5$. Its conjugate is $\lambda'=1/(\phi\sqrt5)$. If $q_1,q_2$ are the two real quaternion embeddings, then

$$f(N(q))=\lambda|q_1|^2+\lambda'|q_2|^2,\qquad \lambda+\lambda'=1.$$

In rational coordinates $q=A+\sqrt5 B$, this is $|A|^2+5|B|^2+2A\cdot B$. **There is a signed cross term in the rational coordinates; there is no interference term between the two orthogonal real embeddings.** Reversing $B$ changes the former and exchanges the embeddings. The reciprocal read $(s+s^{-1})/2$ is another weighted sum of a marked pair, with equal weights. Its two values need not be field conjugates; changing a weight alone does not turn that scalar read into a lattice metric.

## Do these weights agree with the Coxeter projectors on every input?

Yes after a specified lattice isometry, not just at the 120 units. Write $t=\phi-1$. Choose unit simple roots $u_i$ of $H_4$ in a chain, with successive quaternion dot products $-\phi/2,-1/2,-1/2$. Take the ordered eight vectors $(u_1,tu_1,\ldots,u_4,tu_4)$. In the form $2f$, a simple edge becomes two disjoint edges; the golden edge becomes three, since $f(\phi)=1$, $f(t\phi)=1$, $f(t^2\phi)=0$. Each pair $u_i,tu_i$ is orthogonal of squared norm two. The Gram matrix is integral of determinant one. These vectors are a basis: the whole icosian order is integral for this form (its quaternion norms lie in $\mathbb Z[\phi]$, so squared lengths are even), and a unimodular sublattice has no proper integral overlattice in the same span.

For the ordered product $C$ of the eight simple reflections, the [integer matrix check](../../../examples/pump_entry/icosian/metric.rs) gives $C^6+C^{-6}$ equal to multiplication by $t$ on **every basis column**: $u_i\mapsto tu_i$, $tu_i\mapsto u_i-tu_i$. Its eigenvalues under the real embeddings are $t,-\phi$. Hence the positive [golden projector](fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell) selects the first quaternion embedding and its complement selects the second. Their energies in the root normalization are $2\lambda|q_1|^2$ and $2\lambda'|q_2|^2$. This verifies the identity of quadratic forms in this marking. Other Coxeter markings are related by conjugacy, not by identifying their coordinate slots. The fractions are 72/28 for a norm-one unit and reversed for $tu$; they need not have either value on arbitrary vectors.

**Why exactly 240 roots?** For $N=u+v\phi$ one has $f(N)=u+v$. Setting this to one gives $N=1-v+v\phi$ with field norm $1-v-v^2$, a positive integer. Therefore $v=0$ or $-1$: $N=1$ or $N=2-\phi=t^2$. These are precisely the [120 quaternion norm-one units](../ladder/lattice.md#glue-three-blocks-do-not-just-stack-them) and their multiples by the invertible scalar $t$. The test obtains 240 distinct vectors and verifies the inner-product counts $1,56,126,56,1$ at every root. The two radii refer to **one embedding**; all 240 have the same full trace length.

## Run the marked tick without a matrix

**When do the root and quaternion coordinates describe the same clock?** Write the signed root coordinates $v$ in the ordered basis above to get a quaternion $x$. The tick chart stores $B(v)=\bar x=q$: quaternion conjugation negates the $i,j,k$ components and leaves their scalar field unchanged. The test is whether converting before one lap gives the same answer as converting afterward:

$$B(Cv)=l\,B(v)\,r.$$

Here $C$ is the chosen simple-reflection sweep, not any order-30 map. In doubled coordinates its two quaternion factors are

$$2l=(\phi-1,0,-\phi,-1),\qquad 2r=(1,1,1,-1).$$

In the $x$ chart the paired reflections for $u_i,tu_i$ reflect each quaternion embedding in the hyperplane perpendicular to its copy of $u_i$. In the first embedding the reflection is $x\mapsto-u_i\bar x u_i$. Composing the four in order gives $x\mapsto (u_1\bar u_2u_3\bar u_4)\,x\,(\bar u_4u_3\bar u_2u_1)$. Conjugating reverses the product and gives the norm-one factors $l,r$ above. [`icosian_metric_is_the_marked_coxeter_split_on_all_eight_coordinates`](../../../examples/pump_entry/icosian/metric.rs) compares the [quaternion tick](../../../src/experimental/icosian.rs) with the image of **each basis vector** under $C$. By linearity the identity holds on the whole lattice; the inverse below recovers the coefficients. Equal periods alone would not prove this.

For unit factors with angles $\alpha,\beta$, independent changes of quaternion basis align their imaginary axes to $i$. The two planes $\mathbb C$ and $\mathbb C j$ then turn by $\alpha+\beta$ and $\alpha-\beta$ because $ji=-ij$. Matching $2\pi/30$ and $22\pi/30$ gives $\alpha=2\pi/5$, $\beta=\pi/3$, consistent with the displayed real parts. The conjugate embedding supplies the other four primitive thirtieth roots.

**Every nonzero quaternion first returns at tick 30 in exact arithmetic.** A return $l^n q r^n=q$ forces $l^n=q r^{-n}q^{-1}$. Since $l$ and $r$ have orders five and six, the common element has order dividing both, so it is the identity. Thus $5$ and $6$ both divide $n$, and 30 ticks suffice. Zero is fixed. A bounded `tick` can refuse before a return.

Both units preserve the icosian order and the norm, so they permute the 240 roots. Each 30-cycle is a $5\times6$ grid indexed by $(n\bmod5,n\bmod6)$. Six ticks advance only the first coordinate ($lq$); 25 advance only the second ($qr$). Thus the **eight 30-cycles** split into **48 pentagons** under the left factor alone or **40 hexagons** under the right. The [exact replay](../../../src/experimental/icosian/shell.rs) checks both strides at every root: `cargo test --locked --offline --features experimental --lib root_orbits`.

**Do reversing the motion and reversing the coordinate hand cancel?** For one unit quaternion, $\overline{q^{-1}}=q$. For the four-dimensional tick $D(q)=lqr$ they **exchange the factors**. With $K(q)=\bar q$, $a=l^n$ and $b=r^n$,
$$D^n(q)=aqb,\qquad KD^{-n}K(q)=bqa.$$
At a known lap $n$, launch the integral unit $i$ and read just the signed $j$ coordinate in the same fixed chart. The readings differ unless $15\mid n$, when both maps are $(-1)^{n/15}I$. Launching $1$ instead misses every multiple of three or five: either factor being real makes $ab=ba$.

Indeed, write $a=A+u(-\phi j-k)$ and $b=B+v(i+j-k)$. The $j$ coordinate of $aib-bia$ is $2(Av-Bu)$. From $l^{\pm1},l^{\pm2}$ the nonzero ratios $u/A$ are $\pm\phi,\pm\phi^{-2}$; from $r^{\pm1}$ and $r^3=-1$ the nonzero ratios $v/B$ are $\pm1$. Neither denominator vanishes. Equality requires both ratios zero, hence both factors real. This [30-lap test](../../../examples/pump_entry/icosian/metric.rs) compares two laws against an outside mark, not a change of notation that moves the mark too.

Nor can a different orientation-reversing orthogonal frame undo the reversal at the other laps. In either real embedding $D^n$ has no eigenvalue $\pm1$ there, so the skew form with matrix $D^n-D^{-n}$ is nonsingular. A frame taking the tick power to its inverse negates this form but preserves its exterior square, a nonzero four-volume. It must preserve orientation.

**What to store and read.** `Icosian::from_doubled` takes eight `i32` coefficients, two per Cartesian component, representing $(a+b\phi)/2$. Membership is checked, not rounded. In the order basis $1,i,(1+i+j+k)/2,(i+\phi j+(\phi-1)k)/2$, the last two coordinates in reverse order are $d=p_j-p_k,\ c=p_j-\phi d$ for doubled components $p$. The remaining two are $(p_1-c)/2,(p_i-c-d)/2$ (here $p_1$ is the real component). Both must be integral in $\mathbb Z[\phi]$. Quaternion conjugation and field conjugation are different operations; the latter may give a point of the conjugate order rather than this marking. Multiplication and `tick()` widen to `i128`, returning `None` only for an out-of-range final coordinate.

`norm()` gives $N$ exactly. The two unweighted squared lengths are $N$ and its field conjugate. For root normalization `port_energy_fifths()` returns the conjugate numerators $(4+2\phi)N$ and $((4+2\phi)N)'$; divide each by five. Their sum after division is $2f(N)$. Since $N(lqr)=N(l)N(q)N(r)=N(q)$, neither port changes during this fixed lap. For $q=(2+\phi)+i$, the two numerators are $34+42\phi$ and $76-42\phi$, giving total energy 22. They do not reveal where the state is in its orbit. The [unit and orbit tests](../../../examples/pump_entry/icosian/units.rs) check all 14,400 products, least periods, and this nonunit input; no speed comparison is implied.

**Can two relative turns replace the absolute phase?** Suppose the instrument keeps $N(q)$ and both orders of comparison across a known stride $n$, not the endpoints. Write $y=C^n q=l^n q r^n$ in the tick chart. For every nonzero icosian these data recover $q$ up to sign **exactly when neither 3 nor 5 divides $n$**. This uses the marked clock, not just two independently moving centers. It need not save storage.

Set $A=yq^{-1}$ and $B=q^{-1}y$. Conjugation by $q$ sends
$$r^n\longmapsto l^{-n}A,\qquad B r^{-n}\longmapsto l^n.$$
Use the two imaginary parts and their ordered cross product as a basis on each side. Equivalently solve $q r^n=(l^{-n}A)q$ and $q(B r^{-n})=l^n q$ as homogeneous linear equations. Two independent axes leave one real line of solutions: the ratio of any two commutes with both source axes, hence is real. The norm fixes the scale, and negating both endpoints is invisible. Even if $A,B$ are given only as rotations, choose their signs so the displayed correspondences match real parts: neither power has zero real part.

Why are the axes independent? Nonreal powers keep the original axis lines. Alignment would send $(1,1,-1)$ by conjugation to a multiple of $(0,-\phi,-1)$ over $\mathbb Q(\sqrt5)$. Squared lengths would make $(\phi+2)/3$ a square there, impossible since its field norm $5/9$ is not a rational square. Over the reals one can align the axes and leave a whole circle of solutions. There is no uniform angular margin: even integer four-vectors approximate every direction after normalization.

No length of $A$ history distinguishes $q$ from $qr$: every endpoint acquires the same right factor. Likewise $B$ misses $q$ versus $lq$. When $3\mid n$, $r^n$ is real so $A$ is constant across inputs and the second ambiguity survives both readings; when $5\mid n$ the reverse holds.

**Do the two clocks have to start together?** No. Keep the norm and take one comparison of each kind on the same nonzero orbit $q_j=l^jqr^j$:

$$A_j=q_{j+5}q_j^{-1}=l^j A_0 l^{-j},\qquad B_k=q_k^{-1}q_{k+3}=r^{-k} B_0 r^k.$$

The first has period five, the second three. These are exact: $A_0=qr^5q^{-1}$ and $B_0=-q^{-1}l^3q$ have axes off the respective conjugating axes by the field argument above. Sampling each repeatedly at its own stride therefore gives two **constant** streams. Yet the pair equals $(A_t,B_t)$ for exactly one

$$t=6j+10k\pmod {15},$$

since $t$ must match $j$ modulo five and $k$ modulo three. At that tick conjugation by $q_t$ takes $r^5$ to $A_j$ and $-B_k$ to $l^3$. The same two-axis decoder works. **Without timestamps the pair identifies the orbit, not the present.** All 15 phases up to sign are possible by shifting the launch and both stamps together; $q_{t+15}=-q_t$. With the two residues one can undo $t$ ticks to get the launch up to sign. The common orbit is an assumption, not a synchronization test.

[Exact unit replay](../../../examples/pump_entry/icosian/units.rs): `cargo test --locked --offline --features experimental --example pump_entry icosian_relative_turns`.

**Root coefficients in and out.** `Icosian::from_roots(c, Chart::Root)` builds $x=\sum_{m=1}^4(c_{2m-1}u_m+c_{2m}\,t\,u_m)$; `Chart::Tick` builds $\bar x$ instead. In doubled root-chart components, $2u_1=2$, $2u_2=-\phi-i+(\phi-1)j$, $2u_3=\phi i+(1-\phi)j-k$ and $2u_4=2k$. After interpreting the stored words in the specified chart, `roots(chart)` inverts the basis expansion by back substitution on the doubled components $p$ of $x$:
$$g_3=\phi p_i+\phi^2p_j,\qquad g_2=g_3+\phi p_j,\qquad g_1=\tfrac12(p_1+\phi g_2),\qquad g_4=\tfrac12(p_k+g_3).$$
Since $g_m=c_{2m-1}+c_{2m}t$, the $\phi$ coefficient of $g_m$ is $c_{2m}$ and the sum of its two coefficients is $c_{2m-1}$. The halvings are exact on every element of the order, because the basis is unimodular.

For a signed example, take `v = [3,-1,0,2,-5,4,1,-2]`. `Icosian::from_roots(v, Chart::Tick)?.tick()?.roots(Chart::Tick)` returns the root coefficients of $Cv$. The [signed roundtrip witness](../../../examples/pump_entry/icosian/metric.rs) repeats this comparison for 30 ticks, back to `v`. It also roundtrips all 240 roots in both charts.

**Wrong chart: a different answer, not an error.** Store $u_2$ in the root chart: its coefficient vector is $(0,0,1,0,0,0,0,0)$. Ask for `roots(Chart::Tick)` on those same words and it returns $(-1,-1,-1,0,0,0,0,0)$, the coefficients of $\bar u_2$. Neither reading changes the stored state. Field conjugation, by contrast, changes the golden coefficients themselves and can take a tuple outside the order checked by `from_doubled`.

**Word limit: no answer in that chart.** For $x=2^{30}k$ the doubled $k$ coefficient would be $+2^{31}$ in the root chart (refused) and is $-2^{31}$ in the tick chart (fits). Conversion widens to `i128` before applying signs and summing, so only the final `i32` range matters. [`icosian_metric_root_charts_refuse_only_the_stored_word`](../../../examples/pump_entry/icosian/metric.rs) checks both the successful wrong-chart read and this boundary.

## Can eight signed readings recover the state?

Yes, if the clock, reference and starting phase are marked. Fix the reference quaternion **1** while $q$ advances in `Chart::Tick`. With root squared length $Q(q)=2f(N(q))$, polarization gives the signed reading
$$y_k=(1,q_k)=\frac{Q(q_k+1)-Q(q_k-1)}4,\qquad q_k=l^k q r^k.$$
There is no need to store either displaced state: if the doubled real component of $q_k$ is $a+b\phi$, `unit_reading()` returns $a+b$. Holding the reference fixed matters: if it moved with the state, their pairing would be constant. The two norm ports alone cannot distinguish $q$ from $-q$ at **any** tick.

In the ordered root coordinates $v$ above, let $G$ be the root Gram matrix, $C$ the marked lap, and $O_k=e_1^T G C^k$. Stacking these rows oldest first gives $y=Ov$:

```text
 2  0 -1 -1  0  0  0  0
 0  1  0  0  0  0 -1 -1
 1  0  0  0 -1 -1  0  1
 1  1 -1 -1  0  1  0 -1
 0  0  0  1  0 -1 -1  0
 1  0  0 -1 -1  0  1  0
 0  1 -1  0  1  0 -1  0
 0 -1  1  0 -1  0  0  0
```

The rows are rationally independent: a relation of degree less than eight would give $e_1^T G\,p(C)=0$, but every nonzero such $p$ is coprime to the irreducible $\Phi_{30}$, so $p(C)$ is invertible. Independence alone would not establish integral recovery. In this marking **$\det O=-1$**, so the image index is one: every integer eight-tick tape names one lattice point. If $B$ takes root coefficients to doubled tick-chart components, the exact decoder is $B O^{-1}$. [`Icosian::from_unit_readings`](../../../src/experimental/icosian.rs) stores that matrix and checks only the final eight words. This is a statement about the integer lattice; a decoded state or a later iterate can exceed the stored range.

For example, the signed root vector $(3,-1,0,2,-5,4,1,-2)$ gives $(4,0,2,6,-3,7,-7,6)$. Seven readings do not suffice: $(-1,-1,-1,-1,-1,0,-1,0)$ gives seven zeros followed by one. A ninth reading must satisfy $y_8=-y_0-y_1+y_3+y_4+y_5-y_7$ by $\Phi_{30}(C)=0$. A mismatch rules this marked clock out; a match is evidence only for that window, not a guarantee about future readings. The [exact test](../../../examples/pump_entry/icosian/metric.rs) obtains the rows independently from the reflection product and from actual quaternion ticks. No phase-insensitive power reading or unknown-rank inference is assumed.

## Which missing ticks still let us detect or correct a bad reading?

For the same marked clock, **eight** well-chosen readings recover a clean state, **nine** can also detect one error, and **any fourteen** can correct one. Positions are known within ticks 0 through 14. Unlike a [sum of golden and plastic histories](../recurrences/repair.md#restore-one-reading), this clock checks a grid.

Put $z_t=(-1)^t y_t$ at row $t\bmod3$, column $t\bmod5$. These are exactly the integer arrays whose rows and columns sum to zero. Indeed $-C$ has primitive fifteenth roots as eigenvalues, so sums along steps of three and five vanish by the geometric series. Conversely the first eight entries give an integer state as above. The other seven positions join the three rows to the five columns in a tree. At a leaf the sum forces the missing value. Remove that edge and repeat: the array must be the state's tape.

Draw one edge per gap. With $e$ gaps and $c$ components including isolated vertices the invisible rank is $e-8+c$: choose values freely off a spanning forest, then solve on its $8-c$ edges by the same leaf rule. The last equation per component checks consistency. Thus clean recovery needs a forest. Exactly $3^4 5^2=2{,}025$ of the $\binom{15}{8}$ eight-read masks work, one per spanning tree of $K_{3,5}$. Avoiding rectangles alone misses six-cycles.

**One unknown bad word.** The least number of retained positions separating distinct states is the least number retained on any simple cycle. A nonzero difference has no leaf in its support, so contains a cycle. Alternating $+1,-1$ around that cycle attains the bound. Detection needs distance two; correction needs three, since at distance two a tape taking one differing word from each state is one error away from both.

- A path of three missing edges closes a rectangle with at most one retained edge. Without such a path the gaps are disjoint stars and isolates, and every cycle retains at least two edges: with one, the rest of the cycle would be a path of three or more gaps. Not half: missing $r_0c_0,r_0c_1$ and $r_1c_2,r_2c_2$ leaves two of the six-cycle $r_0c_0r_2c_2r_1c_1$. At most six edges can be missing: no spanning star exists. With six, exactly two stars cover all vertices. One row and one column must be their centres, each joined to all opposite vertices except the other centre. That gives exactly **15** nine-read detectors.
- Any two missing edges share a rectangle, even if they share a vertex. With just one gap every cycle retains at least three edges. Promising a root does not lower either threshold: [enumerating the 240 roots](../../../src/experimental/icosian/tape/tests.rs) finds **all 30 rectangles** as exact supports of differences of two root tapes. This argument needs no assertion about six-cycle supports.

[`tape::restore`](../../../src/experimental/icosian/tape.rs) assumes exact retained words. `tape::correct` allows one fault. Add each observed $z_t$ to its row and subtract it from its column. Sum within each gap component: the unknown flows cancel. A bad edge between components gives two opposite nonzero sums. The row end gives the signed excess in $z$; undo the alternating sign to get the error in $y$. Parallel candidates leave the location open. An edge within a component can hide a fault even with all sums zero. The decoder refuses ambiguity or inconsistency before checking storage range. Multiple faults can imitate a single one.

**What changes after the next receipt?** Leave ticks 1 and 10 open. An excess at 0 could instead be a fault at 6: the four positions form a rectangle. Receiving 10 correctly settles it. In the [delay-six plastic blend](fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell), take the $\Phi_{30}$ part, not the unity mode. Its [golden readout](fold.md#which-clock-reads-negative-inverse-golden) is $L y_t=y_{t-3}+y_{t+3}$ with $y_{t+15}=-y_t$ and $L^2=L+I$. Subtracting an excess $h$ at 0 revises just two stored readouts: $-h$ at 3 and $+h$ at 12. This does not change a signal already sent or give the bare plastic cubic a golden frequency.

### When seven readings suffice

**Exact count, with a root promise.** For each pair of the 240 roots mark the times at which they agree. A set of observations fails to distinguish the roots exactly when it is a subset of one of those marks. The [mask replay](../../../src/experimental/icosian/tape/tests.rs) finds **135** separating sets of seven ticks and none smaller. Seven consecutive ticks fail. One success is $0,1,2,4,6,7,8$: one fewer reading, but one tick later than the eight consecutive readings. Without the promise these seven still hide a lattice direction. This count is for positions chosen in advance. It makes **no claim** about six adaptively chosen probes.

**Keep the incomplete lap.** Suppose the first six of those seven readings leave several roots possible and tick 8 is missing. At tick 23 use $y_{23}=-y_8$ to test the survivors. A match identifies one original root **if the marked clock continued**. A reading outside the surviving set refutes that hypothesis. A switch during the gap to another survivor's trajectory looks exactly like that trajectory all along. Neither success nor refusal changes the earlier observations.

### Squared length from the tape

The sum of squares of the readings is not the squared length. It takes values $4,6,8,10$ on $30,60,90,60$ roots respectively, all of squared length two. With the alternating signs above, put $c_j=\sum_{t\bmod15}z_tz_{t+j}$. For **any** state in the marked chart,

$$15Q=17c_0-8c_1-14c_2+12c_3.$$

**Proof.** Write $D=-C$, $r=1$ and $b_i=D^{-i}r$. Then $z_i=(b_i,x)$ for state $x$. The first eight probes span by the eight-reading inverse. Since $D$ is an isometry, the Gram matrix $M$ of the fifteen probes is circular. Its first row is the signed tape of $r$ after alternating signs. For the circular shift $X$ and $S_j=X^j+X^{-j}$ this gives $M=2I+S_2-S_3-S_5$. Multiplication and reduction by $\Phi_{15}$ give

$$(2+S_2-S_3-S_5)(17-4S_1-7S_2+6S_3)\equiv15\pmod{\Phi_{15}(X)}.$$

Every tape satisfies $\Phi_{15}(X)z=0$ since $\Phi_{15}(D)=0$. Write $x=\sum_i w_i b_i$, so $z=Mw$ and $Q=w^\top z$. For the second factor $B$, $MBz=15z$. Therefore $z^\top Bz=15Q$, giving the formula since $z^\top S_jz=2c_j$. The replay checks all roots, the eight basis vectors and their pair sums. The coefficients depend on the reference. A reversed copy of the tape gives the same correlations, not a second measurement.

Run `cargo test --locked --offline --features experimental --lib icosian::tape`.

## Can two integral inputs share half their energy?

Take the input $(1+i,0)$. The marked gate sends it to $(1,1)$: each output has half the input energy, and the two **signed** outputs together recover $(1+i,0)$. Replace the input by $(1,0)$ and neither output is admitted. A minimum root cannot give two lattice points of half its energy.

**Which inputs fit?** Let $L$ be the icosian order and $d=1+i$. Both the gate and its inverse multiply on the **left**:
$$B(a,b)=\big(d^{-1}(a+b),\,d^{-1}(a-b)\big),\qquad B^{-1}(y,z)=\big(d(y+z)/2,\,d(y-z)/2\big).$$

Since $d^2=2i$ with $i$ a unit, $2L\subset dL$: the sum and difference agree modulo $dL$. Both outputs are integral exactly when $a-b\in dL$. Their difference is $(1-i)b=d(-ib)$, so the inverse also starts with a matched pair. In both real embeddings $N(d)=2$; multiplication by $d$ scales eight lengths by $\sqrt2$. Thus $[L:dL]=16$, also the index of the admitted pairs in $L^2$ by the surjection $(a,b)\mapsto a-b\bmod dL$.

`Icosian::half_share` and `Icosian::undo_half_share` return both ports or neither. `Unmatched` means the residues differ, as for $(1,0)$. `OutOfRange` is different: take $m=2^{30}-1$ and the matched inputs $(md,-md)$. The sum port is zero, but the difference port $2m$ needs a doubled word $4m$ outside `i32`; the caller does not receive even the zero port. A large intermediate sum alone is not a refusal. [`matched_icosian_pairs_split_in_half_without_rounding`](../../../examples/pump_entry/icosian/units.rs) checks both refusal paths, signed recovery and all 256 classes modulo $2L$.

**What is conserved?** The two energies are $\|a+b\|^2/2$ and $\|a-b\|^2/2$ in the trace metric. Their sum is the input energy; equal inputs cancel the difference port and opposite inputs cancel the sum port. Equal sharing is guaranteed for an admitted isolated input, not for every pair. Nor does conservation imply commutation: on $(1,1)$, balance then tick gives $(l(1-i)r,0)$, while tick then balance gives $((1-i)lr,0)$. The signed outputs differ because $l$ has a nonzero $j$ component; the energies agree.

Both paths stay at rank eight. To [sort four of eight modes](fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell), keep the marked projections. To [count half a lattice](../rank-sixteen.md#what-does-it-mean-to-share-half-a-lattice), count the two cosets of the common sublattice. To [send a signal through a shared middle](../ladder/lattice.md#a-relay-using-the-shared-four-coordinates), specify the coupling and update order. None of those operations implies equal output energies.

## What changes if we move the weight?

For $\lambda_{a,b}=(a+b\phi)/\sqrt5$ keep the metric $2\operatorname{Tr}(\lambda_{a,b} N)$. In the small window $-3\le a\le1$, $1\le b\le2$, retain only positive weights in both embeddings. The determinant on the same integer basis is $D^4$, $D=b^2-ab-a^2$: the Gram change multiplies each real four-space by its weight ratio, whose product is $D$. All retained forms are even. For $D>1$, $\operatorname{Tr}(\lambda_{a,b}N)\ge2\sqrt{D\,\operatorname{Norm}(N)/5}>1$ on nonzero vectors, so they have no norm-two roots.

| $(a,b)$ | Gram determinant | Norm-two root system |
|---|---:|---|
| $(-1,1),(0,1),(-3,2),(1,2)$ | 1 | $E_8$ (positive even unimodular in rank eight) |
| $(-2,2),(0,2)$ | 256 | empty |
| $(-1,2)$ | 625 | empty |

**GA card.** The scalar square of a grade-one vector sums the weighted squares on the two orthogonal four-planes; polarizing gives the signed product. The weights are metric coefficients, not probabilities. The conjugate twist is isometric via $q\mapsto\phi q$, since $\lambda' N(\phi q)=\lambda N(q)$. In the [three-icosian construction of Leech](../ladder/lattice.md#glue-three-blocks-do-not-just-stack-them) the trace acts on the normalized Hermitian norm of a **glued triple**. The twist alone supplies neither the two ideal congruences nor the [Golay octad alignment](../leech/octad.md). Varying a weight cannot change rank eight to 24.

Replay: `cargo test --locked --offline --features experimental --example pump_entry icosian_metric`.

## Do relative rotations in both frames suffice after restart?

**Three centers can settle it. Four spanning all of quaternion space can still fail.**
Suppose the log kept [rotations, not signed rotors](../../research/cameras/algebra-atlas.md):
$p_i$ and $-p_i$ give the same $R_i\in SO(3)$ by conjugation. Use unit lifts of
the live centers. On a connected tree read both
$$A_{ij}=R_iR_j^{-1},\qquad B_{ij}=R_i^{-1}R_j.$$
These compare the same poses in two frames, not just the two directions of
one edge. Multiply along paths to get every pair in each convention.

**Decoder.** Find a center $j$ with two neighbors $i,k$ for which $B_{ji},B_{jk}$
turn through angles strictly between zero and $\pi$ about nonparallel axes.
Then $R_j$ carries those two **directed** axes to the axes of $A_{ij},A_{kj}$:
$R_j B_{ji} R_j^{-1}=A_{ij}$. Two directions and their cross product fix
$R_j$; now $R_i=A_{ij}R_j$. The triple can be chosen after path products,
not necessarily before taking measurements.

**Why failure to find a triple is decisive.** The $A$ readings allow exactly
$R_i\mapsto R_i U$ with a common rotation $U$. The $B$ readings require $U$
to commute with every $B_{ij}$. A nonidentity such $U$ exists exactly when
all $B_{ij}$ preserve one unoriented line: use the axis of $U$ in one
direction and the [half-turn](../../research/cameras/half-turns.md#one-half-turn-aims-an-arrow-two-orient-a-frame)
about the line in the other. This changes the next $A_{ij}$ for some local
command $R_i\mapsto R_i C$: choose $C$ not commuting with $U$.

In four real coordinates the obstruction is precisely **two perpendicular
planes whose union contains all the lifts**. Multiply on the left by
$\bar p_1$. Rotors preserving a line $n$ commute or anticommute with its
pure unit, so lie in $\operatorname{span}(1,n)$ or its perpendicular.
Conversely, after this multiplication the plane containing $p_1$ contains
$1$, so both planes preserve the same line. To see why the decoder finds
every other case, merge duplicate poses and join nonorthogonal lifts.
An edge means a nonidentity, non-half turn since
$\operatorname{Re}(\bar p_j p_i)=p_j\cdot p_i$. Two incident edges give the
required axes unless their three lifts span one plane (multiply by
$\bar p_j$). Without a witness, adjacent edges therefore span the same
plane throughout each component. Distinct components are orthogonal, so
their spans, each of dimension at most two, fit into two perpendicular planes.

**One command that exposes the loss.** Start at $(1,i,j,k)$. All relative
rotations are coordinate half-turns or identities. Exactly four common
rotations survive: the proper diagonal sign changes. With signed products,
commuting with $i,j$ would leave only $\pm1$, the same rotation. Turn the
first center on the right by $d=(1+i+j+k)/2$. The four possible first
centers $u=1,i,j,k$ give four different changes $u d\bar u$ to the world
reading against any unchanged neighbor: the real part stays positive and
the vector signs differ. After the turn the first center and the next two
pass the decoder. No outside measurement was assumed before the command.
Replay `cargo test --locked --offline --features experimental --lib hopf_rotation_restart`.

## What does a tap see if two quaternion centers share one unit?

Here \(p,q\in\mathbb H\) are **independent coordinates with one shared constraint**, \(|p|^2+|q|^2=1\). This is \(S^7\), not the two separately normalized centers \(S^3\times S^3\), nor the linked field embeddings of an icosian. The extra variable is the share of the total norm; a center of zero share has no orientation. Use the standard quaternionic Hopf fibration ([McEnroe, §2.2](https://math.uchicago.edu/~may/REU2015/REUPapers/McEnroe.pdf)); our projective line uses a **right** action rather than the reference's left action.

The tap reads \(H(p,q)=(w,h)=(2p\bar q,|p|^2-|q|^2)\). Its five real coordinates obey
\[
|w|^2+h^2=(|p|^2+|q|^2)^2=1.
\]
It reads the relative orientation and both shares \((1\pm h)/2\), but not a common unit right turn: \(H(pu,qu)=H(p,q)\). This is **all** it forgets. When \(q\ne0\), the ratio \(r=w/(1-h)=pq^{-1}\) fixes \(p=rq\) and \(|q|^2=1/(1+|r|^2)\). Any other \(q'\) of that norm differs by a unique unit right factor \(q^{-1}q'\), which must act on \(p\) too. Every finite \(r\) occurs by taking \(q=(1+|r|^2)^{-1/2}\). At \(q=0\) the tap is the remaining pole, and all unit \(p\) give the same reading. Thus the full state is on \(S^7\), the readout on \(S^4\), and each fiber is \(S^3\).

Swap centers and the tap becomes \((\bar w,-h)\). In the ratio chart this exchanges \(0\) and infinity and otherwise sends \(r\) to \(r^{-1}=\bar r/|r|^2\), **not** Euclidean radial inversion \(r/|r|^2\). For \((p,q)=(3i,4j)/5\), the reading is \((-24k/25,-7/25)\); the ratios before and after swapping are \(-3k/4\) and \(4k/3\). Nothing is singular in the five-coordinate tap. The swap is an operation on this chosen pair, not an assertion that a ladder tick implements it.

**GA card.** The quaternion product is the even Euclidean 3D geometric product, with quaternion conjugation given by reversion. In \(p\bar q\) the adjacent \(u\bar u=1\) cancels on a common right action; there is no such cancellation for two independent turns. Replay `cargo test --locked --offline --features experimental --lib hopf_relative_tap` for the exact rational pair, the two poles, a common non-real unit and a one-center control.

## Can the current reading predict the next one after a turn?

Suppose the controller prescribes unit **right** multipliers \((a,b)\), so the next centers are \((pa,qb)\). Write \(c=a\bar b\). The shares stay fixed and the next cross term is \(2pc\bar q\). The same initial reading also allows \((pu,qu)\) for any unit \(u\); that representative gives \(2p(uc\bar u)\bar q\) after the same command. When both centers are nonzero, cancel \(p\) and \(\bar q\): prediction from the tap alone is possible exactly when \(uc\bar u=c\) for every unit \(u\). Commuting with both \(i\) and \(j\) forces a quaternion to be real. Thus the only passing unit values are **\(c=\pm1\)**, and the update on the reading is \((w,h)\mapsto(\pm w,h)\). At either pole \(p=0\) or \(q=0\), every pair of turns leaves that reading fixed; this exception does not give a rule for the whole sphere.

For example, \((3,4)/5\) and \((3j,4j)/5\) both read \((24/25,-7/25)\). Turn **only the first center on the right by \(i\)**. Their next cross terms are \(24i/25\) and \(-24i/25\), respectively. The tap did not retain how the prescribed axis sits in the common frame; predicting that turn needs frame information beyond the tap. Merely picking a representative is not measuring a reference.

By contrast, fixed **left** multipliers \((ap,bq)\) give \((a w\bar b,h)\) for every pair of units: the hidden common right turn cancels between the centers. This uses the controller's specified left operations, not a new orientation measurement. The [exact Hamilton-product replay](../../../src/experimental/icosian/hopf.rs) `hopf_predicting_prescribed_center_turns` compares both orders, the two signs, and the poles. No physical actuation is inferred.

### How much orientation must survive for the next turn?

**Keep the image of the requested axis, not a whole representative.**
For a fixed menu of right turns, let $c=a\bar b$ as above. In a
chart whose nonzero denominator has unit direction $g$, the unknown
factor in the next tap is $g c\bar g$. Its real part is already known.
Two equal-tap states agree on every command exactly when their
conjugations agree on the span of the menu's imaginary parts: the
nonzero left and right factors in the cross term cancel. A real menu
needs no orientation. One nonreal direction needs its **directed**
image; rotations about that direction still agree. Two nonparallel
images determine the rotation, since they also determine their cross
product. The common sign $g\mapsto-g$ remains invisible to every such
turn.

For a known binary query at save time, store one answer bit where the
answer is separated from its threshold. For a late query, compare the
four starts $(3u,4u)/5$, $u=1,i,j,k$, with one shared initial tap.
Right-turn only the first center by $i$ or $j$, then ask the sign in the
corresponding component. In that order the two answers are
$(+,+),(+,-),(-,+),(-,-)$. By the
[answer-profile count](../../proofs/acquisition.md#how-many-answer-bits-must-survive-a-restart),
two bits suffice and are necessary for this late choice of sign on this
family, not for arbitrary orientations or exact forecasts. The initial
tap alone determines neither sign; the saved bits need a stronger read.

**Carry the frame through a change of chart.** Use the larger-magnitude
denominator. In the $q$ chart, write $(p,q)=(r,1)q$ with
$r=w/(1-h)$; in the $p$ chart use $(p,q)=(1,s)p$ with
$s=\bar w/(1+h)$. If a tracked direction has image $v$ and a new
denominator is the old one multiplied on the left by $k\ne0$, update
$v$ to $kvk^{-1}$. This covers recharting and a real two-center mixing:
apply the mix to the two chart coefficients to obtain $k$ at the new
denominator. For a right turn $d$ of the denominator, instead look up
the transported image of $d t\bar d$ for the tracked body direction $t$.
If it leaves the tracked span, a known current step can still lose a
future prediction. For example a common right $(1+k)/\sqrt2$ preserves
the tap but changes which body direction must have been saved to
predict a following $i$ turn. At either pole every independent right
turn is invisible; an equivariant mix can leave the pole, after which
orientation matters again. Bind saved directions to continuing
identity and command history; a matching tap after restart cannot
vouch for that binding.

**Pay for the decision margin.** For two equal taps the tagged reading
$(\cos\alpha\,H(P),\sin\alpha\,P)$ separates the full representatives
by $|\sin\alpha|\|P-P'\|$. Error balls of radius $e$ are disjoint only
when the separation exceeds $2e$; touching does not distinguish.
This tagged reading may distinguish even a sign that none of the
proposed turns needs. The prediction has a different scale: the
same separation in the transported relative turn gives a cross-term
gap multiplied by $2|p||q|$. With a fixed error bound on the predicted
component, withhold a sign at or within that bound. In the replay an
axis reversal at shares from $(3,4)$ separates signs at error $1/8$;
the same reversal at $(1,64)$ does not, although a reading at error
$1/64$ suffices. A large tagged separation is no clearance for a
small next-turn margin. No blend adds a physical dimension.

The [native replay](../../../src/experimental/icosian/hopf/transport.rs)
steps both charts and checks every reading against the full pair.
Its [cost control](../../../src/experimental/icosian/hopf/transport/noise.rs)
uses a fixed `/5` representative with eight signed byte numerators,
packed sign bits occupying one byte, and common binding charged equally
where used. At the chosen modeled prices of two per legally obtainable
fresh sign read and one per retained byte, one fresh query costs two
versus three to prepare and keep its answer. For three queries selected
from two known axes after restart it costs six to reread, five to
prepare and keep both signs, and at least eight to keep the full
representative. A fresh read here is a separately available
next-component measurement, not permission to run an irreversible
turn to find out. The prices, finite family and error bound are inputs,
not a performance claim. An unresolved read or a broken binding is
not a cheap answer.

Replay `cargo test --locked --offline --features experimental --lib hopf_transport`.

## Can a relative history tell which side turns?

**Four consecutive signed taps predict the rest, but even the entire history cannot tell left from right.** Assume each center repeats its own unknown fixed unit turn, both acting on the same side. Away from the poles, right turns give
\[
w_n=2p a^n\bar b^n\bar q=A^n w_0\bar B^n,\qquad
A=pap^{-1},\quad B=qbq^{-1}.
\]
These are exactly the histories of fixed left turns \(A,B\): the change of factors is invertible for each start. Swapping object and observer conjugates \(w_n\), negates the share difference and exchanges \(A,B\). It supplies no extra measurement.

To forecast, form \(r_n=w_{n+1}w_n^{-1}\). Then \(r_{n+1}=A r_n\bar A\). If the imaginary parts of \(r_0,r_1\) are independent, their images in \(r_1,r_2\) determine the rotation: the cross product gives its third axis. Apply it repeatedly and recover \(w_{n+1}=r_n w_n\). Otherwise those equal-length imaginary parts agree or alternate in sign forever, so three taps suffice. Four can be necessary: from equal positive centers take
\[
(a,b)=(i+k,1+j)/\sqrt2\quad\text{or}\quad(1-j,k-i)/\sqrt2.
\]
Both read \(1,i,j\), then \(k\) versus \(-k\).

**Intervene without changing the current tap.** Take the intervention time as the new zero. Replace \((p,q)\) by \((pu,qu)\) once for a known unit \(u\), then resume the same turns. Compare with the uninterrupted forecast. Left turns never notice. For right turns the tap after \(m\) steps changes exactly when \(u\) fails to commute with \(c_m=a^m\bar b^m\). In the uninterrupted run,
\[
p c_m p^{-1}=w_m w_0^{-1}=r_{m-1}\cdots r_0.
\]
Thus in the independent case **any nonreal shared right turn exposes right action within two steps**: a unit commuting with both \(c_1,c_2\) would conjugate under \(p\) to one commuting with \(r_0,r_1r_0\), hence with both \(r_0,r_1\). Only real units do that. In the example \(u=i\) leaves the first \(i\) alone but sends \(j\) to \(-j\) at step two.

In the collinear case all \(c_m\) lie in one complex plane. Its axis can hide any one chosen intervention: replacing \(p,q\) by \(pt,qt\) and \(a,b\) by \(\bar t a t,\bar t b t\) rotates that axis arbitrarily without changing the history. Two separate trials from the same start with \(u=i,j\) catch every nonreal \(c_1\) on the first step of at least one trial. For \(a=\pm b\) every \(c_m\) is real; at a pole the cross term is always zero. Neither case can be separated this way. Exact replay: `hopf_forecast_and_shared_turn` in the [Hamilton tests](../../../src/experimental/icosian/hopf.rs).

## How many relative taps do several centers need?

Retain the squared share \(s_i=|p_i|^2\) of each labelled quaternion center, with \(\sum_i s_i=1\). Read \(w_{ij}=p_i\overline{p_j}\) on an oriented edge (half of the cross term in the two-center tap above). Edge reversal gives \(\overline{w_{ij}}\). On the nonzero support set \(R_{ij}=w_{ij}/s_j=p_i p_j^{-1}\), so \(R_{ji}=R_{ij}^{-1}\). A path ratio multiplies in label order: \(R_{ij}R_{jk}=R_{ik}\); commuting the factors generally changes the result.

Choose a root \(r\) in each connected component and set its representative to the positive scalar \(\sqrt{s_r}\). On a spanning tree, recover a child \(i\) from its parent \(j\) by \(p_i=R_{ij}p_j\), using the inverse ratio when reading the edge backwards. Every other representative with the same reads and shares differs by one common **right** unit in that component: the alternative root has the same norm, so it is \(\sqrt{s_r}u\), and propagation multiplies every recovered value by the same \(u\) on the right. Conversely these independent component turns preserve all supplied reads. On \(m\) live centers with \(c\) components it takes \(m-c\) pair taps to span the components; only a connected live graph gives one common ambiguity, which requires at least \(m-1\) taps.

A redundant edge checks consistency. First check \(|w_{ij}|^2=s_i s_j\) on each measured edge; then the ordered ratios around each fundamental cycle must multiply to \(1\). This is sufficient as well: reconstruct on the tree, and each closing edge follows from its cycle product. A failed cycle does not locate the bad edge. For example, negating just one ratio of a consistent triangle preserves each magnitude but makes the loop \(-1\); negating any one of the three observed ratios now restores closure. A zero center has no orientation and must be deleted before choosing the tree. A path with a silent middle center returns two zero cross terms even when both end centers are live; a direct tap between the ends restores their relative orientation.

Replay `cargo test --locked --offline --features experimental --lib hopf_` for the tree, loop and silent-middle cases. [Three chosen reflections or five fixed ones](reflections.md) can recover the hidden orientation up to sign. These are prescribed measurements, not an endogenous clock.

## What does reading both multiplication orders buy?

**Three real-linearly independent centers suffice to predict every prescribed turn. Two free centers never do.** Keep the shares and read both \(w_{ij}=p_i\bar p_j\) and \(v_{ij}=\bar p_j p_i\) on a tree connecting at least two live centers. These are signed quaternions, not rotations taken up to sign. Conjugating every center exchanges the two readings up to conjugation. Merely swapping the endpoints of the first reading gives \(\bar w_{ij}\), not the second measurement.

Under \(p_i\mapsto p_i a_i\) with known unit factors, \(v'_{rs}=\bar a_s v_{rs}a_r\) is automatic. The other reading \(w'_{rs}=p_r c\bar p_s\), \(c=a_r\bar a_s\), is predictable **exactly when \(c\) belongs to the real algebra generated by the measured \(v\)'s and 1**:

| Imaginary parts of the \(v\)'s | Remaining common right units | Predictable \(c\) |
|---|---|---|
| All zero | All | \(\pm1\) |
| One line with unit direction \(n\) | Unit circle in \(\mathbb R+\mathbb R n\) | That same circle |
| Two nonparallel directions present | \(\pm1\) | Every unit |

Indeed the tree leaves \(p_i u\), which replaces each \(v\) by \(\bar u v u\). Thus \(u\) must commute with every \(v\), and prediction requires \(u c\bar u=c\) for every remaining \(u\). Two quaternions commute exactly when their imaginary parts have zero cross product. The first two rows together mean the centers lie in some real plane: if all \(v\)'s lie in one complex slice, propagate \(p_i=p_j v_{ij}/s_j\) from the root. Conversely left multiplication by the inverse root sends such a plane to one containing 1, a complex slice, scaling the \(v\)'s by a common positive factor.

**Compute without fixing the frame.** For nonparallel imaginary parts, \(1,v_{ij},v_{kl},v_{ij}v_{kl}\) form a real basis because the product supplies the missing cross direction. Expand \(c\) in that basis (just the first one or two entries in the other cases). Use the path ratios above to fill missing \(w\)'s, then extend linearly from
\[
p_r 1\bar p_s=w_{rs},\quad
p_r v_{ij}\bar p_s=w_{rj}w_{is},\quad
p_r v_{ij}v_{kl}\bar p_s=w_{rj}w_{il}w_{ks}.
\]
Replay `cargo test --locked --offline --features experimental --lib hopf_both_orders`: a common right \(i\) is invisible until the third center supplies a transverse axis, yet it changes a forecast on the original edge.

## When can six octonion pairs miss a turn?

**Five real-linearly independent centers always suffice. Four can agree on all six pairs and give opposite answers to the same command.** Use ordinary real octonions in a fixed chart, not the split algebra. Keep each squared length and both signed products \(w_{ij}=x_i\bar x_j,\ v_{ij}=\bar x_j x_i\) on **every** pair. Quaternion path cancellation need not hold. Recovering the centers up to one common sign settles every such reading after prescribed real-linear operations, not an absolute signed output.

At rank at least three, the only obstruction is that all centers lie perpendicular to a single quaternion subalgebra \(H\). Here is a test using only the readings. Their real parts give the Gram matrix, so take real combinations to form an orthonormal basis of the span and compute its pair tables by bilinearity. Write these basis elements as \(x_i=a_i+Y_i\) with \(Y_i\) imaginary. Then
\[
P_{ij}=\tfrac12\operatorname{Im}(w_{ij}+v_{ij})=a_jY_i-a_iY_j,\qquad
\tfrac12(v_{ij}-w_{ij})=Y_i\times Y_j.
\]

**Some real part.** For distinct indices, \(|P_{ij}|^2=a_i^2+a_j^2\) and \(P_{ik}\cdot P_{jk}=a_i a_j\). Three pair sums separate the squares, so the real parts are known up to common sign. Choose that sign and rotate the basis to put them all on the first axis. Then \(P_{j1}/a_1=Y_j\) for \(j>1\). The crosses with \(Y_2,Y_3\) determine \(Y_1\): each cross map kills only its own line.

**All pure.** For each orthonormal basis triple \(x,y,z\), the products \(A=xy,B=yz,C=zx\) are known by negating the corresponding \(w\)'s. The Moufang identity gives
\[
AB+C=(yx)(zy)+C=-yCy+C=2\langle y,C\rangle y.
\]
Any nonzero result gives \(y\) up to sign by normalization, then every \(x_i=-y(yx_i)\). If all vanish, the alternating form \(\langle xy,z\rangle\) vanishes on the span. Take any such triple: \(A,B\) are perpendicular imaginary units and \(C=-AB\), so the entire span is perpendicular to \(H=\operatorname{span}(1,A,B,C)\). This leaves at most four dimensions.

**What stays hidden?** Choose a unit \(\ell\perp H\) and write \(x_i=d_i\ell\). By [ordinary octonion doubling](../representations.md#what-does-the-same-word-read-on-ordinary-octonions), \(w_{ij}=\bar d_j d_i\) and \(v_{ij}=\bar d_i d_j\). The readings leave exactly a common left quaternion unit \(d_i\mapsto u d_i\): choose one live coefficient of the right length and division fixes the rest. For instance, take coefficients \((1,i,j,k)\) versus their left multiples by \(i\). Right-multiply only the first center by \(\ell\). The first \(w_{12}\) becomes \(i\ell\), the second \(-i\ell\), with unit lengths throughout.

**Link another clock.** At the same tick take one unknown \(y=h+d\ell\), \(h,d\in H\), **outside** this four-space (\(h\ne0\)). Three comparisons to independent centers suffice, in just one order:
\[
x_i\bar y=\bar d d_i+(d_i h)\ell.
\]
The ratios \((d_i h)(d_1 h)^{-1}=d_i d_1^{-1}\) for \(i=2,3\) force the hidden \(u\) to commute with two nonparallel imaginary directions, hence \(u=\pm1\). One link then fixes \(y\) with the same sign. Two links can fail even in both orders: in the two lists above take \(y=j\) versus \(-k\). The first two links agree, the third differs. A calibrated nonzero \(y\) would need only one link; merely running another clock without comparisons supplies none.

[Exact pair replay](../../../examples/pump_entry/octonion/probes.rs): `cargo test --locked --offline --features experimental --example pump_entry octonion_pairs`.
