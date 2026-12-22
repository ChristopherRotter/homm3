#!/usr/bin/env bash
# Temporary: h3-map-view's uncovered regions (this branch is deleted after).
set -uo pipefail
cd "$(dirname "$0")/.."
cargo llvm-cov --locked --quiet -p h3-map-view --all-targets --text --output-path /tmp/cov.txt 2>&1 | tail -40
python3 - <<'PY'
import re
name=''; prev=[]
for line in open('/tmp/cov.txt', errors='replace'):
    line=re.sub(r'\x1b\[[0-9;]*m','',line.rstrip('\n'))
    if line.startswith('/') and line.endswith(':'):
        name=line.split('/')[-1] if 'h3-map-view/src' in line else ''
        continue
    if not name: continue
    if re.search(r'\^0', line):
        print('REGION', name, '|', prev[-1][:180] if prev else '')
        print('REGION', name, '|', line[:180])
    elif re.match(r'^\s*\d+\|\s*0\|', line):
        print('LINE', name, '|', line[:180])
    if re.match(r'^\s*\d+\|', line): prev=[line]
PY
exit 1
