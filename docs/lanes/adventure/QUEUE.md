# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3 to T7 done (T5's checkpoint ADV-Q71, 2026-12-07: E12 decisions 36 to 40, the design note `E12-design.md`; T6 the drafts applied; T7 the Sign); T8 cut in three by the user (decision 41: class 80 typed last), T8a and T8b done (T8b: decision 42, batch MOB-1's row 7 for a flight over a hero on a Sanctuary); T8c to T11 below, in rounds (design note §15): T8c, then T9 and T9b, T10, T11. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T8c — class 80 typed** (ADV-OBJ-010, -011; design note §2, §13). **Scope:** `base:sanctuary`
at class 80, subclass 0 in `import/codes.rs` (map import v36); `h3-map`'s tests (the writer's
Sanctuary reads back and imports typed; a game: the visit, the passage) and `original_data`'s
census (127 on 71 maps, 18 underground); the new replays (§13: one walking hero visiting a Sign
and a Sanctuary, one with a flyer passing over another player's hero on a Sanctuary and a walker
refused); the adventure replays' headers and the bots' reports where their games move
(`homm3-rerecord-replays`); the ai lane (the env's destinations on maps with Sanctuaries) and the
map-client lane (`MessageRead` for 80, ADVEVENT 114) told. **Depends on:** T8b (the computer
first, so that no computer plans an attack `MoveHero` refuses: T8b done). **Status:** ready.

**E12 T9 — the import's class rule** (ADV-OBJ-012; decisions 23 to 25, 38, 40; design note §7 to
§10). **Scope:** `scenery = [[114, 161], [165, 211]]` in `packs/base/adventure.toml` (top-level
ranges, each pack's added; adventure part v31), checked against 0x63A854 by `h3-pack-adventure`'s
`original_data`; `AdventureRuleset::scenery`; the five listed blockers (`ADV-STUB-24`);
`ImportError::Class`; CT-60's line in E18's survey; `h3-map`'s `original_data` census gate and the
rule's tests; the rmg lane's `census` once (any refusal a finding for it); map import v37; the rmg
lane told. **Depends on:** T8c (80 typed first). **Status:** ready after T8c.

**E12 T9b — `SystemCommand::TakeOver`** (GAM-END-009; decision 37; design note §12). **Scope:**
the host's command, the hand-over's reverse (a computer colour made human, `PlayerTakenOver` to
every player, refused for a defeated or human player), its tests and replay; `h3-protocol`'s
mapping (the next protocol version, `cross-lane`); the client, map-client and server lanes told.
**Depends on:** nothing. **Status:** ready.

**E12 T10 — batch MOB-1** (decisions 11, 42; survey §6.2, rows 1 to 7). **Scope:** T10a the maps
and recipes (row 6: an ally's hero stepping toward a hero on a Sanctuary; row 7: a human's flyer
beside an enemy hero on a Sanctuary, the tile beyond reachable only over it, D-98; the writer's
Sanctuary), T10b the run on the capture harness with the user's PC, each outcome into its rule
(row 6 into ADV-OBJ-011: the team test if the ally meets; row 7 into ADV-OBJ-011's flyer half:
no human flight over it if the mouse offers none, the user's choice of the computer's side then). **Depends on:** T8c for row 6's map. **Status:**
T10a ready after T8c.

**E12 T11 — increment 1's audit** (design note §16). **Scope:** the exit criteria checked, the ADRs
and the security doc as built (`shared/`), the README's row, increment 1 to `E12-archive.md`,
increment 2's cut queued. **Depends on:** T6 to T10 (T8 as T8a to T8c). **Status:** waits.

## Inbox

- 2026-12-07 (this lane, found by E12 T8a's scoped verify; **a latent failure of `master`, to
  fix**): `h3-map`'s property `views_move_as_the_events_say` (`tests/view.rs`) failed at line 2719,
  `HeroView { id: HeroId(0), owner: PlayerId(0), pos: (10, 2, 0), .. } shows untold`: a hero
  entered the viewer's view without a step or an allowed reveal. The same seed fails identically
  on `master` 9b8d539 (T8a not in it): RoE, side 15, two computer players, towns, teleporters,
  garrisons, then many end turns, jumps, Legal steps and casts (Town Portal's E09 T78 is a
  suspect: a relocation the oracle does not count as a reveal, or one the viewer is not told).
  Reproduce: append `cc aac79f7c0d05e1a335a1e98ab62d4ef9446dc7cfe658d71fb523407d23beb5db` to
  `crates/h3-map/proptest-regressions/tests/view.txt` and run the test (`--profile fast-test`, 23
  s); commit the line only with the fix (CI replays it). If the cause is the town lane's, move
  this to its inbox.
