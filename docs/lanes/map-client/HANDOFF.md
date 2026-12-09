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
  from its frames, design-m8 §8.3 to §8.5; protocol v113, v115). **T2c done** (2026-12-07 to
  -08, each part cut with the user: the host's map on the server, its upload, the lobby's rules,
  the shipped maps' table, what keeps a stored map and its fetch after the game; design-m8 §8.6
  to §8.10; protocol v118, v119, v121; `[limits] host_map_file_bytes` 1 MiB since T2c3b).
  **T3** cut in five by the user (2026-12-08, design-m8 §8.11): **T3a to T3d done** (2026-12-08
  to -09, each the session's frame by the user's choice: `GameDecision` v123, the map's texts
  v126, `GameFacts` v127, `GameArmies` v129; `SRV-STUB-5`, `MCL-STUB-28`, `-100`, `SRV-STUB-9`
  lifted; design-m8 §8.11 to §8.14); **next T3e** (`SRV-STUB-6`, `-7`, `-8`, `-10` where play
  needs them; `Told::Ended`, kept by T3d, goes with `-7` and `-8`), cut with the user at its start.
  Auto Combat (MCL-Q98, answered) is T6's.
  The pictures' and texts' conversion copies: `BACKLOG.md`'s refactoring target (T3b's `shared/`).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q63, Q64, Q67 to Q74, Q76 to Q83,
  Q85 to Q88, Q92, Q93, Q95, Q96 (none blocks); MCL-Q87 and Q88 asked of the engine lanes.
  Answered lately: Q62 (a) and Q84 (a) (built by T3b; a quest's texts E12's), Q98 (T3's cut: the
  server plays Auto Combat one action at a time; T6), Q60 (a) (done by T3a).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q100**, **MCL-STUB-31**.
- **Open pull requests** (2026-12-09): T3d's #1561 (`map-client/e24-m8-t3d`, `cross-lane`;
  protocol v129: E09 T82 took v128) and its `shared/` #1565 (`06-security.md`'s version; merges
  first; #1560 merged): watch them until they merge.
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

- **2026-12-09, E24 M8 T3d** (the session frame and kept whole, both by the user at its start; the
  original data staged before the user's PC left, its repo a day behind GitHub). Protocol v129:
  `GameArmies` with each own hero whose army changed, from T3c's kept inputs
  (`FactsInputs::armies`, `armies_changed`; 141 frames over the golden replays); the fold's
  `armies_told`; the hot seat's `HotSeat::army` from the seat's view, `Host::army` gone; the record
  player's visit battles carry the told army (`Battled::army`, the fights' `army`). `Told::Ended`
  kept: the fold still misses a battle's spoils and level-ups (`SRV-STUB-7`, `-8`). Inbox: server,
  adventure, sub1, sub2.

- **2026-12-08, E24 M8 T3c** (kept whole by the user at its start; the session frame, the user's
  over a fold that derives them or the events carrying them; the original data staged before the
  user's PC left). Protocol v127: `GameFacts` with each own hero whose facts changed, right after
  the decision's place (`h3_game::own_facts`, `FactsInputs`, `facts_from`); measured first: derived
  anew for every viewer after every command 5.2 times `apply`, so derived again only when their
  inputs changed (22 %); the fold's `facts_told`; play's facts from the seats' frames,
  `Host::facts` gone. Inbox: server, adventure.

- **2026-12-08, E24 M8 T3b** (kept whole by the user; the texts from a session layer beside the
  pictures). Protocol v126: `h3_map::texts`, the session's `Teller` (bounded texts), `Fight`'s
  first stack where the original names it; play's questions from the told offer. Inbox: server,
  adventure, town, ai, sub1, sub2.
