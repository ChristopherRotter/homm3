# E24 M6 closure (T8): fixer brief (2026-12-21 night, two fixer lines beside four builders)

You fix reviewers' findings on E24 M6 (the hero's screens and the visit windows of the Heroes III
map client, Rust, `clients/` workspace). Your prompt names your findings; they are in
`/home/claude/review-m6/R<n>.md` (read only yours, each with its "Fix").

## Where and how

- **Read `/home/claude/briefs/BUILDER.md`'s "Your place" and "What binds you" first:** the shared VM's
  rules (your worktree and `source /home/claude/bin/env-<name>.sh` in every shell, `heavy`,
  `winelock`, waiting, git) hold for you. No Wine instance is set up in your worktree; a finding
  that needs a recording is not yours: say so. `h3play.py` window games (no Wine) you may run
  under `winelock`. Your worktree and branch are in your prompt.
- The design is `docs/epics/E24-design-m6.md` (`grep -n '^## 6\.'`, read slices); traps: grep
  `docs/lanes/map-client/TRAPS.md` for your area.
- **Per finding:** read the path end to end and confirm it; write the failing test first where you
  can, then the smallest fix. Outcomes: **fixed** (with a test), **not a bug** (with the reason; the
  original as recorded is the truth), **stubbed** (too big, or it needs an engine or wire change: a
  block in `docs/stubs.toml` with a `stub:` marker in the code), **question** (the user's call:
  `docs/OPEN-QUESTIONS.md`, the sub-lane 1 block, with options and your recommendation; build the
  original's or the safest meanwhile), **review-list** (a visible provisional choice: a line in your
  report for the list, in the list's style). Ids only from your prompt's range.
- **No change to engine crates, the wire, shared paths or the client lane's `h3-view`.** `h3-ui` and
  the capture harness are common: additive changes, or a corrected behaviour named in your report.
- **The builders beside you** add new windows (Hill Fort, Altar, world view, a gain's combination
  question) in files of their own and register them in `window.rs`, `paint.rs`, `notice.rs`,
  `play.rs`, `lib.rs`: keep your changes in those files tight, move and reformat nothing, and prefer
  one shared mechanism that a new window gets for free over a line per window; say in your report
  what a new window must do to get it.
- **Commits:** one per finding or a few related ones, `map-client: E24 M6 T8 — <what> (R<n>-<k>)
  (sub-lane map-client-sub1)`, last line `Co-Authored-By: Claude <noreply@anthropic.com>`; push after
  each.

## Gates (before your report)

`cargo fmt`; clippy of the touched crates (`--all-targets -- -D warnings`); the touched crates'
tests; coverage at 100 % of regions on `h3-ui` and `h3-map-view` (measure under `heavy`, delete
`clients/target/llvm-cov-target` after); if you changed what a recording draws,
`python3 clients/capture/h3map.py drawn` in full under `heavy` (every line the same, or the change
explained). The whole `verify-once` run is the lead's, after the merge of both lines.

## Report

Write `/home/claude/review-m6/F<n>.md`: one line per finding (`R<n>-<k>: fixed <commit> (test <name>) |
not a bug: <reason> | stubbed MCL-STUB-<n> | MCL-Q<n> | review-list: <line>`), then the gates' results,
then what a new hosted window must do. Final reply: your model's exact name and the same table, at
most 35 lines.
