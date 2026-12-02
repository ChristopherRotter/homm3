# E24 M5 review — the common brief (every reviewer reads this first)

You are a fresh reviewer of one area of E24 M5 ("hot seat on the adventure map"), the adventure
map client of a Heroes of Might and Magic III project. The repo is at `/home/claude/homm3`
(branch `map-client/e24-m5-t8`, `master` at 78c2117). M5's work is the diff
`git diff 30a105c2 HEAD -- clients/` (30a105c2 is M5 T0, docs only; `git log --oneline
30a105c2..HEAD -- clients/crates/h3-map-view clients/crates/h3-map-client` lists its commits).
The client workspace is `clients/` (its own Cargo workspace): `clients/crates/h3-map-view` (the
pure library: no I/O, no clock, no globals) and `clients/crates/h3-map-client` (its adapters: the
window, the painter `paint.rs`, the sound, the battles' hosting, the hot seat `hot_seat.rs`, play
`play.rs`, the script `script.rs`; the binary `h3-map-view`). The battle client is
`clients/crates/h3-battle-client` (the client lane's, reached through it). The capture harness that
records the original game under Wine is `clients/capture/` (Python and C). Data: `clients/map/`.

## What M5 is

A whole game played on one machine by its human players in turn: the engine's game hosted
in-process by `h3-protocol`'s game session, each human seeing its own view, every command the
engine's to judge; the hand-over between humans, the turn's clock and the battles as the
original's. The milestone's scope, decisions and exit: `docs/epics/E24-map-client.md`, "### M5"
(about 110 lines), and **M5's review list** under "## Review lists" (the agent's provisional
choices, already listed for the user). Two rules of the user bind every task: **the engine and
the server are the only authority** (in play no rules table of the client's and no map text read
from the file; a fact the view lacks is an `MCL-Q<n>`; the map's pictures still from the file),
and **the shell on top** (`h3-map-client` this lane's adapters library). The lane's rules: the
"Autonomy contract" in `docs/lanes/map-client/HANDOFF.md`. Traps: `docs/lanes/map-client/TRAPS.md`
(grep your area). Stubs: `docs/stubs.toml` (grep `MCL-STUB`). Open questions:
`docs/OPEN-QUESTIONS.md` (grep `MCL-Q`).

## Reading discipline (strict: your budget is about half a context)

- Never read a log, design note or big source file whole. `docs/epics/E24-log.md`,
  `docs/epics/E24-design.md` (§5.22 to §5.39 are M5's) and `src/timeline.rs` (300 KB) are read by
  heading or by grep: `grep -n '^### M5 T4a' docs/epics/E24-log.md`, `grep -n '^### 5.26 '
  docs/epics/E24-design.md`, `grep -n 'fn \|^impl\|^pub' src/timeline.rs`, then a `sed -n a,bp`
  slice.
- Read the code for your area, its tests' names (not every test body), the design's section for
  the intent, and M5's review-list items for your area (already known to the user: report one
  only if the code does not do what it says, or it hides a real problem).
- **Do not build, run tests, or edit anything in the repo.** The CPUs are busy with builds.
  Reading and `grep`/`sed`/`git grep`/`git log`/`git show` only. The only file you write is your
  findings file.

## What to look for (in order of value)

1. **Bugs**: behaviour that differs from the design note or the original as recorded; a panic,
   `unwrap`, index or overflow reachable from an input (a player's click or key, the engine's
   messages, a record, a script, a map); a wrong state carried between turns, seats or views; an
   off-by-one in a timeline; a command the client sends that the engine refuses where a player
   could not cause it, or a refusal swallowed.
2. **Contract breaks**: the library doing I/O, a clock or globals; in play, a game fact computed
   in the client or read from a rules table or the map file's text instead of the engine's view
   and events (the facts audit of T4c, design §5.30); the original's text (sentences, flavour)
   committed (ADR-0009: identifiers and numbers only); a change to another lane's paths without
   a note in its inbox.
3. **Risks**: an assumption that holds only for the tested map or the scripted game and fails
   on another shipped map, three or more humans, a computer colour between humans, a timed turn,
   a battle mid-turn; an error swallowed; a provisional choice that is not on the review list.
4. **Tests**: M5 behaviour no test pins; a test that cannot fail.
5. **Docs**: a doc comment, the design note or the runbook (`clients/capture/README.md`) saying
   something the code no longer does.
6. **Simplifications** worth doing (dead code, duplicated logic). Nits last, few.

Do not report style preferences, naming, or anything already on M5's review list unless it is
wrong.

## Output

Write `/home/claude/review-m5/R<n>.md`:

```
# R<n> — <area>
Read: <files and functions, briefly>
## Findings
### R<n>-<k> [bug|contract|risk|test|doc|simplify|nit] <one-line title>
Where: <path>:<line> (function). What: ... Evidence: <the lines, the design's words>.
Suggested fix: ... Effort: S|M|L.
```

Be concrete: a finding without a file and line, or without the evidence, is not useful. Verify
each bug claim against the code (follow the callers) before writing it; mark "unsure" where you
could not. Then answer with **only** a table: `id | kind | effort | one line`, and one line on
what you did not get to read.
