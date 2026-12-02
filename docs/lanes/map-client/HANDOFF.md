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
  top**): T1 to T8 done (the epic's M5 task line; design §5.22 to §5.40); T8's checkpoint
  2026-12-02 cut the hand test's findings into T9a to T9c. **T9a done** 2026-12-02 (design §5.41:
  a reveal's random objects drawn as what they became, the fringe's too; `MCL-STUB-18` lifted).
  **Next: T9b**, then T9c, one kit and a second hand test, M5 archived and the README's E24 row (a
  `shared/` PR).
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q74, Q76 to Q88 (none blocks; MCL-Q87 the
  walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q83 a scripted computer).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-17`, `-19` to
  `-24`. Next ids **MCL-Q89**, **MCL-STUB-25**.
- **Open pull requests** (2026-12-02): T9a's (`map-client/e24-m5-t9a`). The review branches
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

- **2026-12-02, E24 M5 T9a** (kept whole by the user, a monster's word folded in, the kit after
  T9c). A reveal's random objects drawn as what they became (`Sighted::pictures`, `words`; the
  painter loads the picture on demand). Under Xvfb the Royal Griffins on Blue's day 3 stayed the
  placeholder: the engine shows the fringe's objects (ADV-FOG-005), so a reveal's own objects now
  carry the pictures, owners and words. The window game whole: 16 views exact, the hash kept. The
  VM restarted during the baseline (`master`'s CI stood for it).

- **2026-12-02, E24 M5 T8's checkpoint.** The first kit never reached the user's checkout: built
  again from cc0f1f0 and put on the user's machine through the PC's shell (five parts written
  anew; part 3's duel map has no pictures: `m5-part3.cmd` on Judgement Day). Fixed: the shell's
  Begin gave play the build machine's map folder. The client lane's E27 M5 T1a, T1b reviewed. The
  user's hand test: about twenty findings, cut into T9a to T9c; the walk's stop and the red path
  asked of the engine lanes (MCL-Q87, MCL-Q88); the walk's error fixed. The review list read (two
  changes for T9b). The PC's shell dropped twice, the VM restarted twice.

- **2026-12-01 to 02, E24 M5 T8** (kept whole by the user; its checkpoint after "Begin calls
  play", merged meanwhile as #1298). T7b's cover box: the record player's Enter for a new week's
  message closed it (a live view's input now the player's alone). Six reviewers one at a time
  (R4, R6 on a read-only checkout), six fixers one at a time: 50 findings fixed or stubbed
  (`MCL-STUB-19` to `-23`, MCL-Q86; review branch `map-client/e24-m5-t8-review`). The PC's shell
  went early (the originals staged first); the session's server restarted once (F5 resumed).
  PR #1308. Next: the user's checkpoint with the kit.
