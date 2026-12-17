# How many reflections reveal a hidden orientation?

The [quaternionic Hopf reading](icosian.md#what-does-a-tap-see-if-two-quaternion-centers-share-one-unit) of a unit pair $x=(p,q)^t$ is $(w,h)=(2p\bar q, |p|^2-|q|^2)$. It tells us the right quaternionic line $L=x\mathbb H$ but leaves every unit vector on it possible. Can we recover $x$ by repeating the measurement after a known real hyperplane reflection?

**One changed reading suffices.** To guarantee recovery in the worst case takes **three** additional readings if we choose normals after seeing $L$, or **five** if we fix them beforehand. The unavoidable answer is the pair $\{x,-x\}$. Each reflection acts on a fresh copy of the same state. These are not successive powers of a clock. The count concerns exact readings on the standard spheres. With noise, [one changed reading and the fixed five behave differently](#what-if-a-reading-barely-changes).

## What if nothing moves on the screen?

Write $*$ for conjugate transpose. We know the projector

$$X=xx^*=\frac12\begin{pmatrix}1+h&w\\\bar w&1-h\end{pmatrix}.$$

For a unit normal $r$ write $x=rc+v$, with $c=r^*x$, $r^*v=0$, $a=\operatorname{Re}c$. The real reflection gives $x'=x-2ar$. Its projector $X'$ satisfies

$$(X-X')r=2av,\qquad X(X-X')r=2a|v|^2x.$$

Indeed $c-2a=-\bar c$, so the component along $r$ cancels in the first difference. Normalize the second vector if nonzero. Conversely, if $a=0$ the state never moved; if $v=0$ the reflection stayed inside the same quaternionic line. Thus an unchanged reading gives **one real equation** $\langle r,x\rangle=0$ when $r\notin L$, and **no equation** when $r\in L$.

Choose three real orthonormal vectors $e_1,e_2,e_3$ in $L$ and a unit $f\perp L$. Reflect in normals proportional to $e_i+f$. If all readings stay unchanged, three independent equations in the real four-space $L$ leave just one real line. Even with feedback, along an all-unchanged history two probes can remove at most two dimensions. Every unit vector of the remaining plane really gives that history.

For example, at $(k,0)$ take normals proportional to $(1,1),(i,1),(j,1)$. Every reading is the same pole. The possible states shrink from $S^3$ to $S^2$ to $S^1$ to $\{\pm(k,0)\}$, yet every pair of output vectors spans zero area. The independent directions are in the constraints, not the outputs.

Even if the normals must be roots of $E_8$, three can be chosen after seeing $L$. Average over unit-normalized roots $r$. In ordinary coordinates the 112 signed two-place roots and 128 half-integer roots with even sign parity give $E r_i^4=3/80$, $E r_i^2 r_j^2=1/80$ for $i\ne j$. Odd powers cancel by sign changes in two places, one unused. Expanding in any orthonormal basis gives the same moments, since $E\langle r,y\rangle^4=3|y|^4/80$. For unit $y\in L$ extend it to an orthonormal basis of $L$:

$$E\big[\langle r,y\rangle^2(1-|P_Lr|^2)\big]=1/8-(3+3)/80=1/20.$$

Consequently the projections of roots outside $L$ span $L$. Pick three independent ones.

## Five fixed roots

Use the ordinary eight coordinates in two groups ordered $1,i,j,k$. This choice matters: it is not an identification of the two [golden four-spaces](fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell) with independent lattice factors. Take these squared-length-two normals from $D_8\subset E_8$:

$$(j,1),\quad(1,-1),\quad(k,k),\quad(j-k,0),\quad(1,i).$$

Up to signs they form an $A_5$ chain in order 3, 4, 1, 2, 5. We only need the case where **all** readings are unchanged.

* If $L=r\mathbb H$ for a listed normal, no other normal belongs to $L$. Write $x=ru$. The other normals $s$ impose real equations with coefficient vectors $r^*s$ on $u$. Their ranks, in list order for $r$, are $3,3,3,3,4$. Rank four rules out this history; rank three leaves only a sign.
* Otherwise all five real equations apply. Their common kernel has coordinates

$$p=t+ai-tj-tk,\qquad q=t-ti+bj+tk.$$

The initial reading gives $a^2+3t^2$, $b^2+3t^2$ and

$$p\bar q=(-at-bt,\ 2t^2+at-bt,\ -2t^2+at-bt,\ -t^2-ab).$$

Subtract the middle coordinates to get $4t^2$. The six readings recover all six products of $a,b,t$, even at $t=0$. They determine the outer product of the real triple, hence the triple up to sign. The absolute determinant on the six monomials is eight, not a claim of an integer inverse.

## What if a reading barely changes?

Measure error by chord length, not by a chart coordinate. Write $H$ for the Hopf reading, $R_0=I$ and $R_1,\ldots,R_5$ for the five reflections above. For unit inputs put

$$D(x,y)=\max_{0\le i\le5}|H(R_i x)-H(R_i y)|,\qquad
d(x,y)=\min(|x-y|,|x+y|).$$

**One probe can be arbitrarily unstable.** Take $x=(ni+j,0)$ and $y=(nk+j,0)$, both divided by $\sqrt{N}$ with $N=n^2+1$ and $n\ge1$. Both start at the same pole. The first reflection gives $(ni,-1)$ and $(nk,-1)$ before normalization. Both readings change, yet their separation is only $2\sqrt2\,n/N$ while $d=\sqrt2\,n/\sqrt N$. The error amplification grows as $\sqrt N/2$. On the very same inputs the third reflection leaves $x$ fixed and sends $y$ to $(j,-nk)/\sqrt N$, giving separation $2n/\sqrt N$.

**Proved: the fixed menu has a uniform inverse bound.** Let $c$ be the minimum of $D(u,v)$ over **real orthonormal** pairs in $\mathbb R^8$. This set is compact, and exact recovery above excludes zero at every pair. Thus $c>0$. Compactness alone on distinct inputs would not suffice: they can approach each other up to sign.

Instead use the real projector $xx^t$, not the quaternionic $X$. Each sphere coordinate after each reflection is quadratic in the eight real coordinates, hence linear in that projector. Its difference $xx^t-yy^t$ has trace zero, rank at most two and squared Frobenius norm $2(1-\langle x,y\rangle^2)$. Unless $x=\pm y$, it is therefore $\sqrt{1-\langle x,y\rangle^2}(uu^t-vv^t)$ for some real orthonormal pair. Consequently

$$D(x,y)\ge c\sqrt{1-\langle x,y\rangle^2}\ge(c/\sqrt2)d(x,y).$$

The best multiplier from $D$ to $d$ is exactly $\sqrt2/c$: a minimizing orthonormal pair attains it. If both the true state and a fit are within $\epsilon$ of each of the six reported readings, their distance up to sign is at most $2\sqrt2\,\epsilon/c$ by the triangle inequality.

**How small can $c$ be?** On the pole $(p,0)$ the minimum over orthonormal inputs is exactly $2/\sqrt3$. Indeed, for a listed mixed normal $(a,b)$ with both components unit, put $s=\langle a,p\rangle$. The reflected reading is $(-2s(p-sa)\bar b,1-2s^2)$. For two such inputs with first components $p,q$, its chord is $2|(pp^t-qq^t)a|$ in real coordinates. For orthonormal $p,q$ this is twice the length of the projection of $a$ onto their plane. The mixed normals use $a=1,j,k$ (one repeats); the fourth reflection stays at the pole. The three squared projection lengths sum to at least one, since the four coordinate axes contribute two and $i$ contributes at most one. Taking $p=i$ and $q=(1+j+k)/\sqrt3$ attains equality with all three lengths equal. This gives $c\le2/\sqrt3$ globally, **not** a global minimum certificate: any uniform inverse multiplier must be at least $\sqrt{3/2}$.

## Can we put a number on the noise allowance?

**Proved, conservative.** The global minimum satisfies $c>1/50$. Thus the error of a fit to six readings, each within $\epsilon$ of both states, is at most $100\sqrt2\,\epsilon$ up to sign. The pole example bounds the best inverse multiplier **below**; here we bound it **above**. Neither endpoint is claimed sharp globally.

First take real orthonormal $x,y$ on the **same** quaternionic line $L$. Write $P$ for their real plane and normalize every root to length one. For a root $r$ the reflected chord is exactly

$$4\,\operatorname{dist}(r,L)\,|\operatorname{proj}_P r|.$$

Indeed put $a=\langle r,x\rangle$, $b=\langle r,y\rangle$, $t=ax-by$. Subtracting the two reflected quaternionic projectors gives $-2(rt^*+tr^*)+4(a^2-b^2)rr^*$. The part of $t$ along $r\mathbb H$ cancels since $\operatorname{Re}(r^*t)=a^2-b^2$. The chord is $\sqrt2$ times the Frobenius norm, hence four times the length of the remaining part of $t$. Every unit vector in $L$ has distance $\operatorname{dist}(r,L)$ from $r\mathbb H$, and $|t|=|\operatorname{proj}_P r|$.

**Away from all five root lines.** Suppose every distance is at least $1/5$. In the common real kernel $W$ above, the $a,b,t$ basis vectors have lengths $1,1,\sqrt6$. After normalization the imaginary quaternionic products of the first two with the third have Gram matrix $\frac16\left(\begin{smallmatrix}3&1\\1&3\end{smallmatrix}\right)$, and the first with the second gives zero. Hence for real orthonormal $u,v$ in $W$, $|u^*v|^2\le2/3$: the coefficients of these products are two of the three minors of the orthonormal pair, whose squares sum to one. Their Hopf chord $2\sqrt{1-|u^*v|^2}$ is at least $2/\sqrt3$.

Rotate the basis of $P$ to make its two projections onto $W$ orthogonal (diagonalize their Gram matrix). If the distances to $W$ are $d_1,d_2$, normalizing each projection moves its Hopf reading by at most $2d_i$, since the quaternionic inner product dominates the real one. Both original readings coincide. Thus $d_1+d_2\ge1/\sqrt3$ and $d_1^2+d_2^2\ge1/6$; a zero projection already gives this. The normalized root Gram is signed $A_5$ divided by two, with least eigenvalue $1-\cos(\pi/6)>1/8$ by the sine eigenvectors of the chain. Summing squared projections of the five roots onto $P$ therefore gives at least $(d_1^2+d_2^2)/8$. Some reflected chord is at least $4/(5\sqrt{240})>1/20$.

**Near one root line.** Otherwise put $M=r\mathbb H$ for a root at distance less than $1/5$ from $L$. Each other root has squared projection onto $M$ at most $1/2$, so its distance from $L$ is at least $1/\sqrt2-1/5>1/2$. Here the two line projectors differ in operator norm by $\operatorname{dist}(r,L)$: in a quaternionic basis starting with $r$ their difference squares to that distance squared times the identity.

For each $r$ the [finite checks](../../../src/experimental/icosian/hopf/reflections.rs) give three other roots whose projections onto $M$ have Gram trace $3/2$ and determinant at least $1/16$. The three pairing rows on $M$ therefore have smallest nonzero singular value at least $1/3$: the product of the two largest squared singular values is at most $(3/4)^2$. Choose a unit vector in $P$ whose projection onto $M$ is orthogonal to the one-dimensional kernel. Its projected length is at least $\sqrt{24}/5$. The three rows on $M^\perp$ have squared Frobenius norm $3-3/2$. So the three pairings together have length at least $\sqrt{24}/15-\sqrt{3/2}/5>1/16$. One root has projection onto $P$ of length at least $1/(16\sqrt3)$, giving a chord greater than $1/20$ here too.

**Allow different initial readings.** For any real orthonormal pair let the initial chord be $h$. Unless $h=2$, normalize the projection of $y$ onto $x\mathbb H$. It stays real orthogonal to $x$ and moves by $\sqrt{2(1-|x^*y|)}\le h/\sqrt2$. Every reflected Hopf map is 2-Lipschitz by the chord formula. Therefore $(1+\sqrt2)D(x,y)>1/20$, giving the stated bound. At $h=2$ the initial reading alone suffices.

## Why four fixed normals always miss a pair

Their common real kernel contains a real four-plane $W$. We show that some right quaternionic line meets **any** such $W$ in at least two real dimensions. Two independent unit vectors in that intersection start with the same reading and neither moves under any of the four reflections.

For this intersection question only, an invertible right-linear coordinate change preserves lines and real independence. Make $W$ a graph $(x,Ax)$ for a real-linear map $A$ on $\mathbb H$. Indeed, if projection onto the second coordinate has rank at most two, the first coordinate line already works. At rank three let $(p,0)$ span its kernel and choose $c$ with $cp$ outside the image. Project $(y,z)$ to $z+\epsilon cy$ instead. Its determinant on $W$ has nonzero linear coefficient (use the kernel vector last), so some such projection is invertible. At rank four simply swap coordinates.

Write $A(x)=ax+bxi+cxj+dxk$ with quaternion coefficients. These sixteen real basis maps are orthogonal for the matrix inner product: for $s,t$ among $1,i,j,k$, use $\sum_e\bar e\,\bar s t\,e=4\operatorname{Re}(\bar s t)$ over the same four units $e$. Let $B$ have real columns $b,c,d$ in $\mathbb R^4$. Choose an oriented orthonormal frame $u,v,w$ in imaginary three-space such that $Bv,Bw$ are perpendicular and equally long. Take $v$ a middle right singular vector and mix the other two directions for $w$ until its image has the middle length. Rotating the expansion gives

$$A(xu)-A(x)u=2\big((Bv)xw-(Bw)xv\big).$$

If both images vanish any nonzero $x$ works. Otherwise choose a unit $x$ with $xux^{-1}=(Bv)^{-1}(Bw)$, possible since the right side is unit imaginary and conjugation acts by rotations. Multiplying the difference on the right by $-v$ shows it vanishes. Thus $(x,Ax)$ and its right multiple by $u$ belong to $W$ and are real independent, as required.

[Exact checks](../../../src/experimental/icosian/hopf/reflections.rs): `cargo test --locked --offline --features experimental --lib hopf_`. Integer inputs keep the known norm separate, so no square roots enter the tests.
