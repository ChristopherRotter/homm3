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
  point 8 amended), the wire's gaps this lane's in `cross-lane` PRs. **T1a**, **T2a**, **T1b**, **T2b1**, **T2b2** done (the log); **T2b3** cut by the user
  2026-12-06 (design §8.3): **T2b3a** done (the hot seat pictured, `h3_map_view::art::told::
  ToldArt`; `cross-lane`), **Next:** T2b3b (the view built on the told art, the wire's objects in
  the map's order first, MCL-Q99 (a); cut at its start), then T2b3c, then **T2c** (the queue).
  **Red on `master`** (2026-12-06): `judgement_day_s_game…` (installation only; CI skips it):
  its pinned hash moved (an engine merge, E09 T76 or F5; the counts unchanged): TRAPS' "The
  shipped game is pinned" routine, a small task of its own. **Refactoring target** (the user, not
  E24): the `RawMap` → `MapPictures` conversion's three copies (`h3-server`, `h3_map_client::
  host`, the protocol's tests) in one place; for `BACKLOG.md` at the next `shared/` PR.
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q62 to Q64, Q67 to Q74, Q76 to Q88,
  Q92, Q93, Q95, Q96, Q98 (none blocks but Q98, Auto Combat over the wire: T6); MCL-Q87 and Q88
  asked of the engine lanes. Answered lately: Q61, Q65, Q66 (M6 T0, sub1's), Q94 (T12), Q97 (b)
  (M8 T0), Q99 (a) (T2b3's cut).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-27`. Next ids **MCL-Q100**, **MCL-STUB-28**.
- **Open pull requests** (2026-12-06): T2b3a's `map-client/e24-m8-t2b3a` (`cross-lane`):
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

- **2026-12-06, E24 M8 T2b3a** (the user's cut of T2b3: a, b, c; MCL-Q99 (a); the conversion
  copied, not moved: the protocol is pure). The hot seat's session pictured as a server's; the
  session's pictures shared (`Arc`); `Adventure::tile_pictures`; `ToldArt` from a view's pictures,
  checked against the map file in five hot seat tests and Judgement Day's; a battle's end keeps
  the told pictures. Inbox: server. Found `judgement_day`'s hash moved on `master`.

- **2026-12-06, E24 M8 T2b1 and T2b2** (the user's cut: the ADR's `shared/` PR, the layer and
  the wire now, both `cross-lane`). ADR-0020 point 8, ADR-0018 points 8, 11, 12 amended (#1474);
  `h3_map::pictures` (paired with the import through `in_static_layer`; the 160 shipped maps);
  protocol v113 (`Pictures` in views and reveals, the session's per-viewer `Told`, scenery from
  `Seen` tiles, objects as arrays; the server's offers and records pictured; the snapshot bound
  640 KiB, 569 KB measured); `MCL-STUB-27` (hero names); inboxes: adventure, town, server, client.

- **2026-12-06, E24 M8 T1b** (the user kept it whole at the start). The host behind a trait
  (`host.rs`: `Host`, `Told`, `Local`; the G reads named with their stubs), `HotSeat` the seats'
  side over it, its methods unchanged; `turn`, `held`, `held_over` and the battle held read from
  the frames. A temporary cross-check against the engine's reads after every call (the tests,
  Judgement Day's script and window game) found no difference, then removed; the records now
  compared with the session's to the byte. Inbox notes to both sub-lanes.
