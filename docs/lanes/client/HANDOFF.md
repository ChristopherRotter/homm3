# Client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E27, the game shell: done** (2026-12-04, M5 T7; `docs/epics/E27-game-shell.md`: its goal,
  decisions 1 to 8 and "Placed at the closure"; M1 to M5 and decisions 9 to 117 in
  `E27-archive.md`; the build record `E27-log.md`; the readings `E27-design.md` §1 to §47). The
  shell is its own crate on top of the battle client, `clients/crates/h3-client` (the player's
  program: `h3-client shell`, `save`), hosting the map client's play: every screen outside play,
  the system options and Save over it, Restart, a loaded game played, the lost and won screens,
  the score and the entry. The first graphics option (`[graphics] animated_map_under_dialogs`,
  default `false`; decision 116, ADR-0020 amendment draft in `adr-drafts/`). **Next: E28's
  refinement with the user** (ranked play in the native client, `BACKLOG.md`: a session of its
  own); E29 (refined 2026-11-30) after E24. Open pull requests: M5 T7's (`client/e27-m5-t7`,
  `cross-lane`) and the closure's README and BACKLOG rows (`shared/e27-closure`); watch both until
  they merge. E17 done (`E17-archive.md`, `E17-log.md`; its open threads: the epic's "Placed at
  the closure", the queue's inbox). Workspace `clients/` (`clients/README.md`), gates
  `clients/scripts/check.sh`; ADR-0020 (+ drafts in `adr-drafts/`), ADR-0024; the harness
  `clients/capture/README.md`.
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
  small cross-lane PR with the user's consent (#739 and #745 were). Next ids: CLT-Q188, CLT-STUB-19 (`CLT-STUB-16` unused: decision 109).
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

- **2026-12-04, E27 M5 T7 (done; `client/e27-m5-t7`, `cross-lane`).** The PC's 64 files staged
  first (sums checked; the PC went away 40 minutes in); the baseline stopped at coverage (CI's
  run on `master`'s code stood in). Taken whole (decision 114). Three fresh reviewers: the
  original's map stands still under its dialogs (the masks hid play's moving), 21 findings; the
  user: a graphics option for it, every finding fixed (decisions 115 to 117, CLT-Q184 to Q187).
  Two fixers; every recipe played again (102, as kept; the VM restarted once, Xvfb `-noreset`
  since); `drawn` 963 exact of 1 056. M5 and E27 closed. Record: `E27-log.md`, "M5 T7".
- **2026-12-03/04, E27 M5 T6b (done; `client/e27-m5-t6b`, `cross-lane`).** The PC's 64 files
  staged first (sums checked); the baseline stopped (CI's run on `master` stood in). Taken whole
  by the user, with a hot seat's first box passed over and play's game over carrying the day and
  the score (decisions 111, 112). Read `scenario_win_screen`, `scenario_score_screen`,
  `smacker_tick` (decision 113); built the won screen, the entry, `Scores::enter`; the three
  recipes masked and recorded, every after-play shot exact. Record: `E27-log.md`, "M5 T6b".
- **2026-12-03, E27 M5 T6a (done; `client/e27-m5-t6a`).** The PC's 64 files staged first (sums
  checked); the baseline stopped for the captures (CI's Clients run on `master` stood in). T6 cut
  in two by the user (decision 109). Read: `LOSEGAME.SMK`'s first six frames are black (§6.4's
  "700 ms" settled); measured: the lose screen's real-time sleep moves the harness's clock a step
  (decision 110, TRAPS). Built the lost screen, the end facts, the window's lost path and
  `UltimateLose`; the two recipes split (a masked `fade`), re-recorded, 7 of 7 drawn exact. Found:
  a replay test's 1.3 MB debug frame (TRAPS). Record: `E27-log.md`, "M5 T6a".
