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
  §5.48). **The third kit** built 2026-12-04 (`m5c-kit.zip`, attached to the session's chat:
  the user unzips it into `clients\out\win\`; two parts: the covers' and a selection's sounds, a
  hero's cast and the cursor in play's battles); T10c's coverage gap (`master`'s Clients red)
  fixed with it. **Next:** the user's third hand test (`m5c-notes.txt`), its findings cut with the
  user, then M5 archived and the README's E24 row (a `shared/` PR).
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q74, Q76 to Q88, Q92, Q93 (none blocks;
  MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused
  visit's event (the Library's refusal, a Marletto Tower's visit again), MCL-Q83 a scripted
  computer, MCL-Q92 the Swan Pond's stale bar, MCL-Q93 the Sirens' box under a level limit).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q94**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-04): the third kit and T10c's coverage gap (`map-client/e24-m5-kit3`, `cross-lane`; the number in the newest session entry). The review branches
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

- **2026-12-04, E24 M5 T10's kit** (the third hand test's; the PC about to leave: its
  originals, MP3s, shell videos and the second kit's files staged first, the bridge gone before
  the kit was done). Built both exes of 3ce078d for Windows with their data and packs (`m5c`),
  zipped and attached to the chat. `master`'s Clients run was red: T10c's `seen.rs` one region
  short, an artifact of a generic's instantiations (TRAPS); `seen` made a wrapper over a `&dyn`
  body, `seen.rs` 0 missed under `cargo llvm-cov -p h3-view`; fmt, clippy (`h3-view`), the
  callers type-checked. **In progress:** the pull request's CI; then the user's hand test.

- **2026-12-03, E24 M5 T10c and T10a** (the user's cut: T10c, then T10a, two pull requests; T10c's
  fix `cross-lane`, consented). GitHub's `master` was ahead of the PC (#1368 merged): its commits
  won. The PC's originals, MP3s, shell videos and the second kit's files staged first; the setup's
  baseline stopped after fmt, clippy and the doc tests (`master`'s CI green). T10c: the record
  replayed headless and by a probe as the seat grows it: the timeline right, the served turns
  wrong after Blue's Shield (`seen`'s casts); fixed in `h3-view`, tested in both crates. T10a: the
  menu's music and the music's fall were not what the cut assumed (a focus blip, the computers'
  turns: design §5.48); the cover's fade and MCL-Q90 fixed in the client's profile. Checks: the
  crates' tests with the originals, clippy, fmt, the scoped verify; #1374, #1376.

- **2026-12-03, E24 M5 T10b and T10d** (the user's choice of the second hand test's cut).
  The PC's originals, MP3s, shell videos, `m5b-notes.txt`, `m5b.txt` and `m5b-out/` staged first;
  the VM restarted during the setup's baseline (`master`'s CI stood for it). The findings read and
  cut with the user; the battle's cursor reproduced under Xvfb with `h3play.py` (a trace of
  `set_cursor`, dropped) and fixed; the mouse-over's marks built from the engine's scopes and a
  visit's events. MCL-Q89 to Q91 closed. The client lane's inbox told (`h3-view window`'s same
  check). Checks: `check.sh` all gates, `drawn` all the same, the scoped verify; #1368.
