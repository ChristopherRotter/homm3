#!/bin/bash
# worker gate: check, then its unit tests
cd /home/claude/wt-gate/clients
cargo check --locked --all-targets -p h3-map-client -p h3-ui -p h3-map-view && echo CHECK-OK
cargo test --locked -p h3-ui town_gate 2>&1 | tail -15
cargo test --locked -p h3-map-view town:: 2>&1 | tail -60
cargo test --locked -p h3-map-view --lib hosted 2>&1 | tail -30
cargo test --locked -p h3-map-view --test town_gate --test town_after 2>&1 | tail -40
