# The kit m6a: how it is built and checked (for the lead)

`README.md` beside this file is the user's sheet (it goes into the zip). This file is not for him.

## The final build: one command

From a worktree at `map-client/e24-m6-closure` (every window, every fix, T7's game) **once its Clients run
is green**, after its env file is sourced:

    CARGO=/root/.cargo/bin/cargo nohup slot /home/claude/review-m6/m6a/build.sh <worktree> > /home/claude/logs/m6a-build.log 2>&1 &

It builds `h3-map-view` for Windows (`cargo build --release -p h3-map-client --target
x86_64-pc-windows-gnu`) and for Linux (the same without `--target`), refuses a Windows program that needs
a DLL Windows has not, writes the two maps, and packs `<worktree>/clients/out/win/m6a-kit.zip`
(gitignored, about 22 MB). `CARGO=` leaves out this VM's wrapper, which builds the two biggest crates at
opt-level 1: the user judges smoothness, so the Windows program should be the one a release has. Without
it the build is quicker and the pictures are the same. The tree must be committed: the kit's data is
`git archive HEAD`'s.

Then, one call, about 15 minutes (it plays the kit; nothing else may use the display lock):

    nohup winelock /home/claude/review-m6/m6a/check.sh <worktree> > /home/claude/logs/m6a-check.log 2>&1 &

**Send the zip only when it prints seven `ok` lines** (`linux-red`, `-blue`, `-timer`, `wine-red`,
`-blue`, `-timer`, the installation untouched). The shots are in `/tmp/m6a-check/<part>/`: look at them once.

## The zip (`m6a/`)

| File | What |
|---|---|
| `README.md` | the sheet, with a "Result" line per part |
| `m6a.cmd` | parts 1 to 5: `play maps\m6a.h3m.gz --seed 0`, Red and Blue human |
| `m6a-timer.cmd` | part 6: `play maps\m6a-timer.h3m.gz --seed 0 --humans 0 --duration 0` (a minute a turn) |
| `h3-map-view.exe` | the program; Windows' own DLLs only |
| `clients/` (`assets`, `layouts`, `map`, `text`), `packs/` | its data at the same commit: never the user's checkout's (map-client TRAPS, "A hand-test kit carries its own packs") |
| `maps/` | `windows-game.toml` (T7) and `turn-ends.toml` (T8), written by the build's own Linux program |
| `LICENSE`, `VERSION.txt` | the licence; the commit |

At his run it writes beside itself `m6a.txt` (play's report, appended) and `out\`: both humans' records,
the replay, and the map's sounds with their times (`m6a-sounds.txt.<view>`; the windows' own samples,
the buttons, the level-up and the view of the world are not in it). The `.cmd` files pass `--install`
alone from his machine, look for `Data\H3bitmap.lod` there first, and take another folder as argument.

## What proves each precondition

`part-red.window.txt` (parts 1 to 3), `part-blue.window.txt` (4 and 5) and `part-timer.window.txt` (6) are
the sheet's steps, played by `dryrun.py`: `h3play.py`'s verbs, plus `hold` (a key kept down with the
auto-repeat on) and `drag`. Play runs as the `.cmd` starts it, attended, with no `--check`. Each file ends
in `expect` lines, so a refused command or a window that did not open fails it.

| Part | The sheet asks for | Proved by |
|---|---|---|
| 1 | the necklace carried, the Hat's other part worn, a SoD map (the question) | `part-red`; T7's `windows_game` test |
| 1 | the Pikeman steps; the held box over his window | T8's `hosted::a_creature_dialog_over_a_window_steps_…`; T6h's `hero-screen.window.txt` |
| 1 | a left click ends a held box | `hosted::a_held_popup_hides_the_cursor_until_…` |
| 2 | Yog reaches the Altar on day 1; a neutral class (both screens); the axe worth a level | `part-red`; `windows-game.window.txt` |
| 2 | Escape is Done (MCL-Q237 (b)) | `part-red`; T6f's `altar.window.txt` |
| 3 | Orrin reaches Yog on the Altar the same day, his bow place free; Yog may be dismissed | `part-red` |
| 4 | Luna has the book, 100 points, View Air, Town Portal at Advanced (the list), two towns; movement left after the landing | `part-blue` |
| 4 | Escape held three seconds quits nothing | `part-blue` (`hold Escape 3`) |
| 5 | Astral reaches both buildings in one day; 20 000 gold for skill and hero | `part-blue` |
| 5 | the film: `Data\Video.vid` of his installation (the `.cmd` says so if it is missing) | `part-blue`, the staged `tavern-videos.vid` in its place |
| 6 | the windows close at the minute, nothing traded, the helmet back, the box goes by itself | `part-timer`; T8's `turn-ends.window.txt` |
| all | the `.cmd` files, a folder with a space, a path outside any checkout, the installation only read | `check.sh`'s Wine half |

Not provable here, so asked of the user: the real display and pointer, real sound, the feel.

## The kit as built (2026-12-22, 16:38)

`/home/claude/wt/f1/clients/out/win/m6a-kit.zip` (23 MB), from **b07b865bc** of `map-client/e24-m6-closure`
(Clients run 51093187641 green), the Windows program at full optimisation. `check.sh` on that zip: **seven
`ok` lines**, Linux and the Windows program under Wine 9 by the kit's own `.cmd` files (`part-red` 14 of 14
expected lines, `part-blue` 14 of 14, `part-timer` 9 of 9), the installation's folder unchanged. The shots of
the Windows program were looked at against the sheet. Wine's sound was SDL's dummy driver: what is heard is
the user's to say. **The branch has moved since:** b361b22b0 and b7b2f0a6f change games' `.txt` and
docs alone, but 0c59ac290 merges `master` (M7's R6, E22) with code of the client and the engine; its CI
was still running at 17:00. The kit opens no town, so it stands as a test of M6; to send the program that
is merged, run both commands again on that head once it is green. A later change under `clients/crates`, `clients/map/assets` or `layouts`, `packs` or `crates` needs both
commands again.

## Played before the merge (2026-12-22)

Kept for its control. No build held everything yet, so each part ran on the build that had it:

- **The Windows cross-build** from the detached head 513bdf62c (T8; `-p h3-client -p h3-map-client`, the
  wrapper's opt-level 1): built, 53 min on the shared VM with the wait for a slot; `build.sh`'s own
  command finds it up to date. Its imports are Windows' own.
- **That head's trial zip through `check.sh`**, the Windows program under Wine 9 by the kit's `.cmd`
  files and the Linux build of T8 (f2's, from just before that head): on both, `part-timer` passes (9 of 9
  expected lines) and `part-blue` without View Air (11 of 11: that branch has a notice there). `part-red`
  fails at the Altar on both, as it must there (T6f's window is not in that branch).
- **T7's Linux build** (b6df62894): parts 1 to 3 whole but for Escape at the Altar (built after it; Enter
  used), parts 4 and 5 whole with View Air, Escape tapped.
- **The control:** T7's build, without T8's fix R7-2, ends play at `hold Escape 3`; T8's plays on.
- The shots were looked at; the sheet's words are taken from them.

## Watch out

- `windows-game.window.txt` on the closing branch (1cba99ba5) has a stray first line in its `expect` block,
  "expect ` below made `expect `." (its old comment, caught by the replacement): its game fails until
  that line goes. The kit does not use the file.
- `part-red` and `part-blue` point at places of today's layout; a changed one shows as an `expect` missed.
- A change of `windows-game.toml` or of the seed's heroes changes names on the sheet (Orrin, Yog, Luna,
  Astral, Lowmere).
- Wine 9 aborts with `TMP`, `TEMP` or `TMPDIR` set (client TRAPS): `check.sh` unsets them. Its prefix is
  `/root/.wine-m6a`; its `D:` is a folder of links, so the originals cannot be written.
- `H3_KIT_GAMES=<dir>` takes the two maps' `.toml` from elsewhere (used here before T7's merge).
