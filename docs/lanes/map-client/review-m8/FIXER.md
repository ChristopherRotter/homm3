# E24 M8 T9: fixer brief (2026-12-22, fixer lines beside T7's and T8's builders)

You fix reviewers' findings on E24 M8 (live play against the server, Heroes III map client; Rust).
Your prompt names your findings; they are in `/home/claude/review-m8/R<n>.md` (read only yours, each
with its "Fix").

- **Read `/home/claude/briefs/BUILDER.md` first:** the shared VM's rules (your worktree, `source
  /home/claude/bin/env-<name>.sh` in every shell, `b`, `heavy`, `winelock`, waiting, git), "What binds
  you", the map of who builds what, and the user's answers hold for you.
- **Per finding:** read the path end to end and confirm it; write the failing test first where you
  can, then the smallest fix that removes the cause. Outcomes: **fixed** (with a test), **not a bug**
  (with the reason; the original as read or recorded is the truth), **stubbed** (too big: a block in
  `docs/stubs.toml` with a `stub:` marker in the code), **question** (the user's call:
  `docs/OPEN-QUESTIONS.md`, this lane's block, options and your recommendation; the safest or the
  original's built meanwhile), **review-list** (a visible provisional choice: a line for M8's list in
  your report). Ids only from your prompt's range; design §8.51 is the fixers' together: **write your
  part as `#### <your name>: …` under a heading `### 8.51 The closure's fixes (M8 T9, 2026-12-22)`**
  at the end of `E24-design-m8.md` (what changed and why, a few lines a finding), your log entry at
  the end of `E24-log-m8.md`.
- **Commits:** one per finding or a few related ones, `map-client: E24 M8 T9 — <what> (R<n>-<k>)`,
  last line `Co-Authored-By: Claude <noreply@anthropic.com>`; push after each.
- **Keep apart from the other lines:** change only what your findings need; move and reformat
  nothing. A finding that turns out to sit in another line's files: tell the lead, do not fix it twice.
- **Gates before your report:** as BUILDER.md's "Done means" 2 for what you touched. A change in what
  a recording draws: `heavy python3 clients/capture/h3map.py drawn` in full (every line the same, or
  the change explained). A change to a session's messages or the state's hash: the replays and
  runners that hold it (skill `anthropic-skills:homm3-rerecord-replays`).
- **Report:** write `/home/claude/review-m8/F-<name>.md`: one line per finding (`R<n>-<k>: fixed
  <commit> (test <name>) | not a bug: <reason> | stubbed MCL-STUB-<n> | MCL-Q<n> | review-list:
  <line>`), then the gates' results, then what the other builders must know. Final reply: your
  model's exact name, the branch head and the same table, at most 40 lines.
