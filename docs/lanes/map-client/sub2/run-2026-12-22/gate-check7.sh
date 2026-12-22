#!/bin/bash
cd /home/claude/wt-gate/clients && cargo fmt --check && cargo clippy --locked --all-targets -p h3-map-client --message-format short -- -D warnings 2>&1 | tail -2
cd /home/claude/wt-gate && RUSTDOCFLAGS="-D warnings" true; echo DONE8
