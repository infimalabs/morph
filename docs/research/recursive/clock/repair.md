# One lost label on a clock with a deadline

When two labels have different durations, a known deadline tells the receiver **which label was lost, but not its place among unlike labels**. In a full type class with both labels present, exactly $\max(a,b)+1$ tag values suffice, where $a,b$ are their counts; a one-label class needs only one. The sum of the places of the B's restores the word, not the erased physical index within a run of equal labels. For eight golden-clock payload bits the separate tag costs 6 ticks beyond the plain 13. The self-repairing construction below uses 17 ticks.

This continues [a packet with a deadline](packet.md), which noted that its frame was not an integrity code.

## Try it

```sh
cargo run --offline --release --example clock_packet -- --repair golden 8 65
cargo run --offline --release --example clock_packet -- --repair plastic 8 65
cargo test --offline --example clock_packet
```

`--repair` accepts binary clocks of distinct costs and payload widths 1–64. It repairs the supplied word and counts its candidate reconstructions without enumerating its frame. The exhaustive comparison and self-repairing book search run only through 8 bits. Width zero has no label to lose. The side tag has its **own** deadline: a one-bit golden frame ends at tick 2, but its classical three-valued tag needs 3 ticks, not an error.

```text
golden, 8 bits, 13 ticks: 65 is AAABAABABA, position sum 8 of 12
  saw AAAAABABA  timing alone leaves  8 words,  8 of them payloads; the sum restores AAABAABABA = 65
  saw AAABAAABA  timing alone leaves  8 words,  7 of them payloads; the sum restores AAABAABABA = 65
  ...
tag sent in its own frame: 12 values, 6 ticks more; without timing 14 values, 7 ticks more
every loss of 256 payload words: 2520 losses, 2434 ambiguous by timing alone, at most 12 words fit one; the sum restores 2520
every loss of 377 complete words: 3593 losses, 3580 ambiguous by timing alone, at most 12 words fit one; the sum restores 3593
no tag, a book that repairs itself: 17 ticks with timing, 18 without; plain frame 13
```

## The contract

Two labels of **different** cost. A known deadline. Labels arrive in order and exactly one is missing, at an unknown place. A tag, if one is sent, arrives intact.

Out of contract, and what happens:

| Event | Result |
| --- | --- |
| Labels of equal cost, as on the golden-block clock | Refused: the ticks do not name the label |
| Two A's lost on the golden clock | Read as one lost B: restored to a wrong word, or refused when the sum fits no place |
| A shortfall no single label explains | Refused |
| A damaged tag, or a label changed in place | Not detected |

So this repairs one loss. It does not detect damage.

## What timing gives

Let the costs be $d_A\ne d_B$ and the deadline $T$. The seen word $y$ leaves $T-\sum_i d_{y_i}$ ticks unfilled, which equals the cost of the lost label and so names it. Putting that label back next to an equal one gives the same word wherever in the run it goes. The distinct candidates are therefore one for each gap between labels of the *other* kind:

$$\#\text{candidates}=1+\#\{\text{other labels in }y\}.$$

Every candidate has the same counts of A and B, so every one is a complete word at the deadline. Timing cannot choose among them.

## The tag

Let $S(x)$ be the sum of the one-based places of the B's in $x$.

**A lost A.** Say $y$ holds $b$ B's and the A goes back with $j$ of them on its left. The $b-j$ on its right each move one place:

$$S(x)=S(y)+b-j,\qquad 0\le j\le b.$$

**A lost B.** Say $y$ holds $a$ A's and $b'$ B's, and the B goes back directly after the $j$-th A, at place $p$. Left of it stand $j$ A's and $p-1-j$ B's. The new B adds $p$ and each of the $b'-(p-1-j)$ B's on its right adds one:

$$S(x)=S(y)+b'+1+j,\qquad 0\le j\le a.$$

**Sufficient.** In both cases $S(x)$ modulo $M$ fixes $j$ once $M$ exceeds its range. For a complete word with $a$ A's and $b$ B's, both present, $M=\max(a,b)+1$ covers either loss.

**Necessary.** The candidates of one seen word can all produce it, so any tag must give them different values, whatever function computes it. A seen word with $a$ A's that lost a B has $a+1$ candidates; one with $b$ B's that lost an A has $b+1$. No tag with fewer than $\max(a,b)+1$ values works on all words with those counts.

**The domain of that bound.** It holds for the whole *type class*: every word with given counts. A frame assigns payloads to only the first $2^{\text{bits}}$ words in label order, and a single tag size must serve every type at the deadline.

| Golden, 13 ticks: A's, B's | Words | Tag values, timing known | Position sum without timing |
| ---: | ---: | ---: | ---: |
| 13, 0 | 1 | 1 | 14 |
| 11, 1 | 12 | 12 | 13 |
| 9, 2 | 55 | 10 | 12 |
| 7, 3 | 120 | 8 | 11 |
| 5, 4 | 126 | 6 | 10 |
| 3, 5 | 56 | 6 | 9 |
| 1, 6 | 7 | 7 | 8 |

The frame's tag therefore has 12 values on the golden clock and 11 on the plastic one. For the assigned payloads the program finds the same 12 and 11 by enumeration, not by proof: the worst seen word, eleven A's, has all twelve of its candidates among the payloads. A host that used only the two middle rows would need 6.

The last column is the classical single-deletion code of Varshamov and Tenengolts, which Levenshtein showed corrects one deletion with the same sum taken modulo the length plus one ([Sloane's survey](https://arxiv.org/abs/math/0207197)). It does not know which label went. Knowing it, from timing, lowers $a+b+1$ to $\max(a,b)+1$.

## What it costs

Eight-bit payloads. Ticks for the whole frame.

| | Golden | Plastic |
| --- | ---: | ---: |
| Plain frame, no repair | 13 | 23 |
| Tag in its own frame, timing known | 13 + 6 | 23 + 12 |
| Tag in its own frame, classical modulus | 13 + 7 | 23 + 12 |
| A book that repairs itself, timing known | 17 | 31 |
| A book that repairs itself, classical modulus | 18 | 33 |

The book that repairs itself keeps, for each row of the table above, only the largest class of position sums. The receiver learns the row once timing names the lost label, so no tag travels. The program builds each such book by a direct walk and loses every label of every word in it; all are restored. These books are one valid choice. They are not proved to be the largest possible.

## Where it loses

- **It is not cheap.** The shortest frames found using this self-repairing construction add 31% on golden and 35% on plastic. A separate tag adds 46% and 52%. These are not universal minimum overheads.
- **Timing saves little at the worst type.** Twelve values against fourteen. The saving is larger in the middle rows, which is why the self-repairing book gains a tick or two.
- **A second loss is silent.** See the contract.

## The kernel

Unchanged. The frame still finds each label with `Partition::prefix_len`. Repair is a count and one sum; it belongs to the host, beside the framing.

## What if a second label silently changes place?

The [restarted packet trial](../coder.md#do-nested-cuts-save-bytes-on-restarted-messages) used 128 independently generated words of 24–56 labels per condition. Each packet carries a protected three-byte method, length and deadline header, packed word and position tag (including padding), and optionally four CRC32 bytes. Both decoders know the golden clock and the deadline. They differ only in tag modulus: `max(A,B)+1` versus ordinary VT's `n+1` for a mixed word. The receiver gets the remaining labels in order, not the deleted position. Bills below are **transmitted bytes**, not ticks in the original side-channel experiment.

| Damage | Decoder | Correct / refused / silently wrong | Mean bytes | Exact in ≤9 bytes |
|---|---|---:|---:|---:|
| One deletion | Ordinary VT / timed tag | 128/0/0 each | 9.078 / 9.008 | 80 / 81 of 128 |
| One deletion | VT + CRC / timed tag + CRC | 128/0/0 each | 13.078 / 13.008 | 0 each |
| Deletion then an adjacent unlike pair swapped | Ordinary VT / timed tag | 10/2/116 each | 9.219 / 9.125 | 6 each |
| Same damage | VT + CRC / timed tag + CRC | 10/118/0 each | 13.219 / 13.125 | 0 each |

The frozen safety floor was **no wrong acceptance**. Both unprotected methods fail it on the mixed fault. CRC refused the 116 wrong reconstructions; it did not repair them or prove immunity to collisions. Ten damaged observations still admitted the original word. On lawful deletions the ordinary reference met the nine-byte target on 62.5% (80/128); perfect round-trip alone cannot rank sizes. The timed tag's mean saving against VT was less than one tenth of a byte. Both undecorated tags are within 5% of the best safe byte bill on lawful deletions, adding CRC costs >20% there, and both CRC methods are within 5% on mixed faults. This last comparison prices a **safe refusal**, not delivery; no protected recovery on mixed faults met the nine-byte service bound.
