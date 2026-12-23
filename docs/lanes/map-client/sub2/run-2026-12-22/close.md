# Worker "close": E24 M7's closure

The user's hand test of the last kit `m7d` passed on 2026-12-23 (all six parts "ok", nothing to fix; his notes:
`/home/claude/briefs/hand/m7d-notes-filled.txt`; his "+530 gold" for the 20 Pikemen's sale was settled: the
kit's own run on the same map goes from 12 990 to 13 530, +540, the total's end read). His five answers
(MCL-Q301, Q330, Q331, Q334, Q335) are built and recorded on `map-client/e24-m7-answers`. **M7 closes now.**
Docs only. Checkout `/home/claude/homm3`; continue on `map-client/e24-m7-answers` (one pull request for the answers and
the closure), and make the shared part on its own branch `shared/e24-m7-close` from `origin/master` in a git
worktree `/home/claude/wt-shared`.

Read: AGENTS.md's end-of-session checklist; `docs/08-work-process.md` "Sub-lanes" (its end), "Keeping the
start-of-session reading small"; how M6's or an earlier milestone was closed (`git log --oneline -- docs/epics/
E24-archive.md`; look at the last closing commit's shape and follow it; M6 may have closed or be closing in
#1820 or later: do not collide with its text).

On `map-client/e24-m7-answers`:
1. The epic `docs/epics/E24-map-client.md`: M7's section (scope, decisions, tasks) and its review list verbatim to
   `docs/epics/E24-archive.md`, one line left in the epic in the closed milestones' style (closed 2026-12-23, the
   kit `m7d`, what it is). Entries of the review list that still ask for the user's word: list them in your
   report with one plain sentence each, and mark in the archive that they stand as built until he says so.
2. The log's closing entry ("M7 closed": the hand test, the numbers: sequences drawn exact, play games,
   questions answered, the stubs left).
3. The sub-lane's end, as "Sub-lanes" says: `docs/lanes/map-client/sub2/` goes (its HANDOFF.md, QUEUE.md; its
   archive where the process puts it, else into the lane's `QUEUE-ARCHIVE.md` or kept as the rule says);
   what is still open goes to the lane's `QUEUE.md`: the open stubs (`MCL-STUB-212`, `-216`, `-219`, `-220`), the open
   question MCL-Q310's rest if any, the inbox's live entries; the lane's `HANDOFF.md` drops the sub-lane and its
   id ranges (retired); every doc and code comment that points into `sub2/` follows (`git grep 'sub2/'`).
   Lasting facts of sub2's HANDOFF a later agent needs (the kits' recipe, the play games list) go where the
   rule puts them (TRAPS, the runbook), not lost.
On `shared/e24-m7-close`: `README.md`'s E24 row (progress bar, n/m closed, state note, date), `docs/HANDOFF.md`'s and
   `docs/08-work-process.md`'s mentions of the sub-lane or of M7 as open, `docs/BACKLOG.md` if it names M7. If #1820 or
   another branch closes M6 at the same time, take the numbers from `master` as it stands and say so.
Gates: `check-docs`, `check-stubs`, `check-lane` (each branch its own way), nothing else unless a code comment changed
(then fmt and `cargo check` of that crate). Merge `origin/master` into the first branch before the last push if it
moved. Push both branches, open no pull request. Notes in `/home/claude/briefs/close-notes.md`. Report under 25
lines: what moved where, the entries for the user's word, the README's numbers, anything contradictory.

Added from the answers' worker: the lane's exceptions `MCL-QUIRK-200` to `-202` stand in
`docs/lanes/map-client/QUIRKS.md`, because `lanes.toml` gives the lane no path under `docs/rules/`. On
`shared/e24-m7-close` move them where the ledger rule wants them (`docs/rules/quirks-ledger.md` or a lane ledger
beside the other lanes', with `lanes.toml`'s path if the others have one), and on the first branch drop the
file and turn its links, **only if** the two branches can merge in either order without a dangling link
(`check-docs` tells); else leave the file and say what is needed. The kit `m7d` predates the Vortex's fix:
one clause in the closing entry.
