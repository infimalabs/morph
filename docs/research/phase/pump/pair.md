# What does a pump resting value add up to?

The coefficient three has a simple source: cubing a sum gives a cross term of three times the product times the sum. This gives the resting value a useful hidden-pair representation. It does **not** establish that the pump has two independently observable parts, or that its next tick turns a hidden rotor by a fixed angle.

## Classical identities: same visible sum, different products

**Cardano's pair.** Write $x=u+v$ and choose $uv=q/3$. Then $(u+v)^3=u^3+v^3+3uv(u+v)$ gives $u^3+v^3=1$ at rest. The two cubes are the roots of $t^2-t+(q/3)^3=0$. Going back from the visible $x$ and known product requires only the quadratic with sum $x$ and product $q/3$, not independent choices among cube roots.

Below $q=3/2^{2/3}\approx1.889881575$ the positive rest has two real factors: opposite signs for negative charge, a zero factor at unity's charge zero, and both positive up to the fold. At the fold the positive root has coincident real factors; the double negative root already has a conjugate pair at ±120°. Above the fold all three real rests have conjugate pairs of radius $\sqrt{q/3}$. A negative real factor has an argument of half a turn, but that sign is not a rotating plane.

**Reciprocal trace.** Instead choose $x=w+w^{-1}$. This product is always one. For $|x|<2$ the factors are unit phasors, while for $|x|>2$ they are real reciprocal stretches. The positive branch reaches $x=2$ at $q=3.5$; the outer negative reaches $x=-2$ at $q=4.5$. At either endpoint the factors coincide. The inner negative stays on the circle. Neither boundary is the Cardano fold. For example the positive rest at −3 has two *real* Cardano factors but a *unit-circle* reciprocal pair. At +3 the two readings coincide for every root because the products agree.

Substitute the reciprocal trace into the cubic and multiply by $w^3$. The result is $w^6+(3-q)w^4-w^3+(3-q)w^2+1$. Every nonreal trace or real trace strictly outside $[-2,2]$ contributes one root outside and one inside the circle; a real trace inside the closed interval contributes two on it, with multiplicity. At +2 the polynomial factors as $\Phi_3\Phi_{10}$, at +3 it is $\Phi_{18}$; multiply the cyclotomic factors to verify. At +4 the lift is the [shared sextic](../salem/ladders.md#rungs-shared-by-plastic-and-golden), not a scalar pump law.

## What tripling reveals, and what it erases

On a unit pair $x=2\cos\theta$, the new sum after cubing each factor is $2\cos(3\theta)=x^3-3x$. At +3 the six input angles are ±20°, ±100°, ±140°. Cubing yields only ±60°, both with trace 1. Knowing $x$ and the product gives the unordered pair by a quadratic. Tripling a trace cannot recover a lost branch.

## Which powers preserve the rest label?

**Classical construction.** Write $D_n(x,p)=u^n+v^n$ for $x=u+v$, $p=uv$. Since both parts satisfy $z^2=xz-p$, start at $D_0=2$, $D_1=x$ and iterate $D_{n+1}=xD_n-pD_{n-1}$. These are Dickson polynomials; at $p=1$ they give $2\cos(n\theta)$ from $x=2\cos\theta$. There is no highest algebraically meaningful power. Composition must also carry the product: $D_m(D_n(x,p),p^n)=D_{mn}(x,p)$. With a reciprocal pair, negative powers give the same real reading as positive ones.

| Power | Trace for arbitrary product | Full-turn equation at $p=1$: factorization of $D_n(x,1)-2$ |
|---:|---|---|
| 5 | $x^5-5px^3+5p^2x$ | $(x-2)(x^2+x-1)^2$ |
| 6 | $x^6-6px^4+9p^2x^2-2p^3$ | $(x^2-4)(x^2-1)^2$ |
| 7 | $x^7-7px^5+14p^2x^3-7p^3x$ | $(x-2)(x^3+x^2-2x-1)^2$ |

The repeated factors identify a phase and its opposite. The fifth-turn quadratic gives $1/\phi$ and $-\phi$; $\phi$ itself is the positive **tenth**-root trace at 36°. The sixth-turn factors give just $2,1,-1,-2$. The seventh-turn cubic has roots $2\cos(2\pi k/7)$ for $k=1,2,3$. It is a different cubic from plastic: all three roots are real. None of these identities describes a sequence of Newton updates.

For a known charge and its three possible rests, power $n$ maps a phase label $k$ to $nk\bmod L$; the real trace identifies $k$ and $-k$. Multiplying the angles and reducing them up to sign gives:

| Charge and possible unsigned input angles | Fifth power | Sixth power | Seventh power |
|---|---|---|---|
| +2: 36°, 108°, 120° | 36° and 108° both give 180°; 120° stays distinct | 144°, 72°, 0° respectively: all three distinguishable | Swaps 36° with 108°, fixes 120° |
| +3: 20°, 100°, 140° | Cycles 20° → 100° → 140° → 20° | All give 120°, hence trace −1 | Traverses the fifth-power cycle in reverse |

At +3, **taking the fifth power then the seventh restores the real label**, in either order: $5\cdot7=35\equiv-1\pmod{18}$. It conjugates the oriented phase rather than restoring it. Multiples of three erase the label at this station; every other power distinguishes all three. At +2, multiples of five merge at least two labels, and multiples of thirty merge them all; every other power distinguishes all three. Larger powers repeat these results modulo 18 and 30 respectively. Choose a power for the distinction needed: the sixth is a common reference at +3 and a branch discriminator at +2. This exact census does not measure noise margins or supply a new observation by computing another function of the same known input.

A hidden pair encodes the scalar; it need not be an independently moving rotor. In a unit plane with $B^2=-1$, the phases $\cos\theta\pm B\sin\theta$ have the same real sum. Computing a power of that sum is not measuring the missing orientation.
