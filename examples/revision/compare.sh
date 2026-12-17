#!/bin/sh
# Both hosts use the same price test; neither borrows the other's sensor or authority.
set -eu
cargo run --quiet --locked --offline --release --example notice -- --revision
cargo run --quiet --locked --offline --release --example feedback_population -- --revision
