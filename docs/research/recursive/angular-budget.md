# How many radial readings fit on one equator?

Hold the equator radius $R$ fixed. Ask a device to assign a distinct phase to every possible source message in one read. The answer depends on whether a message reports **one tagged radius**, **a whole point**, or **the longitude of that point**. These experiments have different exact thresholds.

## A device for which the circumference prediction works

Take a radial encoder with $N$ bins of width $h=R/N$. Each measurement reports the name of one of $d$ channels and one of that channel's $N$ radial bins. Its alphabet has $dN$ letters. The phase encoder has radius $R$ and requires arc spacing at least $h$ between distinct codeword centers. The maximum number of phase centers is

$$
K=\left\lfloor\frac{2\pi R}{h}\right\rfloor=\lfloor2\pi N\rfloor .
$$

The cyclic gaps sum to $2\pi R$, and equally spaced centers attain the bound. A one-read encoder with an exact decoder exists precisely when $dN\le K$. For one uniformly sampled letter and deterministic coding, the least **average** error probability is $\max(0,1-K/(dN))$. Each occupied phase can identify only one letter correctly. To attain the bound, give $\min(dN,K)$ letters distinct centers and decode those centers to their assigned letters. Any remaining letter must share a center and be decoded incorrectly. So when the alphabet overflows, the worst-case error over letters is one, even if the average is small.

| Hardware with 16 radial bins | Source letters | Equator slots | Consequence |
| --- | ---: | ---: | --- |
| Six tagged radial channels | 96 | 100 | Every letter returns, four slots spare |
| Seven tagged radial channels | 112 | 100 | At least 12 letters cannot be decoded correctly in one read |
| Two jointly measured coordinates with 16 states each | 256 | 100 | At least 156 joint states cannot be decoded correctly in one read |

The real-valued budget per radial bin is $K/N$, here $6.25$, tending to $2\pi$ with increasing resolution. For every integer $N\ge1$, exactly six whole channels fit. A fractional budget can quantify average scheduled load with packet buffering across reads. The number of independent Euclidean axes remains integral. The example counts bins from center to surface and tags even the innermost one with its channel. Counting both signed directions or storing one shared origin changes the alphabet.

Several controls identify where the constant enters. Opening an arc of $\Theta$ radians with complete slots of arc length $h$ gives $\lfloor\Theta R/h\rfloor$ slots; endpoint conventions for point centers on an open arc can add one. Comparing full diameters with a complete equator gives a limiting capacity ratio of $\pi$. Independent pitches $h_r$ on radii and $h_e$ on the equator give a limiting ratio $2\pi h_r/h_e$. If guard distance means straight chord distance instead of arc distance, the maximum is $\lfloor\pi/\arcsin(h_e/(2R))\rfloor$ for $0<h_e\le2R$. At $R/h_e=1.12$ the arc rule permits seven phase centers and the chord rule permits six. These controls leave the dimension of the ball fixed.

## A whole point and an angular readout

A full independent grid state with $N$ levels on each of $d$ coordinates has $N^d$ possibilities. Its one-read threshold is $d\le\ln K/\ln N$ for $N>1$. This is a Cartesian product grid; a Euclidean ball inscribed in its bounding cube would retain only part of that grid. A ball still has a number of radius-$h$ resolution elements growing on the order of $(R/h)^d$ at fixed dimension. The upper and lower covering bounds follow respectively by a regular grid and by comparing volumes. A longitude sensor with fixed linear pitch around its circumference supplies order $R/h$ outputs. Extra independent reads, side registers, or a source supported on a lower-dimensional subset can change the comparison.

There is a second experiment requiring no tagging scheme. On the uniform sphere $S^{d-1}$ use physical longitude $(x_1,x_2)/\sqrt{x_1^2+x_2^2}$. For $d=2$ this recovers a point on the circle. For integer $d>2$ it is surjective where defined, with a fiber parameterized by the open $(d-2)$-ball of the remaining coordinates. The orthogonal subsphere where $x_1=x_2=0$ has no chosen longitude. On a full disk even a radius along one meridian is invisible to longitude. A surjection reaches every output; an injection preserves distinctions; a bijection does both. Pigeonhole overflow forces collisions and is silent about whether every output is used.

A Cartesian phase sensor might reject points with projected distance to the origin less than $\eta R$, where $0\le\eta\le1$. Longitude then becomes too uncertain relative to its position noise. With uniform spherical area and integer $d>2$, the fraction rejected is exactly

$$
P_\mathrm{reject}=1-(1-\eta^2)^{(d-2)/2}.
$$

The mean squared projected radius is $2R^2/d$ since all $d$ squared coordinates have the same mean. Longitude stays uniform by rotational symmetry. With $\eta=0.1$, dimension 140 is the first in which the sensor rejects at least half the sphere. [Derivation of both projection laws](dimension-dial.md#one-plane-two-missing-coordinates)

## Infinite precision and fractional dimension

As bare sets, a single nondegenerate interval, a circle and every positive-dimensional finite Euclidean ball all have continuum cardinality. A bijection at this level supplies neither locality nor a noise-tolerant decoder. A continuous injection of a closed Euclidean ball of dimension at least two into a circle is impossible. Its compact image would be a point, an arc, or the whole circle. The latter two can be disconnected by removing at most two points, while the ball remains path connected after removal of any two points. Conversely, even an interval can map continuously *onto* an entire square, as in Peano's construction. [Peano, *Sur une courbe, qui remplit toute une aire plane*](https://geodesic.mathdoc.fr/item/MAN_1890__36_157489/)

Fractional dimension requires a metric or scaling law. For any $D\ge1$, the interval with distance $|x-y|^{1/D}$ has box-counting dimension $D$: balls of radius $\epsilon$ have ordinary length of order $\epsilon^D$. Its topology is still that of an interval. It still embeds continuously in a circle, even at $D=2\pi$ and above. A two-way Lipschitz bound at both ends would preserve covering exponents and prevent such a map onto an ordinary arc for $D>1$. Thus the choice among address counts, physical continuity and stable metric recovery has experimentally different consequences.
