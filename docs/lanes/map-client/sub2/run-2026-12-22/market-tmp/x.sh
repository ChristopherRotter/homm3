#!/usr/bin/env bash
cd /home/claude/homm3
for c in check-docs check-stubs check-exe-map; do echo "== $c"; cargo xtask $c 2>&1 | tail -4 | cut -c1-300; done
echo done-x
