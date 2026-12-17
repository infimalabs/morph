# What forces the sixth turn in the Möbius–Kantor polygon?

Eight points and eight lines suffice. Number the points modulo eight and prescribe the triples $L_i=\{i,i+1,i+3\}$. The question is whether **these and only these** triples are collinear. The answer depends on the field: the last incidence forces a primitive sixth root in characteristic zero. It does not force the plastic cubic.

## The last line determines the field

In any realization with these incidences, no three of $0,1,2,5$ are collinear. Choose them as a projective frame, respectively $(1,0,0),(0,1,0),(0,0,1),(1,1,1)$. Here $ab$ denotes the line joining points $a,b$. Six joins and intersections now leave just one free coordinate:

| Point | Construction | Homogeneous representative |
|---|---|---|
| 3 | $01\cap25$ | $(1,1,0)$ |
| 4 | on $12$, distinct from its endpoints | $(0,1,t)$ |
| 6 | $34\cap05$ | $(t-1,t,t)$ |
| 7 | $16\cap02$ | $(t-1,0,t)$ |

The frame and distinctness exclude $t=0,1$. It remains to put $4,5,7$ on a line. Their determinant, in that order, is $-(t^2-t+1)$. No real $t$ works: $(t-1/2)^2+3/4>0$. Conversely both $t=(1\pm i\sqrt3)/2$ work: evaluating all 56 triple determinants in $\mathbb Z[\omega]$, $\omega=e^{2\pi i/3}$, gives exactly the eight specified zeros for each root. Thus complex conjugation exchanges two marked realizations with the same incidences.

On line $12$ take the coordinate $z/y$ of $(0,y,z)$. Points $1,2$ are $0,\infty$, and the auxiliary intersection $X=05\cap12=(0,1,1)$ is $1$. Thus in the [ordered cross-ratio convention](pump/unified.md#read-a-fixed-tick-from-four-points), $(1,2;4,X)=(0,\infty;t,1)=t$. The last line forces an **equianharmonic quadruple**, explaining the obstruction over the reals without choosing a frame. In characteristic three the polynomial is $(t+1)^2$: the equianharmonic value coincides with the harmonic value $-1$. This statement concerns the cross-ratio, not the field used below to label incidences.

**Which plastic identity is this?** It is precisely the second factor of [$X^5-X^4-1=(X^3-X-1)(X^2-X+1)$](ladder/star.md#plastics-quintic-adds-only-a-sixth-turn). A free history of the quintic can carry that independent six-tick mode; on the cubic history $T^5-T^4=I$ already holds, with no extra mode. The [six-tick repayment](../research/phase/salem/exchange.md) uses six equally spaced phases and widths on their grid. The [four-tick delayed edge](recurrences/steps.md#a-moving-face-and-bulk-from-one-history) instead uses $(T-I)T^4=I$. The incidence forces the *quadratic* clock, not repayment, and not a plastic action on these vertices. The real cubic field of the plastic root cannot contain this imaginary quadratic field.

## A punctured Hesse plane, not eight unrelated triples

For the role of the full nine-point pencil at rank nine, see the [del Pezzo and unity ladder](ladder/star.md#balance-the-dual-pair-rotation-unity-salem). Here the operation is deletion, not a change of lattice rank.

The nine flexes of a smooth complex plane cubic in Hesse form, with their twelve lines, have affine-plane incidence $AG(2,3)$; see [Artebani–Dolgachev, *The Hesse pencil of plane cubic curves*](https://ems.press/journals/lem/articles/12146). Delete the origin and its four lines. Here is an explicit correspondence, not just $9-1=12-4=8$: take $\mathbb F_9=\mathbb F_3[\alpha]/(\alpha^2+\alpha+2)$ and label the eight nonzero points by $\alpha^i$. These are distinct since $\alpha^4=-1$. Three distinct points of an affine plane over $\mathbb F_3$ are collinear iff their sum is zero. Now $1+\alpha+\alpha^3=0$, so each $L_i$ is a line. Those eight exhaust the deletion. The finite field labels the *incidences*; it is not the field of the complex coordinates above.

The point–line incidence graph is $GP(8,3)$. Write $8+i$ for line $L_i$. The outer ring in order is $(0,8,1,9,4,12,5,13)$; their respective spoke partners are $(15,3,14,2,11,7,10,6)$. Among the latter vertices precisely steps $\pm3$ are edges. The graph is cubic and bipartite. A 4-cycle would put two distinct points on two lines; $0,8,1,9,2,15,0$ attains girth six. For the graph viewpoint see Coxeter, *Self-Dual Configurations and Regular Graphs*, Bull. Amer. Math. Soc. **56** (1950), 413–455 ([bibliography](https://mathworld.wolfram.com/Moebius-KantorConfiguration.html)).

## Which group moves the polygon, and why is its period six?

Use column vectors over the Eisenstein integers. The following generators are complex reflections, not reflections in real hyperplanes:

$$A=\begin{pmatrix}\omega&1\\0&1\end{pmatrix},\qquad B=\begin{pmatrix}1&0\\-\omega&\omega\end{pmatrix},\qquad H=\begin{pmatrix}3&-2-\omega\\-1+\omega&3\end{pmatrix}.$$

Both preserve the positive Hermitian metric $H$ and have eigenvalues $1,\omega$. The orbit of the $A$-fixed vector $(1,1-\omega)$ has eight vertices. Reduction $\omega\mapsto1$ modulo $1-\omega$ identifies them bijectively with the eight nonzero points above. The affine complex determinant of two differences vanishes on exactly the prescribed triples. Realifying the orbit gives squared length 6, real inner product $-6$ with the antipode, and zero with every other vertex: it is four mutually perpendicular antipodal pairs, the vertices of a regular real 16-cell. A complex edge is not a real segment: its three vertices carry a [signed real triangle area](plastic/modes.md#when-does-one-complex-edge-have-real-area).

Closing the matrices under multiplication gives 24 distinct elements with 24 distinct reductions. The latter have determinant one and exhaust $SL(2,3)$, which has $(9-1)\cdot3=24$ elements. This is the full **complex-linear** polygon group: a symmetry fixing a vertex and an incident edge fixes its affine complex line pointwise (only rotations cyclically permute the three points by complex-affine maps). It also fixes the centroid at the origin off that line, hence fixes the whole plane. There are only 24 such flags. The identification is Shephard–Todd $G_4$, not the full real symmetry group of the 16-cell. See [Shephard–Todd, *Finite Unitary Reflection Groups*](https://www.cambridge.org/core/journals/canadian-journal-of-mathematics/article/finite-unitary-reflection-groups/4A59731DC35C3FEC99F39EB2C009FE3E) and [Coxeter, *Regular Complex Polytopes*](https://www.cambridge.org/gb/universitypress/subjects/mathematics/geometry-and-topology/regular-complex-polytopes-2nd-edition).

Why the **24 Hurwitz units**? In $SL(2,3)$ the matrices $I=\left(\begin{smallmatrix}0&1\\-1&0\end{smallmatrix}\right)$ and $J=\left(\begin{smallmatrix}1&1\\1&-1\end{smallmatrix}\right)$ square to minus the identity and anticommute. Their quaternion subgroup consists of the two central signs and all six trace-zero matrices, so is normal. The upper transvection of order three cycles its three noncentral sign pairs. This gives $Q_8\rtimes C_3$, also realized by $\{\pm1,\pm i,\pm j,\pm k\}$ and $-(1+i+j+k)/2$ acting by cyclic conjugation. The resulting 24 unit quaternions are the eight axial and sixteen half-integral signed units: the vertices of the 24-cell, or the $D_4$ roots up to scale and rotation. These are **group elements**; the polygon has eight vertices, not 24.

There is a reason for the common period beyond the tables of degrees ($4,6$ for $G_4$). The product $AB$ has trace $\omega$, determinant $\omega^2$ and eigenvalues $-1,e^{i\pi/3}$; its cube is $-I$. On the four antipodal real axes it is a signed permutation. Its underlying permutation has order dividing three but cannot be the identity (then its square would be the identity). It is therefore a 3-cycle and a fixed axis, both with negative sign product because its cube is $-I$. This is the signed-cycle type of a real $D_4$ Coxeter element: multiply the standard simple reflections in $e_1-e_2,e_2-e_3,e_3-e_4,e_3+e_4$ to see it. Permuting and resigning axes gives the same action, not just the same period. In real dimension four the exponents are $1,3,3,5$ modulo six. Squaring the lap to make a third turn **fixes** its two $-1$ directions; it does not give a fixed-point-free Eisenstein scalar structure on all four real dimensions. A complex-linear lap need not be scalar multiplication.

[Exact Rust witness](../../examples/phase_leftovers/kantor.rs): `cargo test --example phase_leftovers kantor`. The proof uses no tolerance for matrix closure, incidence, or real angles.
