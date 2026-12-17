#!/bin/sh
# From the checkout root. Keep the probe separate from the viewer distribution.
set -eu
mkdir -p target/ball
cargo run --release --locked --offline -j1 --target-dir target -p morph-viz --example reach -- target/ball/sites.bin
cargo build --release --locked --offline -j1 --target-dir target -p morph-viz --example reach --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/examples/reach.wasm target/ball/
cp viz/tests/ball/index.html target/ball/
