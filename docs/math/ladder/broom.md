# What the broom's readings miss

The [broom](trees.md#which-tree-reaches-supersilver) $B(m,r)$ climbs to the reciprocal cubic $P_m$, supersilver at $m=2$. Read by adjacency at its long tip, it hides three modes but keeps its growth. Read by Coxeter laps while its long path stays open, it shows the cubic exactly, and three congruences decide which half turns and third turns an integer state must keep.

# How much of the broom does its long tip hear?

On $B(2,r)$, $r\ge1$, label the arms $h–a_i–b_i$ for $i=1,2$ and
$h–v–f$. The extra path runs $r$ edges from $v$ to $p$. Here a tick
means **adjacency** $A$, not a Coxeter lap. From an arbitrary integer
state $x$, read $(A^t x)_p$ starting at $t=0$.

**The first $r+4$ readings exhaust that tip.** A shift of the current
trace minus the outer neighbour's trace gives the next trace inward.
This recovers the whole path through $v$, then the sum $w=h+f$.
Writing vertex names also for coordinate rows, the remaining shifts are
$$
wA=2v+C,\qquad CA=D,\qquad DA=2v+3C,\qquad
C=a_1+a_2,\quad D=2h+b_1+b_2.
$$
Thus the first $r+4$ rows give the $r+1$ path coordinates and $w,C,D$
by unit triangular operations. They are independent and closed under
shifting. In order $(h,v,f,a_1,b_1,a_2,b_2)$ the three missing modes,
extended by zero down the path, are
$$
(1,0,-1,0,-1,0,-1),\qquad (0,0,0,1,t,-1,-t)\quad(t=\pm1).
$$
Their eigenvalues are $0,+1,-1$ respectively. No number of later
readings at $p$ separates any of them from zero.

**The growth survives.** A tip impulse gives $m_k=(A^k)_{pp}$.
The adjacency Perron vector is positive at $p$, so
$m_{2k}^{1/(2k)}\to\mu$, the spectral radius. Even powers avoid the
bipartite cancellation. The relation $\mu=\sqrt\lambda+1/\sqrt\lambda$
then gives the Coxeter stretch $\lambda$ that climbs to supersilver.
There is also a finite check. For $0\le i,j<r+4$ put
$H_{ij}=m_{i+j}$ and $J_{ij}=m_{i+j+1}$. The Gram determinant
$\det H=16$ comes from $w,C,D$ alone (squares $2,2,6$, only
$w\cdot D=2$ nonzero off diagonal). The ratio
$\det(2H-J)/\det H$ is the determinant of $2I-A$ on the visible span:
the same independent rows occur on both sides of the form. Divide
the broom's $C_{B(2,r)}(1)=-12r$ by the missing factors $2,1,3$.
The ratio is $-2r$, so the observed span itself has a root above two.

**Three more readings suffice over the integers.** At $b_1$ they are
$b_1,a_1,b_1+h$. Subtraction now recovers $h,f,a_2,b_2$. Without the
last reading, $(1,0,-1,0,0,0,-2)$ with zero tail still looks like zero.
The [replay](../../../examples/pump_entry/salem/broom_tip.rs) checks
both determinants and the hidden modes for $1\le r\le8$, and the
inverse on every basis vector plus the rival for $1\le r\le20$:
`cargo test --locked --offline --features experimental --example pump_entry broom`.

# Which supersilver histories have no hidden periodic motion?

On $B(m,r)$ label the arms $h–a_i–b_i$ for $1\le i\le m$ and $h–v–f$,
with the path grown from $v$. A tick now means a **Coxeter lap**. It
reflects the path from its far end inward, then every $b_i$, every
$a_i$, then $h$, $f$ and $v$. A reflection replaces a root coefficient
by the sum of its neighbours minus itself. Start with the path at zero.
For the first $r$ laps the far tip has not answered, so the path is an
open arm: each lap shifts its content one node outward and hands the
old $v$ back to the reflection at $v$. On the finite nodes
$$
b_i'=a_i-b_i,\quad a_i'=h-b_i,\quad
h'=(m-1)h+v-\textstyle\sum b_i,\quad f'=v-f,\quad v'=h'+f'.
$$
After one lap $v=h+f$, so the open sweep acts on the $2m+2$ integer
coordinates $h,f,a_i,b_i$.

**The open sweep reads the reciprocal cubic.** With
$$
V=v,\qquad U=v-\textstyle\sum a_i,\qquad W=h+(1-m)f-\textstyle\sum b_i,
$$
a lap sends $(V,U,W)\mapsto(mV+W,V,U)$, the companion step of $P_m$.
Substitute $v=h+f$: both $V'$ and $mV+W$ equal $(m+1)h+f-\sum b_i$;
$\sum a_i'=mh-\sum b_i$ gives $U'=h+f$; and $W'=h+f-\sum a_i$. The read
is onto $\mathbb Z^3$. The states $h=1$, $a_1=1$ and $b_1=1$ read
$(1,1,1)$, $(0,-1,0)$ and $(0,0,-1)$.

**Everything the read misses is periodic** (proved). A zero read means
$f=-h$, $\sum a_i=0$ and $\sum b_i=mh$. Over $\mathbb Z$ these states
are spanned by $2m-1$ modes:

- the **half turn** $h=1$, $f=-1$, every $b_i=1$, every $a_i=0$, which a
  lap negates;
- for each arm $i\ge2$, the differences $a_i-a_1$ and $b_i-b_1$, on
  which a lap acts as $(A,B)\mapsto(-B,A-B)$, a **third turn**.

Together with the read, the open sweep's law on the $2m+2$ coordinates
is $\Phi_2\Phi_3^{\,m-1}P_m$, the broom's law with the long path's
$x^{r+2}$ taken as the only survivor. $P_m(-1)=-(m+2)$ and
$P_m(\omega)=-m\omega^2$ at a primitive cube root of unity, so no
periodic mode solves the cubic.

**Each history has one pure lift** (proved). Call a state **pure** when
every coordinate obeys $x_{t+3}=mx_{t+2}+x_t$. Laps commute with
permuting the short arms, and arm differences only turn by thirds, so a
pure state has equal arms $a_i=\alpha$, $b_i=\beta$. The functional
$\varphi=h-f-\sum a_i+\sum b_i$ changes sign at every lap. It therefore
vanishes on pure states and on third turns and takes $m+2$ on the half
turn: the half-turn coefficient of any state is $\varphi/(m+2)$.
Solving $\varphi=0$ with the read gives the unique rational pure lift
$$
f=\frac{V+U-W}{m+2},\quad h=V-f,\quad
\alpha=\frac{V-U}{m},\quad \beta=\frac{V-W}{m}-f.
$$

**Three congruences decide what must remain** (proved). Set
$a=V-U$ and $b=V-W$ modulo $m$, and $c=V+U-W$ modulo $m+2$. The lift is
integral exactly when $a=b=c=0$. For any integer state reading the
history, $a\equiv\sum a_i$, $b\equiv\sum b_i$ and $c\equiv\varphi$. So
$(a,b)\ne0$ forces unequal arms, a third turn. $c\ne0$ forces a nonzero
half-turn coefficient. The pure states read a sublattice of index
$m^2(m+2)$, the order of $(\mathbb Z/m)^2\times\mathbb Z/(m+2)$. The
least multiplier that lifts **every** history is its exponent,
$\operatorname{lcm}(m,m+2)$. This is $m(m+2)$ for odd $m$ and
$m(m+2)/2$ for even $m$, never the index once $m\ge2$.

**Waiting never repairs a bad lift** (proved). A lap moves the defects
by $(a,b,c)\mapsto(-b,a-b,-c)$, a third turn on $(a,b)$ and a half turn
on $c$. The step is invertible, so a nonzero defect stays nonzero, and
its period divides six. At supersilver, $m=2$, the index is 16 but the
multiplier is 4. The history $(1,0,0)$ has defect $(1,1,1)$, which
returns only after six laps. Doubling still leaves $c=2$, so it needs
$\times4$. The history $(2,0,0)$ has the fixed defect $(0,0,2)$: an
integer state reading it keeps a half turn forever and needs no third
turn.

The [replay](../../../examples/pump_entry/salem/broom_sweep.rs)
reflects along the broom's own edges with a 24-node path for
$1\le m\le6$. It checks the cubic read and $v=h+f$ on every basis
state, the half and third turns, and the integral kernel basis. Over a
full period box of histories it checks the lift criterion, purity by
the cubic recurrence on the reflected states, the index, the least
multiplier and the defect motion, including both supersilver
histories:
`cargo test --locked --offline --features experimental --example pump_entry broom_sweep`.

# What changes when the far tip answers?

**The open index need not survive.** At $m=2$ it was 16. Close the path
and allow an arbitrary integer state, including the path. At lengths
$r=1,2,3$ the indices for the growing factor are **28, 128, 275**.
Here a reading is a root coefficient after a Coxeter lap, not an
adjacency reading. Count the initial state as lap zero.

**The rule (proved).** Remove the known arm factors from the
[broom law](trees.md#which-tree-reaches-supersilver) and write
$$
D=\frac{x^{r+2}P_m-P_m^*}{x-1}=S F,
$$
where $F$ contains all cyclotomic factors of $D$ with multiplicity.
For $m(r+3)>6$, $D(1)=6-m(r+3)<0$ and the
[one exterior root argument](../../research/phase/salem/ladders.md#which-ladder-can-reach-supersilver)
leaves one irreducible growing factor $S$ (Salem when its degree exceeds
two). The smaller cases are the finite or affine stars $B(1,r)$ for
$0\le r\le3$ and $B(2,0)$; there $S=1$ and the empty read has index one.

Let $E$ advance a history, $T$ be the lap and $y$ the far tip coefficient
($v$ if $r=0$). Read **$F(E)y$**. It gives every integer history obeying
$S$, but requiring the whole state to be pure, $S(T)x=0$, costs index
$$
\boxed{\left|\operatorname{Res}\bigl(S,\operatorname{lcm}(F,\Phi_2,\Phi_3)\bigr)\right|}.
$$
In particular, take the resultant with $F$, multiply by $|S(-1)|$ only
for even $r$, and by $|S(\omega)|^2$ only when $3\nmid r$, with
$\omega$ a primitive cube root. A turn already in $F$ is not charged
again. Nor is the third-turn price raised to the number of arm differences.

**What the tip reads.** Put $p_0=v$, $p_r=y$ and number the path outward.
Use the four core coordinates $v,H=h+f,A=\sum a_i,B=\sum b_i-mh$.
The inward sweep subtracts the old tip at every path site. Substitution
in the reflections gives
$$
p_j'=p_{j-1}-y\ (1\le j\le r),\quad
H'=2v-H-B,\quad v'=H'-y,\quad A'=-B,\quad B'=A+(m-1)B-mv.
$$
These coordinates and the path are free integers. Their kernel is exactly
the half turn and arm differences above, so their characteristic law is
$D$. The first $r+4$ tip values are another integer basis of readings.
Indeed $p_{j-1}=p_j'+y$ recovers the path and four successive values of
$v$. These give three of $Z=H+B=2v-v'-y$, then two of
$W=A+(m-1)B=Z'-(2-m)v+Z$, then $B=(m-1)(W-mv)-W'$.
This recovers $A,H$ as well. Thus $y$ ranges over all $D$ histories.
Applying the monic filter $F(E)$ reaches every $S$ history: choose the
first $\deg F$ inputs freely, then solve for each next one.

**What a pure lift costs.** On the rational pure space the arms must
agree and $\varphi=0$, since $S$ kills neither a half nor a third turn.
Conversely those conditions define an invariant copy of the tip space:
the unique lift has
$$
a_i=A/m,\quad b_i=B/m+h,\quad h=(H+A-B)/(m+2),\quad f=H-h.
$$
So an $S$ history at the unfiltered tip lifts purely over the integers
exactly when its three residues
$(A,B\bmod m;\ -H-A+B\bmod m+2)$ vanish. On **all** $D$ histories
the residues are onto and move by $(a,b,c)\mapsto(-b,a-b,-c)$.
The $S$ histories inside them are exactly the image of $F(E)$, so their
residues are the image of multiplication by $F(\omega)$ on
$\mathbb Z[\omega]/m$ (identify the pair with $a+b\omega$), and by
$F(-1)$ on $\mathbb Z/(m+2)$.

Now $D(-1)$ is zero for odd $r$ and $m+2$ otherwise. Likewise
$D(\omega)=-m\omega(\omega^r-1)/(\omega-1)$ is zero for $3\mid r$
and a unit times $m$ otherwise. In the zero cases $F$ kills the
corresponding residue. Otherwise $FS$ equals the modulus up to a unit,
so the image of multiplication by $F$ has the size of the quotient by
$S$: respectively $|S(-1)|$ and $|S(\omega)|^2$. Finally the actual
read applies $F(E)$ to those purely liftable $S$ histories. On the
$S$ history lattice this injective map has determinant
$\operatorname{Res}(S,F)$, giving the remaining factor.

**Exact replay.** For $1\le m\le4$, $0\le r\le12$ the
[sweep test](../../../examples/pump_entry/salem/broom_sweep.rs) checks
the formula a second way. Write $L$ for all states and $K$ for the kernel
of the filtered read. On $K$, $S(T)$ has absolute determinant
$|\operatorname{Res}(F\Phi_2\Phi_3^{m-1},S)|$ by the full characteristic
law. To compute $[K:S(T)L]$ it suffices to work in the small lattice
$N$ silent at the raw tip. Indeed $S(E)$ maps $D$ histories onto all
$F$ histories, so $K=N+S(T)L$. And $S(T)x$ is silent exactly when the
tip of $x$ obeys $S$, that is, when $x\in F(T)L+N$. Thus compute
$[N:D(T)L+S(T)N]$ by Smith reduction of the actual laps. Divide the
determinant by this index: the quotient is
$[S(T)L:S(T)K]=[L:K+\ker S(T)]$, exactly the
cost of requiring a pure lift.
Run `cargo test --locked --offline --features experimental --example pump_entry broom_sweep`.
