# Two July weeks of NASA Kennedy Space Center traffic

Each file is one nonnegative HTTP request count per consecutive minute, in the source’s fixed UTC−04:00 timezone. The [Internet Traffic Archive](https://ita.ee.lbl.gov/html/contrib/NASA-HTTP.html) credits Jim Dumoulin (collection), Martin Arlitt and Carey Williamson (contribution), and states: **“The traces may be freely redistributed.”** The prepared files contain only minute counts, not hosts, URLs or request lines.

The input is the [July 1995 gzip](https://ita.ee.lbl.gov/traces/NASA_access_log_Jul95.gz). In the decompressed byte stream, take the bracketed `DD/Jul/1995:HH:MM:SS -0400` timestamp on each request line, regardless of status, and increment the corresponding local minute. Discard the seconds; do not convert to daylight-saving time on the machine running the replay. One line in the archive lacks a timestamp, after a July 28 record; it contributes to neither week. In these complete windows an empty bin is zero **recorded requests**, not evidence of an idle worker pool. Encode each count in decimal ASCII followed by one LF.

| Input | Minutes | Requests | SHA-256 |
|---|---:|---:|---|
| July archive, compressed | | | `199109ed0f273e095da6ccd5fc9dc4cd8bb58daa06d62135e62090fea9d27488` |
| July log, uncompressed | | | `96551161b5bdcaacbc3c17fa108191c478fb35dfe87895c16e34a8f6552bf29a` |
| `01-07.tsv`, training | 10,080 | 567,783 | `13ac37d431e8b9f72bcae4fe3e36df313c0159f55cbfbfa803002d25f8a8dc9c` |
| `08-14.tsv`, held out | 10,080 | 538,248 | `c07b0b088d582548509605def73d65b01b3773738c1aeb32a4d0bc17a96d8f7b` |

Prepare and link `nasa` as shown in the [recording guide](../../../README.md#replay-recordings), or supply the reductions above under `target/replay/nasa/nasa-july/`. Then run from the checkout:

```sh
cargo run --locked --offline --release --example flux -- --nasa-holdout
```

[The replay configuration](../../../../examples/flux/reserves/nasa.rs) names both inputs, the **historical five** reserves (7, 10, 15, 20, 24), the wide integer range 0 through 96, and the four delays and four move prices. The training week selects **one** fixed reserve: minimize the summed bill across all 16 grid cells, taking the smaller reserve on a tie. The held-out week starts a new pool. All arms use 15 spare on July 8 and score July 9–14 through each arm’s own queue drain, without a final retirement charge. The command prints modeled service bills, not latency or the computational cost of choosing. The 16 cells are different prices and delays on **one** stream, not independent weeks.

The same receipt shows each policy's shadow updates and the modeled saving and extra updates of wide lookback against fixed and wide daily. The lowest scenario ratio is the boundary for saving in every case; equality ties its limiting case. The pooled ratio instead ties the total bill. These ratios price an extra shadow update in modeled bill units under a common-rate assumption. They neither measure CPU time nor imply that the selectors cost the same per update on a host.

The historical daily count prices the full menu for each completed day, not the number of candidate-minutes visited by the [exact daily cutoff](../reserves.md#was-the-saving-worth-the-extra-computation). Skipping a provably losing trial does not change any reserve decision or reprice this comparison.
