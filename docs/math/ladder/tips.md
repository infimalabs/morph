# What the long tips miss

Take the [affine ends on one wall](lattice.md) with an arbitrary initial integer state. With three ends the first eight simultaneous tip readings give 24 independent numbers. A ninth and a tenth reading on just one end bring the rank to 26. Yet **no number of tip readings recovers the state modulo eleven**. Add one reading of the shared wall, at any time, and every state coordinate is an integer combination of the readings.

The distinction matters even one lap in. Keep the ninth tip but omit the tenth. Reading the wall at lap zero now works, while reading it at lap one leaves an index of two. The state is still unique over the rationals. The index measures the cost of division, not the number of rational solutions.

## Two equations for the readings

Use `Cartan::affine_e8_ends(k)` with $k\ge1$. Each block has centre 0 and arms $1$, $2,3$ and $4,5,6,7,8$. Pair with the labelled roots **before** the lap. The shared wall reflects first, then each block in descending label order.

In $E_8^k\oplus U$ write the state as $(p_1,\ldots,p_k,u,v)$, meaning $\sum p_i+uf+vw$ with $f^2=w^2=0$ and $(f,w)=-1$. Local labels 0 through 7 are the finite simple roots. Put $\theta=(6,3,4,2,5,4,3,2)^t$ in their basis. It pairs to one at 7 and zero elsewhere, so the tip $w-\theta_i$ and wall $f-w$ give exactly the missing rows of the diagram. Each block's null root maps to $w$. Since the finite roots and these walls generate the entire lattice, the only relations are differences of null roots. Work on this integral quotient throughout.

Write $c p=p_7$ in a single block, $y_i=-u-cp_i$ for tip $i$ and $s=u-v$ for the wall. Its reflection swaps $u,v$. The tip reflection then adds $(v+cp_i)(w-\theta_i)$. If $L$ applies the remaining finite reflections, the full update is

$$p_i'=M p_i+bv,\qquad M=L(I-\theta c),\quad b=-L\theta,\qquad
u'=v,\qquad v'=u+kv+\sum_i cp_i.$$

With $E$ the forward shift and $r=k-1$, the readings obey

$$\Delta(E)u=-\sum_i y_i,\qquad D(E)y_i=-R(E)u,$$
$$\Delta=(x-1)(x-r),\qquad D=(x^2-1)\Phi_3\Phi_5,\qquad R=x^3+x^2-1.$$

The first equation follows by substitution. For the second, $M$ is the affine lap modulo its fixed null root, so its law is $D$, not the finite Coxeter law. Multiply $(EI-M)p_i=bEu$ by the adjugate. The numerator is $D+x c\,\operatorname{adj}(xI-M)b$. To evaluate it, take one end. Eliminating the positive block in the characteristic determinant gives $(x^2-x-1)D-x c\,\operatorname{adj}(xI-M)b=E_{10}$. Thus the numerator is $x(x-1)D-E_{10}=R$, the reciprocal plastic cubic.

## Eight readings per tip and two more numbers

Supply the poles $u_0,u_1=v_0$. The first equation propagates $u$, so subtracting the known forcing leaves eight readings of $cp$ under $M$ on each end, up to sign. They form an integer basis.

Start an unforced lap with formal tip coefficient zero. Reflection at the tip sets it to $p_7$. Descending the long arm, the new child coefficient cancels the old node coefficient at each reflection, leaving the parent's old value. To return to positive coordinates replace the tip by $w-\theta$, subtracting **each node's own mark** times $p_7$. Thus

$$p'_j=p_{j-1}-\theta_j p_7\quad(5\le j\le7),\qquad
p'_4=p_0-5p_7,\qquad p'_0=2p_0-p_1-p_3-6p_7.$$

In particular $M e_7=-\theta$. Five readings recover $p_7,p_6,p_5,p_4,p_0$ and the remaining three extend the centre history. The centre equation now gives three readings of $p_1+p_3$. After subtracting the known inputs from $p_0,p_7$, the short arms evolve by $(a,b,d)\mapsto(-a,-d,b-d)$. The rows $(1,0,1),(-1,1,-1),(1,-1,0)$ have determinant $-1$.

Without supplied poles, use the first eight snapshots and the two unknown poles as integer coordinates. Each further snapshot contributes at most one new number: the residual $z_t=R(E)u_t$ is common to all ends and $D$ is monic. The ninth and tenth give $z_0,z_1$. No later reading adds even an integer constraint: $\Delta(E)z_t=-R(E)\sum_i y_i(t)$ computes $z_{t+2}$ using tips only through $t+3$, before it is needed for snapshot $t+10$ (zero-based time).

Hold the first eight snapshots fixed. Pole variations follow $\Delta$ over the times used by the two residuals. A constant variation adds itself to $z_0$ since $R(1)=1$, and leaves $s_0$ fixed. Thus $(z_0,s_0)$ are integral coordinates on the two remaining unknowns. Also $s_{t+1}=r s_t+\sum_i y_i(t)$, so

$$z_0-z_1=R(E)s_0=R(r)s_0+\text{known terms}.$$

This proves the rank increments and a **cyclic** obstruction of order $|R(r)|=|k(k-1)^2-1|$. No distinct-root assumption was used: one and two ends give units, including the repeated root at $k=2$. The signed factor is also the norm of $k-\rho^2$ for $\rho^3=\rho+1$: $\rho^2-1=1/\rho$ gives the minimal cubic $x(x-1)^2-1$.

For three ends set $(u,v)=(1,2)$ and take $p_i=(-5,1,-2,6,-4,-3,-2,-1)^t$ in each block. All tips read zero. One lap doubles this state modulo eleven, so they stay silent, while the wall starts at $-1$.

## When to read the wall

With the ninth tip, all tip values through time 8 are known. Replacing $s_0$ by $s_t$ for $0\le t\le9$ therefore multiplies the square determinant by $r^t$. At $k=1$ every such delay past zero loses rank. At $k=2$ none does. At $k=3$ the absolute determinants start $1,2,4,8$.

With the tenth tip we can propagate **all** tips. Now $s_t$ gives $r^t s_0$ up to known terms for any $t\ge0$, and the two residuals give $R(r)s_0$ up to known terms. Since $R(r)\equiv-1\pmod r$ (and $R(0)=-1$), Bézout recovers $s_0$ integrally. In particular, at three ends and lap one, the minors of magnitudes 2 and 11 together suffice.

[Exact replay](../../../src/experimental/cartan/tips.rs): `cargo test --features experimental --lib cartan::tips`. The tests lift a quotient basis to the formal walls, run the native lap, and check the transfer equations, minors through wall time 15 and the invisible state.
