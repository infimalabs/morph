# Simultaneous channels identify some next alerts, not a Morph advantage

Can reading several changing channels at the same tick improve the next alert? **Yes on a planted cross-channel relation, but not robustly enough here to keep the extra acquisition. An ordinary joint table exactly recovered lagged XOR and helped on weak, intermittent and returning couplings. It lost to a target-only table on the recorded high-churn slice and failed the IID, reversed and alignment-broken controls. Encoding the same tuple with a labelled Haar split produced the identical transcript, so it earned no Morph-specific credit.**

Score the first prediction on a return **before** revealing its label. If two hidden tasks give the same input and retained history but opposite labels, no classifier can get both right. Learning from the revealed label can improve later answers; that tests adaptation, not recognition on return. Here the target is fixed.

## Run the chronological comparison

```sh
cargo run --offline --locked --release --example joint_alert
```

At completed tick $t$, every arm sees only its permitted observations and target labels through $t$. It freezes one prediction for whether the same target is high at $t+1$; only then is the scorer truth revealed. Calibration tables, thresholds and rules never update during scoring.

With no arguments, only the generated controls run. To reproduce the recorded rows and the ignored recorded tests below, prepare `trace` under `target/replay` with [corpus](../../README.md#replay-recordings) and pass the file:

```sh
cargo run --offline --locked --release --example joint_alert -- --recorded target/replay/trace/submits.tsv
```

In the seven-day Google trace, days 1–2 calibrate and days 3–7 score. The target is total submissions **strictly above 14**. Each class is quantized against its upper calibration median, with equality assigned high. All policies run on all 7,199 opportunities. Of these, 5,154 had at least three class counts change at the observation tick. That mask selects errors for a diagnostic table, never which reads to buy.

Synthetic calibration uses the printed derivatives of seed `0x243f6a8885a308d3`. Each family has a distinct printed evaluation seed fixed before scoring. Five chronological blocks expose held-out spread rather than only a pooled result.

## Frozen arms and prices

All arms have limits of four new scalar reads, 640 retained scalar slots, 128 logical operations and one action per tick. Retained slots include the arm's own model, quantization thresholds and needed current/previous inputs; read-only scorer tapes and other arms' models are not caller state. The operation limits are conservative algorithmic bounds, not CPU timings: a scalar model or input access, address operation, comparison, arithmetic or fixed-width bit operation counts as one. The 16-slot rule packs its bits in a word and counts disagreements at each of five lags by XOR and population count. The arms are:

- calibration base rate;
- persistence of the last target;
- a frozen table on the last four target bits;
- the existing frozen 16-slot Morph lag rule;
- separate two-tick histories for each channel;
- an ordinary table on the previous and current full tuples;
- the identical table keyed by an invertible labelled Haar split of those tuples.

The first four policies do not buy the channel tuple. Target-history arms buy one aggregate per tick; the base rate buys none. To initialize history, persistence requires no prior read, last-four buys three labels, the 16-slot rule buys fifteen, and the channel arms buy one previous tuple from the calibration tail. These reads are in the bill, in addition to all active ticks. The study compares inference after calibration; it does not price model fitting. Per-channel and joint arms attempt the whole tuple even on ticks excluded from the churn view. Missing channels cause abstention, not a zero-valued observation. No arm receives a regime label.

The raw and split learners both use dense count arrays. For each bit pair the labelled `(sum, difference)` has exactly four possible values. Ranking these four values stores a base-four digit rather than a vector of coordinates in a search tree. At four channels either learner needs 512 counts, one fallback, four thresholds and eight input slots: **525** in total. The raw key costs at most 68 logical operations per tick, the split key at most 104. The command rejects a comparison if any arm exceeds a limit.

Before scoring: a false positive, false negative or abstention costs one; each attempted scalar read costs $1/64$. A policy must beat the lowest total price among nonjoint arms and do no worse on the worst family than that same arm. Separately, as read price varies, the first price at which **any** eligible nonjoint policy matches or beats joint is the end of strict pooled savings. The command compares exact integer bills on either side of each positive crossing.

## The exact positive control

Code independent fair bits as $x,y\in\{-1,+1\}$. With Haar detail

$$d=\frac{x-y}{\sqrt2},$$

one has

$$x\mathbin{\mathtt{XOR}}y=\frac{d^2}{2}=\frac{1-xy}{2}.$$

The command enumerates all four inputs and checks the integer form $(x-y)^2/4$. The raw pair and its labelled `(sum, difference)` pair invert exactly. A zero remains attached to its sum or difference coordinate, so ties are not collapsed. This is an identity and a clean witness that neither individual channel identifies the target. It is not learning and it is not uniquely morphic.

## Recorded replay

On the 5,154 high-churn decisions (not an additional workload):

| Arm | False positive | False negative | Wrong |
| --- | ---: | ---: | ---: |
| Base rate | 0 | 2,341 | 2,341 |
| Last target | 1,126 | 951 | 2,077 |
| Last-four target table | 674 | 1,177 | **1,851** |
| Frozen Morph 16-slot | 1,174 | 1,025 | 2,199 |
| Independent channel histories | 0 | 2,341 | 2,341 |
| Ordinary joint table | 758 | 1,273 | 2,031 |
| Labelled-split joint table | 758 | 1,273 | 2,031 |

On the whole recorded tape the joint policy bought **28,800 reads** (four setup reads and four on each tick), making 2,794 errors. Last-four bought 7,202, making 2,554 errors. Independently shifting the channels by 0, 241, 683 and 1,249 ticks within each partition, but leaving the truth and churn mask fixed, gave 2,946 joint errors overall, 2,132 on the same 5,154 churn ticks. This is a separate alignment control, not a second independent week.

**Historical replication, not pooled.** The exploratory diagnostic initialized 16 labels *within* the held-out tape, so its first scored observation is minute 2,895 instead of 2,880. On its 5,142 churn decisions it reproduces **2,331 / 2,074 / 2,194 / 1,847** errors for always-low, persistence, Morph and last-four. Its rotated diagnostic formed *new* totals, labels and churn membership from the shifted counts: 5,114 cases, with 2,202 Morph and 1,852 last-four errors. Unlike the fixed-truth control above, that tests two predictors on a different target stream.

## Planted and hostile families

Each synthetic score contains 4,096 next-label decisions.

| Family | Best named nonjoint wrong | Ordinary joint wrong or abstain | Joint priced cost |
| --- | ---: | ---: | ---: |
| Lagged XOR | base 2,061 | **0** | 0.031 |
| Independent IID | base 2,056 | 2,086 | 0.541 |
| Weak XOR, 42% independent flips | base 2,036 | **1,748** | 0.458 |
| XOR then XNOR | base 2,032 | 2,048 | 0.531 |
| Intermittent XOR | base 2,089 | **519** | 0.158 |
| Multirate returning regimes | last-four 1,991 | **1,366** | 0.365 |
| Independently rotated XOR tapes | base 2,056 | 2,051 | 0.532 |
| XOR with every 17th `y` missing | base 2,046 | 482 abstentions, 0 wrong | 0.149 |

The weak family flips the XOR relation independently with probability 42/100. The intermittent family couples three 23-tick blocks and then emits one IID block. The multirate family revisits XOR, XNOR and single-channel regimes under 17- and 43-tick clocks; predictors never receive those regime labels. The reversal control calibrates on XOR and switches from XOR to XNOR halfway through scoring.

For the synthetic fixed-rotation control, `x` and `y` are circularly shifted by 127 and 509 ticks inside each partition while its original target tape remains fixed. This family has its own seed; it is not an independent IID target or a paired effect estimate against the separate XOR seed. The apparent five-error saving over base disappears at $5/8194$ per extra read. Last-four already makes fewer mistakes at zero price, so there is no read price at which joint strictly beats **all** nonjoint arms on this control.

The missing fixture produces 241 failed scalar reads. A missing sample also prevents the next two-tick joint key, so the joint arms abstain 482 times. No missing bit becomes false or zero.

## Decision

The operational mix has **47,166 decisions**: one full unshifted replay, one full fixed-truth alignment control, and eight synthetic tapes, weighted by decision count. Neither high-churn slice nor historical replication adds another run to the bill. Joint made 16,040 mistakes or abstentions and bought 123,152 reads. At the fixed $1/64$ price last-four was the cheapest nonjoint arm (21,498 errors, 47,196 reads). Joint saved on the pooled bill but not on worst-family cost: **0.541 versus 0.525**. The robust rule therefore drops joint acquisition.

Two different prices matter. Joint ties **last-four** at $5458/75956=0.071857$ per extra read. But the constant base-rate policy needs no reads and makes 22,776 errors. It catches joint **first**, at $6736/123152=0.054697$. The latter is the pooled break-even against the field, not a price at which the worst-family rule starts passing.

The raw and labelled-split joint tables agreed on every prediction in all 10 operational families. They retain the same state and acquire the same tuple; the split uses extra address arithmetic. **The Morph-specific verdict is also drop.** The XOR witness credits simultaneous information only.

A caller with a known stable cross-channel relation and a read price below its printed break-even could still use the plain joint table. That is a caller-specific controller, not a new public type, default or general change-detector claim.

## Which class readings can be skipped?

**A reading can be useless for this alert and still be needed for the next.** On the recorded submission tape, keeping one such bit actually *adds* a mistake. These are retrospective controls in the same [replay](../../../examples/joint_alert.rs), not new members of the frozen contest or another validation week.

First compare equal histories. Strict majority (more than eight highs) on the very same 16 target bits as the lag rule buys 15 setup labels and one per decision. It makes 2,453 errors instead of 3,007 on the recorded tape, but 2,103 instead of 2,026 on reversing XOR. Across all ten tapes it costs **1,413,396/64**, below last-four's **1,423,068/64**. The joint table still saves pooled cost, but its worst cost of 0.541 still loses, here to 0.529.

### Can a learner discover a reading useful only for the next state?

**Yes. The third state always predicts low, but it pays to read there.**
On days 4–7, rejecting fitted rules that branch without changing today's
answer saved 821 reads but cost 116 more mistakes. At $1/64$ mistake per
read the branch saved $116-821/64$. A different offer still beat it:
strict majority if an aggregate label costs one read.

| Selected rule | Mistakes | Reads |
|---|---:|---:|
| Up to one state | 2,285 | 5,759 |
| Up to two | 1,986 | 5,759 |
| Up to three | 1,946 | 4,013 |
| Up to three, reject those branches | 2,062 | 3,192 |
| Majority of 16 aggregate labels, including 15 setup reads | 1,905 | 5,774 |

Start in A. Read class 2 in A and C. In A, below three means low and go
to B; otherwise predict high and stay. B skips, predicts low and goes to C.
C predicts low and goes to B below three or A otherwise. Give C two or
three, then give both paths three: **low then low** versus **low then high**.
The restricted winner changes only C: skip, predict low, go to A. C ran
1,745 times in the unrestricted replay; the savings are smaller because
later visits change too.

This [offline search](../../../examples/joint_alert/learn.rs) learns from
job outcomes, not another predictor. Each state skips or buys one of four
counts, cut at its upper calibration median or one, whichever is higher.
Number destinations as discovered from A, trying columns in order then
skip, low edge before high, earlier names first. This gives 5, 234 and
16,731 reachable graphs of sizes one through three. Fit each edge to the
majority next label on days 1–2 (first decision at minute 1, ties and
unseen edges low). Select by day 3 bill, first minimum wins. Freeze for
days 4–7. Reset at each split and exclude predictions whose target would
cross it. The search needs complete logs, including counts the winner
would skip. Only deployment reads and mistakes are priced, not collecting
those logs or fitting. This reuses the same week, not independent evidence.

```sh
cargo test --locked --offline --release --example joint_alert buying_a_read_for_the_next_state -- --ignored --nocapture
```

### A constant class can veto every other vote

The presence-bit results below use the prepared Google trace, not an arbitrary caller week. Replay the witness with:

```sh
cargo test --locked --offline --example joint_alert the_recorded_presence_bit_can_change_the_next_alert -- --ignored --nocapture
```

The upper medians are `[6, 4, 3, 0]`. With ties high, class 3 always says high. Its previous/current pair `11` gets *every* calibration vote: 1,322 next highs minus 1,556 lows. The other three classes can contribute at most $29+37+124=190$. Even the best sum is $190-234=-44$. Constant low follows from the fit alone.

Keep all 28,800 reads, including setup. Omitting just that vote cuts errors from 3,157 to **2,692**, fewer than the joint table's 2,794. Changing only its threshold to one (presence) gives **3,108**. In order `00, 01, 10, 11`, the presence pairs have counts `[2414, 208, 208, 48]` and margins `[-230, -2, 2, -4]`. Even replacing each margin by its count times $-234/2878$ preserves every action. The [reader](../../../examples/joint_alert/acquisition.rs) checks all 256 pairs of four-bit rows: predict high exactly when the first three votes sum positive **and** class 3 occurs in either row. The size of the absent group alone suffices for this veto.

For that presence rule, read classes 0 and 2 first: of the three possible pairs they were most often both low in calibration. Stop on two lows, otherwise read class 1 and check again. Two lows among the first three mean low now **and** low for every possible following row. Save one common state. Otherwise read class 3 and save the whole row, even if today's decision is settled. On these remaining rows, changing any one bit changes the list of possible next answers.

Why **nine states**? List the 16 possible next answers for each row. The eight rows with two or more lows in the first three have one common list. The other eight lists differ from it and one another. Equal lists suffice because the next row then replaces the old one; different lists need a distinguishing state without rereads. Four bits of fixed storage are still needed. With complete, separately purchasable classes delivered by the same deadline, 2,768 rows need two reads, 909 need three and 3,523 need four: **22,355 reads** including setup, same 7,199 answers. No such saving for an atomic tuple.

At zero-based minutes 2904–2906 the rows are `[4,4,0,0]`, `[10,5,10,1]`, `[10,3,6,0]`. Clear only the middle row's last count. Both versions say low at 2905. At 2906 the first three votes sum to 80; keeping the one adds 2, clearing it adds −230. Only the recorded version predicts high, wrongly: the next total is 10. Preserving the rule is not improving it.

### Can the reader leave one count until tomorrow?

**Yes, if one unused read can wait too.** Keep each count available
through the next minute, sell it once and still require each alert on
time. Four reads a minute still need nine states. Let one unused read
carry into the next minute and eight suffice.

Write a row in hex, class 0 in the low bit. For consecutive rows $a,b$,
the first three votes open the gate exactly when class 2 is high in $b$
and at least two of the three are high in both rows. An open gate needs
presence in either row. Now try `3` and `b`: the gate is shut on arrival
because class 2 is low. Save them together without buying presence.
If the next row opens the gate, check **its** presence first. Only a
low sends us back for the old count. That fifth read fits: we used
three in the preceding minute. All other rows follow the staged rule.

Across the same 7,199 alerts and setup, this saved **373 reads**:
424 deferrals, 51 late purchases. At a surcharge $s$ for a fifth read
and rent $r$ per deferral, keep the simpler reader if $51s+424r\ge373$.
Even cheap deferral can cost state. Try all subsets of `3,5,6,7` as
triples where we may defer when today's answer is settled. At $s=2$,
$r=0$, days 1–2 choose just `3`; hindsight adds `5,6` (ten states,
21,317 reads, 336 fifths).

Defer on all four and pay 20,973 reads, including 2,141 presence
checks. Could we have spent less? Hold the first three questions fixed.
On each open edge mark one present endpoint, or both if neither is
present. Keep two costs, ending unmarked or marked. To extend, take
the cheaper compatible predecessor and add one if marking. Even knowing
the tape, we need 2,115 marks. On `0 f 7`, marking `f` suffices; waiting
buys the zero on `7` first. This prices evidence for the rule, not
prediction quality.

**Why doesn't a longer expiry alone work?** Fix the purchases so far.
The possible last rows form a partial word: each bit is fixed or free.
Of $3^4$ partial words, 52 still allow different next answers. Count
continuations giving only high alerts. Give each word $w$ a sign $p(w)$:
minus for an odd number of high bits, plus otherwise. Start with
$z_0(a)=1$ and use $z_{k+1}(a)=\sum_{b:\,\text{alert}(a,b)}p(b)z_k(b)$.
Sum $p(a)z_k(a)$ over the partial word. Any accepting branch skipping
a free bit cancels in pairs. A nonzero sum forces one branch to buy
all $4k$ new bits **and** every free old bit. After lengths one through
four, 30, 9, 6, then zero of the 52 have escaped this test. Even `1`
versus `5` takes until four: 17 reads in 16 slots. So each partial
word must already settle the next-answer list. Two different lists
cannot share a state: give both the same future and the same answers
on any still legal old purchases.

**Why stop at eight?** If a partial word admits any of `3567bdef`,
flipping any free bit of that completion changes its list. Each such
bit must therefore be readable on some continuation. Two partial words
sharing a state must leave those same bits free (no repeat purchases),
and matching the free bits must give identical lists. Each of the eight
useful rows has a unique list, so this forces the same partial word.
Merge the all-low lists separately.

The [finite check](../../../examples/joint_alert/expiry.rs) grants the
reader the full preceding row. For each pair, list partial words for
the second row that settle this alert and allow the next in five reads.
Try each bit split, one plus the worse branch, stopping on agreement.
The lists for `f4 b3 b5 b6 b7 5d 6e 3f` are disjoint. Only one choice
from each covers all 256 pairs: the eight states above.

Sell counts again and allow five reads **every** minute. Three states
now work: the low group, `3bde`, and `567f`. The same split test rules
out every two-way partition even on `34567bcde`. This smaller reader
paid **23,161 reads**, including 1,516 repeats. A run of `7` needs a
fifth read every minute after setup. The seller keeps the old counts;
the reader doesn't get that storage for free.

```sh
cargo test --locked --offline --example joint_alert expiry:: -- --ignored --nocapture
```

### Can the call log certify those nine states?

**No.** Freeze the presence rule above and ask it about consecutive rows from days 1–2. These replies are predictions, not job outcomes. Only 198 of the 256 ordered pairs occur. Write the bits in class order 0 to 3. Change just one unobserved reply and count distinct lists of next answers again:

| Change to the frozen rule | States needed | First disagreement on the tape |
| --- | ---: | --- |
| `0110 → 0111` now says low | 8 | Minute 3,946 |
| `1000 → 1001` now says high | 10 | None all week |

Both are possible **two-row tables** given the replies alone, not necessarily sums of fitted votes. To certify an arbitrary table, ask about all 58 missing pairs: any unchecked cell can still flip.

With fewer calls, try linking rows one bit apart unless a shared next row already separates their answers. Merge along the links. Reject the result if any ordered pair of groups gives conflicting replies. One day's calls fail this check. Two days give nine groups and answers for 70 of 81 group pairs. **If the grouping holds**, eleven representative calls finish the job. An independent check against all 256 calls confirms the groups for this rule.

Without those extra calls, leave gaps unanswered. To identify the group, stop when all completions agree; otherwise try each unread class and minimize the number of calibration rows still reading plus the two branches' costs. Including setup, this takes the same 22,355 reads as the explicit recipe. It copies 7,180 later alerts exactly and declines 19. These count agreements, not correct forecasts.

**Do 19 declines mean 19 purchases?** No. If the frozen predictor can
answer an arbitrary pair before the alert is due, ask once on the first
miss and remember the reply. With a guarantee that the reply depends
only on the two groups, ask about their representatives. The replay
needs fewer than eleven calls this way. Without that guarantee, a
different table can agree on the log **and every representative call**
yet disagree on a pair the tape actually uses. The replay prints the
first such example. The eight-state rival above, by contrast, changes
a representative call and would be caught.

There is a cost to delaying certification. Without trusting groups,
keep the previous full word and read all four classes of the next:
28,800 scalar reads including setup, plus one call per distinct missing
pair encountered. Or buy all 58 replies first, verify the grouping and
use the staged reader for 22,355 reads on this tape. If the first
route leaves $u$ cells unqueried, the second saves 6,445 reads but
buys $u$ extra replies. It costs less when one reply costs less than
$6445/u$ scalar reads, assuming the same price before and during service.
These are two ways to copy the frozen rule, not a lower bound. If calls
cannot finish by the deadline, a miss still requires a refusal.

### Why ask about a pair that never occurs?

**One extra call saved 2,517 class reads** on the same tape. It settled which partial rows the reader could safely forget. Assume the teacher adds four votes, one per class's previous/current bits, and breaks ties low. The buyer gets the two days of words and predictions, not the votes or training labels. Write each word in hex, class 0 in the low bit, previous word first.

Exchange any subset of classes between two calls, moving both bits together. The **sum of their scores** stays fixed. For example `1d` and `a6` both say low; exchanging class 1 gives `3f` and `84`. Since `3f` says high, `84` must say low. That rules out the arbitrary table's silent error at minute 2,963. Repeating the argument in both directions settles **32 of 58** gaps.

It doesn't prove the grouping. Exchange whole calibration rows 2,726 and 1,210, then 226 and 949, and refit. Each swap preserves the four-bit words but moves the label for a preceding prediction. Only `cf` changes, from −8 to +2. Word `c` now has the signature of `3` rather than `0`. **Still nine states, still the same log and all 81 representative replies**, but the first wrong copy is at minute 5,660.

**What if the rule changes after you save?** Suppose both fits are known.
Counts expire when you save the word. Before the next word arrives, the
host picks which fit to use. Save the pair of signatures. Equal pairs give
the same next answer under either fit. If they differ, the host can pick
a fit and a next word that separate them. Only `c` needs a new state:
`f` separates it from `0` under the refit and from `3` under the original.

Nine states become ten. Both fit in four bits. **Filling those four bits
costs 650 more reads even if the host never switches.** When classes 0–2
give `4`, the staged reader used to stop. Now it must buy class 3 to tell
`4` from `c`. Including setup, that happens 604 times on `4` and 46 on
`c`: 23,005 reads instead of 22,355. Ten is a minimum. The bill is for
this reading order.

Back to the log alone. The [additive replay](../../../examples/joint_alert/additive.rs) checks these minimum extra calls **on the original fit**, against all additive rivals:

| What must be certified? | Calls | Sufficient replies |
|---|---:|---|
| Number of states | 4 | `3b 6e cc cd` |
| Exact groups of previous words | 7 | Those four plus `9f af cf` |
| Safe to substitute representatives for **both** words, allowing redundant states | 7 | `b3 9f af cc cd cf dc` |
| Both exact groups and safe substitution | 8 | The substitution set plus `6e` |
| Whole table | 14 | The fourteen single-change positions in the replay |

After the first four, even all 1,024 fillings of the ten gaps give nine states. To certify the groups, check equal replies within each group and a known separating continuation between groups.

**Why eight, not seven or fourteen?** Calls certify a claim exactly when they rule out every rival that breaks it. For each such rival, ask at least one address where its reply differs. Otherwise even an adaptive buyer sees the same transcript. For two claims, rule out rivals breaking *either*, paying once per address.

The replay supplies fourteen additive rivals changing one unlogged reply each. Changing `6e` merges two groups but still permits substitution. Changing `dc` preserves the groups but breaks substitution. Five more changes (`9f af cc cd cf`) each break both. This forces seven particular calls. A further rival changes only `19 3b b3 bb`, changes the count and breaks substitution. That forces an eighth call; `b3` suffices. For the count alone, `6e cc cd` and that further rival force four.

**Serve only the requested alerts.** Give each gap a distinct name. Stop reading when every completion agrees on both the reply (or exact address to ask) and the list of named or known next replies. Use the same calibration-weighted tree as above for each previous state. After a miss, buy the answer, infer what follows and replan.

First ask the question resolving most cells in its worse branch, then its better branch, breaking ties by smaller address: `b3`. Six remaining gaps touch words with no known high continuation. For each possible reply, price the new trees weighting previous and current words independently by calibration frequencies. Take the best *potential* reduction, not a guaranteed saving. This picks `af`. Its low reply finishes the all-low list for `a`. The pair never occurs.

| Advance calls | Class reads including setup | Total calls including misses |
|---|---:|---:|
| None or just `b3` | 25,644 | 9 |
| `b3` then `af` | 23,127 | 10 |
| `b3` then all six | 22,355 | 12 |

All copy 7,199 alerts. Asking only `af` up front saves 2,324 reads. Two other absent pairs, `cc` and `cd`, save none individually but 697 together.

**Both guarantees before service and all later alerts cost twelve calls.** Nine single-change addresses occur later, so even with raw words the buyer must ask about all nine. The guarantees also require the absent `af cc cd`. The eight advance calls cover five of the nine, leaving four first misses: $8+9-5=12$. Buying `6e` early instead of on demand moves one call forward at no extra cost on this tape.

Among the three rows, buy all six below **386** reads per call, one between **386 and 2,517**, and neither above; neighbors tie at the cuts. This assumes the same call price before and during service, separately metered classes, replies by the deadline and no planning charge. An atomic tuple saves no reads. With the original counts and labels, just refit. This tests copying, not prediction quality.

[Replay the log and rival tables](../../../examples/joint_alert/imitation.rs):

```sh
cargo test --locked --offline --example joint_alert acquisition::imitation -- --ignored --nocapture
```

### What if the fourth bit expires immediately?

Let last-four act on day 3 while comparing two ways to grow: keep a fifth (older) target label, or split each four-label context by **current** class 3 presence. Fit on days 1–2 only, ties low. Only six of the sixteen contexts give different answers for the two replies. Read only there to match the full split: no later context needs that bit. A separate [`price_read`](../../../src/paid_read.rs) control buys in just three contexts where calibration mistakes saved times 64 exceed the context count. Otherwise use the parent.

| Frozen rule | Day 3 errors | Days 4–7 errors | Extra trial reads |
| --- | ---: | ---: | ---: |
| Last-four | 573 | 1,981 | 0 |
| Last-five | 547 | 1,954 | 1 setup |
| Presence when replies differ | 567 | 2,043 | 456 |
| Priced presence | 566 | 2,021 | 189 |

The trial shares the 189 requests with the 456. Once the target for day 3's last prediction arrives, choose the lowest trial bill at $1/64$ per read and hold it: **last-five**. Only later savings count. Compared with serving last-four throughout, save $27-457/64$ errors net, versus $27-1441/64$ if buying presence every trial minute. The common target stream, three setup labels and one new label per minute, cancels. This prices neither fitting nor switching work. Keeping priced presence instead would make **40 more** later mistakes and cost 733 more reads than last-four in those days. A favorable calibration quote does not guarantee future value.

## Can a buyer learn from just the readings it pays for?

**A reading bought only for the next decision helped on both menus. A simple majority still cost less on each.** The [online replay](../../../examples/joint_alert/online.rs) starts empty and pays from the first of 10,079 forecasts. It's the same recorded week, not independent validation. A mistake costs 64, a count or score costs one. A score reveals whether the **previous** forecast was correct, only **after** committing this one. For binary alerts this gives the previous label.

| Purchases allowed | Rule | Mistakes | Counts | Scores |
|---|---|---:|---:|---:|
| Counts alone | Current bit only | 4,201 | 13,120 | 0 |
| | Learned history | 4,129 | 14,080 | 0 |
| | Skip future-only reads, take low / high | 4,211 / 4,218 | 11,860 / 12,371 | 0 |
| | Majority of the last 16 threshold results, or all so far | 3,570 | 33,336 | 0 |
| At most one count and an optional score | Current bit only | 4,322 | 8,159 | 2,520 |
| | Learned history | 3,971 | 8,159 | 2,520 |
| | Skip future-only reads, take low / high | 4,370 / 4,103 | 2,733 / 6,241 | 2,520 |
| | Majority of up to 16 available labels | 3,627 | 0 | 10,077 |

Majorities break ties low. The first buys counts in order until the total must exceed 14 or all four are known. The second buys every score that can still inform a forecast. Neither gets free setup. Starting the learner's rotation at class 1 instead of 0 on the score menu costs **more than always low** (4,481 mistakes, no purchases).

**What the host chose.** Probe for the first 64 of every 256 minutes. Predict the preceding probe's majority, initially low. Buy all counts and use each next total to label the previous row, or rotate one class per probe and buy 63 scores. Keep four probes per class, 63 labelled pairs each, never joining across gaps. This is up to 1,008 pairs plus incoming data, tables and scratch, outside the frozen contest's limits. No CPU or switching fee.

Threshold each class at its upper sample median, at least one. Fit majority tables on the last $k$ bits including today's. From training mistakes saved against the class majority, subtract read fees and one mistake per extra table entry. Stop when the penalty alone rules out a gain. Pick the largest positive saving per sample within each class (ties to shorter history), then across classes (ties to lower index). Otherwise use the last probe majority. Each deployment buys the first $k-1$ bits afresh and predicts the training majority while warming up, as in each training block.

**What can be skipped exactly?** Start with all histories together. Split them if either next bit produces a different alert or a different successor group. Each round checks one more tick; after $k-1$ inputs the old history is gone. Equal final groups therefore agree forever, and every split has a separating continuation. Skip only when both outgoing edges agree in both fields. Forcing a low or high branch when only the successors differ keeps the same fits but changes later visits. In a separate planted replay the answer changes from the oldest of three previous bits to their majority and back. The final learned state counts are **8 → 6 → 8** at the same delay. For example `000` and `100` differ on copying, agree on majority and merge after one input. Compare with fitting only a lag or its inverse.

**Can the buyer prove it beat always low?** Not from the learner's original score receipts. For each forecast, look at the next receipt. A score fixes the label, as does a count above 14. Otherwise either label fits: set the missing counts to zero or one of them to 15. Include the last target, which has no receipt. These choices are independent for unrestricted nonnegative rows. Matching every unresolved label to the forecast or opposing it gives the exact mistake limits without changing a single purchase, reply or forecast.

For the **bill difference**, start with all purchase fees. Low forecasts cancel even when their labels are missing. Each high forecast adds 64 if wrong or saves 64 if right. The same two completions attain both extremes:

| Score purchases | Possible mistakes | Bill minus always low |
|---|---:|---:|
| Learner alone (2,520) | 1,100 to 8,537 | −121,033 to +128,311 |
| With audit (4,468) | 1,874 to 7,363 | −20,013 exactly |

The audit is a separate run, not a late request. After committing each forecast, buy the previous score if the previous forecast was high and neither a regular score nor this count settles it. Keep those extra scores out of training. A final high forecast would still leave two possible differences, 128 apart. This run ends low. **The buyer can prove it saved 20,013 after paying for the audit without knowing how many mistakes it made.** The simpler score majority still costs less.

**Does that audit prove a win over the score majority?** It can't
even settle who won. Only the grader sees the last column. A positive
difference means the learner paid more, including purchases.

| Learner minus majority | Extra fees alone | Lowest possible bill difference | Highest | Recorded |
|---|---:|---:|---:|---:|
| Original receipts | 602 | −261,862 | +399,130 | +22,618 |
| With the same audit | 2,550 | −166,794 | +353,654 | +24,566 |

One missed score can change a later disagreement. Let both buy the
labels `0(01)⁸`, then face `x,0,1`. Both predict low twice. Only
after the second commitment does majority pay one to learn `x`.
Its last prediction is `x`; the buyer stays low. The buyer sees the
same receipts but saves one if `x=0` and loses 63 if `x=1`. Buying
that score before it expires separates the two. It still can't reveal
the last target: at `x=1`, changing just that target swings the
equal-fee difference from +64 to −64.

To price every compatible week, keep the least and greatest excess
mistakes per rival history. Before forecast `t`, keep the latest 16
labels through `t−1` (all so far during setup) and the prediction
made from labels through `t−2`. Grade that prediction and the learner's
against each allowed target. Take the next prediction from the old
window, then append the target. Equal states have identical remaining
choices, so both extremes survive merging. Add the fixed fee difference
once. The two completions that priced always low needn't price this rival.

**How many histories matter?** In a full window read newest first
through the ninth one or eighth zero. Nothing older can matter before
it leaves. Pad with the opposite bit: exactly
$\binom{16}{9}+\binom{16}{8}=24{,}310$ words. Two distinct suffixes
sharing `a` newest ones and `b` zeros before their first difference
separate after appending `8−a` ones and `7−b` zeros. The differing
bit now decides the tie.

The pending prediction is forced if the newest bit opposes the winner.
Otherwise either prediction fits: shift the padded word back one place
and choose the oldest bit. That adds
$2\binom{15}{8}$ possibilities, **37,180** in all over
unrestricted histories. The audit visits only reachable states. A live
rival still needs just its shift register and pending alert.

Even unlimited history need not teach the rule. Let class 3 be a fresh fair bit. Two minutes later use it to select the parity of three fresh uniform bits conditioned on that parity, each worth eight jobs. In one world use the cue, in the other invert it. Even triples exceed 14 in three of four cases; odd ones in one of four. The current cue cannot change the answer. Every pair of triple positions is uniform in either world, even choosing the second after the first. Conditional on the cue stream, triples are independent, so even free cues plus two counts per minute without scores never reveal which world. With equal prior odds that caps average accuracy at half. One full triple and its old cue identify the world; thereafter the cue alone gives three quarters.

```sh
cargo test --locked --offline --example joint_alert online:: -- --nocapture
cargo test --locked --offline --example joint_alert online:: -- --ignored --nocapture
```

## Does the order of four counts help predict the next change?

`cargo run --offline --locked --release --example joint_alert -- --area target/replay/trace/submits.tsv`
predicts **down, flat or up** for the first class in pairs (0,1) and (2,3).
Four completed minutes supply four points $A,B,C,D$ in a plane whose axes
are the two classes' counts. The signed double area of the closed path is
the coefficient of $e_1\wedge e_2$ in
$(C-A)\wedge(D-B)=A\wedge B+B\wedge C+C\wedge D+D\wedge A$.
Walking around a triangle in reverse visits the same counts with the same
totals and endpoints, but flips the sign. A retrace gives zero. This is a
read of temporal order, not physical energy or an additional acquisition.

The base key uses the two latest zero flags and each class's sign of change
from $A$ to $D$. Refine it with either the area sign or the ordinary sign
of $C_x-B_x$. Each key predicts its training majority, tying in the order
flat, down, up. An unseen refinement falls back to base, an unseen base to
the training majority. Swapping $B,C$ on a fixed subset of times breaks
interior order without changing any endpoints, counts or future labels;
that control fits its own tables. Days 1–2 train, days 3–7 score, with four
initial targets skipped in each slice. No window crosses the split.

Each arm buys the same two counts per minute, including three warm-up pairs,
at 1/64 mistake per scalar. The base needs three prior pairs for its sliding
window; neither refinement needs more history. The compiled prediction table
grows from 36 to 108 one-byte guesses for either refinement (fallback already
included). Beyond common indexing and taking a sign, the area needs five
subtractions and two products; the ordinary lag needs one subtraction.
The full edge sum is an independent exact check, not work charged to the reader.

Positive *lag minus area* means fewer area errors on that stratum, in percentage points. On ordered changes, area made **18 more errors** than lag on classes (0,1) and **65 fewer** on (2,3). Breaking interior order did not remove the latter gain. Both arms missed nearly every steady target.

**Cost of retaining order.** For each full held-out track, compare the area bill to the cheaper of endpoints and lag, fitted before testing and selected **once** in hindsight. All bills include the same 14,398 scalar reads. Relative excess is $100(B_{\rm area}/B_{\rm ref}-1)$: within 5% of the reference is the practical target, within 1% is preferable, and negative means cheaper. On the ordered tracks area cost 185,342 versus 183,870 (endpoints) and 201,470 versus 205,694 (lag), in units of 1/64 mistake. Both observed bills meet the 5% target; neither establishes a general predictive advantage.

Resolution is a separate question. The report gives two paired standard errors across 20 consecutive six-hour blocks, for the full-track bill ratio as well as the within-stratum error differences. A supported within-5% claim requires a relative-excess half-width ≤1 percentage point, upper endpoint ≤5%, and stressed errors for both area and the selected comparator (100 or more cases and error rates 20–80% in each stratum). The steady rows fail that stress test. These are blocks from one recording, not independent weeks; the intervals are conditional on the selected reference. The exact wedge identity does not depend on its bill.
