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
  entry the original's TCP/IP path against a server, the map the host's, its pictures from the
  server first (T2's ADR), the wire's gaps this lane's in `cross-lane` PRs. MCL-Q97 (b) built
  (another human's moves played after a hand-over's cover, design §5.50). T1 cut in two by the
  user: **T1a** (the session's reads listed, design §8.2) and **T2a** (the draft
  `adr-drafts/0020-amendment-map-from-host.md`, **accepted** by the user 2026-12-05) done;
  **T1b** (the seam in code, kept whole by the user) done 2026-12-06: `h3_map_client::host`
  (`Host`, the in-process `Local`), the seats' turn and battle read from their frames (design
  §8.2, "The seam as built"). **Next** (the queue): **T2b** (the pictures over the wire), **T2c**
  (the host's map on the server), each cut with the user at its start; the draft's `shared/`
  pull request before T2b's first build merges.
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q62 to Q64, Q67 to Q74, Q76 to Q88, Q92, Q93, Q95, Q96, Q98 (none blocks but Q98 T6; MCL-Q37 partly answered at T11d: the guarded tiles in play; MCL-Q94 answered at T12; Q61, Q65, Q66 answered at M6 T0, built by `map-client-sub1`;
  MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused
  visit's event (the Library's refusal, a Marletto Tower's visit again), MCL-Q83 a scripted
  computer, MCL-Q92 the Swan Pond's stale bar, MCL-Q93 the Sirens' box under a level limit, MCL-Q95 a regain and a pending track, MCL-Q96 every battle's opening alike; MCL-Q97 answered by a recording, then changed to (b) by the user at M8 T0; MCL-Q98 Auto Combat over the wire, blocks T6).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q99**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-06): M8 T1b's (`map-client/e24-m8-t1b`): watch it until it
  merges.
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

- **2026-12-06, E24 M8 T1b** (the user kept it whole at the start). The host behind a trait
  (`host.rs`: `Host`, `Told`, `Local`; the G reads named with their stubs), `HotSeat` the seats'
  side over it, its methods unchanged; `turn`, `held`, `held_over` and the battle held read from
  the frames. A temporary cross-check against the engine's reads after every call (the tests,
  Judgement Day's script and window game) found no difference, then removed; the records now
  compared with the session's to the byte. Inbox notes to both sub-lanes.

- **2026-12-05, E24 M8 T1a and T2a** (the user's cut at the start: T1 in two, T1a and T2's
  draft now, both docs). The session's reads listed by kind (design §8.2; MCL-Q98 Auto Combat
  over the wire, new); the ADR draft (a whole game's map from its host, its pictures over the
  wire) written and accepted, its three questions answered (the stored map's reach in the user's
  own words: a custom map served on request, a shipped one resolved from the client's install);
  the queue's T1b, T2b, T2c; inbox notes to the server and adventure lanes.

- **2026-12-05, E24 M8 T0 and MCL-Q97 (b)** (the user: T0 first, then MCL-Q97's change as its
  own PR). M8 refined (scope, decisions, exit, T1 to T9; the TCP/IP survey, design §8.1); inbox
  notes to the server, adventure and client lanes; the README's row (#1459, #1460). MCL-Q97 (b)
  built (the cover first, the missed turns after it, the clock from the viewer's start; kind 5
  for a human): tests; `check.sh` with the originals; `drawn` the same (the scripted ones too;
  sub2's eight town frames not drawn yet); the window game's replay as kept (128 commands,
  0xcf678062f09a28e1).
