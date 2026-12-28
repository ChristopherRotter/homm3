#!/bin/bash
cd /home/claude/wt-crest
for c in check-docs check-stubs check-rules check-lane; do /home/claude/bin/bld cargo xtask $c 2>&1 | tail -4; echo "== $c ${PIPESTATUS[0]}"; done
