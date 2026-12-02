# Client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E27, the game shell** (refined 2026-11-12, M0: `docs/epics/E27-game-shell.md`). **M1 to M4
  closed** (`E27-archive.md`, with decisions 9 to 78 since 2026-12-01; the build record
  `E27-log.md`; the readings `E27-design.md` §1 to §44). The shell is its own crate on top of the
  battle client, `clients/crates/h3-client` (the player's program: `h3-client shell`, `save`), and
  the window plays a game begun (Begin hands it to `h3_map_client::play::play`; `CLT-STUB-11`
  lifted, `CLT-STUB-13` narrowed to Load). **M5 (in play) refined 2026-12-01** (M5 T0, decisions
  79 to 83, CLT-Q174 to CLT-Q177): play hosts the shell's dialogs through a trait in its API
  (`cross-lane` in `h3-map-client`, the user's consent); the boxes in play the map client's, the
  screens after play the shell's; the end screens now with the score a stub (`CLT-STUB-16`
  planned) until E10 increment 2; a loaded game played with its humans as saved. T1 cut in three
  by the user (decision 84); **T1a done** 2026-12-01 (play's data hooks: `End::Over` with the
  result, `End::Restart` with the restart's setup, the draws fixed with the hero too, CLT-Q178
  (a), decision 85; `Game::played` restoring a loaded game, `Loaded::for_play`); **T1b done**
  2026-12-02 (decision 86, `cross-lane` in `h3-map-view` too: the System Options button asks
  play's host; play's `Dialogs`/`Dialog` and the run over the running map, `h3_map_client::dialogs`;
  the shell's notices, `CLT-STUB-17`). **Next: M5 T1c** (the replay into play), then T2 to T7 (the queue). Later: E28 (`BACKLOG.md`), E29 (refined 2026-11-30, after E27).
  Decisions to carry (the epic's pointer names them; all in the archive): the dialogs' input one
  implementation (20; `h3_ui::input`); the shell's code as the battle's (21); every pixel of a
  Smacker clip through its palette (24); every clip's sound at the effects setting (27); the
  client draws whole where the original's partial redraws leave stale pixels (48, CLT-Q138's
  class); a save loads only under the rules and over the map it was made with (CLT-Q173: the
  saves to be reworked later to be independent of the engine's version); the shell's recipes
  pinned to a time zone (`tz`); a disabled button takes no hotkey; the names decide who is human
  after a hot-seat load (CLT-Q160 (a)), a single load's current player alone (CLT-Q170 (a)). Open
  pull request: M5 T1b's **#PRNUM** (`client/e27-m5-t1b`, `cross-lane`); watch it until it merges. E17 done (`E17-archive.md`, `E17-log.md`; its open
  threads: the epic's "Placed at the closure", the queue's inbox). Workspace `clients/`
  (`clients/README.md`), gates `clients/scripts/check.sh`; ADR-0020 (+ drafts in `adr-drafts/`),
  ADR-0024; the harness `clients/capture/README.md`.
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
  modes), `CLT-STUB-7` and `-8` (Campaign, Tutorial), `CLT-STUB-9` (the starting bonus), `CLT-STUB-10` (the handicap), `CLT-STUB-12` (the random map's generation), `CLT-STUB-13` (Load Game does not hand play the loaded game yet: T5) and `CLT-STUB-17` (play's dialogs a notice until M5 T2, T4) are commented in `docs/stubs.toml` until
  `check-stubs` scans `clients/` (a `shared/` change). An engine change the lane needs goes as a
  small cross-lane PR with the user's consent (#739 and #745 were). Next ids: CLT-Q179, CLT-STUB-18; CLT-STUB-16 kept for the score (M5 T6).
- Stage 64 files (one large file per call; the user's computer online): `original-data/install/Data/`'s four LODs (one call each), `original-data/shell-videos.vid` (184 MB, alone); in one call `install/`'s `Heroes3.exe`, `h3maped.exe`, the five DLLs (`MP3DEC.ASI` among them), `README.TXT`, the two GOG files, `Data/`'s both `.snd` and `H3ab_ahd.vid`, `original-data/`'s `battle-videos.vid`, `extracted.tar`, `maps.tar` and `games/`'s three saves; in one call the 40 non-campaign MP3s (`Lose Campain.mp3` among them). Check them against `sha256sum` run in the PC's shell (each call ≤ 180 s); `cp -rn` into the clone's `original-data/`, untar `extracted.tar` there and `maps.tar` in `install/`. Never `install/Data/VIDEO.VID` (629 MB). Frames stay in the sandbox.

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

- **2026-12-02, E27 M5 T1b (done; `client/e27-m5-t1b`, #PRNUM, `cross-lane`).** The PC's 64 files
  staged first (sums checked) before it went offline. Decision 86 (the user: `h3-map-view` too,
  T1b whole). Built the timeline's hook (`Hosted::dialogs`, `Loop::dialog_asked`), play's trait
  and run (`h3_map_client::dialogs`, `play::play`'s `dialogs`, `HotSeat::saved`), the shell's
  notices (`in_play`, `CLT-STUB-17`). By hand under Xvfb: O and the button open the notice over
  the running map, Enter and its OK close it, Escape to the menu. The map-client lane's inbox
  told. Next: T1c. Record: `E27-log.md`, "M5 T1b".
- **2026-12-01, E27 M5 T1a (done; `client/e27-m5-t1a`, #1303, `cross-lane`).** The PC's 64 files
  staged first (sums checked). T1 cut in three by the user (decision 84); CLT-Q178 (a), the
  restart keeps the drawn hero (decision 85). Built play's data hooks in `h3-map-client`
  (`End::Over`, `End::Restart(setup)`, `drawn`/`restarted`, `Game::played` restored by
  `GameSession::restore`) and the shell's side (`Loaded::for_play`, the restart's setup taken,
  `Over` the main menu until T6). E10 T4's and T6a's inbox entries placed (`QUEUE-ARCHIVE.md`);
  the map-client lane's inbox told. Next: T1b. Record: `E27-log.md`, "M5 T1a".
- **2026-12-01, E27 M5 T0 (done; `client/e27-m5-t0`, `shared/e27-m5-t0`).** The PC's 64 files
  staged first (sums checked) for the next task. M5 refined with the user: CLT-Q174 to CLT-Q177,
  each as recommended (decisions 79 to 82), the tasks T1 to T7 in the order proposed, T1's cut at
  its start (83). The epic trimmed (decisions 9 to 78 to the archive), 23 informational inbox
  entries to `QUEUE-ARCHIVE.md`, the map-client lane's inbox told. Next: M5 T1. Record:
  `E27-log.md`, "M5 T0".
