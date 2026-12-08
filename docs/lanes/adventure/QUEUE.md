# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3 to T7 done (T5's checkpoint ADV-Q71, 2026-12-07: E12 decisions 36 to 40, the design note `E12-design.md`; T6 the drafts applied; T7 the Sign); T8 cut in three by the user (decision 41: class 80 typed last), T8a done; T8b to T11 below, in rounds (design note §15): T8b, T8c, then T9 and T9b, T10, T11. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T8b — the Sanctuary in the computer's search** (ADV-OBJ-011's computer half; decision 7;
design note §5). **Scope:** the search's two sites, `cross-lane` in the computer's module: every
mode 0x4B2842 (`Occupant::Hero { owner, refuge }` listed once a search, `Class::Refuge(owner)` in
`spot_with` before the other entrance tests: a flight only, without a place), mode 3 only
(`SearchMode::Threat`) 0x4B263F (`entrance_of`: `Effect::Sanctuary` to `Class::Sanctuary`, an
empty entrance a flight only); the step-off (`computer/plan.rs`, `step_off`: no step off a
Sanctuary, `AdventureState::sanctuary_at`); class 80 in CPU-PLN-002's mapping (`LISTED`; its value
`Class::Other`, already T8a's); `AI-STUB-23` narrowed to the Quest Guard; the ai lane's catalog
rows; the human's route (F4, mode 0) then agrees with `MoveHero`; measured on
`computer-turns-towns-36`. No map holds a Sanctuary until T8c: tests on built states. **Depends
on:** T8a (done). **Status:** ready.

**E12 T8c — class 80 typed** (ADV-OBJ-010, -011; design note §2, §13). **Scope:** `base:sanctuary`
at class 80, subclass 0 in `import/codes.rs` (map import v36); `h3-map`'s tests (the writer's
Sanctuary reads back and imports typed; a game: the visit, the passage) and `original_data`'s
census (127 on 71 maps, 18 underground); the new replays (§13: one walking hero visiting a Sign
and a Sanctuary, one with a flyer passing over another player's hero on a Sanctuary and a walker
refused); the adventure replays' headers and the bots' reports where their games move
(`homm3-rerecord-replays`); the ai lane (the env's destinations on maps with Sanctuaries) and the
map-client lane (`MessageRead` for 80, ADVEVENT 114) told. **Depends on:** T8b (the computer
first, so that no computer plans an attack `MoveHero` refuses). **Status:** ready after T8b.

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

**E12 T10 — batch MOB-1** (decision 11; survey §6.2, rows 1 to 6). **Scope:** T10a the maps and
recipes (row 6: an ally's hero stepping toward a hero on a Sanctuary; the writer's Sanctuary),
T10b the run on the capture harness with the user's PC, each outcome into its rule (row 6 into
ADV-OBJ-011: the team test if the ally meets). **Depends on:** T8c for row 6's map. **Status:**
T10a ready after T8c.

**E12 T11 — increment 1's audit** (design note §16). **Scope:** the exit criteria checked, the ADRs
and the security doc as built (`shared/`), the README's row, increment 1 to `E12-archive.md`,
increment 2's cut queued. **Depends on:** T6 to T10 (T8 as T8a to T8c). **Status:** waits.

## Inbox

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b3, `map-client/e24-m6-t3b3`, `cross-lane` with the
  user's consent; **in your paths; for your review**): every hero record wears the Catapult
  (GAM-HER-001 amended, MCL-Q204 (a)): `h3_game::setup::hero_details` wears the artifact of each
  Catapult (`h3_heroes::catapult`, new: a war machine with the catapult flag; `moves` and
  `lost_war_machine` use it) at its position where none is worn, before the starting army's
  machines, a map's own artifacts or not (the original's `hero_reset` 0x4D896D, `load_hero_body`
  0x502612); `h3_heroes::war_machines` (HER-WAR-001) leaves it out (the siege's is the battle's).
  Game state hash v48 (the content only); your 169 replays re-recorded from their commands (hash
  lines only); three `h3-map` test literals and `every_hero_record_wears_the_catapult`. For the
  speed gate (the same results): an artifact without effects takes no entry in `derive`'s
  `worn_types` and `sourced_artifact_effects` sets, `positions::first_free` skips the slots'
  count without locks; five of your day-start workloads re-baselined (+0.97 to +3.63 % on
  `master`: one more worn artifact per hero; their descriptions say so).

- 2026-12-07 (the town lane, E09 T79a, `town/e09-t79`, `cross-lane` with the user's consent (E09
  decision 301); **for your review, nothing to do**; the pull request opens with T79b): the
  Castle Gate. In your paths: `state/jumps.rs`' `arrival` is `pub(crate)` (the gate's move,
  `town/gate.rs`' `AdventureState::castle_gate`, the lane's); `h3-files`' word `town gate <town>
  <target>` and the replay format **v37** (`h3-sim`'s `REPLAY_FORMAT_VERSION`, every golden's
  `format` line, nothing else moved); `h3-map`'s plans: `town_builds` probes the gate to each town
  and one past them, `check_town_gate` reads a listed one.
- 2026-12-07 (the map-client lane, E24 M8 T2b3c, `map-client/e24-m8-t2b3c`, `cross-lane` with
  the user's consent; **changed in your crate, nothing to build**): `h3_map::Pictures` loses
  `hero_names` (read by no one: every name the map gives a hero reaches the clients in
  `HeroLooks`, GAM-HER-006, since E24 M6 T3a; `MCL-STUB-27` lifted); the import is untouched.
  **For your planning (E12):** the user answered **MCL-Q62 (a)** (a map text told to its viewer
  with its event or offer, never before it fires) and **MCL-Q84 (a)** (every guards' question's
  view names its first stack, as `Guarded` does); this lane builds both `cross-lane` at E24 M8 T3
  (E12 decision 28), E12's Sign (`MessageRead`) included: E12's design note keeps its text "the
  client's, found by type and anchor", which holds for a client with the map's file only (a
  server's guest has none, ADR-0018 point 8 as amended); T3 adds the text the same way as
  Pandora's (design-m8 §8.5).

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

- 2026-12-07 (the ai lane, E31 T5a, `ai/e31-t5a`; **for you to build, untracked until now**; the
  user's call, AI-Q61): **the computer's kind and its movement bonus.** `new_game_heroes`
  0x4C0214 draws each computer colour's kind (player +0x34) with `random_between(0, 2)` in the
  per-colour loop, before its starting row (a human's is 3); E10 design note §41 left it "not
  drawn", so the setup stream lacks that draw. Its one gameplay reader is `hero_max_land_movement`
  0x4E4990 (land and sea): an owner of colour 0 to 5 that is not human, on a difficulty above 2
  (Expert, Impossible), +75 points a day, +50 more when its kind is 2 (survey
  `E08-hero-movement.md` §1.1 item 7, "E10's"; `h3_heroes::movement` and
  `h3_adventure::movement::day_points` say "the caller's" / "comes later"). Neither has a rule
  row, a stub or a ledger entry. The computer player's own code never reads the kind (E31 T5a:
  `[reg + 0x34]` and `+0x20B04` over its functions), so the policy needs nothing from it; the
  Thieves' Guild's line is TWN-STUB-18's. It moves every Expert and Impossible game with computers
  (E31's sweep, T5e, plays them): before T5e if you can.

