# Map client lane — standing traps

Moved out of the lane's HANDOFF on 2026-10-24 so that session start stays short; verbatim, grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc it belongs to, a `shared/` change).

- **The gate and `h3map.py`** need the four LODs and the shipped maps (the harness also the runbook's DLLs and sound archives, then `clients/capture/setup.sh`): `sandbox-setup.sh` copies only the bitmap LODs, so `cp -rn` the staged `original-data/.` into the clone (untar `maps.tar` into `install/`, `extracted.tar` beside it). Since M2 T5 the gate and the window's sound need `Data/Heroes3.snd`, `H3ab_ahd.snd` and the nine terrain tracks of `install/MP3/` (`DIRT.MP3` … `Underground.mp3`: stage them too; the gate reports a missing one).
- **The game's own disk check** (E24 M4 T1a; the client lane's trap too): the original reads the free space in signed 32 bits (observed; `free_disk_space` 0x50C7A0 not read) and ends the game below 5 MiB (`main_menu_proc`'s floor of 5 242 880 bytes, read), so the disk's free bytes modulo 4 GiB must lie from 5 MiB up to 2 GiB: outside, every run stops at the main menu. Since E24 M4 T6 (R6-6) `Game.start` checks it first (`h3drive.disk_check_fault`: `os.statvfs` of the run directory, as `df -B1` gives it) and fails before the game starts, naming a ballast's size that brings the free bytes to 1 GiB (`fallocate -l <n> <file>`, outside the run directory); `H3_NO_DISK_CHECK=1` leaves the check out. Free space changes with every build (another session's too): size the ballast again before a long run, and before **each** recording, not once a batch, while others write to the disk (E24 M6 T6e). A run takes the check at each autosave too (a hot seat's End Turn, M5 T5): a build during a recording (cargo's own clean-up freed 5 GB once) breaks it mid-run, so keep a watcher sizing the ballast every few seconds (free bytes modulo 4 GiB back to 1 GiB: `fallocate` to grow, `truncate` to shrink) while recording and building at once.
- **A build beside a recording slows its staging past the harness's waits** (E24 M7 T6c2): a `cargo` build at the same time made `frames`' staging of `seat-town-many` fail on the status bar's hint (`TimeoutError: the status bar's hint as before the look`); alone it ran. Record with nothing else compiling (the recordings themselves keep the frozen clock: only the staging's real-time waits break). Since E24 M6 T9 the staging's look waits after each pointer's move until the hint has changed, so a busy VM no longer loses one; the rest of the rule stands.
- **A recording with the sound on shows what a silent one hides** (E24 M6 T9, design-m6 §6.58): the harness
  has no driver by default, so a `wait_for_sample` 0x59A4C0 ends at once and what stands during it (the
  cursor's type, the old spell points, a boat already sunk) is never seen. Where a function read calls it,
  record a second sequence with `sound = true`.
- **A window that moves nothing in the engine until it is left asks for its arrangement** (E24 M6 T9, design-m6 §6.64):
  the original takes an artifact off its hero as it is picked up, so whatever opens over such a window (the spell book
  over the Altar) reads the hero as the window has it. Ask the host with the places held elsewhere (`Stage::moved`,
  `GameQuery::Book`'s `moved`), never the engine's hero alone.
- **Before a client holds moves back to send them later, try the hardest case on paper** (E24 M6 T9, MCL-Q264): the
  engine's artifact moves are swaps of two places; an exchange among three with no free place cannot be made of them,
  and over a server a turn's time can end between two commands. What must be whole is one command.
- **A recording reads the working tree's tables with the release build** (E24 M7 T6c3a): `frames`' check at 0 runs the release `h3-map-view render` over `map/assets/*.toml`; a table changed for code not yet built (a new key of `[map.finds]`) fails it after the whole run (`unknown field`). The original's frames, states and live part are kept: `frames --reuse --only <id>` compares again once built; record before editing the tables, or build first. Merging `master` during a batch does the same (E24 M6 T6e): the old binary fails on `adventure.toml`'s new keys; merge between batches, then build. Right after any merge too (E24 M6 T6f): the old release binary refuses the merged layouts and packs; build before the first `--drawn`.
- **"Check it in the original" is the last resort** (the user, 2026-12-22: "Only include things that absolutely cannot be settled any other way"): before a question goes to him so, try the code (`scripts/exe.py`), a run under Wine (the harness; a staged battle too), and the real DLL run alone (`mssprobe`, `binkprobe`, `smackprobe`); what is left goes onto one map for him, not one kit a question. **What the user sees or hears in "the original" is the game with plain HD** (he confirmed it, 2026-12-22: Windows 10 has no 16-bit colour mode, so the bare game does not open in a window). Where it speaks against the code or a Wine recording, the code and the recording are the original's, and HD's behaviour is E29's (MCL-Q78's music from its start, MCL-Q89's cover without a wait).
- **A box over a hand-over's cover shows the lists under it** (E24 M7 T6c3a, design-m7 §7.47): after the cover's wait the original has both lists drawn but not shown; a box's place and shadow show them, exactly within its rectangle. A wide box over a cover (the town events' buildings') needs `Covered::shown`; a centred one up to 400 wide reaches no list (its shadow ends left of x 609).
- **A computer player's turn out of sight takes no virtual time** (E24 M4 T1a, design §5.1): on the harness's frozen clock everything from End Turn's command to the next day's start falls in that millisecond, so a recording never shows the status window's kind 5 there; a turn's facts come from the live part's `[[turn]]`, read in that millisecond. **But a start that opens boxes before its redraw** (a map's timed event or a town event in a single game, E24 M7 T6c3b, design-m7 §7.48) shows them over the computer's screen (kind 5 of the last computer, its buttons disabled, the lists with the old day's points, but the minimap and the day's resource bar), and its `[[turn]]` is read under the first box: another colour's window, nothing selected, the resources with that box's already added. `turn::before_start`, `started` and `before` read it; a visit's box in it is `message_box`'s (`message::told`), not `message_box_pictures`'.
- **A computer player's turn needs a `seed`** (E24 M4 T1b1, design §5.2): the game seeds its generator once, from the running clock, so without a sequence's `seed` no two runs walk alike. A computer with a Tavern in its town hires a hero and may walk it into sight (a hero the live part at 0 does not hold): the `ai-*` situations give Blue no town. An unseen step takes no time, so speed 4 and Blackout Computer show nothing of the turn either. A
  computer's `[[turn]]` table holds the computer's `kingdom` (its selected hero, points and kind
  5's `value`, T1b2), while the panels (the lists, the quest log, the resource bar) stay the
  viewer's through its turn (design §5.2, "The computer's screen").
- **A situation without a town of Red's warns** (E24 M4 T2a1, design §5.3): with heroes and no
  town the scenario's test (at End Turn, and after an event's visit, a battle and the other
  callers of `scenario_condition_met`) opens GENRLTXT 7's box, and every later turn's start the
  days left's (ArrayTxt 128): a sequence that is not about them gives Red a town out of the way
  (the `seq-find-*` situations). Play tells it too since E24 M8 T8b, by the engine's own check after
  every command: the first command of the first turn, once its window closed; a window game's script
  on such a map (`hero-screen`, `hero-artifacts`, `world`) answers the box. A pile's `amount` is the map's: gold in hundreds.
- **A standard town set has a Tavern** (E24 M6 T6c2b): an owned town with `buildings = "village"`
  or `"fort"` has a Tavern in both games (TWN-SET-003), so its owner's Thieves' Guild is at level 1
  at least; a viewer with none (a map Tavern's level 0) needs chosen buildings (`townhall`,
  `citadel`, or `bits` without 6: `thieves-map-tavern`).
- **A situation of one team alone ends at once in play** (E24 M7 T4d2, design-m7 §7.30): the
  engine's end check finds no enemy where every player is of one team (`teams`, `teams_in_map`)
  and play ends at the first command (Conquest, "the game is over"). An allied situation gives a
  third player of another team a hero out of the way (`ally-play`'s Tan).
- **The original's new game draws what an engine's start must match** (E24 M4 T3b1, design
  §5.10): a hero's army (unless the map gives one), the starting bonus (500 to 1 000 gold, a
  resource, or an artifact that changes a hero's stored primary skills: `engine-start-owners`'
  Orrin showed [2, 2, 2, 2] with mana 10) and an unnamed town's name; the engine draws armies its
  own way and gives no bonus (E10's). A comparison of the panels gives `map_army`, the names,
  `bonus = "gold"` and the engine's `resources` (shown by a `select` and a `reselect`: a resources
  write needs a selection that changes, and one hero of Red's has none to change to).
- **A shipped map's hero may level up at the start** (E24 M4 T3b2, design §5.11): a map's
  experience (Jared Haret's, Glinda's 2 000) gives levels whose primary skills each game draws, a
  difference no staging writes yet; a scan for a shipped start without draws must look at the
  heroes' experience too, besides the random objects, monsters without a count, abandoned mines,
  unnamed towns and the heroes the map does not arm.
- **A still's `pointer` over the map** (E24 M4 T3b2): it must lie inside a drawn tile (x and y
  modulo 32 at least 8: MCL-Q18 keeps the original's tile one off over the last 8 pixels) and off
  the scroll zones; the capture reads its tile's cost first, and the engine's start has none
  (MCL-Q37), so a pointer over a reachable tile shows a cursor the record cannot: park it over a
  blocked tile, a hero's own tile or a town of Red's.
- **The starting bonus's rows sit in two arrays** (E24 M4 T3b1): `h3mem.starting_bonuses` reads
  16 values; with three players Blue's row was the second array's, so `h3drive.gold_bonus` counts
  the Gold read, not a row's index.
- **A template's class in memory is the game's** (T5b1): the load turns the map's 219 into 33, 220 into 53, decorations 165–205 into others (§2.9), so `live.toml`'s `classes` differ from the map's with no random draw. A class rule (the hint's, the cursor's, an engine start's `[hover]` facts: M4 T6, R4-1) reads the game's (`Records::game_class`); the engine's start's `classes` keep the map's (the sound reads 220).
- **A situation changed since its capture** shows as `STALE` in `drawn` (T6b: the kept live part records the situation's digest): capture it again (`set --only <id>`).
- **A recording reads the tree as it goes** (M2 T2): each `frames --only` run loads `h3map.py`
  afresh and its end draws ours with the release `h3-map-view` and the committed tables and
  layout, so a change to any of them while a recording runs breaks its later sequences (a new
  table field stopped a run's last draw): keep them as they are until it ends (a stopped run's
  screens stay; `frames --reuse` compares again).
- **A sequence's kept live part changes with each run** (M2 T2): its palette steps at 0 are the
  load's real time's (`cycles`, `river_cycles`), so a run as recorded keeps a new
  `timelines/<id>-live.toml` and `drawn` then finds its frames `CHANGED`: `drawn --record` after
  every `frames` run that kept one.
- **A sequence's points are the recording's** (M3 T4b): the viewer takes the selected hero's
  points at each step's end from the recorded timeline's `points` lines (as its paths from the
  `arrows` lines), and the kept live part's kingdom is the list as shown before the harness
  wrote the sequence's `points`: a new or changed walk draws its movement bar right only once
  its timeline is recorded (`frames`, then `--reuse` with the new timeline in place).
- **A sequence without `points` starts with the start's** (M3 T5a): the new game's random army
  sets the hero's points (its slowest creature), so `scroll-0`'s `0 points` line was 1700 in
  T4b's run and 1500 in T5a's: a `CHANGED` in that line alone is no regression (the frame check
  compares with the same run's screens): copy the run's `timeline.txt` into `map/timelines/` and
  `frames --only <id> --reuse` keeps its live part. The start's army and resources differ the
  same way (M3 T5b1: `scroll-0`'s gems 15 in T5a's run, 10 in T5b1's): the kept live part's
  `kingdom` and `status` are the run's. So do the status bar's hints (M3 T7a): a hero's name, a
  Witch Hut's skill, a Shrine's spell, a quest, a bank's guards, an army are the new game's draws,
  so a recorded hint's `screen` box moves between runs (21 of 35 timelines in T7a's): a `CHANGED`
  in `screen` or `0 points` lines alone, every frame exact and the viewer giving the run's lines,
  is no regression: copy the run's `timeline.txt` in and `--reuse` (its `frames.txt` too when it
  kept another screen).
- **A sequence's options left out are the original's settings** (M2 T3a): the harness writes
  only the options a sequence gives, so one that scrolls without its `scroll_speed` ran at what
  the game held (`walk-follow`'s Ctrl and Down moved one tile, speed 0, in T1b's run) while the
  viewer takes the default (1): give every option a sequence's inputs use.
- **A sequence's objects' phases and frame steps are 0** (T1b): `frames` writes them (the load's random phases and real time moved the screen's changed boxes between runs); a still's (`set`, `still`) stay the load's, read into its live part.
- **A level's index holds for the objects it was built for** (M3 T2b1, design §4.2): the
  painter's `TileIndex` (each tile's draw list, each object's DEF, shape, flag and phase; since
  M3 T3b the minimap's level colours with the explored tiles, §4.4) is built at the map's load;
  whatever changes the live part's objects or explored tiles (an owner, a picture, a fallen
  object, a hero's sight: the engine's, M4) must build that level's index again, or the view and
  the minimap draw the old ones. `scene` (the stills, `render`) builds its own each time.
- **A kept frame draws a cell again only when its draws change** (M3 T2b2, design §4.3): the
  composer compares each 32 × 32 cell's draws (with their DEFs' cycle steps and the flag
  palette's name) with the last scene's and leaves the cell's pixels when they are the same; what
  changes a piece's pixels otherwise (a DEF decoded again under its name, a palette changed but
  by the scene's cycles) needs a new `Composer`, and a scene's `view.origin` must be the point
  every piece of the view moves by (the clip's pixels move by its change), or a scroll leaves
  stale pixels. The window's `--check` line `afresh` finds either.
- **The status window over time** (M3 T5b2, design §4.9): the timeline's `Loop::draw` is a view's
  draw (0x40F3F0) and ends with the status window's chooser, so a new caller of it chooses too
  (a date's window steps, a kind asked ends there); a status the live part does not give (none)
  is left as it is, and a kind asked ends into the selection's window only when the live part
  gives it (`selection`, which the harness reads before it asks a kind: at the staging when the
  situation asks one, so a sequence asking a kind over it keeps that one). A date's window at a
  sequence's 0 must be the sequence's own `status` (built at 0): the harness refuses another.
- **The mouse-over's costs are per tile looked at** (M3 T6a1, design §4.10): the original's
  pathfinder stops at the tile under the pointer, so the live part's `[hover]` `reach` holds only
  the tiles a sequence's inputs visit (`h3map.look_over_view` reads each before 0): a new or moved
  pointer input over the view needs a new `frames` run, and a still's `reach` is empty (the window
  shows the arrow over the tiles it has no cost for, as after a walk). `[hover]` is the live part's
  last table: a key written after it belongs to it.
- **The visit marks' facts check themselves** (M3 T6a2a, design §4.11): a situation's `visits`
  are written by `h3mem.VISIT_RULES` inverted and the live part's `[hover]` `visits` read back by
  the same rules, so a wrong rule agrees with itself; only the original's status bar (in a
  recording, compared everywhere since M3 T7a) tells. They are the selected hero's as staged, as are the contents' (M3 T6a2b,
  §4.12: a Shrine's spell known, a Tree's mark, a Witch Hut's skill) and the reach: after a hero's
  choice (M3 T6b1) the viewer keeps them, so a sequence moves the pointer over the map only before
  its first choice. A kind known is a kind's bit: every object of the kind shows its bonus.
- **A staging's redraws empty the status bar** (M3 T7a): a list's redraw (MCL-Q22) or a path's
  click leaves the bar empty with the item looked at last kept, so a pointer parked on that same
  item shows no text (`show_path`'s stills differed by the parked button's hint): a staging step
  that redraws moves the pointer over another item (`MINIMAP_POINT`) before parking again.
- **The sandbox's disk fills** (M5 T9a: about 40 GB usable): the client workspace's debug target
  (14 GB, half of it `incremental`), its coverage target (8.5 GB) and release build, with the
  root's debug engine binaries for `drawn`, left `check.sh`'s coverage failing on "No space left
  on device". After `drawn` delete the root's `target/debug`; before `check.sh` the client's
  `target/debug/incremental` (and run it with `CARGO_INCREMENTAL=0`). `verify-once.sh clients`'
  full run fills it too (E24 M6 T6d3b: `llvm-cov-target` ~18 GB beside `target/debug` ~29 GB):
  delete `clients/target`'s debug and `incremental` dirs before it.
- **A worktree needs the Wine run directory's link** (E24 M7 T9): `H3_RUN` moves the game alone; the
  harness labels a recording from `original-data/wine/game` of its own checkout and fails without it
  after the whole wait for the slots: `ln -s <main checkout>/original-data/wine original-data/wine`.
- **`h3play.py` without the harness's setup** (M5 T10b): it needs `xdotool`, `xdpyinfo`
  (`x11-utils`) and ImageMagick's `import` besides `Xvfb`; a sandbox set up for the client lane
  alone has only `Xvfb`: `apt-get install xdotool x11-utils imagemagick`.
- **A command file of `h3play.py` needs `quit` before its `expect` lines** (E24 M6 T9): they are compared with
  play's report, which is whole only once play has ended.
- **"Every frame exact" says nothing of how far a play game came** (M7's join, 2026-12-28): its keys can be out
  of step from the first day on (`town-events-seat` stopped on day 1, `town-list-three` hired a hero with the Enter
  meant for a notice) and its frames are exact all the same. End each command file with
  `expect (<n> commands, day <d>,`, the replay's line of the report; `h3play.py` says so where a file expects nothing.
- **A play view that shows no frame more while its process runs at 100 %** (M7's join): the window gives the
  loop an answer and the loop asks the same again, for ever. `gdb -p <pid> -batch -ex bt` and a breakpoint on
  `h3_map_view::replay::Replay::add_way` (or `add_reach`) with its millisecond show it. What the loop asks in
  one millisecond from two stands (a window's close asks before its answer and after it) must both be known there.
- **`h3-client shell --check` plays no battle by hand** (M7's join): its battles are unattended and nobody presses
  their turns, so one stands for ever. A game with a battle over a server runs `h3-map-view connect --window`
  (`h3play.py run --connect`), as `quick.online` and `choice.online` do.
- **apt can hang on `http://`** (M5 T9's kit, 2026-12-03): `apt-get update` timed out on
  `archive.ubuntu.com` (504; the session's proxy serves HTTPS only), so `mingw-w64` (and
  `sandbox-setup.sh`'s and `setup.sh`'s installs) found nothing. Switch
  `/etc/apt/sources.list.d/ubuntu.sources` to `https://` and set
  `Acquire::https::Proxy "http://127.0.0.1:32889";` in `/etc/apt/apt.conf.d/`, then update.
- **`setup.sh`'s apt fails on `libheif`** (M6 T4b2a, T4b2b, 2026-12-09): the security mirror's
  newer `libheif1` 404s (amd64 and i386), so `wine32:i386` stops on "held broken packages". Name
  noble-updates' version for both architectures in one `apt-get install` (`apt-cache policy
  libheif1` lists it; here `V=1.17.6-1ubuntu4.10`: `libheif1:i386=$V libheif-plugin-{aomdec,dav1d,libde265}:i386=$V` and the same without
  `:i386`, plus `setup.sh`'s package list), then run `setup.sh` again; a pin in
  `preferences.d` was not taken.
- **Wine 9.0's DirectPlay holds no TCP/IP session** (E24 M8 T7a, design-m8 §8.40 "Recordings"):
  `dpwsockx` stubs EnumSessions, Open and Receive, so the original's Host fails with no box (the
  Multiplayer dialog closes to New Game's menu), Search finds nothing (GENRLTXT 463), no row is
  ever listed and no network scenario screen opens, with one instance or two; trace with
  `H3_WINEDEBUG=+dplay,+dpwsockx`. Stage 2 with no name typed shows Host and Join greyed (the empty
  edit, not Wine). The network screens' references are the hand kit `m8-net`'s stills.
- **The VM restarts mid-run** (M3 T7a: twice in one session; files kept, jobs gone): a whole
  `frames` run loses every sequence after the one in progress. Run `frames --only <id>` per
  sequence from a loop that marks each id done, so a restart costs one sequence; `set` is short
  (about 10 s a situation) and is simply run again.
- **A background job without `nohup` dies at the session's 30-minute limit** (E24 M6 T6e), its wait
  in a queue (`winelock`, `heavy`, a compile slot) counted: start what may queue with `nohup … &`
  and wait on its pid.
- **One batch of Wine recordings at a time, two compiles** (E24 M6 T9): two batches starve each other's stagings.
  Several builders on one VM queue themselves by lock files (`flock`; one for Wine, two for `cargo`), a batch
  under about 20 minutes, and count the wait in their time. The helper scripts live outside the repository: a new sandbox has none.
- **`h3map.py`'s `--help` ran a whole set** until M6 T9 (`meeting --help`; it prints the help now): a script that takes its ids
  by hand may still take `--help` for "all of it". Read its head instead.
- **`h3map.py drawn` builds nothing** (M6's closure): it runs `clients/target/release/h3-map-view` and the root's `target/debug`,
  and warns only about the second when old. After a merge a stale viewer says "same" for the code before it: build both first
  (`cargo build --release -p h3-map-client` in `clients/`, `cargo build --bins` in the root).
- **Two client pull requests merged within a minute of each other can leave `master` red** (2026-12-23, #1811 and #1814, mended by
  e4619a856): each one's CI knew the other's code from before. Merge `master` into the second before it goes in, or
  look at `master`'s Clients run after both.
- **A protocol number is taken last** (M6 T9: twice taken by others' merges meanwhile): settle it as the branch gets ready, against
  `master` of that hour, then `grep` the old number in `crates/`, `clients/` and `docs/` on the lines `master` does not have.
- **The server stops for hours without a word** (2026-12-22, 12-23, 12-24): jobs and agents are gone, files stay. Commit and push
  what compiles after every step, a word on what is half done in the message; after the return `git fetch` first, and
  start the jobs again from their logs' last lines.
- **A failed `git worktree add` lets the next lines run in your own tree** (M6 T9's hand kit): `set -e`, and test
  `git branch --show-current` before a commit. `target/debug/xtask` checks the tree it was built in, not the one you stand in.
- **A town sequence through a build's show needs `every` over the show** (E24 M7 T6e1, design-m7
  §7.66): the harness dumps a screen only where the game's memory changes, so without `every`
  covering it (the Shipyard's ship: `every = [[1300, 2600]]`) ours' dissolve frames are compared
  against a stale screen.
- **`town-frames` exits 1 on a sequence's first ("new") run** (E24 M7 T6e1): a recording loop
  checks its log for `FAILED` or `Traceback`, not the exit code.
- **A situation's `select = { hero = … }` refuses a hero sorted after the turn start's** (E24 M7
  T6e1): a hero given another `class` can sort after the selected one ("the selection is the turn
  start's"); select another hero (the visitor).
- **A town's Tavern sequence writes the engine's offers into the original** (E24 M7 T6e2,
  design-m7 §7.70): `tavern = true` runs ours' `tavern <situation> --offers` at the staging
  (`town_tavern_offers`: the offers and the RandTvrn rumour; another kind of rumour fails it); give
  every hero of its situation `map_army`, or the replay's game (the kept armies written into its
  setup) and `--offers`' game can draw different offers. Its clip needs `setup.sh` run with
  `H3_VIDEOS` naming `original-data/tavern-videos.vid` beside the other two archives, and `every`
  over the dialog's span (its frames change the screen with nothing in memory).
- **A town's market sequence with the merchants needs `merchants = true`** (E24 M7 T6e3, design-m7
  §7.74): the original's new game draws its own seven, so the entries differ from the engine's
  (`town_merchants_stock` writes ours in); give every hero `map_army` and Red's `resources`
  Normal's start (the window shows the treasury, the replay's engine begins at its own).
- **A market's screen has had no message when it opens** (E24 M7 T6e3): its status line stays empty
  until the mouse moves, at the opening and after a screen's button, though the mouse is over an
  item (`h3_map_view::market::Open::pointed`, `release`); M6's stills, their pointer parked, did not
  show it. `market_window_run` sets the cursor once, at the opening (the timeline's `cursor` line at
  the click), not at a screen's button.
- **A town window's case may refresh the screen after it** (E24 M7 T6e2, design-m7 §7.69): the
  Tavern's case calls `town_screen_refresh` when `town_tavern_click` returns (the view's counters
  one step more at the close, recorded), the University's and the Shipyard's none; read the case's
  tail before modelling a new window's close.
- **A dissolve of the panel needs the host's facts switched at its first step** (E24 M7 T6e2):
  `Display::Blend` blends from the last composed screen, so the facts after a tavern's hire reach
  the panel at the dissolve's first step (`Screen::taken`), not at the close, and the resource bar
  at the close (the refresh shows the price before the dissolve).
- **`test al, al; je` after `player_is_human_both` skips a case for a player not human** (E24 M7
  T6e2, MCL-Q313): design-m8 §8.25 had read the tavern's Recruit hint the other way; a hint
  function that skips its write still sets the status line from the shared message buffer.
- **A busy machine delivers an input late** (E24 M7 T1b2a): an xdotool event reaches the game
  in real time, and with a build beside the recording a right press arrived after the 500 clock
  reads that follow it (the dwelling's popup at 1 201 for 1 200). `town-frames` gives each input
  0.1 s first (`TOWN_INPUT_WAIT`); the map's `frames` does not: record with nothing heavy beside it.
- **A step due after a fade can fall a millisecond late** (E24 M7 T1b2b): after a town switch's
  fades the load's end ran past the 500 clock reads, so the frame step due at T+250 ran at T+250
  in one run and at T+251 in the other (`CHANGED` by a line). `town-frames` reads the state only
  once the step is run (`town_overdue`, up to `TOWN_OVERDUE_SETTLES` rounds more); a harness of
  another screen with fades waits the same way for its own deadline.
  An **input** given during a switch does the same (M7 T9, `list-arrow-switch`): its hover comes at the
  switch's end in one run and a millisecond later in another; keep the run with it at the end.
- **A timeline's items and `cursor` are memory, not the screen** (E24 M7 T2c3, design §7.19): at
  a town switch's input the status bar's item reads "Town Screen" and the cursor the busy one,
  but the original draws neither (the screen keeps the press's hover text, the mouse hidden to
  the switch's end), and Up's new place is in `list` while the screen shows the old one until
  the load. Model what the pixels show and let the numbers follow memory; when a sequence's
  frames differ, crop both screens (`frames/t<ms>.npz` against ours' PNG) before guessing.
  A live part kept at a switch's own millisecond mixes the old town's screen with the new town's
  record: `town-frames` keeps them at a step whose screen shows the new town.
- **The town shown is not always the town list's place** (E24 M7 T6e4, design-m7 §7.78): a Castle
  Gate's jump leaves the list's place (0x6AAA50) on the town left. Ask the model for the town
  (`Screen::shown_place`), the list alone for its frame (`Screen::list`); a kept live part names its
  town by `town` (the game's index), not `place`.
- **A move of the mouse within one item of the town screen hovers nothing** (E24 M7 T6e4, design-m7
  §7.80): `town_screen_proc` compares the item (or the building) with the last move's (+0x194), so
  after a text was cleared (a switch's end) a click on the same building names it no more. Give a
  mouse's move to `Screen::mouse_over`; `Screen::hover` is the direct call the original makes after
  a bar's click. A load runs no hover: it sends the last text again.
- **A kept item's state has two disabled bits** (E24 M7 T5c1, design-m7 §7.33): bit 8 (0x1000's:
  the hall's Build, the army dialog's buttons) and a button's own 0x20 (the recruit dialog's Recruit
  at the amount 0, state 38); `hall::differences` reads either as disabled. A state a still keeps
  need not be drawn: the fort's Exit holds 14 while the hire runs, drawn as before it.
  Setting bit 8 on an item draws it at once, before its dialog shows, so the draw is in the screen
  the dialog restores at its close; 0x20 (`dialog_item_enable`) draws nothing (M7 T9, design-m7 §7.97:
  0x5FE588). A right press reaches a disabled button all the same (0x4567AD).
- **A window over the town screen is read only while it is the topmost** (E24 M7 T5c2, design-m7
  §7.34): the fort's `creatures` lines (and every dialog's items) are read where it is the topmost,
  so the step of a press's message that opens a hire (`fort-hire`'s 600) shows only at the hire's
  close; a model tells such numbers where its window is the topmost, not where they change. And
  the original draws the window whole only at its frame step: a hire's purchase sets the row's
  count at once but shows it at the next step.
- **A held box hides the mouse; a timeline's `cursor` does not say so** (E24 M7 T2c2a, design
  §7.17): from a right press's held box to its release the original's screens have no cursor,
  while the timeline's `cursor` line reads the mouse manager (`0 0 <x> <y>`, the box's type);
  an OK box draws its default cursor. Draw none over a held box, or every frame of it differs.
  And `drawn_town_sequences(..., True)` piped into `head` dies of the closed pipe before it
  writes `timelines/drawn.txt`: send its output to a file.
- **A visitor that walked in has had its visit** (E24 M7 T3a2, design-m7 §7.21): a situation's
  hero with a `walk` onto a town's entrance takes the town's boxes (the Stables' mark, the building
  visited once, the Vortex) during the staging, so the recorded opening shows none; place it on
  the entrance from the map's start (`at`, no `walk`). A `garrison_hero` is the harness's write:
  an engine's map holds none, nor one that walked in during the staging (`enter`, T3b1:
  `castle-pair`'s), so `town-frames --engine` stages both by Red's own commands
  (`town_frames::heroes::Staged`, design-m7 §7.83: the garrison hero from the entrance, the
  visitor from the tile below, whose step in is the opening's visit), with the kept part's
  armies; it cannot give a hero without `map_army` elsewhere (the game's random starting army:
  the Blacksmith's four sequences, T6a4).
- **A build's visit runs inside its show** (E24 M7 T7c1, design-m7 §7.59): a building built
  from the hall with heroes in the town (the Academy, the Stables, the Vortex, a building visited
  once) shows the garrison hero's boxes and level-ups, then the visitor's, from Build's
  millisecond over the show's first draw; the shown flags, the second draw and the dissolve come
  at the last close, with no hover after it. A sequence gives each box its Enter: a box fewer than
  written leaves an Enter on the town screen, Exit's key, and the recording ends there. Without
  `--engine` the replay's engine game holds no garrison hero, so `build_visit` is the recording's
  and the facts after a build keep the bars shown before it (`TownShown::keep_bars`).
  In play (since T7c2, design-m7 §7.60) the host lays the visit out from the build's events, the
  garrison hero's first: a level-up's answer names no hero (the engine answers its first open
  decision), so the dialogs must come in the engine's order (`buildings::by_both`: the garrison
  hero, then the visitor), and a play game that wants both heroes puts the first into the
  garrison by the bars, then walks the second in: a garrison hero is not in play's hero list (the
  rows after it move up).
- **A window the replay lays out from its engine game shows the engine's start, not the
  harness's writes** (E24 M7 T6d3, design-m7 §7.52): a situation's `army` (the engine draws the
  type's starting army), its walk (no visitor in the engine's town), its `garrison_hero` and the
  new game's drawn experience are the original's alone, so a hero screen or a hero's creature
  dialog over the town screen showed Orrin's random 17 Pikemen. Since T6d3 `town-frames` (without
  `--engine`) begins its engine game with the kept facts written into the map's setup
  (`town_frames::heroes::kept_setup`: the first kept part's bars' armies by hero type, the kept
  hero screens' experience) and names the bars' heroes by the kept part's types
  (`heroes::bar_heroes`); a window reading another harness write (resources, skills, spells) needs
  it written there too.
- **A window's question holds its tick, and a disabled button can outlive its dialog** (E24 M7
  T6d3, design-m7 §7.53): the creature dialog's idle tick (its creature's step and the town's
  `due`) waits while its question shows and runs at the question's close (`castle-upgrade`'s No
  at 810), the question's close restores the cursor it found, the dialog's own cursor change keeps
  the poll's point; a modal dialog over the town screen steps its creature at each tick (a
  sequence that closes it within 100 ms never shows it: `castle-dismiss`); and an Upgrade
  disabled before the dialog shows stays drawn on the town screen after its close until the
  town's next frame step (2210 to 2300). Crop the original's frame before reading such a
  remnant as ours' mistake.
- **A dialog's colours, hover and boxes are what the screens show, not what its code sends**
  (E24 M7 T6a3, design-m7 §7.39): the Blacksmith's constructor sends 0x200/0xD to every item, but
  only its background takes the viewer's colours (the backdrop, the status bar and the buttons
  keep their own); its hover finds no disabled item (a disabled Buy leaves the status bar as it
  was); a box after a click on the view runs no hover at its close (the click's text stays where
  the mouse moved); the Transformer's holding slots show a blank portrait until drawn again empty
  (then hidden), and the mouse is hidden under its held creature type's dialog. Compare the
  original's pixels (`town-frames --only <id>` keeps `frames/t<ms>.npz`) before trusting a reading.
- **The game takes a DEF's frame by its name from the DEF loaded first** (E24 M6 T6d1, design-m6
  §6.37): the market's Max (`TPMrkBu6.def`) shows `TPMrkB.def`'s arrow frames, whose names are the
  same, in `TPMrkBu6.def`'s own palette. When a button's picture differs from its DEF's frames,
  compare the DEFs' frame names; `batch::FRAMES_BY_NAME` draws the original's pick.
- **The players' colour names show capitalised in the market** (E24 M6 T6d1): the transfer's
  recipients read "Green", not the raw `player-colour` family's text; use `finds::colour`.
- **A dialog's redraw can move the items its create placed** (E24 M6 T6d2, design-m6 §6.38):
  screen 4's counts are created at screen 0's rows and moved by the redraw's 0x200/0x35 (0x34
  sets an item's x, 0x35 its y, 0x3D its width; `market_sell_count_rows` 0x68C4C0). Read the
  redraw before trusting the create's places.
- **The market's model needs the creatures' original numbers** (E24 M6 T6d2):
  `h3_map_view::market::of` and `open` take a `market::Numbers` lookup (the battle tables through
  the manifest) for screen 4's portraits and held creature dialog; every host (M7's town screen
  too) passes it.
- **A held creature dialog hides the market from `h3mem`** (E24 M6 T6d2): while a right press
  holds it over the window, `h3mem.market()` is None (the topmost dialog is the creature
  dialog); a harness must not read that as the window closed.
- **A Freelancer's Guild's entrance is one tile left of its anchor** (E24 M6 T6d2,
  `avxfgld.def`), unlike a Trading Post's (the anchor itself): place a situation's hero by the
  object's entrance, not its anchor.
- **The original's Black Market stock is its own draw** (E24 M6 T6d3a, design-m6 §6.39): random,
  never the engine's; the harness writes ours (`h3-map-view market`'s `stock` line) into the
  original's record before stepping in (`h3mem.write_black_market`). Play draws its own seven by
  its own seed, not the harness's: a window game takes its click points from play's window.
- **Screen 2 has no Max and no bar** (E24 M6 T6d3a): `Open::draws` skips the bar there, and its
  Trade stands at (268, 520), not at the other screens' (306, 520). The held artifact's box needs
  the map's art (`ViewArt`) in `market_play::Fixed` (`crate::hero::told_box`).
- **Screen 3 is reached through screens 0 and 2 only** (E24 M6 T6d3b, design-m6 §6.40): a town's
  Marketplace opens screen 0; buttons 18 and 19 share one point, (150, 470), on their screens. A
  town situation with `resources` needs `reselect` after `select = { town }`. While GENRLTXT 22's
  OK box is up (a press on positions 13 to 17) `mem.market()` is `None`: mark such entries
  `told = true`.
- **A window over the town screen shares its frame deadline** (E24 M7 T3b1, design-m7 §7.22):
  the creature dialog's idle tick (100 ms) moves the town's `frame_deadline` (0x698998) while it
  is shown (set 100 ms on at its opening), so the town's `due` lines go on at the window's ticks
  and its first step after the close comes from them (`castle-dismiss`' counters). A window with
  its own tick (the recruit dialog, the hall's) is checked against a recording's `due` lines
  before its model is trusted.
- **A hosted dialog with a clock of its own gives play its deadline** (E24 M7 T8b, design-m7
  §7.63): `Dialog::due()`; without it play's host wakes only on input or after 250 ms
  (`WAIT_MS`), so the town's hover came 250 ms late and its frame steps and fades were skipped.
- **A hosted dialog states its samples** (E24 M7 T8b): `Dialog::sounds()` has no default; a
  model's buttons give the press sample through `h3_ui::press` (`docs/08-work-process.md`,
  "Sounds"); its rows in `docs/exe/sounds.toml` set in the same pull request.
- **A mouse button's release moves the mouse** (E24 M7 T9, design-m7 §7.89): the game releases the
  mouse's capture at every button up, so the topmost dialog gets a move at the point and hovers
  there: a status text that changes at a release in a recording is that, not the button's.
- **What a press does, it does at the press** (E24 M7 T9, design-m7 §7.89): only a DEF button waits
  for its release (its own loop). Give a model `Input::Press` and `Input::Release` as they come; a
  click in one millisecond (`Input::Click`, the harness's `click`) hides the difference, so record
  a new window once with `press` and `release` apart.
- **The game queues the input a load or a show holds up** (E24 M7 T9, design-m7 §7.89): it is taken
  after it, not dropped; only a dialog's start and the town screen's opening empty the queue.
- **A town window's 0x200/5 on Exit draws Exit disabled under it** (E24 M7 T6e1, design-m7
  §7.66): the Shipyard's dialog and the ship's show; the timeline's `item 30720` line shows only
  while the town is the topmost dialog (the show). After a boat is built the ship (20) stands
  over the dock: a later click there hits the ship and does nothing.
- **The University's host answers through `university_play::Answers`** (E24 M7 T6e1): implemented
  for any `Session` and for the replay's `Engine`; a new host implements it.
- **A town screen's close compares two views only** (E24 M7 T8c, design-m7 §7.64): a hero moved
  into the garrison and out again on one screen stands on the entrance in both; the screen's
  `town_play::Hosted::placed` names him for `engine::town_after` (hidden and placed again, facing
  right). A new way a screen moves heroes adds to `placed`.
- **The walk's end's music repeat takes the original's drop in both profiles** (E24 M7 T8c,
  design-m7 §7.64): `Cue::Again` through `audio::repeated`, not the host's profile filter
  (MCL-Q12's fix is `Cue::Music`'s alone), so a town a walk opened and closed within the map's
  track's fade-out keeps the town's track.
- **`h3-map-view` is `no_std`** (E24 M7 T6e1): its tests cannot `eprintln!`; put the facts in an
  assert's message.
- **A hosted dialog's draw gets no time** (E24 M6 T6c2a, design-m6 §6.35): `Dialog::draw` has no
  `now`; a dialog with a clip or a clock keeps the last time `input` and `tick` gave it and names
  its next change through `due` (the tavern's `Open::next_change`), or its frames stand still.
- **A hosted dialog keeps the session borrowed until its block ends** (E24 M6 T6c2a): the
  `Result<Box<dyn Dialog + '_>>` of a hosted dialog's opening holds the session; when its close
  must read the session (the view after a hire), host it in a block of its own in `window.rs`
  (`HostedWindow::Tavern`).
- **A hero that appears mid-turn reaches the loop only through a hosted close** (E24 M6 T6c2a):
  the live part never adds a hero from the record; a hire's hero is given by the close's
  `Closing::after` (`engine::town_after`, as a town screen's come-out) with `note_come_out` for its
  walks, or it is drawn but cannot move.
- **A window another hosted dialog opens needs a core without a session** (E24 M6 T6c2b,
  design-m6 §6.36): a dialog holding `&mut dyn Session` cannot host one that keeps `&dyn Session`;
  split the window into a session-less core lent the session at each call (`thieves_play::Guild`)
  and a thin hosted wrapper over the map (`Hosted { s, guild }`).
- **A nested window closed inside an input loses its samples unless moved** (E24 M6 T6c2b): move
  its press samples and report lines into the host's before dropping it, or a press and release in
  the same batch lose the sample.
- **The town screen's answer is as old as its last ask** (E24 M7 R6, design-m7 §7.85): the bars'
  Upgrade (whether payable too), the ship and the growths are the engine's answer to
  `GameQuery::TownScreen`, kept in `Facts::screens`: a window over the town screen that changes the
  treasury or a bar's army builds its facts after it by `Hosted::facts_after` (or `facts_now`),
  never `facts_with` on the old answers, or the next creature dialog offers no Upgrade (another
  stack's count) or an enabled one the engine refuses.
- **The town screen's close asks for no music** (E24 M7 T8b, design-m7 §7.63): the town's track
  plays on over the map until a hero's selection on another terrain, a click's walk's end or a
  key's step asks; asking for the map's track at the close emptied the music's queue (m7a's cut).
- **A click's walk asks for the terrain's track where its visit ends** (E24 M7 T9, design-m7 §7.102):
  `Loop::before_visit` owes it (`Due`), `Loop::walk_end_music` pays it at every end of a visit
  (`found_end`, `visited`, `finish_beside`, a dissolve's, a lost hero's). A new way a visit ends calls
  it, or the town's track plays on until a later walk; its test puts `Sound::window_music` before the
  walk (`timeline/tests/walk_music.rs`), without which the request is a repeat nobody sees.
- **Coverage met by an installation-gated test is not CI's** (E24 M7 T8b, #1724): CI has no
  `original-data`, so a test that needs it skips quietly there and its lines go uncovered; before a
  PR, run the coverage command with `original-data` renamed away (and `H3_INSTALL` unset), or cover
  new code with a test of no installation. The other way round too (E24 M6 T6g): a green
  `ci-clients` or Clients run hides the failure of a test that skipped; run those here (`cargo test
  -p h3-map-client --lib`, the original data staged) before the push.
- **A map dialog's own clock runs on the map's frame deadline** (E24 M6 T6a, design-m6 §6.31):
  the Shipyard's boat (group 7) steps every 100 ms on the map's `frame_deadline`, while the map
  itself steps every 180 ms; the map's first step after the dialog's close comes at the
  dialog's last deadline plus 100. Read a new dialog's period from its procedure before modelling
  the steps around it.
- **A modal dialog drawn by the timeline must join play's box keys** (E24 M6 T6a, T6b): play
  hands Enter and Escape to a dialog only through the window's check (`drawn.message`,
  `drawn.shipyard`, and since T6b `Loop::box_keys`/`Replay::box_keys`); a dialog left out of it
  has Escape quit play (T6b found it so over Town Portal's town list and the casts' target
  dialogs, fixed). Add each new modal dialog there, with a test in `timeline::tests::gates`. A box
  of style 1 (an OK alone) takes Enter only: Escape does nothing in it (E24 M6 T6e, recorded:
  `told-none-escape`).
- **A walking sequence with `explored = "start"` differs by a ring at the fog's edge** (E24 M6
  T6a): the viewer draws no step's reveal in a recording; use an explored map with `hidden`
  rectangles for a sequence that walks.
- **The view of the world scrolls while a recording waits** (E24 M6 T6g): the pointer within 16
  pixels of the screen's edge scrolls it, the harness's waits included; park it at (700, 580)
  (`h3world.PARK`). And its hint differs from run to run when the clock is frozen before the game
  took the pointer's move: wait for `mem.cursor()` to show the point first, then freeze.
- **A dialog closed with the pointer over the map shows the move cursor** (E24 M6 T6a): its shape
  depends on a step cost the live part does not have (MCL-Q92); put water (or another spot of a
  fixed cursor) under the closing click.
- **The release `h3-map-view` reads `keys.toml` at run time** (E24 M6 T6a): a key removed or renamed
  mid-recording breaks the recording's renders; rebuild and re-record after a key change.
- **A dialog with a clip can appear a millisecond after its clip started** (E24 M6 T6c1b,
  design-m6 §6.34): the original's first clip frame may already be on screen when the harness first
  sees the dialog. Time a clip from its first frame change, not from the dialog's appearance (`h3map.py tavern`).
- **The original leaves the cursor drawn where the pointer was while the clock is frozen** (E24 M6
  T6c1b): a recording that moves the pointer shows old cursor images. Mask every point the pointer visited.
- **A hint redrawn without the screen** (E24 M6 T6c1b, MCL-Q224): the original writes the status
  line but the screen keeps the last whole redraw's. Compare the status text from memory, not pixels.
- **A catalogue key listed in two modules' `KEYS` fails with "no key"** (E24 M6 T6c1b): give each
  `map.*` key one owning module.
- **`layout/tests.rs` repeats the layout text and its asset names** (E24 M6 T6c1b): a new layout
  section (`[tavern]`) needs both updated.
- **A cross-lane engine fix needs the engine's bench gate before its PR** (E24 M7 T4c2, #1523):
  `clients/scripts/check.sh` and the scoped map-client verify never run `bench-check`, so an
  `h3-towns` change merged with four adventure workloads past the gate. Run `cargo xtask
  bench-check --workload <w>` for the workloads that call the changed code (grep the function in
  `callgrind_annotate` of a `master` run) and re-baseline with the reason in the same PR.
- **An offset into a palette object counts from its colours at +0x1C** (E24 M7 T4c2, design-m7
  §7.28): `town_screen_build_flash`'s `+0xDC` is the outline's entry 96, not 110, and
  `game_palette16`'s `+0x11C` `game.pal`'s 128, not 142 (E17's DEF palettes the same). Read an
  entry as (offset − 0x1C) / 2, and check it against the PCX's own pixels (`h3lod.entry`).
- **The town list's order is no index order** (E24 M7 T4c2, T9; MCL-Q38): at a new game by the
  towns' tiles, a town taken later last: the engine's `town_list` (TWN-LST-001), read by
  `h3_map_view::engine::viewer_towns` alone (every list of the viewer's towns is its). A recording's town is found by its
  situation's anchor, never by its kept list place; facts play builds after a
  change keep the screen's list (`TownShown::keep_panel`).
- **An owner's test may sit in the caller** (E24 M7 T9, design-m7 §7.93): `town_hero_hover` and
  `town_garrison_hover` test no owner for the portraits' modes, `town_screen_hover` 0x5C77A0, which
  calls them, does (and for one bar, not the other). Before a reading says "no owner test", read the
  callers, and record the case before anything another player's is put on the wire.
- **An ally's hero on the bars is laid into a copy of the view** (E24 M7 T9; `played::with_allies`):
  only what the town's last answer tells, a garrison hero with details, a visitor with facts and none;
  a new reader of the bars' heroes takes that copy, never `observation.heroes` for them.
- **A play game past day 1 needs a town for every human** (E24 M7 T9): without one the box of the days
  left to capture a town opens at the turn's start, takes every later input and `quit`, and the game
  holds the display and its build slot until it is killed; run a new script with `--seconds 600`.
- **The engine's standing set is not the original's** (E24 M7 T8, R4-1): `h3_towns::Town::standing`
  drops a dwelling its base horde supersedes, the original keeps both standing; read the town's
  standing set through `town::played::standing` (play, the replay, `town-window`), and hire
  through `played::recruiting` (the engine refuses the dwelling, `NotStanding`). Which building
  sells, transforms, summons or is a level's dwelling: the record's roles, never the original's
  ids (`TownCreatures::smiths`, `transformer`).
- **The wire's `object_type` is the rules' id** (E24 M7 T3a2): an event's object type
  (`TimedMarkChanged`, `NothingGained`) is the engine's `ObjectTypeId`, an index into the rules'
  object types, never the map's class (the Stables' 94): take it from the rules
  (`town::visit::stables`).
- **A button held stops the map** (M3 T6b1, design §4.13): from the press to the release only the
  tick runs (the palettes step in memory, no redraw, no edge scroll, no hint); the release's
  millisecond redraws. A list's redraw (a choice, an arrow, Next Hero, a lift that centres, a walk
  that ends unable to move) leaves the status bar empty on screen with the hint in memory
  (MCL-Q22): only another item's hint shows a text again.
- **After a walk the mouse-over has no reach** (M3 T6b3): the facts' reach is the staged hero's
  tile's (the engine's from M4), so the viewer's cursor over the view is then the arrow, where the
  original's is the tile's; a click that starts a walk records that frame even hidden (its
  `cursor` line). A sequence walks a path again only from the staged tile: `walk-stopped`'s first
  run, which clicked the destination again after each walk it ended, became three sequences.
  Since M4 T2b2 a sequence takes that cursor's frame from its recorded timeline (`Start::reached`,
  as the points): a box closed with the mouse over the view checks only when the cursor changes.
- **The input ring counts messages, not actions** (M3 T6b3, design §4.15): a click two, every
  other action one; a scroll's Control key's own down and up and a button's move before it are not
  counted, so a sequence that fills the ring uses keys without Ctrl (`walk-queue`). The ring holds
  only what waits during a step, a walk's frames or a wait: nothing else bounds the actions.
- **The minimap and the status window hold the mouse their own ways** (M3 T6b2, design §4.14):
  while the mouse holds the minimap down only its moves (each drawn, the corner moved or not) and
  its release reach the timeline (`Loop::drag`), the idle step stopped; a press on the status
  window's picture clicks at the release, wherever it is, unless the window was built anew in
  between (MCL-Q23). A sequence's point off the panels that should not scroll keeps out of the
  edge zones: the resource bar's row below y 585 is the bottom one (`status-click`'s first run
  scrolled there at the original's held speed).
- **A situation's underground** (M3 T6b2): the harness explores it whole, waits for the screen
  `adventure` (the underground's button enabled breaks `adventure_map`'s probes) and reads only the
  view's level's heroes into the live part: a recording puts no hero or town below.
- **`choose = true` stages slowly** (M3 T6b1): `choose_each` clicks through every hero and town,
  then the staging's selection and the lists' first slots by their arrows; it needs the
  situation's `select` (the lists' writes) and every path's tile inside the situation's view.
- **The harness's writes run none of the game's updates** (M3 T6a2b): a quest's visitors written
  left the Quest Log as the map's start set it, so the live part reads the shown item's state
  (`Mem.item_states`), never one recomputed from what the harness wrote.
- **A Windows build finds nothing by the build's paths** (M3 T7c1): `env!("CARGO_MANIFEST_DIR")`
  is the sandbox's folder, absent on the user's machine, so every file a command reads comes from
  `--map` (the catalogue beside it, `<map>/../text/keys.toml`) and `--install`; a hand test's
  `.cmd` passes both, master's `clients/map` and `clients/text` copied into `out/win/<task>/` when
  the user's checkout is behind. A new file a command reads goes beside `--map` too. A default
  folder is `h3_battle_client::assets::clients_dir()`'s, never `CARGO_MANIFEST_DIR`'s: the shell's
  Begin hands play `Folders::new`, whose map folder was the build machine's until T8's checkpoint
  (the first M5 kit's shell would refuse play on Windows).
- **A hand-test kit carries its own packs and plays PCM** (M5 T5, the M4 kit's run on
  2026-11-27): the `.cmd`'s `--packs ..\packs` read the user's checkout, newer than the kit's
  binary by then (an unknown quirk flag: two parts never ran); copy the packs the binary was built
  with into `out/win/<task>/` and pass those. A `.cmd`'s PowerShell `Media.SoundPlayer` plays PCM
  only, and the original's samples are IMA ADPCM (format 17): convert them for the kit
  (`ffmpeg -c:a pcm_s16le`).
- **A fault only real Windows shows** (E24 M8's hand test) can be proved on GitHub's `windows-2025` runner by a scratch
  workflow. A hand-test sheet's steps must not depend on where the user leaves a hero; his log files are read before his notes.
- **Before a milestone closes**, read the inbox once for facts told after the window was built (E24 M6: the specialists' Upgrade away from a
  town stood there and on no list). And grep an answered question's id in the other branches of the lane before building it (`git grep MCL-Q127
  origin/<branch>`): M8's close and the last task's L11 both built a refused Host's boxes, the row there having taken the question for answered.
- **A hand-test kit's recipe** (E24 M7, `m7b` to `m7d`): in `clients/`, `cargo build --release --target
  x86_64-pc-windows-gnu -p h3-map-client --bin h3-map-view -p h3-client --bin h3-client` (`mingw-w64`'s gcc and
  g++; about 14 minutes on two CPUs), both `.exe`s stripped (`x86_64-w64-mingw32-strip`). The zip holds `<kit>/`
  (`git archive` of the same commit's `clients/{assets,map,layouts,text,scenarios,situations}` and `packs/`, the
  `.exe`s in `clients/bin/`, the parts' maps in `maps/`; nothing of the original's) and beside it `<kit>.cmd` and
  `<kit>-notes.txt`, both with CRLF: a command and a few exact steps for **every** part, each with what to
  expect and "ok / not ok" (`m7b`'s part 2 was started and nothing pressed: its notes did not guide). Before it goes
  out each part is played by a window script on its own map (`h3play.py`), and the packed `.exe` plays each map
  headless under Wine (`unset TMPDIR` first), its record the Linux build's.
- **A new table in the common catalogue fails the client lane's test** (M4 T2a2):
  `h3-battle-client`'s `text::tests::the_committed_catalogue_parses` lists every original table
  `clients/text/keys.toml`'s keys name (a family's do not count), so a key from a new file
  (ADVEVENT at T2a2) fails `check.sh`'s tests: one word in the client lane's crate, a
  `cross-lane` change with the user's consent, the client lane's inbox told.
- **A text family only the map shows needs `optional = true`** (E24 M6 T6f): the battle client reads
  the same `clients/text/keys.toml` and has no such texts, so without it its catalogue fails to load.
- **A new key or layout table of the map's fails two pinned tests** (E24 M6 T1b2): the map
  client's catalogue keys are listed whole by `h3-map-client`'s
  `texts::tests::the_viewers_keys_and_its_families_alone` (chain the module's `KEYS` there as in
  `texts::keys`), and `h3-map-view`'s layout tests parse a hand-written `LAYOUT`
  (`layout/tests.rs`) that needs every table `AdventureLayout` requires. Both run only in
  `check.sh`'s coverage step (the scoped verify has no client crates): run `cargo test -p
  h3-map-view -p h3-map-client` before it. A key two modules show is listed by one of them alone
  (E24 M7 T2c1: the town's hover shows the garrison bars' `map.garrison.hint.*`, `army::KEYS`'):
  `texts::keys` takes each listed key out of the file once, so a second listing fails with "no
  key".
- **An original text the executable copies is read as a format** (E24 M7 T2c2b): a key's
  original form goes through `printf`, so a text with a percent sign (BLDGNEUT's Citadel: "a 50%
  increase") fails the whole catalogue's load ("Specifier(Some(' '))"), and every key of the
  viewer is missing. Mark such a form `raw = true` (a key's form since T2c2b, a family's since
  E17 M5 T3a). And a new key the client's `texts::keys` does not list shows as its id in the
  frames (`map.town.availa…`): list the module's `KEYS` there first.
- **The coverage gate counts the library's two builds apart** (E24 M6 T1c2): `h3-map-view`'s
  code runs in its unit tests' build (`cfg(test)`) and in the build its integration tests link;
  `cargo llvm-cov` counts a function's regions in each build that runs it, so a function both
  run, each with branches the other covers, fails the 100 % regions (73 such at T1c2, every line
  covered). Test a module's code in one of them (the army dialog's are all integration tests:
  `tests/army_open.rs`, `tests/army.rs`), keep a generic `impl Into<…>` parameter off a function
  with branches (each instantiation counted: `creature::of` takes `At`), and run `cargo llvm-cov
  clean --workspace` before a coverage run of your own (else a stale build's counts come in).
  A window over a screen whose model the unit tests drive (M6's dialogs over the town screen,
  T3b1) is driven by the client (`h3_map_client::town_play::Over`), the model only marking it
  shown (`town::sequence::Window`): driven in the model it ran in both builds. A guard on a
  `match` arm whose patterns later arms share (`Mode::In | Mode::Out | Mode::Swap if waiting`,
  then `Mode::In => …`) can leave a one-character region at the guard's end, or one on the
  scrutinee, that no test counts (E24 M8 T5b2c3b: four, found by CI's run): test such a case
  ahead of the `match` (`town::sequence::Screen::held`). And an `if` without `else` counts its
  implicit else: a defensive test no click reaches (a slot the panel never takes) fails the gate.
- **A unit test that loads the packs needs `std` under its own `#[cfg(test)]`** (E24 M7 T4c1):
  `h3-map-view`'s purity test (`tests/purity.rs`) refuses an `extern crate std` whose line above
  is not `#[cfg(test)]`, even in a `src/**/tests.rs` only the tests compile; a unit test that reads
  the engine's ruleset (`h3_files::adventure::load_rules`, `town::build::tests`) starts with both
  lines. It runs only in `check.sh`'s coverage step: run `cargo test -p h3-map-view --test purity`
  before it.
- **The original's screens are local** (M4 T2a2): a sequence's frame check compares the viewer
  with the screens under `clients/out/map-frames/<id>/`, never in git, so a fresh sandbox records
  each sequence again first (`frames … --only <id>`, one id per run), then checks with `frames
  --only <id> --reuse` while the viewer changes.
- **A box's `[[message]]` tables grew** (M4 T2b1, design §5.4): each holds the box's `style`,
  `chosen` and `marks`, and a button pressed or a picture chosen appends a table of its own, so a
  T2a sequence recorded again (`find-*`, `turn-*`) keeps a live part with more tables than git's:
  expected, nothing of the viewer reads them. A choice's OK is disabled until a picture is
  chosen (styles 7 and 10): a sequence's Enter before the click does nothing.
- **A kept text is a label** (the labels task, ADR-0009): `frames` writes a box's, a level-up's
  and a find's texts as their records (`h3lod.label`), and `h3-map-view`'s `tests/texts.rs`
  fails on a kept live part with anything else (a live part from an older branch, a hand edit):
  label it with `h3lod.label` (a label stays as it is). A recording again may move the
  palette's phase at 0 (`cycles` 10 for 11, two of three runs at the labels task): keep git's
  lines where only the labels were meant to change.
- **A scripted sequence needs the engine's binaries** (M4 T4a2, design §5.13): `frames`' frame
  check and `drawn` make a sequence's record from its `script` with the root workspace's
  `target/debug/h3` and `h3-server` (`H3_ENGINE` another folder): build them first (`cargo build
  --locked -p h3-cli -p h3-server`, about 2 minutes), and again after merging `master` (an
  engine change may change the record: `frames --only <id> --reuse` the 13 scripted sequences,
  ten `game-*` and three `battle-*`, again). Since M4 T6 (R6-12) `engine`, `drawn` and `frames`'
  frame check say a missing binary once, up front (`h3map.check_engine`), and warn on stderr of
  binaries older than the newest `crates/**/*.rs` or `Cargo.toml`. Without them a full `drawn` reports the 20 scripted sequences "not the same" rather than failing (M6 T6d1, again at M8 T8a: `h3-cli` alone missing is enough): build first, or draw those again one by one. Old ones after a merge fail with "unknown quirk flag" (E24 M6 T6h): build both again.
- **A record's gaps are listed** (M4 T4a2): a scripted sequence's timeline differs from the
  original's by `timelines/<id>-gaps.txt` exactly; a gap lifted or new (MCL-Q39 or MCL-Q40
  answered, a fact the record gains) reports "a gap CHANGED": the run's `gaps.txt` under
  `clients/out/map-frames/<id>/` is the new list, copied in under the file's comments once
  reviewed, with `<id>-frames.txt` and `drawn --only <id> --record`. A new one stays
  "new" in `drawn`, `--record` or not, until its `-gaps.txt` is there: an empty file when it has none
  (E24 M6 T6h).
- **A record's find is its walk's** (M4 T6, the reviewer's R2-1, design §5.14): `Found::walk`
  ties a record's visit to the walk whose end visits it (`Visit::walk`: its place among
  `Played::moves`, not among the visits; an empty path is a walk without one); a find built for
  a record without it is told at every visit to its tile as a recording's (its `again`). Its
  level-ups ride on it (`Found::levels`), so a record's `Start::experience` and `level_ups` stay
  empty (the tables' thresholds are a recording's).
- **A record names players by id, the map draws colours** (M4 T6, the reviewer's R3-1, design
  §5.15): an event's `owner` or `player` (`ObjectFlagged`, `TurnStarted`, a hero's owner) is an
  index into the observation's `players`, each with its own `colour`; every M4 game has Red id 0
  and Blue id 1, so the two agree there. Turn it into the colour where the observation is at hand
  (`engine::played`: `Visit::flag`, `OtherOpen`'s colour); a test with ids and colours apart
  (`tests/engine.rs::a_record_s_flags_in_their_owners_colours`) catches a raw id drawn.
- **A record's creature is a content handle, not the original's number** (M5 T4c, design
  §5.29; fixed): the packs give handles in their order (`base` the original's 0 to 117, then its
  war machines 145 to 149 as 118 to 122; `ab` 118 on as 123 on), so past 117 a wire `creature` is
  not the creature tables' (`creature.<n>`, portraits, templates) number (`seq-ask-join`'s
  Peasants, 139, were drawn as Boars, handle 140). Read one through `Loaded::creatures`
  (`engine::Creatures::number`: the handle's key in the rules, the original's number of the key);
  a visit's events come numbered (`Creatures::event`, the kinds `engine::visits` reads: a new
  kind read there joins its match). A test of a new reading takes an AB creature or a war machine
  (`tests/engine.rs::handle`); the recordings' paths read the original's numbers already.
- **A record's walk need not take its whole path** (M4 T6, design §5.13): `MoveHero`'s path is
  what was clicked; the record's `HeroStepped` are what was walked (a visit from beside stops one
  short, an event or a guard's battle earlier). Read a walk's end from its steps (`Move::stops`,
  `Played::ends`), never from its path's last tile; the paths' search must start at the record's
  next walk (two walks can end on one tile). A golden record that stops on "no path given" or
  "a step ... the record's walks do not take" has usually lost a hero's place this way earlier.
- **The painter's live part follows the draws** (M5 T4a, design §5.26): `Painter::scene` moves
  its heroes to where each draw has them, so a record's heroes (`Played::shown`, by the record's
  start's tiles) matched to `painter.live.heroes` after a live walk lose the walked hero (T3b's
  End Turn in place then did nothing: its turn's hero list mapped to none). A live view matches
  by its start's ids (`for_live`'s, given to `live_turns`).
- **A scripted game draws at random in both games** (M4 T4b1, design §5.14): the original's
  draws under the sequence's `seed` and the engine's under its own differ (a level-up's primary
  skill and offers): record the original first, read its draws from the live part (`[[level_up]]`),
  search the engine's seeds (`h3 adventure run --seed`, each a fraction of a second) for the same
  and set the sequence's `engine_seed`; a draw the harness can write (a chest's gold, `visits`)
  is written as the engine's instead. Pick objects whose effects the record holds: an artifact's
  morale and luck (MCL-Q36) or a revisit to a once-per-hero object (MCL-Q42) are gaps, and a
  click's pointer left over the map gives the original's reach cursor after a box (MCL-Q37):
  move it off the map in the same millisecond.
- **The original counts a level before its dialog, the engine at the answer** (E24 M6 T6f): while a
  level-up shows, the hero's level in the original's memory is one above the engine's; compare it
  once the dialog has closed.
- **A level-up in another player's turn** (M5 T6b, T6c): `Mem.level_up_box` takes `hero` and
  `level` from the current player's selected hero; since T6c `h3map.py`'s `level_up_of` names the
  battle's winning hero (and its level) when it is not the current player's (provisional: the
  hero comes from the battle, not the dialog). Every recorded level-up's portrait (`hpl<hero>`)
  names its hero: a test checks them all, a cheap check after a recording.
- **A seeded new game sometimes draws differently** (M7 T6b2; settled at T9): the seed is written just
  before Begin and the menu may draw a few numbers in between, so a run gets other computer tactics
  and starting gold, **from the same seed's stream a few draws on** (`den-eight`'s two outcomes begin
  at draw 1542 and 1546 of seed 1, the only places of the first 19 000 that give them). Not the load:
  recorded alone too. A still that shows them comes back `CHANGED` now and then: `den-eight` as
  67bbc6d89ef77224 (1 of 4 alone), **`tavern-4` as 38838b100949660f mostly** (9 of 10; its kept
  9a8f9261044a798b once). Those digests are the known other draw, nothing to do; another one is a
  change. A new still: the two runs of three that agree. Ours draws a still from its kept part, so a
  still kept stands; only its pixels are then not local (`drawn`'s pixel count names no box).
- **An engine game begun from a situation seats every colour a human** (M7 T9, design-m7 §7.104): a
  map's import makes a seat human wherever a human may play, where the original's recorded single
  game has Red alone. What reads the seat then differs: the Thieves' Guild's kinds, a computer's
  starting row and bonus. `creature::single` in `begin_with`'s setup makes it the original's; it
  moves the setup's stream, so not where the harness wrote the engine's draws (a Tavern's offers,
  the Merchants' stock) from a game without it.
- **A right press's pointer moves with the button held** (M7 T6b3, design-m7 §7.43): the
  harness's `right = true` releases the button after the dump, so the pointer's move to `pointer`
  runs no hover in the original, whatever the press opened (`thieves-den-four-other` keeps Blue's
  hero's name). A model of such a still hovers at the press, not at the pointer.
- **Write a sequence's start fully** (M5 T6c): without `explored = "start"` and `resources` the
  original's map is all explored and its gold bonus random run to run (20 600 to 21 300, `seed`
  or not; its digits are compared in the resource bar), while the engine's start explores only
  the heroes' sight: every frame differs. A town's random name differs too: give it a `name`
  (MCL-Q67). A situation's garrison count must fit the map (at most 65 535) since T6c writes it.
- **A hero's written points need the lists drawn again** (M5 T9c2): a situation whose hero has
  `points` (a boat boarded at the staging takes the day's) must `select` another than the turn
  start's and `reselect` the hero (`seq-find-buoy`); the harness refuses the turn start's own.
  A hero on the tile left of an object is anchored on the object's tile: a `visits` word written
  there finds two objects (`seq-find-fortune`'s hero stands below). The live part's `reach` is
  empty at 0 (no path made): a step's cost is not among Part A's facts (MCL-Q92).
- **The staging's "Adventure Options" hint can time out** (M5 T9c2: 3 runs of 14, `find-buoy`
  twice, `find-rally-flag` once; the same situation ran the next time): run the sequence again.
- **Play's objects are the told ones** (E24 M8 T2b3b2, design-m8 §8.4): in play the art's
  objects are in the order they were told, each index for good; the map's order is
  `MapArt::in_order` (its `order`), never `0..len`: a search for the map's first or last
  object, or anything the draw lists' order decides, walks `in_order`. A record on its file
  (`engine::Art::File`) has them in the map's order, so a test there misses an index taken for
  the order; `script::tests::told_as_drawn` compares the two on Judgement Day's game.
- **A seat over the wire reads its turn after its command's events** (E24 M8 T4a, design-m8
  §8.16): a server answers a command `GameAccepted` first and every viewer's `GameEvents` after,
  and between the two the seat's `legal` still lists the turn it ended: `Remote::play` returns
  after the events. A `GameAnswer` takes the seat's last number (as `Record`): never fold it. The
  seat's `GameTurn` comes after the events: since E24 M8 T5b2a `Seats::play` folds frames until
  it while the seat still acts by its view (`owes_turn`), so a caller that reads `turn()` right
  after a command sees its turn (before, a window's next pass took it for passed). A server's
  seat has a snapshot before its game starts (nobody acting): a view opens only once a player
  acts (`play::view_opens`). The battle client's `h3_view::remote::Client` speaks a battle's lobby only (a whole game's
  `GameCreated` is out of place there): feed it nothing after the welcome. The lobby of
  `remote/tests.rs` is the test's own (the server's registry is not in `h3-protocol`): a change to
  the server's lobby needs it changed too.
- **A live call can grow the painter** (E24 M8 T2b3b2): `paint::live_turns` and `live_walks` add
  the objects told since (`Painter::tell`); the window grafts `Painter::grown` on its start and
  its replay (`Start::tell`, `Replay::tell`) before a `replay.add_*`. A new live call whose
  result reaches the replay without the graft leaves the new objects' tiles without their
  mouse-over records and ambient sounds.
- **Another player's turn's table comes and goes** (E24 M8 T5b1, design-m8 §8.20):
  `engine::played` makes a turn's table for another player's turn only while the record ends in
  it (open) or once it closed with a walk the viewer saw; one that closes unseen leaves the list
  and every later turn's place moves down by one. A live view matching the record's turns to its
  own by their count (`window::grafted`) keeps such vanished turns apart. A grafted turn must look
  alike when run again from 0: nothing a computer's turn decides may look at parts given later
  (the last step stands: `ai_on` takes held steps for none).
- **A computer's walk may have no map hero until it begins** (E24 M8 T5b3, design-m8 §8.21): a
  walk of a hero the record's start does not show carries its look (`Steps::came`) and `hero`
  `usize::MAX`; the timeline finds or adds its map hero as the walk begins (`Loop::came`), its
  losses by type (`End::gone`, `NextTurn::gone`). New code reading a walk's `hero` before that
  goes through `came` first, and a map hero's index is never computed ahead from `see`'s order.
- **On another player's turn the loop's selection is the walker's** (E24 M8 T5b2c1, design-m8
  §8.24): every turn not the viewer's is the timeline's computer turn, whose walker is
  `Loop::index` and `Loop::hero` (lifted); in a server's view (`Hosted::others`, `Draw::waiting`)
  the viewer's own selection is `Kingdom::selected` alone. Code run on such a turn never puts the
  walker back (`lifted`), asks its reach or builds the status window from the selection
  (`choose`): it reads the viewer's hero through `Loop::own_hero_at`, and the four buttons go
  through `WAITING_OFF` (the kingdom's `panels::disabled` knows none of them). A screen hosted
  on such a turn (E24 M8 T5b2c3a, design-m8 §8.26; the town screen's T5b2c3b, §8.27) closes with
  no `Closing::after` and no `select`: the close's whole update (`Loop::town_after`) rebuilds the
  lists from it and asks the selection's status window; its ask carries the turn
  (`HeroAsked::waiting`, `TownAsked::waiting`), since the window opens it later, when the turn may
  have changed; and it sends no command (a server refuses one off its player's turn: the town
  screen's `Open`, a hire's `Recruit`, whose dialog is then laid out from the view, `played::hire`).
- **A window hosted on another player's turn reads the session in its own pass** (E24 M8
  T5b2c3c, design-m8 §8.28): `dialogs::host` never reads the session (the dialog holds it). A
  window that can open on such a turn asks `Session::kept` in its `tick` and closes itself on a
  kept message (the hero screen, the town screen, play's `Watched` for the host's dialogs); a
  window added over the town screen must be dropped by `town_play::Hosted::cancel` and, the
  model's own, by `Screen::cancel`, or the close's fade out shows it. `kept` changes nothing but
  the frames read: the main loop's `waited` still tells the turn after the close.
- **What the loop gives the window is read from its whole list, never taken** (E24 M8 T5b2c4b,
  design-m8 §8.30): the replay runs the loop again from a kept change (a `give` before its
  furthest run, each `hear`, `keep`, `expire`), and its kept changes are clones made before the
  window read anything: a list the window takes from the loop comes back at the next run again
  and is sent twice. The chat's typed lines are the view's whole list (`Loop::typed`), the window
  sending those past the count it sent (`said`, reset with the replay); a line from outside goes
  in by `Replay::hear` (every kept loop told, run again from it), never into one loop alone.
- **A host's fact given to the loop is kept in `start` too, and told once** (E24 M8 T5c1,
  design-m8 §8.31): the window's `--check` replays its own run headless from `start`, so each fact
  the window gives the replay (`expire`, `keep`, `hear`, `timer_left`, since T5c's check
  `grow_turns`' grafts) is pushed into `start`'s lists as well (`TurnClock::expiries`, `lefts`,
  `ChatStart::heard`, `host.kept`, `host.grafts`), or the check fails at it. And what the replay
  reports as far as it ran moves back when it runs again from an
  earlier change (`timer_at` gave the first turn's start again after a later fact): a fact told
  per start is told only for a start later than the last told (`placed`).
- **A window's error drops its report** (E24 M8 T5c's check, design-m8 §8.33): `connect --window`
  that fails mid-run prints only the error (`goodbye: IdleTimeout`), never the view's lines, so
  when it failed is not in its output: the server's journal (`data/whole/<game>.journal`,
  `Absent` lines between the 15 s `Elapsed` ones) or a timestamp at the process's exit tells it.
  A seat that sends nothing for the server's idle timeout (300 s) is closed whatever pongs its I/O
  thread answers: the seat's keep-alive (`Remote::keep_alive`) runs at each drain only, so new
  code that holds the window on the viewer's own turn without draining (a dialog) for minutes
  needs one.
- **A hot seat's record start holds only the heroes in sight** (M5 T6c): play counts a hot seat's
  humans from the situation's hero owners too, and the record player takes a hot seat's start,
  turns and computer walks from the recording when its live part hands the seat over
  (`[[seat]]`); the record gives Red's walks and the battle Red defends.
- **A scripted computer** (M5 T6c): its walk must be cut into moves its explored tiles allow
  ("goes to an unexplored tile" otherwise); a computer turn's start places its heroes where the
  recorded walk ends (a fixture without it gets the facing wrong); the original's computer splits
  its army before a battle (`army split` commands for its player, `seat-defend-*`); a seed search
  over a battle needs adaptive commands (the damage follows the seed). `h3 adventure run --humans`
  names the humans of a scripted game (E24 L12, MCL-Q83 (a)): without it every player is recorded as human and Auto Combat greyed.
- **A hidden cursor is not a lost one** (M5 T10b, design §5.46): after `set_cursor(None)` the
  window holds no hardware cursor, so `hardware_cursor()` is false while the cursor is only
  hidden; a hardware cursor SDL could not make again is `cursor_lost()`. Taking the first for the
  second switched a battle in play to the drawn cursor at its first hidden moment.
- **A battle's switch fades in the battle before its first activation** (M5 T6c): the first frame
  is the battle as built, in the defender's colours (a player's defender only; a monster's
  battle unchanged); a siege's first frame probably already shows the Catapult's first shot (the
  engine's opening snapshot comes after it; inferred). The two humans' seat relies on the
  session's order: the acceptance first, each player's events with its snapshot, then the turns.
- **A path's arrows: the engine's keep their order** (M5 T7b): `timeline::chain` orders a set of
  arrows by each one's single neighbour and gives none for a path turning back beside its start
  (east, then north-west onto the tile north of the start); the host's reach is ordered
  (`in_order`), the start's paths are `chain`'s.
- **Play centres on the selected hero, not the situation's `view`**: compute click points from
  play's own view under Xvfb (`seat-human-hero`: the hero (408, 280), the town's entrance
  (312, 216)).
- **The water after a return is run to run** (M5 T6c): its frames after a battle's return depend
  on the palette's phase at 0 (`seat-defend-town`, `-garrison` at 16 860 and 17 040: 0 px at one
  phase, 30k to 38k at another); a new `frames` run may show those two lines changed (MCL-Q81).
- **`frames --reuse`** compares the original's kept screens again without Wine, but replaces the
  kept live part with that run's. `cargo build -p h3-map-view` does not rebuild the `h3-map-view`
  binary (it is `h3-map-client`'s).
- **A battle plan's attack mark is a turn late, a war machine unplayed** (M5 T6b): the mark the
  plan reads at +0x4A follows the last pointer over the battlefield, so a table plan's first
  strike lands a turn after it was ordered (the same every run: plan for it); a hero's Ballista
  under Artillery is the human's to play and no plan plays it, so the battle stalls: give the
  sequence's heroes no war machine their skill hands over.
- **A battle in a sequence runs on real time** (M4 T5a, design §5.19): `h3map.py`'s battle step
  plays it with the clock running, so its situation must have one outcome however long it runs (a
  sure win without losses, a retreat) and nothing after it may draw at random (a level-up's
  offers, Necromancy's sound); the inputs after it count from its `battle` line's millisecond (the
  battle takes none of the sequence's time), and from its result window until the map is the
  active manager again nothing is kept.
- **A battle sequence is a scripted game** (M4 T5b2, design §5.21): the viewer hands over only a
  record's battle, so the situation must agree with the engine's start (the new game's explored
  tiles, the gold bonus: a random one may give an artifact that widens the hero's sight) and the
  engine's draws (guards' counts, a mine's split) come from the map and its `engine_seed`: write
  them for the original (`visits`' guards) after reading the record, search seeds for a count whose
  experience reaches no level (a level-up's dialog holds the map), and keep the engine's script's
  battle commands in step (a changed map or seed changes them: `system battle defend` for the
  guards, the attacker's shots read from the record's legal commands).
- **A hero lifted and a hero on its tile differ by one unit** (M5 T1a, design §5.22): the lifted
  hero's pass 9 blends it 50/50 over itself, which drops each channel's low bit, so a frame
  difference that brightens a hero's whole picture by one unit (no shape changed) is where it
  stands (+0x1EC), not its pose. And a `Draw`'s `frames` counts 0's redraw's step: one more
  than the timeline's `objects` (`State::objects`) at the same moment.
- **Two tests pin the recorded sequences** (M4 T2d1): moving a task's sequences from
  `to-record.toml` into `sequences.toml` fails `sequence::tests::reads_the_recorded_sequences`
  (their count) and `timeline::tests::the_walks_frames_are_m2_t3bs` (the ids replayed, in order)
  until both list them; `drawn` then reports them `new` (`drawn --only <id> --record` each).
  Since M4 T6 (R6-7) a scratch file's run keeps no live part in `timelines/` (nor a sound run):
  once moved, `frames --only <id> --reuse` over the recording's `--out` keeps it, then `drawn`.
  A sound run's samples (M5 T5 part three) are compared by `sequences` too: its
  `<id>-sounds.txt` must be in `timelines/` before `drawn` visits it.
- **A hot seat's second End Turn within 3 s of a start** (M5 T5, design §5.31, MCL-Q74): the
  start asks the date's window for 3 000 ms, and a cover drawn while it still shows does not
  build it again (`seat-new-day-quick`: day 1's window over day 2's bar, no `newday.wav`); a
  sequence of the usual hand-over ends the turn after it (the redraw after 7 360 when the start
  came at 4 360: the `seat-*` End Turn at 7 500). Each OK in the cover's first 1 759 ms adds the
  4-s wait; a later one waits for `NewWeek.wav`'s end, 5 759 ms after the cover (part four:
  `seat-clock-ok`'s OK 2 000 ms into it started Blue's turn 3 759 ms later), so an input meant
  for the next turn goes after that. A sample's channel (the game's handle) is not always the same from run to run where
  it starts while another plays (`seat-new-month`'s click at 12 300: 0, then 7); its time and
  length are.
- **A hot seat's views and choices** (M5 T5 part three, design §5.31): the live part's
  `[chosen]` and `[hover]` are its viewer's alone; another human's turn takes its seat's
  `selection` and maps its heroes by their colour (`NextTurn::list`), and a day's `list` remaps
  the viewer's choices only on its own turn (Blue's list had wiped Red's choice of its hero). A
  seat's `selection` exists only where its start's date window gave way within the run (3 000 ms
  after the start): a sequence ending sooner needs none.
- **A turn timer ahead of the frozen clock expires at once** (M5 T5): the expiry and the
  warnings take the time since the timer's start unsigned, so a start written for the next
  millisecond reads as 4 billion ms ago (the expiry's box at the step to 0, the redraw never
  due). `h3map.py` pauses a timed hot seat's timer through the staging (+0x10) and restarts it
  only once the clock stands at 0 (§5.32's sequences build on it).
- **The clock's phase and its samples** (M5 T5 part five, design §5.32): the warnings' 60-ms
  poll is not written by the harness; the recordings poll at 59 modulo 60 (the staging's last
  millisecond's tick), which `paint::STAGED_TICK` gives every timed sequence: a staging change that
  moves it shifts every warning. A sound run's compared samples hold the step sound's loop (loops
  0) since part five: a walk in a sound run lists its `horse*.wav`. In play the session reads the
  host's clock less the time held (`play::Kept`, MCL-Q76): compare a session deadline with
  `Kept::clock`, never with the window's milliseconds.
- **The clock's sequences are long** (M5 T5 part four, design §5.32): a one-minute turn's expiry
  box opens at 60 001 and closes itself at 75 001, the next cover in that millisecond, so an
  input after it is placed by a first run's timeline; record them with `frames --sparse` (about
  23 ms a step, an 83-s run 29 minutes plus the staging; 55 to 75 ms a step without it) and chain
  the runs in one script waited for once. A long run's `states.jsonl` and frames take 50 to 70 MB
  under `--out`: size the ballast with room below (the free bytes modulo 4 GiB toward 1.4 GiB).
  A step's cost was half `cycle_now`'s tables and DEF palettes read again each millisecond
  (cached since part four); the rest is the clock's 500 reads and three acknowledgements.
- **Stop the ballast watcher after the recordings** (E24 M6 T6d3a): left running through a cargo
  build it grew the ballast in whole 4 GiB steps to 11 GB; stop it and delete the ballast once
  the recordings end, before coverage or the checks. `h3play.py do`'s shots go to
  `clients/out/play`, not to `run --out`'s folder.
- **A hero's secondary skills written show at the walk** (M4 T2c, design §5.5): a situation's
  `secondary` is written without a selection (none of another hero to make), after the status
  window at 0 was built; the walk's first step builds it again from the hero. So the skills
  written, and the type's own they clear, must not change the morale or luck shown (Leadership,
  Luck): `level-up-one` and `-none` give a Cleric (Rion: Wisdom, First Aid) eight skills without
  either (their first staging, Mephala's Basic Leadership cleared and Expert Leadership written,
  differed from 100 in the morale's icon alone).
- **A cast's facts are read around the click's millisecond** (E24 M6 T5d1, design-m6 §6.23): a
  hero's `mana` in a situation is a write that needs a `select` of another hero than the turn
  start's, so the casts' situations give the spell points by the hero's class (an Elementalist,
  17: 30); Fly and Water Walk spend in the click's millisecond and a box opened there leaves the
  window manager's answer at -1, so `frames` takes the mana as the book opened and the spell from
  the clicked place (`clicked_spell`). In the viewer a box that empties the queue still moves the
  mouse's point to the latest dropped action's (`Loop::run`): the next poll draws the cursor there.
  A cast that relocates (Town Portal, E24 M6 T5d2b1, design-m6 §6.25) writes the hero's tile and
  reveals in the click's millisecond, its dissolve under way when the state is read: `frames`
  reads the explored tiles as the book opens and writes the table's `revealed` as the difference,
  `to` the selected hero's tile. The traveller stays lifted (no visitor set, MCL-Q219): find it by
  its record, not its town's visitor. A cast with a target (E24 M6 T5e, design-m6 §6.27) opens an 800 × 600 dialog
  whose mouse moves write the window manager's answer (0 off the view, 1 over a tile it takes):
  `frames` takes the spell from the dialog's vtable (`BOOK_TARGETS`) and `Mem.message_box` must
  leave the dialog out, or the `[[cast]]` table reads spell 0 and a box with no text (`told`
  −2). Its cursor's frame changes at the move, its point only at the next mouse poll. So does any
  new dialog a cast opens (Town Portal's town list, T5e part B, design-m6 §6.28: `TOWN_GATE_VTABLE`
  in both, else its rows' names read as a box's text).
- **Play's cast-button book closes through the loop's cast list** (E24 M6 T5f1, design-m6
  §6.29): the window gives every close a cast at the close's millisecond before `close_book`
  (`Loop::add_cast` and `start.casts`, `cast_boxes`, `cast_gates` alike, or the headless check
  differs): the engine's, else `Cast::closed`. A close with no cast given at that millisecond is
  the hosted dialogs' whole redraw and a cast given at another one is never played. A played
  cast's `spent` is only "spent" (`Cast::played`, `spends_at`): the drawing takes it at its own
  millisecond, so its value is no check; a recording's still is. GENRLTXT 66 is Visions' alone:
  Disguise shows no box (read and recorded, `cast-disguise`), whatever a note says.
- **One game at a time:** `h3mem.Mem()` takes the first game process it finds, so a `still --keep` game left running makes the next still read it (T5a); stop it first (`wineserver -k` with `h3drive.env()`). At a human player's turn start the selected hero is off its tile until the view moves: find heroes by their records (`Mem.hero_on`). Killing `h3map.py` itself leaves `Heroes3.exe` running too (M6 T6d1): `wineserver -k` with `h3drive.env()` after it.
- **A dialog over the hero screen on the frozen clock keeps its cursor where the clicks left it** (M6 T1b1 part two): the pointer moved after them is drawn only as the loop runs on, so `h3map.py creature` steps the frozen clock (20 × 10 ms) after each input; the dialog's creature steps with it (read item 201's group and frame at the capture, as `creature` does, never assume group 2's frame 0). An item's hint stays in the status line after its click (the Dismiss's under its question): ours hovers the point before its press. The hall and a building's dialog (E24 M7 T4b1) answer a
  move's hover at once but draw the cursor at the next mouse poll (a 33 ms grid of the clock, its x
  even): `hall_pointer` steps the frozen clock until `Mem.cursor` stands at the point.
- **A timeline is a line per change** (E24 M7 T4b2): a label with a newline (the build dialog's
  requirements, "Requires:\nFort") splits a line and breaks the readers; `hall_over_items` writes
  a label's newlines as spaces, the stills keep the text whole.
- **A hosted screen's close is the start's too** (E24 M7 T3a, design-m7 §7.20): play's `--check`
  compares the window's changes with a headless loop made from `start`; a close told to the replay
  alone (`Replay::close_town`, `close_dialog`) leaves the headless loop asking the screen again,
  every change after it differing (`headless: 35 of 45`). Push the ask's millisecond and its
  `Closing` into `start`'s `Hosted` (`closed`, `closes`) too, as the army dialog's and the town
  screen's hosting do; a screen that did not open its millisecond in `closed`.
- **The selected hero's walk lives apart** (E24 M7 T3b2b, design-m7 §7.24): the loop keeps the
  selected hero's tile and facing in `Loop::hero`, written back into its map hero
  (`Loop::heroes[index]`) only at another choice (`Loop::heroes()` merges them for a reader).
  Code that clears the selection must write it back first, or the map hero keeps its start's
  tile and facing (a hero gone into a garrison came out facing right).
- **The hero set reads Enter and Escape as the screen's close** (E24 M6 T5c1): `h3map.py hero`
  compares no box and the cursor as the map's after an entry with `key:enter` or `key:escape`
  (`HERO_CLOSES`), even where the key closes only a box or the spell book over the screen; close
  those by a click (the book's close area, a box's OK) in the hero set. The book set
  (`h3map.py book`) takes them as the book's.
- **A parked pointer is an input too** (M6 T1c1, the army dialog): the harness parks the pointer off the dialog after the inputs, and a dialog whose status line follows the mouse (the army dialog's hover over nothing empties it) shows that move: ours must be given the park's hover (`h3map.py army_ours` adds `hover:790,595`), or its last text stays. The market's status line empties when the pointer leaves the window (M6 T6d1): its hover recordings take `pointer = "keep"`.
- **A dialog's hover skips some disabled items, not all** (M6 T2a, the recruit dialog; M6 T3b2a, the hero screen, design-m6 §6.7): a mouse move names the newest item whose box holds it and whose state has the flag 2 (`dialog_item_message` 0x5FE4F0 type 4), hidden (flag 4 cleared) or disabled with 0x1000 (state 8) alike: the hero screen's empty positions, Dismiss, Tactics and Split, the army dialog's Split take it (`Dialog::item_at`). The recruit dialog's Recruit, disabled through its own `enable` (vtable +0x24, state 0x20), shows no hint (`Dialog::item_taking` there). Read how a dialog disables an item before choosing the hit test; record a disabled item's hover. And a disabled scroll bar is drawn darkened (`dialog_item_darken`), a disabled button only by its frame 2.
- **A situation's `resources` need a hero chosen back** (M6 T2a): the harness writes them before a selection that redraws the bar and refuses the turn start's own hero (`select = { hero }` of Red's one hero fails): select a town and `reselect` the hero. Since T2a `creature::begin` starts the engine at the difficulty whose human start the `resources` are (Normal's `[20, 10, 20, 10, 10, 10, 20000]`, Impossible's zeros), so a dialog that shows the treasury agrees; other values leave the engine at Normal. They must also equal one difficulty's human start row (M6 T6d1): otherwise the engine starts at its default difficulty and the treasuries a closing recording compares differ.
- **A hosted window reads a hero's army through `Session::army`** (M6 T2b): since E24 M8 T3d the seat's view (the session's `GameArmies` place the creatures joined and a battle's survivors, SRV-STUB-9 lifted; `Host::army` gone). Its decision is the seat's own since E24 M8 T3a (the session's `GameDecision`, SRV-STUB-5 lifted): `Session::view` shows the hire open, `Session::decision` reads the same view.
- **A hosted hero screen's moves reach the map only at its close** (M6 T3c1b, design-m6 §6.11):
  the timeline knows nothing of the screen's commands while it shows; the host gives the close's
  `Closing::after` (`engine::town_after` of the engine's views at the opening and the close: the
  rows, the status windows) and `TownAfter::dismissed`, the dismissed hero by its record's index
  (its `hero_type`, as the mouse-over names heroes), not its id. The dismissed hero is the shown
  one, which a kingdom row may have made another than the selected one: the selection stays then.
- **A hosted window's frame draws through `decoded::paint`** (M6 T4b4, the meeting; one way for all
  since M6 T8, design-m6 §6.52): an input draws more new pictures than its answers say (a select's
  frames, the creature dialog's question), and a picture not in the batch failed the draw, which
  ended play. `paint` decodes what the batch lacks; a draw that still fails closes the window. And
  while a window over it (a portrait's hero screen) takes the inputs, the host must still follow
  the pointer and the modifiers (`dialogs::Hands`, first in its `take`), or its move at that
  window's close is at a stale point and its next press splits with a Shift let go long ago.
- **A new hosted window's whole list** (M6 T8): `Attended` beside `Dialog` and a line of `WINDOWS`
  in `play/tests/hosted.rs`; design-m6 §6.50, §6.51, §6.52 end each with "A new hosted window", and
  §6.54 has the creature dialog's `creature_steps::Clock`. What the map is told at its close comes
  from `Session::closing_view`, never `view` (a day on when the turn ended under it); a view's
  `tick` stays true once the game ended, so a window asks `passed`.
- **A held popup ends at a left press or release too** (M6 T8, `popup_run_held` 0x602A40), its click
  dropped: a model's test that "a left press under a popup does nothing" pins a misreading. The left
  release after it is still a move at the mouse, so the window's status line may change.
- **A template pushed onto the painter's art in play ends the view at the next reveal** (M6 T8,
  R1-1): `Painter::tell` compares the told templates by number. Draw a picture of the client's own
  through `Drawn::own`.
- **A test that needs the installation passes without it, on GitHub too** (M6 T8: `with_assets`,
  all of `play/tests/hosted.rs`, `script/tests/visits.rs`, `windows_game`'s drawing): a green
  `ci-clients` says nothing of them; run the three crates' tests here with the original data.
- **A game's script by the map's own order** (M6 T7, design-m6 §6.55): a day begins with the hero
  list's first hero chosen, the list in the order of the hero types; the Black Market's draw moves
  with any object added to the map (and the final hash with it); a script's creatures are the
  packs' indices (the Ballista 119, not 146); a dwelling's hire is a question first (`answer offer
  accept`) and a War Machine Factory's dialog stays open (`answer hire close`); an `assemble` names
  the place of the part worn last, as the window does.
- **An index in a contract type shows in the games' `expect` lines** (M6 T8's merge, E12 T44): the
  report prints commands as the engine names them (`MapGarrison`, not `MapGarrison { garrison: 1 }`),
  so a field gone from the contract fails the window games, which no gate runs: grep
  `clients/map/games/` for it.
- **A unit test of play's town screen needs the game's templates and a kept message due first**
  (E24 M7 T6d4, design-m7 §7.54): `play::tests::MapFile::new` writes a situation with the
  writer's own templates, which hold no town ("town at [20, 20]: no template of faction 0"):
  write a town's map with `situation::map_bytes` and `files::templates` of the installation's
  archives (the test then installation-gated, as the spell book's). And `town_play::Hosted` holds
  the session for its life, so a test cannot move the hot seat while it shows: make the kept
  message due before it opens (`viewed.waits`, the other's End Turn) and open the window by
  `input` alone (it reads no session), then `tick` (the pass that asks `Session::kept`).
- **An open level-up refuses every town command after it** (E24 M7 T6d4 part b, design-m7
  §7.55): a town command the engine takes with heroes in the town can give them a level with two
  offers (the Academy's experience: an `Open`, a build's visit, `MCL-STUB-205`), and the engine
  refuses each later `GameCommand::Town` (`check_ready`) and the bars' moves (`check_managing`:
  a level-up is no decision that manages) with `DecisionOpen` until it is answered. A town screen
  that sends such a command must answer its level-ups before the screen's next command (the
  visit's: `town_play::levels`), or the map asks them after the close (`opened::over`, below). And a hero's entry's level-ups ride on the walk's
  find (`Found::levels`) but never come due on the map (a town's notice gains no experience):
  only the town screen's host answers them.
- **A decision nothing of the view asks is asked, never answered** (M7's review, item 3, the user: "Players should
  always get their rightful choice"; design-m7 §7.106): a new place that leaves one open needs no closing answer
  of its own. `window::opened::over` opens its box or window on the idle map at the loop's next pass; call it by
  hand only where the original opens it in the same millisecond (a battle's return, its last level's close). It
  counts on `Replay::settled`, so a state of the loop that holds the map must show in `Loop::free`, or the box opens
  over it. What it cannot lay out ends play with an error: give a new decision its question (`visits::opened`) or
  its window (`Notice::of`) with it.
- **The timeline's tests of a battle:** a `Start::host` set from the start makes the loop wait for the host's result
  (`Hosted::battles`); give a find of the host's with `Loop::open_find` on the running loop instead.
- **A combination's question after a drop comes before the original's redraw** (M6 T3c2b1,
  design-m6 §6.13): `combination_prompt_after_equip` runs after the equip and before the
  screen's redraws (the hero screen's and the meeting's, T4), so the box shows over the screen
  as it was before the drop while the original's hero record wears the artifact already; ours
  sends the drop's move at the answer (`hero::Open::pending` until then), and a recording's
  after-state read with the question open needs that move applied (`h3-map-view hero` prints it
  so). The memory of asked combinations (the player record's +0xE8) is the client's, per
  session (the user's choice): a recording's run starts with none, as a new game.
- **The meeting's whole redraws hide its status line** (M6 T4b2b, design-m6 §6.18, MCL-Q210):
  the chat's edit 300 lies over the line, the last item, so every redraw of the whole window
  (each left press's end, Split's and the arrows' clicks, a right press's yes, the modal creature
  dialog's run) draws the line's picture over the text until a hover over another item; a
  host that draws the meeting must keep `meeting::Open`'s draws (the cover and the selection's
  frames, which are no items), not the window's alone. A recording that keeps the pointer on a
  pressed item shows the line empty.
- **A hero screen's situation gives the experience and the Catapult** (M6 T3b1): a new game draws
  each hero's starting experience (the original's Orrin 46, the engine's 66) and the original
  gives every hero the Catapult at position 16, a map's artifacts or not, while the engine gives
  none (MCL-Q204): a situation for the hero screen gives `experience` and `worn = [[16, 3], …]`. A
  `tight` hero is tight in the original only by the harness's write after the staging (the
  original resets every placed hero to loose, ADV-QUIRK-8). Its heroes are numbered in the hero
  list's order (`--hero`, the harness's `hero`): the types' order at a new game, not the file's.
  A new hero's tactics flag is on in both games, the skill known or not (T3b2a: the hover's
  Tactics text reads the flag alone, the button's selection only with the skill).
- **A situation with teams needs an enemy** (M6 T2b, `recruit-ally`): with `teams_in_map` the engine reads the teams from the map, and when every other player is the human's ally the engine ends the game by conquest at the first command's end (`LastTownLost`, `GameOver`), so no decision opens: give a third colour a hero of another team.
- **Driving the window under Xvfb** (M2 T4b1): `xdotool click --window <id>` sends a synthetic
  event that SDL ignores; move the pointer with `mousemove --window` and click with a plain
  `xdotool click 1` (keys with `key --window` arrive). The window takes several seconds to open
  while the archives load: wait for `xdotool search --onlyvisible --name h3-map-view` before
  sending anything, and keep the run's output out of the repository. In play (M5 T4a) a new
  view's window is a new one (search again after End Turn passes the turn); `--check`'s seconds
  are the whole play's, so a script longer than them is cut silently; a root screenshot
  (`import -window root`) shows the window centred on the screen and no hardware cursor.
  Whether the hardware cursor shows (M5 T13: the fifth hand test's cursor after a battle) is
  asked of the X server: XFixes' cursor image (`python-xlib`, `xfixes_get_cursor_image` polled
  beside `h3play.py run`), SDL's hidden cursor a 1 × 1 image with no visible pixel; F9 sent by
  `h3play.py`'s `key` did not reach play there (no `the cursor's kind` line). Play's report lines
  on the cursor come at the hand-back: the timeline can hide it later (a dissolve), so a line that
  says it shown proves nothing about the frames after it.
  `play` reads a map as the game keeps it (M5 T4b): a situation's map written by
  `h3-map-view situation` is not compressed, so `gzip -c` it first ("not a gzip-compressed map
  file"); a record of it is played by `record --record-map` on the gzipped file (its hash).
  A shipped map is gzipped already. An acceptance game's script (M5 T4c, the log's "part four")
  avoids objects the engine does not model yet (an Obelisk, a blocker until E09 increment 8, TWN-STUB-17:
  drawn and hinted from the file, a click shows no path, a key's step onto it is refused) and
  monsters' zones (a battle ends play, MCL-STUB-6); `tesseract` on the status bar's crop (white
  text thresholded) names what is under the pointer, which finds the tiles to click.
  Under `--check` a hosted battle's human turns are pressed by the battle client's presser 400 ms
  into each (E17 M5 T2b), whatever the mouse does: a battle by hand needs `play --by-hand` (M5
  T7b). A game by hand: `h3play.py` (the runbook, "A game by hand in play"); End Turn asks the
  move reminder's question while a hero may move, and a new week's box follows the cover's.
  `h3play.py` needs `xdpyinfo` (`apt install x11-utils`; not in the sandbox's image, M5 T9b).
- **A server's seat's window opens black** (M8 T5c3, design-m8 §8.34): `connect --window` opens
  its window before the game runs (`online_viewed` waits headless for the seat's first observation
  inside it), so `h3play.py` finds a black window while the server waits for the other humans: a
  command file awaits the view's frame first (`await 5 5 ad9252 300`). A pixel awaited for a new
  day must be of that day's digit alone: the status bar's (772, 585) is white on days 1 and 3.
- **A server's seat's window plays its battles by hand under `--check`** (M8 T6a, design-m8
  §8.35): `online_in_window` sets `by_hand` for every unattended run (T5a), so a battle hosted
  there waits for the mouse forever (the battle client's turn served, no presser); a runner's
  battles need `connect --pressed`. The loopback host's games (`remote/tests.rs`) have no battle
  computer unless a test asks (`uploaded_pair`): without one a monster's side never acts and the
  battle hangs; nor does it read a clock unless a test says (`Loopback::elapse`).
- **A battle against a waiting seat ends twice** (M8 T6b1, design-m8 §8.36): the battle seat sees
  its end in its last `Snapshot`, the map's `GameEvents` that end it (the defender's level-ups
  among them) come later, and the levelling seat's `GameTurn` after those: a return that reads the
  record at once lays out no level-up and the server waits for an answer no view asks
  (`Seats::await_end`, `owes_turn` counting a levelling seat). The server's computer walks a step
  a command, attacks from beside with a command of no step and may walk on after its win: a
  defended battle sits in its walk by its moves (`Defend::moves`), and a graft's mark counts it
  (`Mark::defended`); anything new a computer's turn takes between a walk's parts must be in the
  mark, or the window's headless check, which has every graft from 0, waits where the live view
  did not.
- **A battle's clocks are read by its host pass, never by `tick`** (M8 T6b2, design-m8 §8.37): the
  window calls no `tick` while it hosts a battle, so a clock told then (a duel's after each
  command, the turn's resumed at the battle's end) is stamped where it is read
  (`Session::side_clock`, `battle_ran`); one left unstamped counts from the stamp before the
  battle (its whole time taken off the turn). A side's run-out may never be told: the server's
  computer plays the side at once, and when that command ends the battle the clock after it has no
  duel; the view takes an action told while the side's turn waited, no command sent, for the
  computer's (`Kept::duel`, `Viewed::serve`). A test that idles a side waits for its turn shown
  (its targets answered: `GameSeat::turn`) first.
- **A level-up holding a server's game leaves the seat without a turn** (M8 T6b3, design-m8
  §8.38): while another player's level-up holds it the server tells the waiting seat no `GameTurn`
  (its clock's `waits`), and after a command of the server's own in the seat's turn (the system's
  default answer at a level-up's run-out) the events clear the seat's `legal` before its
  `GameTurn` comes, maybe in a later read. Code that takes `Seats::turn()` none for a turn passed
  (the window's expiry) counts `Seats::owes` and the clock's `waits` as the turn held;
  `await_turn` never waits for a waiting seat's turn (it fails after a silence).
- **The battle client's boxes over the map take the battle client's catalogue** (M8 T6c, design-m8
  §8.39): the map's catalogue (`crate::texts::catalogue`) holds none of the battle client's keys,
  so a battle client's dialog laid out over the map (a hidden battle's question, its result
  window) through it shows the keys themselves (`result.title`, `hero.base:mephala`); it takes
  `hidden::catalogue`'s (read at the window's start, not at the battle's end). A runner that
  wants Auto Combat's retreat question needs the retreat test's yes (BAT-AI-024): a hero with
  2000 experience or 1000 in artifacts, a Tavern town of its own, the gold for the price and 2500
  more, a loss predicted and the odds below the threshold; the offer needs an enemy hero (against
  monsters the OK retreats at once).
- **A window file's first run after a VM restart falls out of step** (M8 T6c): `h3play.py` times
  its lines from the window's appearance, and a cold disk cache delays play's first view by half
  a minute (the LODs read cold), so the early inputs go to a window still loading and the game
  goes another way (a different replay, play ended by a stray Escape). Read the installation's
  `Data` once first (`cat original-data/install/Data/* > /dev/null`) or run again.
- **An untimed server game's headless seat waits for ever after the window quits** (M8 T6c): the
  plain player leaves only once its view's day passes `--days`, so a window that quits in its own
  turn before that day starts leaves it waiting; the window ends its last day's turn before it
  quits (a timed game's turns run out by themselves). **Since E24 M8 T8a nothing else ends it:** a
  waiting seat keeps its connection (`Remote::keep_alive` in a wait), where the server's idle
  timeout closed it after 300 s: every script's wait and every runner needs an end of its own.
- **An online window runner waits for a fact, never for a time** (E24 M8 T7e, T8b): a line of `seats.sh`'s
  files waits for what a window's report or the journal says (`<seat> report <regex>`, `<seat> journal
  <n> <regex>`), `begin.online.windows.txt`'s for a pixel: on a loaded machine a key sent before its
  box is open is lost. `h3play.py do` finds its window by `H3PLAY_DISPLAY` and `H3PLAY_TITLE`;
  `slow_wire.py` between makes a wait last.
- **An online window runner builds in release** (E24 M8 T8b): a view's check takes a reach's answer as
  come at its ask (`Session::moves`), so a window slower than the server's answers (a debug build's)
  fails it.
- **What an ended or lost seat says is a box, not an error** (E24 M8 T8b): any error of the view, or of
  what comes before one opens, with `Online::gone` set becomes a box over play's last frame
  (`leaving/gone.rs`, `play::gone_told`), then the main menu; the report has the cause, the frames of a
  view ended so are not checked. After play every host calls `leaving::closing`, or a dead seat's token stays
  in `seats.toml`.
- **An answer held from before is taken for the next one's** (E24 M8 T8b): an ask to pause read an older
  ask still held as its answer (`remote/leave.rs`): a request that waits for an unnumbered message
  drops the held ones of its kind first.
- **A seat taken again opens where the game stands** (E24 M8 T7e, `Seats::opening`): only a seat in its
  game's opening starts at its record's start; a client started anew otherwise showed day 1 again.
- **The server's presence messages are no part of a record** (E24 M8 T8b7, protocol v157): `SeatAway`,
  `SeatBack` and `GameHost` are unnumbered, told afresh at each join; a hand-over or a defeat ends an
  absence with no `SeatBack`. A test host calls `GameSession::tell_presence` after each step, or tells
  none.
- **An ended game counts for no creation** (E24 M8 T8b7): whatever keeps one alive needs a bound of its own
  (`Lobby::may_stay`), or one address piles up threads.
- **The setup's last flag press can leave a name without a colour** (E24 M8 T7e, CLT-Q94's rule): Begin is
  then refused with too few players: a script counts the flag's presses.
- **A guest sorts the host's list by the order it came in** (E24 M8 T7d): ties need that order, so its rows
  carry made-up file names; sort a list of your own by them and it differs from the host's.
- **A player's text in a drawn row needs its braces out** (E24 M8 T7c): the text drawer reads them as its
  colour switch, and the server takes them in names (`network::rows`).
- **A bigger shell screen can overflow a test's stack** (E24 M8 T7d): a replay held two scenario screens by
  value and a test's thread has 2 MiB: box the large ones (`Replay::menus`).
- **A Smacker clip's frames count from 1** (E24 M8 T7e): `SmackGoto`'s share of *n* twentieths is the *n*-th
  frame, none and one both the first.
- **One SIGTERM only drains `h3-server`, the second stops it** (E24 M8 T8a): a runner that restarts
  the server sends two, waits for the process, then starts it on the same data directory.
- **Attaching gdb to a client breaks its connection** (E24 M8 T8a): the process stands still, the
  connection is taken for lost, and what follows is the re-join, not the fault looked for. Read the
  journal and the report, or print.
- **Never merge in a worktree a runner builds from** (E24 M8 T8a): the runner compiles and reads the
  tree (scripts, tables, situations) as it goes, so it runs a mix of both sides: merge before it
  starts or in another worktree.
- **A told fact goes into `timeline::Sighted` alone** (E24 M8 T9 fm1, design-m8 §8.51; an event's by
  `engine::changes::object_told`): play, the grafts and the record player take it from there, and
  `paint::running` compares the running map with its folded view after every turn.
- **A live record is laid on `Painter::at_0`** (E24 M8 T9 fm2), never on the live part as last drawn:
  the draws moved its objects and facings since.
- **A socket's option set on a handle's copy holds on Linux alone** (E24 M8, the kit `m8a`): on Windows
  a `try_clone` keeps its own timeouts, so a "5 ms" read waited for the server's next frame, up to
  15 s. Symptom: everything over the wire slow on Windows, fine on Linux and under Wine. Set it on the
  stream that reads, and never make a send wait for a read.
- **Over the wire an answer is something that came** (M8 T6a): the battle seat's targets are
  asked without waiting, and a loop that waits for "something" between passes (`script::ready`)
  must wake at their answer: `Remote::wait` ends at one (`Remote::arrived`); a new read path
  that consumes answers (`Remote::came`) without telling `wait` hangs a battle.
- **Play waits for a sound where the original does, unless the player's `wait_for_sounds` is off** (M6 T9,
  MCL-Q89, design-m6 §6.62); without one heard (muted, a silent recording, a test) nothing waits.
- `BattleStarted` may name an enemy hero the view does not hold yet: a jump onto an exit where it stands out
  of sight, its reveal following the command's events (CLT-Q199 (a), the user, 2026-12-28). Take both heroes
  from the battle's `Snapshot`; a lookup on the map at that event finds nothing.
- **Over the wire a command's frames come in pieces** (E24 M8 T4b, design-m8 §8.17): a battle's
  opening `GameEvents` and its `Snapshot` may come in two reads, so `Seats` keeps an opening past
  a batch's end for a host whose `Host::whole` is false, and a seat's own command folds only its
  own frames (and its battle's `Snapshot`): what came since waits for the next call, or the
  report depends on the network's pace. A battle seat's turn shows only once its turn's targets
  are answered (`GameSeat::poll` asks them): a loop over a waiting host serves before it waits
  (`script::ready`). The battle client's seat numbers its commands from 1 per battle: never send
  them as the seat's numbers (`Host::seat_number`). Two scripted clients on one `h3-server`
  outrun its message rates: the runner raises them. A script line that waits for a battle or a
  turn that never comes waits on while frames come. An online script goes stale when the computer
  player changes (`judgement-day.online.txt`: the server's plays Purple): rewrite its battle lines
  from a `--keep` run's journal (`data/whole/1.journal`), the plain player fighting a battle
  without lines. Since E24 M8 T8a a battle line without its battle fails at once in the player's
  own turn; before, it showed as a hang.
- **A seat's record is the server's, byte for byte** (E24 M8 T4c, design-m8 §8.18): the seat
  encodes its frames again as told (`Seats::record`) and `connect` checks them at its end against
  `FetchRecord` (the span the server keeps: past its bound, `[limits] record_bytes` 512 KiB, the
  server cuts its record at a snapshot). A `GameQuery` or `FetchRecord` takes no number (sent
  with the next, which a query's rejection takes): one that took a number would leave gaps in the
  seat's command numbers, and its `GameAccepted` lines would stop being `h3-server record`'s
  (`remote/tests.rs::recorded`, the game re-run in-process as the tool runs a replay). A re-joined
  seat's record holds its re-join's snapshot (and turn), which no replay has; a rejected command's
  `GameRejected` neither. A `GameSnapshot` after a gap drops the seat's earlier lines (the server's
  were cut there): never fold a numbered frame past a gap otherwise.
- **A query sent without waiting is answered by order** (E24 M8 T5a, design-m8 §8.19): while a
  query of `Host::send` is outstanding, `Remote` takes every `GameAnswer` it reads as the first
  one's (`Remote::came`, on every read path: a new path that reads the connection without it
  hands the answer to the wrong asker). `Seats::ask` drops a player's answers once it commands
  (they tell the state before the command). The window's `Session::moves` and `offer` give none
  until the answer came, the in-process host's at once: a caller that takes none for "no moves"
  lays out an empty reach for good. A server's view waits through the others' turns
  (`Ended::Waits`): its `tick` gives `true` meanwhile, or the run loop takes the wait for an
  expired turn and leaves the view.
- **A setup's refusal names no request** (E24 M8 T7b3, design-m8 §8.45): the link tells whose it is
  by order (`setup::ask`: a state that shows nothing new answers the first request, one that does
  the first whose change it shows, a refusal the first that may be refused so). A new setup request
  or refusal needs its row there, or another request is told as refused. An upload the server ends
  leaves pieces under way, each answered `NoUpload`: they answer nothing.
- **A timed game's record is never `h3-server record`'s** (E24 M8 T7b3): it holds `GameClock` frames
  no replay has. A runner that compares records begins its game with an unlimited duration.
- **A change of `MapSummary`'s shape or of a shipped map's reading** (E24 M8 T7b3): Begin refuses a map
  whose summary the server reads otherwise (`OtherMap`), and the two workspaces share no reading:
  each checks its own against `crates/h3-server/shipped-summaries.txt` with the original data staged
  (CI does not). Print it again with the server's example (`original_data --print-summaries`).
- **A test that rewrites a whole game's journal** (E24 M8 T9 fs1; another seed, difficulty or player)
  sets its first line's `final_hash` to the new start's state hash, or the restore voids the game
  (`h3-server`'s `tests::whole::reseeded`).
- **An upload has two clocks** (E24 M8 T9 fs1): the next piece within 10 s (`host_map_piece_ms`), each
  paced as a whole frame whatever it holds; and a refused host keeps the lobby's first deadline
  (60 s from its hello), so a refusal late in it is followed by `Goodbye { IdleTimeout }`.
- **The server's tests' data are all `/tmp/h3-server-*`** (E24 M8 T9 fs1), every worktree's alike:
  never remove them by that pattern while another builder tests; remove your own by name.
- **`check-arch` keeps the word `sort` for sorts** (E24 M8 T9 fs2): a field of that name in a logic
  crate fails it as a sort without a tie-breaker (`SetupLook::key`).
- **The shipped game is pinned by its hash** (M5 T8, R6-5): `script::tests::judgement_day_s_game…`
  holds the replay's final hash, the window game's (`judgement-day.window.txt`); it runs only with
  the installation staged (CI skips it). After a change of the engine's rules (a `master` merge
  that moves a hash) or of play's or the script's input, run it (`cargo test -p h3-map-client
  judgement_day`); when the hash moves, run the window file again (`h3play.py run`, its
  `game.toml` the script's replay) and write the new hash in the test and both files' headers.
  A box play newly shows on the game's path needs its Enter in the window file (T9c1's Idols and
  Camp went unnoticed until T9c2's run): run the window file after a find's box is built too, and
  after a window is hosted in place of a notice (M6 T2b's recruit dialog: its Enter pressed the
  disabled Recruit; a dwelling's decline answers the hire question No, Escape, since M6 T3c1b).
  A window file's spare key (an Enter its comment names for a box that never shows, as the move
  reminder's after a turn whose heroes cannot move) passes unnoticed until a box shows there:
  shot after each Enter before you trust a comment (M7 T6c4: Blue's day-1 timed event's box took
  the spare one; day 8's needed their own).
- **The town game is pinned by its hash too, on CI** (E24 M7 T7a, T7b, design-m7 §7.57, §7.58):
  `script::tests::the_town_game_plays_to_day_9…` writes `game-play`'s map from four template
  lines (no installation), so CI runs it; when its hash moves, run `town-game.window.txt` again
  (its `game.toml` the script's replay) and write the new hash in the test and both files'
  headers. Writing such a window file: a hire's dialog opens at 0 and Max takes the whole offer
  (fewer: the slider's right arrow a creature each); a walk ending past the view's edge centres
  the view by the minimap's tile first; a chosen town's list slot opens it at the first click
  (two otherwise); the move reminder is not asked when no hero may move.
- **A kit's game records carry their protocol** (M5 T10c): `h3-server record`'s jsonl from a
  hand-test kit names the protocol it was built with, and a newer client refuses it ("protocol
  98, this client reads 100"). For a diagnosis, a scratch copy with the header's version bumped and
  the `GameReveal` lines dropped reads, and `h3-view play <record> --battle 1` replays its battle
  headless; never commit such a record as a fixture (it breaks at every protocol change).
- **A kit's `h3-map-view play` part has no System Options** (M5 T11a): without the shell no host
  lends the dialog (`Hosted::dialogs` false), the button's command is unbuilt and silent; the
  sheet's "not built" list says so (the third kit's did not: the user took it for a fault).
- **A mouse probe through `pointer::followed` spaces its commands** (M5 T11a): pushed back to back
  (`at` the timeline's end) a human's next command's action starts in the millisecond the cast's
  ends, so moves "after the cast" fall into the next action; push each at the end plus a gap
  (3 s), as a human gives them.
- **The clients' coverage gate counts regions** (M5 T10c, #1374): every line covered still fails
  when an `if let` or a `match` arm's implicit path is never taken. Before a pull request that
  adds a branch to a covered crate (`h3-view`, `h3-map-view`, the foundation): `cargo llvm-cov -p
  <crate> --all-targets --summary-only` in a target directory of its own, the file's missed
  regions.
- **A generic function's regions count by its best instantiation** (M5 T10c's gap, found
  2026-12-04: #1374 merged with its Clients run red, `master` red after it): llvm-cov's summary
  takes a generic function's region count from its best-covered instantiation alone, not from all
  together (lines are the union), so a branch one test takes through its own closure and another
  test through another stays "missed" (`remote::seen`'s `cost: impl Fn`: every test's closure an
  instantiation; the text report shows no `^0`). Find it in `cargo llvm-cov report --json`
  (regions with count 0 per instantiation); fix it by a thin generic wrapper over a `&dyn Fn` body
  (`seen_by`), not by a test fitted to one instantiation. A new function takes `&dyn Fn` from the
  start, its branches in a function that is not generic (E24 M6 T6f and T6h met it again).
- **A coverage report keeps its run's `-p`** (E24 M6 T6d3a): `cargo llvm-cov report` without
  `-p` after a `-p` run lists the dependencies' files (h3-view's) as uncovered. A `?` on an
  `Option` that is never `None` leaves an uncovered region with no line, a `let … else` never taken
  too (E24 M6 T6g): `.map`, `transpose` or `map_or_else` avoid it.
- **A total screen enum leaves dead regions** (E24 M6 T6d3b): once every market screen was built,
  `first_screen`'s and `clicked`'s `None` paths were regions no input reaches and failed the
  region gate; remove such paths rather than testing them.
- **`original-data` renamed away for coverage is not ignored** (E24 M6 T6d3b): the folder's
  temporary name is untracked, so `check-lane` counts it and `git add -A` would commit it; run
  `check-lane` and git only after it is renamed back.
- **Two registry entries are one long line each** (E24 M6 T6e): the `button_press` row of
  `docs/exe/sounds.toml` and `MCL-STUB-7`'s reason in `docs/stubs.toml` name every window built, so
  branches in parallel conflict there at every merge: keep both sides' windows in the one line.
- The client lane's standing traps apply to the foundation and the harness (`docs/lanes/client/HANDOFF.md`): the licences (`winit`, `cpal`, Bevy are excluded: SDL 3), the purity allowlist of a pure crate, `clients/Cargo.lock` as a common path, no float arithmetic in drawing and timing, never running the original from the installation, captures never in git, a capture run alone.

- **A re-run of CI forces the full verify** (M4 T2b1, PR #1007): `ci.yml`'s plan sets `FORCE` for a
  run's second attempt, and the full verify can outlast the verify job's 40 minutes (cancelled in
  bench-check), while this lane's branches change no engine code and pass in the light path. When a
  light run fails on GitHub's API ("Record the verified code": an empty answer), push a commit to
  run again instead of re-running the job.
- **A coverage run whose tests fail lists regions all the same** (M6 T8): the "Uncovered region"
  lines after a failed test are of a report cut short; mend the test first, then read them.
- **Every timeline test asks where the mouse is** (E24 M8's `Loop::mouse_held`, `timeline/tests/cursors.rs`): under
  a box and wherever the map takes the input it must show. A state that hides it by the original's code (a popup
  the right button holds) is named there with its proof, or its tests fail only once two branches meet.
- **A `// rule: <ID>` marker takes ids alone** (E24 M6 T9): every word after an id is read as one more id, so a
  remark in brackets fails `check-rules` and `the_real_catalog_passes`, in CI's core run first.
- **A test of the clock over a loopback server can fail on a busy machine** (E24 M6 T9, seen once on
  CI: `play::tests::level::the_own_level_up_s_time_warns_and_runs_out_the_turn_s_timer_held`): run it again
  before looking for a cause.
- **Read coverage's missed counts, not its percentages** (M5 T4b, PR #1201): llvm-cov's summary
  rounds one missed region in 16 000 to 100.00 %, and the gate fails on any (`--fail-under-regions
  100`). CI's `clients/scripts/check.sh` runs without `H3_INSTALL`: run the local coverage with it
  unset too, so a test that skips without the installation counts as on CI.
- **Sandbox routines as a skill:** GitHub (pull requests and CI by REST), waiting for long jobs, worktrees for concurrent fixers, VM restarts: the skill `homm3-sandbox-session`.
- **Clippy forbids threads and the clock in every crate** (M5's follow-up, design §5.56):
  `clippy.toml`'s disallowed `std::thread::spawn` and `std::time::Instant` hold in the adapters
  too; an adapter's thread or timing carries `#[expect(clippy::disallowed_methods)]` or
  `(clippy::disallowed_types)` with its reason, as `audio.rs`' decoding does (a statement's
  `let` takes the attribute). `check.sh --no-coverage` finds it; a `cargo check` does not.
- **The last task's traps** (E24 L1 to L10, 2026-12-29), a symptom, its cause, the rule:
  - *A join compiles nowhere though git merged it:* a new field meets another branch's literal, two sides add the same function, a count both raised
    (`sequences.toml`'s in `sequence/tests.rs`, `KEYS`) is wrong without a conflict. Check both workspaces with `--tests`, count anew.
  - *A pinned game "passes" on GitHub:* a test that needs the installation returns early there (`script::tests::judgement_day…`). After a state hash's
    change run it where the original data are.
  - *`drawn` ends at its time limit without a word of failure:* its last line is then no summary. Count the sequences it told against `sequences.toml`.
  - *"unknown field" or "goodbye: Protocol" after a merge:* an old binary on new files, or the debug server of the old protocol. Build both.
  - *An edit without effect ("no method named…" on code just written):* the prebuilt artifact is newer than the file. `touch` it.
  - *A popup or a find told but not drawn:* a fact the host gives to the replay needs `renew = true` and a time past the frame shown; a new question the
    timeline asks its host joins the check before a frame is shown.
  - *The window stands still in play:* a long `replay.after` on a still map. Look ahead a little (`window/ahead.rs`).
  - *State missing after a computer's turn:* its frames come before the game does; call `here()` first.
  - *Input ignored in a window just opened, no cursor:* it fades in. A script's or a test's first press comes after the fade.
  - *`await` in a window script hangs or misses:* the pointer rests on the button it reads, or the window has closed; a pointer at the edge scrolls the map.
  - *"no single object anchored" in a situation:* a hero's or a boat's object sits one column right of its tile. A map with an underground takes no seed.
  - *An online script holds the play lock for minutes:* it builds with cargo. Build first.
  - *postcard no longer reads a wire type:* never `skip_serializing_if` on one.
  - *A baseline measured locally is 9 % off GitHub's:* the counts depend on the release profile. A sandbox that builds with
    `CARGO_PROFILE_RELEASE_LTO=off` (or any override) measures another program: take CI's count, name its run.
