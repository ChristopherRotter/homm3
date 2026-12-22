# E12 design notes: increment 1 (the class rule, the Sign and the Sanctuary), increment 2 (the quests), increment 3 (the information objects and the four spells)

Increment 1's note is §1 to §17 (Parts A to D); increment 2's is §18 to §35 (Part E); increment 3's is from §36
(Part F). The code cites each as "increment N's design note §M" (E12's increments; E08's notes are in
`E08-log.md`, E10's in `E10-design.md`).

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

## Part F — increment 3: the information objects and the four spells

Written by T21 (2026-12-11; E12 decisions 7, 15 to 21). Inputs: the survey §2 (the reading
§2.2, the census §2.3, VCMI and the wiki §2.4, the engine §2.5, the cut §2.6) and §6.2 (batch
MOB-1's rows 3 to 5 and A-72 as played at T10, `experiments/results/E12-batch-MOB-1a.md` to
`-1e.md`); E31's survey §1.5 and §2.1 (the Eye value, the Hut's value); `Objects.txt` (15, 27, 37:
one row each, subclass 0). The three objects are §36 to §41, the four spells §42 to §48, the
shared sections §49 to §53. Rule ids `ADV-INF-*` (survey §2.6). The versions are `master`'s next
(adventure part v33 is E31 T5h's): §49's table settles them. Drafts (applied by T22, 2026-12-14,
then deleted): `docs/lanes/adventure/adr-drafts/` `0015-`, `0016-`, `0017-e12-increment-3.md`.

**The checkpoint's answers** (ADV-Q75, the user, 2026-12-11; E12 decisions 59 to 66): the Cover's
hide shared with the Necropolis' day, `cross-lane` in T25 (59, §39); one `TilesRevealed` per Hut
visit, the client touring the Eyes of its view (60, §38); the hero, town and garrison popups by
any own hero in reach, the monster query's one hero the original's selected hero (61, §44);
A-72 a harmless, not-reproduced row `ADV-QUIRK-85` (62, §46); the env casts all ten, the action
encoding v31 at T28 (63, the user, against the recommendation; §42); the town part's Visions
fields gone by one `cross-lane` task, T29 (64, §43); `HeroGlanced` replacing `HeroStackSeen`, the
team's army by slot folded into the quick view (65, §45); the import last (T27), the note, the
drafts and the cut otherwise as written (66). Not asked: Expert View Earth's ground, the
agent's call by the user's faithfulness principle (60, 61): T34 reads the six drawers first (§48).

### 36. The three kinds and the import (ADV-INF-012; adventure part v34, map import v40)

- **The kinds** (adventure part v34; tags 57 to 59 after the Quest Guard's 56): each **entered,
  not visitable from above** (15, 27 and 37 are on neither `object_classes_not_entered` 0x63AA58
  nor `object_classes_from_above` 0x63AB00; the setup refuses another form, as the Sanctuary's and
  the Seer's Hut's), no owner, no mark, no price, no draw, no limit of days:
  - **`EyeOfTheMagi`** (tag 57, no parameter): its own kind and not `Message`, because rules read
    it beyond its visit (the Hut's targets, §38; the computer's Eye value, §41; ADR-0016 point 4:
    a rule with a rule id reads the kind); its effect the Sign's, `Effect::Message(false)` (§37).
  - **`HutOfTheMagi { radius }`** (tag 58, the radius after it; the pack's 10, the reading's
    argument at 0x4A933B): `Effect::RevealEyes(radius)` (§38).
  - **`CoverOfDarkness { radius }`** (tag 59, the radius after it; the pack's 20, the argument at
    0x4A1570): `Effect::Hide(radius)` (§39). Not the town part's `cover` role (TWN-HBL-001, the
    Necropolis building's radius: its own data).
  - The types `base:eye_of_the_magi`, `base:hut_of_the_magi`, `base:cover_of_darkness` in
    `packs/base/adventure.toml` after the Quest Guard (the others keep their handles):
    `eye_of_the_magi = {}`, `hut_of_the_magi = { radius = 10 }`, `cover_of_darkness = { radius =
    20 }`. *Agent's call:* the radii are data (the observatory's `reveal_area`, ADR-0006 tier 1);
    the kinds named by their objects, as E12's other one-object kinds (`Sanctuary`, `SeerHut`).
- **The import** (`codes::object_type`): 15, 27 and 37 each `by_subclass` of its one type at
  subclass 0 (`AVXcovr0`, `AVXeyem0`, `AVXhutm0`; every shipped one is subclass 0, survey §2.3, so
  VCMI's link of a Hut to its subclass's Eyes changes nothing); a subclass past 0 refused
  (`ImportError::Subclass`; none shipped, no quirk). No body (the parser reads none).
- **`ADV-STUB-24` closes:** `LISTED_BLOCKERS` is empty and goes, with the class rule's outcome 5
  in `tests/import.rs`; `untyped` keeps the scenery and refuses the rest (ADV-OBJ-012's summary
  loses E12's listed classes). E12's exit criterion 1 holds (the line under the increments table).
- **The census** (`h3-map`'s `original_data`): 173 Eyes on 46 maps, 106 Huts on 44, 105 Covers
  on 50 typed (survey §2.3's table); none listed, nothing outside typed, scenery and the
  out-of-layer classes. **The generated maps:** the generator writes none of the three (survey
  §2.3; `h3_map::generated` has no body or class of them): *agent's call,* no rmg census run.
- **The writer** writes the three (no body) for the test maps.
- **Tests:** the kinds' parse, check (each other form refused) and hash (the radii); each class at
  subclass 0 typed, at 1 refused; the census's counts; the writer's round trip.

### 37. The Eye of the Magi's visit (ADV-INF-001; D-96, decision 15)

- **The rule** (`visit_object` 0x4A84F0's case 20, 0x4A8E8C): **entered** (27 is not on
  0x63AA58); D-96 went the reading's way (decision 15) and batch MOB-1's row 3 confirmed it at T10
  (`E12-batch-MOB-1c.md`: the hero ordered from (4, 22) onto the Eye at (8, 22), its marks 5,22 to
  8,22, ends on the Eye's tile, the box ADVEVENT 48); VCMI's `blockVisit` not followed, the wiki
  silent. A human's visit shows ADVEVENT 48; a computer's goes to the no-visit case 0x4AA7CE. No
  mark, no reveal, no tile word: the Eye is only the Hut's target (§38) and the computer's (§41).
- **The engine:** every visit, a `Revisit` too: `MessageRead { hero, object_type, anchor }` to the
  visitor's owner alone (the client shows ADVEVENT 48 by the type), nothing else (the Sign's, §1).
  The hero ends its move on it and stays there as on any entered object's (ADV-OBJ-004).
- *Agent's call:* a computer's visit is told as a human's (an event only, no state: no quirk), as
  the Sign's and the Bottle's.
- **Status** at its build: `verified` (the reading and MOB-1-3).
- **Tests:** a step onto an Eye ends there with the one event to its owner (an ally and an enemy
  see the steps only); nothing but the step changes the state; a `Revisit` tells it again; a
  route through an Eye ends at it.

### 38. The Hut of the Magi's visit (ADV-INF-002)

- **The rule** (case 29, 0x4A923A, read whole to 0x4A940B; VCMI and the wiki agree, survey §2.4):
  every visit, by either player kind: a human's message (ADVEVENT 61), the hero stopped
  (`adventure_hero_stop`), then for each level, column and row a tile of class 27 with the
  entrance bit: `reveal_disk(x, y, level, current player, 10, 0)` (0x4A933B: ADV-FOG-002's disk on
  the Eye's level, for the visitor's team, game +0x1F879), for a human the view centred on it,
  the minimap and a 2 000 ms wait; the view restored. **Every Eye of the map, both levels**, no
  link by subclass; no tile word, hero bit or team mark, so every visit repeats it.
- **The engine** (`AdventureState::visit`, `Effect::RevealEyes(radius)`; a new module
  `state/information.rs`): for each Eye still on the map (**`AdventureState::magi_eyes`**, new,
  public: the entrances of the objects of the kind `EyeOfTheMagi`, in the map's order; §41 reads
  it too), `fog::reveal` of the radius around it into the visitor's team's layer
  (`self.map.layer(player)`, as the observatory's); then **one** `TilesRevealed { object_type,
  count }` (the Hut's type) to the visitor's owner alone, `count` the tiles its team had not
  explored, 0 with no Eye or nothing new (the event still comes: the message's carrier, as an
  observatory's later visit). An ally learns the tiles through the server's reveal, as an
  observatory's. The move ends at the visit as at every entered object's.
- *Agent's call:* the Eyes found by a scan of the map's objects at the visit, no list kept (no
  state; a rare visit, 1 to 11 Eyes on a shipped Hut map); no rule places or removes an Eye.
- **One event per visit, the sum** (decision 60): the event and the wire unchanged. The client's
  tour (each Eye centred in the reading's loop order: level, column, row; the minimap; 2 000 ms)
  finds the Eyes in its view after the reveal: each Eye's tile is in its own disk, so every Eye is
  then explored for the visitor's team and its object in that viewer's observation (§40). The
  client's faithfulness does not rest on an event per Eye, so none is added (the user: "if the
  client's faithfulness relies on the event-per-eye approach, take it"); the map-client lane's
  inbox is told the tour at T24 (sort the Eyes of its view). Not chosen: one event per Eye
  naming it (a protocol change, the server lane's `cross-lane`).
- **The census's corners:** `Titans Winter`'s two Huts reveal nothing (no Eye); 12 Eyes lie on a
  level with no Hut (the Hut crosses levels).
- **Tests:** a two-level map with Eyes on both levels, one disk partly explored: the team's layer
  gains exactly the disks, `count` the new tiles; the visitor's ally reads the same layer, an
  enemy's is unchanged; a second visit tells 0; a Hut with no Eye tells 0; a computer's visit
  reveals alike.

### 39. The Cover of Darkness's visit (ADV-INF-003; TWN-COV-001's code)

- **The rule** (`visit_hide_area` 0x4A14B0, case 13 at 0x4A8CAC, read whole; VCMI's
  `changeFogOfWar` and the wiki's "non-allied players" agree, VCMI sparing what a player's own
  objects see, survey §2.4): every visit, by either player kind, no mark, no owner, no limit of
  days: a human's ADVEVENT 31 (and the network message); `hide_disk(x, y, level, current player,
  20)` at the visited tile (0x4A1570; `hide_disk` 0x49D3D0, E09 T62: every team but the
  visitor's loses the disk on that level, `reveal_disk`'s disk); then `reveal_owned` 0x4C7C50
  (0x4A157B: every player's heroes, towns, mines, Lighthouses, dwellings, garrisons and Shipyards
  re-reveal around themselves for their teams); the view redrawn. It is the Necropolis building's
  day (TWN-COV-001, `cover_of_darkness_hide` 0x4C7BA0) at a visit, one disk, kept for the
  visitor's team instead of the town owner's. `covered_view_redraw` 0x4CA5B0 and
  `covered_view_new_week` 0x4CA840 are the screen's cover between turns (E24), not this rule.
- **The engine reuses TWN-COV-001's code** (E09 T69b: `AdventureState::hide_covered`,
  `h3-adventure/src/town/cover.rs`; `h3_game::town::cover::covers`):
  1. The adventure's visit (`Effect::Hide(radius)`): `MessageRead { hero, object_type, anchor }`
     to the visitor's owner (ADVEVENT 31 by the type) and the outcome's new
     **`AdventureOutcome::cover: Option<(Pos, u8)>`** (the visited tile, the radius): the
     re-reveal needs every town's sight (`h3_towns::sight_radius`: 5, a Lookout Tower's 20),
     which the game composes, as for a capture (`AdventureOutcome::capture`).
  2. The game's `settle_outcome` (a held visit's too, `rests.rs`): the towns' reveals by `TownId`
     (**`town::cover::reveals`**, split out of `covers`, which keeps its `None` when no Cover
     stands), then **`AdventureState::hide_visited((core, part), heroes, (player, at, radius),
     reveals, sink)`** (`state/information.rs`).
  3. `hide_visited` and `hide_covered` share one body (**`AdventureState::hide_around`**, moved
     out of `hide_covered` into `state/information.rs`: each disk hidden from every team but the
     one it keeps (none for a neutral town), `reveal_all_owned` once, then `TilesHidden { count }`
     to each team that lost tiles, in team order). The visitor's team is never told (it loses
     nothing); every team's re-reveal adds what the day's adds (a radius grown in the day under
     ADV-QUIRK-18), the visitor's too.
- *Agent's call:* the outcome's field rather than every town's reveal in each step's arguments:
  built only when a Cover is visited; the move's signature unchanged.
- **The shared body `cross-lane`** (decision 59): it changes two town-lane files
  (`h3-adventure/src/town/cover.rs`, `h3-game/src/town/cover.rs`, `lanes.toml`'s `town*`) in the
  Cover's task's pull request (T25, §51), a few lines each, the town lane told in its inbox: one
  hide for both rules. Not chosen: the adventure lane's own copy of the hide and of the reveals'
  loop (about 40 lines duplicated).
- **Tests:** three teams, the visitor's ally beside it: an enemy's disk lost but around its own
  heroes and owned objects (a Lookout Tower's 20 through the game), the visitor's team untouched;
  `TilesHidden` to each losing team alone, none to the visitor's; a second visit hides again; a
  computer's visit hides alike; a guarded Cover hides after the guard's battle (the held visit);
  the day's TWN-COV-001 tests unchanged.

### 40. The fog and the views (ADR-0016 points 5 and 6)

- **Point 5 (the fog):** the Hut's visit reveals for the visitor's team (radius 10 around every
  Eye, every level), as an observatory's; **the Cover's visit hides inside a command**, not only
  at the day's start (E09's "the fog may lose tiles" widened): the disk from every team but the
  visitor's, then every player's owned things re-reveal as at the day's. The Eye writes nothing.
  The amendment names both (the runner's draft).
- **Point 6 (the views):** for the three objects no new view and no new event (the spells' are
  §44 to §48): `MessageRead` (the Eye, the Cover),
  `TilesRevealed` (the Hut: the visitor's owner alone), `TilesHidden` (each losing team; its doc's
  "at a new day's Cover" widened to the object's visit). What a viewer no longer sees after a
  visit leaves its view as after the day's (`AdventureReveal::lost`, `GameReveal::lost_garrisons`):
  the server compares each viewer's grid, not its count, after every command (`h3-protocol`'s
  `session/game.rs`: "the grid, not its count"), so a move that hides is served with no server or
  protocol change. The docs that say only the day's Cover takes tiles away (`AdventureReveal::lost`,
  `GameReveal::lost_garrisons`, `TilesHidden`) are amended.
- **The other teams learn** a Cover's visit from their lost tiles (the disk's place, so the Cover
  visited): the original's fog shows the same.
- **The clients:** no wire change. The map-client lane's inbox: the three messages by type
  (ADVEVENT 48, 61, 31) and the Hut's tour of the Eyes from its view (§38).
- **Tests:** `h3_game::reveal` after a Cover's visit names the enemy viewer's lost hero, objects
  and map garrisons; after a Hut's, the ally's new tiles with their objects.

### 41. The computer's values (`AI-STUB-10` and `AI-STUB-20` lifted; decision 7, `cross-lane`)

- **The Eye value** (the record's +0x04; `ai_turn_start` 0x4297C0 calls `ai_eyes_value` 0x429910,
  E31 survey §1.5): over every Eye's entrance on the map (every level, explored or not: a hidden
  read, E31's hidden-reads row 3) the scouting value of radius 10 (`ai_vision_area_value`
  0x432220: CPU-OBJ-012, built, `computer::vision::value`), summed in 32 bits wrapping; with the
  turn's flag (above Easy with a town owned) and a sum above 0, 1 000 000. `start::recorded`
  writes `record.eyes` first, the original's order (`AI-STUB-10`'s first site); the Eyes are
  `AdventureState::magi_eyes` (§38). *Agent's call:* the radius is the computer's own 10 (its
  argument), not the Hut's data, as the computer's other constants. *As built (T26):* an Eye
  whose entrance a hero stands on is left out: `ai_eyes_value` reads the tile's class as stored
  (0x4299C8), a standing hero's 34 (`hero_hide` 0x4D76E0 restores the one under it); the
  refresh's walking hero stands lifted (CPU-PLN-006), so its tile counts.
- **The refresh** (CPU-WLK-009, `walk.rs` `Walk::reveal`, `AI-STUB-10`'s second site;
  `ai_eyes_value_refresh` 0x429AB0): after a walk revealed its unexplored destination with the
  flag set, the sum recomputed with the flag clear, then the flag cleared.
- **The Hut's object value** (`ai_object_value` 0x528040's class 37, E31 survey §2.1's table): the
  record's Eye value. `Class::of` (`objects.rs`, `AI-STUB-20`'s site): `HutOfTheMagi` →
  `Class::HutOfTheMagi` (37), `EyeOfTheMagi` → `Class::EyeOfTheMagi` (27), `CoverOfDarkness` →
  `Class::CoverOfDarkness` (15); the Eye and the Cover worth 0 (not among the switch's 67
  handlers, E31 survey §2.1). Their numbers matter beyond the values: the scouting table
  (`vision::SCOUT`: 15 → 1, 37 → 200, 27 none) and the search's claims (CPU-PLN-002's
  `number_of`: 15 and 27 below 37, claimed under AI-QUIRK-1's slip; 37 listed) read them through
  the default arm (`plan/reach.rs` changes in its doc only).
- **The walk's step** (CPU-WLK-003, `walk.rs` `visit`, `AI-STUB-20`'s second site; `ai_hero_step`
  0x42FC50 at 0x42FE88..0x42FEA9): a Hut's visit zeroes the record's Eye value until the next turn
  start.
- **Rule ids** in the ai lane's catalog (`cross-lane`, as increment 2's §27): CPU-STA-001,
  CPU-WLK-003 and CPU-WLK-009 amended; **CPU-OBJ-016** new (the Hut's value, the Eye's and the
  Cover's 0). *Agent's call:* no `ADV-INF-013` row (the survey's id for these): the computer's
  rules are the ai lane's rows, as increment 2's §31.
- **Stubs:** `AI-STUB-10` lifted at both sites and closed; `AI-STUB-20` lifted and closed (the
  Obelisk went at E31 T5g, the Seer's Hut at E12 T18b); the "not here" of `objects.rs`,
  `vision.rs`, `start.rs` go; the ai lane's inbox told (decision 7). **Memory:** no encoding
  change (the Eye value is already its i32).
- **Measured:** a circle of 441 tiles per Eye (at most 11 on a shipped map) at each computer turn
  start and at most one refresh a turn: off the reach and search loops; the lane's bench workload
  compared once after the build (`homm3-bench-regression`), expected inside its gate.
- **Tests:** the Eye value with two Eyes (one circle partly explored, an unexplored entrance
  counted by its class), with and without the flag, 0 without an Eye; the refresh; the Hut's value
  the record's; zeroed after a walk's Hut visit; the three classes' numbers in the scouting and
  the claims; the bots' reports regenerated.

### 42. The Visions and Disguise day levels and the four casts (ADV-INF-004; `ADV-STUB-19` lifted)

- **The rule** (`adventure_spell` 0x41C490, read whole at E08 T137a; survey §2.2): Visions' cast
  (0x41C551) sets the hero's +0x129 to the mastery on its ground (0 to 3), GENRLTXT 66 to a human,
  then the cost; Disguise's sets +0x10E likewise. A later cast **overwrites** (a recast on lower
  ground lowers; VCMI's `INDEPENDENT_MAX` keeps the higher, the reading kept, survey §2.4).
  `new_day` 0x4C7FE0 sets both to −1 for every hero record; nothing else writes them
  (`hero_boards_boat` 0x4A1010 clears +0x112 and +0x116 only: a boarding keeps them). A Visions
  creature is not stored: `hero_visions_level` 0x4E5DE0 raises the level to 3 while the army holds
  a Rogue (§43). The computer never reads either (survey §2.1); its map casts are E31's walk's.
- **The state** (`state/spells.rs`, ADR-0016 point 3's E08 line): **`DaySpells`** gains
  **`visions: Option<u8>`** and **`disguise: Option<u8>`** (none when off; `NONE` with both none),
  hashed after `doors`, each as Fly's level (0, or 1 and the level): adventure state hash v36
  (§49). The block keeps its shape (by hero id, absent while no hero has any, an entry never
  empty): a hero keeps both into a town's garrison and off the map the same day, as the original's
  record (a hero freed or rehired the same day keeps them); `clear_day_spells` clears them at the
  new day, `board_day_spells` keeps them. `OwnHeroView::spells` shows them to the owner alone
  (`DaySpellsChanged` after the command, as Fly's; the wire's own view gains the two levels: a
  protocol version, the server lane's `cross-lane`); every other viewer sees only their effects
  (§44 to §47).
- **The binding** (ADV-SPL-001 amended): **`AdventureSpell`** gains **`Visions`**, **`ViewEarth`**,
  **`Disguise`**, **`ViewAir`** (keys `visions`, `view_earth`, `disguise`, `view_air`; codes 6 to 9,
  the original's order among themselves), four `[[spell]]` entries in `packs/base/adventure.toml`
  (adventure part v35 with §43's data, §49).
  None targets (`targets_at` false, `untargeted` true); none reads `[params.spells]` but Visions'
  least radius (§43). *Agent's call:* appended, so the six codes (the hash's, the wire's, the env's
  cast entries) keep their values; `ALL` holds the ten.
- **The cast:** the adventure's `check_cast` accepts the four on land and afloat (the reading tests
  neither the boat nor a level; `SPELL_RECAST_REFUSED` stays Fly's and Water Walk's: a recast
  overwrites); the game's checks (GAM-SPL-001: the book, the cost, the ground, the anti-magic
  garrison) unchanged. `apply_cast`: Visions → `spells.visions = Some(mastery)`, Disguise →
  `spells.disguise = Some(mastery)`, then `set_day_spells`; View Earth and View Air: §48 (no
  state). `GameEvent::SpellCast` as every cast (the client shows GENRLTXT 66 by the spell). The
  `// stub: ADV-STUB-19` of `GameState::check_cast` narrows to View Earth and View Air (bound,
  still refused `NotOnMap` until §48's task) and goes with them; the stub closes. The game's
  listing of casts without a target (E08 decision 422) takes the four at their masteries with no
  change (the two views once §48's task lifts their refusal).
- **The env casts the ten** (decision 63, the user, against the recommendation): `h3-sim`'s
  `CAST_SPELLS` (`crates/h3-sim/src/adventure/action.rs`, `= AdventureSpell::ALL.len()`) follows
  the four bindings 6 → 10 in T28, `cross-lane` with the ai lane: **action encoding v31**
  (`h3_sim::adventure::ACTION_ENCODING_VERSION` 30 → 31; 8 cast entries more per new code, so
  every entry from `TOWN_MARKET` on moves by 32, as v28's Town Portal; the module doc's version
  paragraph, the env's tests). Each entry legal where `legal_commands` lists the cast (View
  Earth's and View Air's not until T34 lifts their refusal). The observation of a cast's result
  (the day levels in the own view, `WorldViewed`, a query's answer) stays the ai lane's call (its
  inbox at T28). Not chosen: the first six codes kept (`CAST_SPELLS` 6; no action encoding
  change; recommended).
- **Tests:** each cast sets its level at the mastery on the ground (Magic Plains' Expert, ADR-0013
  point 17); a lower recast overwrites; the new day clears both; a boarding keeps them; a hero in a
  garrison keeps them; the hash moves with each level; `DaySpellsChanged` to the owner alone; no
  refusal afloat; the listing names the four; the env's action count, ten casts per hero slot,
  each new code's entry legal where the cast is listed (decision 63).

### 43. Visions' reach and its data (ADV-INF-005; decision 20)

- **The rule** (`hero_visions_reach` 0x4E5E10, read whole at E09 T8c2): the level the day's
  (+0x129), 3 when below 3 with a Rogue (0x8F) in the army; the radius spell 2's effect at the
  level (the spell table's effect array: 1, 1, 2, 3) times the Power (+0x478 held to 1 to 99,
  0x4E5E42 to 0x4E5E5A), at least 3 (0x4E5E6F); a tile held on the hero's level with dx² + dy²
  **strictly below** r². No level, no reach. VCMI and the wiki agree (×1, ×2, ×3 Power, at least
  3, strict, the Rogue as Expert; survey §2.4).
- **The data (decision 20):** the effect is the core's (`SpellDef::effect` of the spell the part
  binds to `AdventureSpell::Visions`, the base pack's `[1, 1, 2, 3]`), read, never copied (the
  rule of `ruleset/spells.rs`); the least radius **`[params.spells] visions_min_radius = 3`**
  (required when the part binds Visions); the creatures **`[adventure_visions] creatures =
  ["rogue"]`** (`packs/ab/adventure.toml`; any pack, each creature named by one pack at most, as
  the town part's `[town_visions]`), compiled into **`AdventureRuleset::visions_creatures`** in
  handle order; the compile refuses creatures without a Visions binding
  (**`AdventureCompileError::VisionsUnbound`**: no effect to read). Both hashed: adventure part
  v35 with §42's four bindings, one task (§49, §51).
- **The town part's leave:** `TownParams::visions_factor`, `visions_min_radius`,
  `visions_creatures` and `TownPack::visions` go (`packs/base/towns.toml`'s two lines,
  `packs/ab/towns.toml`'s `[town_visions]`): town part v15 and `h3-pack-towns`' reader. The
  factor 3 was Expert's effect: the Rogue's reach is unchanged.
- **The engine:** `state/information.rs` (§38's module): **`AdventureState::visions_level(part,
  hero: &HeroOnMap) -> Option<u8>`** (the day's level, raised to 3 by a Visions creature) and
  **`AdventureState::visions_reach((core, part), heroes, hero) -> Option<Reach>`**, **`pub struct
  Reach { pos: Pos, level: u8, square: u64 }`** with **`Reach::holds(self, at: Pos) -> bool`** (same
  level, strict); the Power `h3_heroes::power` of the store's details (HER-ADV-001, as
  `town::view::visions` reads it). **`h3-game/src/visions.rs`** (new): **`seers(state, rules,
  viewer) -> Vec<Reach>`** (the viewer's heroes on the map with a reach, in the heroes' order) and
  **`best(seers, at) -> Option<u8>`** (the best level among those that hold `at`: the hero, town
  and garrison popups' rule); `town::view::visions`, `in_visions` and `garrisons.rs`' use of them
  are replaced (§47).
- *Built at T29a* (decision 70: T29 cut in two): the level and the reach as `h3_adventure::VisionsReach`
  (`visions.rs`, a module of its own: `level_of`, `of`, `holds`; `Reach` is the pathfinding's
  name), `h3_game::visions::seers` and `best` public; T29b switches the popups and drops the town
  part's fields.
- **Decision 20's way: one `cross-lane` task** (decision 64; T29, the adventure lane's pull
  request, label `cross-lane`): the new data, `visions.rs`, `town/view.rs` switched and the town
  part's three fields gone in one change, the town lane told in its inbox: one model of Visions at
  every commit; the town files' change is a few lines each. Not chosen: the town lane's own task
  after the adventure's (two models meanwhile).
- **Tests:** the radius by level (1, 1, 2, 3 × Power) and the least 3; the strict edge (r² exactly
  not held); another level never; a Rogue makes 3 over a Basic cast, and level 3 alone without a
  cast; the Power held to 1 to 99; the compile's refusals (a creature named twice, creatures
  without a binding, the binding without the radius); the part's hash; the towns' and garrisons'
  Rogue tests unchanged in outcome.

### 44. Visions' monster view (ADV-INF-006; A-70, decisions 17 and 18)

- **The rule** (`monster_popup` 0x417150, read to 0x41733F; survey §2.2): only the screen player's
  **selected hero** (`game_screen_player` +4), with a level (0 to 3) and in reach: the popup shows
  the exact count and the answer by the visit's thresholds (`monster_visit_decision` 0x4A7740's: the
  aggression against the power step, `monster_popup_power_step` 0x4A76C0, + Diplomacy + sympathy;
  join free at most Diplomacy + sympathy + 1, for gold at most 2 × Diplomacy + sympathy + 1, flee
  unless it never flees or equals the sum), the price the creature's gold cost × the count; **but
  without the visit's Easy raise** of a human's Diplomacy (0x4A787E: +1, at most 3): A-70. Batch
  MOB-1's row 5 (`E12-batch-MOB-1e.md`): Diplomacy counted, Easy's +1 not. VCMI asks the visit's own
  function. Otherwise the ordinary popup (the creature and its word: ADV-FOG-006, built).
- **The engine (decision 18): a query, not a view.** **`h3_game::monster_glance(state, rules,
  actor, (hero, at)) -> Option<MonsterGlance>`** (`legal.rs`, beside `legal_route`): **`pub struct
  MonsterGlance { count: u32, answer: GlanceAnswer }`**, **`pub enum GlanceAnswer { Fight, Flee,
  Join, JoinForGold { price: u32 } }`**. Validated against the state and the trusted actor: a
  player; `hero` its hero on the map; a wandering monster on `at` that the actor sees (its
  observation's `MonsterView`: explored, or the fringe, E08 decision 40); `visions_reach(hero)`
  holds `at` (§43). `None` for every failure alike (which test failed is not told). Changes
  nothing. *Agent's call:* at any time, as the Book, the Puzzle and the Thieves' Guild (a look);
  the route keeps the turn's conditions because it suggests a move.
- **The answer** (`answer.rs`): the visit's `Temper::new` of the hero's army and details, the
  monster's `Wanderer` (its count as it stands, `monster_count`) and the difficulty, with the Easy
  raise left out under **`ADV-QUIRK-82`** (`fix-optional`, decision 17: on in `faithful`, the
  original's; off, the visit's own temper, D-10's raise for every player); `first()`'s `Fight`,
  `Pursue` (flee), `Join`, `JoinForGold` mapped, the price the core's gold cost × the count.
  *Agent's call:* before the visit's room and treasury tests (the popup's answer, not the offer).
- **The wire:** **`GameQuery::Monster { hero, at }`** → **`GameAnswer::Monster`** (server lane,
  `cross-lane`, as F4's route).
- **The other three popups: any own hero in reach** (decision 61; decision 18 left them to this
  note): the original's best level (`hero_popup` 0x416590, `town_popup` 0x4167A0,
  `garrison_popup` 0x416F80) and TWN-VEW-003's and ADV-GAR-006's shape as built: pushed views kept
  by events (§45, §47), the query only for the monster, whose answer is one hero's (its army,
  Diplomacy, power). Not chosen: each a query naming a hero (TWN-VEW-003 and ADV-GAR-006
  rewritten; two heroes no longer combine). **The monster query is faithful** (the user: "if the
  monster query isn't faithful, it will have to change as well"): `monster_popup` reads only the
  screen player's selected hero (above; survey §2.2), and decision 18's query names the viewer's
  own hero that its client has selected, so decision 18 stands.
- **Status** at its build: `verified` (the reading and MOB-1-5).
- **Tests:** a monster in reach at each level (0 to 3; a Rogue without a cast); the strict edge;
  another level; not the actor's hero; a monster the actor does not see; a tile without a monster;
  each answer at its threshold (the price); on Easy with the flag on (MOB-1-5's case: the popup's
  fight or for-gold where the visit offers to join) and off (the visit's); the state's hash
  unchanged; the wire's round trip.

### 45. The hero quick view (ADV-INF-007; decision 21; GAM-TEM-004 amended)

- **The rule** (`hero_popup` 0x416590, `hero_displayed_army` 0x52EAD0 read at its level and army
  parts; survey §2.2, E10's 0x4166BB): another player's hero shows its quick view at **level 2**
  when its owner is of the viewer's team, or the best Visions level among the viewer's own heroes
  whose reach holds the hero's tile is 2 or more; else **level 1**. Level 1: the stacks packed
  (0x682378's seven places), each with its count's size word (`creature_quantity_word` 0x44ADE0:
  below 5, 10, 20, 50, 100, 250, 500, 1000, else the ninth); level 2 (0x52ECD0): each count as a
  number, the four primary skills (+0x476), the spell points (+0x18), morale and luck. ADR-0016
  point 6 already names level 1 ("its army's creatures with their words"); E08 T8b1 left it
  unbuilt (ADV-FOG-006's design source, "until the original's view is surveyed").
- **The engine** (**`h3-game/src/glance.rs`**, new): **`HeroInfo::quick: Option<HeroQuickView>`**
  for each hero the viewer sees that is not its own (the owner's views are the hero screen's:
  `OwnHeroView`, `HeroInfo::details` and `facts`): **`pub struct HeroQuickView { level: u8, stacks:
  Vec<GarrisonStackView>, facts: Option<QuickFacts> }`** (level 1 or 2; the stacks packed, each its
  word at 1, its count at 2), **`pub struct QuickFacts { primary: [u8; 4], mana: u16, morale: i8,
  luck: i8 }`** at level 2 (the effective primary skills, `h3_heroes`; the spell points; the morale
  and luck `hero_facts` sums, the hero screen's; the display's clamps the client's). The level by
  `GameState::team` and `visions::best` (§43). *Agent's call:* the garrisons' stack shape
  (`GarrisonStackView`, read only) for the three quick views, packed as the original's.
- **The viewers:** every viewer whose observation holds the hero (explored; the fringe under
  ADV-QUIRK-1, as its `HeroView`). *Agent's call:* the fringe's too, since the original draws the
  hero there and `tile_click_path` reaches it at 0x40A7B6 (its tile test unread: a slice at the
  build).
- **Told:** **`GameEvent::HeroGlanced { player, hero, view: HeroQuickView }`**, to that viewer
  alone, after the command's other events (E10's `HeroStackSeen`'s place). **`Glances::of(state,
  rules)`** before a command and **`tell`** after (E10's `TeamArmies`' shape): each viewer's quick
  view of each hero it sees, a changed one or a newly seen hero's told; nothing for a hero no
  longer seen (its `HeroView` goes, the quick view with it). The changes: an army, a Disguise
  (§46), level 2's facts, the viewer's level (a reach, §43) and its sight. Built only for a sink
  that keeps events (`S::RECORDS`); level 2's facts only for the team's and Visions' viewers.
- **GAM-TEM-004 amended:** the team sees level 2's facts too (primary skills, spell points,
  morale, luck), never the details (experience, secondary skills, artifacts, spells).
- **The team's army by slot folded into the quick view** (decision 65; `HeroInfo::army`,
  GAM-TEM-004, kept until then by `HeroStackSeen`): `HeroQuickView::army: Option<Vec<ArmyStack>>`
  by slot for the team while the hero is not disguised to it (§46), `HeroGlanced` replacing
  `HeroStackSeen` and `Glances` replacing `TeamArmies` (one view of another player's hero, one
  event). Not chosen: both kept (two views of one army).
- **Measured:** `observe` builds a quick view per hero seen (the env reads its observation through
  it): the lane's bench workload compared once after the build (`homm3-bench-regression`); the
  before and after only for a recording sink, off the reach and search loops.
- **Tests:** level 1 to an enemy without Visions (creatures packed past an empty slot, the words
  at the thresholds 4 and 5, 999 and 1000); level 2 to an ally, and to an enemy whose hero holds
  Visions 2 in reach (a Basic cast's level 1 gives level 1; a Rogue's 3 gives 2); none to the
  owner; the facts; a step into reach tells `HeroGlanced` at level 2, out of reach at level 1; a
  battle's losses told to each viewer; a newly sighted hero told after `HeroSighted`; a sink that
  keeps nothing builds nothing; the wire's round trip.

### 46. Disguise on the quick view (ADV-INF-008; D-97, A-71, A-72; decision 16)

- **The rule** (`hero_displayed_army` 0x52EAD0's army part from 0x52EF5C; survey §2.2): the hero's
  Disguise (+0x10E) off: the true types; 0 to 2: every non-empty slot shown as the army's most
  valuable type (creature +0x40, the AI value: the core's `ai_value`); 3 (0x52EFDF): the most
  valuable creature of the owner's chosen faction (game +0x1F6B0; ids from 144 down, 117 in an RoE
  game with the elementals factionless; the first on a tie, so the highest id); **the count 0 from
  2** (0x52F12A): at level 2 the number 0, at level 1 the word of 0 (below 5: the first word). The
  primary skills, spell points, morale and luck are not disguised. **No viewer test:** batch
  MOB-1's row 4 (`E12-batch-MOB-1d.md`) showed an ally's view disguised (Advanced: every stack the
  best type, counts 0) and, its control, the owner's (A-72). VCMI and the wiki: enemies only.
- **The engine:** `glance.rs`' **`shown_stacks((core, part), (army, disguise, faction), level) ->
  Vec<GarrisonStackView>`**, applied when the hero is disguised to the viewer: to every other
  team's viewer; to an ally only under **`ADV-QUIRK-83`** (`fix-optional`, decision 16: on in
  `faithful`, the original's; off, enemies only, VCMI's and the wiki's); never to the owner. The
  faction the hero pool's of the owner (TWN-SET-001's choice); the creatures the core ruleset's
  (an RoE ruleset lists the RoE game's). Under the flag on, the team's army by slot is withheld
  while the hero is disguised (`HeroQuickView::army` none, §45, decision 65). A cast and the new
  day's clear change the views: told by §45's `Glances`.
- **A-71 → `ADV-QUIRK-84`** (`preserve`, no flag, the survey's class): the best-type loop tests the
  slot's index against −1 (0x52EF91, 0x52EF95), so an empty slot is weighed at creature −1's value
  (a static 12), below every shipped creature (the Peasant's 15). The engine takes the best over
  the non-empty stacks: the original's result while every creature's AI value exceeds 12; a test
  pins the shipped packs' least.
- **A-72** (the owner's own quick view disguised; survey §6.2: the survey's "the owner keeps its
  true army" is the engine's choice). **A ledger row `ADV-QUIRK-85`** (decision 62; harmless, not
  reproduced; no flag): the owner's views stay true (`OwnHeroView`, the hero screen's army, which
  the original shows true too), and a faithful client may draw the owner's quick view disguised
  from its own army and `DaySpells::disguise` (the map-client lane's inbox): the owner learns or
  loses nothing either way. Not chosen: under `ADV-QUIRK-83` too (the owner's view gains the
  disguised stacks); no row.
- ~~*Agent's call:* Expert Disguise for a player without a faction: the army's best type~~.
  **Read at T33** (0x52EFDF to 0x52F098): each creature's faction (creature +0x0, the four
  elementals' forced to −1 in an RoE game) is compared with the owner's (game +0x1F6B0, −1 for an
  owner below 0), so an owner of faction −1 gets the most valuable factionless creature (SoD's
  Azure Dragon, RoE's Diamond Golem), the war machines past the loop's ids; none matched leaves
  the true types (0x52F0C4). Built so.
- *Agent's call:* a tie between two stack types at 0 to 2: the first in slot order. **Confirmed at
  T33**: the first slot's type starts the best, a later one replaces it only when worth more
  (`jle` at 0x52EFC5).
- *Agent's calls at T33* (the user told; **confirmed at T35**, decision 80): an ally in an open meeting
  with the disguised hero (GAM-TEM-003) sees its view true (stacks and army), since a viewer's
  fold builds the army by slot from the view's stacks and the original opens no popup over its
  exchange screen (no protocol change); the player's world (E31) guesses the army of a hero whose
  view shows a count of 0 from its type (the view's own fact, so property 2 holds), takes every
  other disguised view as shown, and states property 1's gap (the world keeps no other player's
  Disguise).
- **Status** at its build: `verified` (the reading and MOB-1-4).
- **Tests:** each Disguise level (off, 0, 1, 2, 3) at quick view levels 1 and 2; an ally with the
  flag on (disguised, the army by slot withheld) and off (true); an enemy always; the owner's views
  true; Expert's faction best (the tie to the higher id) and an RoE ruleset; the count 0 shown as
  the first word at level 1; the facts untouched; the new day's clear told; a lower recast; the
  shipped packs' least AI value above 12.

### 47. Visions' top level of towns and garrisons (ADV-INF-009; `TWN-STUB-13` lifted)

- **The rule** (`town_popup` 0x4167A0 at 0x416E63, `garrison_popup` 0x416F80; E09 T1b2a, E08
  T108a1): the best Visions level among the viewer's own heroes whose reach holds the entrance, at
  3, gives the top level (TWN-VEW-003: the counts, the hall, the income; ADV-GAR-006: the counts).
  Built for the Rogue only (factor 3, E09 T8c2); now also an **Expert cast** (level 3, radius 3 ×
  Power); a Basic or Advanced cast reaches no town or garrison.
- **The engine:** `town::view` and `garrisons.rs` read `visions::seers` and `best(...) == Some(3)`
  (§43) for "a viewer one of whose heroes sees its entrance by Visions"; TWN-VEW-003 and ADV-GAR-006
  amended (the cast, level 3).
- *Built at T29b* (decision 70): as above, through `h3_game::visions::top` (`best == Some(3)`,
  the level named once); the town part's fields gone with the harvester's lines (`cross-lane`
  battle too, the user's consent); the reach told below is T30.
- **The reach told** (`TWN-STUB-13` lifted): **`visions::Moved::of(state, rules)`** before every
  command for a sink that keeps events: each viewer's `seers` (one pass over the heroes on the map,
  their day spells and armies; empty in a game where no hero holds Visions, the common case, and
  then nothing more). After the command, the same; for each viewer whose list changed, each town
  and map garrison it has a view of (explored), not of its team, whose `best == Some(3)` flipped
  and which the command's own `Told` did not tell: its view after, told (`TownChanged`,
  `GarrisonChanged`). The quick views' level 2 flips go by §45's `Glances`. The causes: the seer's
  step, a cast, a Visions creature joining or leaving (a hire, a join, a merge, a battle's
  losses), the Power changing (a level, an artifact), the seer's defeat, the new day's clear.
- *Agent's call:* the flips only, not a before and after of every view: a town's view changes by its
  level alone when its own state does not change, and a command that changes a town tells it
  already (`Told`).
- **The server:** its fold test's exemption of a Visions change (SRV-Q26, `TWN-STUB-13`'s reason)
  goes (the server lane's, `cross-lane`, its inbox).
- *Built at T30* (taken whole, the user): `visions::Moved` (every hero's reach with its owner, one
  pass; before and after `apply`'s step, in its `told`, for a sink that keeps events) and
  `Moved::tell` (viewers in player order, the towns of each, then the garrisons of each, as
  `Told`); the flip asked from the entrance, a town or garrison of the viewer's team left out.
  "Which the command's own `Told` did not tell" (the user's choice of two): the step runs on
  `command::Watch`, a sink that passes everything on and notes each `TownChanged` and
  `GarrisonChanged` with whether its level was the top one (`visions::Shown`); a flip whose last
  told view has the level it has now is not told again (*agent's call*: the level, not the whole
  view, since a told view is the viewer's whole view at the time). `h3-map`'s told-views property
  (`check_told`) lost its Visions exemption too. The tests' "a town built and brought into reach
  by one command" is a unit test of `Moved::tell` with a noted view (no command both builds and
  moves a reach); the "Rogue lost in another player's battle" is the seer's loss to blue's
  attack.
- **Tests:** an Expert cast beside an enemy town tells its top-level view, a Basic cast nothing; a
  step out of reach tells the lower view; the new day's clear tells it; a Rogue lost in another
  player's battle; a map garrison alike; a town built and brought into reach by one command told
  once; an ally's town never; the server's fold test without the exemption; a sink that keeps
  nothing computes nothing.

### 48. View Earth and View Air (ADV-INF-010, -011; decision 19)

- **The rule** (`view_world_run` 0x5FBF90 read whole, args the spell and the mastery; survey §2.2):
  six flags cleared; View Earth sets `view_world_resources` 0x6AAB79, from Advanced
  `view_world_mines` 0x6AAB68, at Expert `view_world_terrain` 0x6AAB78; View Air
  `view_world_artifacts` 0x6AAC08, from Advanced `view_world_heroes` 0x6AAC30, at Expert
  `view_world_towns` 0x6AAC14. `view_world_symbol` 0x5F80E0 (read whole): an entrance tile of class
  5 or 65 to 69 (an artifact; never 93's Spell Scroll), 34 or 70 (a hero), 53 (a mine; 220 loads as
  53), 76 or 79 (a pile), 77 or 98 (a town) is drawn when the viewer explored it or its kind's flag
  is set; `view_world_symbol_draw` 0x5F73B0: the frame and the owner (neutral the last block),
  never which hero, faction or amount. At Expert Earth `view_world_objects_pass` 0x5F82E0 (0x5F84C3)
  draws an unexplored cell's ground (its six sibling drawers not read). No function of the world
  view calls `reveal_disk`: **nothing lasts**. The cost after the screen. VCMI's `ViewWorldEffect`
  and the wiki agree (the kinds, the owners, unexplored only, no Spell Scrolls; survey §2.4).
- **The engine (decision 19): a one-shot event, no state.** `apply_cast`'s View Earth and View Air
  build **`AdventureState::world_view((core, part), team, (effect, mastery)) -> WorldView`**
  (`state/information.rs`) and emit **`AdventureEventKind::WorldViewed { player, hero, view:
  WorldView }`**, seen by the caster's owner alone: **`pub struct WorldView { sights:
  Vec<WorldSight>, terrain: Vec<(Pos, TerrainId)> }`**, **`pub struct WorldSight { pos: Pos, kind:
  SightKind, owner: Option<PlayerId> }`**, **`pub enum SightKind { Pile(ResourceId),
  Mine(ResourceId), Artifact, Hero, Town }`** (as built at T34a, below). By the mastery (0 and 1
  alike): Earth the resource
  piles (`Resource`), from 2 the mines (`Mine`, `AbandonedMine`, with their owners), at 3 the
  ground of every tile; Air the artifacts (`Artifact`, not `Scroll`), from 2 the heroes on the map
  (their owners), at 3 the towns (their owners, none for a neutral one); each on an entrance tile
  (a hero's tile) that the caster's team has not explored, on both levels, in level, row and
  column order (on one tile in `SightKind`'s order). The state's hash is unchanged; no mark, no
  explored tile.
- *Agent's call:* only what the team has not explored: what it explored is in its observation
  already (the original draws both; the client merges). The fringe's tiles are unexplored, so
  included.
- *Agent's call at the checkpoint* (not asked at ADV-Q75; by the user's faithfulness principle,
  decisions 60 and 61): Expert View Earth's ground is **what the original draws**: T34 reads the
  six sibling drawers of 0x5F82E0 first.
- **Read at T34a:** `view_world_draw` 0x5FC4C0 fills the area black, then draws pass after pass
  over the view's cells: terrain 0x5FA1E0, river 0x5F9220, road 0x5F95B0, flat templates
  0x5F9ED0, shadows 0x5F8BE0, bodies `view_world_objects_pass` 0x5F82E0, the fog's edges 0x5F9940
  (only while the Expert flag is clear), the symbols 0x5F80E0. On a cell the viewer has not
  explored, Expert Earth's flag draws its **terrain, river and road**, **every flat template** of
  any class (plain, no owner's colour: the special grounds, Favorable Winds, the Whirlpool, the
  holes, the Ore Pit's and Gem Pond's pictures) and the **decorations'** bodies and shadows
  (`object_settings` +0xC); never a hero, a boat or another object's body there, and no fog
  edges. The symbols read the tile's class (+0x1E) and subclass (+0x22), not
  `tile_object_class` 0x4FCBD0: a hero or an empty boat on an entrance stands for the tile, so
  a hero's symbol shows there (from Advanced Air) and never the object beneath (D-99, the reading
  against VCMI's object list; at T35 a `fix-optional` quirk, `ADV-QUIRK-88`, decision 79: off in
  `strict-fixed`, both shown); an abandoned mine (53.7) indexes
  `VWsymbol.def`'s frame 7 + 5 = 12, the wood pile's picture, in its owner's colour (A-73).
- **Built at T34a (decisions 73 to 75; no reader until T34b):** **`AdventureState::world_view(part,
  player, (effect, mastery)) -> WorldView`** (`state/world_view.rs`; an empty view for any other
  effect): **`WorldView { sights, ground, flat }`**. `sights: Vec<WorldSight { pos, kind, owner }>`,
  at most one a tile, in tile order: a hero on the map's tile gives `Hero` (from Advanced Air) and
  nothing else (since T35 under `ADV-QUIRK-88`, decision 79: off, the tile's object's sight too,
  before the hero's; `world_view` takes `(core, part)`); else the tile's object (`tile_index`, the visit's) of a shown kind (an empty
  boat never lies on an entrance: the setup refuses one there, no move leaves one); **`SightKind { Pile(ResourceId), Mine(ResourceId), AbandonedMine, Artifact,
  Hero, Town }`**: an abandoned mine a kind of its own, its owner, never its drawn resource
  (decision 75, `ADV-QUIRK-87`: the client draws the original's wood-pile symbol). At Expert Earth
  **`ground: Vec<WorldGround { pos, terrain, road, river }>`**, every tile the team has not
  explored (decision 73), and **`flat: Vec<FlatObject { object_type, anchor, blocked, visitable,
  drawn }>`**, in map order, each object still on the map whose type a pack marks flat
  (`[adventure_flat] types`, decision 74: adventure part v36) with a tile the team has not
  explored (the original draws each of its unexplored cells). The decorations stay pictures: the
  session tells the scenery of the ground's tiles from the map's (T34b).
- **Built at T34b (decisions 76, 77):** the cast is listed and accepted without a target at its
  cost (`AdventureSpell::cast_on_map` gone: all ten cast); `apply_cast` changes no state and emits
  **`AdventureEventKind::WorldViewed { hero, effect, mastery }`** to the caster's owner alone,
  between the cast's `SpellCast` and its cost's `HeroChanged`, at every cast. The event holds no
  view (`Copy`): the session builds it after the command (`session::game::viewed`, in
  `told_events`: `world_view` of the viewer, the effect and the mastery; the cast changes nothing
  it reads) into the wire's `AdventureEvent::WorldViewed { hero, spell: WorldSpell, mastery, view:
  WorldView }` (**protocol v147**; `wire::game::world`): the sights; at Expert Earth the ground
  packed over the map's tiles (`grounds`, `ground`) and the flat objects; and
  **`WorldPictures`** from the host's map (`Painter::world`, kept by nobody as the puzzle's): each
  shown tile's record whole, then the decoration with a tile shown (its masks' and its anchor's,
  `TWN-STUB-26`) and each flat object of the file, in the map's order with their templates. A
  fold changes nothing.
- **The clients:** the map-client lane's inbox: the world view screen from the event over the
  observation (lifting `MCL-STUB-109`), the minimap once after with the mines, heroes and towns.
- **Tests:** each spell at each mastery names exactly its kinds (Earth 0/1, 2, 3; Air 0/1, 2, 3); an
  explored entrance left out; a Spell Scroll never; the owners (a neutral town none, a pile none);
  an Abandoned Mine's resource; both levels; the order; the state's hash unchanged; the event to the
  caster's owner alone (an ally and an enemy told nothing); a second cast tells it again; the wire's
  round trip.

### 49. Versions, rule ids, stubs, quirks, replays

Each version is `master`'s next at the design (2026-12-11: core v55, adventure part v33 (E31 T5h),
adventure state hash v35, map import v39, town part v14, protocol v138, action encoding v30); a
lane that bumps one first moves the number, never the change (the build takes the next free).

| What | Change | Task |
|---|---|---|
| core ruleset hash | the registry's 91st and 92nd positions (proposed keys): `quirk.adventure.visions_popup_no_easy_raise` (`QuirkFlag(90)`, `ADV-QUIRK-82`) and `quirk.adventure.disguise_to_allies` (`QuirkFlag(91)`, `ADV-QUIRK-83`), both on in `faithful`, off in `strict-fixed`: `faithful` re-hashed (an off flag sets no bit: `strict-fixed`'s hash stays), v55 kept (no encoding change, as T13b) | T23 |
| adventure part | v34: the kinds `EyeOfTheMagi`, `HutOfTheMagi { radius }`, `CoverOfDarkness { radius }` (tags 57 to 59) and the base pack's three types | T24 |
| adventure part | v35: the four bindings (codes 6 to 9), `[params.spells] visions_min_radius`, `[adventure_visions]` (`visions_creatures`) | T28 |
| adventure part | v36: `[adventure_flat] types`, the flat object types (decision 74) | T34a |
| adventure state hash | v36: `DaySpells`' `visions` and `disguise` | T28 |
| map import | v40: 15, 27 and 37 typed at subclass 0, `LISTED_BLOCKERS` gone | T27 |
| town part | v15: `visions_factor`, `visions_min_radius`, `visions_creatures` and `[town_visions]` gone (decision 64, `cross-lane` town) | T29 |
| protocol | the server lane's next at each: the own view's two levels (T28); `GameQuery::Monster`, `GameAnswer::Monster` (T31); `HeroQuickView`, `HeroGlanced` (T32; `HeroStackSeen` gone, decision 65); `WorldViewed` (T34) | T28, T31, T32, T34 |
| action encoding | v31: `CAST_SPELLS` 6 → 10 (the four bindings; every entry from `TOWN_MARKET` on moves by 32), `cross-lane` ai (decision 63) | T28 |
| game state hash, replay format | none: the game keeps no new state (the outcome's `cover` is not kept), the queries are no commands | — |
| observation encoding | the ai lane's call (its inbox): v23 kept unless its encoder reads the quick view, the two levels or a cast's result (`WorldViewed`) | T28, T32, T34 |

- **Rule ids** (`docs/rules/catalog/adventure.toml`): ADV-INF-001 to -012 as §36 to §48 (001 the
  Eye, 002 the Hut, 003 the Cover, 004 the day levels and casts, 005 the reach, 006 the monster
  view, 007 the quick view, 008 Disguise, 009 the top level, 010 View Earth, 011 View Air, 012 the
  kinds and the import); the survey's -013 unused (the computer's rows, §41). Amended: ADV-OBJ-012
  (T27), ADV-SPL-001 (T28), ADV-GAR-006 (T29), GAM-TEM-004 and ADV-FOG-006's design source (T32);
  the town lane's TWN-COV-001 (T25) and TWN-VEW-003 (T29) and the ai lane's CPU-STA-001,
  CPU-WLK-003, -009 and the new CPU-OBJ-016 (T26), each `cross-lane`.
- **Stubs:** `ADV-STUB-24` closed (T27); `AI-STUB-10` and `AI-STUB-20` closed (T26); `ADV-STUB-19`
  narrowed to View Earth and View Air (T28), closed (T34); `TWN-STUB-13` closed (T30). No new
  stub (next `ADV-STUB-26`).
- **Quirks** (`docs/rules/quirks-adventure.md`, next 82): `ADV-QUIRK-82` A-70 (§44, `fix-optional`,
  decision 17: the flag by T23, the rule by T31); `ADV-QUIRK-83` D-97 (§46, `fix-optional`,
  decision 16: the flag by T23, the rule by T33); `ADV-QUIRK-84` A-71 (§46, `preserve`, no flag,
  T33); `ADV-QUIRK-85` A-72 (§46, harmless, not reproduced, no flag, T33; decision 62). D-96
  is the original's rule (decision 15), no quirk. Next 86.
- **Replays:** T23's re-hash patches every lane's goldens' `ruleset_hash`, the bots' records'
  `engine.core` and the server's record pin; the part versions (T24, T28) and the import's (T27)
  patch the goldens' headers; T28's state hash re-hashes every adventure golden
  (`homm3-rerecord-replays`). A shipped map's replay moves at T27 only if a hero stepped onto
  one of the three (none could: blockers); the bots' reports move at T27 (the classes typed, the
  Eye value) and at T28 where they carry the hash. The event goldens move at T32 (`HeroGlanced`
  for `HeroStackSeen`). New: the writer's map **`e12-magi-36`** (Eyes on both levels, a Hut, a
  Cover, three teams) and its goldens at T27 (an Eye visited, a Hut's reveal, a Cover's hide with
  an enemy's lost hero); at T34 the four spells cast on it (a level told, a disguised quick view,
  a world view).

### 50. Security lines (`docs/06-security.md`, the adventure map; applied by T22)

- **The Eye's visit** tells its visitor's owner a message only (`MessageRead`, by type); every
  other viewer sees the step.
- **The Hut's visit** reveals a radius-10 disk around every Eye (both levels) to the visitor's
  team, as an observatory's; the count of new tiles (`TilesRevealed`) to the visitor's owner
  alone.
- **The Cover's visit** removes a radius-20 disk around it from every other team's explored
  tiles, then every player's owned things re-reveal for their teams; each team that lost tiles is
  told its own (`TilesHidden`), and a viewer's lost hero, objects and garrisons leave its view
  (the grids compared after every command). The other teams learn the Cover's place from their
  lost tiles, as in the original.
- **The day levels** of Visions and Disguise are the owner's alone (its own view); every other
  viewer sees only their effects.
- **The monster query** is validated against the trusted actor (its own hero on the map, a
  wandering monster it sees, a tile in the hero's Visions reach): the count, the answer (which
  bounds the monster's aggression and tells its flee flag) and the price to that player alone;
  every failure the same `None`; nothing changes (A-70 as `ADV-QUIRK-82` says).
- **The quick view** of another player's hero: level 1 (the creatures packed, each count's size
  word) to every viewer that sees the hero; level 2 (each count, the primary skills, the spell
  points, morale and luck) to its owner's team and to a viewer whose hero with Visions 2 or more
  holds its tile; never the details (experience, secondary skills, artifacts, spells).
- **Disguise** replaces the shown types and counts for every other team's viewer, and for allies
  under `ADV-QUIRK-83`; the owner's views stay true; the facts are not disguised.
- **Visions' top level** (an Expert cast, or a Visions creature) gives a town's and a map
  garrison's top-level view within reach of its entrance; its gain and its loss are told.
- **View Earth and View Air** tell the caster's owner alone, once, the unexplored entrances of
  their kinds by mastery (piles, mines, the ground at Expert Earth; artifacts, heroes, towns) with
  their owners, never which hero, faction or amount; nothing is kept (no explored tile).
- **The import** refuses a subclass past 0 of the three classes by the host, before any player
  (Untrusted files).

### 51. The cut: shared and `cross-lane` work, the tasks, the inboxes

**Hazard** (as §33): classes 15, 27 and 37 are typed at the import **last** among the objects
(T27), once the visits and the computer's values are in, so no map holds an enterable Eye, Hut or
Cover before its whole rule (the objects' half proposed the import first: reordered; decision
66). The spells: the four bound at once (T28, the env's ten casts with them, decision 63), View
Earth and View Air refused under `ADV-STUB-19` until T34.

| Round | Task | Content |
|---|---|---|
| 1 | **T22** | `shared/e12-t22`: the three drafts applied (ADR-0015, -0016, -0017); the glossary (Eye of the Magi, Hut of the Magi, Cover of Darkness, Visions, Disguise, View Earth, View Air, quick view, world view); `docs/06-security.md`'s lines (§50) |
| 1 | **T23** | `shared/e12-t23`, `cross-lane` (as T13b): `QuirkFlag(90)` and `(91)` (§49), on in `faithful`, off in `strict-fixed`; the profiles; the core re-hash; every lane's goldens' `ruleset_hash`, the bots' records, the server's record pin; `ADV-QUIRK-82`'s and `-83`'s ledger rows |
| 2 | **T24** | The kinds (§36: part v34, the base pack's types, the setup's checks, the hash) and the Eye's and the Hut's visits (§37, §38): `state/information.rs`, `magi_eyes`, `Effect::RevealEyes`; ADV-INF-001, -002 |
| 2 | **T25** | The Cover's visit (§39, §40): `Effect::Hide`, `AdventureOutcome::cover`, `hide_around`, `hide_visited`, `town::cover::reveals` (decision 59: `cross-lane` town); §40's doc amendments; the reveal tests; a property over random Cover visits (§52); ADV-INF-003, TWN-COV-001's note |
| 2 | **T26** | The computer's values (§41; `cross-lane` ai, decision 7): the Eye value, its refresh, the Hut's value, the walk's zeroing, `Class::of`; `AI-STUB-10` and `-20` closed; the CPU rows; the bench once |
| 3 | **T27** | The import (§36): 15, 27, 37 typed (map import v40), the subclass refusal, `LISTED_BLOCKERS` gone, `ADV-STUB-24` closed; ADV-INF-012, ADV-OBJ-012; the census (173, 106, 105); the writer, the map `e12-magi-36` and its goldens; the bots' reports |
| 3 | **T28** | The day levels and the bindings (§42, §43's data): `DaySpells` (state hash v36); the four bound (part v35), `visions_min_radius`, `[adventure_visions]`, `VisionsUnbound`; Visions' and Disguise's casts; `ADV-STUB-19` narrowed; the own view's two levels (protocol, `cross-lane` server); `CAST_SPELLS` 6 → 10, action encoding v31 (decision 63, `cross-lane` ai: `h3-sim`'s `adventure/action.rs` and its tests); the goldens re-hashed; ADV-INF-004, ADV-SPL-001 |
| 4 | **T29** | Visions' reach and one model of it (§43, §47's levels): `visions_level`, `visions_reach`, `Reach`, `h3-game/src/visions.rs`; `town::view` and `garrisons.rs` on `seers` and `best`; the town part's fields gone (v15; decision 64, `cross-lane` town); ADV-INF-005, -009's levels, TWN-VEW-003, ADV-GAR-006 |
| 4 | **T30** | Visions' reach told (§47): `visions::Moved`, `TWN-STUB-13` closed, the server's fold test without its exemption (`cross-lane` server and town) |
| 5 | **T31** | The monster query (§44): `monster_glance`, its answer under `ADV-QUIRK-82`, `GameQuery::Monster` (protocol, `cross-lane` server); ADV-INF-006 |
| 5 | **T32** | The quick view (§45): `glance.rs`, `HeroInfo::quick`, `HeroGlanced`, `Glances` (decision 65: `HeroStackSeen` and `TeamArmies` replaced), GAM-TEM-004, ADV-FOG-006's source; protocol (`cross-lane` server); the fringe's tile test read; the bench once; the event goldens; ADV-INF-007 |
| 6 | **T33** | Disguise on the quick view (§46): `shown_stacks`, `ADV-QUIRK-83`'s rule, `-84`, `-85` (decision 62); the reads at 0x52EFDF and 0x52EF91; a property over random armies, levels and viewers (§52); ADV-INF-008 |
| 6 | **T34** | View Earth and View Air (§48): `world_view`, `WorldViewed` (protocol, `cross-lane` server), `ADV-STUB-19` closed; the spells' goldens on `e12-magi-36`; ADV-INF-010, -011 |
| 7 | **T35** | The audit of §52; the ADRs and the security doc as built (`shared/`); the README's row (3/4); increment 3 to `E12-archive.md`; increment 4's design note queued |

The order inside a round is free; across rounds: T24 before T25 to T27, T28 before T29 to T34,
T29 before T30 to T32, T32 before T33, T23 before T31 and T33.

**`cross-lane`:** T23 (every lane's goldens and the bots' records); T25 (`h3-adventure` and
`h3-game`'s `town/cover.rs`, decision 59); T26 (`h3_game::computer`, `computer.toml`, decision
7) and T27's bots' reports; T28 (`h3-protocol`; `h3-sim`'s `CAST_SPELLS` and the action encoding
v31, decision 63); T29 (`town/view.rs`, the town part, `h3-pack-towns`, both `towns.toml`,
`town.toml`'s TWN-VEW-003; decision 64); T30 (the server's fold test, `town/view.rs`'s stub);
T31, T32, T34 in `h3-protocol` (a new event, query or observation field breaks the server's build
until mapped, the global HANDOFF's trap; decision 50's way). **The inboxes:** the town lane (T25:
the shared hide; T29: its Visions fields gone, `town::view` on `visions::best`; T30:
`TWN-STUB-13`), the server lane (T28, T31, T32, T34: the mapping; T30: SRV-Q26's exemption gone),
the ai lane (T26, decision 7; T28: the ten casts and the action encoding v31, the observation of
a cast's result its call, decision 63; T32: the observation's quick view, its encoder's call),
the map-client lane (T24, T25: ADVEVENT 48, 61, 31 by type and the Hut's tour, the Eyes of its
view sorted by level, column and row, decision 60; T28: GENRLTXT 66; T31: the monster popup; T32:
the quick view and A-72's owner view, decision 62; T34: the world view screen and the minimap).
The rmg lane: nothing (the generator writes none of the three, §36).

### 52. Increment 3's exit criteria

1. The shipped maps' 173 Eyes, 106 Huts and 105 Covers import typed, a subclass past 0 refused,
   `LISTED_BLOCKERS` gone and `ADV-STUB-24` closed (ADV-INF-012; E12's exit criterion 1).
2. The three visits as §37 to §39 (ADV-INF-001 to -003): the Eye's message, the Hut's disks
   around every Eye on both levels, the Cover's hide in one body with TWN-COV-001's day; the views
   as §40.
3. The computer's Eye value, its refresh, the Hut's value and the walk's zeroing (CPU-STA-001,
   CPU-WLK-003, -009, CPU-OBJ-016); `AI-STUB-10` and `AI-STUB-20` closed; measured.
4. The four spells cast with their day levels (ADV-INF-004), the env casting the ten (action
   encoding v31, decision 63); Visions' reach from the adventure part's data, one model for every
   popup (ADV-INF-005; the town part's fields gone); the monster query (ADV-INF-006, A-70 under
   `ADV-QUIRK-82`); the quick view (ADV-INF-007, GAM-TEM-004); Disguise (ADV-INF-008,
   `ADV-QUIRK-83` to `-85`); the top level and its reach told (ADV-INF-009, `TWN-STUB-13`
   closed); View Earth and View Air (ADV-INF-010, -011; `ADV-STUB-19` closed).
5. No view tells more than §50: tested per viewer (the owner, an ally, an enemy, a seer).
6. The gates: rule ids with sources and tests, the quirk rows, the replays and bots' reports,
   coverage, the bench inside its gate at T26 and T32, two properties (random Cover visits: the
   visitor's team loses nothing, every other team's layer is its old one less the disk plus its
   own re-reveals; random armies, Disguise and Visions levels and viewers: an enemy's quick view
   never holds a disguised hero's true type or count, level 1 no count, the owner's views true),
   ADR-0015, -0016, -0017 and the security doc as built, the README's row.

### 53. Risks and the checkpoint's answers

- **The checkpoint's answers** (ADV-Q75, the user, 2026-12-11; two rounds of four;
  `QUESTIONS-ANSWERED.md`): **A1** the shared hide `cross-lane` in T25 (decision 59); **A2** one
  `TilesRevealed` per visit, the client touring the Eyes of its view (60); **B3** any own hero in
  reach for the hero, town and garrison popups, decision 18's query faithful (61); **B5**
  `ADV-QUIRK-85`, harmless, not reproduced (62); **B1** the env casts the ten, action encoding v31
  at T28 (63, against the recommendation of six); **B2** one `cross-lane` task, T29 (64); **B4**
  `HeroGlanced` for `HeroStackSeen`, the army folded in (65); the import last, the rest as written
  (66). **B6** not asked: the agent's call by the user's faithfulness principle, T34 reads the six
  drawers first and builds what they show (§48).
- **Slices left to the build:** the fringe's tile test at 0x40A7B6 (§45), Expert Disguise without a
  faction at 0x52EFDF and the tie at 0x52EF91 (§46), 0x5F82E0's six siblings (§48, T34 first):
  each amends its section if it differs.
- **The env's ten casts** (decision 63): the action encoding moves at T28 for the ai lane's
  agents (every entry from `TOWN_MARKET` on by 32); what the env observes of an information cast
  is the ai lane's call, so a cast may for a while change nothing its agents see.
- **Versions and other lanes:** the ai lane (E31) and the town lane (E09) bump the adventure part,
  the state hash, the town part and the action encoding too; T25, T29 and T30 touch `town/` files
  the town lane may be changing: merge `master` in before each, the numbers the next free.
- **The quick view's cost** (§45): `observe` builds one per hero seen for every viewer; measured
  at T32 against the gate before its goldens; the `Glances` and `Moved` passes only for a recording
  sink.
- **The Cover's re-reveal** reaches every player's owned things inside a command: a radius grown in
  the day shows at once there (as the day's Cover, `ADV-QUIRK-18`'s note), not only at the next
  step.

## Part G — increment 4: the original computer's own map rules

Written by T36a (the movement half, §54 to §59) and T36b (the rest, the drafts, the cut), both
2026-12-21 (decisions 27 and 81). Inputs: E12's survey §4.1 Q2 and §5.3; E31's survey §1.2 to §1.4,
§1.9 to §1.11, §3.4 to §3.6, §5.3; `AI-STUB-5`, `-24`, `-25`, `-39`; the engine on `master` a01932e
(T36a) and 21a3231 (T36b); the executable read again at the sites each section names; VCMI 1.7.5.
Quirk candidates A-74 to A-80, all closed at the checkpoint (their ledger rows: §68; A-75
`ADV-QUIRK-72`'s). Each section ends in a recommendation; **the checkpoint's answers
are in §72**, and where one differs from a recommendation it is the answer that holds. Drafts
(applied by T37, 2026-12-22, then deleted): `docs/lanes/adventure/adr-drafts/` `0016-`,
`0017-e12-increment-4.md`.

### 54. The movement rules in short, and how often they matter

Measured with a throwaway print in `Walk::stretch` and `door` (never committed): `h3 ai sweep`,
`base:faithful`, difficulty 3, the 160 shipped maps (40 of them for 28 days, 120 for 56): 36 820
computer turns, 1 254 012 stretches (a move from one place to the next), 1 209 of them flights.

| Rule | The original | The engine today | Met in the 160 games | Recommended |
|---|---|---|---|---|
| The fog (§55; row 9, A-74) | a computer's step tests no fog | a stop on an unexplored tile refused; the walk ends, the points 0 | 72 stretches (56 flights, 16 walks) | copied, a flag of its own |
| A flyer's guard (§56; A-75) | met only where the flight is to end | met at every place the walk stops to plan again | 13 flights | copied by one new command |
| A step not paid in mid-flight (§57; A-76) | the flyer stays over the water or the obstacle | the flight not made, the points 0 | 5 flights | not copied, a ledger row |
| Dimension Door (§58; row 4, A-77) | no movement points taken or asked for | 300 taken, 200 at Expert | 76 casts, every one accepted | copied under AI-QUIRK-1 |
| A boat from afar (§59; row 3) | at an own Shipyard only | the same | — | nothing to build |

The wiki and VCMI 1.7.5 describe none of the five for the original's computer (E31's survey §5.3;
VCMI moves its AI by its human rules), so each rests on the reading; the human's side of each
stays as built.

### 55. The fog (row 9; A-74; `AI-STUB-24`'s first part)

- **The original.** The fog lives in the search alone. `pathfinder_fog_test` (0x4B25D4 to
  0x4B263C): an unexplored tile is a flight's only for a human; for a computer only when the step
  comes from an unexplored tile and the player owns a town. The step itself asks nothing:
  `ai_hero_step` 0x42FC50, `hero_move_step` 0x4805E0 and `hero_step_allowed` 0x481BE0 hold no test
  of the explored bit for the move. So a computer's hero walks, or lands, wherever its search
  found a place.
- **The engine.** The search is ported (`SearchFog::Computer`, CPU-PTH-*). `MoveHero` refuses a
  stop on a tile unexplored when the command is given (ADV-MOV-008; `hidden_passage` gives a pass
  alone), and `Walk::stretch` ends the walk before asking. A walker reveals as it goes, so its
  next tile is nearly always explored (16 of 1.25 million were not; their cause was not traced);
  a flight's far shore often is not. `Walk::stretch` also refuses a flight that only *crosses*
  hidden tiles, which `faithful` allows (`ADV-QUIRK-15`): 3 of the 56 flights.
- **The rule.** For a player whose seat is no human's, under the flag, a move is checked as if
  every tile were explored: the mode `Fog::Revealed`, which `passage` has already, and
  `check_step` without its explored test. Terrain, objects, prices, reveals and events stay.
- **Security.** Accepting or refusing such a move tells what a hidden tile holds. So the seat's
  mark decides (`Seat::human`, the server's own, as for the bonus of ADV-MOV-014), never a
  payload, and **the listing and the reachable tiles do not change**: whoever plays such a seat
  from outside (an RL agent on a computer-only colour: `h3-sim`'s env keeps the setup's flags and
  clears only a hosted computer's; corrected by T36b) chooses from the listing and learns nothing.
  The fair variant searches with the human's fog and never asks for such a move.
- **Recommended:** copied, with a flag of its own (a computer-only ability, so fairness by E09
  decision 323), on in `faithful`, off in `strict-fixed`, where the walk ends as today. Other
  choices: under AI-QUIRK-1's flag; not copied (72 walks in 160 games stay cut short).
- **Built at T38** (ADV-MOV-015): the explored rule first, then, where it refuses the move,
  `plan_of_a_computer` (`plan_into_the_fog` until T47): the same check for `Side::revealed`, a side that asks no explored layer,
  whatever the way to move. Not the second check alone: the reachable tiles offer a flight over
  hidden tiles as `ADV-QUIRK-15` passes them (down onto an object not visited from above too, which
  an explored tile refuses), and a listed move must be taken as listed (met by the plans' garrison
  test). So a flight that only crosses hidden tiles (3 of the sweep's 56) passes an event on one
  without firing it, where the original's would fire. `Fog::Revealed` went into the side: `Fog` is a flight's alone, a water walk and a boat carry
  none. `Walk::stretch` ends the walk before a hidden tile no more, but where what lies there refuses
  the hero (water an object is visited from, D-46) and in the fair variant, whose world holds only
  a guess of such a tile.

### 56. A flyer's guard at a stop on its way (A-75; `AI-STUB-24`'s second part)

- **The original.** `after_step_guard_check` 0x480090 has a guard attack a flyer (not in a boat)
  only: on its destination (+0x35); on the walk's last step; where the step leaves it 0 points
  (0x481198 raises the last-step flag); where an event stops it (0x4811C0; corrected by T39: a human's
  alone, since `ai_hero_step` passes `hero_move_step` 1 as its fifth argument, 0x42FDF6, which skips
  it at 0x4811B8). At a place with an
  entrance `ai_hero_step` makes the place the destination for that one step (0x42FDA4), so the
  flyer visits there. Anywhere else it may stand beside a monster, plan again and fly on. The
  code tests no seat: a human's flight is the same, and a human who stops one on a guarded tile
  is not attacked either (`ADV-QUIRK-72`).
- **The engine.** The computer's walk is one `MoveHero` a stretch, and each `MoveHero` ends where
  the engine tests the guard. In 13 flights of the sweep it was attacked where the original's
  would have flown on. A place where the walk does not plan again (fewer than 100 points left, or
  a must-go) could be flown over inside a longer `MoveHero`; one where it does needs the stop.
- **The rule needs no asymmetry, only a way to say it:** what the computer does is a human's walk
  stopped at that place. **`AdventureCommand::FlyTo { hero, path }`** (the name to settle): a
  flying hero's move whose end is a stop on the way. Checked and priced as `MoveHero`, its last
  tile a stop with no visit; ended as `walk_stopped` ends a walk (ADV-MOV-013): no guard under
  `ADV-QUIRK-72`, the guard with the flag off, and the guard too when the points left are 0; an
  event on the way as `MoveHero`'s. Refused for a hero that does not fly.
- **Cost:** a command variant on the wire, in the replay format and in the clients' matches; not
  listed, so the env's action encoding stays. The port's `ending` also has to call a place where
  the points run out a guard's end (CPU-WLK-003 reads `last` from the search's costs; not met in
  the sweep).
- **As built (T39, ADV-Q78):** the form above gave a human more than `Walk` and `Stop`: a stop
  beside a monster with too few points to fly on, which no walk has. So the command is
  `FlyTo { hero, path, stop }`, that walk and its stop itself, by construction. The computer names
  its next stretch as the rest of the path (CPU-WLK-003).
- **Recommended:** `FlyTo`, open to every player since a human has the same by `Walk` and `Stop`.
  Other choices: `Walk` and `Stop` themselves (the host would have to drive a computer's walk
  step by step and hand the policy the stop: more commands a turn and more code); left as it is,
  13 battles in 160 games the original does not fight, a ledger row.

### 57. A step not paid in mid-flight (A-76; `AI-STUB-24`'s third part)

- **The original.** The search prices a flight ahead, the step prices itself live, and the two
  differ (the diagonal's window ADV-MOV-005, the drop to 0 of ADV-MOV-006: E31's log, T5f3). A
  step the hero cannot pay sets its points to 0 and leaves it where it is (0x480864), over water
  or an obstacle; the walk's last step may fall there too (0x4302D4). Afterwards the hero can
  leave: `hero_step_allowed` lets a hero on foot step from any tile onto land (0x481DF3), and the
  search agrees (0x4B286D). Only one out at sea with its Fly run out is stuck, until it can cast
  again or a boat comes by.
- **The engine.** A hero on the map stands on a stop: never on foot on water, never on an
  object's blocked tile, and the rest of the engine is built on that. `Walk::stretch` prices the flight before it starts and, when a step is not paid,
  does not fly: the points 0, the hero on its last place. 5 flights in 160 games; no walk's last
  step fell in mid-flight.
- **Recommended:** not copied. No human's hero can reach such a stand, and the hero loses the same day's points either way: an `exploit-fix` row, fixed in every profile, the
  behaviour as built. The other choice: a hero standing anywhere, with its meetings, battles,
  views and picture, for 5 flights in 160 games.

### 58. Dimension Door (row 4; A-77; `AI-STUB-25` lifted)

- **The original.** `ai_walk_dimension_door` 0x430AB0 (its tests and its end read whole again)
  moves the hero by `hero_relocate` 0x41D930, spends the mana and counts the day's cast. It takes
  no movement points and tests none, so a hero left with 0 at a node may still jump. Of the
  grounds it tests Cursed Ground alone, not an anti-magic garrison's. The arrival is the engine's
  (the reveal, no guard, no visit), and the walk ends there: the hero plans again in the second
  pass with the points it kept.
- **The engine.** The walk casts the human's Door: 300 points, 200 at Expert (ADV-SPL-007). All
  76 casts of the sweep were accepted and paid; 7 had fewer than 300 points left.
- **The rule**, in the shape of the computer's Town Portal (TWN-TPT-004,
  `town::travel::computer_portal`, `GameState::check_jump`): for a player whose
  `PlayerSetup::human` is false, under AI-QUIRK-1's flag, Dimension Door asks for no points,
  takes none and passes the anti-magic garrison's test; the spell known, the cost, the casts of
  the day, Cursed Ground, the window and the target stay the human's (a target the walk picks is
  a place on its path, never an entrance). The cast is listed so for such a player, whoever plays
  its seat, as the Castle Gate's and the Portal's forms are.
- **For the ai lane:** the plan prices a Door's leg at 300 or 200 (survey E31 §5.5 #58) though the
  jump takes nothing: a slip of the original's plan, kept as ported (AI-Q57).
- **Recommended:** copied under AI-QUIRK-1 with a ledger row and no flag of its own, as
  `TWN-QUIRK-38` (decision 323: a slip in the computer's own computation of a human's action).
  Other choices: a flag of its own; not copied.
- **Built at T38** (ADV-SPL-007): `AdventureState::computer_door` is the one test, the adventure's
  for the points asked and taken, the game's for the anti-magic garrison (`GameState::check_cast`,
  `cast_targets`, `check_cast_ready`). The fair variant casts the Door only where a human's cast
  would be taken (points left, no such garrison); a computer's seat pays nothing for it either way,
  the rule being the seat's.

### 59. A boat from afar (row 3): nothing to build

`ai_boat_create` 0x430F80 looks for the marked tile among the towns of the hero's owner, then in
the owner's own list of map Shipyards (player +0x90); `set_shipyard_owner` 0x4C6A30 takes a lost
Shipyard out of the old owner's list, so the list never holds another player's or an unowned one.
The marks (`ai_hero_turn`) and the price (`ai_boat_purchase_cost` 0x431160) read the same list. The
engine's `BuildBoat` builds at an own or an ally's Shipyard without a visit, for the human too
(ADV-SHY-003), and the port uses it (CPU-WLK-006). So decision 27's "at another's or an unowned
Shipyard" has no reading behind it, and row 3 is no asymmetry: it closes with this section.

### 60. The other rules in short, and how often they matter

Measured by T36b as §54 (a throwaway print in a worktree, never committed; `h3 ai sweep`,
`base:faithful`, difficulty 3, the 160 shipped maps for 56 days: 41 664 computer turns, 17 029
sides of battles, no problem) and by a census of the maps' 371 placed, random and imprisoned
heroes.

| Rule | The original | The engine today | Met | Recommended |
|---|---|---|---|---|
| The patrol (§61; row 6, A-78) | a placed computer hero keeps inside its radius, 0 never moves | the map's byte read and dropped | 17 heroes on 10 maps (radius 0: 6; 1 to 10: 11; as T40 counted them: T36b's 16 on 9 left `Tutorial.tut` out), every one on a computer-only colour; one prisoner | copied, no flag |
| An ally's hero met (§62; E31's twelfth rule, A-79) | exchanges as with its own, both ways | gifts alone; the policy leaves at once | 1 meeting in 160 games (the shipped teams) | copied, a flag of its own |
| A computer's side always loose (§63; A-80) | the tight formation is a human's alone | the hero's formation, whoever owns it | 2 of 17 029 sides, one shipped hero | copied under AI-QUIRK-1 |
| The Black Market's price (§64; row 7) | at most one unit less than the human's | the human's | 805 choices at a stock | copied under AI-QUIRK-1 |
| An explorer's 50 points (§65) | +50 a day for the kind 2 | built (ADV-MOV-014) | — | nothing to build |

### 61. The patrol (row 6; A-78; `AI-STUB-5` lifted)

- **The original** (read again whole at each site). `placed_hero_setup` 0x4D8B30 keeps the map's
  byte as the radius (+0x46) and, unless its top bit is set (0xFF: none), the hero's tile as the
  centre (+0x44, +0x45: column and row, no level; 0x4D8B9F to 0x4D8BC4), after a hero right of a
  town's entrance has moved onto it (0x4CAE95), a prisoner's too. Only the computer's code reads
  it, at five places:
  1. `ai_next_hero` 0x526A90: a hero without a patrol plays before one with (0x526B42);
  2. `ai_hero_turn` 0x5261F0: at radius 0 the points are 0 and the turn ends (0x526267), after the
     visit of the town it stands on;
  3. `ai_hero_search_and_walk` 0x5267B0: the search's bound at most 200 × (columns plus rows from
     the centre, plus the radius), the doubling's cap too (0x526812 to 0x526860);
  4. `ai_hero_candidates` 0x42EDD0: a destination, the Grail's tile too, only inside the patrol
     (`hero_patrol_allows` 0x4E56E0: the hero's level, columns plus rows at most the radius);
  5. `ai_hero_reach_claims` 0x42F570: a colleague claims only tiles inside its own patrol.
  The path to a destination may leave the patrol, and the step off an entrance tests none.
- **A-78.** Nothing clears a patrol but a new game (`hero_reset` 0x4D8720 is its only other
  writer): a patrolling hero beaten and hired again, by any computer, still keeps to its old
  centre, and at radius 0 stands in the town that hired it. The hire's prospects
  (`ai_town_hero_prospects` 0x431BD0) read the same candidates, so such a hero is rarely hired.
- **The other sources.** VCMI 1.7.5 (`CPathfinder.cpp`, `initializePatrol`): the map's radius, a
  non-human owner's hero alone, columns plus rows, 0 locked; it bounds the **path**, not the
  destination, and takes no teleporter. The wiki is silent (bug 1696, E31's survey §5.3).
- **The engine.** The import keeps the byte as `HeroSetup::patrol` and `PrisonerSetup`'s
  (`Option<Patrol { centre, radius }>`, the centre the hero's tile as built); the static map holds
  a table by `HeroId`, sorted, as it holds the seats' kinds: **a patrol never changes**, so the
  state gains no field and A-78 follows by itself (a hero's `HeroId` stays its own through a
  defeat and a hire). `AdventureState::patrol(hero)` reads it. The table enters the map's content
  hash only when it is not empty, so one golden moves (`adventures-of-jared-haret-s1`), no
  version. The owner alone sees its hero's patrol (`OwnHeroView::patrol`), which the player's
  world needs for the fair variant.
- **No rule of the engine reads it:** no command is refused or left out for a patrol, as in the
  original, where the planning alone keeps to it. A human who takes the seat over, and an agent on
  it, moves the hero freely.
- **The policy** (`cross-lane` ai): the five places (CPU-TRN-003, -004, CPU-PLN-002, -003, -008,
  -009), `POLICY_VERSION` next.
- **Recommended:** copied, with no flag: it is the map's data. A-78 a `preserve` row. The other
  choice for A-78: the patrol ends with the hero's first defeat, a field in the state and its hash
  for a case no sweep met.

### 62. The exchange with an ally's hero (E31's twelfth rule; A-79; `AI-STUB-39` lifted)

- **The original.** `visit_hero` 0x4A2800 tests the team alone; for a computer visitor it calls
  `ai_meeting` 0x525DC0, whoever owns the other hero, a human ally too. The hero of the larger
  primary sum takes the other's army by its plan (0x525DE5; equal sums: none), then the artifacts
  are offered from the visitor to the other and back. A human visitor gets the exchange screen,
  where an ally's hero takes gifts only (GAM-TEM-003, D-82).
- **The other sources.** VCMI's AI refuses by choice ("Do not attempt army or artifacts exchange
  if we visited ally player", `AIGateway::heroExchangeStarted`); the wiki has nothing on it. So
  the rule rests on the reading, read twice (E31 T4b, T36b).
- **The engine.** The one owner rule (ADV-GAR-003, `Held::Ally`) and `check_gift` refuse
  everything but gifts with `AllyHero`; the policy leaves (`Meeting::start`).
- **The rule.** While a meeting is open, for a visitor's owner whose seat is no human's
  (`GameState::human`, never a payload), under the flag, the ally's hero counts as its own for the
  army commands and the artifact moves between the two heroes and within each: takes, merges and
  swaps too. A hero's last stack still never leaves it (ADV-ARM-002). Refused as today: the ally's
  formation, tactics flag, dismissals and assemblies, which the original's exchange does not touch.
  The listing follows the check, whoever plays the seat. Every change is told to the ally as now.
- **The policy:** `Meeting::start` without its ally branch: the same errand as with its own hero.
- **Recommended:** copied, with **a flag of its own** (a computer-only ability, fairness by E09
  decision 323), on in `faithful`, off in `strict-fixed`, where the policy leaves as today. Under
  `faithful` a computer ally may then empty a human ally's hero but for one stack, as in the
  original. Other choices: only between computer allies (a human ally's hero left at once); not
  copied.

### 63. A computer's side always loose (A-80; closes `ADV-QUIRK-8`'s open point)

- **The original.** `battle_war_machine_stacks` 0x463600 takes the tight table only when the side
  has a hero with the bit set (0x463673) **and** its player is human (0x463679). VCMI reads the
  hero's formation whoever owns it, and starts every hero loose.
- **The engine.** Each side fights in its hero's formation. A computer's hero is tight only when
  the map says so (`ADV-QUIRK-8` keeps the map's, where the original starts every hero loose), or
  when a human set it before handing the seat over: the policy never sets it.
- **The rule.** In `GameState::start_battle` a side whose `human` flag is false gets the loose
  formation, under AI-QUIRK-1's flag. It reaches one shipped hero (Unholy Quest's, a computer-only
  colour, patrol 0). An agent on a computer-only colour then sets the tight formation in vain
  under `faithful`; on a colour a human may play it keeps it.
- **Recommended:** copied under AI-QUIRK-1, in the ledger row of §58's Door (one row for the
  original computer's slips in the map's rules, as `TWN-QUIRK-38` is for the town's). The other
  choice: not copied, `ADV-QUIRK-8`'s row closed with "whoever owns it".

### 64. The Black Market's computer price (row 7)

- **The original.** `ai_black_market_visit` 0x5243F0 buys by `ai_buy_stock_artifacts` 0x524400
  with five Marketplaces at `ai_artifact_market_price` 0x524550: the price of `TWN-QUIRK-38`'s
  T-45, the human's or one unit less. The computer never trades at a Trading Post.
- **The engine.** All is built (`MarketParams::computer_artifact_price`, `MarketWindow::trader`,
  the policy reading the window's trader); `market_window` gives every map market the human's.
- **The rule.** `Trader::Computer` in a Black Market's window for a player whose `human` is false,
  under AI-QUIRK-1's flag: `town::market::trader`'s test, asked by the game. A Trading Post's
  window stays the human's for everyone, as there is no original to copy.
- **What it changes:** of 805 choices asked at a stock (a window asks again after each purchase, a
  later visit too), 406 buy the same artifact for one unit less, 19 choose another, and 114 buy
  where at the human's price nothing is bought (the treasury, or the purchase's worth, one unit
  short); 266 buy nothing either way. So the unit matters: about a quarter more purchases.
- **Recommended:** as decided for the town's merchants (E09 decision 323): a slip under
  AI-QUIRK-1, no flag of its own, in §63's row.

### 65. An explorer's 50 points: nothing to build

Read and built by E31 T5h (ADV-MOV-014: +75 on Expert and Impossible, +50 more for the kind 2, the
explorer; `AI-QUIRK-6`'s colours). The wiki's "50 more movement points" is that term. Decision
27's row closes with this section.

### 66. The inbox's other calls

- **A split into an ally's empty slot** (GAM-TEM-003's agent's call). The original's split mode
  refuses it onto a computer ally's hero, and allows it in a hot seat for the viewer's team
  (`swap_army_click` 0x5AF4C4 to 0x5AF551); a human reaches the same end in two moves (split in its
  own army, then give the stack). **Recommended:** the call stays; GAM-TEM-003 says why.
- **`DecisionView::Exchange` names its garrison by object index**, as `ArmyRef::MapGarrison(index)`,
  `ExchangeOpened`, the exchange's `StackChanged` and the replay's lines do. The index tells its
  visitor how many objects lie before the garrison in the map's order, no place and no kind.
  Recommended: kept, written into `docs/06-security.md` as the one exception. **The user:
  removed** (decision 88; T44). A player has one exchange open at a time, so the reference needs no
  name: **`ArmyRef::MapGarrison`** means the garrison of the actor's open exchange. The game keeps
  the index in its own decision (`Decision::Exchange`, hashed as today) and hands it to the
  adventure's `manage` beside the command; the view, the two events and the wire lose the field
  (the garrison stays named by type and anchor); the replay writes `m:<slot>`; the policy's `Bar`,
  its memory's encoding and `choose_fair`'s mapping back lose the index (ADR-0030 point 14's "the
  only object index a command holds" goes), and the map client's `Whose` with them. Behaviour
  unchanged: the same checks, refusals and states. *As built (T44):* the index is handed in as a
  variant of what an open decision puts beside the player's armies, `h3_adventure::Beside`
  (`Nothing`, the dialog's `Group`, the exchange's `Garrison(usize)`; T41's `Ally` joins them),
  built by `GameState::beside`; the refusal of a second garrison is gone with
  its name, and in a meeting with an ally's hero a move from a map garrison onto its stack is
  `AllyHero` whatever the garrison holds (`DecisionOpen` before when the creatures were alike).
- **The two CI cases of 2026-12-21** (the hygiene property, the take-over): classified and closed
  by T36b (`adventure/e12-hygiene-walk`, `QUEUE-ARCHIVE.md`): no leak, no engine bug.
- **Left for a build task** (§70, T43): the three seeds of `h3-map`'s properties of 2026-12-07 that
  still fail (`cc aac79f7c…`, `cc 642435f4…` with `cc fdeb5789…`, `cc f04b866f…`), and the four
  regions of `setup.rs`' Catapult wear that only other crates' tests run.

### 67. The layered step's tuning (decision 29 (b))

`expand_layered` asks the generic `AdventureState::passage` at each of its eight steps, about 290
instructions a call; the walkers' loop tests its steps inline and costs half as much a node
(survey §5.3). The lever: the common cases inline (an explored land tile with no object, plain
water for a flight), `passage` for the rest, the ties' order kept. One narrow side task by the
loop rule (AGENTS.md) and the skill `homm3-bench-regression`, against a built `master`:
`reach-lifted-xl-144` (aim: −20 %), `random-play-duel-36` (−15 %), `random-play-sea-36` (−12 %),
`reach-xl-144` unmoved. The same reach, paths and prices: no replay moves. The inlined test reads
the same explored grid, so `Fog`'s three modes stay with `passage`. Under half the aim it is closed
with its numbers (E12's exit criterion 6).

**Built at T42** (`E12-log.md`): −56 %, −40 % and −38 %, `reach-xl-144` −0.00 %. Not a test inline at
each step, as this section has it, but once a tile (`Ground` in `reach.rs`), since the profile
showed that three steps in four could improve nothing: what the tile is says which one node the step
could make, and the most points it could leave are known before anything is read.

### 68. Versions, rule ids, stubs, quirks, replays

Each version is `master`'s next at the design (21a3231: core v56 with 94 quirk positions, adventure
part v37, adventure state hash v36, game state hash v51, map import v41, adventure replay format
v41, action encoding v31, protocol v150, `POLICY_VERSION` 32); a lane that bumps one first moves
the number, never the change.

| What | Change | Task |
|---|---|---|
| core ruleset hash | positions 95 and 96: `quirk.adventure.computer_moves_into_the_fog` (`QuirkFlag(94)`, `ADV-QUIRK-89`) and `quirk.adventure.computer_takes_from_allies` (`QuirkFlag(95)`, `ADV-QUIRK-90`), on in `faithful`, off in `strict-fixed`; `faithful` re-hashed, v56 kept | T37 |
| map import | v42: a hero's and a prisoner's patrol | T40 |
| adventure replay format | v42: `FlyTo`; v43: the exchange's `m:<slot>` | T39, T44 |
| protocol | the server lane's next at each: `FlyTo` (T39), the own hero's patrol (T40), the exchange without an index (T44) | T39, T40, T44 |
| `POLICY_VERSION`, the memory's encoding | the ai lane's next at each change of the policy, of the kept errand's bars | T38 to T41, T44 |
| state hashes, adventure part, action and observation encodings | none: no new state, no pack data, `FlyTo` not listed; the patrol table in the map's content hash only when not empty | — |

- **Rule ids** (proposed): ADV-MOV-015 (a computer's move into the fog), ADV-MOV-016 (`FlyTo`),
  GAM-HER-007 (the patrol). Amended: ADV-MOV-008, ADV-MON-006, ADV-SPL-007, GAM-TEM-003,
  ADV-GAR-003, GAM-BAT-001, ADV-MKT-002 and -007, and the ai lane's CPU rows (CPU-WLK-003 and the
  Door's, CPU-TRN-003, -004, CPU-PLN-002, -003, -008, -009, CPU-ANS-009, -010).
- **Stubs:** `AI-STUB-25` closed (T38), `AI-STUB-24` narrowed (T38) and closed (T39), `AI-STUB-5`
  closed (T40), `AI-STUB-39` closed (T41). None new.
- **Quirks** (`quirks-adventure.md`): `ADV-QUIRK-89` the fog (A-74), `-90` the ally's hero (A-79),
  `-91` the flyer stranded in mid-flight (A-76, `exploit-fix`, no flag), `-92` the original
  computer's slips in the map's rules (A-77 the Door, A-80 the loose side, row 7's price;
  AI-QUIRK-1's flag), `-93` the patrol kept past a defeat (A-78, `preserve`). A-75 is
  `ADV-QUIRK-72`'s. Next 94; next candidate A-81.
- **Replays:** T37 patches every golden's `ruleset_hash`, the bots' `engine.core` and the server's
  pin; T40's import version patches the headers and re-records `adventures-of-jared-haret-s1`.
  The goldens of a computer's turns move where a rule meets them (re-recorded by the skill). T44
  rewrites the exchange's lines of the `e08-garrisons-36` goldens, no hash with them. New:
  one golden with a flight ended by `FlyTo` beside a monster and a patrolling hero.

### 69. Security lines (`docs/06-security.md`; applied by T37)

- **Every rule of this increment for a computer reads the server's own mark of the seat**
  (`Seat::human`, `GameState::human`), never a payload; a client's seat is human. A take-over
  ends them at once, a hand-over starts them.
- **A computer's move into the fog** is checked against the true tile: its acceptance or refusal
  tells the seat's player what the tile holds. Neither the listing nor the reachable tiles offer
  such a move, so only a policy that reads the whole state asks for one.
- **`FlyTo`** is checked as `MoveHero` and tells what it tells; it names no object and adds no
  refusal that reads a hidden tile.
- **A hero's patrol** is its owner's alone, as its marks.
- **A computer's exchange with an ally's hero** names the two heroes of the open meeting, by the
  trusted actor; the ally's owner is told each change of its hero as its own, never the meeting.
- **No index in a view** (§66, decision 88; the line applied by T44): an open exchange names its
  garrison by type and anchor, its commands and events by the exchange itself.

### 70. The cut: the tasks, `cross-lane` work, the inboxes

| Round | Task | Content |
|---|---|---|
| 1 | **T37** | `shared/e12-t37`, `cross-lane`: the drafts applied (ADR-0016, -0017, a line in ADR-0030), §69's lines, the glossary (patrol, flight stop); the two flags, the re-hash of every lane's goldens' headers, the bots' records and the server's pin; the ledger's rows 89 to 93 |
| 2 | **T38** | The computer's moves (§55, §58): `MoveHero`'s check for such a seat, the Door's computer form, `Walk::stretch` and `door`; `AI-STUB-25` closed, `-24` narrowed (`cross-lane` ai) |
| 2 | **T39** | `FlyTo` (§56) and the stranded flyer's test (§57): the command, its plan's end, the wire, the replay format, the clients' matches, the walk's use; `AI-STUB-24` closed (`cross-lane` server, ai, the client lanes) |
| 2 | **T40** | The patrol (§61): the import, the setup, the map's table, the own view and its wire, the policy's five places; `AI-STUB-5` closed (`cross-lane` ai, server) |
| 2 | **T41** | The meeting with an ally's hero (§62), the loose side (§63), the Black Market's price (§64); `AI-STUB-39` closed (`cross-lane` ai) |
| 3 | **T42** | The layered step's tuning (§67) |
| 3 | **T43** | The small fixes (§66): the three seeds of `h3-map`, the four regions of `setup.rs` |
| 3 | **T44** | The exchange without an index (§66, decision 88): `ArmyRef::MapGarrison`, the view, the events, the wire, the replay's lines, the policy's bars, the map client's match (`cross-lane` ai, server, map-client) |
| 4 | **T45** | The audit: §71's criteria, increment 4's and E12's; the sweep again; the ADRs and the security doc as built; increment 4 and E12 closed (`shared/`: the README, the backlog) |
| 4 | **T46** | From the audit (decision 92): a specialist's upgrade away from a town, `TWN-STUB-32` (GAM-MAN-004; `cross-lane` server, ai, the clients' matches) |

T37 first, T45 last; the rest in any order, but T42 after T38 and T39 (they touch the passage) and
T44 after T39 (the replay format). Each
of T38 to T41 benches `computer-turns-towns-36` once against `master` (the policy's hot path) and
sweeps the maps its rule was met on.

**The inboxes:** the ai lane (T38 to T41: its stubs, its CPU rows, `POLICY_VERSION`; the fair
variant asks for none of the computer-only abilities, since it plays by a human's rules), the
server lane (T39, T40, T44), the map-client lane (T39: a match arm, nothing to draw; T44: `Whose`),
the town lane (T41: `trader`'s test shared; T44: the reference it agreed to, E09 decision 67).

### 71. The exit criteria

**Increment 4's:**

1. Every row of decision 27 is copied as §55 to §64 decide, or closed with its ledger row or its
   reason: `AI-STUB-5`, `-24`, `-25` and `-39` gone, no stub of E12 left.
2. Each copied rule is keyed on the server's mark of the seat and tested four ways (a computer's
   seat and a human's, `faithful` and `strict-fixed`); no human's command, listing or price moves:
   the goldens without a computer's turn keep every hash but the header's.
3. `h3 ai sweep` over the 160 maps, as §54 and §60 measured: no stretch cut by the fog, no guard
   fought at a flight's stop, no Door paid for, no patrolling hero's destination outside its patrol,
   no problem in the sweep's report.
4. No view tells more than §69, tested per viewer; no view, event or command names an object by index.
5. The tuning inside its aim, or closed with its numbers.
6. The gates of E12's criterion 7.

**E12's own** (the epic's list), checked by T45: 1 the census of `original_data`; 2 and 3 as
increments 2 and 3 closed them, their tests still in place; 4 `docs/stubs.toml`; 5 the queue's inbox
empty of T1's notes and under 15 KB; 6 survey §5's notes, each with its commit or its numbers; 7 the
gates of the four increments.

### 72. Risks and the checkpoint's answers

- **The checkpoint's answers** (ADV-Q76, the user, 2026-12-21; two rounds of four;
  `QUESTIONS-ANSWERED.md`): the fog copied with its own flag (decision 82, §55); `FlyTo` built (83,
  §56); the free Door under AI-QUIRK-1, the stranded flyer not copied (84, §57, §58); an ally's
  hero exchanged with, its own flag (85, §62); the patrol copied without a flag, A-78 preserved
  (86, §61); the Black Market's price and the loose side under AI-QUIRK-1 (87, §63, §64); the
  exchange's index removed (88, §66, against the recommendation: T44 added, the audit T45); the
  cut, the drafts and `cross-lane` as written (89). Told, not asked (90): the boat from afar and the
  explorer's points closed (§59, §65), a split into an ally's slot stays a gift, a Trading Post's
  trader the human's (§64, §66).
- **After the audit** (the user, 2026-12-22): `FlyTo` as built (decision 91, §56), `TWN-STUB-32` built
  as T46 (92), the last six tasks in one pull request (93).
- **`faithful` moves for every computer's game:** the core's hash once (T37), the policy's version at
  each task. The ai lane's traces of the original (E31 T5d) are compared again after T38 to T41
  (done by T45: the engine's side unmoved).
- **An agent on a computer-only colour** plays under the computer's rules in `faithful` (the free
  Door, an ally's army, no tight formation), as it already has the computer's market. A training
  setup that wants a human's rules sets the seat's flag, which the setup gives.
- **Other lanes** may take a quirk position, the protocol's or a format's number first: `master`
  merged before each task, the numbers the next free.
