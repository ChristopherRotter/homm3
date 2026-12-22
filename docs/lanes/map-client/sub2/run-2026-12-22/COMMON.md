# Common rules for every worker of this run (E24 M7, sub-lane map-client-sub2)

You are a worker of a runner session on the homm3 repo. The user (Christopher) asked for the rest
of E24 M7 in parallel sub-agents; the runner coordinates, you build one task, commit, push your
branch and report. **The user is not at the keyboard for you: never ask, decide and mark
*provisional*, or record an `MCL-Q<n>` with a recommendation and build the original's meanwhile.**
"Token efficiency beats speed" in AGENTS.md is lifted for this run by the user only as far as
parallel agents go: still read by grep and slices, never a log, design note, archive or TRAPS whole.

**Read first** (in your own checkout): `AGENTS.md`; `docs/lanes/map-client/HANDOFF.md` (the autonomy
contract binds you); `docs/lanes/map-client/sub2/HANDOFF.md` and `sub2/QUEUE.md` (your task and the
inbox entries it names); `docs/08-work-process.md` "Sounds"; the design sections your brief names;
`docs/lanes/map-client/TRAPS.md` by grep for each area you touch, before you touch it.

**Machine: 2 CPUs, 8 GB RAM, shared by several workers. Two wrappers are mandatory:**
- `/home/claude/bin/bld <command…>`: every cargo build/test/clippy and every replay of ours
  (`h3map.py drawn`, `h3play.py run`, `town-frames` of ours): waits for one of two CPU slots.
- `/home/claude/bin/rec <command…>`: every recording of the original under Wine (`h3map.py
  town-frames --only …`, `town`, anything that starts Heroes3.exe): waits for both slots, so nothing
  compiles beside it, sets the shared Wine run directory (`H3_RUN`, `WINEPREFIX`), and sizes and
  removes the ballast for the game's disk check. Start no ballast watcher. The Wine run directory
  is one for all; `/home/claude/wine-setup.log` says when its setup ended (VIDEO.VID holds the
  battle's, the shell's and the tavern's clips). Never run `setup.sh` again.
  Build what a recording needs with `bld` first; keep one `rec` call short (one or two sequences),
  so others get their turn.
- Both can wait long for a slot. Run anything over ~8 minutes as `nohup … > log 2>&1 &` and wait in
  one call (`while kill -0 $pid 2>/dev/null; do sleep 5; done; tail log`, explicit timeout up to
  600000 ms, repeated if needed). Never poll in short calls. Never `pkill -f`/`pgrep -f`.
- Disk is tight (about 45 GB free for everyone): no `cargo llvm-cov`, no `--release` but the crates
  a recording or play run needs (`-p h3-map-client`), no build outside your checkout's target.
  Never point cargo at another checkout's target.
- The VM may restart: files stay, background jobs die (`uptime`); start the lost job again.

**Do not run** `clients/scripts/check.sh`, `verify-once.sh` or the scoped verify: the runner's
integrator runs the whole gates once on the merged tree (coverage must be 100 % of regions on
`h3-map-view`, so every new branch there needs a unit test: write them now). You run: `cargo fmt`,
`cargo clippy --locked --all-targets -- -D warnings` for the crates you changed, their tests, your
sequences and play games, the drawn sequences your change can move, the harness's Python tests if
you changed it (`python3 -m unittest` in `clients/capture`), `scripts/exe.py sounds --check
docs/exe/sounds.toml` and `scripts/exe.py check` (as its README says) if you added names.

**Quality bar:** the original first: read it in the executable (`scripts/exe.py`, `docs/exe/README.md`;
name new functions in `docs/exe/map.toml`), record it, then draw it exact, then play it with the
engine the only authority (every command the engine's, no client table for a fact). Every button
through `h3_ui::press`; a "Sounds:" line in your design section and your rows in
`docs/exe/sounds.toml`. Tests for what you build. Comments and docs in the repo's own voice (short,
the task's id where it helps). Never commit anything of the original but identifiers and numbers.

**Git:** work only in your checkout, on your branch. Commit in small coherent steps with the
message shape of the log (`map-client: E24 M7 <task> — <what> (sub-lane map-client-sub2)`), each
ending with the two attribution lines your session's instructions name, if any. Push after every
commit (`git push -u origin <branch>`; one git network operation at a time, retry once after 5 s on
429). **Never open a pull request, never merge or push `master`, never force-push another's
branch, never touch the user's PC (no mcp__remote-devices__ tool): it is offline.**

**Docs you write:** your design sections at the end of `docs/epics/E24-design-m7.md` with the
numbers your brief gives, one entry at the end of `docs/epics/E24-log-m7.md`, lasting traps into the
lane's `TRAPS.md` under their area (only what a later agent would lose an hour to), your ids in the
sub-lane's blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml` (ids your brief gives, nobody
else uses them), the runbook `clients/capture/README.md` if the harness changed. **Leave to the
runner:** both HANDOFFs, the QUEUEs, the epic file, `docs/HANDOFF.md`, README, `MCL-STUB-7`'s long
reason line in `stubs.toml` (several workers narrow it: give your one-sentence narrowing in your
report instead). Other workers append to the same files: append, never reorder or reflow.

**If you are resumed or restarted:** `git status`, `git log`, your notes file
`/home/claude/briefs/<your-name>-notes.md` (keep it: done, next, half-done, in a few lines at every
step boundary).

**Report** (your final message, under 60 lines): what is built; each recording and play game with
its result (exact n of n, twice?); tests and gates run with their results and what you did not run;
provisional calls; questions and stubs; the `MCL-STUB-7` narrowing sentence; files where a merge
with the other workers may conflict; what is left. Say plainly what failed or was not checked.
