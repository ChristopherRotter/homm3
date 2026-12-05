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
  top**): T1 to T10 done (the epic's M5 task line; design §5.22 to §5.48); **the third hand test**
  2026-12-04 (the log's "M5's third hand test") cut by the user into T11a to T11d, all four
  **done** 2026-12-04, all `cross-lane`: **T11a** (a hero's cast's turn goes on, design §5.49),
  **T11b** (a two humans' battle keeps the attacker in turn; `HeroSighted`, protocol v104; another
  human's turn seen live, §5.50), **T11c** (the battle's tracks decoded ahead, a regain keeps a
  pending track MCL-Q95, the panel's press sample, §5.51), **T11d** (the reachable tiles a monster
  guards in the engine's `Moves`, protocol v109, the cursor's attack there, MCL-Q37 (a) for them;
  a hosted dialog's close drawn at once, §5.52). The fourth kit **built** 2026-12-04 (the log's
  "M5 T11's kit": `m5d.cmd`, `m5d-notes.txt`, `m5d/` in the user's `clients\out\win\`).
  **Next:** the user's fourth hand test (`m5d-notes.txt`, `m5d.txt`'s `battle:` lines,
  `m5d-out/`: stage them first), its findings cut with the user; M5 archived and the README's E24
  row (a `shared/` PR); then **M8 T0** (the queue).
- **Sub-lanes** (the user, 2026-12-04; `docs/08-work-process.md`, "Sub-lanes"; the epic's "The
  parallel plan"): **`map-client-sub1`** runs M6 (`sub1/HANDOFF.md`, `QUEUE.md`), **`-sub2`** M7
  (`sub2/`), beside this lane's M5 and M8; their branches `map-client/e24-m6-…`, `-m7-…`. Ids by
  range: this lane MCL-Q94 to Q199, MCL-STUB-27 to -99, MCL-QUIRK-1 to -99; sub1 MCL-Q200 to
  Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199; sub2 MCL-Q300 to Q399, MCL-STUB-200 to -299,
  MCL-QUIRK-200 to -299. This queue's inbox stays the one inbox: its M6 and M7 entries are the
  sub-lanes' to take.
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q60, Q62 to Q64, Q67 to Q74, Q76 to Q88, Q92 to Q96 (none blocks; MCL-Q37 partly answered at T11d: the guarded tiles in play; Q61, Q65, Q66 answered at M6 T0, built by `map-client-sub1`;
  MCL-Q87 the walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused
  visit's event (the Library's refusal, a Marletto Tower's visit again), MCL-Q83 a scripted
  computer, MCL-Q92 the Swan Pond's stale bar, MCL-Q93 the Sirens' box under a level limit, MCL-Q94 a hero a walk reveals drawn from the
  next turn, MCL-Q95 a regain and a pending track, MCL-Q96 every battle's opening alike).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-16`, `-20` to
  `-26`. Next ids **MCL-Q97**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-04): **#1425** (`map-client/e24-m5-kit4`, the kit's docs): watch
  it until it merges (#1419, T11d, merged). The review branches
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

- **2026-12-04, E24 M5 T11's kit** (after #1419 merged): `m5d` built from `master` 3f94b68 for
  Windows, its sheet for T11a to T11d; zipped, sent in the chat and unpacked into the user's
  `clients\out\win\` through the PC's bridge (a commit takes the chat's file: `SendUserFile`
  first). Docs only; #1425.

- **2026-12-04, E24 M5 T11d** (the user at the start: both findings in one `cross-lane` pull
  request; MCL-Q37 (a) for the guarded tiles). The PC's originals and the third kit's files
  staged first. Read: play's cursor took a record start's guard bits (none) and the engine's
  `Moves` told no guard; after a hosted dialog's close the loop waited for input (250 ms with
  nothing due) before the whole redraw (the kit's log: a frame 253.5 ms late). Built:
  `Moves::guarded` (v109, from `guard_of`), `Reach::guarded`, `Hover::cursor_by`'s guarded tiles,
  `window::wait_ms`. Tests; `h3shell.py drawn` (0 not as recorded), `h3map.py drawn` (every
  situation and sequence the same, the 20 scripted ones with the engine's binaries), `check.sh`
  with the originals, the server scoped verify, `check-lane --cross-lane`; #1419.

- **2026-12-04, E24 M5 T11c** (the user at the start: all three findings, one `cross-lane` pull
  request; the map's track had played through the whole battle). The PC's originals and the
  third kit's notes staged first. Measured on the kit's replay through the host (release): the
  hand-over's 540 ms (the battle loaded again, its sound decoded); a model of the hand-over and a
  `host_game` run on SDL's dummy drivers heard the combat track at about 7 s (the original's
  timing). Built: the battle's tracks decoded ahead (225 ms left), a decoding settled before the
  lend (a stuck thread found by the model), MCL-Q95 in `h3-ui`, the panel's press sample in the
  battle client, the battle's sound lines in the report. Tests, fmt, clippy, `check.sh` with the
  originals, the scoped verify; #1414.
