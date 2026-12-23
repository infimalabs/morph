# Morph

Morph is a Rust library for decisions you need to make again. Keep job lengths to try a new time limit, a rounding balance to resume an allocation, or record boundaries to locate another byte.

## Same work done. How many jobs still need service?

Cap each job at two units of service. Unused units don’t transfer to another job. Both batches use five units. How many jobs need more?

```rust
use morph::clip::Reading;

fn main() {
    let first = Reading::scan(&[1, 2, 9], 2);
    let second = Reading::scan(&[1, 3, 8], 2);
    assert_eq!((first.total(), second.total()), (5, 5));
    assert_eq!((first.right_slope(), second.right_slope()), (1, 2));
}
```

`right_slope()` counts jobs longer than the service limit, or **horizon**. Here one job remains in the first batch, two in the second. For one count, compare lengths directly. To try another horizon, keep the **original lengths**, not the leftovers.

[Run the Rust comparison](docs/rust.md#service-horizon), or in the [checkout viewer](#full-source-checkout) choose **Guide → Five units served. Who’s still active?** Switch **Service plan** to **Shared pool · longest first** to compare the same jobs under a different policy.

**The samples are gone. Can you still try a new direction?** Start with the [core-only Rust comparison](docs/rust.md#paired-projection). It shows what to save for a later choice and when the record can’t answer.

## Try it

Use Rust and Cargo 1.97.1 or newer. The same crate provides whole-unit arithmetic and supported Rust operations that work without `std`. The examples compose those operations; your application verifies the evidence and authorizes any action. Experimental APIs are unstable opt-ins.

**Local trial.** Outside a workspace, beside a trusted unpacked archive or checkout:

```sh
cargo new --offline --vcs none --edition 2024 --bin morph-trial
cd morph-trial
cargo add --offline --path ../morph-0.1.0 --no-default-features
```

Adjust the path to your copy. A lockfile doesn't freeze local files.

**Shared application.** Replace `REVIEWED_COMMIT` in `Cargo.toml` with a full Git revision you reviewed. A registry dependency like `morph = "0.1.0"` does not select this repository.

```toml
[dependencies]
morph = { git = "https://github.com/infimalabs/morph", rev = "REVIEWED_COMMIT", default-features = false }
```

For Git, run `cargo fetch`, check the full revision after `#` in `Cargo.lock` and keep the lockfile. Use `cargo fetch --locked` to refill the cache. All three examples work with Morph's core-only build. Omit `default-features = false` or `--no-default-features` for default `std` support.

Check the resolved source and features: another dependency can enable `std`. For a native run replace `TARGET` with the `host:` from `rustc -vV`.

```sh
cargo tree --locked --offline --target TARGET -e normal --format '{p} features=[{f}]'
```

Paste the service example into `src/main.rs` and run `cargo run --locked --offline --target TARGET`.

## Who gets the next unit after a restart?

B got the first two units. A is owed `0.25` on the display. With a quarter share next and ties going to A, is it safe to pay A?

Start even. Offer A `1/8` twice, or `1/12` then `1/6`. Both sum to a quarter on paper. `Share::of` rounds each share down to a multiple of 2⁻⁶⁴. The eighths are exact; the other pair falls one step short. Restart and offer `1/4` then `3/4`.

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

Only the first history reaches the tie. The next grants are `AB` versus `BA`, yet each pair restores its starting credit.

Save `bits()` with the recipient order, unit and position in the requests. [`owed()`](src/credit.rs) rounds the signed error for display; neither value records whether a payment went through. If the original fractions should tie, `serve` on a 24-part grid with A first pays `AB` in both histories.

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

`locate` and `rank` are inverses on the same boundaries. Shift a byte from the third record to the first and the saved pair names byte 5. The [3:1 example](src/lib.rs) uses the same weights for addressing and allocation.

## Would saving more have helped?

Two routes are equally likely. A wrong turn costs four, so guessing costs two on average. A truthful reply costs one even if late. If it arrives in time on half the attempts independently of the route, buying also costs `1 + ½ × 2 = 2`. [Decline the tie](docs/rust.md#paid-read) or [change the deadline](docs/proofs/acquisition.md#is-a-separating-read-still-worth-buying-if-it-can-arrive-late).

## Full source checkout

The archive includes the [Rust guide](docs/rust.md), its clients and the [Atlas](docs/atlas/README.md). The viewer and some replays need the matching checkout. `git.sha1` in `.cargo_vcs_info.json`, if present, locates it but doesn't verify the archive. `HEAD` links may differ.

In that checkout, run `cargo fetch --locked`. Use the [checkout map](docs/README.md) for comparisons and `viz/README.md` to run the viewer.

### Recorded inputs

Builds and generated examples need no recordings. For a recorded replay, follow **Replay recordings** in the matching checkout's `docs/README.md`. `corpus sync` downloads even under Cargo's `--offline`; `corpus path` only checks the local cache.

`sync ROOT rennes` fetches [Pierre Haessig's transformer voltages](https://github.com/pierre-haessig/grid-voltage) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)). Replay at 100,000 counts per volt:

```sh
dir=$(cargo run --quiet --locked --offline --example corpus -- path ROOT rennes) &&
cargo test --locked --offline -p morph-viz --lib rennes_ordered_voltages -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

The scalar readers withhold all 15,000 forecasts in either order; swapping V2 and V3 reverses all 4,999 sweeps. This detects column order, not a fault or preferred wiring.

For [RTE’s 90 kV recordings](https://github.com/rte-france/digital-fault-recording-database) (Presvôts and Prevost, 2024, [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/)), [replay 24 records or check the full archive](https://github.com/infimalabs/morph/blob/HEAD/examples/faults/main.rs). Two samples outside the stated range appear only in the full check.

### Check a change

See [Working on Morph](https://github.com/infimalabs/morph/blob/HEAD/AGENTS.md) for proof and comparison rules. Run workspace tests with a three-second limit per test:

```sh
RUSTC_BOOTSTRAP=1 RUST_TEST_TIME_UNIT=3000,3000 RUST_TEST_TIME_INTEGRATION=3000,3000 RUST_TEST_TIME_DOCTEST=3000,3000 \
  cargo test --workspace --locked --offline --features experimental --no-fail-fast -- -Z unstable-options --ensure-time --test-threads=3
```

`RUSTC_BOOTSTRAP=1` enables timing on stable Rust. Run example tests separately unless `test = true`: `cargo test --locked --offline --example idle`. See the [Rennes replay](#recorded-inputs) for `--ignored` with input.

Check that [documented filters](https://github.com/infimalabs/morph/blob/HEAD/docs/examples/experiments.md) select tests without running them:

```sh
cargo run --locked --offline --example check_catalog -- --filters
```

Install Clippy once from the checkout root for the pinned toolchain:

```sh
rustup component add clippy
```

Lint all targets:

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
