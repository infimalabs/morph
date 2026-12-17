# Two lattices with the same count at every length

Can a perfect length sensor identify a lattice? In 16 dimensions it cannot distinguish $E_8\oplus E_8$ from $D_{16}^+$. Even at a marked shortest vector the **whole histogram of angles to the other roots is identical**. Keep the labels on the same measurements and the distinction appears.

## Count without fitting a curve

For $n=8,16$, put $D_n=\{z\in\mathbb Z^n:\sum z_i\text{ even}\}$ and $D_n^+=D_n\cup(D_n+(1/2,\ldots,1/2))$. Then $D_8^+=E_8$. Doubling coordinates represents each lattice exactly: all coordinates have the same parity, and their sum is divisible by four. These are even lattices: in the shifted coset the squared norm is $\sum(z_i^2+z_i)+n/4$. The two cosets halve the covolume of $D_n$ from 2 to 1; the lattices are unimodular. The shifted coset starts at squared norm $n/4$: it adds roots in dimension 8 but **no** roots in dimension 16.

Write $\Theta_L(q)=\sum_{v\in L}q^{\|v\|^2/2}$, $q=e^{2\pi i\tau}$. For an even unimodular rank-16 lattice this is a modular form of weight 8 on $\mathrm{SL}_2(\mathbb Z)$. That space has dimension one, and the constant coefficient is one. Thus both series are the normalized Eisenstein series of weight 8, $E_4(\tau)^2$. At squared norm $2k>0$ the count is $480\sum_{d\mid k}d^7$. The first three are **480, 61,920, 1,050,240**. This proves equality at every length; the Rust enumeration through 6 checks the coordinate constructions independently. Since both lattices are self-dual and the flat torus Laplace eigenvalues are $4\pi^2\|v\|^2$ for dual vectors $v$, this is [Milnor's isospectral, nonisometric pair](https://doi.org/10.1073/pnas.51.4.542). See [Elkies on lattice theta functions](https://people.math.harvard.edu/~elkies/aws09.pdf) and Conway–Sloane, *Sphere Packings, Lattices and Groups*.

## What does it mean to share half a lattice?

Fix the displayed coordinate alignment and take $D_8\oplus D_8$ as the common base. In one block write $v=e_1$, $s=(1/2)^8$ (eight half-coordinates), and $c=s+v$ modulo $D_8$. Each block label has order at most two.

| Lattice | Cosets above the base |
|---|---|
| $E_8\oplus E_8$ | $(0,0),(s,0),(0,s),(s,s)$ |
| $D_{16}^+$ | $(0,0),(v,v),(s,s),(c,c)$ |
| Intersection | $(0,0),(s,s)$ |

In $D_{16}$ the two integer block sums must have the same parity; adding $(s,s)$ gives the other two labels. Thus the intersection has **index two in each lattice** and Gram determinant $2^2=4$. These are even unimodular 2-neighbors: “half” counts cosets, not half the coordinates, amplitudes or energy of each vector. Their sum has eight cosets above the base, so contains each lattice with index two. It is **not integral**: $(s,0)$ and $(v,v)$ pair to $1/2$. The [Rust witness](../../examples/pump_entry/rank_sixteen.rs) checks membership on all sixteen label pairs.

Despite their different root components, adjoining the hyperbolic plane $U$ makes them isometric: both are even unimodular of signature $(17,1)$. This is the classical **indefinite** classification (Milnor and Husemoller, *Symmetric Bilinear Forms*, Ch. II), not a consequence of the finite coset test. Two $E_8$ ends [joined through two nodes](ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends) give $E_8\oplus E_8\oplus U$ with the plane exhibited. The [first Salem rung](ladder/lattice.md#add-a-hyperbolic-plane-then-choose-a-null-line) has lattice $E_8\oplus U$; at rank twelve the ladder lattice is [$\mathrm{II}_{9,1}\oplus A_2$](ladder/star.md#why-three-regimes-the-lattice-the-blend-keeps), of determinant $-3$, not a unit. The stable isometry does not identify a specified pair of clock ticks or supply a transfer rule.

## Keep the endpoints of each measured angle

Join distinct norm-2 roots if their inner product is nonzero. In the sum lattice a shortest vector occupies just one block. Each block gives a connected component of 240: its connected simple-root diagram links the simple roots, and any other root has nonzero inner product with some simple root because they span. In $D_{16}^+$ the roots are precisely $\pm e_i\pm e_j$; the same argument for the connected $D_{16}$ diagram gives **one component of 480**. An isometry would preserve the components. Counting edges, or even counting every angle at each vertex, does not suffice: at either lattice's roots the multiplicities for dot products $-2,-1,0,1,2$ are $1,56,366,56,1$.

**GA card · what the meter keeps.** A squared length is the scalar $v^2$. Polarization, $2v\cdot w=(v+w)^2-v^2-w^2$, gives the scalar part of the geometric product $vw$. No bivector measurement is needed for this test. The new information is *which two roots* produced the scalar: sorting the readings into bins throws away the connectivity. This identifies this pair, not every lattice.

## Even the period agrees; the marked actions differ

On each $E_8$ block take the [rank-eight Coxeter sweep](golden/fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell). Their simultaneous sweep $C$ has characteristic polynomial $\Phi_{30}^2$. Its sixth power fixes no nonzero vector and $K=C^6+C^{-6}$ satisfies $K^2+K=I$ everywhere. On $D_{16}$ a standard Coxeter sweep cycles fifteen axes with one sign change on wrapping and negates the last axis. Its characteristic polynomial is $(x^{15}+1)(x+1)=\Phi_{30}\Phi_{10}\Phi_6\Phi_2^2$. This even signed permutation also preserves the spinor coset. It too has order 30 and a primitive thirtieth-root component, but $C^6$ fixes four dimensions. There $K=2I$, so $K^2+K=6I$, not $I$. The golden splitting works on the order-five part of $C^6$, not on the whole space. This comparison concerns these specified sweeps, not every possible operator on either lattice.

**Where does $\mathbb Q(\sqrt{-15})$ enter rank sixteen?** Through the period, not the rank: $D_{16}$ has Coxeter number $2(16-1)=30$. Over this field each primitive $\Phi_{30}$ block splits into the [two quartics in the clock table](golden/fold.md#which-other-rungs-are-norms-from-a-quadratic-field); $\Phi_{10},\Phi_6,\Phi_2$ remain irreducible. The doubled sweep therefore has **two** such blocks, the signed sweep **one**. This distinguishes the full marked actions, not the lattices without a chosen tick. A scalar history confined to one block cannot count another copy it never reads.

Neither lattice here is Barnes–Wall or Leech. The [exact witness](../../examples/pump_entry/rank_sixteen.rs) is `cargo test --locked --offline --features experimental --example pump_entry rank_sixteen`.
