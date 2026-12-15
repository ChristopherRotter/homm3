# E09 travel-and-Grail survey (E09 T73): Town Portal, the Castle Gate, the Obelisks, the puzzle map, the Grail's place, the dig, the Grail's building

Date: 2026-12-04. Scope: E09 increment 8 (travel and the Grail; the epic's decisions 271 to 275),
input for T74's ADR amendment drafts, the design note's Part J and the cut. **T73 whole, sub-agents
two at a time** (the user at its start, decision 276): each reading, the comparison with VCMI and
the wiki and a second look at the deciding claims done by a sub-agent, one narrow job each, writing
a notes file the session merged; the census by the session. Input, not rules (`README.md`): a fact
becomes binding when a task writes it into the catalog with its sources and tests.

Terms: a town's **visitor** is its visiting hero (+0x10), its **garrison hero** the one in the
garrison (+0xC). **Mastery** is a spell's school level for the caster, 0 (none) to 3 (Expert), the
hero's ground included (a Magic Plains tile gives every school Expert). A player's **team** is its
alliance (`teams` game +0x1F879; a player alone is a team of one). The **Grail** is artifact 2; the
**Grail's building** is building 26 of each faction (the Colossus, the Spirit Guardian, the Skyship,
the Deity of Fire, the Soul Prison, the Guardian of Earth, the Warlords' Monument, the Carnivorous
Plant, the Aurora Borealis). Building ids are **the executable's** (0 to 43) unless the text says "the
pack's slot", the map's (h3m) building bit: the Castle Gate is the Inferno's 22 at slot 19, the
Grail's building 26 at slot 17 in every faction (`packs/base/towns.toml`). GENRLTXT and advevent
message ids are the text tables' records counted from 0 (VCMI's `GENERAL_TXT n` is our n + 1: its
loader drops the first line; ADVOB ids agree).

**Sources** (retrieved 2026-12-04):
- `original-data`: a code reading of the user's `Heroes3.exe` (SoD 4.0 Complete, SHA-256
  `aac39e8c…`); every address cited has an entry in `docs/exe/map.toml`. The readings follow the
  human player's path (the spell book, the town screen, the adventure options and keys, the visit,
  the new game) and name the computer's where it differs (§10). No path read here branches on the
  game version (`[game]+0x1F698`) or the map kind. Each section names what it read whole.
- VCMI 1.7.5 (GPL-2+, tag `1.7.5`, commit `6901839ae976`), read from the tag's sources (§11.1).
- The wiki (heroes.thelazy.net; §11.2, each page's URL there).
- The census: the 160 maps of the installation (§1), a throwaway program over `h3_map::read`, not
  committed.

## 0. Findings in short

- **Town Portal** (§2; `hero_relocate_spell` 0x41D360, read whole): refused, free, below 300 movement
  points (200 at Expert), with no town of the hero's team, in a boat (after the spell book's mana
  and the grounds' refusals); **Advanced already chooses** (mastery 2 and 3: a list of the team's
  towns without a visitor, allies' included, in the game's town order; cancel free); none and Basic
  go to the nearest team town by dx² + dy² **with the level ignored**, the first in town order on a
  tie, **refused if it has a visitor** (no fallback to the next). After the move: the points less
  300 (200), at least 0, the mana at the mastery. The arrival: the hero on the entrance becomes the
  visitor, the reveal, the guild's spells for the visitor and the garrison hero, goal 10's test;
  **no town visit** (no Stables, Order of Fire or Vortex: TD-32), no screen, no message.
- **The Castle Gate** (§3; `town_castle_gate` 0x5D8480, read whole): the town screen's visitor only
  (none: GENRLTXT 127), **whoever owns it**; to the **screen player's own** Inferno towns with
  building 22 and no visitor (not allies'), in that player's town order; **free** (no points, no
  mana, no minimum); the arrival as Town Portal's plus the destination's buildings for the visitor
  (`town_visit_buildings`) and the screen rebuilt there; no victory test.
- **The Obelisks** (§4): numbered at the new game by their entrance tile (level, row, column), **at
  most 48**; a first visit sets the bits of the **visitor's whole team** in the obelisk's byte
  (advevent 96, then the puzzle for a human); a repeat 97, nothing.
- **The puzzle map** (§5): the viewer's, with its chosen faction's 48 pieces; uncovered c =
  trunc((48 − n)·r(r + 1)/2 + v) with r = v/n in f32 (n obelisks, v the team's marks), 48 at v = n,
  plus the player's +0x38 byte (a typed code's), at most 48, 0 without obelisks; the order a walk
  seeded by the **colour alone** (a fixed permutation per colour) through a per-faction rank-to-piece
  table; the view the Grail's tile − (9, 8) shifted by a −2..2 per axis seeded by the Grail's tile;
  the Grail's spot marked, also after the dig. **Every view reseeds the game's generator** (T-34).
- **The Grail's place** (§6; `grail_place` 0x4C0870, read whole): a radius-0 Grail object's own
  tile; else a draw among the **diggable** tiles of a square box round the object (Chebyshev, the
  file's radius's low byte), inside the margins columns 10..w−10 and rows 9..w−9, on the object's
  level then the other; **no Grail object: none without obelisks**, else the map's centre with
  radius 127 on a drawn level; no candidate: no Grail (on a one-level map the second pass reads past
  the tiles, T-37). One or two draws of the game's generator, at the new game.
- **The dig** (§7; `hero_dig` 0x40EC90, read whole): the selected hero on its own tile; refused, free,
  unless its points equal **the day's maximum exactly**, with a full backpack (64) **even where no
  Grail lies**, on water (a boat), on a tile not diggable (rock, blocked, an entrance, a Hole);
  else **a Hole always** (class 124, passable, not visited), then on the Grail's tile the Grail to
  the backpack (`grail_finder` for a human), else nothing; the points 0.
- **The Grail's building** (§8): the hall's build takes the Grail from the visitor, else the garrison
  hero; under a Grail victory naming a town, **every other town is forbidden building 26** from the
  start (`TWN-STUB-2`); the Colossus +2 morale and the Spirit Guardian +2 luck to **every hero of
  the owner, once** whatever the number of such towns. The Grail is **never taken by a battle's
  winner** (the loser's record keeps it) and **can be sold** at the Artifact Merchants (1 unit: its
  cost is 0) or sacrificed (T-36).
- **The Thieves' Guild's row 5** (§9): the team's obelisk marks per player, a defeated player −1.
- **The census** (§1): 1 051 Obelisks on 127 maps (at most 25 on one: the cap never binds); 21
  Grail objects on 21 maps (radius 0 to 100), **106 maps draw their Grail** with no object; 7 Grail
  victories (two with no Grail in the ground: a map hero carries it); 80 fixed Infernos on 42 maps.
- **VCMI** differs in 12 points with gameplay effect (TD-37 to TD-48, §12.1), the wiki in five, two
  of them experiment rows (§13). Quirk candidates T-34 to T-41 (§12.2).

## 1. The census (the 160 maps of the installation; a throwaway program, not committed)

All 160 maps (49 RoE with the Tutorial, 55 AB, 56 SoD) read. Counts by object class and the map's
fields; the slots are the pack's (h3m) bits.

- **Obelisks (class 57):** 1 051 on 127 maps (39 RoE, 49 AB, 39 SoD), 166 underground; per map 1 to
  25 (the distribution: 1–4 on 28 maps, 5–9 on 59, 10–14 on 27, 15–25 on 13): no map reaches the
  cap of 48 (§4).
- **Grail objects (class 36, subclass 0):** 21 on 21 maps (5 RoE, 12 AB, 4 SoD), one on each, all with
  Obelisks; one underground (Hold the middle). Radii: 0 on four (South of Hell, its Allies copy, The
  Mandate of Heaven, the Tutorial), 1 (The Gauntlet), 2, 3 (three), 5 (two), 8 (three), 10, 15
  (three), 100 (two). **106 maps have Obelisks and no Grail object** (their Grail is drawn, §6); no
  map has a Grail object without Obelisks; 33 have neither (no Grail).
- **The Grail's candidates** by §6's rule (the diggable test approximated from the templates' masks:
  land, not rock, no blocked or entrance cell, no Hole): the 17 Grail objects with a radius have 1
  (The Gauntlet: radius 1, one tile) to 2 346; the 106 drawn maps have candidates on at least one
  level, two of them none underground (Darwin's Prize (Allies), Island of Fire: a drawn
  underground falls back to the surface), the fewest 42 on a level (Too Many Monsters). **No
  shipped map meets §6's "no candidate"** (T-37 never arises).
- **Grail victories (goal 4):** 7 maps: Rebellion, Search for the Grail ("any town"), The Challenge,
  Xathras Prize (no Grail object: drawn among 4, 11, 14 and 2 Obelisks' maps), the Tutorial (radius
  0), and **Sangraal's Thief with its Allies copy** (no Grail object, no Obelisk: no Grail in the
  ground; **a placed hero carries the Grail** from the start). No acquire-the-Grail goal (goal 0
  with artifact 2), no seer, event or Pandora's box gives it, no Grail artifact object.
- **The Grail's building at the start:** built in 10 towns (1 Castle, 2 Tower, 7 random), forbidden
  in 10 (3 Castle, 3 Rampart, 1 Tower, 1 Inferno, 1 Necropolis, 1 random).
- **Infernos:** 80 fixed Inferno towns (56 owned at the start, 24 neutral) on 42 maps (26 with one, 5
  with two, 11 with three or more); the Castle Gate (slot 19) built at the start in 5, forbidden in
  none; random towns (876) may draw the Inferno.
- **Town Portal (spell 9):** banned by 6 SoD maps; 55 towns' guilds may not offer it (none must); 4
  spell scrolls, 2 Pandora's boxes and 1 event give it; no hero is placed or customised knowing it,
  no shrine holds it (it is of level 4).
- **Holes (class 124):** 732 on 115 maps, placed as decorations: never diggable, never a Grail tile.
- **Goal 10 (transport an artifact):** one map (Vial of Life); Town Portal's arrival tests it (§2.4).

*E09 T84's census (`h3-map`'s `original_data`; the new game's numbering, Grail, ban, Grail's
buildings and Castle Gates checked against it, every map agreeing): every count above holds but
three, pinned as read. The maps by their Obelisks are 28, **63**, **22** and **14** (1–4, 5–9,
10–14, 15–25; no choice of the buckets' bounds gives 59, 27 and 13: a slip of the tally, the 127
maps and 1 051 Obelisks hold). **Two** Grail objects have the radius 2 (the list gives 20 radii for
21 objects). The fewest candidates on a level holding one with the Grail drawn are **7**, on Dead
and Buried's underground (307 of its box's 323 tiles rock); Too Many Monsters' one level holds
**43**, not 42: a random hero stands on the 43rd, which §6 judges by what lies under it (the
approximation took the hero's template for an object). The census's diggable test reads the
templates' masks as §6 says, but a random dwelling covers the tiles of the dwelling the map's
read resolves it into (`random_dwellings_resolve` 0x502B60, before `grail_place`); the most round a Grail object, 2 346, is on Back For
Revenge - Allied.*

## 2. Town Portal (`hero_relocate_spell` 0x41D360, read whole)

The path: the adventure's cast (`adventure_cast_open` 0x41C2F0, the spell book) to `adventure_spell`
0x41C490, whose case 9 passes the mastery (`hero_spell_mastery` 0x4E5080 over the tile's ground,
`hero_tile_spell_field` 0x4E4FA0) to `hero_relocate_spell`. The second look confirmed every claim
of this section.

### 2.1 The refusals, in order (each free: no mana, no points)

1. The spell book: the cost at the mastery above the hero's spell points, GENRLTXT 207.
2. `adventure_cast_open`: Cursed Ground with a spell above level 1 (748), an anti-magic garrison
   (685); the engine's map cast already refuses both (E15-4).
3. The movement points (hero +0x4D) below 300 at mastery 0 to 2, below 200 at Expert
   (`town_portal_points_test` 0x41D3CF), GENRLTXT 126.
4. No town of the hero owner's team (owner ≥ 0, equal team bytes), 125.
5. In a boat (hero +0x105 bit 0x40000), 136.
6. Mastery 2 and 3: the list cancelled. Mastery 0 and 1: the nearest town has a visitor (0x41D7A1,
   124). A hero standing in a team town is its own nearest town's visitor: always refused below
   Advanced.
   *Correction (E24 M6 T5d2a, MCL-Q218):* the book lifted the caster first (`hero_hide` clears its
   town's visitor at 0x4D77A5), so its own town passes 124: the cast lands there (design-m6 §6.24).

Messages only to a human; a computer's cast returns with the same state.

### 2.2 The destination

- **Mastery 2 and 3** (0x41D551: Advanced, not only Expert): every town of the team (own and allies',
  never neutral) whose visitor slot is empty, a garrison hero no obstacle, in the game's town list
  order (`town_gate_dialog_add` 0x5C2400, no sort); the dialog (`town_gate_dialog_create` 0x5C1AB0,
  `town_gate_dialog_run` 0x5C2770, `town_gate_dialog_proc` 0x5C2840) returns the town's index or −1.
  An empty list still opens, only cancel works.
- **Mastery 0 and 1** (`town_portal_nearest_town` 0x41D626): the team's town whose entrance minimises
  dx² + dy² from the hero's tile, **the level bits dropped** (towns on both levels compete), strict <
  (the first in the game's town order on a tie), **no visitor filter** (§2.1 6).

### 2.3 The cost (after the move)

The points less the same 300 or 200, at least 0 (0x41D86C); the day's maximum untouched. The mana:
`hero_spell_cost` 0x4E5240 of spell 9 at the mastery with no army (no creature modifier), spent by
`hero_spend_mana` 0x4D92D0.

### 2.4 The arrival

`hero_relocate` 0x41D930 onto the town's entrance: the old town's visitor slot cleared, the hero
**becomes the town's visitor**, the reveal round it for the current player (`hero_scouting_radius`).
Then `town_heroes_learn_spells` 0x5BE030 for the visitor and the garrison hero, the hero list's slot
redrawn (MCL-Q14), and goal 10's test (`town_portal_transport_test` 0x41D905, E10's note). **No
`town_visit`, no `town_visit_buildings`, no town screen, no message** (TD-32's "nothing until the
screen next opens", decision 239).
*Correction (E24 M6 T5d2b1, MCL-Q219):* with (0, 1, 0) the hero lands lifted, not the visitor,
so the learning teaches the garrison hero alone, the traveller at its next visit (design-m6 §6.25).

## 3. The Castle Gate (`town_castle_gate` 0x5D8480, read whole)

The path: the town screen's click on building 22 by faction (`town_castle_gate_click` 0x5D3B6D, the
Inferno's case).

- **Who:** the screen town's visitor only (none: GENRLTXT 127); the garrison hero never travels; **no
  owner test** (an ally's visitor travels; T-35).
- **Where:** the towns of the screen player (`game_screen_player`; the current player at the screen),
  **its own, not its allies'**, in its town list's order, but the screen's town, of the Inferno, with
  building 22 ever built, without a visitor (a garrison hero no obstacle); an empty list opens; cancel
  refreshes the screen. From an ally's Inferno the visitor goes to the screen player's own gated towns
  (the wiki's "from an allied Inferno", §11.2).
- **The cost:** nothing (no points, no mana, no minimum: a hero with 0 points travels).
- **The arrival:** the screen's town becomes the chosen one, the hero moved onto its entrance
  (`hero_relocate`) and made its visitor, the guild's spells for the visitor and the garrison hero,
  the screen rebuilt for the destination, then **`town_visit_buildings` for the visitor** (the
  destination's Stables, Order of Fire and the like at once: TD-32's Castle Gate trigger). **No
  victory test** (TD-41).

## 4. The Obelisks (class 57; `visit_obelisk_case` 0x4A9872)

- **The index:** at the new game `setup_map_objects` walks the entrance tiles level, row, column and
  gives the k-th Obelisk the index k in its tile's word while fewer than 48 are counted
  (`setup_obelisk_index` 0x4C19A7); the count (game +0x4E3E8) stops at 48. A 49th keeps whatever word
  the load left (T-38; no shipped map has more than 25).
- **The marks:** one byte per obelisk (game +0x4E3E9 + index), a bit per colour. A **first** visit
  (the current player's bit clear) or-s in the bits of **every colour of the visitor's team**, for
  humans and computers alike; then a human gets advevent 96 and the puzzle (§5), a computer refreshes
  its Grail target (`player_puzzle_target_refresh` 0x4BAED0). A **repeat** (or an ally's later visit):
  advevent 97 to a human, nothing changes.
- **The counts:** `player_obelisks_visited` 0x4BABA0 counts the bytes with the colour's bit: the
  team's marks. The total is the count at the new game, never recounted.

## 5. The puzzle map (`puzzle_map_show` 0x41A7F0, `puzzle_pieces_revealed` 0x4BAF00, `puzzle_origin` 0x4CEA70)

Opened by a human's first Obelisk visit, the Adventure Options' button, the key and a typed code.

- **Whose:** the viewing player's, with **its chosen faction** at the scenario's setup (game +0x1F6B0),
  not its towns: the 48 pictures of that faction (`puzzle_faction_codes` 0x681880,
  `puzzle_dialog_construct` 0x52C1E0).
- **How many uncovered** (re-read by the second look): v the team's marks (§4), n the count:
  r = f32(v/n), t = f32((r + 1)·r/2), c = trunc((48 − n)·t + v) (x87, `crt_ftol`); 48 when v = n; plus
  the player record's +0x38 byte (`puzzle_bonus`; only the typed code `cheat_puzzle_reveal` 0x4026B1
  writes it, 48), at most 48; 0 when n = 0. For n = 4: 7, 18, 31, 48; n = 5, v = 2: **14** (the
  wiki's table says 13, TD-43). A table of c over n ≤ 48, v ≤ n is the port's form (the f32 steps
  matter where the value nears an integer).
- **Which pieces:** the uncovered ranks are drawn into `puzzle_shown_mask` 0x6976E8 by a walk after
  `set_random_seed(colour × 424909 + 423869)`: from rank 0, steps of `random_between(1, 5)` over set
  bits, a fallback to the k-th clear bit; rank 0 always first, rank 47 only at 48. **The order depends
  on the colour alone** (the set for c holds the set for c − 1): a fixed permutation per colour. A rank
  is a piece through `puzzle_piece_order` 0x681F64 (per faction, a permutation of 0..47), drawn at
  `puzzle_piece_positions` 0x6818A4 (`puzzle_pieces_draw` 0x52C6C0).
- **What is shown** (with obelisks only; without, the 48 pieces and no map): the map from
  `puzzle_origin`: the Grail's tile − (9, 8), then `random_between(−2, 2)` on x and on y after
  `set_random_seed(67843·x + 81901·y + 79451)` of the Grail's tile (the level not in it); not clamped
  (wraps in 10 bits); the Grail's level; drawn without rivers, roads, flat objects, heroes or shroud,
  the Grail's tile marked (the adventure's path cross, frame 0 of manager +0xB0's picture), **also
  after the Grail is dug** (no test of the present flag; T-41).
- **The view's size** (E09 T77a, read whole): the screen's rectangle from (8, 8), 592 × 544, is
  saved and dissolved (0x41A8C7 to 0x41A8D3, 0x41AA00 to 0x41AA11), the adventure view drawn there
  from the origin in tiles of 32: 19 columns, the last half shown, by 17 rows, the Grail at (9, 8)
  their middle, as the computer's 19 × 17 grid. `puzzle_piece_positions` holds screen pixels; with
  the pictures' sizes every faction's pieces cover the rectangle exactly, the Conflux's 43 to 47
  reaching 3 past it (603).
- **The generator:** a view with flag 0 and c below 48 reseeds the game's one generator (the colour's
  seed before the c test, so with c = 0 too; the flag set or c = 48 not), and with obelisks again by
  the Grail's tile with two draws (T-34). The computer's target (`puzzle_map_compute` 0x52C9B0) does
  the same at its Obelisk visit, its turn's start and after a dig.

## 6. The Grail's place (`grail_place` 0x4C0870, read whole)

At the new game (`new_game_heroes` after `setup_map_objects` and the gates' pairing, before the
towns). The fields: game +0x1F690 x, +0x1F692 y, +0x1F694 level, +0x1F695 radius, +0x1F696 present
(`structs.toml`; reset to −1, −1, 0xFF, 127, 0).

- **The object** (`grail_object_read` 0x5030B3): its anchor and the low byte of the file's u32 radius;
  a later Grail object overwrites (the last in the file wins; no shipped map has two).
- **Radius 0** with an object: present at its tile, no test, no draw.
- **No object:** no Obelisk, **no Grail** (present 0); else the centre (w/2, h/2), the level
  `random_between(1, levels) − 1` (`grail_level_roll` 0x4C08E6; no draw on one level), radius 127.
- **The candidates:** columns max(x − r, 10) to min(x + r, w − 10), rows max(y − r, 9) to
  min(y + r, w − 9) (the width for both; inclusive: margins 10 left, 9 right, 9 top, 8 bottom), column
  outer, row inner, each by **`tile_diggable` 0x4FCCF0**: not water or rock, not blocked, a hero's or
  boat's tile judged by the class under it, then the tile's class nothing, a Grail object or coast,
  without a Hole in its draw list. None on the level: the other level (at most levels attempts).
- **The draw:** k = `random_between(0, count − 1)` (`grail_tile_roll` 0x4C0A05; no draw for one), the
  k-th candidate in the same order; present 1.
- **No candidate:** no Grail (x, y keep the centre or the object's tile). On a one-level map the
  level flips to 1 and the walk reads past the tiles (T-37).

## 7. The dig (`hero_dig` 0x40EC90, read whole)

The human paths: the dig key and the Adventure Options' button, both for the current player's
selected hero on its own tile. The second look confirmed every claim.

- **Refusals, in order** (each free: no Hole, no draw): points left (+0x4D) **not equal** to the
  day's maximum (+0x49; `dig_full_day_test` 0x40ECE7), GENRLTXT 57; a backpack of 64
  (`dig_backpack_full_test` 0x40ED51), 248, **whether or not the Grail lies there**; water (a hero in
  a boat stands on water), 61; `tile_diggable` false (rock, blocked, an object's entrance under the
  hero, a Hole), 98. No road or river test. A computer's refusal clears its Grail target.
- **The Hole first:** every dig that passes places a Hole (`dig_hole_place` 0x40EF3C: `place_object`
  0x4C9890, class 124 subclass 0, the template by the tile's terrain: passable, not visited, no
  owner), with one draw of the game's generator for its animation phase (`place_object_phase_draw`
  0x4C98CF).
- **The Grail:** on its tile with present set: for a human, `grail_finder_set` 0x40EFF3, the sound,
  GENRLTXT 59 with the name and the description; for both, `hero_give_artifact` of 2 with the
  artifact goal's test (`dig_grail_give` 0x40F0D7; the Grail has no body position: the backpack),
  present 0. A second room test (`dig_grail_no_room` 0x40EF92, 58) is unreachable. Elsewhere: 60.
- **The cost:** the points 0 (`dig_points_spent` 0x40F16C), found or not; the maximum unchanged. No
  dig flag: the full-day test allows one dig a hero a day.
- **After:** every colour not defeated refreshes its Grail target (the computer's; §5's reseed); the
  path and the hero list rebuilt (no rule).
- **The day's maximum** (hero +0x49, `structs.toml`): set with the points at the turn's start, raised
  with them by the Stables and the like, rewritten alone by the hero screen's close (0x4E1A33): a hero
  that has not moved but whose maximum the hero screen changed (movement artifacts swapped) may not
  dig that day (T-39).

## 8. The Grail's building and the Grail

### 8.1 The build (`town_grail_build` 0x5D30D0, read whole at E09 T12a; re-checked)

At the hall's click: the visitor, else the garrison hero, carrying the Grail, building 26 not
standing, a human current player: with 26 allowed, the question (GENRLTXT 598), on yes the Grail taken
(`hero_take_artifact`) and 26 built (with the day's mark of `town_build_effects`), the scenario's test;
not allowed, GENRLTXT 674 once a game; then the hall as usual.

### 8.2 The Grail victory's ban (`TWN-STUB-2`; `grail_victory_town` 0x5F2160)

Once per town at the new game (`town_buildings_setup` 0x5C08C0), only with victory type 4: a town
whose entrance is not the condition's tile gets building 26 in its forbidden set, so it is not in the
buildable set for the whole game (any owner, after a capture too); "any town" (the file's 0xFF, read
as −1) bans nothing.

### 8.3 The Colossus and the Spirit Guardian

`hero_morale` 0x4E39B0 adds **+2 once** when the hero's owner (not neutral) has a Castle town with 26
ever built (`morale_colossus_test` 0x4E3BBD); `hero_luck` 0x4E36C0 the same for a Rampart's
(`luck_spirit_guardian_test` 0x4E3936), unless an earlier exit (the Hourglass of the Evil Hour, the
no-luck flag). Every hero of the owner, anywhere; a second such town adds nothing; allies' towns
nothing. They reach battle as the hero's own morale and luck (a stack without a hero none). The label:
the building's name in "%s +2" (CLT-Q40's `EffectSource::Building`).

### 8.4 The Grail artifact elsewhere

- **Battle:** `battle_capture_artifacts` 0x46A070 skips the Grail with the spell book and the war
  machines (`capture_skips_grail` 0x46A150): **the winner never takes it**; the loser's record keeps
  it (`hero_leave_game` touches no artifact). Whether a later tavern hire returns it: not read (T-40).
  **Observed otherwise** (E09 T75, batch TWN-8-6, §13.1): the loser's record holds no artifact right
  after the battle and the hire returns none: the Grail leaves the game (the clearing not read).
  The catalog's capture rule names the Grail as not yet marked in the packs.
- **The Artifact Merchants' sale** (`market_sell_artifact_proc` 0x5EDF60): no test of the artifact's
  id; the Grail's cost is 0, so its rate is the minimum, **1 unit** of the resource chosen. **The
  Altar of Sacrifice** takes any backpack artifact (0 experience for the special class, inferred). The
  Grail is never offered for sale (the stocks draw treasure, minor and major artifacts). T-36.
- **Between heroes:** no id test in the backpack's swap (inferred); it cannot be worn.
- **A map's hero** may start with it (no test at the placement, inferred; Sangraal's Thief, §1).

## 9. The Thieves' Guild's obelisks row (`TWN-STUB-17`)

`thieves_guild_row_value` 0x5DEE70's case 5: `player_obelisks_visited` per player (the team's marks,
§4), a defeated player −1; ranked from the highest, equal values sharing a place
(`thieves_guild_rank_sort` 0x5DF160); shown with 3 or more taverns (TWN-TAV-008).

## 10. The computer at these (pointers; not read deeply)

- Town Portal: the planner `pathfinder_town_portal` 0x56B050 (the owner's towns only, the hero's level
  only, mana at least the cost + 20); how its cast passes the list dialog (OK enabled only for a human)
  not read.
- Obelisks and the dig: `player_puzzle_target_refresh` 0x4BAED0 over `puzzle_map_compute` 0x52C9B0
  (the player's +0x39); `ai_obelisk_value` 0x52A2B0 (the Grail's value over the obelisk count);
  `ai_hero_walk` 0x42FEE0 digs only at full points (0x42FFF2).
- The quick battle `hero_artifacts_to_winner` 0x4E23D0 skips the Grail (2 to 6).
- E31's row 5 (the Castle Gate's jump when the purchase of 22 fails; an ally's Inferno) stays the
  AI lane's (`E31-computer-player.md` §5.5 #59).

## 11. VCMI 1.7.5 and the wiki compared

### 11.1 VCMI

Read from `lib/spells/adventure/` (`TownPortalEffect`, `TownRelatedAdventureSpellEffect`),
`config/spells/adventure.json`, `server/CGameHandler.cpp` (`moveHero`, `teleportHero`,
`heroVisitCastle`, `visitCastleObjects`, `dig`, `buildStructure`), `client/windows/CCastleInterface.cpp`
(`enterCastleGate`, `enterTownHall`), `lib/mapObjects/MiscObjects.cpp` (`CGObelisk`),
`lib/callback/CPlayerSpecificInfoCallback.cpp` (`getGrailPos`), `client/windows/CPuzzleWindow.cpp`,
`lib/entities/faction/CTownHandler.cpp` (`loadPuzzle`), `lib/gameState/CGameState.cpp`
(`initGrailPosition`, the Thieves' Guild's rows), `lib/mapping/MapFormatH3M.cpp` (`readGrail`, the
Grail victory), `lib/mapObjects/CGHeroInstance.cpp` (`diggingStatus`, `getSpellSchoolLevel`),
`config/factions/castle.json`, `rampart.json` (building 26's bonuses),
`server/battles/BattleResultProcessor.cpp`, `lib/entities/artifact/CArtifact.cpp`.

**The same:** Town Portal's points (300, 300, 300, 200 required and spent), Advanced's choice, the
team's towns without a visitor, the nearest by the squared distance with the level ignored and the
occupied nearest refused, the mana spent after the move, goal 10's test at the arrival; the Castle
Gate's own towns, free, the destination's buildings for the visitor; the Obelisks' team marks and
messages; the puzzle's chosen faction and the mark at the true spot (kept after the dig); the radius-0
Grail and the last object winning; the dig's full-day test, the Hole placed in both outcomes, the
points to 0, the Grail to the backpack; the Thieves' Guild's row of the team's marks.

**The disputes** are §12.1's (VCMI's side in each). VCMI-only facts: a garrison hero cannot cast;
the Castle Gate's server checks neither the destination's visitor nor the hero's place (a lesson for
our validation, not a rule); its Castle puzzle data repeat rank 39 and lack 47.

### 11.2 The wiki

Pages (retrieved 2026-12-04): [Town portal](https://heroes.thelazy.net/index.php/Town_portal),
[Castle Gate](https://heroes.thelazy.net/index.php/Castle_Gate),
[Obelisk](https://heroes.thelazy.net/index.php/Obelisk) (with the puzzle map),
[Grail](https://heroes.thelazy.net/index.php/Grail) (with the Colossus' and the Spirit Guardian's
rows), [Talk:Grail](https://heroes.thelazy.net/index.php/Talk:Grail). The Colossus' and the Spirit
Guardian's own pages were not reachable.

**It confirms:** Advanced chooses; 300, 300, 200 points spent by rank; the occupied nearest refused; a
town with only a garrison hero reachable; the Castle Gate free, and usable from an allied Inferno to
the player's own; the cap of 48; the puzzle by the starting faction and the Grail in the view's
central 5 × 5; a drawn Grail without an object; no Grail without obelisks; digging needs a full day
and a backpack place; the Grail from the visiting hero; the Colossus and the Spirit Guardian for the
owner's heroes; the Grail lost with its hero (as the loser keeps it, §8.4). Town Portal's mana "16/12"
without the ranks' split. HotA's and HD's changes marked there are not the original's.

**It differs:** (1) n = 5, v = 2 shows 13 pieces, the reading 14 (TD-43; maybe a typo: every other
cell of its table matches the formula); (2) a fixed numbering per puzzle, no colour (TD-44); (3) "in
some versions" a hero underground below Advanced cannot cast with every town on the surface (no
version named; the reading drops the level, TD-40); (4) "no obelisks, no Grail" worded for placed
Grails too (the reading buries a placed Grail object without an obelisk test; the census has none
such); (5) the Grail at least 9 tiles from the edges (the editor's limit; the draw's margins are 10,
9, 9, 8, TD-46).

## 12. Disputes, quirk candidates and open points

### 12.1 Disputes (the reading against VCMI or the wiki; the reading's side recommended in each)

- **TD-37 Town Portal's arrival:** the original moves, teaches the guild to the visitor **and the
  garrison hero** and tests goal 10; VCMI runs the full town visit (the Stables, the Order of Fire,
  the Vortex, the Scholar) with the screen and teaches the visitor only. Recommended: the original's
  (TD-32's agreed "nothing until the next opening").
- **TD-38 Town Portal's mastery:** the original's includes the ground (Magic Plains: Expert; the
  schools' grounds); VCMI's the skills alone (its grounds are battlefields only). Recommended: the
  original's (the engine's map cast already raises the mastery on the ground, ADR-0013 point 17).
- **TD-39 Town Portal's refusals:** the original refuses on Cursed Ground and near an anti-magic
  garrison (VCMI casts), tests the boat before the choice (VCMI: standing on water, last).
  Recommended: the original's (the engine's cast gate already has the grounds).
- **TD-40 The nearest town below Advanced:** a tie goes to the first in the game's town order (VCMI:
  by team colour, then the order the owner got its towns); the level is ignored (the wiki: "some
  versions" refuse). Recommended: the original's; batch row TWN-8-3.
- **TD-41 The Castle Gate:** no victory test at the arrival (VCMI tests); the garrison hero learns at
  the arrival (VCMI not); an ally's visitor travels (VCMI: the owner only; T-35). Recommended: the
  original's (T-35 apart).
- **TD-42 The Obelisks' cap:** 48 (VCMI counts all). Recommended: the original's (T-38).
- **TD-43 The puzzle's count:** trunc((48 − n)·r(r + 1)/2 + v) in f32 plus the bonus byte (VCMI:
  linear, 48·v/n; the wiki: the original's but 13 at n = 5, v = 2). Recommended: the original's;
  batch row TWN-8-1.
- **TD-44 The puzzle's order:** a colour-seeded walk over the ranks, then the faction's table (VCMI: a
  fixed order per faction; the wiki silent on the colour). Recommended: the original's; batch row
  TWN-8-2.
- **TD-45 The puzzle's view:** shifted −2..2 per axis by the Grail tile's seed (VCMI: centred on the
  Grail). Recommended: the original's.
- **TD-46 The Grail's place:** no object and no obelisks, no Grail (VCMI hides one anyway); a square
  box, the object's level then the other (VCMI: a circle, both levels pooled), margins 10, 9, 9, 8
  (VCMI 9 to size − 10; the wiki 9), the radius's low byte (VCMI the whole), no candidate no Grail
  (VCMI: the object's tile). Recommended: the original's.
- **TD-47 The Grail's building:** the Grail from the visitor else the garrison hero (VCMI: the visitor
  only); building 26 banned elsewhere under a named Grail victory (VCMI: no ban); the Colossus and the
  Spirit Guardian +2 once per hero (VCMI: once per town, stacking). Recommended: the original's.
- **TD-48 The Grail and a defeated hero:** the winner never takes it and the loser's record keeps it
  (VCMI erases it; the wiki: lost with its hero, which agrees in play). Recommended: the original's
  (T-40 for a re-hire).

### 12.2 Quirk candidates

- **T-34 The puzzle view reseeds the game's generator.** A view (a human's look at the puzzle, any
  caller) sets the one generator's seed from the colour and from the Grail's tile, so the game's later
  draws depend on whether and how often a player looked. The engine's views are projections and its
  streams are not one generator (ADR-0003): reproducing it would let a view change the state.
  Proposed: **fixed** in every profile (the puzzle a pure function of the state; the walk's and the
  view's own seeds kept as local, deterministic generators).
- **T-35 The Castle Gate moves another player's hero.** The screen player sends the visitor whoever
  owns it: an ally's hero visiting the player's Inferno is moved to the player's other gated Infernos;
  from an ally's Inferno the player's own visitor goes to its own. Allies only (an enemy cannot visit).
  Proposed: `faithful` (allies may already act in each other's towns, E10 T3c; the command's actor
  is the screen player, entitled to the town); the others fixed (VCMI: the visitor's owner only) and
  `fix-optional`. **The user chose `fix-optional`** (§15).
- **T-36 The Grail sold for 1 unit, sacrificed for nothing.** The Artifact Merchants and the Altar take
  it like any artifact; its cost 0 gives the minimum rate. A player's loss of its own Grail, no gain
  for anyone. Proposed: **`faithful`** (harmless and accepted); not chosen: refused in every profile.
- **T-37 No candidate on a one-level map.** `grail_place` flips the level to 1 and reads past the map's
  tiles (a garbage tile could place the Grail on a level that does not exist). Unreachable on the
  shipped maps (§1). A state-corrupting bug: **fixed by construction** (no Grail), no flag.
- **T-38 A 49th Obelisk.** Its index is whatever the load left in the tile's word (another obelisk's
  byte, or the count's). Out of the editor's maps (at most 25 shipped). **Fixed by construction**: an
  Obelisk beyond the 48th is inert (a repeat visit's message), no flag.
- **T-39 The dig's full day after the hero screen.** The screen's close rewrites the day's maximum
  without the points; a hero that has not moved may then be refused (artifacts swapped). To observe
  (batch row TWN-8-5) and classify at T74 with the engine's model of the maximum.
- **T-40 The Grail kept by a defeated hero's record.** A re-hire of that hero from a tavern may return
  the Grail (the tavern's hero records, E09 increment 4's `TWN-QUIRK-12`). Not read: batch row TWN-8-6,
  classified at T74. **Does not arise** (E09 T75, §13.1): the record is cleared, the Grail gone.
- **T-41 The puzzle marks a dug Grail's spot.** Harmless (a view): `faithful` by default, no flag.

### 12.3 The agent's calls proposed (each for the checkpoint)

1. **Town Portal** the map cast's binding of spell 9 (`ADV-STUB-20` lifted): a target (a town at
   mastery 2 and 3, none below), §2's refusals and cost, the arrival as §2.4 with E10's goal-10 moment
   (the inbox's note); the env's entries a town per slot at mastery 2 and 3.
2. **The Castle Gate** a one-shot town command (`TownCommand::CastleGate { town, target }`, as
   `BuyWarMachine`): the actor the current player at a town whose screen it may open, the visitor
   whoever owns it, the destinations the actor's own gated Infernos (§3); the arrival with the
   visit's buildings (TD-32's trigger).
3. **The Obelisks** numbered by the static layer (§4's order, the first 48), their marks a byte of
   colours per obelisk in the adventure state (hashed), set for the team at the visit.
4. **The puzzle** a projection (T-34): the count from a pinned table of the f32 arithmetic, the order
   per colour and the view's offset from a port of the C runtime's generator in local use (no stream),
   the piece tables harvested; the view the owner's alone.
5. **The Grail's place** drawn at the new game from the setup's stream (one or two draws, §6), the
   diggable test over the static layer; the tile and the present flag in the adventure state (hashed).
6. **The dig** a hero command (refusals free and the state untouched), the Hole a new map object at the
   tile (as the town's boat), the Grail to the backpack, `grail_finder` for a human current player
   (`ADV-STUB-23` lifted), the points 0; the Hole's animation draw not modelled (graphics).
7. **The Grail's building** built by the hall (`TownCommandError::Grail` lifted) with the Grail from
   the visitor, else the garrison hero; the ban at the setup (`TWN-STUB-2` lifted); the Colossus and
   the Spirit Guardian once per hero (`EffectSource::Building`, CLT-Q40; AI-STUB-17); the computer's
   cost read (E31 T2k's note) with the original ids.
8. **The Thieves' Guild's row 5** the team's marks (`TWN-STUB-17` lifted).
9. **The Grail never captured** (the capture rule amended, the pack marking artifact 2; T-40 apart).
10. **Batch TWN-8** with §13's rows, run before the builds that rest on them (T74 places it).

### 12.4 Open points for T74

- Where the Grail's fields, the obelisk marks and the Holes live (the adventure state, the static
  layer's object store growing at run time) and their hashes and versions.
- The env's encodings (Town Portal's town choice, the Castle Gate's targets, the dig) and the
  protocol's views (the puzzle's count, the obelisk marks, a dug Hole, the Grail's place hidden).
- The rumour of the Grail's direction in the tavern (`sub_4CD170`, §14) with the rumours, if modelled.

## 13. Batch TWN-8's rows (proposed; run on the capture harness, `docs/experiments/README.md`)

1. **TWN-8-1** the puzzle's count at n = 5, v = 2 (14 read, 13 the wiki's), and one more cell.
2. **TWN-8-2** the order of the first pieces for two colours on the same faction (TD-44).
3. **TWN-8-3** Town Portal at Basic with the nearest team town underground and a farther one on the
   surface (the level ignored), and a tie (the first in town order).
4. **TWN-8-4** the Castle Gate with an ally's visitor (T-35): the ally's hero moved.
5. **TWN-8-5** the dig after swapping a movement artifact in the hero screen without moving (T-39).
6. **TWN-8-6** a hero defeated with the Grail, then hired again (T-40).
7. **TWN-8-7** the Grail sold at the Artifact Merchants (T-36): offered, for 1 unit.
8. **TWN-8-8** two Castles with the Colossus: +2 morale once (TD-47).

### 13.1 The results (E09 T75; the capture harness, both runs)

The specs `experiments/specs/E09-batch-8a.toml` (stamp `4a32e48f`: rows 3, 4), `-8b.toml`
(`ccf09a8d`: rows 1, 2) and `-8c.toml` (`ba057afe`: rows 5 to 8), played twice each on the
capture harness (Complete 4.0 `Heroes3.exe` under Wine without HD, hot seat, Easy, 2026-12-05;
`experiments/results/E09-batch-8a.md` to `-8c.md` and their `-run2.md`), every record the same in
both runs unless said.

- **TWN-8-3 (TD-40): the reading's.** The teams red 0, blue 0, tan 1; the game's town order
  the map's objects' (TB 0, TR 1, S 2, I1 3, I2 4, B1 5, B2 6, TT 7, U 8: the writer puts the
  underground's last). Without Earth Magic the tie at 32 went to **TB** (the first in order, Blue's:
  not VCMI's TR); at Basic the nearer town on the other level, **U** (12, 24, 1): the level
  ignored. No list, no message, no screen below Advanced. At Advanced the list **TR, S, I1, I2, B1,
  B2** (TB and U held visitors), S chosen; at Expert **TR, I1, I2, B1, B2**, B2 (an ally's) chosen.
  Each traveller its town's visitor. The points 2 000 of 2 000 to **1 700** (none, Basic,
  Advanced) and **1 800** (Expert), the day's maximum unchanged; the spell points 50 to **34**
  without Earth Magic and **38** at the three ranks.
- **TWN-8-4 (T-35, TD-41, TD-32): the reading's.** Blue's hero in Red's I1 (Blue's screen): the
  gate's list **B1** alone (Blue's own; B2 held TWN-8-3d; Red's I2 not listed), cancelled. Red's
  day 2, I1 opened from Red's town list with Blue's hero its visitor: the list **I2** alone; chosen,
  **Blue's hero went to I2** (62, 62), its visitor, I1's slot empty, the screen rebuilt for I2: **T-35
  confirmed** (VCMI would refuse). No cost (1 800 of 2 000 before and after); I2's Order of Fire
  at once: **power 1 to 2**, its message (GENRLTXT 583) the only one.
- **TWN-8-1 (TD-43): the reading's.** Five obelisks numbered 0 to 4 by their entrances; both
  factions Castle (game +0x1F6B0); the bonus byte 0. Red's puzzle before any visit 0 pieces, then
  **6, 14, 23, 34, 48** after its first visits (advevent 96 and the puzzle each time): not VCMI's
  9, 19, 28, 38, not the wiki's 13 at v = 2. The ranks **[0, 1, 2, 4, 5, 6]**, then [0, 1, 2, 4 to
  12, 14, 15], [0 to 20, 22, 24], [0 to 32, 35], all 48: each set holds the one before, rank 0
  first, 47 only at 48. The repeat visit: advevent 97, no puzzle, the marks unchanged. The Grail
  drawn without an object (present; (18, 22) and (13, 23), new at each game: inside the box of
  §6).
- **TWN-8-2 (TD-44): the reading's.** Blue's marks its own (every obelisk Red's alone at Blue's
  start; Blue's visits add Blue's bit): **6 and 14** pieces, the ranks **[0, 1, 3, 4, 5, 10]** and
  [0, 1, 3 to 12, 14, 16], not Red's; the pieces through the Castle's one table (`puzzle_piece_order`
  0x681F64, 9 × 48 i16): Red's six 2, 7, 47, 4, 19, 45, Blue's 2, 7, 39, 4, 19, 46. A model of
  `puzzle_pieces_revealed`'s walk (§5; MSVC's `rand`, `random_between`, the seed colour × 424909 +
  423869; a throwaway program, not committed) gives every recorded rank set of both colours
  exactly.
- **TWN-8-5 (T-39, TD-46, §7): the reading's.** The Grail object with radius 0 and no Obelisk:
  **the Grail present on (30, 30)**, finder none; the object leaves nothing on its tile (walkable,
  its class 0: the editor's mark only; the wiki's "no obelisks, no Grail" does not hold for a
  placed Grail). TWN-8-5b, not moved, 2 600 of 2 600 points; the hero screen with the Boots taken
  off: **2 600 points, the day's maximum 2 000**; its dig **GENRLTXT 57**, no Hole, nothing spent
  (**T-39 observed**). Day 2: TWN-8-5a with 64 artifacts on the Grail's tile (2 000 of 2 000):
  **248**, no Hole, its points kept, the Grail still present; TWN-8-5b (full points): **60, a Hole,
  points 0**. Day 3: TWN-8-5 on the Grail's tile: **59** then the Grail's description, **the Grail
  in its backpack**, a Hole (`AVLholg0` on grass), **points 0** (the maximum 2 000 kept), present
  0, the finder **Red**.
- **TWN-8-6 (T-40, TD-48): the reading's half, then not.** Blue won (a hot seat's battle of two
  humans has no auto combat: both sides attacked); **Blue's hero took the Centaur's Axe and not the
  Grail** (`capture_skips_grail`); but **the loser's record held nothing** right after the battle
  (no worn artifact, an empty backpack, one Pikeman: its type's first starting stack, as
  `hero_leave_game`'s draw gives; the type free), and hired again from C1's tavern (the pool
  narrowed, Orrin hired first, TWN-8-6 the replacement offer; the other offer drawn, Vokial in
  one run, Ingham in the other) **it came back without the Grail**.
  **The Grail leaves the game with its defeated carrier** (the wiki's "lost with its hero"; VCMI's
  erasure): §8.4's "the loser's record keeps it" was inferred, and wrong. Which function clears
  the loser's artifacts after the capture is not read (not `battle_capture_artifacts`, which skips
  the Grail without removing it, nor `hero_leave_game` as read at E09 T32; T83 reads it). **T-40
  does not arise** (nothing to return; by decision 286's own terms, no question).
- **TWN-8-7 (T-36): the reading's.** At MT's Artifact Merchants (the sale's screen) **the Grail
  offered at 1 of every resource**; sold for gold: **+1 gold**, the Grail gone, no message; the
  stock unchanged (no Grail in it). The draws of the stock and the starting gold differ between
  runs, nothing else.
- **TWN-8-8 (TD-47): the reading's.** Both Red (two Castles with the Colossus, two Ramparts with
  the Spirit Guardian) and Blue (one of each): **morale +2, luck +2** in the hero screen, each
  window one building's line (BLDGSPEC 9, the Castle's 26; BLDGSPEC 20, the Rampart's) "+2": once
  per hero, not per town (VCMI's +3 capped). The army's factions and its undead show no line there
  (the spec's base of −1 assumed them: the hero's own morale holds no army part); the verdict
  stands either way (+3 per town).

## 14. Not read

The computer's paths beyond §10's pointers; how the computer passes the town list dialog; the town
list dialog's rows past the list (inferred disabled); `sub_4CD170` (a rumour of the Grail's direction
at the new game, with the taverns' rumours); `puzzle_opening_proc` 0x5FCB10 (another window opening the puzzle); the Altar's
experience for the special class; whether the Grail's mark is the path cross (its picture); the fog of
allies at a Town Portal's or Castle Gate's arrival; a map hero's tile word at `grail_place`'s time;
whether a Grail object's anchor is its only tile (1 × 1 templates assumed).

## 15. The checkpoint (`TWN-Q43`, the user, 2026-12-04)

Asked interactively at T73's end (`AskUserQuestion`, a round of four and one more, a recommendation
each) after §0 to §14 were written; the epic's decisions 277 to 281:

- **TD-37 to TD-48 the original's** (§12.1; recommended), batch TWN-8 checking TD-40, -43, -44, -47.
- **T-34 fixed in every profile** (recommended): the puzzle a pure view.
- **T-35 `fix-optional`** (the user's choice; `faithful` recommended): `faithful` the original's
  (the visitor whoever owns it), `strict-fixed` the visitor's owner's only (VCMI's); the flag waits
  for row TWN-8-4.
- **T-36 `faithful`** (recommended).
- **§12.3's ten agent's calls accepted** (recommended); T-37 and T-38 fixed by construction, T-41
  `faithful`, T-39 and T-40 to T74 with rows TWN-8-5 and -6.

**At T74** (`TWN-Q44`, the user, 2026-12-05; the epic's decisions 285, 286, 284): T-39 fixed by
construction (the engine has no hero screen; row TWN-8-5 recorded, not followed); T-40 `faithful`
(row TWN-8-6 confirms); T-41 does not arise (the puzzle never shows the Grail's mark, decision 284).
The quirks are `TWN-QUIRK-28` (T-34) to `-34` (T-40), entered by their build tasks (design note
`E09-design.md` §155). **At T75** (batch TWN-8, §13.1): T-35, T-36 and T-39 observed; row TWN-8-6
did not confirm T-40, so by decision 286's own terms the build follows the row (the Grail leaves
the game with its defeated carrier) and `-34` is not used.
