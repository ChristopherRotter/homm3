# Client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E27, the game shell** (refined 2026-11-12, M0: `docs/epics/E27-game-shell.md`). **M1 to M4
  closed** (`E27-archive.md`, with decisions 9 to 78 since 2026-12-01; the build record
  `E27-log.md`; the readings `E27-design.md` §1 to §44). The shell is its own crate on top of the
  battle client, `clients/crates/h3-client` (the player's program: `h3-client shell`, `save`), and
  the window plays a game begun (Begin hands it to `h3_map_client::play::play`; `CLT-STUB-11`
  lifted, `CLT-STUB-13` narrowed to Load). **M5 (in play) refined 2026-12-01** (M5 T0, decisions
  79 to 83): play hosts the shell's dialogs through a trait in its API (`cross-lane` in
  `h3-map-client`, the user's consent); the boxes in play the map client's, the screens after play
  the shell's; the score a stub (`CLT-STUB-16` planned) until E10 increment 2. **T1 to T3 done**
  (decisions 84 to 100, in the archive: play's hooks, the headless replay into play, play's start,
  the system options `h3_view::shell::system` hosted by `h3_client::in_play`, its questions and
  ends, play's end fade, Restart; `cross-lane` in play's host each time; `opt-restart`'s `map` and
  `opt-restart-hot` wait on `MCL-STUB-8`). **T4a, T4b done** 2026-12-03 (T4 cut in two,
  decisions 101 to 104): Save's screen over play, the game written as the client's save, the kept
  save shared with the load mode; `CLT-STUB-17` lifted. **T5a done** 2026-12-03 (T5 cut in two,
  decisions 105, 106): a load that keeps the save's humans played (`save::Loaded::played_as`),
  `CLT-STUB-13` narrowed; the replay's load into play, a `clip-until` across play's start
  (`Replay::crossing`, `replay_play::Start::going_on`). **Next: M5 T5b** (the in-play maps masked
  and recorded under Wine: the queue's entry), then T6, T7. Later: E28
  (`BACKLOG.md`), E29 (refined 2026-11-30, after E27).
  Decisions to carry (the epic's pointer names them; all in the archive): the dialogs' input one
  implementation (20; `h3_ui::input`); the shell's code as the battle's (21); every pixel of a
  Smacker clip through its palette (24); every clip's sound at the effects setting (27); the
  client draws whole where the original's partial redraws leave stale pixels (48, CLT-Q138's
  class); a save loads only under the rules and over the map it was made with (CLT-Q173: the
  saves to be reworked later to be independent of the engine's version); the shell's recipes
  pinned to a time zone (`tz`); a disabled button takes no hotkey; the names decide who is human
  after a hot-seat load (CLT-Q160 (a)), a single load's current player alone (CLT-Q170 (a)); the
  original keeps the adventure screen's last hovered button across a restart (CLT-Q183 (a): the
  map-client lane's). Open pull request: M5 T5a's **#1365** (`client/e27-m5-t5a`); watch it until it merges. E17 done (`E17-archive.md`, `E17-log.md`; its open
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
  and `CLT-STUB-6` (the Multiplayer dialog's network
  modes), `CLT-STUB-7` and `-8` (Campaign, Tutorial), `CLT-STUB-9` (the starting bonus), `CLT-STUB-10` (the handicap), `CLT-STUB-12` (the random map's generation), and `CLT-STUB-13` (a load whose names change the save's humans: the engine's step) are commented in `docs/stubs.toml` until
  `check-stubs` scans `clients/` (a `shared/` change). An engine change the lane needs goes as a
  small cross-lane PR with the user's consent (#739 and #745 were). Next ids: CLT-Q184, CLT-STUB-19; CLT-STUB-16 kept for the score (M5 T6).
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

- **2026-12-03, E27 M5 T5a (done; `client/e27-m5-t5a`, #1365).** The PC's 64 files staged first (sums
  checked); the VM restarted in the baseline (CI's Clients run on `master` stood in). T5 cut in
  two by the user (decision 105). Built the load played at the black (`Loaded::played_as`), the
  replay's load and a clip across play's start (decision 106; found: a clip going on in play
  checks its first frame, `adv-hotseat-begin`'s `turn`). `drawn` 931 exact of 948; nine new
  in-play lines recorded, all clips at the original's times; the maps' draws are T5b's. Record:
  `E27-log.md`, "M5 T5a".
- **2026-12-03, E27 M5 T4b (done; `client/e27-m5-t4b`, #1359).** The PC's 64 files staged first (sums
  checked); the VM restarted in the baseline (CI's Clients run on `master` stood in). Taken whole
  (decision 103). Built the save's write and its box, the kept save, `games-time` in play; read and
  built the save name's own key (a save let go once the name no longer names it). `scn-save` 17 of
  17 exact after its `backgrounds` and the measured masks (re-recorded under Wine); the status
  bar's two differences play's (decision 104, the map-client lane's inbox). Record: `E27-log.md`,
  "M5 T4b".
- **2026-12-03, E27 M5 T4a (done; `client/e27-m5-t4a`, #1353).** The PC's 64 files staged first
  (sums checked); the baseline green. T4 cut in two by the user (decision 101). Built Save's
  screen over play (the save mode, the hosted dialog, Save's name the client's notice). Found at
  the first measure: play edge-scrolls at (790, 300), the original under the harness does not
  (decision 102, TRAPS): `scn-save` (now over made saves) and `scn-save-none` parked at (700, 300)
  and re-recorded. 13 of 13 exact; the touched groups as recorded. Record: `E27-log.md`, "M5 T4a".
