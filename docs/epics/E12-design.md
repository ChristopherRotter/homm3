# E12 design notes: increment 1 (the class rule, the Sign and the Sanctuary), increment 2 (the quests)

Increment 1's note is §1 to §17 (Parts A to D); increment 2's is §18 to §35 (Part E). The code cites each as "increment N's design note
§M" (E12's increments; E08's notes are in `E08-log.md`, E10's in `E10-design.md`).

Written by T5 (2026-12-07; E12 decisions 6, 10, 22 to 26, 29, 30). Inputs: the survey
`docs/rules/surveys/E12-objects.md` ("survey §N" below: §3 the Sign, the Sanctuary and every
class; §5.3 the lifted reach), E12 decisions 10 to 35, ADR-0015 point 4, ADR-0016 point 4,
ADR-0029's consequences. Drafts (applied by T6, 2026-12-07, then deleted): `docs/lanes/adventure/adr-drafts/` `0015-e12-increment-1.md`
(point 4: the class rule at the import), `0016-e12-increment-1.md` (point 4: two kinds, the
passage, scenery as data) and `0029-e12-increment-1.md` (the generated maps' Sanctuaries).
Re-read for the note (`scripts/exe.py`, SoD's `Heroes3.exe`): `object_classes_decoration`
0x63A854 (95 classes, 114 to 161 and 165 to 211); `object_classes_not_entered` 0x63AA58 and
`object_classes_from_above` 0x63AB00 (neither holds 80 nor 91); `pathfinder_expand`'s two sites
0x4B263F and 0x4B2842 (the hero record's +0x10, +0xC = 80 and +0x22 against the searching hero's
+0x22, at 0x4B28D2 to 0x4B28E8).

**The checkpoint's answers** (ADV-Q71, the user, 2026-12-07; E12 decisions 36 to 40): the note and
the drafts as written with §15's re-cut (36); a loaded game's human flags by a host-only
`SystemCommand::TakeOver`, T9b (37, §12 (a)); the scenery data written by hand and checked against
the executable (38, §8); the passage's refusal with no error of its own, since the original shows
only the plain arrow and a client reads the same from the route query (39, §4).

## Part A — the Sign and the Sanctuary

### 1. The Sign (ADV-OBJ-009; class 91)

- **The type** `base:sign` of the kind `Message { leaves: false }` (the Ocean Bottle's, built by
  E08 T72; its comment already names the Sign): **entered**, **not visitable from above** (the
  executable's two lists; VCMI and the wiki agree, survey §3.4), no owner, no mark, no draw, no
  parameter. The import maps class 91 at subclass 0 (`by_subclass(&["base:sign"])`: every shipped
  Sign is subclass 0, the one `Objects.txt` lists; a subclass past 0 is one the class does not
  define, `ImportError::Subclass`). The map's text stays the map's (`Body::Sign(Text)`, parsed
  today, never imported): no rule reads it.
- **The visit** (every step onto its entrance, a `Revisit` too): `MessageRead { hero, object_type,
  anchor }` to the visitor's owner alone, then nothing: no tile, hero or team mark, never removed
  (the reading's case 67, 0x4A9FC0, read whole). A computer's visit in the original shows
  nothing and changes nothing; the engine tells its owner as a human's (an event only, no state:
  no quirk, survey §3.4, as the Bottle's message).
- **The text** is the client's, found by the object's type and anchor (ADR-0016 point 6): the
  map's, or for a Sign without one `sign_default_texts[x mod 25]` (0x696C74), x the entrance's
  column (the reading; VCMI and the wiki draw one at random: no rule, 4 shipped Signs, the client
  shows the original's). The map client's inbox gets the line.
- **One on water** (`Pandora's Box`, (134, 104), surface): entered from a boat as the other
  entered objects on water are (the Buoy's and the Mermaids' rows, `sail_entry`). Tested on that
  map's static layer; no new row.
- **Census:** 328 Signs on 66 shipped maps (132 RoE, 120 AB, 76 SoD; survey §3.3); the generator
  writes none.

### 2. The Sanctuary's visit (ADV-OBJ-010; class 80)

- **The kind** `Sanctuary` (new; tag 54, no parameter; adventure part v30): entered, not visitable
  from above, no owner, no mark, no limit of days, no price, no draw. Its own kind and not
  `Message` because a rule reads it beyond its visit (the passage, §3; ADR-0016 point 4: a rule
  with a rule id reads the kind). The type `base:sanctuary`; the import maps class 80 at subclass 0
  (one picture, two blocked tiles, the right one its entrance; 127 on 71 shipped maps, 18
  underground, at most 4 on one map; no placed hero starts on one).
- **The visit** (case 56, 0x4A9D68, read whole): every visit, a `Revisit` too, tells the visitor's
  owner `MessageRead` (the client shows ADVEVENT 114 by the type), nothing else. The effect is
  `Effect::Sanctuary` (its event the Bottle's), so that the computer's search can tell the
  entrance apart (§5); *agent's call: one effect per kind keeps `entrance_of` a plain match.*
- A hero ends its move on the entrance and stays there as on any entered object's (it may leave
  any way but up, ADV-OBJ-004).

### 3. The Sanctuary's passage: the rule (ADV-OBJ-011; decision 22)

**The rule.** A step of a hero toward a tile where **a hero of another owner** stands on a
**Sanctuary's entrance** (the object under the hero is of the kind `Sanctuary` and the tile is its
entrance) neither meets nor fights it: the tile is a **flight's pass** only, never a stop
(0x4B2842's branch: "a flight only, without bit 10"; E08-hero-movement §3.1 point 3). So:

- a walker or a water walker never enters it: the tile is as an object's blocked tile;
- a flyer passes over it on its way and never ends its move there;
- a hero in a boat lands on no hero anyway (`sail_entry`: a landing is onto a free coastal tile
  only, 0x4B2882's class 3), so nothing changes at sea;
- **the owner's own heroes meet it** as anywhere (the meeting, GAM-MET-001);
- **an ally's hero is not met** (the owner test: the reading, VCMI 1.7.5's
  `evaluateAccessibility`; the wiki names only enemies): GAM-TEM-003's meeting is refused there
  until batch MOB-1's row 6 says otherwise (decision 22: the team test then, a rule change before
  the increment's audit).

Nothing else reaches a hero standing on a Sanctuary: monsters stand still, a teleporter's exit is
no Sanctuary, Dimension Door and Town Portal land on free tiles only, a siege is a town's.
`hero_move_step`'s own test was not read (survey §3.2): the move follows the pathfinder's path,
and the engine's `MoveHero` checks the same rows as its reach.

**Amended at T10** (E12 decision 43, batch MOB-1 rows 6 and 7, 2026-12-08): the owner test stays
(row 6: an ally's hero is not met); **no flight passes over** such a hero (row 7: the original
offers a human's flyer no path over it; the user: refused for everyone). The tile is as an
object's blocked tile for every step of another owner's hero, a walker's, a water walker's and a
flyer's (`passage`'s `hero_entry`, the reach through it), and the computer's search goes past it
in no mode (`pass_through`'s leaf); the reading's modes 3 to 5 are a recorded deviation (D-46's
analog). §4 and §5 below describe T8's build before the amendment.

### 4. The passage in the engine: `MoveHero` and the reach

One predicate, `AdventureState::refuge(part, mover_owner, other)`: the other hero's owner is not
`mover_owner` and its tile is the entrance of an object of the kind `Sanctuary` (the occupancy's
object there, as `visit_at` reads it). It is asked only where a step meets another hero, which is
rare, so no hot loop pays for it.

- **A walker's step** (`check_step`): after the from-above test (a Sanctuary is not visitable from
  above, so a step down onto its entrance stays `FromAbove`) and before the town's siege test, a
  refuge refuses the step with `Blocked { step, error: StandError::Blocked }`: the original's row
  is a blocked tile's ("a flight only"). No new `AdventureCommandError` variant, so nothing moves
  on the wire (decision 39): the original gives no message either. Its mouse over such a hero
  (`adventure_mouse_move` 0x40E360, 0x40E924 to 0x40E989) asks the pathfinder and reads the tile's
  stop node, which 0x4B2842 never makes: the plain arrow, and a click moves nothing, as over any
  unreachable tile. A client reads the same from the engine's route query (F4's search in the
  mouse's mode holds 0x4B2842, §5) and the reach (the walking reach below): no route, no destination.
- **A flyer's or a water walker's step** (`passage`, the land branch's `if let Some(other) =
  hero`): a refuge answers `visit_entry(tile, fly, step, None)`: a flight passes (a pass node), a
  water walk is refused (`NoStop`), and a path ending there is `NoStop` (D-25's rule).
- **The walking reach** (`reach.rs`, `search_walking`): the tile of another owner's hero on a
  Sanctuary's entrance is no destination and no passage. Today `occupied` marks every other hero's
  tile a visit; it becomes three-valued (free, a visit, closed), the closed tiles set once per
  query beside `unmark_visitors` (cold, and only on a map whose part has a Sanctuary type in use:
  `map.any_sanctuary()`, the static map's flag, as `towns()` gates the visitors'); the loop's
  occupied branch then `continue`s on a closed tile. Measured with T8's first build
  (`reach-xl-144`, `random-play-duel-36`; `homm3-bench-regression`). *As built (T8a, agent's
  call): `Reach::search` unchanged; the walk meets the tile as any other hero's, a visit (a
  destination, never queued), and the query's callers clear it after the search
  (`Reach::without_refuges`, gated by the flag): any pass before the loop moved the loop's code
  +1.6 % (`TRAPS.md`).*
- **The layered reach** (a flyer, a water walker) and the boat's search go through `passage`: no
  change of their own.
- **The property** (`reach`'s: every reported path is one `MoveHero` accepts, every tile one step
  away reported): its random states gain a Sanctuary with another player's hero on its entrance
  and one of the mover's own.

### 5. The passage in the computer's search (`AI-STUB-23`'s Sanctuary half; decision 7)

The search (`h3-adventure`'s `search/`, the original's `pathfinder_expand`) keeps the two sites
as read (survey §3.2), `cross-lane` in the computer's module (`h3_game::computer`, the ai lane's
paths; decision 7's consent):

- **Every mode, 0x4B2842:** an occupant hero standing on a Sanctuary's entrance and owned by
  another owner than the searching hero's (`Search::owner`) is a **flight only, without a place**
  (`fly_only = true; node.marks &= !PLACE`), before the other entrance tests. The occupants are
  listed once per search (`Search::occupants`); each hero's entry learns there whether it stands
  on a Sanctuary's entrance (`Occupant::Hero { owner, refuge }`), so the spot's read adds no
  lookup; `spot_with` gives another owner's such hero `Class::Refuge(owner)`, tested before the
  other entrance tests so that the node stays a flight's whatever they say (T8 reads `expand`'s
  order once more).
- **Mode 3 only (`SearchMode::Threat`), 0x4B263F:** an **empty** Sanctuary's entrance (a hero there
  makes the tile class 34: the other site) is a flight only, without a place: the danger map rates
  no threat there. `entrance_of` maps `Effect::Sanctuary` to `Class::Sanctuary`; the test sits at
  the stub's comment in `expand`.
- **The step-off** (`computer/plan.rs`, `step_off`, 0x42E625..0x42E87D): a computer's hero on a
  Sanctuary's entrance does not step off it when it finds nothing (as on its own town's): the
  object beneath of the kind `Sanctuary`.
- **The computer's classes** (`computer/plan/reach.rs`, CPU-PLN-002's mapping): the kind
  `Sanctuary` is the original's class 80 (in `LISTED`, so the claims apply to it as the
  original's); the Sign stays past 36 and unlisted (`UNCLAIMED`, its test today). Its value is 0
  (`Class::Other`; E31 survey §2.1).
- `AI-STUB-23` keeps its Quest Guard half (`through.rs`' case 215, increment 2); its reason and
  `where` are narrowed. The ai lane is told (its inbox): the env's destinations on maps with
  Sanctuaries change (no encoding change), and the computer's sites.

### 6. What the mover and the others learn

- `MessageRead` (a Sign's, a Sanctuary's) is told to the visitor's owner alone, as the Bottle's
  (`docs/06-security.md`, the adventure map's events): the Sign's text is the map's, public with
  it; the Sanctuary's is fixed.
- The passage's refusal tells the mover nothing it does not see: the hero, its colour and the
  Sanctuary on an explored tile (ADV-FOG-006); the reach and the search read only the mover's
  explored tiles and the heroes it sees. On a tile the mover has not explored, a flight's pass
  reads nothing there (`hidden_passage`, `ADV-QUIRK-15`), as today.
- No event, no observation field, no command and no error variant is new: **the wire does not
  move** (`h3-protocol` untouched; the client lanes' tables name the two types).

## Part B — the import's class rule

### 7. The rule (ADV-OBJ-012; decisions 23 to 25; E18's O4; CT-60 amended)

Every object of a map imports as exactly one of:

1. **typed** (`codes::object_type`, as today; an undefined subclass `ImportError::Subclass`);
2. **a hero** (34, 70), **a boat** (8) or **the Grail** (36, the setup's since E09 T77b): out of
   the static layer (`import::in_static_layer`, unchanged);
3. **refused as today**: the hero placeholder (214, `Unsupported::HeroPlaceholder`, E20), the
   dwelling classes 18 and 19 (`ImportError::DwellingClass`, A-36);
4. **scenery**: a class the adventure part names scenery (§8): its footprint (blocked and visitable
   tiles both block), no type, never visited: today's untyped blocker, now by data;
5. **a listed blocker**: E12's own classes until their increments (§9): today's untyped blocker,
   named in the import's code under a stub;
6. **refused**: any other class, `ImportError::Class(index)` (new; "the object at this index is of
   a class this ruleset neither types nor knows as scenery"). It is the host's, before any player;
   no wire type carries `ImportError` (its `Display` only).

**CT-60 amended** (E18-extensions §2): an untyped class was kept as a blocker, not dropped; now it
is scenery, listed or refused. **CT-59** (the reader's unknown class read without a body) stays
E34's and E35's (the per-format body kinds): a map whose unknown class has a body is refused by the
reader's error or by this rule, whichever comes first. **Decision 25:** the (class, subclass) pairs
SoD's `Objects.txt` lacks are not refused now (E18's per-format object lists, E34, E35); only the
typed classes' undefined subclasses are, as today.

**Decision 23 is moot:** E09 T77b merged first (map import v34): the Obelisk (57) is typed
(`base:obelisk`, its visit E09 T80's) and the Grail (36) is the setup's Grail, out of the static
layer. No stub to E09 is made; the listed blockers are E12's five.

**The picture layer** (`h3_map::pictures`, E24 M8): no class leaves the static layer, so
`in_static_layer` and the pairing do not change; a refused map has no static layer to pair.

### 8. The scenery data (decision 24; adventure part v31)

- **The data:** a top-level key of the adventure file, `scenery = [[114, 161], [165, 211]]`: class
  ranges, inclusive, in `packs/base/adventure.toml`. Each enabled pack may add ranges (HotA's and
  WoG's editions differ, decision 24); the part keeps their union as a sorted set of `u32`
  classes, a class named twice (in one pack or two) a compile error. *Agent's calls: ranges (the
  original's table is two runs), not the rmg part's 232-mark string, whose length is SoD's class
  count; top-level, not `[params]`, which exactly one pack gives.*
- **Its source:** the executable's `object_classes_decoration` 0x63A854, the object settings'
  +0xC (`object_settings_init` 0x41B500), the table the rmg part's `object_decoration` already
  harvests (E14 T7c1). Written by hand in the file as every adventure value is (E08 decision 10:
  the harvester never writes `adventure.toml`) and **checked against the executable** by
  `h3-pack-adventure`'s `original_data` (the `--with-original-data` step): the base part's set
  equals the table's 95 classes, as its teleporters' and banks' class lists are checked. The hole
  (124) is flagged and typed: the typed test comes first, so it stays the Hole.
- **Not a rule's input:** only the import reads it (`AdventureRuleset::scenery(class)`); no
  object kind, visit or state does. ADR-0016 point 4's "the import ... is the only place that
  knows [class numbers]" is amended: the part's `scenery` is the one other place, data the import
  alone reads (the draft).
- **Hashing:** the set enters the part's hash after the parameters (adventure part v31); the
  replays' headers move with it.
- **The shipped maps** hold 38 of the 95: 37 untyped (278 559 objects) and the hole (survey
  §3.3). AB's and SoD's `Objects.txt` give templates for 38 of them too; the other 57 (114, 115,
  165 to 176 and others) have none there. The list follows the executable's flag, not the
  editor's file, so a map naming one of those imports as scenery, as the original loads it.

### 9. The listed blockers and the new stub

- `LISTED_BLOCKERS: [u32; 5] = [15, 27, 37, 83, 215]` in `h3_map::import` (the Cover of Darkness,
  the Eye and the Hut of the Magi: increment 3; the Seer's Hut and the Quest Guard: increment 2),
  each an untyped blocker as today. **`ADV-STUB-24`** (new; `where` the constant; epic E12): the
  list shrinks with each increment (decision 30) and the stub closes with increment 3.
- Exit criterion 1 of E12 then holds after increment 3 (the epic's line about 57 and 36 is struck
  by T6: they are typed or the setup's).

### 10. The census gates (shipped and generated maps)

- **`h3-map`'s `original_data`** (the `--with-original-data` step): all 160 shipped maps import
  (no `ImportError::Class`); a new count by kind of §7 (typed, scenery, heroes, boats, the Grail,
  listed, by class), **checked**: no object outside typed, scenery, the five listed and the
  out-of-layer classes; the Signs and Sanctuaries typed (328, 127).
- **`h3-map`'s tests:** a synthetic map with class 0, one with 232, one with each listed class
  and one with scenery; the class rule's six outcomes each tested; the reader's round trip of the
  Sign and the Sanctuary through the experiment writer.
- **The generated maps** (ADR-0029): the generator's object generators hold three untyped
  classes (57, 80, 83; survey §3.3), its obstacles are decorations. T9 runs the rmg lane's
  `census` example (`h3-pack-rmg`, `--per 20` in each format; it imports every map it writes) once
  with the rule built; any `ImportError::Class` is a finding for the rmg lane before the pull
  request, none expected.

## Part C — the lifted reach's lever (a)

### 11. The landing's points once a query (decision 29 (a); survey §5.3)

- `reach.rs`'s `Search::landed` computes the hero's day's land points (`day_points`, with the
  week's land points of its visit marks) at every landing the boat's search meets: 46 times a
  query, 3 850 Ir each; nothing it reads changes during a query (the hero's details, army and
  marks). It becomes a `core::cell::OnceCell<u32>` in `Search`, filled at the first landing:
  the same points, the same paths, no replay moves.
- **Measured** with the change's first build against `master` (`homm3-bench-regression`):
  `reach-sea-xl-144` expected about −7 % (−374 M Ir), `random-play-sea-36` about −1 %; the
  baselines re-set down in the same pull request. Lever (b), the layered step's common case
  inline, is increment 4's tuning task (decision 29).

## Part D — the rest, the versions and the cut

### 12. The client lane's point (4): a loaded game's human flags (a seam; asked at ADV-Q71)

The client lane (E27 M4 T6; CLT-Q160 (a), CLT-Q170 (a)) loads a hot-seat save with the names
present: fewer names leave saved humans to the computer, more take a computer's colour, a hot-seat
save loaded from Load Game single keeps only its current player human. E24 M5's play needs an
engine step that changes a loaded game's `human` flags. The save is the game's replay (setup and
commands), so the step must be a journaled command, not a rewritten setup: the daily reads of
`human` (the computer's gold factor GAM-DIF-002, the quarter resources, the handicap's) would
replay differently and the save's checkpoints fail.

- **Chosen (a)** (decision 37): a host-only `SystemCommand::TakeOver { player }`, the reverse of
  `HandOver` (GAM-END-008): a computer colour made human, its `human` flag set,
  `PlayerTakenOver { player }` told to every player; refused for a defeated player and for a
  human one; its turn, decisions and pieces untouched; the next day's reads follow the flag, as
  the hand-over's. `HandOver` already serves the other direction. Rule GAM-END-009; the next
  protocol version (`cross-lane`, the server lane told); a small task of its own in this increment (T9b,
  after T9), the client lanes told.
- (b) a setup step at the load (the replay's setup rewritten before its commands): refused above.
- (c) not now: E24 M5 plays a load with its saved flags until E27 M5 is refined.

### 13. Versions, rule ids, stubs, quirks, replays

| What | Change | Task |
|---|---|---|
| map import | v35: class 91 typed (`base:sign`) | T7 |
| map import | v36: class 80 typed (`base:sanctuary`) | T8 |
| map import | v37: the class rule (`ImportError::Class`, scenery by the part) | T9 |
| adventure part | v30: the kind `Sanctuary` (tag 54) | T8 |
| adventure part | v31: `scenery`, after the parameters | T9 |
| adventure, game state hash | none: no new state (a hero may stand on a Sanctuary; nothing is kept) | — |
| protocol | v124 with §12 (a): `SystemCommand::TakeOver`, `GameReject::Human`, `PlayerTakenOver` | T9b |
| replay format | v38: `system for <player> take-over` | T9b |
| env encoding | none: the destinations' masks move on maps with the two objects | — |

- **Rule ids** (`docs/rules/catalog/adventure.toml`): ADV-OBJ-009 (the Sign), -010 (the
  Sanctuary's visit), -011 (its passage), -012 (the class rule); GAM-END-009 (T9b). The
  computer's: CPU-PLN-002's class 80 and the search's sites under the existing `CPU-PTH-*` rows
  (the ai lane's catalog, `cross-lane`).
- **Stubs:** `ADV-STUB-24` new (§9); `AI-STUB-23` narrowed (§5).
- **Quirks:** none new (survey §3.4: the computer's empty visits change nothing; the default text
  by column is the client's). MOB-1-6 may change ADV-OBJ-011 to the team test.
- **Replays:** each version's change patches the adventure replays' headers (the part hash, the
  import version); a replay on a shipped map with a Sign or a Sanctuary keeps its commands (none
  could step there before) and its states; the bots' reports are regenerated where their games
  move (`homm3-rerecord-replays`). New replays: one walking hero visiting a Sign and a Sanctuary
  (T7, T8), one with a flyer passing over another player's hero on a Sanctuary and a walker
  refused (T8).

### 14. Security lines (`docs/06-security.md`, the adventure map; applied by T6)

- `MessageRead` for the Sign and the Sanctuary as for the Bottle: the visitor's owner alone.
- The Sanctuary's passage: a refusal and a reach that tell the mover nothing beyond what it sees
  on its explored tiles.
- The class rule (Untrusted files): an unknown class is refused at the import, by the host, before
  any player; scenery is data of the ruleset, never of the map.

### 15. The cut: shared and `cross-lane` work, the tasks, the inboxes

**Re-cut** (decision 36): the epic's T7 (both visits) and T8 (the passage)
become one task per object. A Sanctuary on the map without its passage would let `master` fight a
hero standing on one for the span between two pull requests (replays and bot reports recorded
meanwhile baking the wrong rule, and the computer planning attacks `MoveHero` would then refuse);
the Sign needs nothing of the passage. Decision 29 (a) joins the small Sign task.

| Round | Task | Content |
|---|---|---|
| 1 | **T6** | `shared/e12-t6`: the three drafts applied as accepted; the glossary (`docs/03-domain.md`: Sign, Sanctuary, scenery); `docs/06-security.md`'s lines (§14); the epic's exit criterion 1 line (§9) |
| 1 | **T7** | The Sign (§1; ADV-OBJ-009; map import v35) and the landing's points once a query (§11, measured, `reach-sea-xl-144` re-set down) |
| 2 | **T8** | The Sanctuary whole (§2 to §5; ADV-OBJ-010, -011; the kind, part v30; class 80, map import v36; `check_step`, `passage`, the walking reach, the search's two sites, the step-off and class 80 in the computer's mapping, `AI-STUB-23`'s half, `cross-lane`; the property; measured) |
| 3 | **T9** | The class rule (§7 to §10; ADV-OBJ-012; `scenery`, part v31, checked against 0x63A854; `ImportError::Class`; `ADV-STUB-24`; CT-60's line; the census gate; the rmg census once; map import v37) |
| 3 | **T9b** | §12 (a), decision 37: `SystemCommand::TakeOver` (GAM-END-009; the next protocol version, `cross-lane`) |
| 4 | **T10** | Batch MOB-1, rows 1 to 6 (decision 11): T10a the maps and recipes (after T8: row 6 needs the Sanctuary in the writer's maps), T10b the run on the capture harness (needs the PC), each row's outcome to its increment; row 6 into ADV-OBJ-011 |
| 5 | **T11** | The audit of §16; the ADRs and the security doc as built (`shared/`); the README's row; increment 1 to `E12-archive.md`; increment 2's cut |

**T8 cut in three** (the user, E12 decision 41): T8a the engine's rule (§2 to §4), T8b the
computer's search (§5), T8c class 80 typed with the replays, so that no map holds a Sanctuary
before its whole rule is in.

**`cross-lane`:** T8 in `h3_game::computer` (decision 7's consent) and the ai lane's catalog rows;
T9b in `h3-protocol` (the user's consent with decision 37). **The inboxes:** the ai lane (T8: the search's
sites, the step-off, class 80, the env's masks), the map-client lane (T7, T8: `MessageRead` for
91 and 80, the Sign's empty text by column, ADVEVENT 114), the rmg lane (T9: the class rule on
generated maps, ADR-0029's line), the client lanes and the server lane (T9b). The town
lane: nothing (57 and 36 are its own and typed).

### 16. Increment 1's exit criteria

1. The shipped maps' 328 Signs and 127 Sanctuaries import typed, entered, not from above; every
   visit tells the visitor's owner `MessageRead` and changes nothing else (ADV-OBJ-009, -010).
2. No hero of another owner meets a hero standing on a Sanctuary's entrance: `MoveHero` refuses
   the walker's step and a flight's end there, a flight passes over it; the reach reports no such
   destination; the computer's search in every mode, the threat run's empty entrance and the
   step-off as read; `AI-STUB-23`'s Sanctuary half lifted (ADV-OBJ-011); MOB-1-6's outcome in.
   *As built (decision 43, T10; audited by T11):* no flight passes over it either, for everyone;
   the computer's search makes such a hero a leaf in every mode (the reading's modes 3 to 5 a
   recorded deviation); MOB-1-6 kept the owner test.
3. Every object of a map is typed, scenery by the part's data (equal to 0x63A854's 95 classes,
   checked), a hero, a boat, the Grail, refused as before, one of the five listed blockers
   (`ADV-STUB-24`) or refused with `ImportError::Class`; the 160 shipped maps and the generated
   maps import; `original_data`'s census gate holds (ADV-OBJ-012).
4. `reach-sea-xl-144` re-set down by the landing's points (decision 29 (a)); every other workload
   inside its gate.
5. Batch MOB-1 run and scored (rows 1 to 6; row 7 since decision 42), each outcome placed (decision 11).
6. `SystemCommand::TakeOver` built (GAM-END-009; §12, decision 37).
7. The gates: rule ids with sources and tests, the replays and bot reports, coverage, the
   properties (the reach's with Sanctuaries), ADR-0015, -0016, -0029 and the security doc
   amended as built, the README's row.
   *As built (T11):* ADR-0016 and ADR-0017 (the take-over, §12) amended as built, ADR-0015 and
   -0029 already so (T6), the security doc and the glossary as built, the README's row 1/4.

### 17. Risks and open points

- **The walking reach's third state** sits in its hottest loop's rare branch: measured at T8's
  first build; if it costs, the closed tiles go out of `occupied` into a set the branch asks.
- **MOB-1-6** may turn the owner test into the team test: one predicate (`refuge`) and the search's
  owner comparison change, nothing else.
- **The rmg census** may find a generated class outside the rule (none expected: the generator's
  classes are typed, scenery, 83 listed): then a finding for the rmg lane before T9's pull request.
- **Scenery by data** puts class numbers in the part: if E34 or E35 need per-format scenery
  beyond a pack's ranges, the key grows a format field then (not now).

## Part E — increment 2: the quests (Seer's Hut 83, Quest Guard 215)

Written by T12 (2026-12-09; E12 decisions 6, 7, 10 to 14, 28, 45). Inputs: the survey §1 (the
reading §1.2, the census §1.3, VCMI and the wiki §1.4, the engine §1.5, the cut §1.6), §6.2 ("At
T10": batch MOB-1's rows 1 and 2), §4 #23 (the two loader crashes); E31's survey §3.5 (the Seer's
value, the quests' price) and its quirk candidates (a), (d), (g), §5.5 #54 and #60; the map-client
lane's note of 2026-12-08 (E24 M8 T3b: the quests' texts). Re-read for the note: the class tables
(`object_classes_not_entered` 0x63AA58 holds 215, not 83; `object_classes_from_above` 0x63AB00
holds 215, not 83). Drafts (applied by T13, 2026-12-09, then deleted): `docs/lanes/adventure/adr-drafts/` `0015-e12-increment-2.md` (point 4:
the import's quests), `0016-e12-increment-2.md` (points 1, 4, 6: the record, two kinds, the log)
and `0017-e12-increment-2.md` (points 6, 10, 11: the question, the take and the reward, the
battles' records). Rule ids `ADV-QST-001` to `-013` (survey §1.6).

**The checkpoint's answers** (ADV-Q73, the user, 2026-12-09; E12 decisions 45 to 50): T12 whole
(45); the note, the drafts and the cut as written (46); the import refuses the unshipped malformed
forms and keeps a quest whose identifier names nothing, which nothing meets (47, §24, §28); a
reward the hut cannot give is a `fix-optional` quirk, `ADV-QUIRK-81` (48, §22), its flag a task of
its own, T13b, as E12 T4c (49); T15 and T17 map the wire's new types in `h3-protocol` in their own
pull requests, `cross-lane` (50, §33).

### 18. The quest record (ADV-QST-001)

- **A quest belongs to its object.** Static, per object, `Holds::Quest(Box<QuestSetup>)` (the
  setup's contents, ADR-0016 point 1's static part): the **mission** (one of nine, §19), the
  **deadline** (`Option<u32>`, the last valid day counted from 1; none on every shipped map) and,
  for a Seer's Hut, the **reward** (§22) as a one-part `RewardRecord` or none. The map's three
  texts stay the map's (`h3_map::texts`, the client's and the session's; §25).
- **Dynamic, per quest object** (the adventure state, a chunked per-object table as ADR-0016
  point 1's; a new block `quests: Option<Arc<[QuestState]>>`, indexed by the quest's place among
  the static map's quest objects): **held** (`bool`: cleared at completion, for everyone; a
  guard's removal is the object's), **visited** (one bit per player: set at every visit of that
  player's hero, before the check; per player, not per team, as the original's colours), and the
  **defeat record** of a defeat mission (§23): a hero mission's colours (one bit per player), a
  monster mission's first colour (`Option<PlayerId>`). Adventure state hash v34.
- **Any player may complete it**; completion clears it for all. A Seer's Hut then stays (the
  empty message); a Quest Guard leaves the map (§21).

### 19. The nine checks (ADV-QST-002)

On the visiting hero at its visit only (vtable +8, §1.2's table), each a pure function of the
state, the hero's derived facts (ADR-0013 point 2: `h3-heroes`) and the record, shared by the
visit, the computer's search (§26) and the computer's value (§27):

| Mission | Passes when |
|---|---|
| 1 level | the hero's level ≥ the mission's |
| 2 primary skills | each of the four as shown (worn artifacts included; above 99 counted 99, ≤ 0 counted 0, Spell Power and Knowledge at least 1) ≥ the mission's |
| 3 defeat a hero | the hero's owner's bit in the quest's record |
| 4 defeat a monster | the quest's record is the hero's owner |
| 5 artifacts | each listed type worn or in the backpack (a part inside an assembled combination is neither: **D-95**, MOB-1-1, decision 13) |
| 6 creatures | each listed type's count in the hero's army (that exact type) ≥ the listed count, **and the take leaves a creature** (§20, A-68) |
| 7 resources | each of the owner's seven ≥ the mission's |
| 8 be a hero | the hero's type is the mission's (resolved, §24) |
| 9 be a player | the hero's owner is the mission's |

A defeat mission whose identifier was not found never passes (§24). A list of a mission holds no
duplicate (§28).

### 20. The takes (ADV-QST-003; A-68, decision 12)

At completion, before the reward, from the visiting hero:
- **artifacts** (5): per listed type, the first backpack place holding it (the rest shifted up),
  else the first body position holding it (`hero_take_artifact` 0x4E2DD0), through the hero
  model's `RemoveArtifact` (no new effect); the Spell Scroll and the war machines are never
  listed (§28);
- **creatures** (6): per listed type, slots 0 to 6 of that type cleared while the count left
  covers them, else the slot lowered by what is left (0x5707C0);
- **resources** (7): the seven from the owner's treasury (the outcome's losses, ADR-0017 point 10;
  the check holds them, so never below 0); **since T15a (decision 52, ADV-Q74) the question's
  price**, which the game checks before it opens and pays at its acceptance, before the take;
- the other six missions take nothing.

**A-68 (decision 12, `exploit-fix`):** VCMI's rule with `h3BugQuestTakesEntireArmy` off: a
creatures mission's check fails when its take would leave the hero without a creature, unless a
Seer's reward is creatures (which then joins the emptied army: no army dialog needed). A Quest
Guard has no reward, so it always needs one creature beyond the mission. The original's side (the
whole army taken, the armyless hero moving at the day's top land points and losing at once to any
attack, GENRLTXT 309: MOB-1-2) is the ledger's row, `ADV-QUIRK-77`, always fixed. The computer's
search and value read the same check (§26, §27): the fix holds for every player.

### 21. The visits (ADV-QST-004, -006, -007)

- **The kinds** (adventure part v32): **`SeerHut`** (tag 55; class 83, subclass 0): **entered**
  (83 is on neither class table), not from above, no owner; **`QuestGuard`** (tag 56; class 215,
  subclass 0): **visited from a neighbouring tile and from above** (on both tables, as the border
  guard's class 9), blocking until removed. Both: no price, no draw, no limit of days.
- **The visit's order** (`seer_hut_visit` 0x573670, `quest_guard_visit` 0x572B60), every visit, a
  `Revisit` of a hut too:
  1. **No quest** (none on the map, or completed): the hut sets the player's bit and tells the
     visitor's owner `QuestShown { .., shown: Empty }`; a guard with no quest on the map does
     nothing (a blocker for ever: kept as read, none shipped).
  2. **Deadline passed** (today's day above the deadline): the hut as 1, its quest kept (and in the
     log); the guard tells `Expired` and returns: **no bit, no removal**, the guard blocks for
     ever (the reading and the wiki; VCMI opens it: not followed, survey §1.4).
  3. **The text:** `Proposal` when the player's bit is clear, else `Progress` when the check fails;
     then the player's bit is set and the check runs: failing ends the visit.
  4. **Passing:** the question, an offer `OfferKind::Quest { reward }` (the Seer's reward, none for
     a guard) to the visitor's owner, answered as every offer (ADR-0017 point 6). A human's no
     leaves everything but the bit; a computer's answer is §27's. **T15a (decision 52):**
     `OfferKind::Quest { reward, price }`, a resources mission's amounts the price; such a visit
     tells nothing and sets no bit, and the game, once it knows whether the treasury pays, asks
     the adventure for steps 3's text and bit (`quest_priced`: unpaid, the question does not open
     and no refusal is told, as a failing check's).
  5. **Accepted:** `QuestCompleted` to the visitor's owner (the completion text, §25), the take
     (§20), then the hut's reward (§22) or the guard's removal (`ObjectRemoved` to those who see
     its tiles, its tiles freed in the occupancy layer, the hero staying where it stood: the border
     guard's `Pass`), then the quest's `held` cleared.
  So a first visit that already meets the mission tells the proposal, then asks.
- **The deadline (ADV-QST-006):** the absolute day from 1 ((month × 4 + week − 5) × 7 + day), the
  calendar's day number; valid through the stored day. Nothing happens at a turn's start: no
  event, no removal, no log change.
- **The guard's passage (ADV-QST-007, the engine's half):** a blocking object visited from beside
  or above, as the border guard without its key: the walking reach and `MoveHero` end a route at
  its visit; its completion opens it for everyone (a `be a player` guard opened by red is open to
  blue). No per-hero or per-player passage.

### 22. The Seer's reward (ADV-QST-005)

A one-part `RewardRecord` given by `AdventureState::give_record` (ADV-RWD-001; its hero half
`h3_heroes::grant`, HER-CHG-003), whose limits are `grant_rewards`' part by part (survey §1.2's
table: D-37, D-38): experience × Learning; spell points, the total held to 999; morale and luck
until the end of the next battle (HER-ADV-008); a resource; a primary skill unclamped
(`ADV-QUIRK-13`'s wrap); a secondary skill learned below eight known or raised to the level, else
nothing (no class or ban test); an artifact unless the backpack holds 64; a spell with a Spell
Book, level ≤ Wisdom + 2, not known; creatures by `add_stack` (ADV-ARM-007), without room the army
dialog (GAM-DEC-004; the computer's `ai_join_without_room` as the other records'); nothing (2
shipped huts). **The take comes first:** a reward that cannot be given is lost with the price
paid (5 of the 6 shipped spell rewards need Advanced or Expert Wisdom). **`ADV-QUIRK-81`,
`fix-optional`** (decision 48; flag `quirk.adventure.seer_reward_lost`, on in `faithful`): off
(`strict-fixed`), a hut whose reward its record would give nothing of (a spell the hero cannot
learn, a secondary skill it cannot learn or raise, an artifact with 64 in the backpack) asks no
question: the visit ends after its text as a failing check's, the quest kept; a reward of nothing,
or one partly given (spell points held to 999, experience past the last level, creatures through
the army dialog), is no such reward. The computer's answer follows (it values such a reward 0).

### 23. The defeat records (ADV-QST-008; A-69, decision 14)

Kept by the adventure at the battles' and the monsters' ends, in every battle (A-69 fixed: a
battle with no human side records as any other, HotA 1.8.1 and VCMI; `ADV-QUIRK-78`
`exploit-fix`, the original's side its row):
- **A hero mission** (by the target's **type**, §24): after a battle between sides with heroes
  or a town's garrison, a defender's win or a draw sets the defender's owner's bit in every
  quest whose type is the attacking hero's; an attacker's win or a draw sets the attacker's
  owner's bit for the defending hero's type (`adventure_battle_quest_hooks` 0x4AE45A). A
  retreated, surrendered or dismissed hero stays the target: every colour that beats its type
  later may complete. Neutral sides record nothing. Built at `h3-game`'s `end_battle` (the
  result, the owners and the heroes' types at hand), *agent's call*.
- **A monster mission** (by the target's object, §24): the first player whose hero beat it (its
  battle won **or drawn**: the original records the battle's tile for the attacker's owner on a
  draw too), let it flee (a declined pursuit) or took it into its army (a join, free or for gold).
  The sites are E10's `Moments::monster` (GAM-VIC-011: won, let go, joined) plus a draw's removal
  at `end_unowned_battle`, which goal 7 leaves out; *agent's call*: matched by the object, not the
  original's tile (no other monster can stand there while it does; a creature month's newcomer is
  another object). A monster beaten by another player makes the quest that player's alone; one
  gone before any record (none shipped) leaves it impossible for all.

### 24. The identifiers (ADV-QST-009)

Resolved at the build, after the heroes and the random monsters are drawn (`new_game_heroes`
0x4C0054 to 0x4C0078; E10's design note §23 for the conditions): a hero mission's identifier
names a placed hero (the import: its index among the setup's heroes, as E10's goal 5) and keeps
**its type** (a random hero's drawn type); a monster mission's names a wandering monster (its
object index, a random monster drawn in place, as goal 7's). **Not found:** the original keeps the
quest and nothing ever meets it; so does the engine (decision 47: the record's target is none, the
check never passes, the quest stays held and in the logs). Missions 8 and 9 name a hero type and a
player directly (a player past the map's players refused, a type not the ruleset's refused).

### 25. The texts and the events

- **Events** (to the visitor's owner alone, `Viewers::NONE.with(owner)`): `QuestShown { hero,
  object_type, anchor, shown, quest }` (`shown`: `Empty`, `Proposal`, `Progress`, `Expired`;
  `quest`: the quest's facts, §29, told with its first text so that a client without the map's
  file can compose the original's default text; **T15a:** no `quest` field, `AdventureEventKind`
  being `Copy`: the facts reach the client by the log, §29, in the observation after the visit
  that set the bit), `QuestCompleted { hero, object_type, anchor }`,
  then the take's and the reward's own events (artifacts removed, `CreaturesJoined`, the
  treasury's) and the guard's `ObjectRemoved`.
- **The texts are the client's** (ADR-0016 point 6; MCL-Q62 (a)): the map's proposal, progress and
  completion texts, the guard's expired text, the hut's empty message (one of three by
  `crt_rand`, a client's draw, no rule), RoE's text variant (`crt_rand() % 3` at the load: the
  client's) and the default texts composed from the mission and the reward (`sub_573F10`, not
  read: the map-client lane's reading). The session tells a quest's map texts with these events
  and the question as the other map texts (`h3_protocol::session::game::texts`, a `TextKind` of
  their own; `E24-design-m8.md` §8.12): **the map-client lane's**, its inbox told (decision 28).
- **The Seer's name** (one of 48 by `crt_rand` at the load, `seer_name_draw` 0x574A1D) is the
  client's; the engine keeps no name, so a 49th hut loads (the original divides by zero:
  `ADV-QUIRK-79`, `exploit-fix`, E31 §5.5 #54).

### 26. The computer's search: the guard's case (`AI-STUB-23` lifted; decision 7, `cross-lane`)

`Search::pass_through`'s Quest Guard (`pathfinder_quest_guard_case` 0x56ABD3), as read, in the
computer's modes from 4 only (the human's mouse, mode 0, and modes 1 to 3 stop at it as at any
blocking object): no quest, or the deadline passed, stops the path; a guard **the searching
hero's player has not visited** lets it on with no check and no cost (E31 quirk candidate (d):
ported as read, the computer's own rule under E31 decision 2; the visit then stops it, the walk
replans); a visited one lets it on when the quest's check (§19) passes for the hero, its price
(§27) added to the node's key, the path going on through the guard's tile. Measured on `computer-turns-towns-36` (`search.rs`, the adventure lane's trap).

### 27. The computer's values and answers (`AI-STUB-20`'s Seer's Hut lifted; decision 7)

- **The quests' price** (vtable +4, E31 §3.5): artifacts the sum of `ai_artifact_value_to_player`
  (CPU-ART-011's, ported); creatures `ai_quest_creatures_price` 0x570480 (Σ AI value × count, the
  player unused); resources `ai_weighted_cost` (CPU-ARM-005's); the other six 0.
- **The Seer's value** (`ai_seer_hut_value` 0x5735A0, `Class::of`'s class 83): unvisited by the
  player, its reward's value (`seer_reward_value` 0x573A70) and at least 20; visited, the reward's
  value less the quest's price if the hero passes the check before the deadline, else 0. The
  reward's value by kind as E31 §3.5's list; **the luck case** (E31 quirk candidate (a): its value
  dropped, the resource case reading the record's unwritten bytes, which depend on the objects
  loaded before) is valued as luck (`ai_luck_gain_value`), *agent's call*: the original's value is
  load-order garbage no engine can reproduce; no shipped luck reward; a recorded deviation in the
  ai lane's catalog row.
- **The visit's answers:** at a hut the computer completes when the reward's value less the
  quest's price is above 0 (`seer_hut_ai_accept` 0x5738FF: never for a hut with no reward); at a
  guard always (0x572D2A).
- `AI-STUB-20` keeps the Hut of the Magi (increment 3); the Obelisk's half is E09's.

### 28. The import (ADV-QST-010, -012, -013; map import v38)

- **The forms** (survey §1.2): RoE's hut an artifact byte (none: no quest) as an artifacts mission
  without deadline or texts; AB and SoD the type byte and the type's body; the guard's one form
  (AB and SoD). The reward's body is read by its kind **with or without a quest** (the parser
  today skips one byte after a hut without a quest: equal on the shipped maps, wrong for any other
  kind; fixed, the reward then dropped: no quest, nothing given).
- **Classes 83 and 215 typed** (`base:seer_hut`, `base:quest_guard`, subclass 0 each; *E12 T19:* the hut at subclasses 0 to 2, its three looks in `Objects.txt`; the
  census's 265 huts on 66 maps, 114 guards on 31), and they leave `ADV-STUB-24`'s listed
  blockers (15, 27 and 37 stay, increment 3's).
- **Quest artifacts banned** from the random draws at the import (every version, 0x570071,
  0x5746DF): each mission's artifact joins `banned_artifacts`; reward artifacts do not.
- **Refused** (`ImportError::Quest`, decision 47): a list with a duplicate; a value
  past the original's signed reads (a level or an amount above `i32::MAX`, a primary skill above
  127: the original reads them negative, so always met); the Spell Scroll or a war machine in an
  artifacts mission (the take refuses the Scroll; every hero wears the Catapult); an artifact,
  creature or hero type not the ruleset's; a player past the map's players. None shipped (§1.3).
  An identifier not found is kept (§24).
- **The creature quest's counts** are read pair by pair (the parser's `Stack`), so E31's #60 (the
  counts indexed without a length test, 0x5704C0) cannot arise: `ADV-QUIRK-80`, `exploit-fix`,
  for the ledger.
- **The generated Seer** (ADV-QST-013; `h3_map::generated` `Body::Seer`): the generator's one
  placed treasure artifact as an artifacts mission, no deadline, the reward experience, gold
  (5 000 to 20 000) or a creature stack; written by the writer and read back by the same import,
  so the rmg census (ADR-0029) types them; ADR-0029's consequence as built at the audit.
- **The writer** writes both kinds with every mission and reward (the test maps, the goldens).

### 29. The quest log and the views (ADV-QST-011)

- **The log** (`GameObservation`'s, per viewer): the quest objects whose quest is held and whose
  bit the viewer's player has set, the huts first then the guards, in the static map's order,
  each by type and anchor with its **quest facts**: the mission (a hero mission's target by type,
  a monster's by its creature and anchor), the deadline, a hut's reward. An expired quest stays
  (no deadline test); a completed one leaves (the original's `quest_log_open` 0x52E430: a player
  sees a quest it visited leave when another completes it; kept). The facts were told with the
  first visit's proposal (§25), so the log tells nothing new; the visited bits, the defeat records
  and other players' visits are never in a view.
- **The objects' views:** a hut and a guard show their type (a guard while it stands); nothing of
  the quest. The original's right-click hints were not read: the map-client lane's.
- **The computer** reads the state as the original does (E31: an unvisited hut's reward, its
  hidden read §2.1, the guard's price only once visited).

### 30. What a battle, a monster and a hand-over change

- `h3-game`'s `end_battle` gains the hero records (§23); the monsters' sites gain the draw's.
- A hero that leaves the game (a tavern return, a defeat) leaves no quest: a hero mission names a
  type; the visited bits and records stay with the player.
- A hand-over or a take-over (GAM-END-008, -009) changes no quest: the bits are the colour's.

### 31. Versions, rule ids, stubs, quirks, replays

| What | Change | Task |
|---|---|---|
| core ruleset hash | the registry's 86th position, `quirk.adventure.seer_reward_lost` (`QuirkFlag(85)`): `faithful` re-hashed (an off flag sets no bit: `strict-fixed`'s hash stays, found at T13b), the version v55 kept (no encoding change, as T4c) | T13b |
| adventure part | v32: the kinds `SeerHut` (tag 55), `QuestGuard` (tag 56) | T14 |
| adventure state hash | v34: the quests' block (held, visited, records) | T14 |
| map import | v38: 83 and 215 typed, the bodies, the bans, the refusals | T19 |
| protocol | the server lane's next: `OfferKind::Quest`, `QuestShown`, `QuestCompleted` (T15); the log (T17) | T15, T17 |
| game state hash, replay format, env encoding | none: the answers are the offers'; the records are the adventure's | — |

- **Rule ids** (`docs/rules/catalog/adventure.toml`): ADV-QST-001 to -013 as §18 to §28; the
  computer's under the ai lane's `CPU-*` rows (`cross-lane`): the guard's case, the price, the
  Seer's value and answer.
- **Stubs:** `AI-STUB-20` narrowed to the Hut of the Magi (§27), `AI-STUB-23` lifted (§26),
  `ADV-STUB-24` narrowed to 15, 27, 37 (§28). No new stub.
- **Quirks** (`docs/rules/quirks-adventure.md`, next 77): `ADV-QUIRK-77` A-68 (§20),
  `ADV-QUIRK-78` A-69 (§23), `ADV-QUIRK-79` the 49th hut (§25), `ADV-QUIRK-80` the creature
  counts' length (§28), each `exploit-fix`, always on; `ADV-QUIRK-81` the reward lost
  (§22, `fix-optional`, decision 48: the flag by T13b, the rule by T15). D-95 is the original's
  rule, no quirk.
- **Replays:** T13b's re-hash patches every lane's goldens' `ruleset_hash` (a strict game that
  meets a quest none yet: no hut is typed before T19) and the bots' records' `engine.core`; the
  part and the import versions patch the goldens' headers; a shipped map's
  replay with a hut or a guard on a hero's path moves only if a hero stepped toward one (none
  could enter before: blockers); the bots' reports move with the computer's values (T18, T19). New:
  the writer's map `e12-quests-36` (every mission and reward kind, a guard on the only road) and
  its goldens: a hut's quest proposed, refused, completed; a guard passed; a defeat record by a
  monster battle (T19).

### 32. Security lines (`docs/06-security.md`, the adventure map; applied by T13)

- A quest's facts and texts reach a player only with its hero's visit (`QuestShown`, the
  question) and in its own log after that; another player's visits, the visited bits and the
  defeat records are in no view.
- The question, the take and the reward are the visitor's owner's (the take's resources its
  treasury's); a guard's removal is told to those who see its tiles.
- The import refuses the malformed forms by the host before any player (Untrusted files); an
  unknown identifier is kept as a quest nothing meets (decision 47).

### 33. The cut: shared and `cross-lane` work, the tasks, the inboxes

**Hazard** (as increment 1's §15): classes 83 and 215 are typed at the import **last**, once the
visits, the records and the computer are in, so no map holds a playable quest object before its
whole rule, nor a guard the computer's search would plan through as a blocker.

| Round | Task | Content |
|---|---|---|
| 1 | **T13** | `shared/e12-t13`: the three drafts applied; the glossary (Seer's Hut, Quest Guard, quest, mission, quest log); `docs/06-security.md`'s lines (§32) |
| 1 | **T13b** | `shared/e12-t13b`, `cross-lane` (decision 49, as T4c): `quirk.adventure.seer_reward_lost` at `QuirkFlag(85)`, on in `faithful`, off in `strict-fixed`; the profiles; the core re-hash; every lane's goldens' `ruleset_hash`, the bots' records, the server's record pin; `ADV-QUIRK-81`'s ledger row |
| 1 | **T14** | The model: the kinds (part v32), `Holds::Quest` and the setup's checks, the quests' state (state hash v34), the identifiers resolved at the build (§24), the nine checks (§19) with A-68's creature test; ADV-QST-001, -002, -009 |
| 2 | **T15** | The visits (§21, §22, §25): the order, the texts as events, the question (`OfferKind::Quest`), the takes (§20), the reward and `ADV-QUIRK-81`'s off side, the deadline, the guard's removal and passage; `ADV-QUIRK-77`; ADV-QST-003 to -007; the protocol's mapping (`cross-lane`, decision 50) |
| 2 | **T16** | The defeat records (§23): `end_battle`'s hero bits, the monsters' sites and the draw; `ADV-QUIRK-78`; ADV-QST-008 |
| 3 | **T17** | The log and the views (§29) in `GameObservation`, the protocol's mapping (`cross-lane`), the property that no view tells another player's quest facts |
| 3 | **T18** | The computer (§26, §27; `cross-lane`, decision 7): the guard's case, the price, the Seer's value and answer, `AI-STUB-20`'s hut and `AI-STUB-23` lifted, measured |
| 4 | **T19** | The import (§28): 83 and 215 typed (map import v38), the bodies, the bans, the refusals, the reward's body without a quest, `ADV-QUIRK-79`, `-80`, ADV-QST-010, -012, -013; the census (265 and 114), the rmg census, `ADV-STUB-24` narrowed; the writer's quests, the map `e12-quests-36` and its goldens; the bots' reports |
| 5 | **T20** | The audit of §34; the ADRs and the security doc as built (`shared/`), ADR-0029's line; the README's row; increment 2 to `E12-archive.md`; increment 3's design note queued |

**`cross-lane`:** T13b (every lane's goldens and the bots' records re-hashed, decision 49); T15
and T17 in `h3-protocol` (the server lane's crate: a new `OfferKind`, `EventKind` variant or
`GameObservation` field breaks its build until mapped, the global HANDOFF's trap; decision 50); T18 in `h3_game::computer` and the ai lane's catalog (decision 7's
consent); T19's bots' reports. **The inboxes:** the map-client lane (T15, T17: the quest's texts
as a `TextKind`, the question's reward, the log; the hints and the default texts to read), the
ai lane (T18), the server lane (T15, T17: the mapping), the rmg lane (T19: the generated Seers
typed).

### 34. Increment 2's exit criteria

1. The shipped maps' 265 Seer's Huts and 114 Quest Guards import typed (the 3 RoE huts without a
   quest included), the generated maps' Seers too; the malformed forms refused as decided; the
   quest artifacts banned from the random draws (ADV-QST-010, -012, -013).
2. Each of the nine missions checked and taken as §19, §20 (D-95 as the original; A-68 fixed),
   the reward as §22, the deadline as §21, each visit's order and texts as §21, §25
   (ADV-QST-001 to -007).
3. The defeat records in every battle and at the monsters' ends (A-69 fixed; ADV-QST-008); the
   identifiers resolved at the build (ADV-QST-009).
4. The log in each player's view and nothing of another player's quests (ADV-QST-011; the
   security lines).
5. `AI-STUB-20`'s Seer's Hut and `AI-STUB-23` lifted; the search's guard case measured.
6. The gates: rule ids with sources and tests, the quirk rows, the replays and bots' reports,
   coverage, a property over random visits (a quest completed once, by one player; a guard
   removed once; a refused take changes nothing), ADR-0015, -0016, -0017, -0029 and the security
   doc as built, the README's row.

### 35. Risks and open points

- **The default texts** (`sub_573F10`) and the log's items were not read: the view carries every
  fact they can be built from (§29); the map-client lane reads them.
- **The computer's quirk (d)** (an unvisited guard passed with no check) may make the computer
  walk to guards it cannot pass: the walk replans after the visit, as read; E31's sweep measures
  it after T19.
- **A battle's hero records** sit in `end_battle`, which several lanes extend (the town lane's
  siege, E10's moments): one call after the outcome is applied, before the heroes leave.
- **The visited bits per player** follow the original's colours: an ally's visit is its own (the
  original's log); nothing shared by team.
