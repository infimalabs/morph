# Which quadratic numbers are tree stretches?

A [quadratic number above one](#which-quadratic-numbers-occur) is the stretch of a finite tree exactly when it is a unit of norm one. A tree's [stretch](trees.md) is the spectral radius of its Coxeter element, not just any root of the Coxeter polynomial. Two-coloring relates it to the adjacency spectral radius $\mu$ by $\lambda+1/\lambda=\mu^2-2$ when $\mu>2$. For cubic and higher degrees, see [Which tree stretches occur in degree three and higher?](higher-degree.md).

## Which quadratic numbers occur?

**Exactly the units of norm one: the roots above one of $x^2-tx+1$ with an integer $t\ge3$.** The Coxeter polynomial is monic, integral and reciprocal. Its roots are positive or on the unit circle, because [two-coloring](../plastic/reflections.md#can-a-diagram-carry-plastics-sixth-turn) makes $\lambda+1/\lambda=\mu^2-2$ real and at least $-2$. If a quadratic $\lambda>1$ is a root, so is $1/\lambda$, which is then an algebraic integer, so $\lambda$ is a unit. Its conjugate is real and not $\pm1$, hence positive. So the norm is $+1$, the conjugate is $1/\lambda$, and $t=\lambda+1/\lambda$ is an integer above 2. Conversely, the star with $t+2$ leaves has $\mu=\sqrt{t+2}$, so its stretch solves $\lambda+1/\lambda=t$.

Golden, whose conjugate is $-1/\phi$, is never a stretch. Neither is any [metallic mean](trees.md#which-tree-reaches-every-metallic-mean), a root of $x^2-mx-1$: those are ceilings only. Their squares are stretches, at $t=m^2+2$: $\phi^2$ at $t=3$, on the five-leaf star and on [the degree-three tree with two leaves per spoke](trees.md#can-three-arms-pass-2), and silver's square at $t=6$.

## Which maximum degrees occur?

**A tree with the stretch of trace $t$ can have maximum degree $r$ exactly when $(t+6)/4<r\le t+2$.** In adjacency terms the radius is $\sqrt k$ with $k=t+2$. [Dong and Zhang](https://arxiv.org/abs/2504.06617), Theorem 4, show that a tree with spectral radius $\sqrt k$ and maximum degree $r$ exists exactly when $k/4+1<r\le k$. The two bounds hold for every tree, by Stevanović's inequality, their Theorem 1; the existence is theirs. Read the other way, maximum degree $r$ carries exactly the traces with $\max(3,r-2)\le t\le4r-7$. Maximum degree three carries $\phi^2$, $2+\sqrt3$ and $(5+\sqrt{21})/2$ and nothing else.

## How is a witness built?

Grow the tree down from a hub. In the coordinate $x=\sqrt k\,q$ of Dong and Zhang's pendant recursion $q=\mu-\sum_i1/q_i$, a leaf has $x=k$, a node whose children have values $x_j$ has $x=k\bigl(1-\sum_j1/x_j\bigr)$, and the hub needs $\sum_i1/x_i=1$ over its $r$ children. Every value is rational.

**When $2r>k$, one depth-two tree does:** a hub of degree $r$ whose neighbors each carry $k-r$ leaves. Its Perron vector is $r$ on the hub, $\sqrt k$ on the neighbors and $1$ on the leaves.

Below that, through $k=10$, six cases need deeper branches. Write $u\leftarrow a\times v$ for a node of value $u$ with $a$ children of value $v$; a lone child has no factor. None of these trees is claimed to be smallest.

| $k$ | $r$ | Hub's children | Branches | Nodes |
|---:|---:|---|---|---:|
| 6 | 3 | $3\times3$ | $4\leftarrow2\times6$; $3\leftarrow2\times4$ | 22 |
| 7 | 3 | $\frac{13}3$, $2\times\frac{13}5$ | $6\leftarrow7$; $\frac{14}3\leftarrow2\times6$; $\frac{13}3\leftarrow6,\frac{14}3$; $5\leftarrow2\times7$; $\frac{21}5\leftarrow2\times5$; $\frac{11}3\leftarrow2\times\frac{21}5$; $\frac{35}{11}\leftarrow2\times\frac{11}3$; $\frac{13}5\leftarrow2\times\frac{35}{11}$ | 135 |
| 8 | 4 | $2\times\frac{16}3$, $2\times\frac{16}5$ | $6\leftarrow2\times8$; $\frac{16}3\leftarrow2\times6$; $5\leftarrow3\times8$; $\frac{16}5\leftarrow3\times5$ | 41 |
| 9 | 4 | $7$, $3\times\frac72$ | $7\leftarrow2\times9$; $6\leftarrow3\times9$; $\frac92\leftarrow3\times6$; $\frac72\leftarrow6,2\times\frac92$ | 97 |
| 10 | 4 | $\frac{70}{13}$, $3\times\frac{70}{19}$ | $8\leftarrow2\times10$; $\frac{13}2\leftarrow10,2\times8$; $\frac{70}{13}\leftarrow3\times\frac{13}2$; $7\leftarrow3\times10$; $\frac{40}7\leftarrow3\times7$; $\frac{19}4\leftarrow3\times\frac{40}7$; $\frac{70}{19}\leftarrow3\times\frac{19}4$ | 389 |
| 10 | 5 | $10$, $4\times\frac{40}9$ | $9\leftarrow10$; $6\leftarrow4\times10$; $\frac{40}9\leftarrow2\times9,2\times6$ | 62 |

Replay `cargo test --locked --offline --features experimental --lib quadratic_stretches`. For each $t$ from 3 to 8 and each allowed $r$, 30 trees in all, it builds the tree above and checks the following in exact arithmetic:

- the hub condition;
- that the largest degree is exactly $r$;
- positive whole weights whose neighbor sum is the weight on the hub's color class and $k$ times it on the other;
- through the crate's reflections, that the bipartite Coxeter element maps the plane of the two classes by trace $t$ and determinant one.

Scaling the second class by $\sqrt k$ gives the Perron vector, so $\sqrt k$ is the spectral radius. On trees of at most 30 nodes the replay also divides $x^2-tx+1$ out of the Coxeter polynomial. It proves only these cases; the theorem covers every $t$.
