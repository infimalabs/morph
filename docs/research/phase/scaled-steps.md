# When does a gradual change repeat the same shape?

A limit on change does not imply self-similarity. From a positive size $x$ toward a positive target $T$, move by the smaller of $|T-x|$ and $x/4$, in the direction of the target. For $s>0$ both arguments of the minimum scale by $s$. Thus the next state from $(sx,sT)$ is $s$ times the next state from $(x,T)$; induction gives the same relative path, tick for tick.

A fixed quarter-unit limit fails already on the first step: 1 toward 2 becomes 1.25, but 2 toward 4 becomes 2.25, not 2.5. Equivariance is also not reversal: increasing 8 by a quarter gives 10; decreasing 10 by a quarter gives 7.5. The inverse divides by 1.25.

In a split, retaining both siblings lets a merge recover the parent by addition. The child 2 alone fits either `(2,6)` or `(2,2)`. A bound on how small a child may be does not choose a scale factor or preserve its missing sibling.
