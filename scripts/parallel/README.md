# Many builders on one machine

Tools for a session in which one **lead** runs several **builder** sub-agents at once on one VM, an **integrator** joins
their packages and **reviewers** read them. Only on the user's word (`docs/08-work-process.md`, "Many builders on one
machine"). How the lead works: the skill `homm3-parallel-builders`. The briefs' templates are in `briefs/`.

**State (2026-12-30).** These are the scripts of E24's last run, made general. Tested: the queues, `play`, `bg`, `await`,
`gpush`, `gfetch`, `ci-run` (against a stand-in for `gh`), and `times.py` with a tiny cargo workspace in plain directories.
**Not run yet in this form:** `setup` past its directories, `w`, `newwt`, `rmwt`, `layer0`, `mklayer`, `newbase`,
`wine-setup`, `rec`. Try them with two worktrees and one `cargo check` in each before you start builders, then correct this
paragraph.

## Idea

- Every worktree is seen at **one path** (`/w/h`) in a mount namespace of its own: cargo's artifacts hold absolute paths, so
  one worktree's artifacts then count for another.
- `target/` and `clients/target/` are **overlays** over a stack of prebuilt, never changed **layers**. A builder compiles and
  stores only what differs from the newest layer's commit.
- The CPUs are the limit, so builds, Wine and client windows each have a **queue**, and tests, clippy and coverage run on
  GitHub.

## Start

```sh
scripts/parallel/setup origin/master        # from the main clone; PAR_ROOT=/home/claude/par by default
/home/claude/par/bin/await lead layer0      # 29 minutes on two free CPUs; again while it exits with 75
/home/claude/par/bin/bg lead wine /home/claude/par/bin/wine-setup      # if the original is recorded
/home/claude/par/bin/newwt int <lane>/<joined branch>
/home/claude/par/bin/newwt l1 <lane>/<package branch>
```

Before layer 0 is there the builders can read and write (`w` works, `cargo` refuses). Fill in the copies of the briefs in
`<root>/briefs/`. **After a VM restart** run `<root>/bin/setup` again: files, layers and worktrees stay, jobs are gone
(`status` names those that died). After a restart of the session's process alone nothing is needed.

## Commands (`<root>/bin/`)

| Command | What it does |
|---|---|
| `setup [start]` | prepares the machine, or prepares it again; from the clone it also installs newer scripts |
| `newwt <name> <branch> [start]`, `rmwt <name>` | a worktree over the newest layer; removes one (refuses with unpushed work) |
| `w <name> <command…>` | runs a command in the worktree at `/w/h`; without a command, a script from its input |
| `cargo`, `slot <command…>` | inside `w`: `cargo` waits for one of two build slots by itself; `slot` keeps one for several steps |
| `rec <command…>`, `play <command…>` | the original under Wine (two instances); a client window (one at a time) |
| `bg <name> <what> <command…>`, `await <name> <what> [s]` | a job that outlives the session's process; one wait for it |
| `gpush`, `gfetch [ref…]` | git's network operations, one at a time |
| `ci-run clients\|engine [--again]` | GitHub's full gates on the pushed head, with the failures' lines |
| `mklayer <name>` | the finished build of a clean, joined commit becomes the next layer (moved, not copied) |
| `newbase <name>` | lays a worktree over the newest layer; its own artifacts go |
| `status [seconds]` | the lead's look, after a wait: machine, layers, worktrees, queues, dead jobs |
| `layer0`, `wine-setup` | the first layer (what it holds: `layer0-builds`); the Wine instances |

Settings are in `<root>/config` (`par.sh` lists them), cargo's in `cargo-config.toml`.

**The queues.** First come, first served. The integrator's worktree (`int`) goes first, but never twice in a row while
another waits. While checks and long builds both wait, one slot runs each. A job that dies frees its place by itself.

## Traps

| Symptom | Cause | Rule |
|---|---|---|
| Everything compiles again | another path, profile or `CARGO_*` setting; a `cd` out of the overlay by an inherited `PWD` | build only through `w`; settings only in `cargo-config.toml` |
| `cargo` outside `w`: "Operation not permitted" | the worktree's own `target/` is empty and immutable on purpose | use `w`; never `chattr -i` it: it is the overlay's mount point |
| A test passes on code that is no longer there | file times: an artifact of an older layer counted as fresh | only `newwt` and `newbase` set times, from the layer's own record (`times.py`); no `touch` over a tree |
| Python runs an old module | its bytecode check knows time and size only | no bytecode is written inside `w`; do not switch that on |
| `newbase` or `mklayer` refuses: processes still run | they still see the build directories; often a left-over `Xvfb` or a waiting build | wait, or end them by pid; never unmount `<root>/ns/*` by hand (one overlay mounted twice corrupts it) |
| `w`: "layer … is missing" | a layer was deleted under a worktree | `newbase`; never delete a layer while a worktree lies on it |
| A job is gone after a restart | it was a child of the session's process | `bg`, not `&` |
| `ci-run` ends as `cancelled` | a newer run on the same branch cancels the older | one run per workflow and branch at a time |
| A build takes hours beside recordings and games | it ran at a lower priority than they did | builds are never niced below `rec` and `play`; both have limits of their own (`REC_LIMIT`, `PLAY_LIMIT`) |
| The disk fills | builders' own artifacts, old frames, scratch directories | `newbase` after a big join (it gave back 16 GB with ten builders); builders delete their scratch output, one family of frames at a time (a video recipe draws 2.4 GB); at 0 bytes everybody's jobs fail without saying why |
| `original-data/` differs everywhere | it is hard links to one copy | read only, for everyone |
| A timing looks wrong | hot crates are built with less optimisation here | never measure or benchmark with these builds |

## The soak

`h3-map-view soak <map> …` plays the client by itself for days of a game (`clients/capture/README.md`, "A game that plays itself"). Run it from the
first join on: one process, `nice -n 19`, outside `play` (it opens no window), many small maps for a week each, hot seats with a
turn's timer too. In E24's last run it found what no builder's game, no review and no CI had: fights never shown, heroes gone from
the map, turns that could not end.
