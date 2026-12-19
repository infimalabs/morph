# What can unnamed marks tell us about a hidden loop?

Before there is a test, “nothing” and “one undivided whole” both give
an empty record. That does not identify an empty set with a singleton.
Presence, timed silence, or a clock would already be a test. With no
such test, even processing the record with independent coins cannot
separate the descriptions. Now supply a nonempty finite set of marks
and a test of whether two marks are the same. A singleton gives one
possible answer to that comparison, not zero underlying marks.

## When is a third mark forced?

Give a rule three interchangeable slots. Every two entries, even two
equal ones, must have exactly one completion. Renaming all marks by
any permutation must leave the rule unchanged. **The only possibilities
are one mark, or three marks with legal triples all equal or all
distinct.** Equal inputs cannot produce an unlike output.

To see why, sort the triples by equality pattern. Each pattern is
accepted in full or not at all. If exactly two equal were legal, a
pair of different marks could be completed by repeating either one.
That gives two answers, so this pattern is forbidden. An equal pair
must now complete by repeating its mark. A distinct pair can only
complete with a third mark. All remaining marks are interchangeable,
so there must be exactly one of them. The one-mark case has only the
all-equal triple.

This is the three-point [Steiner quasigroup](https://arxiv.org/abs/1411.5194):
write $x*y$ for the completion. The extra hypothesis here is invariance
under **every** renaming, not just the algebra's own symmetries. Once
one mark is chosen as $0$, assign the others $1,2$ in either order.
Then the triple equation is $x+y+z=0\pmod 3$, and the usual addition
is $x+y=0*(x*y)$. Choosing the origin makes addition possible in
these coordinates; it leaves the sign of the unit arbitrary. Changing
both choices gives $x\mapsto\pm x+c$, all six renamings. None of this
assumes the [coherent regrouping law](after-discard.md#what-can-an-exchange-reveal-about-a-repeated-split).
In fact, completion itself need not associate: $(0*0)*1=2$ but
$0*(0*1)=1$.

**Change just one assumption.** At two marks, drop invariance under
global renaming: the anchored even-parity triple completes any pair
uniquely, but exchanging the two marks sends `000` to the illegal
`111`. Keep invariance and change arity instead. Two slots can require
opposite marks. Four slots can work on either two or four marks:
permit four equal or two pairs on both alphabets, and also four distinct
on the four-mark alphabet. Three equal complete with that mark; a
pair and a singleton complete with the singleton. With three distinct
on the four-mark alphabet, only the missing mark completes the word.
The third mark is forced by the original hypotheses, not by a binary
choice, by symmetry alone, or by a physical process.

## Which boundary reading can expose the loop?

**Predict before seeing the third port.** Join triples by requiring the
same mark at both ends of each wire. Compare one triple with three
leaves against a triangle with one leaf per vertex. Sample uniformly
over complete legal assignments, including the hidden wires. The
boundary observer knows the port names but can only compare marks.
Every two-port reading has the same law in both setups. Can exactly
two of the three marks agree?

**On the triangle, yes, with probability $2/3$; on the star, never.**
In fact the named two-port marginals would both be uniform, even if
names for the marks were supplied. The star has nine legal boundary
words, each with one filling. Any two marks force the third. The
triangle has all 27 boundary words, each with one filling, including the
18 words with exactly two equal. An observed repeated pair with a
different third mark rules out the star under this sampling rule; the
absence of that pattern on a finite sample does not rule out the triangle.

**What wiring changes.** Let $v$ be the number of trivalent vertices
and $e$ the number of internal wires. The internal graph is connected;
there is at least one leaf. Write $b$ for the sum of leaf marks
incident to each vertex and $u$ for the vector of wire marks. Over
$\mathbb F_3$ the equations are $Iu=-b$, where the unsigned incidence
matrix $I$ has a column with a one at each endpoint (two at the same
vertex if a wire uses two slots there). Use the usual
[unsigned incidence rank argument](https://www.cs.cmu.edu/afs/cs/user/glmiller/public/Scientific-Computing/F-07/RelatedWork/GodsilRoyle163-179.pdf)
(Godsil and Royle, §8.2), here over the three-element field: a row
multiplier in the left kernel must change sign across every wire.
In a connected bipartite graph only one scalar is free. An odd cycle
requires that scalar to be its own negative, hence zero here. This
gives the entire boundary law:

| Interior | Legal boundary words | Fillings per legal word |
| --- | --- | ---: |
| Bipartite | Sum of leaf marks on one side equals the sum on the other | $3^{e-v+1}$ |
| Contains an odd cycle | All words | $3^{e-v}$ |

The left-kernel condition is sufficient as well as necessary by rank;
all nonempty solution sets are translates of the same kernel. The
bipartite condition uses the signed leaf sum modulo three, not selected
mark names: any global renaming preserves the local equations. If there
are $\ell$ leaves, there are $3^{\ell-1}$ legal words in the bipartite
case (one leaf is determined by the others), and $3^\ell$ in the odd case.
Each case is uniform on its support. This counts **fillings**, not
weights assigned by the observer, and assumes no dynamics of sampling.

**A loop that no boundary reading exposes.** Give a square one leaf
per vertex, with ports $1,2,3,4$ in cyclic order. Compare a tree of
two joined triples with ports $1,3$ at one and $2,4$ at the other.
Both impose $b_1+b_3=b_2+b_4\pmod 3$ on the four leaf marks.
The square has three fillings where the tree has one. Normalization
removes that factor, so even the full named boundary table ties, and
therefore every equality-only reading ties too. Changing how whole
assignments are sampled would be a different model.

**Binary control, same wiring.** With the anchored even-parity triple,
plus and minus coincide over $\mathbb F_2$. The left kernel is the
constant row for *every* connected interior. The boundary has even
parity and there are $2^{e-v+1}$ fillings for each legal word. The star
and triangle now give the same four even boundary words with probabilities
$1/4$ each, despite the triangle having two fillings per word and the
star one. The loop distinction relied on the rule, not the drawing.

Run `cargo test --locked --offline --test research_witnesses unnamed_marks`.
The [exact replay](../../../tests/research_witnesses/unnamed_marks.rs)
enumerates relations by equality patterns, then independently counts
all assignments on the four wirings using literal local tests. The
finite replay checks the examples; the sign-change argument covers the
stated family. No geometry or physical emergence is inferred.
