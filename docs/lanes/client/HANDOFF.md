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
  default `false`; decision 116, ADR-0020 amendment draft in `adr-drafts/`). **Next: E28 M1**
  (ranked play in the native client, CLT-Q188: `docs/epics/E28-ranked-play.md`; its T1 is done, T2 and
  T3 are ready), beside it **E32 M1** (the modern shadow in battle, CLT-Q189:
  `docs/epics/E32-graphics-options.md`), which can start at any time; E29 (refined 2026-11-30) after
  E24. **E22 M4, the player's package, is built**, in the release too (2026-12-22, `E22-log.md`;
  `clients/README.md`, "The player's program, its folders and its package"): the user's Windows machine
  (T6) is open. **The first public release waits for `h3-client` on a server** (SRV-Q47: New Game's TCP/IP
  joins one since 53e2e8ebc, the user's hand test open; Online, accounts and ranked play are your E28's). The
  project is called **HoMMage** (Q2, 2026-12-28), an unofficial rules engine for Heroes III: `hommage://` links,
  the folder `hommage`, the package's program `hommage` (cargo's stays `h3-client`; E22, decision 16). Merged
  with #1771 and #1787, with the server lane's E22 (its HANDOFF); a pull request that changes `packaging/` waits for the user's approval (SRV-Q44). E17 done (`E17-archive.md`, `E17-log.md`; its open threads: the epic's "Placed at
  the closure", the queue's inbox). Workspace `clients/` (`clients/README.md`), gates
  `clients/scripts/check.sh`; ADR-0020 (+ drafts in `adr-drafts/`), ADR-0024; the harness
  `clients/capture/README.md`.
- **Captures** (the user, 2026-10-20): `h3drive.py drawn` first (no Wine); capture what it lists or the task changes, all at a milestone's closure or a harness change (runbook); a capture not as recorded leaves `kept/` (T9b: record, then `--reuse`); later tasks' detail in `NOTES.md`.
- **The user's requirements** (epic, "Decisions"): a string catalogue (JSON packs, no committed translation, CLT-Q7); graphics options (`faithful` default); exhaustive diffs; drawing bugs fixed, the original's only for comparisons (`Bugs`).
- The lane owns `clients/` but the map-client lane's paths and the common ones (`lanes.toml`: the foundation, `text/`, the harness; an additive change freely, a change in behaviour into the map-client lane's inbox), plus `docs/epics/E17*`, `E27*` to `E29*`, `E32*` and this folder; branches `client/<task>`; ids `CLT-Q<n>`, `CLT-QUIRK-<n>` (asset fixes), `CLT-STUB-<n>`; ADR drafts in `adr-drafts/`, numbered when accepted.
- **Checkpoints** per milestone (below), a fresh reviewer agent first (at M1 T3: one per area, the
  shots as contact sheets). **Open:** CLT-Q158 (after Reset the creatures' frame 0; built as the
  original's, blocks nothing), CLT-Q159 (Delete's unchecked failure; built as the original's,
  blocks nothing). Answered, waiting on other lanes: CLT-Q63 (a), Q65 (b), Q69 (a) (the queue's inbox,
  "E17's leftovers"). `CLT-STUB-1` (a server's seat lacks the other hero's Orb and Cloak),
  and `CLT-STUB-6` (the Multiplayer dialog's network
  modes), `CLT-STUB-7` and `-8` (Campaign, Tutorial), `CLT-STUB-9` (the starting bonus), `CLT-STUB-10` (the handicap), `CLT-STUB-12` (the random map's generation), and `CLT-STUB-13` (a load whose names change the save's humans: the engine's step) are commented in `docs/stubs.toml` until
  `check-stubs` scans `clients/` (a `shared/` change). An engine change the lane needs goes as a
  small cross-lane PR with the user's consent (#739 and #745 were). Next ids: CLT-Q191, CLT-STUB-19 (`CLT-STUB-16` unused: decision 109).
- Stage 64 files (one large file per call; the user's computer online): `original-data/install/Data/`'s four LODs (one call each), `original-data/shell-videos.vid` (184 MB, alone); in one call `install/`'s `Heroes3.exe`, `h3maped.exe`, the five DLLs (`MP3DEC.ASI` among them), `README.TXT`, the two GOG files, `Data/`'s both `.snd` and `H3ab_ahd.vid`, `original-data/`'s `battle-videos.vid`, `extracted.tar`, `maps.tar` and `games/`'s three saves; in one call the 40 non-campaign MP3s (`Lose Campain.mp3` among them). Check them against `sha256sum` run in the PC's shell (each call ≤ 180 s); `cp -rn` into the clone's `original-data/`, untar `extracted.tar` there and `maps.tar` in `install/`. Never `install/Data/VIDEO.VID` (629 MB). Frames stay in the sandbox.

## Autonomy contract (agreed by the user, 2026-10-12)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, what the original shows where neither a recording nor its code can tell (a **known** difference never: it is built, or a stub, or an open question; `docs/08-work-process.md`, "Faithful to the original"). List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes a `CLT-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`CLT-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: CI out, purity allowlist, licences and SDL, the lockfile gate, never running the original from the installation, memory against screen, no floats in drawing, the harness's actions and rolls, captures, sieges.

## Asset notes

The user's dictation of 2026-10-12 and the research items it led to: `ASSET-NOTES.md` (client lane's file; the map-client lane's own research items in `docs/lanes/map-client/ASSET-NOTES.md`). Read it before decoding or drawing an asset.

## Recent sessions

- **2026-12-21/22, E22 M4 T1 to T5, T7 (`cross-lane`, with the server lane's E22; `E22-log.md`).** The
  player's folder (E28 M1 T1), the program's own files without a build path, the installation found
  or asked once, the links registered, the packages for Windows and Linux with their notices, in the
  release's workflow. No original data: nothing of it was seen with the game; GitHub's Windows started
  it without a window. Two fresh reviews' findings fixed: no write into an installation, whatever names the
  place (`writes`, and `clients/clippy.toml`, which bans one around it).
- **2026-12-21, E28 and E32 refined (docs only; `claude/tender-volta-vs07os`, #1751).** Two of the
  four backlog sketches refined in one go with the user, E28 in a session of its own: seven answers
  (CLT-Q188) and four (CLT-Q189); their M1s in the queue. Read in the code: the client sends no
  ladder message yet and keeps its files in the working directory; both compositors draw in 5-6-5.
- **2026-12-04, E27 M5 T7 (done; `client/e27-m5-t7`, `cross-lane`).** The PC's 64 files staged
  first (sums checked; the PC went away 40 minutes in); the baseline stopped at coverage (CI's
  run on `master`'s code stood in). Taken whole (decision 114). Three fresh reviewers: the
  original's map stands still under its dialogs (the masks hid play's moving), 21 findings; the
  user: a graphics option for it, every finding fixed (decisions 115 to 117, CLT-Q184 to Q187).
  Two fixers; every recipe played again (102, as kept; the VM restarted once, Xvfb `-noreset`
  since); `drawn` 963 exact of 1 056. M5 and E27 closed. Record: `E27-log.md`, "M5 T7".
