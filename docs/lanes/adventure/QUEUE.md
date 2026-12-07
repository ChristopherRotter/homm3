# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3 to T7 done (T5's checkpoint ADV-Q71, 2026-12-07: E12 decisions 36 to 40, the design note `E12-design.md`; T6 the drafts applied; T7 the Sign); T8 to T11 below, in rounds (design note §15): T8, then T9 and T9b, T10, T11. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T8 — the Sanctuary whole** (ADV-OBJ-010, -011; decisions 7, 22, 39; design note §2 to §6).
**Scope:** the kind `Sanctuary` (tag 54, adventure part v30), `Effect::Sanctuary` and its
`MessageRead`; `base:sanctuary`, class 80 typed (map import v36); `AdventureState::refuge`; the
refusal in `check_step` (`Blocked`) and `passage` (a flight's pass, `NoStop`); the walking reach's
closed tiles (measured at the first build); the computer's search (0x4B2842 every mode, 0x4B263F
in `Threat`), the step-off and class 80 in the computer's mapping, `AI-STUB-23` narrowed to the
Quest Guard (`cross-lane`, the ai lane told); the reach's property with Sanctuaries; new replays
(§13); the bots' reports. **Depends on:** nothing. **Status:** ready.

**E12 T9 — the import's class rule** (ADV-OBJ-012; decisions 23 to 25, 38, 40; design note §7 to
§10). **Scope:** `scenery = [[114, 161], [165, 211]]` in `packs/base/adventure.toml` (top-level
ranges, each pack's added; adventure part v31), checked against 0x63A854 by `h3-pack-adventure`'s
`original_data`; `AdventureRuleset::scenery`; the five listed blockers (`ADV-STUB-24`);
`ImportError::Class`; CT-60's line in E18's survey; `h3-map`'s `original_data` census gate and the
rule's tests; the rmg lane's `census` once (any refusal a finding for it); map import v37; the rmg
lane told. **Depends on:** T8 (80 typed first). **Status:** ready after T8.

**E12 T9b — `SystemCommand::TakeOver`** (GAM-END-009; decision 37; design note §12). **Scope:**
the host's command, the hand-over's reverse (a computer colour made human, `PlayerTakenOver` to
every player, refused for a defeated or human player), its tests and replay; `h3-protocol`'s
mapping (the next protocol version, `cross-lane`); the client, map-client and server lanes told.
**Depends on:** nothing. **Status:** ready.

**E12 T10 — batch MOB-1** (decision 11; survey §6.2, rows 1 to 6). **Scope:** T10a the maps and
recipes (row 6: an ally's hero stepping toward a hero on a Sanctuary; the writer's Sanctuary),
T10b the run on the capture harness with the user's PC, each outcome into its rule (row 6 into
ADV-OBJ-011: the team test if the ally meets). **Depends on:** T8 for row 6's map. **Status:**
T10a ready after T8.

**E12 T11 — increment 1's audit** (design note §16). **Scope:** the exit criteria checked, the ADRs
and the security doc as built (`shared/`), the README's row, increment 1 to `E12-archive.md`,
increment 2's cut queued. **Depends on:** T6 to T10. **Status:** waits.

## Inbox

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
