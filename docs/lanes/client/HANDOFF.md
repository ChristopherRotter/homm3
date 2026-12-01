# Client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E27, the game shell** (refined 2026-11-12, M0: `docs/epics/E27-game-shell.md`, decisions 4
  to 78). **M1 to M4 closed** (2026-11-13, -16, -19, -21; `E27-archive.md`; the build record
  `E27-log.md`; the readings `E27-design.md` §1 to §44): the start's clips and sound, the menus,
  the hot seat's names, the scenario screen and a game's begin (the setup kept for E24 M5, play's
  stub `CLT-STUB-13`), High Scores, Credits, the save file (the engine's adventure replay with
  the setup's choices and the client's table v2), Load Game single and hot seat (the loaded game
  and who is human after it kept for E24 M5: `save::Loaded`, `save::Humans`). Since 2026-12-01
  the shell is a crate of its own on top of the battle client, `clients/crates/h3-client` (its
  binary `h3-client` the player's program: `h3-client shell`, `h3-client save`; E24 M5 T2b's ask,
  cut by the user in two), and **the window plays a game begun** (2026-12-01: Begin hands it to
  `h3_map_client::play::play` at the loading screen's black, play's end the shell's;
  `CLT-STUB-11` lifted, `CLT-STUB-13` narrowed to Load). **Next: M5's refinement with the user**
  (in play: decision 69; its prerequisites and the restart's open points are the epic's "M5"
  section); nothing queued. Later: E28 (`BACKLOG.md`), E29 (refined 2026-11-30, after E27).
  Decisions to carry (all: the epic's list): the dialogs' input one implementation (20;
  `h3_ui::input`); the shell's code as the battle's (21); every pixel of a Smacker clip through
  its palette (24); every clip's sound at the effects setting (27); the client draws whole where
  the original's partial redraws leave stale pixels (48, CLT-Q138's class); a save loads only
  under the rules and over the map it was made with (CLT-Q173: refused for now, the saves to be
  reworked later to be independent of the engine's version); the shell's recipes pinned to a
  time zone (`tz`); a disabled button takes no hotkey; the names decide who is human after a
  hot-seat load (CLT-Q160 (a)), a single load's current player alone (CLT-Q170 (a)). Open pull
  request: Begin calls play, **#1298**, branch `client/e27-begin-play` (watch it until it merges). E17 done (`E17-archive.md`, `E17-log.md`; its open threads: the
  epic's "Placed at the closure", the queue's inbox). Workspace `clients/` (`clients/README.md`),
  gates `clients/scripts/check.sh`; ADR-0020 (+ drafts in `adr-drafts/`), ADR-0024; the harness
  `clients/capture/README.md`.
- **Captures** (the user, 2026-10-20): `h3drive.py drawn` first (no Wine); capture what it lists or the task changes, all at a milestone's closure or a harness change (runbook); a capture not as recorded leaves `kept/` (T9b: record, then `--reuse`); later tasks' detail in `NOTES.md`.
- **The user's requirements** (epic, "Decisions"): a string catalogue (JSON packs, no committed translation, CLT-Q7); graphics options (`faithful` default); exhaustive diffs; drawing bugs fixed, the original's only for comparisons (`Bugs`).
- The lane owns `clients/` but the map-client lane's paths and the common ones (`lanes.toml`: the foundation, `text/`, the harness; an additive change freely, a change in behaviour into the map-client lane's inbox), plus `docs/epics/E17*`, `E27*` (since E17 closed: #866) and this folder; branches `client/<task>`; ids `CLT-Q<n>`, `CLT-QUIRK-<n>` (asset fixes), `CLT-STUB-<n>`; ADR drafts in `adr-drafts/`, numbered when accepted.
- **Checkpoints** per milestone (below), a fresh reviewer agent first (at M1 T3: one per area, the
  shots as contact sheets). **Open:** CLT-Q158 (after Reset the creatures' frame 0; built as the
  original's, blocks nothing), CLT-Q159 (Delete's unchecked failure; built as the original's,
  blocks nothing). Answered, waiting on other lanes: CLT-Q63 (a), Q65 (b), Q69 (a) (the queue's inbox,
  "E17's leftovers"). `CLT-STUB-1` (a server's seat lacks the other hero's Orb and Cloak),
  `CLT-STUB-4` (no Auto Combat switch in a live game's battle), `CLT-STUB-5` (a hot-seat
  battle between two of the host's humans) and `CLT-STUB-6` (the Multiplayer dialog's network
  modes), `CLT-STUB-7` and `-8` (Campaign, Tutorial), `CLT-STUB-9` (the starting bonus), `CLT-STUB-10` (the handicap), `CLT-STUB-12` (the random map's generation) and `CLT-STUB-13` (play takes no loaded game yet) are commented in `docs/stubs.toml` until
  `check-stubs` scans `clients/` (a `shared/` change). An engine change the lane needs goes as a
  small cross-lane PR with the user's consent (#739 and #745 were). Next ids: CLT-Q174, CLT-STUB-16.
- Stage from `original-data/install/`: the four LODs (one per call), `h3maped.exe`, both `.snd`, `MP3/COMBAT01`–`04` and the end tunes, `Heroes3.exe`, the five DLLs (`MP3DEC.ASI` there too since 2026-11-17), `H3ab_ahd.vid`, and `original-data/battle-videos.vid` (the result window's clips: the harness's `VIDEO.VID`, the viewer's stand-in) and `original-data/shell-videos.vid` (E27's, 184 MB since T1b3a, a call of its own), `original-data/games/` (the installation's three saved games, copied at T1b1 for the load and save screens) and the 39 non-campaign MP3s (63 files); `cp -rn` the staged `original-data/.` into the clone. Frames stay in the sandbox.

## Autonomy contract (agreed by the user, 2026-10-12)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, a visual deviation from the original without a reference. List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes a `CLT-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`CLT-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: CI out, purity allowlist, licences and SDL, the lockfile gate, never running the original from the installation, memory against screen, no floats in drawing, the harness's actions and rolls, captures, sieges.

## Asset notes

The user's dictation of 2026-10-12 and the research items it led to: `ASSET-NOTES.md` (client lane's file; the map-client lane's own research items in `docs/lanes/map-client/ASSET-NOTES.md`). Read it before decoding or drawing an asset.

## Recent sessions

- **2026-12-01, E27: Begin calls play (done; `client/e27-begin-play`).** The PC's 64 files staged
  (sums checked) before it went offline. `begin::Game::for_play`; the window hands a begun game
  to play at the black, play's `End` through `Shell::end` (`play_ended`), a refusal the notice;
  a restart plays the kept game again (provisional until M5). By hand under Xvfb: Arrogance
  begun, played, Escape back to the main menu. `drawn` as recorded. Next: M5's refinement.
  Record: `E27-log.md`, "Before M5: Begin calls play".
- **2026-12-01, E27: the shell's own crate (done; `client/e27-shell-crate`).** The inbox read:
  the map-client lane's T7 waits on E24 M5 T2b's ask (the shell on top, calling play); cut by the
  user in two. The PC's 74 files staged (as the sums list) before it went offline. Built
  `h3-client` (the shell, the begin, the saves moved as they were; `h3-client shell`, `save`),
  and the inbox's BUTTON.WAV fix (`audio::stem`). `drawn` as recorded (748 of 1 039 drawn, 740
  exact, as M4 T6). Next: "Begin calls play". Record: `E27-log.md`, "Before M5: the shell's own
  crate".
- **2026-11-21, E27 M4 T6 (done; `client/e27-m4-t6`, `shared/e27-m4-closure`).** The PC's 71
  files staged (sizes and `installation.md`'s SHA-256). T6 in one session (decision 78): three
  fresh reviews (35 items kept, 7 changed, 28 findings, CLT-Q162 to CLT-Q173 answered), one fixer
  (24 fixes, design §44; the reading of Delete over the advanced options), every recipe played
  again (95, as kept; three with a first run a step off, as kept alone), `drawn` as recorded. M4
  to the archive, M5's prerequisites recorded, the inboxes told. Record: `E27-log.md`, "M4 T6".
