# When can a participant tell whether it leads?

With at most eleven sites, a participant reading `001011` repeated can
prove it leads after eleven rounds. With twelve allowed, those same
readings can come from a six-site ring with one leader or a twelve-site
ring with none. No number of further readings can separate that pair.
Before the twelfth bit, however, a third ring can still make another
reading useful. A participant must ask what all its remaining explanations
imply, not whether it has found one indistinguishable pair.

## What the participant can read

Every site starts with one bit. A shared orientation, reliable synchronous
rounds, and an exact size $n$ or a size bound $3\le n\le N$ are supplied.
At round zero a site reads its own bit; each round it sends its held bit
and receives the old bit from its incoming neighbor. Thus a site sees the
infinite repetition of its own incoming rotation. No site knows an ID,
marked origin, full ring, or allotted privilege. For context, [Fusco and
Pelc](https://arxiv.org/abs/1508.01300) analyze the role of knowledge and
symmetry in election with anonymous network views in the LOCAL model;
that model allows richer messages than this one-bit replay.

Elect the unique lexicographically least incoming rotation, if it is
unique. For a word of length $n$ whose infinite repetition has least
positive period $p$, the first $p$ rotations are distinct and each appears
$n/p$ times. Indeed, any other period $m$ must be a multiple of $p$:
reducing the shift by $m$ modulo $p$ would otherwise give a smaller
positive period. So when $n=p$ there is one leader and the rest are
followers. When $n>p$ no unique election exists. A local role is not a
commit token, roster identity or authorization to spend; even settling
one role need not settle the others. Keep forwarding after deciding.

After a prefix, keep every rooted opening allowed by the size evidence
that would have sent it. Group these openings by their **entire future
stream**, not by role. For a fixed prefix, equality of the futures is
equality of the whole streams. Compare roles on the original roots:

| What remains | Local answer |
| --- | --- |
| No compatible opening | Inconsistent evidence |
| All openings give one role | That role: leader, follower, or no unique election |
| Roles differ and some future-stream class agrees internally | Read another bit; at least one possible continuation eventually settles |
| Every future-stream class contains different roles | Permanent ambiguity under this size evidence |

An exact mixed class cannot be split by forwarding more bits. Distinct
periodic streams of lengths $n,m$ differ within their first
$\operatorname{lcm}(n,m)$ bits, since they repeat jointly. For all sizes
through $N$, at most $N(N-1)$ bits including the initial local bit suffice
to separate every separable pair. The rule settles at the first unanimous
prefix: at any shorter one with disagreeing openings an answer would
fail in at least one compatible ring. Class representatives do not
stand for one root, one vote, or one ring.

## Which reading changes the answer?

| Local record | Size information | Answer |
| --- | --- | --- |
| `10` | Exactly 3 | Follower: both `100` and `101` give that role; `1` still fits `111` |
| `001011` | 3 through 12 | Need another bit: a primitive six and its double agree forever, but `0010111` is also a possible seven-site opening |
| `00101100101` | 3 through 11 | Need another bit: the six-site opening leads, the eleven-site completion at this root follows |
| `001011001011` | 3 through 11 | Leader; the eleven-site completion would next begin again with `0`, not the twelfth bit `1` |
| `001011001011` | 3 through 12 | Permanently ambiguous; the six-site leader and both corresponding roots of the periodic double remain |
| `001011001011` | Exactly 12 | No unique election, not uncertainty about whether this ring elects |

For a primitive opening of length $p\ge3$, a bound below $2p$ excludes
all larger rings with its exact stream. At $2p$ the double is a legal
completion. Conversely, without any upper bound, **no finite prefix** can
certify one of the three roles in this model. Extend the prefix to a word
of prime length greater than its length plus one, using both bits. This
word is primitive, and its double gives the same prefix without any
unique election. This is stronger than a failure to detect the moment
at which a period estimate converges. It does not rule out election with
an asymmetric-input promise, added identities, or other observations.

## Replay and cost

The [checkout witness](../../../../tests/research_witnesses/ring_election.rs)
builds one row per physical root of each rotation class at each modeled
size. A no-observation table starts all roots together.
[`Candidates`](../../../../src/machine/candidates.rs) carries opening rows
and advances their current classes on actual received bits. Size evidence
filters the decision without deleting roots, so narrowing and widening
within the compiled bound does not replay the wire. For a local restart
save the trusted ordered prefix and replay it into the table. Neither row
numbers nor ad hoc representatives are part of that record. A host has to
bind it to the ring session, orientation, round and size evidence; replay
cannot recover a skipped receive or supply missing authority.

The [direct check](../../../../tests/research_witnesses/ring_election/checks.rs)
uses explicit repeated words and slice rotations, compares each verdict
and survivor count on all words and roots from three through six, and
reverses machine row numbering. At six there are 54 words with a unique
leader and 10 periodic words. In `100`, the first site is a follower after
one round, but its neighbor still needs another received bit. Two rounds
cost six one-bit transmissions across the ring. The wider check changes
the size evidence on the same saved readings and refuses impossible
readings separately from an unresolved election.

For $t$ rounds the wire cost is $nt$ transmitted bits, not counting the
initial own reads. Construction considers $\sum_{n=3}^N 2^n$ binary words
and at most $n$ rotation comparisons per word. For $M$ modeled openings,
both tables and their refinement scratch take $O(M)$ words. This
one-column table takes at most $1+N(N-1)$ refinement passes of sorting
$M$ rows: that many passes suffice for agreement on joint periods and
one stability check. A local observer stores two indices per retained
opening and can use one scratch entry per surviving class on disagreement.
Reading and deciding scan at most the number of current openings per
pass; replay adds one such filtering pass per saved bit, no new messages.
The replay prints table size and round counts separately, not an elapsed
time claim. With exact $n$, reading $n$ bits and comparing rotations
uses $n-1$ rounds, $n(n-1)$ bit transmissions, $n$ bits of word storage,
and at most $O(n^2)$ direct bit comparisons at one site. It avoids
exponential model preparation; use it when early local decisions are
not worth paying for. This is a generated research experiment, not a
network protocol with distributed termination or a live admission rule.

```sh
cargo test --locked --offline -p morph-checkout --test research_witnesses ring_election -- --nocapture
```
