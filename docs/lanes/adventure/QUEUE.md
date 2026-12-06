# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) is refined: T3 to T11 in the epic file, T3 and T4a done (2026-12-06), T4b and T5 below; T6 to T11 are written here at T5's checkpoint. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T4b — WOG-Q5 (2), the five SoD adventure bugs ERA fixes** (increment 1; E12 decision 30;
cut from T4 by the user, 2026-12-06: T4a, the other rows, done). **Scope:** each checked in the
engine; a flag on in `faithful` (off in `strict-fixed`; E35's increment 3 adds the two ERA
profiles' columns, both off) where the engine keeps SoD's behaviour and should, else a ledger row
(`ADV-QUIRK`, next 75); an ambiguous class the user's. **ERA's facts** (its `CHANGELOG.md`,
`game bug fixes extended.dll`, read 2026-12-06 for facts only, E35 decision 7; no need to stage
it again): (a) 2.200: maximum movement points left stale in many places, several faults in the
path length's computation, and one wrong construction of the hero's route; (b) 2.200: the
Stables' effect wearing off now counted in the days of travel (HotA 1.5.0's changelog: the
Stables' and the Watering Place's); (c) 2.172: a bug in registering players' University visits
(later releases fix the visited University's right-click hint); (d) 2.205: Pikemen appearing in
Refugee Camps (HotA's changelog: Pikemen wrongly in Refugee Camps; neither names the cause); (e)
2.184: Uland wrongly with Advanced Wisdom. **What T4a saw:** (a) and (b) are the original's
route and its days (the engine's `legal_moves` answer today's reach; the route is ADV-MOV-012,
ADV-QUIRK-71; a stale maximum may also reach a new day's points, to read); (c) the visit's mark
and its view (ADV-VIS-006, ADV-TCH-007); (d) to read: `random_creature_by_level` 0x4C92C0,
`setup_map_objects` and `new_day_week_events` case 78, the hire dialog's write-back, a generated
map's camps (ADV-RFG-001; the engine draws uniformly, so a fix is likely already the engine's);
(e) data: the base pack's Uland has Wisdom 2 (Advanced) and Ballistics 1, so the engine keeps
SoD's (a `content` flag's `fixes` override if the user wants one). **Inputs:**
`QUEUE-ARCHIVE.md`, "Inbox notes placed by E12 T2" (WOG-Q5, 2026-12-01); survey
`docs/rules/surveys/E35-wog.md` §4.3, §5.3; `docs/rules/quirks-adventure.md`. **Depends on:**
nothing. **Status:** ready (a flag is a `shared/` pull request, the core's quirk registry).

**E12 T5 — increment 1's design note and drafts, at the user's checkpoint** (ADV-Q71; decisions
6, 10, 22 to 25, 29). **Scope:** `E12-design.md` §1 onwards: the Sign's and the Sanctuary's kinds
(entered, not from above, a message event at each visit); the Sanctuary's passage (the owner test
meanwhile, MOB-1-6; `reach`, `MoveHero`, the computer's search in every mode; what the mover
learns); the import's class rule (each class typed, scenery by the decoration data harvested from
0x63A854 into the adventure part, a hero or a boat, the listed blockers 83, 215, 27, 37, 15 until
their increments and 57, 36 under a new stub to E09 increment 8, else an `ImportError`; CT-60
amended; `import::in_static_layer` with `h3_map::pictures`); decision 29 (a) in the passage task;
the versions (map import, adventure part); the security lines; increment 1's exit criteria and
rounds (T6 to T11 as sketched in the epic, re-cut if the note shows a better seam); the drafts
`docs/lanes/adventure/adr-drafts/0015-`, `0016-`, `0029-e12-increment-1.md`; the client lane's
point (4) (a loaded game's human flags, a seam) asked at the checkpoint. **Inputs:** survey §3,
§5.3; E12 decisions 10 to 30. **Depends on:** nothing (T3, T4 may come first). **Status:** ready.

## Inbox

- 2026-12-06 (`map-client-sub1`, E24 M6 T3b1, `map-client/e24-m6-t3b1`; **a question for the
  user, nothing to do yet**): **MCL-Q204**, every hero's Catapult. The original gives every hero
  the Catapult at position 16 (the type's artifacts or a map's customised ones alike: seven of the
  hero screen's recordings showed it where the engine's hero wears nothing); the engine gives none
  (the base pack's `catapult` is `pending: E08-E10`; a map's Catapult is kept). Recommended (a):
  the engine gives each new hero its Catapult (GAM-HER-001 amended, a state hash bump), as a
  `cross-lane` task of the sub-lane with the user's consent, before the hero screen's moves
  (T3c). Until then the screen's situations give it in the map.
