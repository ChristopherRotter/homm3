# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M5** closed and archived (`E24-archive.md`); M5's rules bind what follows: **the engine and
  the server the only authority**, **the shell on top**, **no freeze for loading content** (the
  epic's decisions). The crates `clients/crates/h3-map-view` (pure) and `h3-map-client` (its
  adapters, play and the `h3-map-view` binary); 56 situations and every sequence and scripted game
  as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which captures a change
  needs"; the scripted ones need `h3` and `h3-server` in the root's `target/debug`). **Hand
  tests** (the user, 2026-12-05): kept to a minimum; a reported issue reproduced and its fix
  verified here before another kit. **M8** (live play against the server; the epic's M8 section,
  design `E24-design-m8.md`, log `E24-log-m8.md`): **T1** to **T4 done** (design-m8 §8.2 to
  §8.18: the seam, the host's map and its pictures, the wire's gaps up to protocol v132, a
  headless client of a whole game with its re-join and record). **T5** (the window's live play)
  cut by the user into T5a, T5b (T5b1, T5b2a to T5b2c4, the user's T5b3) and T5c (2026-12-09 to
  -14; the queue; **the queries asynchronous**): **T5a** to **T5b2c3 done** (design-m8 §8.19 to
  §8.28: the view on a connection, the others' turns live, a seat joined in another's turn, the
  waiting view's input, the screens on another's turn and their close at a kept message);
  **T5b2c4 done** (a: the original's chat read and the wire, protocol v140, `cross-lane`; b: the
  chat in the window, its edit, lines, whispers, ping and turn line, `chat-typing` and
  `chat-expiry` exact; design-m8 §8.29, §8.30): **T5b done**. **T5c** cut in three by the user
  (2026-12-14): **T5c1 done** (the server's clock in the window; `cross-lane`: the session tells
  no clock before a seat's snapshot; design-m8 §8.31); **T5c2 done** (kept whole by the user: a
  drop and re-join in the window, the seat's own drop; design-m8 §8.32); **next T5c3** (the
  runner), beside it the window's check over a long human turn (two older defects T5c2's run
  found: the queue); a level-up's own time T6's (`MCL-STUB-37`).
  Battles over the wire and Auto Combat (MCL-Q98) are T6's (`MCL-STUB-31`, `-33`). `SRV-STUB-10` deferred by the
  user until a view needs it; `[limits] host_map_file_bytes` 1 MiB since T2c3b. The pictures' and
  texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q63, Q64, Q67 to Q74, Q76 to Q83,
  Q85 to Q88, Q92, Q93, Q95, Q96, Q100, Q105, Q108 (Enter on the map; none blocks); MCL-Q87
  and Q88 asked of the engine lanes.
  Answered lately: Q106 (b) and Q107 (c) (T5b2c4b), Q103 (a) and Q104 (b) (T5b2c3), Q102 (a)
  (T5b2c4), Q98 (T3's cut: the server plays Auto Combat one action at a time; T6).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`, `-31` (Auto Combat over the wire only since T4b), `-32` (a re-join inside a battle, T8),
  `-33` (the window's battles over the wire, T6), `-36` (the chat's cheat codes, line check and
  wrapped lines' count), `-37` (a level-up's time over the wire in the window, T6), `-38` (a
  window's re-join after the server cut the seat's record). Next ids **MCL-Q109**, **MCL-STUB-39**.
- **Open pull requests** (2026-12-15): T5c2's (`map-client/e24-m8-t5c2`, the map client only):
  watch it until it merges.
  The review branches `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review` are not for
  merging. Merged branches are the user's to delete (the proxy refuses it).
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

- **2026-12-15, E24 M8 T5c2** (kept whole by the user; the original data staged before the PC
  left). A drop and re-join in the window: the drop the seat's own (the headless one through it
  too), taken at the window's main pass, the view living on (what it missed folded, the clock
  told anew, the reach asked again); a record the server cut while away refused (`MCL-STUB-38`).
  Run by hand with two idle windows, both dropping: both lived on, every frame exact; the run
  found two older defects of the window's headless check (the queue). Next T5c3.

- **2026-12-14, E24 M8 T5c1** (T5c cut in three by the user; a level-up's time T6's; the original
  data staged before the PC left). The server's clock in the window: the game's clock from the
  lobby's list, the timer placed by the server's time left, an expiry each turn, the heard lines
  kept for the window's check; `cross-lane` (the user's consent): the session told a seat its clock
  before its snapshot, so no timed server game had opened in the window. Run by hand in 1-minute
  turns: three expiries, every frame exact. Next T5c2.

- **2026-12-14, E24 M8 T5b2c4b** (kept whole by the user; MCL-Q106 (b), Q107 (c)). The chat in
  the window: its edit, the players' and system lines, whispers, the ping, the turn's line;
  `chat-typing` and `chat-expiry` exact; run by hand with two windows. MCL-Q108. Next T5c.
