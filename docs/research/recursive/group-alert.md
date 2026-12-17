# Can an incident reader stop waiting for late bills?

**Yes, if no allowed bill can reverse the answer.** Suppose four tenants have equal shares, one outstanding job belongs to A, and its bill cannot exceed eight units. A+B earn half that bill and pay all of it. They can be at most four units ahead of their entitlement in spending. An alert for overspending by **more than five** can be cleared without receiving the bill. If the cap is sixteen instead, the same settled total of zero no longer clears the alert.

## What must survive the source?

For each issued ID retain the owner, shares at issue, enforced lower and upper charge, and either the final charge or an open marker. The host must witness the cutoff independently of the reader. Here IDs are consecutive from zero, so a sealed exclusive high-water ID and exact key set suffice. The roster is known, disjoint and closed.

For group $G$, request $j$ with owner $o_j$ and issue-time shares $p_{ij}$ contributes $c_j k_j$, where $k_j=\sum_{i\in G}p_{ij}-[o_j\in G]$. Combine the shares **before** choosing extrema: each request has only one final bill. For its range $[l_j,h_j]$, add the smaller of $k_j l_j,k_j h_j$ to the lower endpoint and the larger to the upper. Settled rows have $l_j=h_j$. All arithmetic uses integer eighths. With independent *feasible ranges*, either endpoint is attained by choosing the corresponding endpoint bill for each ID. No probability assumption is needed. For the full roster every coefficient is zero.

Adding separate tenant bounds for A and B instead gives $[-6,2]$ in the example: it uses incompatible prices for the same job. The tight group interval is $[-4,0]$.

If an entire request may be missing, neither endpoint bounds the total. A sealed empty prefix is zero; an unwitnessed empty set is not.
