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
