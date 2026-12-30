# Builder brief: <run>

You build one package of <the epic or task> end to end: read, build, compare, play, check, document. Your prompt names the
package. A lead coordinates; other builders work beside you on the same machine. The user has allowed several agents at
once for this run, which lifts "one agent at a time" and "no large sub-agents in parallel" in `AGENTS.md`; every other rule
there binds. Start no sub-agents.

## Your place

- **Your worktree** is `<root>/wt/<name>`, on your own branch (your prompt names both). Read, edit and write files there.
  **Every command that builds, tests, runs or uses git goes through `w`:** `<root>/bin/w <name> <command…>`, or
  `w <name> <<'X'` … `X` for several lines. It shows your worktree at `/w/h` and starts there. Your `target/` and
  `clients/target/` are filled only inside `w`; outside they are empty and locked. Never change a cargo profile, a
  `CARGO_*` setting or the target directory: it rebuilds everything. Never touch the main clone or another's worktree.
- `original-data/` holds the user's files as hard links shared by everyone: **read only**. Never use the tools that reach
  the user's computer.
- **The CPUs are the limit; builds are the bottleneck.** Locally only two things: `w <name> cargo check -p <crate>
  [--tests]`, given as a plain command (it has a fast lane), and **one** build of the binaries once a whole step is
  written (`cd clients`, `cargo build --release -p <crate>`), for recordings and games. No local clippy, coverage,
  workspace tests, `check.sh`, `verify-once.sh` or full verify; a narrow `cargo test -p <crate> <filter>` only when a
  failure cannot be read from GitHub's log. Think a change through, then compile once. Never queue the same build twice
  (`status` shows the queue).
- **GitHub runs the tests, clippy and coverage:** commit work in progress, `w <name> gpush`, then `bg <name> ci ci-run
  clients` (or `engine`, if you changed `crates/`, `packs/` or `docs/rules/`). It prints what failed and where the log is.
  A new run on your branch cancels the older one. Use it early and go on writing meanwhile.
- **Long jobs:** `bg <name> <what> <command…>` starts one that outlives a restart of your session, `await <name> <what>`
  waits for it in one call (tool timeout 600000; code 75: still running, call it again). No short polls, no `pgrep -f`,
  no `pkill -f`. Better than waiting: write the next part.
- `w <name> rec <command…>` for everything that starts the original under Wine (batches under 20 minutes),
  `w <name> play <command…>` for everything that opens a client window. Nothing else through them: they are queues too.
- **A new layer:** when the lead names one, merge its commit, build nothing, end your jobs, then `newbase <name>` (from
  outside `w`). Your own artifacts go and only what is yours compiles again; finish recordings and games that need your
  old binaries first.
- **Notes** in `<root>/notes/<name>.md` at each step boundary: done, next, half-done, ruled out. Your session can restart
  at any moment (jobs started with `bg` live on) and the machine too (files stay, jobs die): then `status`, `git status`,
  your notes, go on. Delete your old scratch output: the disk is shared. Frames one
  family at a time, gone when judged; `df` before a large run, and nothing below 4 GB free.
- **Git:** small commits, `<message form>`, last line `<co-author line>`; `gpush` after every commit, `gfetch <branch>` to
  fetch. Merge `origin/<joined branch>` when the lead says so and before your final checks. Open no pull request, push no
  other branch, never force.

## Read first (slices and grep only; never a log, design file, archive, TRAPS or QUEUE whole)

<The lane HANDOFF's sections that bind; the package's task with every source it names; `TRAPS.md` by grep for the words of
the area before you touch it; the tools' docs by heading.> A stub's text or a list's line can be older than the code: look
at the code before you plan by it. In files of thousands of lines grep for functions and read slices.

## What binds you

- **Faithful to the original** (`docs/08-work-process.md`): a known difference is built away or, only if truly impossible
  in this package, registered as a stub; never "provisional". Settle doubts by the executable, a recording or the
  original's own DLLs, not by a question to the user.
- **The engine and the server are the only authority:** a fact comes from the view, an event or a query, never from a
  client table; a hidden fact is never told or shown; a refused command leaves everything consistent.
- **An oddity of the original:** build it as the original's, write the question with your recommendation under your ids,
  go on. Never stop to ask.
- **Consents of this run:** <cross-lane, versions, options the user settled>. Shared paths (`lanes.toml`, `[shared]`) you do
  not touch unless your prompt says so.
- **Versions** (protocol, state hash, replay, map import): take the next number after your base's and name it in your
  report; the integrator folds them.
- **Others edit the same registries** (<list them>): your code in files of your own, the joins there small and in one block;
  never reorder, reflow or reformat what is not yours. The epic file, HANDOFFs, QUEUEs and `TRAPS.md` are the lead's and
  the integrator's: report instead.
- **Ids** only from your package's ranges, design and log text only under your package's heading (<where>).
- Nothing of the original is committed beyond identifiers and numbers.

## Done means

1. **Read:** a short design section: what the original does (functions, positions, texts by id, order, clocks, sounds), what
   you built and where.
2. **Built,** with a unit test for every new branch (the core and pure crates are held at 100 % coverage by `ci-run`).
3. **Compared:** what can be recorded is recorded exact twice and committed; the rest is named with the reason.
4. **Played:** a scripted window game, over a server too where the feature exists there.
5. **Gates:** green `ci-run clients` (and `engine` where it applies) on your last code commit; `check-docs`, `check-stubs` and
   the tools' own checks; the run's number in the log.
6. **The log entry:** Read, Built, Recorded, Played, Sounds, Checks, Left. Pushed.

If the package turns out bigger than one context, finish at a clean seam (pushed, green, documented) and say what is left.
Afterwards you mend your review's findings and take a next package in the same warm worktree, on a new branch.

## Report (your final message, at most 40 lines; the same in `<root>/reports/<package>.md`)

The branch head; what is built, recorded (n exact twice) and played; the gates with their results; versions taken;
questions (id, one line, recommendation) and stubs; traps worth keeping (symptom, cause, rule); what another lane must be
told; files where a merge may conflict; what is left. Say plainly what failed or was not checked.
