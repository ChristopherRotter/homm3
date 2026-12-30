# Client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Next: E28 M1** (ranked play in the native client, CLT-Q188: `docs/epics/E28-ranked-play.md`; T1 is done,
  T2 and T3 are ready), beside it **E32 M1** (the modern shadow in battle, CLT-Q189:
  `docs/epics/E32-graphics-options.md`), which can start at any time. **E29** (HD's layouts and extras): M2 (the layouts) in progress, T2 (the harness) done
  2026-12-29; T0 and T1 after E24's last task (CLT-Q201). Small
  tasks ready in the queue: CLT-S2, CLT-S3 (the shell's loads), CLT-S4 (the Ballista's question,
  cross-lane); CLT-S1 (the random map at Begin) waits for the user. **E34's batch C** (HotA; the inbox) is released too: its C1 early.
- **Built:** E17, the battle client (`E17-archive.md`, `E17-log.md`; its open threads: the queue's "E17's
  leftovers"); E27, the game shell (2026-12-04; `docs/epics/E27-game-shell.md`, "Placed at the closure"; M1 to M5
  and the decisions in `E27-archive.md`, the record `E27-log.md`, the readings `E27-design.md`): its own crate on
  top of the battle client, `clients/crates/h3-client` (the player's program: `h3-client shell`, `save`), hosting
  the map client's play; since E24 M8 network play over `h3-server` through Multiplayer's TCP/IP (the map-client
  lane's), a new game's and a saved one's.
- **E22 M4, the player's package, is built**, in the release too (`E22-log.md`; `clients/README.md`, "The player's
  program, its folders and its package"); since 2026-12-28 its first start asks (update or new install, the folder of
  Heroes III, a copy of the game's files) and settings and saves lie in the install's folder: the user's Windows
  machine (T6) is open. The project is called **HoMMage** (Q2), an unofficial rules engine for Heroes III:
  `hommage://` links, the folder `hommage`, the package's program `hommage` (cargo's stays `h3-client`; E22,
  decision 16). **The first public release waits for** the user's hand test of the client on a server (SRV-Q47). A pull
  request that changes `packaging/` or a workflow waits for the user's approval (SRV-Q44).
- **Pull requests of the lane:** E29 M2 T2's, #1884 (`client/e29-m2-t2`).
  `shared/clients-windows-net` (CI's Windows job) waits for the user's approval.
- Workspace `clients/` (`clients/README.md`), gates `clients/scripts/check.sh`; ADR-0020 (+ drafts in `adr-drafts/`),
  ADR-0024; the harness `clients/capture/README.md`.
- **Captures** (the user, 2026-10-20): `h3drive.py drawn` first (no Wine); capture what it lists or the task changes, all at a milestone's closure or a harness change (runbook); a capture not as recorded leaves `kept/` (T9b: record, then `--reuse`); later tasks' detail in `NOTES.md`.
- **The user's requirements** (epic, "Decisions"): a string catalogue (JSON packs, no committed translation, CLT-Q7); graphics options (`faithful` default); exhaustive diffs; drawing bugs fixed, the original's only for comparisons (`Bugs`).
- The lane owns `clients/` but the map-client lane's paths and the common ones (`lanes.toml`: the foundation, `text/`, the harness; an additive change freely, a change in behaviour into the map-client lane's inbox), plus `docs/epics/E17*`, `E27*` to `E29*`, `E32*` and this folder; branches `client/<task>`; ids `CLT-Q<n>`, `CLT-QUIRK-<n>` (asset fixes), `CLT-STUB-<n>`; ADR drafts in `adr-drafts/`, numbered when accepted.
- **Checkpoints** per milestone, a fresh reviewer agent first (at M1 T3: one per area, the shots as contact sheets).
  **Open questions**, each built as the original's and blocking nothing: CLT-Q158 (after Reset the creatures' frame
  0), CLT-Q159 (Delete's unchecked failure). Answered, the client's side open: CLT-Q63 (a) (in part: CLT-S4), Q65 (b), Q69 (a) (the queue's
  "E17's leftovers").
- **Stubs** (comments in `docs/stubs.toml` until `check-stubs` scans `clients/`, a `shared/` change): `CLT-STUB-6` (Multiplayer's IPX,
  Modem, Direct Connect and Online), `-7` and `-8` (Campaign, Tutorial), `-12` (the random map at Begin: CLT-S1),
  `-13` (a load whose names change the save's humans: CLT-S2), `-19` (a human's side not asked at its automatic
  Ballista's turn in a whole game or a server's duel: CLT-S4), `-22` (after a hidden
  battle's window neither Eagle Eye's nor the captured artifacts' boxes: the queue's "E17's leftovers"). An engine change the lane needs goes as a small
  cross-lane PR with the user's consent. **Next ids: CLT-Q202, CLT-STUB-25** (CLT-STUB-16 to -24 are taken, used or not).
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

- **2026-12-29, second session, E29 M2 T2 (`client/e29-m2-t2`; the harness and docs, no client code; `E29-log.md`).** HD's screens at four sizes on a
  map without draws, each window also by itself, ours compared at 800 × 600 (15 of 39 exact as they stand); the survey's layouts confirmed to the
  pixel, one corrected, four entries new; T4's scope smaller, T0 new. Four faults of the map's play told the map-client lane (its inbox, for `map-client-sub1`), the uncompressed map
  the adventure lane. **To resume:** T0, then T1, once the second half of E24's last task is in `master` too (the first: #1881). HD's staging: `original-data/hd/hd-5.8.0.tar` besides the list above.
- **2026-12-29, E29 M1 whole (`client/e29-m1`; docs and the harness, no client code; `E29-log.md`).** Plain HD 5.8 read,
  run under Wine and surveyed: 80 features, the layouts' formulas, 18 rules (`docs/rules/surveys/E29-hd.md`); HD's instance of
  the harness (`hd-setup.sh`, the group `hd`: 23 shots, each twice the same); the checkpoint (CLT-Q200: E29's decisions 8 to
  11), M2 refined. A fresh reviewer's ten findings settled in the survey. The `shared/` part is merged (#1879). On the user's computer: `original-data/hd/` (`hd-5.8.0.tar`, `patches.txt`).
- **2026-12-28, the inbox sweep (three sessions, `client/inbox-2026-12-28`, `cross-lane`; no original data, so
  nothing of it was seen with the game).** *Shell:* the scenario list's mouse wheel; a save replayed by the engine's
  `Replay::play`; CLT-Q198 answered (c) and built (the scroll bars' lost report), Q199 answered (a). *Battle:* a battle's rules from its manifest's ranking and options,
  `wait_for_sounds` for the start sound, the silent buttons' press samples, the lost cursor, `CLT-STUB-1` lifted, the
  question at the automatic Ballista's turn in a battle fought here (`E17-log.md`). *Book:* the page turns' clips and
  one book memory with the map, the captured artifacts' message, a combination asked over the battle. The inbox's
  closed entries are in the archive, each with how it closed; four tasks cut (CLT-S1 to S4).
