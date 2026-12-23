# The kit m6b: how it is built and checked (for the lead)

`README.md` beside this file is the user's sheet (it goes into the zip). This file is not for him.

## Two commands

From a worktree with nothing uncommitted, its env file sourced, once its Clients run is green:

    CARGO=/root/.cargo/bin/cargo nohup slot /home/claude/review-m6/m6b/build.sh <worktree> > /home/claude/logs/m6b-build.log 2>&1 &
    nohup winelock /home/claude/review-m6/m6b/check.sh <worktree> > /home/claude/logs/m6b-check.log 2>&1 &

`build.sh` builds `h3-map-view` and `h3-server` for Linux and Windows, writes the three maps and packs
`/home/claude/review-m6/m6b.zip`, whose size and sha256 it prints. `CARGO=` leaves out this VM's wrapper (two crates at
opt-level 1): the user gets the program at full optimisation. `check.sh` (about 12 minutes) unpacks that zip and plays every
part twice, with the Linux builds and with the `.cmd` files under Wine. **Send the zip only when every line begins with
`ok`**; the shots are in `/tmp/m6b-check/<part>/`: look at them once.

## The zip (`m6b/`)

| File | What |
|---|---|
| `README.md` | the sheet |
| `m6b-net.cmd` | parts 1 to 3: the kit's server, Red's window (`connect --upload maps\Red.h3m.gz`, Tan the computer's), then Blue's (`connect --game 1`) |
| `m6b-sounds.cmd`, `m6b-sounds-off.cmd` | parts 4 and 5: `play maps\sounds.h3m.gz --wait-for-sounds on`, and `off` |
| `m6b-start.cmd` | part 6: `play maps\start.h3m.gz --humans 0 --bonus artifact` |
| `h3-map-view.exe`, `m6b-server.exe` | the client; `h3-server` under a name of its own, which the `.cmd` ends it by |
| `server.toml` | 127.0.0.1:7984 only, seeds fixed, turns without a limit, no connection closed for being idle |
| `clients/`, `packs/`, `maps/`, `LICENSE`, `VERSION.txt` | the data at the same commit; the maps; the commit |

He starts nothing else. At his run it writes `out\` beside itself: `out\net\` (the server's log and journal, both windows'
reports, records and map sounds; the run before it kept once as `out\net-before\`), `out\waits-on.txt`, `out\waits-off.txt`,
`out\start.txt` with their records. A window's report is written as it ends: a black window closed by its X leaves none.
Red's map file is named `Red` because its window's title shows it.

## What proves each step

`part-net.window.txt` (1 to 3), `part-waits-on`, `part-waits-off` and `part-start` are the sheet's steps, played by
`dryrun.py` (`h3play.py`'s verbs, plus `say`, `hold`, `drag`; two windows side by side on one display, each line its window's).
Each ends in `expect` lines against the programs' reports, so a refused command or a window that did not open fails it.

Not provable here, so asked of the user: his display, his ears, the firewall, and what a first click inside the other
window does (by SDL's source for Windows it only brings the window forward; under Wine it acts at once: the sheet has him
click the title bar).

## Watch out

- The points in the part files are today's layout and `maps/*.toml`; the names on the sheet (Orrin, Rion, Mephala,
  Kingsbridge) come from those maps and the fixed seeds.
- The cover's fanfare begins with the box: a tester who reads it for six seconds sees no wait (the sheet says so).
- `check.sh` needs `openbox` (apt): without a window manager Wine put both windows in the middle again, one over the other.
- Xvfb without `-noreset` resets when a program leaves; the next one started at once then finds no display.
- Wine 9 aborts with `TMP`, `TEMP` or `TMPDIR` set (client TRAPS): `check.sh` unsets them. Its prefix is `/root/.wine-m6b`; its
  `D:` is a folder of links, so the originals cannot be written.
- When M8's T11 is built (the others' walks shown at one's turn's start), the sheet's "Known, and it will change" goes.
