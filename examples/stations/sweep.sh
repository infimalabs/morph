#!/bin/sh
# Each binary measures the same grid using its own workload and accounting.
set -eu
sweep() { cargo run -q --locked --offline --release --example "$1" -- --stations; }
sweep turn_gaps
sweep retry_slots
sweep turns
sweep forget
sweep cost_cut
sweep three_answers
sweep spawn
sweep stake
sweep pace
sweep governor
sweep shell_growth
sweep ticket
sweep learned_router
sweep drift
sweep recouple
sweep dimension_dial
