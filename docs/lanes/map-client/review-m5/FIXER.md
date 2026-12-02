# E24 M5 T8 — the common brief for a fixer (read this first)

You fix one reviewer's findings of E24 M5 ("hot seat on the adventure map"), the adventure map
client of a Heroes of Might and Magic III project. Repo `/home/claude/homm3`, branch
`map-client/e24-m5-t8` (the lane `map-client`). Read first: the reviewers' brief
`/home/claude/review-m5/BRIEF.md` ("What M5 is"), then your reviewer's findings file, then the
lane's rules: `AGENTS.md` ("Non-negotiables"), the "Autonomy contract" in
`docs/lanes/map-client/HANDOFF.md`, and the groups of `docs/lanes/map-client/TRAPS.md` (and
`docs/lanes/client/TRAPS.md` for the foundation) for the areas you touch. Do not read logs or
design notes whole: grep a heading, read the slice.

## Rules

- **One finding at a time:** read the code it names, confirm it (a reviewer only read; it may be
  wrong: then say so with the evidence), fix it with a test that fails without the fix, or give a
  reason not to fix (kept as built, a provisional choice for the review list, or a question).
- **Paths:** this lane's only: `clients/crates/h3-map-view`, `clients/crates/h3-map-client`,
  `clients/map/`, `clients/capture/h3play.py` and the harness (common, additive), `docs/epics/E24*`,
  `docs/lanes/map-client/`, `docs/stubs.toml`'s map-client block, `docs/OPEN-QUESTIONS.md`'s MCL
  entries. Never the engine crates (`crates/`), `h3-protocol`, `h3-battle-client`, `h3-view`,
  `h3-client` or another lane's paths: a finding that needs one becomes a note in your report (the
  lane, what, why) and is left.
- **The user's rules in play:** the engine and the server are the only authority (no rules table
  of the client's, no map text read in play; a fact the view lacks is a question); `h3-map-view`'s
  library is pure (no I/O, clock, globals; `no_std` + `alloc`); ADR-0009 (no original text
  committed: identifiers and numbers only; tests use our own words).
- **No new ids:** do not allocate `MCL-Q<n>` or `MCL-STUB-<n>` numbers; write a proposed question
  or stub (context, options, recommendation) in your report and the runner allocates it. An
  existing stub you lift: remove its markers (`grep -rn 'MCL-STUB-<n>'`) and its `docs/stubs.toml`
  entry; one you narrow: update both.
- **Build and test** from `clients/` with `CARGO_INCREMENTAL=0` always (disk is short: never build
  `--release` or another target dir; never run `clients/scripts/check.sh` or coverage, the runner
  does): `cargo test -p h3-map-view -p h3-map-client` (the original data are staged, so the
  shipped-map tests run), `cargo clippy -p h3-map-view -p h3-map-client --all-targets -- -D
  warnings`, `cargo fmt -p h3-map-view -p h3-map-client`. `h3-map-view` is under a 100 % line and
  region coverage gate: every line you add there needs a test that runs it (no `#[cfg(not(test))]`
  tricks; a line that cannot run is a design smell). Wait for a long command in one call (a
  `timeout` up to 600000 ms), never poll.
- **Commit** each finding (or a small group) on the branch: `git -c user.name=Claude -c
  user.email=noreply@anthropic.com commit -m "map-client: E24 M5 T8 — F<n>: <what>"` with the two
  trailer lines `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` and `Claude-Session:
  https://claude.ai/code/session_01Jbx84kcYLRs2LbQHQNAxug`; then `git push`. Do not touch
  `/home/claude/review-tree` (another reviewer reads it).
- **Docs:** for each fix that changes behaviour add one short bullet under `### 5.40 M5's closure
  (M5 T8)` in `docs/epics/E24-design.md` (start it `**F<n>, R<k>-<j>:**`), and correct any doc
  comment, design line or runbook line your fix makes wrong. Nothing else in the docs: the runner
  writes the log, the review list and the HANDOFF.

## Report

Write `/home/claude/review-m5/F<n>.md`: a table `finding | outcome (fixed / kept / asked / left
for <lane>) | commit | test`, then the proposed questions and stubs, then anything the runner must
check by hand (the window under Xvfb, a capture). Answer with **only** that table and at most ten
lines after it.
