# Morph

Morph is a Rust library for dividing whole units and continuing a decision when its inputs change. What can you reuse, and what must you check again?

[Choose by decision](docs/rust.md) before writing code. The guide runs two offline clients against the unpacked crate, from repricing a group of jobs to resuming a search with missing answers. For two short examples, [try the code below](#try-it).

## Who gets the next unit after a restart?

B got the first two units. The balance says A is owed `0.25`. Offer A a quarter share of the next unit. That looks like half, and A wins ties. **Is it safe to pay A?**

Try two ways to get that balance. Start even and offer A `1/8` twice, or `1/12` then `1/6`. Both add up to a quarter on paper. `Share::of` rounds each share down to a multiple of 2⁻⁶⁴. The eighths are exact. The other pair falls one step short.

Save the exact rounding remainder, restart, then make the same two requests in order: a quarter and three quarters.

```rust
use morph::credit::{Credit, Share};

fn main() {
    let share = |a, b| Share::of(a, b).unwrap();
    let (batch, exact) = Credit::EVEN.grant(2, share(1, 7));
    let (first, carry) = Credit::EVEN.grant(1, share(1, 11));
    let (second, short) = carry.grant(1, share(1, 5));
    assert_eq!((batch, first, second), (0, 0, 0)); // B got both units either way
    assert_eq!((exact.owed(), short.owed()), (0.25, 0.25));
    assert_eq!(exact.bits(), short.bits() + 1);

    for (saved, grants) in [(exact.bits(), [1, 0]), (short.bits(), [0, 1])] {
        let (x, carry) = Credit::from_bits(saved).grant(1, share(1, 3));
        let (y, end) = carry.grant(1, share(3, 1));
        assert_eq!([x, y], grants);
        assert_eq!(end.bits(), saved);
    }
}
```

Both histories display `0.25`, but only the first reaches the tie: it pays `AB` after restart, the second `BA`. Every pair restores its starting credit. The display predicts totals after a pair, not the next recipient.

Save `bits()` with the recipient order, unit and position in the requests. [`owed()`](src/credit.rs) rounds the signed error for display; neither value records whether a payment went through. If the original fractions should tie, `serve` on a 24-part grid with A first pays `AB` in both histories.

### Try it

Use Rust and Cargo 1.97.1 or newer. The decision APIs and arithmetic kernel ship in one `morph` crate. A registry dependency such as `morph = "0.1.0"` does not select this repository.

**Local trial.** In your application, run `cargo add --offline --path ../morph-0.1.0` with the path to a trusted unpacked archive or checkout. A lockfile does not freeze the bytes at a local path.

**Shared application.** Pin an accessible Git source to a full revision you reviewed. In your application's `Cargo.toml`, replace `REVIEWED_COMMIT` with that commit ID:

```toml
[dependencies]
morph = { git = "https://github.com/infimalabs/morph", rev = "REVIEWED_COMMIT", default-features = false }
```

Use `default-features = false` (or `--no-default-features` with `cargo add`) for core-only use, without `std` or an allocator. Omit it for the default `std` support. The experimental APIs are opt-in and neither example needs them.

Fetch with `cargo fetch` on the first Git resolution and keep the application's `Cargo.lock`. On another machine, use `cargo fetch --locked` to fill the cache from that lock. Before running, inspect the resolved packages for the application's target (`TARGET` below; use the `host:` value from `rustc -vV` for a native run):

```sh
cargo tree --locked --offline --target TARGET -e normal --format '{p} features=[{f}]'
```

Check that Morph resolves to the intended path or Git source. For Git, compare the full commit after `#` in the Morph entry's `source` in `Cargo.lock` with the reviewed revision. Check the features in the tree, not just the dependency line: another normal dependency on the same source can enable `std`.

Once source and features match, paste either Rust example here into `src/main.rs` and run `cargo run --locked --offline --target TARGET`. The dependency check does not validate an earlier commitment or grant permission to act.

## Which record owns this byte?

Three records are 2, 0 and 5 bytes long. Their exclusive ends are `[2, 2, 7]`. Where is byte 4?

```rust
use morph::partition::Partition;

fn main() {
    let records = Partition::from_ends(&[2, 2, 7]).unwrap();
    let address = records.locate(4).unwrap();
    assert_eq!(address, (2, 2)); // third record, two bytes in
    assert_eq!(records.rank(address), Some(4));
    assert_eq!(records.rank((1, 0)), None); // the empty second record has no byte 0
    assert_eq!(records.locate(7), None);

    let resized = Partition::from_ends(&[3, 3, 7]).unwrap();
    assert_eq!(resized.rank(address), Some(5));
}
```

The empty record keeps its index but owns no bytes. `locate` and `rank` are inverses on the same boundaries. Grow the first record by a byte at the expense of the third and the saved pair now names byte 5.

The [3:1 example](src/lib.rs) uses one set of weights for both jobs. Keep the boundaries to locate another slot. Keep the credit to grant the next unit.

## Would saving more have helped?

What if the missing information was never recorded? Two routes are equally likely. A wrong turn costs four, so guessing costs two on average. Would you pay one for a truthful reply that arrives in time on half the attempts, independently of the route?

**Decline the tie.** You pay one even on timeout. Half the time you still have to guess, adding another `½ × 2 = 1` on average. [Compare prices and rival channels](docs/rust.md#core-client) or [check the deadline calculation](docs/proofs/acquisition.md#is-a-separating-read-still-worth-buying-if-it-can-arrive-late).

## Full source checkout

Use the [Rust guide](docs/rust.md) and [Atlas cards](docs/atlas/README.md) in the archive or checkout you selected. The viewer, examples, tests, benchmarks and some linked evidence require a full checkout. Links to `HEAD` show current upstream, not necessarily your version. For checkout-only evidence, `git.sha1` in the archive's `.cargo_vcs_info.json`, when present, locates a revision in the [source repository](https://github.com/infimalabs/morph); it does not verify the archive's contents.

From the matching checkout, run `cargo fetch --locked` once. Open [`docs/README.md`](https://github.com/infimalabs/morph/blob/HEAD/docs/README.md) to check what survives a changed input, which approvals are missing or when direct work costs less. These comparisons are not library permissions. [Run the viewer](https://github.com/infimalabs/morph/blob/HEAD/viz/README.md) to compare a picture with its numbers.

### Recorded inputs

Recordings are not stored in the checkout. Builds and generated examples do not need them.

Use the [recording guide](https://github.com/infimalabs/morph/blob/HEAD/docs/README.md#replay-recordings) to prepare only what a replay reads. `cargo run --locked --offline --example corpus -- list` shows sources, sizes, hashes and terms. Only `sync ROOT NAME` fetches; `path ROOT NAME` verifies a cached recording offline and prints its directory. Cargo’s `--offline` does not restrict the downloader.

<details><summary>Rennes: set dir and replay three voltages in both orders</summary>

`sync ROOT rennes` fetches [Pierre Haessig's transformer voltages](https://github.com/pierre-haessig/grid-voltage) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)). The 5,000 rows contain simultaneous V1, V2 and V3 readings 10 µs apart, without fault labels. Replay at 100,000 counts per volt:

```sh
dir=$(cargo run --quiet --locked --offline --example corpus -- path ROOT rennes) &&
cargo test --locked --offline -p morph-viz --lib rennes_ordered_voltages -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

The scalar readers withhold all 15,000 forecasts in either order; swapping V2 and V3 reverses all 4,999 sweeps. This detects column order, not a fault or preferred wiring.

</details>

For [RTE’s 90 kV recordings](https://github.com/rte-france/digital-fault-recording-database) (Presvôts and Prevost, 2024, [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)), [replay 24 records or check the full archive](https://github.com/infimalabs/morph/blob/HEAD/examples/faults/main.rs). Two samples outside the stated range appear only in the full check.

### Check a change

See [Working on Morph](https://github.com/infimalabs/morph/blob/HEAD/AGENTS.md) for how to choose a comparison, check a claim and document its limits.

For the full checkout check, run the workspace’s default tests with a three-second limit per test:

```sh
RUSTC_BOOTSTRAP=1 RUST_TEST_TIME_UNIT=3000,3000 RUST_TEST_TIME_INTEGRATION=3000,3000 RUST_TEST_TIME_DOCTEST=3000,3000 \
  cargo test --workspace --locked --offline --features experimental --no-fail-fast -- -Z unstable-options --ensure-time --test-threads=3
```

`RUSTC_BOOTSTRAP=1` enables timing on stable Rust. Tests over the limit fail by name without stopping the run.

Run example tests explicitly unless their target has `test = true`: `cargo test --locked --offline --example idle`. For an ignored test, filter by name, append `-- --ignored` and supply any required input, as in the [Rennes replay](#recorded-inputs).

Check that [documented filters](https://github.com/infimalabs/morph/blob/HEAD/docs/examples/experiments.md) select tests without running them:

```sh
cargo run --locked --offline --example check_catalog -- --filters
```

On a fresh checkout, run this once from the checkout root to install Clippy
for the Rust version pinned in `rust-toolchain.toml`:

```sh
rustup component add clippy
```

Then lint every target, with every warning an error:

```sh
cargo clippy --workspace --locked --offline --features experimental --all-targets -- -D warnings
```

`cargo package --locked --offline -p morph` verifies the standalone library archive and should emit no warnings. Inspect its contents with `cargo package --locked --offline -p morph --list`. To check the minimum toolchain, unpack the `.crate` and run both commands from there with `v` set to its `rust-version`:

```sh
cargo "+$v" check --offline --lib
cargo "+$v" check --offline --lib --no-default-features
```

## License

Morph is licensed under [Apache-2.0](LICENSE). Unless you state otherwise, a contribution you intentionally submit for inclusion, as defined in that license, is licensed the same way, without additional terms.

Third-party recordings keep their own terms.
