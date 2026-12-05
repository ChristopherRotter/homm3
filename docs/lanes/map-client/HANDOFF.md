# Map client lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E24** (`docs/epics/E24-map-client.md`; log `E24-log.md`, design `E24-design.md`): **M1** to
  **M4** closed and archived (`E24-archive.md`); the crates `clients/crates/h3-map-view` (pure) and
  `h3-map-client` (its adapters and the `h3-map-view` binary); 56 situations and every sequence and
  scripted game as recorded (a viewer change runs `h3map.py drawn` first: the runbook, "Which
  captures a change needs"; the scripted ones need `h3` and `h3-server` in the root's
  `target/debug`). **M5** (hot seat on the adventure map; its rules bind every task: **the engine
  and the server the only authority**, **the shell on top**): T1 to T12 done (the epic's M5 task
  line; design §5.22 to §5.53), four hand tests' findings fixed in T9 to T12. **The fifth hand
  test** 2026-12-05 (kit `m5e`): two findings reproduced here and fixed in **T13** (the cursor
  after a zone's fight's dissolve, a random monster's attack picture; §5.54; the PR below); the
  third, MCL-Q97, to a recording of the original (the queue). **Hand tests** (the user,
  2026-12-05; `docs/08-work-process.md`, "Checkpoints", #1436): kept to a minimum; a reported
  issue reproduced here and its fix verified here before another kit. **Next:** M5's closure once
  T13 merges, without a sixth kit (the branch `map-client/e24-m5-closure` holds a draft made
  before the fifth test: rebuild it from `master`), then the MCL-Q97 recording and **M8 T0** (the
  queue).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M5 and M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q62 to Q64, Q67 to Q74, Q76 to Q88, Q92, Q93, Q95 to Q97 (none blocks; MCL-Q37 partly answered at T11d: the guarded tiles in play; MCL-Q94 answered at T12; Q61, Q65, Q66 answered at M6 T0, built by `map-client-sub1`;
  MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused
  visit's event (the Library's refusal, a Marletto Tower's visit again), MCL-Q83 a scripted
  computer, MCL-Q92 the Swan Pond's stale bar, MCL-Q93 the Sirens' box under a level limit, MCL-Q95 a regain and a pending track, MCL-Q96 every battle's opening alike, MCL-Q97 another human's moves at a hand-over, to a recording).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q98**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-05): **#1436** (`shared/hand-tests`, the user's hand-test rule)
  and **#1442** (`map-client/e24-m5-t13`, T13): watch both until they merge. Not for merging: the draft
  branches `map-client/e24-m5-closure` and `shared/e24-m5-closure` (made before the fifth test),
  the review branches `map-client/e24-m3-t7-review`, `-m4-t6-review`, `-m5-t8-review`. Merged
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

- **2026-12-05, E24 M5's fifth hand test and T13** (the user: the kit, then the closure; after
  the test: issues reproduced here before any new kit). Kit `m5e` (master 58deedf) on the PC;
  the user's notes staged. The cursor after a zone's fight and the Griffins drawn as Pikemen
  reproduced by tests (both failing first) and fixed; the window under Xvfb checked; MCL-Q97 to
  a recording. #1436 (the rule), #1442 (T13). M5's closure drafted on its branches, not opened.

- **2026-12-05, E24 M5 T12** (the fourth hand test read and cut with the user: one `cross-lane`
  PR). Its files staged first. T12a on the kit's record (Red's hero now sighted by Blue's walk);
  T12b measured on the kit's game (release): the hand-over's 135 ms load and start and the clips
  now the start's 15 ms; T12c not reproduced (Windows), lines and a re-set added. Tests;
  `check.sh` with the originals, the drawn checks, the scoped verify; #1431.

- **2026-12-04, E24 M5 T11's kit** (after #1419 merged): `m5d` built from `master` 3f94b68 for
  Windows, its sheet for T11a to T11d; zipped, sent in the chat and unpacked into the user's
  `clients\out\win\` through the PC's bridge (a commit takes the chat's file: `SendUserFile`
  first). Docs only; #1425.
