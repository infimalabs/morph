# Does a byte dispatcher need to maintain a live spending interval?

Admission need not scan every open write: add its worst permitted charge when issued and remove that contribution when its keyed receipt settles. A duplicate receipt must not release the reservation twice.

## Two different limits

* **Outstanding commitment:** the sum of the caps on unacknowledged writes, including the proposed write, cannot exceed 1,536 bytes. It is not lifetime storage capacity. The worker checks the immutable object digest and size before writing; the sink also enforces `length(payload) <= cap` in the transaction that commits the effect. A reservation of 64 bytes is not a cap of 64.
* **Credit:** for every possible completion of the issued prefix, each tenant must be within its stated distance of its earned share. A request with issue-time share $p$ for A and owner $o$ contributes $k c$ to A’s entitlement minus spend, with $k=p-[o=A]$ and actual charge $0\le c\le C$. B has the opposite balance. Choose the tenant most owed under booked reservations, then test the prospective low and high endpoints **including this request**. Weights alternate by group of nine issues and never change on a retry. Integer quarter-bytes make all checks exact.

## How far can equal-share spending drift?

With five outstanding writes, a ten-byte cap and five bytes reserved per write, **one tenant can spend 30 bytes while the other spends zero**. Each is then 15 bytes from its half of the total. Accurate receipts let the dispatcher settle that difference exactly.

Start two equal-share tenants at zero and assign each accepted write to the tenant with less booked spend (A wins ties). Let $C$ be the common enforceable cap, $r$ the common reservation with $0<r\le C$, and $K$ the maximum number of writes awaiting receipts. For any prefix of accepted writes, let $D$ be A’s spend minus B’s, counting each write at its eventual cost in $[0,C]$. Then

$$
|D| \le C + (K-1)\max(r,C-r).
$$

**Proof.** Just before an issue, the booked difference $\widehat D$ uses $r$ for each of at most $K-1$ unreported costs. Replacing one reservation by its actual cost changes the difference by at most $\max(r,C-r)$ in either direction. Thus $|D-\widehat D|\le E=(K-1)\max(r,C-r)$. When A is chosen, $\widehat D\le0$, so $D\le E$. Its new cost can only increase $D$, by at most $C$. When B is chosen the same argument bounds the decrease. Induction from zero gives both sides of the bound for every accepted prefix, in any receipt order. A dashboard totaling only receipts received so far measures a different set of writes.

Reserving $r=C/2$ minimizes the worst-case error in one unreported cost. With that reservation and odd $K$, issue the first $K$ writes before any receipt arrives. Owners alternate. Give A’s writes cost $C$ and B’s zero. The resulting gap $(K+1)C/2$ attains the bound whenever admission permits the burst. In the five-write case the owners are A, B, A, B, A. Delivering receipts in reverse order still settles at 30 and zero. A tighter admission limit can exclude this schedule.
