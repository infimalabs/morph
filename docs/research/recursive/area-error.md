# A small area can hide a large change of shape

In the [plastic area history](dimension-dial.md#how-long-until-the-area-predicts-itself), suppose the initial vector $q=rn$ is **known exactly**, with unit normal $n$ and $0<r\le1$. Hold the steps, sample times and prediction time fixed. A small absolute error in later vectors can cost order $1/r$ in recovering the shape, but not in predicting the next vector.

## Where the factor cancels

Put $h_j=|L_j^{-\mathsf T}n|$, $a_j=\min(1,\sigma_{\min}(L_j)^2)$ and $b_j=\max(1,\sigma_{\max}(L_j)^2)$. Since $g_j=t^2+|L_ju|^2+|L_jv|^2$ on the initial unit sphere, $0<a_j\le g_j\le b_j$. The radius $R_j=|Q_j|=rh_j/g_j$ inherits at most the Euclidean vector error $\eta$ by the reverse triangle inequality. Clip the measured radius to $[rh_j/b_j,rh_j/a_j]$ before dividing. Subtracting reciprocals gives

$$|\widehat g_j-g_j|\le \frac{b_j^2}{h_j}\frac{\eta}{r}.$$

Use three independent rows $A$ of the plane equations, in a fixed basis $E$, and let $x=(X_{11},X_{12},X_{22})$ be the shape coordinates. Solve $Ax=g-1$. With the maximum row-sum norm,

$$\|\widehat x-x\|_\infty\le K\eta/r,\qquad K=\|A^{-1}\|_\infty\max_{j\text{ sampled}} b_j^2/h_j.$$

For prediction at tick $k$, apply its row $p_k$, add one and clip to $[a_k,b_k]$. Inverting again **multiplies** by $r$:

$$|\widehat Q_k-Q_k|\le \frac{h_k}{a_k^2}\|p_k\|_1 K\eta.$$

The same bound holds for the radius. This is absolute error, not relative error, and not a uniform bound over schedules or unknown initial directions.

## One perturbation, two costs

Set $t=0$ and take $u=N e_1,v=e_2$, or $u=e_1,v=N e_2$, dividing both by $\sqrt{N^2+1}$, $N\ge2$. Both give $q=r e_3$ with $r=2N/(N^2+1)$. Use $E=(e_1,e_2)$. At ticks 1, 3, 4 the rows are $(0,2,1),(1,4,2),(1,6,5)$, independent. Treat the second history as a perturbation of the first. Their shapes differ by $(N^2-1)/(N^2+1)\ge3/5$ in max norm. Their denominators at tick 1 are $(N^2+2,2N^2+1)/(N^2+1)$ and at tick 5 are $(3N^2+9,9N^2+3)/(N^2+1)$.

The maximum sampled vector difference $\eta$ lies between $r/4$ and $2r$: use tick 1 for the lower bound and $g_j\ge1$, $h_j\le\sqrt3$ on these samples for the upper. At tick 5 the vector difference equals the radius difference, between $r/20$ and $r$ by the displayed denominators and $h_5=\sqrt2$. Thus even feasible histories force shape amplification of order $1/r$, while the next area changes on the scale of the measurement error. Replay the exact squared inequalities with `cargo test --locked --offline --example dimension_dial small_area`.

## When the linear inverse is missing

On the exceptional normal line $(1,1,2)$, even all five rows have rank two. But the missing matrix $D$ on the plane can be chosen **positive definite**. Compare two feasible fits with the same initial $q$. Write their difference as $Y+sD$, where $Y$ is the result of a fixed linear right inverse on two independent row differences. Then

$$|s|\le\|Y\|_{\rm op}/\lambda_{\min}(D).$$

Otherwise the difference would be definite, impossible for positive matrices of equal determinant. Thus the same orders hold on this line for feasible fits: if both match the noisy samples within $\eta$, use $2\eta$ between them and the displayed bound instead of a third pivot. This does not justify inverting a nearly singular three-row matrix on nearby planes.

## Six noisy vectors, including the initial one

**For ticks 0 through 5 of the plastic clock there is a single absolute error bound for tick 6**, even if neither initial direction is trusted. Compare two feasible histories whose corresponding vectors differ by at most $\eta$ in Euclidean norm. Write their initial areas as $q=rn,p=sm$ with $r\ge s$, their shapes as $M,M'$, and $D=r(M-M')$. Use the operator norm on matrices. We bound $D$, not the unweighted shape difference.

First, the **middle eigenvalue** of $D$ lies in $[-3\eta,3\eta]$. For $s>0$ take a rotation $U$ from $n$ to $m$ through the smaller angle. Then
$$s\|U-I\|=s|n-m|\le |q-p|\le\eta,$$
since $|q-p|^2=(r-s)^2+rs|n-m|^2$. Compare $sUMU^{\mathsf T}$ with $rM'$: both kill $m$, and their plane determinants are **equal**, $r^2s^2/4$. Their difference has middle eigenvalue zero by the definiteness argument above. It differs from $D$ by at most $(r-s)+2s\|U-I\|$, since $\|M\|\le\operatorname{tr}M\le1$. Eigenvalues move by at most that norm. If $s=0$, then $r\le\eta$ and $\|D\|\le2\eta$ directly.

Next, let $P_j(X)=\operatorname{tr}((L_j^{\mathsf T}L_j-I)X)$, $L_j=T^j$. From $q=g_j L_j^{\mathsf T}Q_j$ and its primed counterpart,
$$r|g_j-g'_j|=|g'_jq-g_jp+g_j(p-q)|\le (b_j^2\|L_j\|+b_j)\eta.$$
Thus the [five trace rows](dimension-dial.md#how-long-until-the-area-predicts-itself) $P=(P_1,\ldots,P_5)$ applied to $D$ are bounded by $C\eta$ in max norm, with $C$ the maximum parenthesis for those ticks. Their sole kernel direction is
$$K=3A+B=\begin{pmatrix}-8&2&3\\2&-4&1\\3&1&-2\end{pmatrix},\qquad
\operatorname{spec}K=\{-7-\sqrt7,-7+\sqrt7,0\}.$$
Take any fixed right inverse $J$ of $P$ from max norm to operator norm. Write $D=JPD+zK$. Comparing middle eigenvalues again gives $|z|(7-\sqrt7)\le(3+\|J\|C)\eta$. Hence
$$\|D\|\le H\eta,\qquad H=\|J\|C+\frac{7+\sqrt7}{7-\sqrt7}(3+\|J\|C).$$

Finally subtract $Q_6=L_6^{-\mathsf T}q/g_6$ and its counterpart, using $r|g_6-g'_6|=|P_6(D)|$. This gives
$$|Q_6-Q'_6|\le\|L_6^{-\mathsf T}\|\left(\frac1{a_6}+\frac{\|P_6\|H}{a_6^2}\right)\eta.$$
No factor depends on either initial area. Two feasible fits within $\epsilon$ of a common noisy record use $\eta=2\epsilon$. This proves stability of the next vector, not a stable normal at zero, a bound for arbitrary schedules, or a guarantee for unconstrained fits.

Run `cargo test --locked --offline --example dimension_dial area::` for exact perturbations off $(1,1,2)$, shrinking areas with different directions, a zero comparison and the five-reading collision. The finite examples illustrate the bound; the middle eigenvalue argument supplies uniformity.
