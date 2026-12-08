# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M5** closed and archived (`E24-archive.md`); **M5** (hot seat on the adventure map) closed
  2026-12-05 after five hand tests and T13, its review list accepted with the user's conditions
  (the archive's end); its rules bind what follows: **the engine and the server the only
  authority**, **the shell on top** (the epic's M5 summary), and since its closure **no freeze for
  loading content** (the epic's decisions). The crates `clients/crates/h3-map-view` (pure) and
  `h3-map-client` (its adapters, play and the `h3-map-view` binary); 56 situations and every
  sequence and scripted game as recorded (a viewer change runs `h3map.py drawn` first: the
  runbook, "Which captures a change needs"; the scripted ones need `h3` and `h3-server` in the
  root's `target/debug`). **Hand tests** (the user, 2026-12-05; `docs/08-work-process.md`,
  "Checkpoints"): kept to a minimum; a reported issue reproduced here and its fix verified here
  before another kit. **M8** (live play against the server) refined with the user at T0
  (2026-12-05; the epic's M8 section, design `E24-design-m8.md`, log `E24-log-m8.md`): the
  entry the original's TCP/IP path, the map the host's, its pictures from the server (ADR-0020
  point 8 amended), the wire's gaps this lane's in `cross-lane` PRs. **T1** and **T2b** done
  (2026-12-05 to -07, each cut with the user: the epic's M8 section, the log; play's view drawn
  from its frames, design-m8 §8.3 to §8.5; protocol v113, v115). **T2c** (the host's map on the
  server) cut in three by the user (2026-12-07; the queue): **T2c1 done** (in-process, §8.6),
  T2c2 cut in two (2026-12-08): **T2c2a done** (the upload over the wire, v118, §8.7), **T2c2b
  done** (the rules for hosts' maps in the lobby's `Games`, v119, §8.8); T2c3 cut in two
  (2026-12-08): **T2c3a done** (the shipped maps' table, the base game's 161 copies, and what
  keeps a stored map, a custom map beside its archived replay; §8.9); **next T2c3b** (the fetch
  over the wire, the next protocol version after v120, and `06-security.md`'s rules in a
  `shared/` PR; cut with the user at its start); then T3 (the wire's gaps, the objects' texts
  among them: MCL-Q62 (a), Q84 (a), `MCL-STUB-28`).
  **Refactoring target** (the user, not E24): the `RawMap` → `MapPictures` conversion's three
  copies (`h3-server`, `h3_map_view::art::told::map_pictures` since T2b3b2, the protocol's tests)
  in one place; for `BACKLOG.md` at the next `shared/` PR.
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q63, Q64, Q67 to Q74, Q76 to Q83,
  Q85 to Q88, Q92, Q93, Q95, Q96, Q98 (none blocks but Q98, Auto Combat over the wire: T6);
  MCL-Q87 and Q88 asked of the engine lanes. Answered lately: Q97 (b) (M8 T0), Q99 (a) (T2b3's
  cut), Q62 (a) and Q84 (a) (T2b3c's cut: T3 builds them).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`, `-28`. Next ids **MCL-Q100**, **MCL-STUB-31**.
- **Open pull requests** (2026-12-08): T2c3a's (`map-client/e24-m8-t2c3a`, `cross-lane`): watch
  it until it merges.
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

- **2026-12-08, E24 M8 T2c3a** (T2c3 cut in two by the user at its start: the table and the
  retention now, the fetch T2c3b; the table the base game's 161 copies, HotA's to the hota
  lane's inbox; the original data and the four installations' `Maps` staged before the user's PC
  left, kept on the PC as `original-data/maps-installs/`). `h3_server::shipped` and
  `shipped-maps.toml`, checked by `examples/original_data.rs`; `whole::host::Store` (kept while a
  live or void journal names it; `<id>.h3m` beside a custom map's replay, dropped with it);
  `MCL-STUB-30` lifted; `cross-lane`. Inbox: server, hota.

- **2026-12-08, E24 M8 T2c2b** (kept whole by the user at its start: the rules in the lobby's
  `Games`, not the card; no upload bound listed; the original data and SoD's Faeries, All for One
  and Ascension staged before the user's PC left). Protocol v119: `wire::game::HostRules`,
  `Games`' `host_rules`, built at start from `[[host_rules]]`; the rules' identity one function
  for the manifest, a map offer and the host rules; the test client's `host_rules`;
  `cross-lane`. Inbox: server.

- **2026-12-08, E24 M8 T2c2a** (T2c2 cut in two by the user at its start: the upload now, the
  lobby's rules T2c2b; the pieces outside the message rates, paced by a byte allowance; the game
  created at the last piece; the original data and SoD's Faeries, All for One and Ascension staged
  before the user's PC left). Protocol v118: `UploadMap`, `UploadReady`, `MapPiece` (base64), ten
  refusals; the server's upload (places, pace, time, the acceptance off the task, the creation);
  `MCL-STUB-29` lifted; `cross-lane`. Inbox: server.
