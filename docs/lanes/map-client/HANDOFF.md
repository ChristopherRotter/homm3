# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M4** closed and archived (`E24-archive.md`); the crates `clients/crates/h3-map-view` (pure) and
  `h3-map-client` (its adapters and the `h3-map-view` binary); 56 situations and every sequence and
  scripted game as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which
  captures a change needs"; the scripted ones need `h3` and `h3-server` in the root's
  `target/debug`). **M5** (hot seat on the adventure map, refined 2026-11-24 at T0; the user's
  rules there bind every task: **the engine and the server the only authority**, **the shell on
  top**): T1 to T9 done (the epic's M5 task line; design §5.22 to §5.45). **The second hand test**
  2026-12-03 (`m5b-notes.txt`; the log's "M5's second hand test") cut by the user into T10a to
  T10d; **T10b** (a battle's hidden cursor no longer taken for lost) and **T10d** (a visit's marks
  the mouse-over's, `MCL-STUB-23` narrowed) **done** 2026-12-03 (design §5.46); **T10c** (a seat's
  turn after its hero's cast paired again: the dead Beholders, the stuck cursor and the hover's 4
  were one fault; a corpse never stood up by the mouse) **done** 2026-12-03 (design §5.47,
  `cross-lane` in the client lane's `h3-view`); **T10a** (a cover's fade held through a regained
  focus: the menu's music under the first cover came back at a focus blip; MCL-Q90's fix; the
  single game's music fall is the computers' turns', `MCL-STUB-5`) **done** 2026-12-03 (design
  §5.48). **The third kit** built 2026-12-04 and **the third hand test** run (the log's "M5's third hand
  test"): its findings cut by the user into T11a to T11d (the queue's T8 entry); **T11a done**
  2026-12-04 (design §5.49: a hero's cast's turn goes on; `cross-lane`). **Next:** T11b (two
  humans meeting: play ended at Blue's attack on Red; Blue's hero hidden in Red's view), then
  T11c, T11d, a fourth hand test, M5 archived and the README's E24 row (a `shared/` PR); then
  **M8 T0** (the queue).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M5 and M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q62 to Q64, Q67 to Q74, Q76 to Q88, Q92, Q93 (none blocks; Q61, Q65, Q66 answered at M6 T0, built by `map-client-sub1`;
  MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused
  visit's event (the Library's refusal, a Marletto Tower's visit again), MCL-Q83 a scripted
  computer, MCL-Q92 the Swan Pond's stale bar, MCL-Q93 the Sirens' box under a level limit).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q94**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-04): #1387, T11a (`map-client/e24-m5-t11a`, `cross-lane`; watch it until it merges; #1380 merged); `map-client/e24-sub-lanes` (the sub-lanes' docs, after `shared/sub-lanes`, #1397). The review branches
  `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review` are not for merging. Merged
  branches are the user's to delete (the proxy refuses it).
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

- **2026-12-04, the sub-lanes for M6 and M7** (the user's plan: this lane M5, then M8; M6 and
  M7 beside it). Its frictions named to the user (the dialogs both screens show, the unrefined
  milestones, the one-agent rule, the files every agent appends to, M8's session underneath, the
  user's checks): `shared/sub-lanes` (#1397) defines sub-lanes; this lane's docs give each its
  HANDOFF, QUEUE, log, design file, id ranges and blocks, the epic its M6, M7 and parallel plan,
  this queue M8 T0. Then M6 T0 in `map-client-sub1`.

- **2026-12-04, E24 M5's third hand test and T11a.** The user's `m5c` notes staged and cut
  into T11a to T11d. T11a: the seat's pairing ruled out by a probe of the record; the mouse's
  track stayed busy after a hero's own cast (also in a battle fought here); the original's turn
  going on read and built (`Start::resumes`, the shade again in the client's profile).
  The touched crates' tests with the originals, fmt, clippy, the scoped verify; PR #1387.

- **2026-12-04, E24 M5 T10's kit** (the third hand test's; the PC about to leave: its
  originals, MP3s, shell videos and the second kit's files staged first, the bridge gone before
  the kit was done). Built both exes of 3ce078d for Windows with their data and packs (`m5c`),
  zipped and attached to the chat. `master`'s Clients run was red: T10c's `seen.rs` one region
  short, an artifact of a generic's instantiations (TRAPS); `seen` made a wrapper over a `&dyn`
  body, `seen.rs` 0 missed under `cargo llvm-cov -p h3-view`; fmt, clippy (`h3-view`), the
  callers type-checked. PR #1380; then the user's hand test.
