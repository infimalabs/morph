# What survives inside the children?

Twist a partition of the unit ball shell by shell. The cuts move but both shares stay fixed. [Treat the ball as a space of rotations](#repeat-the-split-on-the-space-of-rotations) instead, and opposite boundary points name the same rotation. The shares now divide a different measure.

The starting solid is the closed unit ball. Give the smaller child a fraction $u=\phi^{-2}=0.381966011$ of its parent's inherited exterior and $v=\rho^{-3}=0.430159709$ of its parent's volume. Both fractions refer to the same child. “Inherited exterior” counts only the original sphere. Counting every new cut surface defines a different problem.

## The first failure and its repair

On a shell at radius $r$, give the northern region a fraction $f(r)=u+4(v-u)(1-r)$. The normalized shell-volume element is $3r^2\,dr$. Consequently $f(1)=u$ and the mean of $f$ over the bulk is $v$. The smaller child takes more of the inner shells than the outer shells. Applying exactly the same function of physical radius again inside it gives the left-left grandchild a fraction $E[f^2]=0.186430955$ of the original volume. The requested $v^2$ is 0.185037375. Their difference is a variance. The first selection changed the radial distribution seen by the second selection.

There is an exact recursive version. In a parent region $C$, let $F_C(r)$ be the fraction of its own volume lying at radius at most $r$. Feed $F_C(r)^{1/3}$ into the original profile. At the boundary this effective radius is one. For a bulk sample drawn inside the parent it has exactly the same radial law as a fresh uniform sample from the original ball. On each shell, cut the parent's existing latitude band at that fraction of its width in equal-area coordinates. This keeps both children inside the parent and proves both marginal conservation laws at every finite depth. At depth two the four bulk shares are $v^2,v(1-v),(1-v)v,(1-v)^2$, with the corresponding four exterior shares obtained by replacing $v$ with $u$. Middle words have identical measurements and distinct locations.

## Which dimensions belong to the construction?

* The solid retains Euclidean Hausdorff dimension **3**. Its exterior has dimension **2**. Every cell in this recursion reaches the exterior and arbitrarily close to the center, so even a very deep cell can span a whole radius. Narrow angular bands do not localize a three-dimensional point. More generally, in any partition that gives every cell a positive area of the original exterior, the cell containing the center has diameter at least one.
* At a fixed radius the address selects one latitude. As the radius varies, a nonpolar address traces a surface of revolution of dimension **2**. The two polar addresses trace rays. The ordering of the bands and the monotonicity of their profiles give rectifiable meridians. The countable collection of finite interfaces can be dense in the solid while their union still has dimension two.
* An observable with a genuinely fractional dimension comes from transporting a uniform bulk point **along its address** to the outer sphere and keeping its longitude. The angular address has plastic branch probabilities on intervals with golden lengths. Its typical latitude dimension is $[-v\log v-(1-v)\log(1-v)]/[-v\log u-(1-v)\log(1-u)]$. Adding longitude gives **1.992952893**. The transported measure has full support on the sphere. Its mass is singular with respect to ordinary surface area. Direct radial projection of the same original bulk gives uniform area and dimension two. The choice of what is kept during projection is observable.
* On the abstract binary tree one can choose entirely different distances. Square-root area as cylinder diameter gives dimension two, cube-root volume gives three, and their geometric mean gives 2.395888554. This is a separately defined metric, with no implication that straight-line distances in the ball have changed. [Address metrics and counts](spectral.md)

### The cost of making new surface

Suppose the pieces have finite perimeter and their interfaces partition regularly, as in these finite-stage examples. Every new interior interface contributes one area to each neighboring piece. Total child perimeter is the original exterior plus twice the accumulated interface area. The Euclidean isoperimetric inequality bounds each cell's perimeter from below by the sphere perimeter at that cell's volume. Sum those bounds at depth $n$. If $S$ is the original sphere area and $I_n$ the area of the interior interfaces counted once, then

$$1+2 I_n/S \ \ge\ [v^{2/3}+(1-v)^{2/3}]^n.$$

The multiplier is about 1.257176. At depth twelve this requires **more
than 7.29 original sphere areas**, whatever the shapes. In integer
dimension $d\ge2$ replace $2/3$ by $(d-1)/d$.

**Can a visibly nonround cell raise that number?** For a cell $E$ of
volume fraction $p$, put $r=p^{1/3}$ and
$\lambda=\min_x |E\mathbin{\triangle}B(x,r)|/r^3$, using volume of
the symmetric difference. [Fusco, Maggi and Pratelli, (1.1) and
Theorem 1.1](https://annals.math.princeton.edu/wp-content/uploads/annals-v168-n3-p06.pdf)
give, for positive-volume Borel cells,
$$
P(E)/(S p^{2/3})-1\ \ge\ (\lambda/C(3))^2.
$$
Thus one could add $\tfrac12\sum_E p^{2/3}(\lambda/C(3))^2$ to
the lower bound on $I_n/S$. That needs lower bounds on the **best**
translation errors and an upper bound on the constant. Comparing at
the origin gives the wrong direction: a displaced ball can disagree
there yet have zero deficit.

**Keeping the latitude order changes the budget.** For the untwisted
bands above, let $t$ be the cumulative exterior share down to an
interface. Its rim lies at height $1-2t$. Every vertical line inside
the rim's projected disk enters and leaves the ball on opposite sides
of that cut. So the interface projects over the disk and costs at
least $\pi[1-(1-2t)^2]=S\,t(1-t)$. A flat disk attains this projection
bound but need not give the required volume.

Sum $q(t)=t(1-t)$ over the interior boundaries to get $L_n$. The
ordered bands stay distinct away from the center, so each sheet is
charged just once. Put $c=u(1-u)$. The two scaled copies of each old
boundary contribute $q(ut)+q(u+(1-u)t)=c+(1-2c)q(t)$, and the
middle boundary contributes $c$. Hence
$$
L_0=0,\qquad L_{n+1}=2^n c+(1-2c)L_n,\qquad I_n/S\ge L_n.
$$
At depth twelve **even 650 sphere areas are insufficient**. A budget
that the volume test leaves open can therefore rule out this layout.
Do not sum these projections for arbitrary cells: if nonadjacent
labels touch, several cumulative cuts can charge the same interface.

For a runnable discrete comparison, [where should the next three cells go?](boundary-refinement.md) gives the same pixels in three arrangements the same leaf budget. Perimeter contrast sometimes improves on uniform refinement; two images with identical observed edges nevertheless require opposite splits. Given a price on bits and a hard cap instead, a flat square stays whole and a hidden patch refines only its own quadrant.

## Pure quaternions, a projective scalar, and the return of the ball

A physical displacement can be a pure quaternion $d=x i+y j+z k$. For two such vectors $d,e$, multiplication gives $de=-d\cdot e+d\times e$. The real part remembers the dot product. Demanding that the product of arbitrary pure vectors stay pure loses closure, since even $i^2=-1$. The basic cubic $m^3-Qm=1$ with real charge $Q$ has no purely imaginary solution: the left side would be pure and the right side is real. Pure geometry can instead live in the positions, axes, and centered split. Two explicit realizations follow.

**A position in space.** Keep positions and cut normals pure. A unit quaternion $q$ acts on them by $d\mapsto qd\bar q$, a real three-dimensional rotation. A *pure* unit rotor is a half-turn about its axis. Just $i,j,k$ and their products generate eight signed quaternions and four distinct physical rotations. If all unit directions in their span are available, two half-turns can generate any rotation. For instance the half-turns about $i$ and $(i+j)/\sqrt2$ take $i$ to $j$ under composition. This is different from applying an ordinary quarter-turn about the $i$ axis. A full rotor and its negative represent exactly the same rotation. [Quaternions and rotations](https://math.ucr.edu/home/baez/octonions/conway_smith/index.html)

**Reverse the twist.** Rotate every shell about $x$ by $a=1.8(1-r)$ radians and then about $y$ by $b=1.2(1-r)$ radians. These angles are choices. Write $c_a=\cos a$, $s_a=\sin a$, and similarly for $b$. The north axis of a latitude cut becomes $(c_a s_b,-s_a,c_a c_b)$. Reversing the order gives $(s_b,-s_a c_b,c_a c_b)$. At $r=1/2$ the angle between them, the arccosine of their dot product, is **14.5757°**.

Either order rotates each shell as a whole, preserving area on it and hence volume after integrating over radius. Both rotations vanish at the exterior. Every address keeps both quotas. Rotating children independently would require separate checks for gaps and overlaps.

A different example stays pure even in a growing walk. Choose a pure unit axis $h$ perpendicular to the parent displacement $d$. The two steps $d(1+h)/2$ and $d(1-h)/2$ are pure because $d\cdot h=0$. They sum to $d$, are perpendicular, and their squared lengths sum to $|d|^2$. Starting with $d=i$ and $h=k$ gives the children $(i-j)/2$ and $(i+j)/2$. Split the first child about the new perpendicular axis $(i+j)/\sqrt2$. The resulting three leaf vectors span all of three-space. A 3D walk has appeared using pure positions only. Its endpoint and total squared length are still one. This says what space contains the walk. It does not determine an infinite walk's fractal dimension.

**A rotation as a projective point.** Represent a rotation by a homogeneous quaternion $[w:x:y:z]$. Scaling all four entries by the same nonzero real has no effect. Normalize its length and choose $w\ge0$. If $q=w+\mathbf v$ is that representative, the old Morph split on a unit ratio becomes an exact stereographic map:

$$ a=q(1+q)^{-1}=\tfrac12+\tfrac12\frac{\mathbf v}{1+w},\qquad X=2a-1=\frac{\mathbf v}{1+w}. $$

To check it, multiply by $1+\bar q$ and use $q\bar q=1$. The real part of $a$ is one half. The remaining three coordinates are pure. The formula on the entire unit 3-sphere maps all points except $-1$ to the full imaginary three-space. Choosing the projective hemisphere restricts $|X|\le1$. The inverse is $w=(1-|X|^2)/(1+|X|^2)$ and $\mathbf v=2X/(1+|X|^2)$. For a rotation of angle $\theta$ about $\hat n$, $X=\hat n\tan(\theta/4)$. At $w=0$ the two opposite unit vectors describe the same half-turn. Thus this coordinate model is a **closed 3-ball with antipodal points identified on its boundary**, a model of $\mathrm{SO}(3)=\mathbb{RP}^3$. Its marked boundary locus is $\mathbb{RP}^2$; intrinsically the rotation manifold has no boundary. Ordinary projective division $\mathbf v/w$ is another chart and goes to infinity at half-turns. [Shuster, *A Survey of Attitude Representations*](https://malcolmdshuster.com/Pub_1993h_J_Repsurv_scan.pdf)

Here the ball has returned for a reason independent of the original cap drawing. The same rational split produced the familiar quaternion stereographic coordinate. The real component contributes projectively. It does not add a fourth independent spatial direction. The same algebra can encode a physical position in one experiment and the orientation of a frame in another. An independently variable position and orientation together require six degrees of freedom.

### What projectivizing would throw away

Every positive real multiplier, including golden and plastic, represents the **same projective quaternion** $[1:0:0:0]$. Projectivizing the multiplier loses scale. If one operation must scale and turn a physical displacement, one faithful option is the pair $(\log R,[q])$ acting as $d\mapsto R qd\bar q$ for a unit representative. It keeps positive dilation and the projective rotation. A path that needs to distinguish a full spin from no spin must also keep the lift or history.

Alternatively retain the full ratio $m$ until after the split. For any quaternion $m\ne-1$,

$$\operatorname{Re}(a)-\tfrac12=\frac{|m|^2-1}{2|1+m|^2},\qquad \operatorname{Im}(a)=\frac{\operatorname{Im}m}{|1+m|^2}.$$

Equal-modulus one is exactly the slice whose real coordinate vanishes after centering. On its two sides the sign of that coordinate distinguishes expansion from contraction. The full $a$ recovers $m=a(1-a)^{-1}$. Thus the unprojected algebra already separates a question about magnitude from a direction measurement. The projective rotation experiment deliberately takes a quotient of different information.

### Repeat the split on the space of rotations

Uniformly drawn physical positions have radial CDF $r^3$. Uniformly drawn rotations (normalized Haar measure) in the projective ball instead have

$$H(r)=(\theta-\sin\theta)/\pi,\qquad\theta=4\arctan r.$$

For example, 12.5% of uniform Euclidean positions and **28.4757%** of uniform rotations lie inside chart radius one half. Haar measure follows by taking a uniform point of the unit 3-sphere modulo sign. In polar angle $\theta/2$ that sphere's area element is proportional to $\sin^2(\theta/2)\,d\theta$, giving the displayed formula. [Shuster on uniform attitude distributions](https://malcolmdshuster.com/Pub_2001b_C_sb2_MDS.pdf)

Feed $H$ to the same conditional recursion instead of $r^3$. Use $y=1-|\hat n\cdot k|$ as angular coordinate. It is uniform for a uniformly drawn axis and gives the same address to antipodes. Each split now has the prescribed golden fraction of the half-turn locus and plastic fraction of Haar mass. The two opposite polar caps keep the boundary assignment well-defined in projective space.

### Higher algebras and the morphic cubic

Every individual nonreal quaternion $x+yh$ lies in its own complex plane spanned by $1,h$, where $h$ is a pure unit and $h^2=-1$. The real-coefficient cubic restricts to the ordinary complex one in that plane. Hence the two conjugate complex plastic roots give a whole sphere of quaternion roots, $x+yh$ with $x=-\rho/2$ and $y=\sqrt{1/\rho-x^2}$. Changing $h$ changes direction and leaves the modulus and polynomial identities fixed. Allowing quaternions gives this geometric family of representatives; it does not create additional positive plastic scale factors. This observation also applies to the two integer-power morphic identities.

Octonions allow unit imaginary directions on a 6-sphere. Any two elements generate an associative subalgebra. For a third direction, take a unit $\ell$ perpendicular to the quaternions. The [doubling rule](../../math/representations.md#root-spaces-rotations-and-higher-products) gives $i(j\ell)=(ji)\ell=-k\ell$, whereas $(ij)\ell=k\ell$. The two groupings differ by a vector of length two. The shell experiment distinguishes **order**, not **grouping**: composing rotations is associative, so quaternions suffice. [Baez on alternativity](https://math.ucr.edu/home/baez/octonions/node2.html)

## A circle constant from counting the pieces

Label a depth-$n$ piece by the number of smaller-child turns in its address. Count how often each label occurs and normalize the histogram. Write $H$ for the highest bin's share and $\sigma^2$ for the variance of the count. The statistic $1/(\sigma^2H^2)$ tends to **$2\pi$**. For equal leaf counts at even $n$, the measured expression is exactly $4\,4^n/[n{n\choose n/2}^2]$. It uses integer counts, with no angles or fitted constants. The limit follows from the central binomial asymptotic. Weighting by exterior or bulk instead yields the same limit with different means and variances, since each tally is binomial with a fixed success probability. Correlations or a different branching process would need a new argument. [Exact counts, weighted controls and Stirling derivation](spectral.md)

This occurrence has a different origin from a rotor's angle period, a Mellin frequency, or a Hausdorff dimension. All three histograms flatten over a width proportional to their standard deviation. The inverse square of the standardized peak height reads out the Gaussian normalization. This explains why a plain binary tree reproduces the same result without a ball, quaternions, or either morphic constant.

## How the Gamma and adelic connections enter

Independent [Gamma blocks](gamma-and-places.md#a-ball-you-can-compose) with a common rate add radial dimensions and give the original split in expectation. [Moving weight between two mirrors](gamma-and-places.md#a-root-system-with-a-continuously-adjustable-dimension) changes the angular split without changing the radial exponent or the number of axes.

[The Gaussian at the real place](gamma-and-places.md#where-π-enters-at-the-real-place) gives the same ball normalization. Golden and plastic obey a different balance: their conjugate lengths and areas multiply to one. Neither identity assigns a prime to a child.
