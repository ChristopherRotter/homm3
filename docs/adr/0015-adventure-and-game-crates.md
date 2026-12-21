# ADR-0015: Adventure and game crates, ruleset parts and the import boundary

- Status: Accepted (2026-10-10)
- Date: 2026-10-09
- Deciders: user + adventure lane (refinement 2026-10-07/08, decisions 2–4 of the epic; ADV-Q1,
  ADV-Q2)

<!-- Decisions only. The reasoning is in docs/epics/E08-adventure-map.md (decisions 2-4 and the
     review's corrections). Longer than 80 lines because it covers decisions 2-4 at once and E09's
     towns (ADR-0028). -->

## Context

E08 builds the adventure map on real `.h3m` files and needs players, turns and a calendar from
its first increment. ADR-0005 forbids edges between domain contexts; a map file is untrusted
input that must not build a state no sequence of commands could build (`docs/06-security.md`,
"Untrusted files"); `h3-content` and `h3-pack` stay with the battle lane until E04b closes.

## Decision

1. **Four new crates.**

   | Crate | Layer | Logic | Holds |
   |---|---|---|---|
   | `h3-adventure` | domain | yes | the adventure context: map, heroes on the map with their armies, movement and pathing, objects, fog of war; its ruleset part and that part's compiler |
   | `h3-game` | application | yes | the whole game: its setup and state, players, turn groups, calendar, RNG streams, command routing, projections across contexts; from increment 3 the battle seam with `h3-heroes`' translations |
   | `h3-map` | adapter | no | `.h3m` read (raw model) and the import into setup types; the writer after E04b |
   | `h3-pack-adventure` | adapter | no | `packs/*/adventure.toml` → `h3-adventure`'s definitions |

   `h3-game` is the first application crate and a logic crate (`no_std`, `check-arch` purity,
   the 100 % coverage gate). It depends on shared and domain crates, adding a domain edge when
   an increment needs it (`h3-adventure` now, `h3-battle` at increment 3), and on the hero model
   `h3-heroes`. No domain crate depends on another or on `h3-game`; `h3-heroes` is no longer a
   domain crate but the hero model in the `shared` layer, as `h3-content-battle` (ADR-0013 point
   2), so `h3-adventure` depends on it too; adapters may depend on `h3-game`.
   **E09's increment 1** (towns; E09 decisions 2, 3; ADR-0028 point 1): two more, `h3-towns`
   (domain, logic) and `h3-pack-towns` (adapter, `packs/*/towns.toml`); `h3-game` depends on
   `h3-towns`. The import's towns are `h3-map`'s `src/import/town*`, the town lane's.
2. **Ruleset parts.** A game's rules are the core ruleset (`h3_content::Ruleset`) plus one
   compiled part per context, each immutable, `Arc`-shared, with its own canonical hash and
   version. A part references core entities by handle, and its source references them by key
   (context data hangs off the core entity). Pack folders get one file per context
   (`core.toml`, `battle.toml`, `adventure.toml`); increment 1 adds `adventure.toml` beside
   the pack's file, hand-written source the harvester never touches (E08 decision 10).
   `h3-game`'s `GameRuleset` bundles the core ruleset and the parts; replay headers and the
   server's manifest record every part's hash. **E09** adds a third context part, the **town
   part** (`TownRuleset`, ADR-0028 point 5): a pack folder holds `core.toml`, `battle.toml`,
   `adventure.toml` and `towns.toml`, and `GameRuleset` bundles the core and the three parts.
3. **The content split waits for E04b.** Until it closes, adventure crates use only the core
   items of `h3-content` (keys, packs, resources, factions, terrain ids, creature identity, cost
   and speed, hero types, artifact and spell identity, quirks and profiles). The split into
   `h3-content` (core) and `h3-content-battle`, the matching split of `h3-pack`, and the
   writer's move from `h3-formats` into `h3-map` are one `shared/` + `cross-lane` refactor with
   the battle lane paused. No `h3-content-adventure`: the adventure definitions stay in
   `h3-adventure` until a consumer outside it needs them.
4. **The import boundary has three stages, each with one job.**
   - *Parse* (`h3-map`): bytes → raw model, faithful to the file's version (RoE, AB, SoD),
     without ruleset handles; typed errors, no panics; property-tested on arbitrary bytes
     (stable; `cargo-fuzz` later, the user 2026-10-10). Input bounds are configured
     limits: by default the largest map the supported versions allow (144×144, two levels,
     eight players), with caps on counts and string lengths that T3 sets from the shipped maps.
   - *Import* (`h3-map`): raw model + rules → `h3_game::GameSetup`. Maps the format's codes to
     content keys and handles; draws nothing (random placeholders stay placeholders, resolved
     by `h3-game` from a setup stream, ADR-0017); rejects what the
     current increment cannot represent with a typed `Unsupported` error (in increment 1: a
     random hero, a hero generated at a main town; both lifted by E09, below). Checks no game
     invariant.
   - *The import from E09's increment 1* (towns and starting heroes; E09 decisions 6, 8, 9, 12 to
     14). It still draws nothing and checks no game invariant:
     - **Towns** (classes 77 and 98) become two setups: `h3-towns`' town setup (a fixed faction,
       or a random town's rule with its alignment and owner; the built and forbidden buildings as
       the map gives them, or the standard set with the map's Fort flag; the events; the name)
       and the adventure's town object (its template, owner and garrison; ADR-0016 point 1),
       joined by the town's `TownId`. A random stack in a garrison stays a placeholder of its
       level and upgrade. An alignment byte from 8 to 254 is an invalid map, a typed error (T-1,
       E09 decision 12), as an owner colour nobody plays.
     - **Players:** each player's setup gains its **allowed factions** (the map's set; an
       RoE-format map's player whose eight are all allowed also Conflux when the ruleset has it,
       E09 decision 14), its **faction choice** (the map's default: the one allowed faction, else
       Random), its **starting-hero pick** (none from the map), its **main town** (the header's,
       as the town's entrance tile) with whether it **generates a hero**, and its **random-hero
       flag**. Whoever seats the players may change the choice and the pick before the game is
       built, as the human flag (E09 decision 6: the seam with E10's scenario setup); the game
       validates them (ADR-0017 point 1).
     - **The random hero** (class 70) is a hero placeholder with its owner and the rest of its
       body as a placed hero's (E09 decision 8); **the main town's hero** is the game's when the
       main town generates one. Neither is `Unsupported` any longer.
     - **A hero on a town's blocked tile** right of its entrance is moved onto the entrance (the
       original's `placed_heroes_setup`, VCMI's "H3M format quirk"; TD-6 by the reading, E09
       decision 13); elsewhere on a town's blocked tiles it stays `Unsupported::HeroInTown` (none
       on the shipped maps). From E09 increment 7 (TWN-SET-010 amended; E09 decision 240;
       `TWN-QUIRK-25`; design note `E09-design.md` §132), **a hero (not a prisoner) placed on, or
       right of, the entrance of a town owned at the start by a player not of the hero's team**
       (the map's teams) makes the map `Unsupported` (a new reason, T67b names it): the
       original's step onto such a hero opens the town for the mover's team, no battle (T-29,
       E09 decision 236 (2)), an exploit the engine does not import. No shipped map places one
       (survey `E09-hero-buildings.md` §1.7, the census). A hero on, or right of, a **neutral**
       town's entrance stays as today (moved onto the entrance, the town's visitor; the
       original's and the engine's siege against it, no exploit), as does one of the owner's
       team. Wherever the state still arises (a crafted save, a guard battle's aftermath), the
       adventure's fallback holds (ADR-0016 point 3: another team's hero on a player's own
       town's entrance is no visitor). The refusal reads the map's records alone, as the
       import's other `Unsupported` cases, and draws nothing.
     - **The Grail and the Obelisks** (from E09 increment 8; TWN-HBL-002, TWN-GRL-001; E09 decisions
       283, 287 call 5; design note `E09-design.md` §141 call 5, §143): **class 36** (the Grail
       object) is read into the setup (`MapSetup::grail`, the static map's input that reaches the
       adventure as `AdventureSetup::map`; E09 T77b, TWN-Q48): its anchor and the low byte of the
       file's radius, **the last in the file winning** (survey `E09-travel-grail.md` §6); **no
       object is placed** (today an untyped footprint; batch TWN-8's TWN-8-5, E09 T75: the object
       leaves nothing on its tile, walkable). The import still draws nothing: the place is drawn at
       the new game, on the setup stream after its other draws (TWN-GRL-001, call 6; ADR-0017).
       **Class 57** becomes the adventure part's kind **`Obelisk`** (today an untyped blocker; its
       tiles as its template's; visited from its entrance, no owner; ADR-0016 point 4), numbered by
       the game's new game, not by the import. The map import v33 (the adventure lane's,
       `cross-lane`, T77b). The 160 shipped maps keep importing: the census's 21 Grail objects and
       1 051 Obelisks on 127 maps (survey §1) are the original-data step's checks (T84).
     - **The allowed heroes** are the map's set, an RoE-format map's with the Conflux heroes when
       the ruleset has them (by the packs, E09 decision 14) and never the campaign heroes; SoD's
       disposed heroes give their colour masks.
     - No version is read for a rule: the moat and Conflux follow the packs (E09 decision 14;
       ADR-0023 point 2).
     - **From E09 increment 9** (E09 decisions 326, 330; design note `E09-design.md` §163, §169):
       the players' rule above keeps E09 decision 14's trigger (TD-49 recorded: the original adds
       Conflux's bit for the map's random-town flag in every format, which no shipped or generated
       map sets apart from a full set) and gains: **an RoE-format map's player none of whose eight
       is allowed and whose main town is a Conflux town has Conflux alone** (the original random
       map generator's map from that colour's Conflux choice, RMG-QUIRK-32; decision 326), where
       E14 T7e's addition gave Conflux to any such player; map import **v38** (T87). **The town
       tables by edition** (decision 330, the tree): the import's and the writer's dwelling, horde
       and building tables per edition (`TownFormat`), RoE, AB and SoD each 7 lines of 2 steps; an
       edition with more reads its own table; no import version moves for the tree.
   - *The import's class rule, from E12's increment 1* (ADV-OBJ-012; E12 decisions 23 to 25;
     increment 1's design note `E12-design.md` §7 to §10). Every object of a map imports as
     exactly one of: a **typed** object (the import's table; a subclass its class does not define
     refused, as before); **a hero, a boat or the Grail** (out of the static layer, as before);
     **refused as before** (the hero placeholder `Unsupported`, the dwelling classes 18 and 19);
     **scenery**, a class the adventure ruleset part names scenery (its data, ADR-0016 point 4),
     kept as an untyped footprint that blocks; **a listed blocker**, E12's own classes until their
     increments (15, 27, 37, 83, 215; `ADV-STUB-24`), kept the same way; or **refused**: any other
     class is an invalid map for this ruleset, a typed `ImportError::Class` (E18's O4: an unknown
     class refused, never skipped; CT-60's "dropped" was a blocker in fact, and is now one of these
     outcomes). The (class, subclass) pairs outside the editor's object list are not refused
     (E18's per-format lists, E34, E35); the reader's body kinds per format stay CT-59's (E34,
     E35). The rule reads the map's records and the ruleset alone and draws nothing; the refusal
     is the host's, before any player (`docs/06-security.md`, "Untrusted files"). The 160 shipped
     maps and the generated maps import (the `--with-original-data` census, checked). Map import
     v35 (the Sign typed), v36 (the Sanctuary typed), v37 (the rule).
   - *The quests, from E12's increment 2* (ADV-QST-009, -010, -012, -013; increment 2's design
     note `E12-design.md` §24, §28). Classes 83 (the Seer's Hut, subclasses 0 to 2: its three
     looks) and 215 (the Quest Guard, subclass 0) are typed and leave the listed blockers (15, 27
     and 37 stay, `ADV-STUB-24`). Their
     bodies become the object's contents (`Holds::Quest`, ADR-0016 point 1): RoE's hut an
     artifact byte as an artifacts mission without deadline or texts, AB's and SoD's the type
     byte and its body; a Seer's reward read by its kind with or without a quest, and dropped
     without one. A hero mission names a placed hero by its index among the setup's heroes, or
     since E12 T19 a prisoner (`GameSetup::prisoner_hero`, E12 decision 56: the original stores
     every hero body's identifier, a prisoner's too), a monster mission a wandering monster by its
     object index (as E10's conditions); the game keeps the hero's type and the monster's object
     at the build (ADR-0017). Each artifact an artifacts mission names joins the map's banned
     artifacts after the map's own set, each once (the original bans them at the load, every
     version); a reward's does not. **Refused** (`ImportError::Quest`, the host's, before any
     player): a list with a duplicate, a value past the original's signed reads, the Spell Scroll
     or a war machine in an artifacts mission, a content not the ruleset's (a creature ability as
     a spell included), a player past the map's players; and, the agent's calls at T19, an amount
     that gives nothing (0) and an identifier two heroes or two monsters share (the original's
     searches pick one by an order the engine does not keep). An identifier that names no placed
     hero, prisoner or wandering monster is kept, as the original keeps it: a quest nothing meets
     (E12 decision 47). The original's two loader faults are not reproduced: a map of any number
     of huts loads (`ADV-QUIRK-79`: no Seer's name is drawn), and a creatures mission's counts are
     read pair by pair (`ADV-QUIRK-80`). The generated maps' Seers (`h3_map::generated`) are
     written and read back by the same import (ADV-QST-013; the rmg lane's census at T19). Map
     import v39 (v38 went to E09 T87 meanwhile).
   - *The information objects, from E12's increment 3* (ADV-INF-012; increment 3's design note
     `E12-design.md` §36). Classes 15 (the Cover of Darkness), 27 (the Eye of the Magi) and 37
     (the Hut of the Magi) are typed at subclass 0 (the kinds `CoverOfDarkness`, `EyeOfTheMagi`,
     `HutOfTheMagi`, ADR-0016 point 4), with no body; a subclass past 0 is refused
     (`ImportError::Subclass`, the host's, before any player; none shipped, no quirk: every
     shipped one is subclass 0, so VCMI's link of a Hut to its subclass's Eyes changes nothing).
     They were the last listed blockers: the list goes (`LISTED_BLOCKERS` and the census's
     outcome "listed", `ADV-STUB-24` closed), and a class without a type is a `Blocker` only when
     it is scenery. The census: 173 Eyes on 46 maps, 106 Huts on 44, 105 Covers on 50, the
     survey's exactly; the generator writes none of the three. The writer writes them as plain
     objects (`PLAIN_OBJECTS`: 15 from E12 T27a, 27 and 37 since T10) for the test map
     `e12-magi-36` (E12 T27b, T34c). Map import v40 (E12 T27a, the import typed last: E12
     decisions 66, 68); two shipped maps' goldens moved with it (their objects typed, the types in
     the state hash).
   - *Validate* (logic): `h3-game` builds the state from the setup, checks its own part
     (players, schedule) and hands each context its setup type (`h3_adventure::AdventureSetup`),
     which the context validates as `h3-battle` validates `BattleSetup`. A setup must satisfy
     every invariant that commands maintain (a hero never on a blocked tile, but possibly on a
     visitable one); setup and commands share one check per invariant.
   Setup types are plain owned data, owned by the crate that validates them; no context
   exchanges them, so they are not seams. Tests build setups in code.
5. **Cross-context identities are contract types:** `PlayerId` and `HeroId` in `h3-contracts`
   (ADR-0013 point 1 foresaw `HeroId`), from E09 `TownId` beside them (ADR-0028 point 3).
   Context-internal handles stay in their crates.
6. **Sizes come from data** (ADR-0006 guardrails): map dimensions, levels and player counts come
   from the map, bounded by ruleset parameters, never by constants in logic.

## Consequences

- T2's `shared/` pull request creates the four skeletons, the `arch.toml` edges, the lane
  paths, the two ids in `h3-contracts` (a seam addition no battle code reads), the kernel's
  per-player stream ids (ADR-0017 point 4) and the versions rows. On
  acceptance this ADR amends ADR-0005 (the crates, the first application crate as a logic
  crate) and ADR-0006 (ruleset parts, one pack file per context); `docs/02` §3 and `docs/03`
  follow.
- One validator per invariant: a map cannot start a state that breaks one. The arbitrary-bytes
  property test (later the fuzz target) runs parse, import and validation together.
- After the writer's move, `h3-experiment` (battle) depends on `h3-map` (adventure): an
  adventure change can break the battle lane's build; CI's full verify catches it.
- A replay names its map by content hash and path (a committed fixture, or the server's copy next
  to its journal) plus `h3-map`'s import version; verifying re-imports the map, and an import
  change bumps that version (ADV-Q2). Shipped maps never enter git (ADR-0009).
- E09's increment 1: the map import's version bumps (the adventure lane's, `cross-lane`); exit
  criterion 1's census of the imported maps goes into `docs/formats/h3m.md`; the arbitrary-bytes
  property test covers the towns' and players' new fields with the rest; `h3-map`'s writer (the
  experiment maps' towns of a fixed faction, E04c T5b) gains what E09 needs in `src/writer/town*`.
- E09's increment 7: the map import's version bumps (the refusal; the adventure lane's,
  `cross-lane`, T67b, the next at merge); the census (design note `E09-design.md` §136) keeps
  "no T-29 map" as a check of the original-data step, so no shipped map is refused.
- E09's increment 8: the map import's version bumps (v33: classes 36 and 57; the adventure lane's,
  `cross-lane`, T77b, the next at merge); the census (design note `E09-design.md` §156) checks the
  Grail objects and their radii and the Obelisks per map in the original-data step (T84), so every
  shipped map still imports.
- E09's increment 9: the map import's version bumps once (v38: the RoE Conflux start narrowed; the
  adventure lane's, `cross-lane`, T87); no golden moves (no shipped RoE map holds a Conflux town,
  every generated one has no bit set); the tree's tables by edition move no version (T91c).

## Amendment — R01, the content split (2026-10-13; proposed, for the user to confirm)

Point 3 carried out (BACKLOG R01; detail in `docs/epics/R01-content-split.md`):

1. **The cut.** The core keeps, beside point 3's list, the whole hero content (classes, types and
   specialties, secondary skills, artifacts, their effects: the hero context's vocabulary, which
   `h3-heroes` translates to both seams), the creatures' flags, their abilities outside battle
   (E08 increment 9: a closed core kind beside the growth and flags, first `weekly_resource`,
   read by the game's day, never by the battle; ADR-0017's consequences) and `Formation`.
   `h3-content-battle` holds the battle part: creature battle stats, casts and abilities, the
   spells' battle magic (polarity, effects, counters, dispels, spares, `tests_as`, `summons`),
   obstacle types and the battle parameters.
2. **`BattleRuleset`** is compiled on a core like `AdventureRuleset` (point 2: its own hash, the
   core's recorded beside it) and also keeps the `Arc` of its core and dereferences to it; its
   creature and spell rows carry copies of the core fields the battle reads.
3. **Packs:** each folder holds `core.toml` (with the manifest), `battle.toml` and
   `adventure.toml` (E09: and `towns.toml`, point 2); adapters `h3-pack` (core),
   `h3-pack-battle`, `h3-pack-adventure` (E09: and `h3-pack-towns`).
4. **Owners:** `h3-content` and `h3-pack` are shared paths; `h3-content-battle` and
   `h3-pack-battle` the battle lane's.
5. **Versions:** core ruleset hash v43, battle part hash v1, pack format v35, battle replay
   format v22; the server's manifest and offers carry both hashes (protocol v21).

## Alternatives considered

- Players, turns and calendar in `h3-adventure` (the first proposal): every later context
  (towns, heroes) would depend on it; the user reversed it.
- An `h3-content-adventure` crate now: no consumer outside `h3-adventure`; the split can
  extract it later.
- Setup types in `h3-contracts`: they cross no context boundary, and every change would stop the
  line in every lane.
- An import that builds state directly: a second set of invariant checks beside the commands',
  and a map could build what play cannot.
- Ids local to each context, mapped by `h3-game`: a mapping table in every projection and seam
  for no gain.
- A replay that embeds the setup or the map file's bytes: every replay carries the whole map (up
  to 41 472 tiles); an embedded setup returns only if saves need it.
- E09: the import resolving a random town or drawing a starting hero (the import draws nothing,
  so a placeholder stays one until the game's build); a hero on any of a town's blocked tiles
  moved (TD-6: only the reading's case, E09 decision 13).
- E09's increment 7 (`TWN-Q39`, decision 240): VCMI's fix alone, such maps imported and the
  hero no visitor (recommended, not chosen); the engine's siege kept; the original's screen with
  owner tests; T-29 `fix-optional`.
- E09's increment 8 (decision 287 call 5, settled at `TWN-Q45`): the Grail object kept as a map
  object (today's untyped footprint) beside the setup's place.
- E09's increment 9 (`TWN-Q52`, decision 326): T7e's addition kept as built (any RoE colour with a
  Conflux main town gains Conflux) or dropped (the mask alone, the generated map's colour then
  refused by the setup); the map's random-town flag as the trigger in every format (TD-49; differs
  on crafted maps only).

## Revision history

- 2026-10-10: Accepted (E08 T1a draft; ADV-Q1 and ADV-Q2 answered as recommended; parsers
  property-tested on stable until `cargo-fuzz` is set up).
- 2026-10-13: Amendment R01 (the content split), proposed.
- 2026-10-14 (E08 T18a; the user, ADV-Q13): point 1 amended: `h3-heroes` is the hero model in the
  `shared` layer (ADR-0013 point 2); `h3-game` depends on `h3-adventure`, `h3-battle` and it,
  `h3-adventure` on it.
- 2026-10-30 (E08 T81a `shared/`; the user at ADV-Q38, E08 decision 201): amendment R01's
  point 1 amended: the core keeps a creature's abilities outside battle (`weekly_resource`, the
  Crystal Dragons' crystal), the battle's abilities staying the battle part's.
- 2026-11-03 (E09 T4a `shared/`; the user at TWN-Q1 to TWN-Q4, E09 decisions 2, 3, 6, 8, 9, 12
  to 14, 17 to 19, 21): points 1, 2, 4 and 5 amended for E09 increment 1, towns on the map: the
  crates `h3-towns` and `h3-pack-towns` (ADR-0028), the town part and `towns.toml`, the import of
  towns, the players' factions, choices and picks, the random hero, the main town's hero, a hero
  on a town's tile and the allowed heroes; `TownId`. Drafted in E09 T2a; batch TWN-1's outcome
  (T3c, survey `E09-towns.md` §15) changes none of it.
- 2026-12-01 (E09 T65 `shared/`; E09 decisions 239 to 254; `TWN-Q39` to `TWN-Q41`): point 4
  amended for E09 increment 7: a map placing a hero on, or right of, the entrance of a town
  owned at the start by a player not of its team is `Unsupported` (T-29, `TWN-QUIRK-25`,
  decision 240; the adventure's visitor the fallback); the Consequences and Alternatives.
  Drafted in E09 T63 (design note `E09-design.md` Part I §132, §135), accepted at `TWN-Q41`.
- 2026-12-06 (E09 T76 `shared/`; E09 decisions 276 to 291; `TWN-Q43` to `TWN-Q45`): point 4 amended
  for E09 increment 8: the Grail object (class 36) read into the setup's place, no object placed,
  the last in the file winning; the Obelisks (class 57) the adventure part's kind `Obelisk`; the map
  import v33; the Consequences and Alternatives. Drafted in E09 T74 (design note `E09-design.md`
  Part J, §141 to §160), accepted at `TWN-Q45`, with batch TWN-8's verdicts (E09 T75).
- 2026-12-07 (E12 T6 `shared/`; E12 decisions 23 to 25, 36, 38, 40; ADV-Q71): point 4's class
  rule (scenery by the adventure part's data, E12's listed blockers, any other class refused,
  `ImportError::Class`). Drafted in E12 T5 (design note `E12-design.md` §7 to §10), accepted at
  ADV-Q71.
- 2026-12-09 (E12 T13 `shared/`; E12 decisions 13, 25, 46, 47; ADV-Q73): point 4's quests
  (classes 83 and 215 typed, their bodies the object's contents, the missions' identifiers, the
  banned artifacts, the refused forms and an unknown identifier kept). Drafted in E12 T12 (design
  note `E12-design.md` §24, §28), accepted at ADV-Q73.
- 2026-12-10 (E09 T87 `shared/`; E09 decisions 326, 330, 331; `TWN-Q52`): point 4 amended for
  E09 increment 9: an RoE colour with no bit and a Conflux main town has Conflux alone (map import
  v38), TD-49 recorded, the town tables by edition; the Consequences and Alternatives. Drafted in
  E09 T86 (design note `E09-design.md` §163, §169), accepted at `TWN-Q52`.
- 2026-12-11 (E12 T20 `shared/`; E12 decisions 47, 55, 56): point 4's quests as built by E12
  T19 (the audit of increment 2): the hut's subclasses 0 to 2, a prisoner as a hero mission's
  target, the agent's two refusals (an amount of 0, a shared identifier), `ADV-QUIRK-79` and
  `-80` not reproduced, the generated Seers, map import v39.
- 2026-12-14 (E12 T22 `shared/`; E12 decisions 7, 15 to 21, 59 to 66; ADV-Q75): point 4 for
  E12's increment 3, the information objects (classes 15, 27 and 37 typed at subclass 0, the
  listed blockers gone, map import v40). Drafted in E12 T21 (design note `E12-design.md` §36 to
  §53), accepted at ADV-Q75; built by E12 T27a, rewritten as built by E12 T35, 2026-12-21.
- 2026-12-21 (E12 T35 `shared/`; E12 decisions 67, 68): point 4's information objects as built
  for E12's increment 3 (the audit): typed by T27a (`LISTED_BLOCKERS` and the census's "listed"
  gone), the writer's plain objects and the map `e12-magi-36`, the two shipped maps' goldens.
