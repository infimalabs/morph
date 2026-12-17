# Reconstruct a finite tree from neighbor counts

Suppose the rows and columns of a nonnegative integer matrix $B$ name classes of **all vertices**. Every vertex in class $i$ is to have exactly $B_{ij}$ neighbors in class $j$, including when $i=j$. Let $n_i$ be the proposed positive integer class sizes, $N=\sum_i n_i$, and $d_i=\sum_j B_{ij}$. Assume at least one class and connected support (irreducible $B$).

There is a finite unweighted tree with these counts **if and only if**

$$n_i B_{ij}=n_j B_{ji}\quad(i\ne j),\qquad \sum_i n_i d_i=2(N-1).$$

When it exists it is unique up to an isomorphism preserving the named classes. Neither individual vertex labels nor an ordering of siblings are determined.

**Necessity.** Count the edges between two different classes from both ends. Count the ends of all edges: a tree on $N$ vertices has $N-1$ edges.

**Construction.** With more than one class every degree is positive by connectivity, and the weighted mean degree is $2-2/N<2$. Choose a class $i$ of degree one. Its unique neighbor class $j$ is distinct from $i$, or $i$ would be isolated in the support. Remove row and column $i$. Exactly $n_i=n_jB_{ji}$ edges were prescribed between them, so the degree sum drops by $2n_i$ and the vertex count drops by $n_i$. Balance still holds. The remaining support is connected: a path between two remaining classes never needs the removed leaf class.

With just one class the budget becomes $n(2-d)=2$. The only solutions are one isolated vertex and two vertices joined by an edge. Start with that tree and reverse the removals. For each vertex of class $j$ attach $B_{ji}$ **new leaves** of class $i$. This uses exactly $n_i$ leaves, restores both neighbor counts, and keeps a connected simple tree. No additional parity or simplicity constraints are needed. In any realization the same class had to consist entirely of these leaves; any isomorphism of the smaller trees extends by arbitrary bijections between the leaf sets at matching parents. This proves uniqueness by induction, including when several classes could be peeled first.

The [edge replay](../../tests/class_lift.rs) counts neighbors from the constructed edges and checks connectivity independently. It covers both terminal trees and distinguishes a failure of balance from a failure of the degree budget. Run `cargo test --test class_lift`.

This test is for ordinary adjacency. On one color alone, a diagonal of the squared adjacency counts two-step returns, and a connector touching three classes can produce a triangle of two-step links. Applying the degree budget directly to that matrix would reject valid trees. The [quartic exclusions](ladder/quartic-obstructions.md#hub-classes) treat the hub problem separately.
