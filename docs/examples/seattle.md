# Fremont Bridge hourly crossings

Source: [City of Seattle, Fremont Bridge Combined Bicycle and Scooter Counter](https://data.seattle.gov/d/65db-xm6k), dataset `65db-xm6k`. The Seattle Open Data metadata lists `licenseId: PUBLIC_DOMAIN`. Counts are crossings, not unique people.

For each of January, April, July and October 2024, request `https://data.seattle.gov/resource/65db-xm6k.json` with these Socrata parameters (substitute the two-digit month for `MM`):

```text
$select=date,fremont_bridge,fremont_bridge_nb,fremont_bridge_sb
$where=date >= '2024-MM-01T00:00:00' AND date < '2024-MM-22T00:00:00'
$order=date ASC
$limit=600
```

Place each timestamp in its local calendar hour, rejecting duplicates or dates outside the window. If all three counts are present, require `fremont_bridge = fremont_bridge_nb + fremont_bridge_sb`. Emit the nonnegative total as a decimal integer plus LF for each of the 504 consecutive hours, `?` plus LF for an absent row or null total. A measured zero stays `0`.

Use `corpus sync ROOT seattle` to prepare `2024-01.txt`, `2024-04.txt`, `2024-07.txt` and `2024-10.txt` in the verified cache, or normalize the source as above.
Pass those files explicitly to the [session replay](session.md#what-does-a-gap-reset).
Each window starts with empty history. The replay never fetches data.

## Can a receiver shift rush hour after publication?

`session --crossings` answers local hours `[4,12)` and then `[6,14)`
from the same report. Subtract the measured sums **and** the numbers
of covered hours. If coverage falls short, only the measured subtotal
and missing-hour count are known. An absent endpoint gives no answer,
not a missing-hour count. Times are offsets from the first local hour.

```sh
cargo run --locked --offline --features experimental --example session -- --crossings
seattle=$(cargo run --quiet --locked --offline --example corpus -- sync "$PWD/target/replay" seattle) &&
cargo run --locked --offline --features experimental --example session -- --crossings 202401 "$seattle/2024-01.txt"
```

The first run generates a day with count equal to the hour except
measured zeros at 6 and 7 and no reading at 9. The second uses the
City of Seattle data above. Supply 24–512 lines of `u32` counts or
`?` and assign a fresh `u32` epoch per source, origin and revision;
the stamp checks identity, not authenticity.

Each archive publishes once, before seeing requests. Frames carry
a kind byte, epoch, two-byte window length and two-byte address.
Even boundaries including zero carry an eight-byte cumulative sum
and two-byte coverage; raw hours carry four bytes or no payload for
`?`. The archive uses `Partition` on local frame ends. Each workload
starts with an empty receiver cache; one fetch returns one frame,
reused on overlap. Published and fetched bytes count the two transfers
separately, excluding local indexes and requests, not network latency.

On the generated day the four aligned overlapping queries fetch four
prefix frames (76 bytes) against ten raw frames (126 bytes). The
extra `[7,11)` query costs the raw reader nothing more but the prefix
reader must refuse it. Cold `[6,8)` favors raw, 26 versus 38 bytes.
The scorer alone scans the original hours to check each reply.

## Can a late reading change one published answer?

```sh
cargo run --locked --offline --features experimental --example session -- --crossings revise
```

This generates one day, initially counting each local hour's index.
It withdraws the reading at hour 6, then compares that sparse case
with withdrawing all 24. These are not Seattle revision events.
The original prefix report stays sealed. For a requested revision,
scan its changes inside `[6,14)` and add **new minus old** to each
of crossings and coverage. Withdrawing zero changes coverage only.

Each 33-byte correction names the base epoch, length and hour,
two successive `u16` revisions, a `u32` event and two `i64` readings
(`-1` means absent). The publisher checks the old value against its
own hours. The receiver checks the address and revision chain,
ignores identical retransmissions and refuses gaps or forks. It
cannot authenticate the publisher or verify a single original hour
from two-hour sums.

After the common 247-byte base, one correction costs 33 bytes and
one entry to scan. All 24 cost 792 bytes. Rebuilding scans 24 hours
and sends 247 prefix bytes or, when all readings are absent, 216 raw
bytes. Those replacement snapshots buy only the latest version;
the journal can also answer intermediate revisions.
