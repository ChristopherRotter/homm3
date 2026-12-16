# E24 M7 closure (T8): fixer brief

You fix one reviewer's findings on E24 M7 (the town screen of the Heroes III map client, Rust,
`clients/` workspace). The findings are in `/home/claude/review-m7/R<n>.md` (your prompt names
them; the reviewers' brief, for context, is `BRIEF.md` beside it).

## Where and how

- The clone `/home/claude/homm3`, branch `map-client/e24-m7-t8` (checked out; do not switch
  branches, do not touch `/home/claude/wt-review` or other worktrees). Rules: `AGENTS.md` (read
  its "Non-negotiables" and "Working rules" only); the lane's traps: grep
  `docs/lanes/map-client/TRAPS.md` for your area (never read it whole); the design:
  `docs/epics/E24-design-m7.md` (grep `^### 7\.`, read only the sections you need).
- **Per finding:** read the path end to end and confirm it; where you can, write the failing test
  first, then the smallest fix. Outcomes: **fixed** (with a test), **not a bug** (with the
  reason: read the recordings' facts in the design before changing recorded behaviour; the
  original as recorded is the truth), **stubbed** (a gap too big for this pass: a block in
  `docs/stubs.toml` in the sub-lane's range, next id `MCL-STUB-206` or the next free one after
  other fixers', with a `stub: MCL-STUB-<n>` marker in the code), **question** (the user's call
  needed: `docs/OPEN-QUESTIONS.md`, the sub-lane's block, next `MCL-Q313` or the next free),
  **review-list** (a provisional choice: an item appended to M7's review list in
  `docs/epics/E24-map-client.md`, under "**M7's**", just before "**M8's**", in the existing
  items' style).
- **Commits:** small, one per finding or a few related ones, message
  `map-client: E24 M7 T8 — <what> (R<n>-<k>)` and a last line
  `Co-Authored-By: Claude <noreply@anthropic.com>`; push after each commit:
  `git -c push.negotiate=true push`.
- **Building:** two CPUs, shared. In every shell `export CARGO_INCREMENTAL=0` and run cargo under
  `nice -n 10`. Long commands: `nohup … > log 2>&1 &` then wait on the pid in one call
  (`while kill -0 <pid> 2>/dev/null; do sleep 10; done`, timeout up to 600000 ms); never
  `pgrep -f`. Check `df -h /home/claude` now and then: under 8 GB free, delete
  `clients/target/debug/incremental`.

## Gates (before your report)

1. `cd clients && cargo fmt --all`; `cargo clippy -p <each touched crate> --all-targets -- -D
   warnings`; `cargo test -p h3-map-view` and, if you touched it, `cargo test -p h3-map-client
   --lib` (an installation-gated test may fail for want of an installation: name it, do not
   chase it).
2. **Coverage:** `h3-map-view` is held at 100 % of regions (`h3-map-client` is excluded): an `if
   let` without `else` or a `?` that never fails leaves a region uncovered; prefer `map`,
   `and_then`, `Option::into_iter().for_each(..)` or a branchless form, and test each new branch.
3. **The town's drawn sequences** (if you changed `h3-map-view`'s town model or drawing):
   `cd clients && nice -n 10 cargo build --release -p h3-map-client --bin h3-map-view` (the
   binary is `h3-map-client`'s), then from `clients/capture/`:
   `python3 -c "import h3map; h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames', None, False)" > /home/claude/review-m7/F<n>-drawn.log 2>&1`
   (never pipe it into `head`). Every sequence must stay as before (`same`/exact; 67 sequences
   plus the hall's). Then
   `python3 -c "import h3map; h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None)" > /home/claude/review-m7/F<n>-played.log 2>&1`
   and compare it with the base: `/home/claude/review-m7/F1-played.log` (41 exact, 26 not or
   failed, after F1's fixes) unless an earlier fixer's `F<n>-played.log` is newer; the drawn base
   is 67 of 67 `exact; ours same`. A sequence that changes must be explained in your report.

## Report

Write `/home/claude/review-m7/F<n>.md`: one line per finding (`R<n>-<k>: fixed <commit> (test
<name>) | not a bug: <reason> | stubbed MCL-STUB-<n> | MCL-Q<n> | review-list`), then the gates'
results (tests passed, clippy, the drawn and played counts before and after). Final reply: at
most 20 lines, the same table.
