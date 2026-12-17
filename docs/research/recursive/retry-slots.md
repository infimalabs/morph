# Spread one wave of retries without knowing the client count

Sixteen clients fail together. They have tickets `0..15` and 64 permitted delay slots, including zero. On the golden turn the closest two retries are **two slots apart**; each occupied slot has one client. No client needs to know that there are sixteen. A coordinator that knows the count can do better: even spacing leaves **four** slots between retries. With independent uniform jitter the chance that some slot is shared is **87.10%**; in the seeded sample one slot gets three clients.

```sh
cargo run --locked --offline --release --example retry_slots -- 64 24
cargo run --locked --offline --release --example retry_slots -- 3 5
```

The [example](../../../examples/retry_slots.rs) prints every prefix from one through the selected count. A row reports the smallest **linear** distance between two assigned slots (zero for a collision, undefined for one client) and the maximum population of any slot. The slot before the deadline is not adjacent in time to the first slot. A slot is an integer duration chosen by the host; neither timer precision nor retry success is modeled.

## A bound on the actual grid

Let $D=2^{64}$, $K=\texttt{turn::golden}(1)$, and let $W>0$ be the number of slots. On ticket $i$ the client computes just

$$p_i=iK\bmod D,\qquad s_i=\left\lfloor Wp_i/D\right\rfloor.$$

These are [`turn::golden` and `turn::rank`](../../proofs/turn.md); there is no floating-point choice of slot. For tickets in a consecutive block of $n\ge2$ numbers, define

$$m_n=\min_{1\le d<n}\min(p_d,D-p_d),\qquad b_n=\left\lfloor Wm_n/D\right\rfloor.$$

**Proof.** A pair of tickets differs by some $d$ in this range; its shorter arc has length $\min(p_d,D-p_d)$ regardless of the block's starting ticket. The linear distance of the two unfloored positions is at least that arc. For $y\ge x$, $\lfloor y\rfloor-\lfloor x\rfloor\ge\lfloor y-x\rfloor$, so every pair of slot delays is at least $b_n$ apart. In particular $W\ge\lceil D/m_n\rceil$ certifies no coincidence. A zero bound need not mean a collision. One can compute the certificate in one pass through the ticket differences: the next prefix introduces exactly one new difference. **The client never does this pass**; it audits a proposed window size. The sorted slot census in the example checks the bound independently on each printed prefix. No claim depends on substituting a true irrational rotation for the stored odd machine word.

Even spacing uses $s_i=\lfloor iW/n\rfloor$ on dense ranks $0\le i<n$. Consecutive gaps differ by at most one; the first gap attains $\lfloor W/n\rfloor$. The slot bins have $\lfloor n/W\rfloor$ or $\lceil n/W\rceil$ clients, so the largest has $\lceil n/W\rceil$. This divides a window into equal shares, not an assertion that including both extreme slots can never improve the minimum linear gap. For independent uniform jitter the probability of any collision is

$$1-\prod_{i=0}^{n-1}(1-i/W) \quad(n\le W),\qquad 1\quad(n>W).$$

The product counts successive chances of choosing an unused slot. The printed number evaluates its log using `ln_1p` and `exp_m1`; it is rounded, not a measurement from the random column. That column is one reproducible SplitMix64 sample, using rejection before modulo reduction. No independence guarantee is claimed for a fixed seed.

## Churn and doubling the window

On a fixed window, adding a ticket never moves a survivor; removing one cannot reduce the minimum gap among the rest. Holes change which bound applies: use the span from smallest to largest ticket, **not** the number still active. Subsetting an interval cannot introduce a closer pair than that interval had. Even spacing instead requires assigning dense ranks again when the roster changes.

On doubling $W$, an existing slot $s$ becomes either $2s$ or $2s+1$. Two survivors that were in distinct slots stay distinct; a former tie can persist. New arrivals can break an old gap. A run with six clients at each of three common failure instants gives:

| Slots | Active tickets | Certified gap from span | Actual gap |
|---:|---|---:|---:|
| 64 | 0,1,2,3,4,5 | 5 | 5 |
| 128 | 0,2,3,5,6,7 | 11 | 11 |
| 256 | 0,3,5,7,8,9 | 14 | 23 |

The trial gives each attempt a **common time origin**. Independent clients that start their next timer after their own previous retry need not share that origin. Different delay slots can then become the same wall-clock time. A minimum cooldown common to all clients simply translates the wave; independently skewed clocks do not.

## When to use something simpler

- No dense, stable tickets? Reusing the same ticket repeats the same delay. Even distinct hashed identities provide no small-span certificate: the valid ticket words `0` and `17428512612931826493` map to positions 0 and 1, hence to the same slot for every supported window. Distinct hash outputs need not be consecutive tickets. Independent jitter avoids a ticket allocator; it gives a probability rather than a spacing guarantee.
- Not enough slots? With three slots and three clients the golden slots already collide, whereas the counted even schedule still assigns one per slot. With more clients than slots *no* policy avoids collisions.
- A server that wakes once to commit a batch wants the opposite objective: sixteen occupied slots mean sixteen wakeups instead of one. Nor is slot zero desirable when the service explicitly asks everyone to wait. Honor the host's retry policy before choosing offsets.

Use this rule for a synchronized pool with already-issued stable, compact tickets and a useful minimum spacing. Otherwise the count-aware schedule or independent jitter can be a better fit. The experiment needs neither a retry policy nor a new data structure in the Morph kernel.
