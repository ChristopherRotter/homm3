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
  2026-12-02 cut the hand test's findings into T9a to T9c. **T9a done** 2026-12-02 (design §5.41;
  `MCL-STUB-18` lifted). **T9b done** 2026-12-03 (kept whole in one PR by the user, six workers in
  turn; design §5.42: play starts a turn at the cover's OK, the start's and the visits' sounds, the
  Move Reminder by the points left, a refused battle choice Defend, a defending human's level-up
  asked; `MCL-STUB-19` lifted). T9c cut in three by the user (2026-12-03): **T9c1 done**
  2026-12-03 (design §5.43: the Idol of Fortune's, the Mercenary Camp's, the Marletto Tower's,
  the Garden of Revelation's and the Library's boxes; `MCL-STUB-17` narrowed, MCL-Q42 widened).
  **T9c2 done** 2026-12-03 (design §5.44: the luck, morale and movement objects' boxes, the
  Temple's seventh day, the visit's end's lists and buttons, the Buoy and the Mermaids from
  beside; `MCL-STUB-17` narrowed, MCL-Q92). **Next: T9c3** (the Magic Spring, the Sirens, the
  Stables), then one kit and a second hand test (MCL-Q89 and MCL-Q91 ask the user to look again),
  M5 archived and the README's E24 row (a `shared/` PR).
- **Open questions:** MCL-Q29 to Q46, Q48, Q49, Q58 to Q74, Q76 to Q92 (none blocks; MCL-Q87 the
  walk's stop and MCL-Q88 the red path asked of the engine lanes, MCL-Q42 a refused visit's
  event (widened at T9c1: the Library's refusal), MCL-Q83 a scripted computer,
  MCL-Q89 the cover's wait and MCL-Q91 the music under System Options for the next hand test,
  MCL-Q92 the Swan Pond's stale bar).
  **Stubs** (`docs/stubs.toml`): `MCL-STUB-1`, `-4`, `-5`, `-7`, `-8`, `-11` to `-17`, `-20` to
  `-26`. Next ids **MCL-Q93**, **MCL-STUB-27**.
- **Open pull requests** (2026-12-03): T9c2's #PRNUM (`map-client/e24-m5-t9c2`). The review branches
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

- **2026-12-03, E24 M5 T9c2** (the user's "one bigger task" for the session). The PC's originals,
  MP3s, shell videos and hand-test notes staged first (its shell left mid-session); the setup's
  baseline stopped (`master`'s CI stood for it). Read the nine handlers' boxes and
  `visit_and_update` past the visit; built `Find::Bonus`, `Find::Fortune`, the Temple's seventh
  day, the visit end's redraws and test, the beside visits by `NOT_ENTERED`; eleven sequences
  recorded, every frame exact but the Swan Pond's two (MCL-Q92). Staging traps noted (TRAPS).
  `master` merged (the Lighthouse's hash v32): Judgement Day pinned again (0x58461e75a900b286);
  the window game had stalled since T9c1 (its Idols' and Camp's boxes unanswered): an Enter
  each, 16 views exact. Checks: `drawn` all the same but the eleven new, `check.sh` and the
  verify green.

- **2026-12-03, E24 M5 T9c1** (T9c cut in three by the user at its start; the kit after all
  three). The PC's originals and MP3s staged first; the setup's baseline stopped (`master`'s CI
  stood for it). Read the five handlers' boxes; built `Find::Primary` (the Star Axis' find by
  skill), `Find::Library`, `Find::Idol`, the live part's `standing`; seven `find-*` sequences
  recorded, every frame exact. The once-per-hero objects' visited boxes and the Library's refusal
  wait for the engine's event (MCL-Q42 widened, the adventure lane told). Checks: `drawn` all the
  same but the seven new, `check.sh` and the verify green.

- **2026-12-03, E24 M5 T9b** (kept whole in one PR by the user, its work spread over six
  workers run one at a time: five parts, then the checks). The PC's originals, MP3s, shell videos
  and the user's hand-test notes staged first; the setup's baseline stopped (`master`'s CI stood
  for it). Built: the cover's OK starts the turn (MCL-Q89: the code waits while Miles reports the
  sample playing, so the user's Windows run is unexplained), Move Hero under the first cover, the
  cover's sound cut, eight effect streams, the first day's `newday.wav`, the visit sounds
  (`visit_sound` 0x4AB410), the Move Reminder by `hero_can_move`, Defend as the fallback,
  `MCL-STUB-19` lifted, the focus followed under a hosted dialog (MCL-Q91 (b)). `master` merged
  three times (the client lane's T2a, T2b2, T3a in our play; the engine's hash moves: Judgement
  Day pinned again). Checks: `drawn` all the same, the window game exact, `end-score-press`
  closer to the original (the client lane told), `check.sh` and the verify green. The VM
  restarted once (worker 7 resumed).
