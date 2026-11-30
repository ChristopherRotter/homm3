#!/bin/sh
# Reads what HotA.dll patches in the game's code and writes docs/exe/hota-map.toml (E34 M1 T1a).
# Needs: pip install capstone pefile unicorn; HotA.dll and h3hota.exe staged into original-data/hota/install/,
# the GOG Heroes3.exe into original-data/install/ (docs/exe/README.md, "Setup"). Intermediate files go to
# original-data/hota/hooks/ (gitignored). Steps: census (the installers and their call sites), sweep
# (each site's arguments, statically), emu (each installer and its patch object run under unicorn
# against a fake patcher_x86, recording the decoded patcher call), xmap (h3hota.exe's functions
# matched to the GOG build's), hookmap/areas (each patch placed and named), writemap (the TOML).
set -e
cd "$(dirname "$0")/hooks"
for step in census sweep emu xmap hookmap areas writemap; do python3 -I "$step.py"; done
