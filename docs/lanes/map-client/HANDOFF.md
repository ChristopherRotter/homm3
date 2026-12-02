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
  lane's). **T1** to **T7** done 2026-11-24 to 12-01, each cut at its start by the user (the
  epic's M5 task line, the log's entries; design §5.22 to §5.39): the session, live input, the
  boxes, the hand-over and clock, the battles in play, `Judgement Day` to day 8 by script
  (`clients/map/games/judgement-day.txt`) and by hand under Xvfb (`h3play.py`,
  `judgement-day.window.txt`, its replay the script's byte for byte).
  **T8** (M5's closure, kept whole by the user; design §5.40): T7b's cover box fixed, six
  reviewers' 50 findings fixed or stubbed by six fixers (2026-12-02; PR #1308 merged). **T8's
  checkpoint** 2026-12-02: the kit on the user's machine (`clients/out/win/m5.cmd`,
  `m5-part3.cmd`, `m5-notes.txt` with the user's notes, `m5/`), the hand test's findings cut by
  the user into T9a to T9c (the queue), the review list read (the log's "M5 T8's checkpoint").
  **Next: T9a** (the walk's error from the shell, not reproduced: the user's `m5.txt` line asked;
  `MCL-STUB-18` lifted), then T9b, T9c, a second hand test and M5 archived. Open questions: MCL-Q29 to MCL-Q46, MCL-Q48 (added to at T6e3: the abandoned
  mine's box), MCL-Q49, MCL-Q58 to MCL-Q74, MCL-Q76 to MCL-Q88 (none blocks; MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes; MCL-Q83 asks the
  server's record to keep a scripted computer a computer; MCL-Q82 narrowed at T8). Stubs: `MCL-STUB-1` (a random
  artifact's picture), `-4` (no days without a town on a record, E10), `-5` (a computer's turn
  ended at once, E31's increment 2), `-7` (an M6/M7 screen or window: its notice), `-8` (no
  timed event's box in play), `-11` (the track's kept place at a battle's return, MCL-Q78),
  `-12` (a draw against a player's side; a garrison's plain cut), `-13` (a computer attacking a
  human, with `-5`), `-14` (a map event's rewards not told), `-15` (a record's declined guards'
  question not shown by the record player), `-16` (a hot seat's defended battle not shown by the
  record player), `-17` (a bonus or primary-skill object's box), `-18` (a revealed random
  object's picture), `-19` to `-21` (T8's stopgaps: a defender's level-up, a decision a battle
  leaves open, a plain cut's level-ups, each the engine's default), `-22` (a guarded pile fought
  at once: no rest), `-23` (the mouse-over's visited marks), `-24` (a walk not stopped by a key or a click, MCL-Q87).
  Next ids **MCL-Q89**, **MCL-STUB-25**.
- **Open pull requests** (2026-12-02): #1319, the checkpoint's (`map-client/e24-m5-t8-checkpoint`: the
  shell's map folder fixed, the review, the hand test's questions). The review branches `map-client/e24-m3-t7-review`, `-m4-t6-review`,
  `-m5-t8-review` are not for merging. Merged branches are the user's to delete (the proxy refuses it).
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

- **2026-12-02, E24 M5 T8's checkpoint.** The first kit never reached the user's checkout: built
  again from cc0f1f0 and put on the user's machine through the PC's shell (five parts written
  anew; part 3's duel map has no pictures: `m5-part3.cmd` on Judgement Day). Fixed: the shell's
  Begin gave play the build machine's map folder. The client lane's E27 M5 T1a, T1b reviewed. The
  user's hand test: about twenty findings, cut into T9a to T9c; the walk's stop and the red path
  asked of the engine lanes (MCL-Q87, MCL-Q88); the walk's error not reproduced under Xvfb. The
  review list read (two changes for T9b). The PC's shell dropped twice; the VM restarted twice.

- **2026-12-01 to 02, E24 M5 T8** (kept whole by the user; its checkpoint after "Begin calls
  play", merged meanwhile as #1298). T7b's cover box: the record player's Enter for a new week's
  message closed it (a live view's input now the player's alone). Six reviewers one at a time
  (R4, R6 on a read-only checkout), six fixers one at a time: 50 findings fixed or stubbed
  (`MCL-STUB-19` to `-23`, MCL-Q86; review branch `map-client/e24-m5-t8-review`). The PC's shell
  went early (the originals staged first); the session's server restarted once (F5 resumed).
  PR #1308. Next: the user's checkpoint with the kit.

- **2026-12-01, E24 M5 T7b** (one session; kept whole by the user). The window cannot hire (the
  recruit question an M7 notice): the user chose the game re-made with every dwelling's offer
  declined (new day-8 battle lines). `play --by-hand` (a `--check` run's battles take the mouse),
  `h3play.py` and `judgement-day.window.txt`: 16 views by hand, every frame read back exact, the
  replay the script's byte for byte. Found and fixed: a path turning back beside its start
  (`in_order`), a chest left drawn; placed: `MCL-STUB-17`, `-18`, a missing cover box for T8;
  `SRV-STUB-3` seen. The PC needed only for the first minutes; the VM restarted once. PR #1293.
