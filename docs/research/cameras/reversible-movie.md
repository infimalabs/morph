# Can a movie that looks identical backwards rule out equilibrium?

**Yes, if equilibrium means ordinary detailed balance at the stated tick.** A sign meter can give every movie exactly the same probability as its reversal, yet disagree with itself two ticks later more than half the time. That rules out detailed balance even with arbitrarily many hidden states. It does **not** tell you which way anything turned.

Try a ring of four sites marked `++−−` in clockwise order. Start uniformly. At every tick take one independent step clockwise with probability $p$, otherwise counterclockwise with probability $q=1-p$. Write $d=p-q$. Read just the sign $Y_t=\pm1$ at the current site.

- **No direction.** Reading a stationary path backwards exchanges $p$ and $q$. So does reflecting the ring by $i\mapsto1-i\pmod4$, numbering from zero. The reflection preserves every mark. Thus neither reversing a word of any length nor reversing the bias changes its probability.
- **No clue in adjacent pairs.** Each directed circuit visits the four pairs `++`, `+−`, `−−`, `−+` once each. The pair looks like two independent fair coins.
- **Keep the two-tick comparison.** Opposite steps return to the same site; equal steps reach the opposite sign. The raw product mean is $C_2=E[Y_0Y_2]=2pq-p^2-q^2=-d^2$. For $p=3/4$ the signs disagree with probability $5/8$. Changing just the marks to `+−+−` makes the sign alternate for every drive: $C_2=1$ reveals nothing about $p$.

## What does a negative product cost?

Compare **any** finite stationary Markov chain. At each visit to state $i$ the meter draws a sign from a fixed distribution for that state, independently given the hidden path. Let $P$ be the transition matrix, $\pi$ the stationary probabilities (omit zero-mass states) and $F_{ij}=\pi_iP_{ij}$ the probability of seeing the directed step $i\to j$. Ordinary detailed balance means $F=F^T$: reverse time without renaming states.

Given the middle state $i$, write $a_i$ for the mean next sign and $b_i$ for the mean previous sign. Past and future are conditionally independent, so $C_2=E_\pi[a_i b_i]$. Under detailed balance the two conditional laws coincide, giving $E_\pi[a_i^2]\ge0$. The observed negative value excludes this whole class, not just the unbiased ring.

Measure the difference between the two directed step laws in nats per tick by the relative entropy

$$
K=D(F\Vert F^T)=\sum_{F_{ij}>0} F_{ij}\log(F_{ij}/F_{ji}).
$$

For $C_2\le0$ put $z=\sqrt{-C_2}$. Then **$K\ge 2z\operatorname{atanh}z$**, and the four-site walk attains it.

1. Transposition gives $D(F^T\Vert F)=K$. In either direction keep the starting state and replace the destination by its sign. This cannot increase relative entropy: splitting each transition by the same emission probabilities preserves the ratio, then pooling destinations uses the log-sum inequality. Both starting laws are $\pi$.
2. Average the two resulting bounds. At state $i$ the half-sum of the two binary divergences is $(a_i-b_i)(\operatorname{atanh}a_i-\operatorname{atanh}b_i)/2$. For $u_i=|a_i-b_i|/2$ this is at least $2u_i\operatorname{atanh}u_i$: the integral of $1/(1-x^2)$ over a fixed length is smallest when centered at zero. Equal point masses cost zero; unequal supports give infinite half-sum.
3. $E_\pi[u_i^2]=E_\pi[(a_i+b_i)^2/4]-C_2\ge z^2$. Since $2u\operatorname{atanh}u=2\sum_{k\ge1}(u^2)^k/(2k-1)$ is increasing and convex in $u^2$, averaging gives the claim, with the limiting value $+\infty$ at one.

On the ring $K=(p-q)\log(p/q)=2|d|\operatorname{atanh}|d|$ for $0<p<1$. At $p=q$ the signs really are independent fair draws and the cost is zero. A deterministic circuit has no reverse edges and infinite cost. These are statements about the **hidden** step law. The recorded word law has zero reversal cost throughout.

The reversal convention matters. If reversal may also reflect the hidden position by the mark-preserving map $R$ above, then $F_{ij}=F_{Rj,Ri}$ even for the deterministic circuit. An unseen coordinate allowed to change sign under reversal can therefore defeat the ordinary interpretation. A meter with its own correlated memory is also outside the emission assumption unless included in the tested state.

[Dobrynin and Stroujkova](https://arxiv.org/abs/2611.24898) use switching statistics of a continuous-time sensor with correlated dwell times to bound hidden entropy production. Here the clock, statistic and sharp discrete bound are different. No heat, energy scale or physical cause is measured.

## Can a second ring tell which way?

Use **only** $z$ from the four-site reading. Keep the step probabilities, not the physical speed, and start uniformly on a six-site ring marked `001011` clockwise. For products assign opposite signs to the two bits. Before looking at its record, predict

$$
C_2^{(6)}=(1-2z^2)/3,\qquad
|\Pr(0010)-\Pr(0100)|=z(3+z^2)/24.
$$

A shift by two sites in either direction matches two of six signs, for product mean $-1/3$; a return matches all. This gives the first prediction. For `0010` the first pair traverses the unique `00` edge. Starting at site zero the next step must also be clockwise, then either step works. Starting at site one requires two counterclockwise steps and one clockwise. Hence $6\Pr(0010)=p^2+q^2p$. Exchange $p,q$ for the reversed word. Subtraction gives $(p^3-q^3)/6=d(3+d^2)/24$ for the signed difference.

Four frames are necessary for this direction test. In any stationary binary record, counting `0` with its two possible extensions on either side gives $\Pr(01)=\Pr(10)$. Extending `00` and `11` likewise pairs `001` with `100` and `011` with `110`; every other triple is a palindrome. Compare [Arola-Fernandez and Lacasa](https://arxiv.org/abs/2303.11868) on the binary word limit.

For $p=3/4$ or $1/4$ the predictions are $1/6$ and $13/192$. The signed excess identifies the bias only with a known clockwise ordering and bit convention. If the six-site walk instead takes fair steps, the results are $1/3$ and zero. Either mismatch rejects the shared-drive model; matching both would not identify a unique mechanism. Reversing the bias alone passes both magnitude tests.

## What does skipping frames buy?

Over $2m$ steps, recording through both endpoints costs $2m+1$ one-bit readings at full rate or $m+1$ at half rate, excluding the common clock and run identity. At half rate the four-site transition $P^2$ stays put with probability $2pq$ and jumps across with probability $p^2+q^2$. It is symmetric. Even the signs alone follow a symmetric two-state chain: consecutive recorded signs have product mean $-d^2$, those two **recorded** steps apart have mean $d^4$.

So a reversible **discrete** model fits if the recorded step is the only known tick. If the caller certifies two original steps per sample, those very same adjacent readings still test the original $C_2$. And no stationary ordinarily reversible continuous-time Markov chain with the stated meter can give a negative product at **any** positive time: split that interval in half and condition on its midpoint as above. For $d=0$ independent fair emissions suffice.

These are exact probabilities, not a verdict from one short tape. For example, take one product from each of $n$ independently restarted stationary tracks. Its sample mean has variance at most $1/n$, so an error of at least $r>0$ has probability at most $1/(nr^2)$. At that allowance, withhold the exclusion if the interval reaches zero. Overlapping windows on one track do not provide those independent restarts.

Run `cargo test --locked --offline --test research_witnesses reversible_movie`. The [integer replay](../../../tests/research_witnesses/reversible_movie.rs) enumerates paths for $p=k/8$ from zero to one, checks the hidden transitions and the slower clock separately, and tests both six-site predictions without fitting to the second ring.
