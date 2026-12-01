# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M4** closed and archived with their review lists (`E24-archive.md`; M4's accepted at M5 T0);
  the crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its adapters and the
  `h3-map-view` binary, since M5 T2a); 56 situations and every sequence and scripted game as
  recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` built in the root's `target/debug`); the
  66 golden player records play to their end. **M5 refined 2026-11-24 at T0** (hot seat on the
  adventure map; M6 the hero's screens, M7 the town screen, M8 live play sketched): the user's
  rules there bind every task, above all **the engine and the server the only authority** (no
  rules table or map text read in play; the pictures from the map file until an ADR) and **the
  shell on top** (`h3-map-client` this lane's adapters library, the shell's own crate the client
  lane's). **T1** to **T5** done 2026-11-24 to 28, each cut at its start by the user (the epic's
  M5 task line, the log's entries). **T6** (the battles in play) **done** 2026-11-28 to 12-01 in
  five tasks (design §5.33 to §5.37): T6a a human's attack played live, T6b and T6c the defended
  and the two humans' battles (`h3-battle-client`, `cross-lane`), T6d Auto Combat, T6e the
  guards' fights (three parts: the questions and an OK that fights, each object's rest after the
  battle, the record player's battles by the switch as play's; each kind played under Xvfb with
  `--check` exact). **T7** (a whole game) cut in two by the user at its start (2026-12-01; day 8;
  the shell's move into its own crate the client lane's, first): **T7a done** 2026-12-01 (design
  §5.38: `h3_map_client::script`, `play --script` and `--replay`, `Judgement Day` to day 8 in
  `clients/map/games/`), **T7b done** 2026-12-01 (design §5.39: the game re-made with every
  dwelling's offer declined, the user's choice; played by hand under Xvfb by `h3play.py` from
  `judgement-day.window.txt`, its replay the script's byte for byte; `play --by-hand`).
  **Next: T8** (M5's closure, with T7b's findings left: its queue entry). Open questions: MCL-Q29 to MCL-Q46, MCL-Q48 (added to at T6e3: the abandoned
  mine's box), MCL-Q49, MCL-Q58 to MCL-Q74, MCL-Q76 to MCL-Q85 (none blocks; MCL-Q83 asks the
  server's record to keep a scripted computer a computer). Stubs: `MCL-STUB-1` (a random
  artifact's picture), `-4` (no days without a town on a record, E10), `-5` (a computer's turn
  ended at once, E31's increment 2), `-7` (an M6/M7 screen or window: its notice), `-8` (no
  timed event's box in play), `-11` (the track's kept place at a battle's return, MCL-Q78),
  `-12` (a draw against a player's side), `-13` (play's battle against a computer's side, with
  `-5`), `-14` (a map event's rewards not told), `-15` (a record's declined guards' question not
  shown by the record player), `-16` (a hot seat's defended battle not shown by the record
  player), `-17` (the Idol's and the Mercenary Camp's visits told nothing), `-18` (a walk's
  revealed objects the map file's). Next ids **MCL-Q86**, **MCL-STUB-19**.
- **Open pull requests** (2026-12-01): T7b's, PR #PRNUM (`map-client/e24-m5-t7b`). The review
  branches `map-client/e24-m3-t7-review`, `-m4-t6-review` are not for merging. Merged branches are the user's to delete (the proxy refuses it).
- **Ownership** (`lanes.toml`): this lane's crates in the client workspace (`clients/crates/h3-map…`: `h3-map-view`, `h3-map-client`), its data folder `clients/map/`, `docs/epics/E24*` and this folder; branches `map-client/<task>`; ids `MCL-Q<n>`, `MCL-QUIRK-<n>` (asset fixes), `MCL-STUB-<n>`; ADR drafts in `adr-drafts/`. **Common** with the client lane: the foundation (`h3-assets`, `h3-render`, `h3-sdl`, `h3-ui`, the workspace's `Cargo.toml`, `deny.toml`, `.gitignore`, `README.md`, `scripts/`, the string catalogue `clients/text/`, kept common by the user at T0) and the capture harness `clients/capture/` (the adventure lane changes it too): an additive change freely, a change in behaviour noted in the client lane's inbox. The rest of `clients/` is the client lane's (`h3-view` included).
- **The writer:** this lane adds what its situations need to `h3_map::writer` (the adventure lane's) in additive `cross-lane` pull requests, noted in that lane's inbox (`docs/formats/h3m.md`). It refuses an owner that is no player: a situation gives each owning colour a hero.
- **From E17** (`clients/README.md`; ADR-0020, ADR-0024): the decoders, the compositor, the SDL 3 adapter, the string catalogue, the gate, the harness (the original under Wine, `h3mem.py`, `h3map.py`: the runbook `clients/capture/README.md`).
- **The engine side:** `h3_map::parse` gives the raw map with every picture (`h3_map_view::art` reads it); the import keeps none; a view's objects come in tile order without an index (found in the file by type and anchor, `h3_map_view::engine`); `h3-server record` writes a whole game's record per player (protocol v76, record format 5); every shipped map imports (E09).
- **Checkpoints** per milestone (the autonomy contract below): fresh reviewers (one per area), the user's review list, a hand test on the user's machine where the window changed (`clients/out/win/`: a `.cmd` with the checks on screen, a notes file).

## Autonomy contract (agreed by the user, 2026-10-12, for the client lane; this lane's since the split, 2026-10-23)

- **Agent decides, marked provisional:** the inner structure of the client crates, names, test layout, CLI flags, caching, debug output; asset fixes whose source is a code reading or a reference frame (each an entry with its id). Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency (`png`, an MP3 decoder), the asset tables' and layouts' formats, a visual deviation from the original without a reference. List them in the epic's review list and go on.
- **Ask as an open question** (the user, 2026-10-22): every oddity of the original a reading or a recording finds becomes an `MCL-Q<n>` in the same task (copy, fix with the original's for the comparisons only, or an option; a recommendation); build it as the original's meanwhile.
- **Stop the line:** a change to an engine crate or another lane's paths (CLT-Q1 was one; a change to the client lane's paths, `h3-view` included), shared paths (CI, `lanes.toml`: a `shared/` PR), heavy dependencies (the window/audio library, a GPU stack, a UI framework, a video codec), licence questions (reading MMArchive's, homm3-unpacker's or DDrawCompat's code included), committing anything taken from the original beyond identifiers and numbers (ADR-0009), anything that would write into the installation. Write the question (`MCL-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the gate's and `h3map.py`'s staged files, a template's class in memory, `STALE` situations, one game at a time; the client lane's traps apply to the foundation and the harness (`docs/lanes/client/TRAPS.md`).

## Asset notes

The user's dictation (2026-10-12): `docs/lanes/client/ASSET-NOTES.md`; this lane's research items: `ASSET-NOTES.md` here.

## Recent sessions

- **2026-12-01, E24 M5 T7b** (one session; kept whole by the user). The window cannot hire (the
  recruit question an M7 notice): the user chose the game re-made with every dwelling's offer
  declined (new day-8 battle lines). `play --by-hand` (a `--check` run's battles take the mouse),
  `h3play.py` and `judgement-day.window.txt`: 16 views by hand, every frame read back exact, the
  replay the script's byte for byte. Found and fixed: a path turning back beside its start
  (`in_order`), a chest left drawn; placed: `MCL-STUB-17`, `-18`, a missing cover box for T8;
  `SRV-STUB-3` seen. The PC needed only for the first minutes; the VM restarted once. PR #PRNUM.

- **2026-12-01, E24 M5 T7a** (one session; the user cut T7 in two, day 8, the shell's move the
  client lane's first). Built `h3_map_client::script` (a human's command a line, `to` and `auto`,
  battles through the seat), `HotSeat::replay`, `play --script`/`--replay`; `Judgement Day` played
  to day 8 by `clients/map/games/judgement-day.txt` (118 commands, 2 battles), its replay verified
  and its records equal to `h3-server record`'s; `MCL-STUB-16` (the record player's defended
  battle). The PC was needed only for the first minutes (58 originals staged, sums checked).
  PR #1289.

- **2026-12-01, E24 M5 T6d and T6e** (one runner session, four workers in turn: T6d kept whole,
  T6e cut in three by the user). T6d: Auto Combat in play (design §5.36), PR #1277 merged. T6e
  (design §5.37): the guards' questions asked in play and their OK the battle (MCL-Q84), each
  object's rest after it and an event's guards as a find (MCL-Q85, `MCL-STUB-14`), the record
  player's guards', events' and zone entries' battles by the switch as play's (`MCL-STUB-15`; a
  guarded Pandora's Box left drawn after its rewards found under Xvfb and fixed; MCL-Q48 added
  to). Each kind played under Xvfb with `--check` exact; `drawn` as recorded. The VM restarted
  once (T6e2's worker resumed). PR #1285.
