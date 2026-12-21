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
  design `E24-design-m8.md`, log `E24-log-m8.md`): **T1** to **T6 done** (design-m8 §8.2 to
  §8.39; their runners in `clients/map/games/*.online.window.sh`, Red's window by mouse and keys
  against a headless or windowed Blue on a local server; T6c: Auto Combat over the wire and
  Quick Combat's hidden battle, protocol v148, game state hash v50, `connect --quick-combat
  <day>`, `play --quick-combat`); **T7** (the entry) cut in five by the user (2026-12-21, the
  queue): **T7a done** (the network entry read, design-m8 §8.40; the server's setup phase
  proposed, §8.41; Wine 9.0 records only `net-host` and `net-search`, the rest by the hand kit
  `clients/out/win/m8-net/` on the user's PC); **T7b** cut in three by the user (the queue; MCL-Q113 (a), Q114 (a)): **T7b1 done**
  (the setup phase's wire and server without Begin, design-m8 §8.42; `cross-lane` server,
  **protocol v150**); **next T7b2** (Begin on the server, on T7b1's `Bound`), then T7b3 (the
  headless client). `SRV-STUB-10` deferred by the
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
  Q85 to Q88, Q92, Q93, Q95, Q96, Q100, Q105, Q108 (Enter on the map), Q109, Q115 to Q117 (T7's); MCL-Q87
  and Q88 asked of the engine lanes. Answered lately: Q113 (a), Q114 (a) (T7b), Q110 (a), Q111 (a') refined, Q112 (a)
  (T6c), Q98 (T6).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`, `-32` (a re-join inside a battle, T8),
  `-36` (the chat's cheat codes, line check and
  wrapped lines' count), `-38` (a window's re-join after the server cut the seat's record),
  `-39` (an attack on the waiting seat with no walk in sight to lay it on), `-40` (a hot seat's
  hidden question in no record), `-41` (no clip in the result window over the map); `-31` lifted
  by T6c. Next ids **MCL-Q118**, **MCL-STUB-42**.
- **Open pull requests** (2026-12-21): **#1743** T7b1's (`map-client/e24-m8-t7b1`, `cross-lane`
  server) and **#1742** its `shared/e24-m8-t7b1-security` (`docs/06-security.md`; merge first or with it):
  watch both until they merge.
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

- **2026-12-21 evening, E24 M8 T7b1** (MCL-Q113 (a), Q114 (a), the cut in three and the
  `cross-lane` server consent the user's). Design-m8 §8.42 by the runner; built by one worker
  (protocol v150, `h3_protocol::setup`, `h3_server::setup`); the list and the heroes in pieces
  by the frame bound. A thirteenth slip: `git log`/`status` in the user's folder (no lock).

- **2026-12-21, E24 M8 T7a** (T7 cut in five by the user, kept in M8; a hand kit for what Wine
  cannot record). The network entry read by one worker (§8.40: 32 scenario-screen messages, who
  may send each), the probe and the kit by another: Wine 9.0's DirectPlay stubs every TCP/IP
  session call. The setup phase proposed (§8.41), MCL-Q113 to Q117, T7b to T7e refined, the server
  and client lanes told. A twelfth slip: `git log`/`status`/`branch` in the user's folder (no lock).

- **2026-12-16 to 17, E24 M8 T6c** (kept whole; the shape and MCL-Q110 to Q112 the user's; MCL-Q111
  refined into stage 2b). Built in four stages by workers (the engine, the wire and the server,
  the client, the runs): Auto Combat's request and question over the wire, Quick Combat as the
  player's setting, a hidden battle played by its host with its boxes over the map (protocol
  v148 after `master` took v147). The runner found the boxes in the map's catalogue (fixed: the
  battle client's); the reference found the original's clip in the result window over the map
  (`MCL-STUB-41`). Two VM restarts mid-stage: the window runs repeated.
