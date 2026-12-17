# What can six numbers tell you that one rounded number cannot?

Start with a balance of two. A unit credit arrives just before a plastic scale change, or just after. Then apply one golden change. Round to the nearest whole number after each change and **both histories end at six**. Keep the balance exact and the two outcomes differ: the early credit participated in the plastic change; the late credit didn’t. Run the example from the repository root:

```sh
cargo run --locked --offline --release --example six_parts -- --walk
```

## Six coefficients, one number

Call the golden factor $\phi$ and the plastic factor $\rho$. Write two rows of three integers. The top row says how much **one**, **plastic**, and **plastic squared** to add. The bottom row does the same, but multiplied by **golden**. So `(0 0 0 | 1 2 0)` means $\phi+2\phi\rho$: exactly the late credit above. The early one gives $3\phi\rho$. Their difference, $\phi(\rho-1)$, is nonzero. This distinguishes these two credit histories, not every history: swapping two multiplications leaves no mark.

This works like keeping $a+bi$ instead of rounding away the imaginary part: a multiplication never needs a new column. For complex numbers the rule is $i^2=-1$; here the rules are $\phi^2=\phi+1$ and $\rho^3=\rho+1$. Unlike the real and imaginary axes, the chosen roots here are **both real**. The coefficients must be rational for uniqueness; the program stores integers, so even one half is outside its format. There are six places because the two irreducible equations have coprime degrees two and three. A field containing both must have degree divisible by both, and six products suffice. The adjacent primes are distinctive, but no new algebra or superior controller follows from that fact.

## What a reading throws away

Imagine an instrument that returns an **average**, not the stored coefficients. A golden reading keeps golden fixed and averages over the three plastic roots; a plastic reading does the reverse. For rows $A,B$, the plastic reading is $(2A+B)/2$. For either row $(a,b,c)$ the golden reading uses $(3a+2c)/3$. On a rational input $x$ the raw sums are $3x$ and $2x$: subtracting recovers $x$ without division. On a mixed input that shortcut fails.

Is the gap of one essential? [Compare degrees 2 and 3 with 2 and 5, and 3 and 5](parts.md#what-does-the-gap-between-two-and-three-buy). All three recover a shared rational input without division. Only the adjacent pair also cancels an unknown common error in one subtraction.

Try $h=(2\phi-1)\rho$, printed as `(0 −1 0 | 0 2 0)`. Both readings are zero. So are both readings of $k=(2\phi-1)(3\rho^2-2)$. These are two independent **directions** hidden by both instruments, not two particular columns you can throw out. In particular, **one and one plus $h$ look identical** at rest.

Take the plastic reading of $1+h$, multiply the quantity by golden once, and read again. The two numerators are $u=(2,0,0)$ and $v=(1,5,0)$. Why does that help? Multiplying $A+B\phi$ by golden changes its rows to $B,A+B$. The first numerator is $2A+B$; the second is $A+3B$. Subtract to recover both rows: $A=(3u-v)/5=(1,-1,0)$ and $B=(2v-u)/5=(0,2,0)$. This recovers the *pre-move* balance exactly. Starting instead with the golden instrument needs **three readings**, before and after one and two plastic moves. If you already own the six numbers, just read them; the move matters only with restricted access.

## Did the first queue grow more than the second?

Three queues report **billed units**: two per priority job and one per ordinary job. Let $A,B$ be the three signed changes in each tier's job counts during one interval. A dashboard has only $u=2A+B$. It can compare bills. It cannot yet compare job counts: with bills `(7,7,17)`, replacing two ordinary jobs by one priority job in either queue leaves its bill alone and changes the winner.

Here the reporter can supply one weighted sum after a known change of coordinates. It alone sees the original counts. Run `cargo run --locked --offline --example six_parts --` with each line below. The first six numbers after `--observe` are **your weights** on the priority and ordinary counts, not the counts themselves.

```text
--report 3,1,4,1,5,9
--observe 2,-2,0,1,-1,0 7,7,17
--observe 1,-1,0,1,-1,0 7,7,17
--report 3,1,4,1,5,9 -1,0,0,1,0,0:1,-1,0
--observe 1,-1,0,1,-1,0 7,7,17 -1,0,0,1,0,0:1,-1,0:-10
--observe 1,-1,0,0,0,0 7,7,17 -1,0,0,1,0,0:1,-1,0:-10
```

The bills tie. For jobs, `--observe` shows two possible entries with opposite answers. Pass the `probe:weights` after `need` to `--report`. The default probe is inverse golden: the channels now read $-A+2B$. The requested first minus second is **−10**. Pass the reply back to the observer: **−2** jobs, as $3+1$ versus $1+5$ confirms. If the reporter can send the job difference itself, just ask for that. The calculation is for a restricted port, not a reason to price jobs in golden units.

**Keep both reports.** The scalar alone also fits `(5,1,4 | 2,5,9)`, where the first queue gained **one more** job. Neither report alone suffices. Together they also answer the last command: the first queue gained **two more priority jobs**. Saving just the job difference loses that choice: `(4,1,4 | 0,5,9)` still gives −2 jobs but now +3 priority jobs. Neither question needs the priority count of queue three. Asking for it would require a different reading.

**Can you compare the first queue with the third without calling back?** Yes, if you kept the first–second and second–third replies. Here the second came through forward golden, not inverse. Pass both `probe:weights:value` replies after the bill, in either order:

```text
--report 3,1,4,1,5,9 0,0,0,1,0,0:0,1,-1
--observe 1,0,-1,1,0,-1 7,7,17 -1,0,0,1,0,0:1,-1,0:-10 0,0,0,1,0,0:0,1,-1:-15
```

The answer is **−9** jobs ($4-13$). Ask for all jobs instead (`1,1,1,1,1,1`): moving one priority job into each queue and removing two ordinary jobs from each keeps both differences and the bills, but changes the total by three. The command shows two possibilities and asks for one more scalar. To choose the next probe, insert its six numbers **before** the saved replies. Repeating a reply adds no information.

**When the outside frame changes.** Try the same job question with `0,1,0,0,0,0` as the probe. Multiplying by plastic only rearranges the bill information. Try `0,1,0,0,0,1` instead: the observer changes the weights. Acquire the scalar on the **same saved entry**, with the returned probe and weights. The receiver rejects an impossible integer report, not a stale or mislabelled one. This is one held six-part quantity, not an unknown map between two independent frames. Unlike the [Twin shadows clocks](../../../../viz/docs/views.md#twin-shadows), these multiplications commute.

**Read this on three axes.** Let each queue drive one axis of the same meter. Both possible entries start at `(7,7,17)`. Under inverse golden they end at `(9,14,34)` and `(19,14,34)`: on opposite sides of the plane where the first two coordinates tie. For these equal bills only the signed difference along `(1,−1,0)` matters. Halfway from the bill to each endpoint the differences are already −2½ and +2½. This interpolation explains the separation; it supplies no new evidence. Under plastic alone both would end at `(17,24,7)`, still tied **with each other** despite the first two channels now disagreeing.

### Can a tree of reporters answer as one?

Yes, if each leaf keeps its **weight**, not its position. Start with three six-part entries $X=1,Y=\phi,Z=\rho$. Ask for the first coefficient of their plastic-weighted sum. Both trees below return **−1**. Feeding both trees the same left-to-right list instead changes one answer to **0**. This is a weighted sum in the register, not an ordinary sum of jobs.

Write $z=1/\rho$. At each [plastic split](../../handbook/arithmetic.md#what-stays-fixed-while-a-branch-actually-grows), combine children as $S(x,y)=z^2x+z^3y$ or $L(x,y)=zx+z^5y$. Either rule leaves a repeated entry unchanged. The [common cut](../../phase/README.md#how-much-of-a-plastic-interval-is-still-unresolved) gives

$$S(S(Y,Z),X)=z^3X+z^4Y+z^5Z=L(S(X,Y),Z).$$

Pass the **same** request down either tree. Each fork adds its edge exponent to the running power $k$, initially zero. At a leaf append `@k` to the entry for both calls to `--report`. Add the initial triples component by component. Ask `--observe` for the missing reading, then add just the final numbers of the replies with that request. No intermediate node needs the six parts.

| Entry for `--report` | Initial triple | With `-1,0,0,1,0,0:1,0,0` |
|---|---|---:|
| `1,0,0,0,0,0@3` | `0,-2,2` | 0 |
| `0,0,0,1,0,0@4` | `-1,1,0` | −2 |
| `0,1,0,0,0,0@5` | `-2,2,0` | 1 |

Finish with `--observe 1,0,0,0,0,0 -3,1,2 -1,0,0,1,0,0:1,0,0:-1`. For the wrong pairing, change the powers to `4,5,3` respectively. Dropping the weights on the replies alone gives 1 instead of −1 and fails the integer check below.

Why this works at every depth: multiplying a triple by $z$ sends $(x,y,t)$ to $(y-x,t,x)$. Apply that once per edge power to the initial readings. On the return question apply the transpose $(i,j,k)\mapsto(k-i,i,j)$ to the weights instead. The dot product agrees at each step, and multiplying by the probe commutes with multiplying by $z$. These identities compose over any finite tree. The command accepts exponents through 65535; signed coefficients can grow even while real weights shrink, so the arithmetic limits below still apply.

### Which extra reading is enough?

For a score $a\cdot A+b\cdot B$, substitute $B=u-2A$. The known part is $b\cdot u$; the missing part is $(a-2b)\cdot A$. If the contrast vanishes, stop. Otherwise write it as $s e$ with $e$ primitive (its coordinates have no common factor greater than one) and $s$ signed. Taking $A$ to be either sign of a unit vector in a nonzero column proves the ambiguity.

For a multiplier $c+d\phi$, let $C,D$ multiply triples by $c,d$ in the plastic basis. The next plastic trace is

$$v=(C+3D)u-5DA.$$

If $d=0$ no weights help. Otherwise $D$ is invertible over the rationals. Reduce $e\,\mathrm{adj}(D)$ to a primitive row $w$ by dividing out its common divisor $g$. Choose signs so the first nonzero entry of each primitive row is positive. Then $wD=k e$ with $k=\det(D)/g$ an integer, since $g$ divides all entries of $\det(D)e$. Request just $r=wv$. Reuse the same reply for any score with the same contrast direction, even with opposite sign or a different multiple. The score is

$$b\cdot u+s\,\frac{w(C+3D)u-r}{5k}.$$

The quotient must be integral, and every integer is possible because $e$ is primitive. For several replies, keep one possible $A$ plus integer directions of change. Each reply fixes $wDA$ by the same identity. Apply Euclidean swaps and subtractions to the directions until only one changes that reading. Its step must divide the remaining discrepancy; fix it and keep the others. If no direction changes the reading it must already agree. The score is known exactly when it is constant on every surviving direction. Checking replies separately misses contradictions: $A_1-A_2=2$ and $A_1+A_2=3$ each fit integers, but never together.

This tests unrestricted integer counts, not queue-size bounds. The [command](../../../../examples/six_parts/observe.rs) takes signed 32-bit entries, score weights and probes, 64-bit initial readings and 128-bit returned weights and replies. It refuses overflowing intermediate arithmetic. One scalar reply need not be cheap: a mixed probe can require large weights, and the reporter still needs access to the held entry.

### Which pairs balance all six coefficients?

Give every coefficient and every raw output coordinate equal weight. **With the first plastic reading at rest, only inverse golden and its negative give equal, nonzero gain in all six directions.** This is stronger than recovery. Forward golden recovers the entry but the two rows $(2,1),(1,3)$ are not perpendicular. Different [noise and pricing](../../probes.md#forward-or-inverse-when-the-readings-have-errors) can change which probe to buy.

Allow *both* multipliers to vary over all six rational coefficients. The stacked two-triple map commutes with multiplying both rows by plastic, $P(x,y,z)=(z,x+z,y)$. If the map is a scalar times an orthogonal matrix, its transpose is proportional to its inverse. Transposing the commutation relation then shows that the map commutes with the transposed plastic action too. Each three-by-three block therefore commutes with $P$ and $P^{\mathsf T}$. It preserves the one-dimensional eigenspace of $P^{\mathsf T}P$ at 1, spanned by $(0,1,0)$. That vector and its next two plastic steps are a basis, so each block acts by a scalar throughout.

For one probe the blocks are $2C+D,C+3D$; hence $C,D$ themselves are scalar. No plastic or plastic-squared mixture can help under this metric. For a nonzero first multiplier $a+b\phi$ with rational $a,b$, its row is $(2a+b,a+3b)$. The second must be a quarter turn of that row in either direction. Solving gives precisely $\pm[(-a-2b)+(a+b)\phi]$, with common squared gain $5((a+b)^2+b^2)$. For example $1+\phi$ and $-3+2\phi$ give rows $(3,4),(-4,3)$. This classifies pairs of **full** readings, not the single weighted reply above.

## When not to pay for it

If you only multiply and undo, keep the starting whole number and two signed step counts. When both counts return to zero, the balance is back exactly. The walkthrough stores these in three `i128`s (384 bits), versus one for rounding (128 bits) or six for exact sums (768 bits). These are payload sizes, not minimum encodings. Counts alone cannot say *when the credit arrived*. Six places handle general mixed sums; this particular pair does not prove six are always necessary.

The coefficients can grow even as the value shrinks. From one, 160 golden divisions need 111 magnitude bits in the largest coefficient; the 185th consecutive golden **multiplication** exceeds the signed 128-bit range. And more precision can make the decision worse. We predicted stable control would never change an action because of rounding. At a balance just above one, the exact rule stepped away from an already-met target and then reversed; the rounded rule stayed put. [The experiment](parts.md#when-does-more-precise-state-change-a-control-decision) prices that difference. Recovering a number and improving service are separate tests.

## Can a register distinguish changes by interfering with its own inverse?

**Subtract the two replies and some changes disappear. Keep either reply alongside the difference and every change is visible.** This tests “interference” as signed addition and subtraction of calibrated readings, not as a physical wave. Golden and plastic are the only real scales above one for which [both adding and subtracting one stay on the same integer-power ladder](../../phase/morphic-numbers.md). That is a property of ratios, not a unique definition of physical length.

Use the same plastic instrument for both acquisitions. Move the held entry $(A,B)$ forward by golden, read $F=A+3B$, then undo. Move it by inverse golden, read $I=-A+2B$, then undo. Since $\phi-\phi^{-1}=1$, the difference $P=F-I=2A+B$ is exactly what a single read at rest would have returned. Undo restores the source register, not a record of the reading. This is a different operation from reversing the order of two cuts in a tree.

For example, consider just the middle coordinate; set all others to zero. The replies for $(A_1,B_1)=(0,1)$ are $(F_1,I_1)=(3,2)$; for $(1,-1)$ they are $(-2,-3)$. Both replies moved by $-5$, so subtracting them hides the entire change. In general $\|\Delta P\|$ is a **pseudometric** on registers: it gives distance zero to every change $(D,-2D)$. It is a metric on the classes that have different entry traces. Here $\Delta$ compares the same reply across two entries, and the norm is ordinary Euclidean length.

The inverse reply supplies the missing direction. The two rows $(2,1)$ and $(-1,2)$ are perpendicular, each with squared length five. For any two entries this gives

$$
d^2=\frac{\|\Delta(F-I)\|^2+\|\Delta I\|^2}{5}
   =\|\Delta A\|^2+\|\Delta B\|^2.
$$

The square root is a true metric on these six coordinates: it is their Euclidean distance. The square alone is not a metric. Five comes from the read equations, not a fitted gain. A receiver comparing exact states can **skip the update when both triples match and flag a change otherwise**. To check just $A_1$, compare $(2P_1-I_1)/5$ across the two entries. Neither decision needs a threshold supplied by the operator.

Run `cargo run --locked --offline --release --features experimental --example frame_rulers`. The [Rust caller](../../../../examples/frame_rulers.rs) restores each of the 729 entries in $\{-1,0,1\}^6$ after each probe and compares all **265,356** distinct unordered pairs. Subtraction alone missed **734** changes; retaining the inverse reply reproduced every squared distance, including the middle-coordinate decision above.

**What the caller pays and supplies.** The opposing-probe route costs two triple acquisitions and four moves per entry including restoration. If reading the entry is allowed, acquire $P$ there, then acquire $I$ after one inverse step and undo: the same exact metric costs two reads and two moves. If the caller owns the coefficients, compare them directly. Neither reprocessing one reply nor acquiring a third, redundant one reveals a new coordinate.

Both probes need one held source version and calibration. The replay holds the source directly; the [mixed-sample control](../../probes.md#recover-six-coefficients-through-one-restricted-instrument) shows why the receiver checks receipts. Coordinate weights define the distance. Exact inequality does not set a physical tolerance or service price.
