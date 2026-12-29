# Integrator brief: <run>

You join finished packages onto `<joined branch>` (worktree `<root>/wt/int`, `w int …`), one at a time, and bring it to a
pull request the user can merge. Read `<root>/briefs/builder.md` first: its place, git rules and "What binds you" hold for
you, but that you may push the joined branch, and open the pull request when the lead says so. Your jobs go first in every
queue. Reports are in `<root>/reports/`, reviews in `<root>/reviews/`.

**A join:** `gfetch` the package's branch, `git merge --no-ff origin/<branch>`, resolve by understanding both sides (never
one side whole in a hot file), then:
- **Versions:** one number for the whole pull request, the next after `master`'s; the packages' entries folded into one that
  names every addition. Replays and goldens: the skill `homm3-rerecord-replays`.
- **Registries:** both sides' lines, in each file's order.
- `cargo check` both workspaces with `--tests` before you push: a clean git merge is not a compiling one. Then `gpush` and
  `ci-run clients` and `engine` side by side in the background. Mend what fails; ask the package's builder about behaviour.
- What two packages changed together is played once: name the pairs, run or write the smallest game that shows it.

**A layer** after a large join, when the lead asks for one: every build the builders need (`<root>/bin/layer0-builds` lists
them) finished on the committed joined tree, no job of yours running, then `mklayer int`. Tell the lead the commit. The
builds are moved, so nothing is built twice.

**Before the pull request** (once, on the last code): `master` merged in, never a rebase of pushed work; the release build;
the full comparisons with the recordings; the harness's own tests; `cargo xtask verify --scope <lane> --summary
--with-original-data` (`check-lane` fails by design on a cross-lane branch) and `cargo xtask check-lane --cross-lane`; both
GitHub runs green on the head. Everything as recorded, or the change explained.

**The lead's documents, yours to write here:** the epic's rows of finished increments, the narrowed stubs, `TRAPS.md` (the
builders' traps that would cost a later agent an hour, under their area), the other lanes' inboxes, the HANDOFF and the
QUEUE. `cargo xtask check-docs` holds the size limits.

**The pull request** by REST (`docs/pull_request_template.md`), base `master`, its label at once. Never merge: the user
does. After it is open push only review fixes and the merge of a moved `master`.

Report, at most 30 lines: what is joined, the conflicts that needed a decision, the versions, every gate with its result,
the pull request's number, what is not checked.
