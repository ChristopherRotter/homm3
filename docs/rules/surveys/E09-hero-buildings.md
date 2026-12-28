# E09 hero-buildings survey (E09 T62): the buildings a hero visits once, the Stables, the Treasury, the Mystic Pond, the Lighthouse, the Lookout Tower, the Cover of Darkness, the Necromancy Amplifier, the town's creature upgrade

Date: 2026-12-01. Scope: E09 increment 7 (the buildings for heroes and the map, with the town's
creature upgrade; the epic's decisions 197, 234 to 236), input for T63's ADR amendment drafts, the
design note's Part I and the cut. **T62 then T63 in one session** (the user at its start, decision
238): the readings, the comparison and the census done by sub-agents, one narrow job each and at
most two at a time, each writing a notes file the session merged. Input, not rules (`README.md`):
a fact becomes binding when a task writes it into the catalog with its sources and tests.

Terms: a town's **visitor** is its visiting hero (+0x10), its **garrison hero** the one in the
garrison (+0xC). A **building a hero visits once** gives a hero a primary skill or experience once
per town: the Tower's **Wall of Knowledge**, the Inferno's **Order of Fire**, the Dungeon's
**Academy of Battle Scholars**, the Stronghold's **Hall of Valhalla**, the Fortress's **Cage of
Warlords**; a hero's **marks** record the towns it has used. Building ids are **the
executable's** (0 to 43, the faction's specials at 17 and 21 to 23) unless the text says "the
pack's slot", which is the map's (h3m) building bit and differs for every building of this survey
(the Stables: slot 20, id 21; the Hall of Valhalla: slot 21, id 23; §1). The **upgrade** is the
town's creature upgrade: a stack replaced by its upgraded creature where the level's upgraded
dwelling (id 37 + level) stands.

**Sources** (retrieved 2026-12-01):
- `original-data`: a code reading of the user's `Heroes3.exe` (SoD 4.0 Complete, SHA-256
  `aac39e8c…`); every address cited has an entry in `docs/exe/map.toml`. The readings follow the
  human player's path (the town screen, the new day, week and month, the visit) and name the
  computer's where it differs (§11). Each section names what it read whole and in part.
- VCMI 1.7.5 (GPL-2+, tag `1.7.5`, commit `6901839ae976`), read from the tag's sources (a sparse
  clone of `lib`, `server`, `config`, `client/windows`; §12).
- The wiki (heroes.thelazy.net; §12, each page's URL there).
- The census: the 160 maps of the installation (§1), a throwaway example over `h3_map::read`,
  `h3_map::import` and `GameState::new` (seed 0), not committed.

## 0. Findings in short

- **The buildings a hero visits once** (§2): one function, `town_visit_buildings` 0x5BD8E0, gives the
  Wall of Knowledge (Tower 23) +1 Knowledge, the Order of Fire (Inferno **23**, not 22) +1 Spell
  Power, the Academy of Battle Scholars (Dungeon 23) 1 000 experience **raised by Learning**, the Hall
  of Valhalla (Stronghold 23) +1 Attack and the Cage of Warlords (Fortress 17) +1 Defence, once per
  hero and town (a mark per town index on the hero, cleared only when a hero record is built or
  reset: **a re-hired hero keeps it**; none before the building stands). No owner, team or cap test:
  the +1 is an unbounded byte (ADV-QUIRK-13's class).
- **Who and when** (§2.3, **TD-32**): the garrison hero then the visitor **at every opening of the
  town screen** (an ally's too), at a build (a town event's too), the hired hero, the Castle Gate's;
  nothing at a siege's capture or a Town Portal's arrival until the screen next opens. VCMI: the
  entering hero at its entry, Town Portal included.
- **The Stables** (§3): the map's flag and +400 (MOVEMENT.TXT), at once and on land to the week's end,
  no Cavalier upgrade. **The Treasury** (§4.1): trunc(gold / 10) per Treasury on the week's first day,
  before the income, outside the handicap and the computer's bonus (**TD-33**, not modelled yet).
  **The Mystic Pond** (§4.2): 1 to 4 of one rare resource drawn for every Pond town on the week's
  first day (neutral too) and **paid to the owner automatically**, on after the Fountain.
- **The Lighthouse** (§5, **T-30**): every Castle Lighthouse on the map, whoever owns it, adds 500 to
  **every** hero's sea points; the wiki calls it a bug, VCMI gives it to the owner's heroes.
- **The Lookout Tower** (§6.1): a Tower's sight radius 20 (else 5), at the build, a capture, the new
  game. **The Cover of Darkness** (§6.2, **TD-34**, **TD-35**): on each new day from day 2 (never day
  1, never at the build), radius 20.5, every player outside the owner's team (a neutral town's: every
  player), then one re-reveal of every player's objects with team vision.
- **The Necromancy Amplifier** (§7, **TD-36**): +0.10 per Necropolis of the hero's owner with it, the
  Soul Prison +0.20, unbounded before the cap 1.0, only with the skill (the Cloak alone 0.30).
- **The upgrade** (§8): the creature dialog, from the town screen **or the Kingdom Overview with no
  visit**; the town faction's base creature of a level whose upgraded dwelling stands; the whole
  stack for max(0, Δ) × count of each resource, paid by the current player (an ally's visitor pays
  for its own); a type-6 specialty's upgrade replaces the town's in the town screen. The price wraps
  in 32 bits (**T-31**). The computer's visit (§11) upgrades the visitor's stacks by the same price,
  computed inline: the answer to E31's question.
- **The Thieves' Guild's tie** (§9): the first strictly greater in the player's hero list, confirmed.
- **T-29** (§10): the original gives no battle for an owner's step onto another team's hero on its
  own town's gate and opens the town screen, from which the owner can strip that hero (an exploit;
  no shipped map). The engine's siege today merges the owner's garrison into the enemy's army; VCMI
  makes it a field battle.
- **The census** (§1): the twelve buildings stand at the start in 26 towns (22 neutral); no hero
  starts in a town with a building visited once or the Stables, no map has a garrison hero, no hero
  starts on water; 13 owned towns on 7 maps can upgrade on day 1.
- **The second look** (a fresh sub-agent, ten claims: the five gains and their tests, the Academy's
  arithmetic, the callers and the marks' writers, the Treasury, the Pond, the Lighthouse, the Cover,
  the Necromancy towns, the upgrade's reach and price, T-29's step and services): nine confirmed, one
  in part (the hero constructors also clear the marks, §2.2).

## 1. The census (the 160 maps of the installation; a throwaway example, not committed)

All 160 maps (49 RoE with the Tutorial, 55 AB, 56 SoD) import and build with the original packs
(RoE to SoD, `base:faithful`), none refused, every pack key of this survey present. Random towns
(876 of 1 468) take a faction by alignment, owner or a uniform draw, so the per-faction counts of
random towns, the main towns' heroes, random heroes and drawn neutral garrisons are seed 0's; every
count of the twelve buildings is seed-independent (no random town's custom set builds or forbids
slots 18 to 21, and no event of one builds them).

### 1.1 Towns

1 468 towns: 592 fixed, 876 random (829 without alignment, 47 aligned); 574 custom building sets;
889 owned at the start, 579 neutral. No fixed Conflux on any map.

| Faction | fixed owned | fixed neutral | random owned (seed 0) | random neutral (seed 0) | total |
|---|---:|---:|---:|---:|---:|
| Castle | 53 | 66 | 109 | 39 | 267 |
| Rampart | 42 | 41 | 5 | 0 | 88 |
| Tower | 35 | 34 | 36 | 59 | 164 |
| Inferno | 56 | 24 | 84 | 33 | 197 |
| Necropolis | 18 | 14 | 10 | 33 | 75 |
| Dungeon | 50 | 39 | 121 | 35 | 245 |
| Stronghold | 41 | 21 | 26 | 61 | 149 |
| Fortress | 32 | 26 | 135 | 17 | 210 |
| Conflux | 0 | 0 | 36 | 37 | 73 |

### 1.2 The buildings at the start, forbidden, built by an event

The twelve stand at the start in **26 towns on 18 maps, 22 of them neutral**; `#n` is the town's
index. *E09 T71a's census (`h3-map`'s `original_data`): **27** towns: the rows hold 36 standing,
nine of them a town's second (Pandora's Box #26 and Valleys of War #3 the Pond and the Treasury,
the four Lookout towns the Wall of Knowledge, the three Cover towns the Amplifier); every row as
here.*

| Building (pack slot) | Built at the start | Forbidden by the map | Built by a town event |
|---|---|---|---|
| Stables (20) | 5 neutral: Back For Revenge #17 and -Allied #17, For Sale #3, The Challenge #6, #7 | Vial of Life #4 (neutral) | none |
| Lighthouse (18) | The Mandate of Heaven #0 (neutral, its Shipyard built) | none | none |
| Mystic Pond (18) | 5 neutral: Island of Fire #0, Pandora's Box #26, Peacemaker #0, Race for Ardintinny #5, Valleys of War #3 | none | none |
| Treasury (20) | 3 neutral: Good Witch Bad Witch #1, Pandora's Box #26, Valleys of War #3 | Faeries #1 to #4 (pink, computer only) | none |
| Lookout Tower (20) | 4 neutral: A Viking We Shall Go #19 and -Allied #19, Back For Revenge #15 and -Allied #15 | none | none |
| Wall of Knowledge (19) | the same 4 and The Mandate of Heaven #4, neutral | none | none |
| Order of Fire (20) | Pandora's Box #27 (neutral) | none | none |
| Cover of Darkness (18) | Back For Revenge #16 and -Allied #16 (neutral); **Knee Deep in the Dead #0 (blue)** | none | Back For Revenge #16 and -Allied #16, day 130, every colour, humans only: **already standing** |
| Necromancy Amplifier (19) | Back For Revenge #16 and -Allied #16 (neutral); Knee Deep in the Dead #0 (blue); Undead Unrest #0 (orange) | Hoard #8, Hoard (Allies) #8 (orange) | none |
| Academy of Battle Scholars (20) | Caught in the Middle #9 (neutral) | none | none |
| Hall of Valhalla (21) | **Good to Go #2 (orange), The Challenge #0 (pink)**, both computers | none | none |
| Cage of Warlords (18) | **Good to Go #3 (green, computer)**; Serpents Treasure #4 (neutral) | A Viking We Shall Go #26 and -Allied #26 (neutral) | none |

The built game's forbidden sets equal the map's for all twelve. The Lighthouse is forbidden
nowhere, though 243 of the 267 Castle towns have no boat spot and so the Shipyard forbidden
(TWN-SET-011): there it is unbuildable by its requirement alone.

### 1.3 Heroes in such towns at the start

**No hero starts in a town with one of the five buildings visited once or the Stables**, on any
map; the owned towns with one (Good to Go #2 and #3, The Challenge #0) have no hero at the start.
The one hero in a town of the twelve is Undead Unrest's Nagash (orange's main town's hero, its
visitor) beside the Necromancy Amplifier. **No map has a garrison hero at the start** (561
visitors: 538 main towns' heroes, 23 heroes TWN-SET-010 moves), and **no hero starts on water or in
a boat**.

### 1.4 The upgrade at the start

93 towns on 36 maps have an upgraded dwelling at the start (50 owned, 43 neutral):

| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | any |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| owned towns | 48 | 27 | 24 | 10 | 4 | 4 | 4 | 50 |
| neutral towns | 36 | 37 | 30 | 24 | 25 | 16 | 18 | 43 |

26 towns hold a stack of the town's base creature of a level whose upgraded dwelling stands there
(44 stacks: 24 a visitor's, 20 a garrison's). **Owned, upgradable on day 1: 13 towns on 7 maps**
(seed 0 where a random town, a main town's hero or a random hero is involved):

| Map | Town | Owner | Whose army | Stacks |
|---|---|---|---|---|
| Fort Noxis | #1 random, Fortress | red | visitor (main town's hero) | Gnoll 10 |
| Free for All | #0 Castle; #8 Rampart | red; blue | visitors (main towns' heroes) | Pikeman 16, Archer 7; Centaur 12, Dwarf 5 |
| Good to Go | #0 random, Fortress; #1 random, Dungeon | red; blue | visitors (random heroes) | Gnoll 20, Basilisk 6; Troglodyte 35, Harpy 5, Beholder 4 |
| Hoard, Hoard (Allies) | #1, #2 Stronghold; #6 Fortress | green, orange; blue | visitors (placed) | Goblin 15 and 21; Goblin 20; Gnoll 20 |
| The Gauntlet | #2 Inferno | purple | visitor (placed) | Imp 24, Gog 4 |
| Wings of War | #0 Castle | orange | garrison; visitor Coronius | Griffin 10 × 4; Griffin 50 × 4 |

The 13 neutral towns' stacks (11 maps) are garrisons, upgradable only after a capture. *E09 T71a's
census: the 13 towns are on **12** maps (A Viking We Shall Go and its allied copy, Caught in the
Middle, Faeries, For Sale, Good Witch Bad Witch, Island King and its allied copy, Loss of
Innocence and its allied copy, The Mandate of Heaven, Thousand Islands); the other counts as
here.*

### 1.5 The maps' own objects of the kind

Stables (class 94) 143 on 65 maps; Lighthouses (42) 83 on 54, all neutral at the start; Hill
Forts (35) 146 on 69; Redwood Observatories (58) 284 on 94; Pillars of Fire (60) 70 on 37.

### 1.6 The Cover of Darkness and the Lighthouse's towns

75 Necropolis towns on 50 maps; the Cover is forbidden nowhere. Owned at the start with it built:
**Knee Deep in the Dead #0** (blue, computer only, against red alone). Owned Necropolis towns that
can build it: 28 on 20 maps, with 2 to 7 other players. *E09 T71a's census: 28 is every owned
Necropolis town (§1.1: 18 fixed, 10 random), on 27 maps; 27 on 26 maps can build it (Knee Deep's
stands).* Castle towns with a boat spot: 24 (12
owned); the Shipyard built at the start in 7 Castle towns (one owned: The Mandate of Heaven #2,
red) and 2 Fortress towns; the Lighthouse built only in The Mandate of Heaven #0 (neutral), beside
red's #2.

### 1.7 T-29's case

The 23 heroes on a town's entrance (21 placed, 2 random) all stand on **their own player's** town:
none on an enemy's, an ally's or a neutral town. T-29 has no shipped case.

## 2. The buildings a hero visits once (`town_visit_buildings` 0x5BD8E0, read whole)

`this` the town, the argument the hero (`ret 4`). Seven branches in turn, each on the town's
faction byte (+0x4) and a building's bit in the **standing** set (+0x150/+0x154 against
`building_bits` 0x66CD98); none returns early (a Dungeon runs the Mana Vortex, then the Academy).
**No owner, team, day or cap test in the function.**

| Branch | Faction | Building (id) | Mark test | Gain | GENRLTXT | Mark written |
|---|---|---|---|---|---|---|
| the Mana Vortex (E09 T42b, `E09-guild.md` §15) | 5 | 21, with the week's flag +0x33 | none | spell points | 580 | none |
| the Stables (§3) | 0 | 21 | the hero's +0x105 bit 1 | movement | 581 | +0x105 bit 1 |
| **Wall of Knowledge** | 2 Tower | **23** (0x5BDA32) | 0x5BDA60 | Knowledge +0x479 +1 (0x5BDA98) | 582 | 0x5BDA93, before the gain |
| **Order of Fire** | 3 Inferno | **23** (0x5BDAE7) | 0x5BDB15 | Spell Power +0x478 +1 (0x5BDB4D) | 583 | 0x5BDB48, before |
| **Academy of Battle Scholars** | 5 Dungeon | **23** (0x5BDB9C) | 0x5BDBCA | experience (0x5BDC63, §2.2) | 584 | 0x5BDC57, after the message, before the experience |
| **Hall of Valhalla** | 6 Stronghold | **23** (0x5BDC68) | 0x5BDC96 | Attack +0x476 +1 (0x5BDD3B) | 585 | inline 0x5BDD08, after the message, before the gain |
| **Cage of Warlords** | 7 Fortress | **17** (0x5BDD49) | 0x5BDD77 | Defence +0x477 +1 (0x5BDE1C) | 586 | inline 0x5BDDE9, the same |

- **The ids:** the Order of Fire is the Inferno's **23**, not 22 (22 is the Castle Gate);
  `building_bits` +0x88, +0xA8, +0xB8 hold 1 << 17, 1 << 21, 1 << 23 (data read). The earlier
  survey's line (`E09-towns.md`, "the only loads of 23's bit outside the setup are
  faction-tested") is confirmed with a precision: 0x5BD8E0 loads 23 for four factions (2, 3, 5, 6:
  0x5BDA42, 0x5BDAF7, 0x5BDBAC, 0x5BDC78), not the Tower's alone.
- **The gains:** each primary skill is a byte of `i8[4]` at +0x476 (Attack, Defence, Spell Power,
  Knowledge) raised by `inc` with **no clamp and no test of 99 or 127**. The readers clamp
  (`hero_primary_clamped` 0x5BDE40: above 99 reads 99, 0 or below 0, or 1 for Power and Knowledge),
  so a hero at 99 gains nothing visible (stored 100) and at 127 the byte wraps to -128 (read 0 or 1):
  the class of E08's quirk candidate A-9 (`E08-progression.md` §5).
- **No refusal:** the mark and the gain always go together. The message goes to the **hero's**
  owner (+0x22) when a human here (`player_id_is_human_here` 0x4CE970), the Mana Vortex's alone to
  the town's owner (+0x1); a marked hero sees nothing.

### 2.1 The Academy's experience

`crt_ftol(hero_learning(hero) × 1000.0f)` (0x5BDBF9 to 0x5BDC04; the f32 constant 0x63E4F0, shared
with the Learning Stone `visit_learning_stone` 0x4A638F): **Learning applies**, 1 000 without it,
1 050, 1 100, 1 150 at Basic, Advanced, Expert (`hero_learning` 0x4E4840 read whole: 1 + the
skill's f32 0.05, 0.10, 0.15, each a hair above the decimal; a Learning specialist's product is stored as f32 at 0x4E4896 and loses 1 at many levels, 1 054 for 1 055 at
level 2, but no SoD hero has that specialty). `hero_learning` returns 1 + the f32 value in st(0)
with no store (0x4E4899 to 0x4E48A5), so 1 050.0000007 truncates to 1 050 at any x87 precision. Given by
`hero_gain_experience` 0x4E33B0 with (points, levels 1, tell 1): added to +0x51 (32-bit); above the
scenario's level limit the experience becomes the cap (the excess lost); the levels at once through
`hero_level_up` 0x4DA720 (a human's dialogs inside the town screen, the computer's choice). The
message 584 shows the full amount **before** the experience and its levels; at the level limit the
mark is still set.

### 2.2 The mark: hero +0x121

- **A `std::bitset<48>`**: u32 at +0x121 (towns 0 to 31) and +0x125 (32 to 47), six bytes saved;
  bit = the town's index (town +0x0, a signed byte); an index of 48 or more, or negative, calls
  `bitset_range_error` 0x41B410, which throws (whether a map can hold a 49th town: not read).
- **One mark a town**, shared by the five buildings (no town has two of them, so in SoD per town is
  per building); the Mana Vortex and the Stables do not use it. It is tested and written only in the
  branch that found the building standing: **a visit before the building stands leaves no mark**.
- **Cleared only when a hero record is built or reset** (`game_reset` 0x4BF1A0 → `hero_reset`
  0x4D8720, 0x4D8826 to 0x4D8836; a campaign scenario's hero placement through 0x487020; the hero
  constructors 0x4D85F0 and 0x48AE30, the second look's finding). Every writer and reader found
  (`grep` of `+ 0x121]` and `+ 0x125]`): `town_visit_buildings`, `ai_town_building_value` (test),
  `hero_reset`, the constructors, the save's `hero_write` 0x4D80C0 (0x4D8581) and `hero_read`
  0x4D7A20 (0x4D7F6A to 0x4D7FEB), and whole-record copies that carry the marks unchanged (0x406480,
  0x4603A0, 0x460850, `adventure_battle` 0x4ADBD7 and 0x4ADF80). **Not** cleared by
  `hero_leave_game` 0x4D9EC0 (dismissal, defeat, retreat, surrender), the tavern's hire
  (`town_tavern_hire` 0x5C12E0) or a capture (`town_change_owner` 0x4C61E0): **a re-hired hero keeps
  its marks**; a hero carried into the next campaign scenario starts with none
  (`carried_hero_setup` 0x486590 copies no +0x121).

### 2.3 Who gets it: the callers

| Caller | Heroes, in order | When |
|---|---|---|
| `town_screen_init` 0x5C63C0 (0x5C65C5 to 0x5C661A) | the garrison hero (+0xC), then the visitor (+0x10), each if present | **every opening of a town screen**, no owner test: `town_visit` opens it for a human's hero entering a town of its **team** (own or an ally's, 0x4AB070 to 0x4AB0BF; also after a capture without a battle, 0x4AB237), and the player's own opening from the map |
| `town_build_effects` 0x5BEDE0 (0x5BF17F to 0x5BF1F6) | the garrison hero, then the visitor | with its argument "visit": the human's build (`town_screen_show_build` 0x5D6B13), a town event's buildings (`town_events_apply` 0x5C0053), the computer's purchases (`town_buy` 0x5BF4CE; 0x42BDE0; the Grail 0x52542C); **not** a campaign's starting buildings (0x4846D7, 0x48477B, 0x48478A) |
| `town_tavern_click` 0x5D82B0 (0x5D8441 to 0x5D846C) | the visitor (the hired hero) | after a hire |
| `town_castle_gate` 0x5D8480 (0x5D8600 to 0x5D86C8) | the visitor of the **destination** town | after the move |
| `ai_town_visit` 0x5253D0 (0x52544C, 0x525961 to 0x5259BC) | the garrison hero, then the visitor | at its end, always reached: any town of the computer's team; from `town_visit` and from `ai_hero_turn` 0x526262 (a turn's start on the entrance) |

- **Not callers:** a siege won (0x4AB33D to 0x4AB3BF: the owner changed, the spells learned, no
  town screen), Town Portal's arrival (`hero_relocate_spell` 0x41D360), a hero placed by the map or
  carried at a scenario's start. Those heroes get it **when the town screen next opens** (a human)
  or at the computer's next turn's start on the entrance.
- **An ally's visitor gets it** (the human path opens the screen for a team town, the computer runs
  `ai_town_visit` for one), and so does **an ally's garrison hero** whenever another team member's
  hero enters and the screen opens.
- With both heroes unmarked the garrison hero's message and levels come first.

## 3. The Castle's Stables (building 21)

- **The visit** (`town_visit_buildings` 0x5BD99A to 0x5BDA2D, §2's callers: the garrison hero and
  the visitor at every opening of the town screen, both at a build, the hired hero, the Castle
  Gate's, the computer's visit): a Castle (faction 0) with 21 standing and the hero's +0x105 bit 1
  clear: the bit set (0x5BD9D8), the day's starting points +0x49 and the points left +0x4D each
  **+400** (`movement_bonus_stables` 0x698A94, i32 from MOVEMENT.TXT's "Stables" row by
  `load_movement_table` 0x4D7434; unsaturated adds), GENRLTXT 581 without a picture to a human
  hero's owner. A flagged hero: nothing, no message. No owner, team or boat test. **The bit and the
  amount are the map's Stables' own** (E08), but the town's do not upgrade Cavaliers (the map's
  `visit_stables` 0x4A60A0 does).
- **Later days** (`hero_max_land_movement` 0x4E4990, read whole): at each turn's start
  (`next_player_turn` 0x4C6FE0 sets +0x4D and +0x49 for the player's heroes, its tavern heroes and
  its towns' garrison heroes) the **land** maximum adds 400 while the bit is set (0x4E4D66, after the
  speed × Logistics, the Boots and the Gloves); the sea branch ignores it. A hero starting a turn in a
  boat gets none that day.
- **Cleared on the week's first day** for every hero record (`new_day_week_events` 0x4C8D1F to
  0x4C8D3C, before the income and every turn's start). Not by `hero_leave_game` (a dismissed hero
  keeps it). So a visit on day d gives +400 now and +400 on land at each turn's start to day 7.

## 4. The Rampart's Treasury (22) and Mystic Pond (17)

### 4.1 The Treasury (`player_daily_income` 0x4B8AF0, read whole)

On a week's first day (the date word +0x1F63E == 1, u16; 0x4B8C58), for each **owned** town (owner
+0x1 ≥ 0) that is a Rampart with 22 in its **every-built** set (+0x158/+0x15C; 0x4B8C62): the
owner's income gains **trunc(gold / 10)** (signed i32, `imul 0x66666667`), gold being the owner's
treasury (player +0xB4) as day 7 left it, **before** the day's income (`new_day` 0x4C7FE0 adds the
income after the draws, 0x4C81DD to 0x4C821F). Each Treasury adds a tenth of the **same** gold (n
Treasuries n × trunc(G / 10), not compounded); no cap, no message, the owner's alone. The game's
first day runs no `new_day`, so the first interest is day 8. **Not scaled** by the computer's
difficulty bonus or the handicap (their loops cover resources 0 to 5; gold's factors live in
`player_gold_income` 0x4C7930, which this bypasses). Unsaturated i32: several Treasuries over a long
game can overflow. Other callers of `player_daily_income` (`town_popup` 0x416CE4, the computer's
turn) only project the income.

### 4.2 The Mystic Pond (`new_day` 0x4C8111 to 0x4C81D6; `player_daily_income` 0x4B8CA3 to 0x4B8CD4)

- **The draw** on a week's first day, for every town in order **whatever its owner** (neutral
  included): a Rampart with 17 in its every-built set draws `random_between(0, 3)` (0x4C818D) for the
  resource (table 0x63E668: 1 mercury, 3 sulfur, 4 crystal, 5 gems) into **+0x38** (i32), then
  `random_between(1, 4)` (0x4C81A6) for the amount into **+0x34** (u8); any other town +0x38 = -1,
  +0x34 = 0. `random_between` is one C-library draw each (the shared stream).
- **The payment**, the same day: the owner's income gains +0x34 units of +0x38 (owned towns only,
  inside the Treasury's gate), added to the treasury before any turn: **paid automatically, no
  visit**; a neutral town's draw is discarded. The amount goes through the computer's bonus and the
  handicap like any resource 0 to 5.
- **What the player sees:** the click on 17 (`town_screen_proc` 0x5D3D06) or the description of 21
  (`town_building_description` 0x5D2A40) shows GENRLTXT 678 (nothing yet) while +0x34 is 0, else 679
  with the week's amount and resource. The fields stay for the week (the display), untouched by a
  capture; `town_init` 0x5BDEE9 sets 0 and -1; the save packs them in one byte with the Mana Vortex's
  flag (`town_write` 0x5BD2F0, `town_read` 0x5BCD60: a -1 resource reloads as 7, always with amount
  0).
- **After the Fountain of Fortune** (21 supersedes 17 in +0x150): every test reads the every-built
  set, so the Pond goes on producing. **Its first week is empty** (no draw at the build or the new
  game): a Pond built at the start first pays on day 8.

## 5. The Castle's Lighthouse (17)

`hero_max_land_movement` 0x4E4990's sea branch (from `hero_max_movement` 0x4E4D90 with the at-sea
flag, `hero_boards_boat` 0x4A1083, `hero_lands_from_boat` 0x49E6BC), 0x4E4A81 to 0x4E4B03: for
**each town on the map** that is a Castle with 17 in its built set (+0x150): **+500**
(`movement_lighthouse` 0x698B0C, MOVEMENT.TXT's "Lighthouse" row). **No owner test**: every
Castle Lighthouse, neutral, an enemy's, an ally's or one's own, adds 500 to **every hero's** sea
maximum (the computer's estimates of enemy heroes included). The map's Lighthouses (class 42; the
same function 0x4E4A0E to 0x4E4A32) count only the hero's own owner's (`count_owned_records`
0x4BAE70 with 100), and the Sea Captain's Hat adds 500 with the same global; all stack. It acts only
when the sea maximum is computed (a turn's start in a boat, boarding, landing): building or losing
the town changes nothing before then. E08's A-30 (ADR-0013 point 13.6) left this to E09: the
wiki's text and VCMI give the town's Lighthouse to its owner's heroes only (§12).

## 6. The Tower's Lookout Tower (21) and the Necropolis's Cover of Darkness (17)

### 6.1 The Lookout Tower: a town's sight radius

`reveal_owned` 0x4C7C50 (its town loop 0x4C7CC0 to 0x4C7E14 re-read): a town's radius is **5**
(0x4C7CDF), **20** for a Tower (faction 2) with 21 in its built set (0x4C7D0E); no other faction,
fort level or building changes it; a neutral town (owner -1) is skipped. `reveal_disk` 0x49D160 (read
in part) reveals for the owner and every player of its team the tiles with √(dx² + dy²) ≤ r + 0.5
(f64; for 20: dx² + dy² ≤ 420), on the town's level only. **When:** at the build
(`town_build_effects` 0x5BEDE0, 0x5BF0E3 to 0x5BF10C: a Tower's 21 reveals at 20, every builder
included); at a capture for the new owner (`town_change_owner` 0x4C61E0: 5, then 20 for a Tower with
21, 0x4C6475 to 0x4C64D6); at the new game (`reveal_owned` from `adventure_manager_start`); **no
reveal of its own on a new day** (`reveal_owned` runs on a new day only after a Cover hid tiles,
§6.2). No message.

### 6.2 The Cover of Darkness

- **When:** on the new day only. `new_day` 0x4C7FE0 (read to 0x4C8130), after the date, the week's
  and the month's work, the towns' and heroes' day flags, calls **`cover_of_darkness_hide` 0x4C7BA0
  (0x4C8101)** and, when it returns true, `reveal_owned` (0x4C810C), before the Mystic Pond's draw
  and the income. `new_day` runs only when the turn order wraps (`next_player_turn` 0x4C71CC):
  **never for day 1**, so a Cover standing at the start first hides on day 2 (Knee Deep in the
  Dead's blue town, §1.6). **Nothing at the build** (`town_build_effects` has no case for 17); a
  town event naming a standing building skips it (`town_events_apply`, 0x5C000C), so Back For
  Revenge's day-130 event changes nothing.
- **Which towns** (`cover_of_darkness_hide`, read whole): every town that is a Necropolis (faction
  4) with 17 in its built set, **with no owner test**; for each, `hide_disk` 0x49D3D0 (read whole)
  at the town with radius 20 and the town's owner.
- **The hide** (`hide_disk`): within √(dx² + dy²) ≤ 20.5 (f64; dx² + dy² ≤ 420) on the town's
  level, each tile's vision word keeps only the owner's team's explored bits and the guard flag
  (bit 8): **every player outside the owner's team loses the tile** (a defeated one too); allies
  keep it; **a neutral town's Cover hides the area from every player**. Changed tiles go into a
  change record on game +0x4E7AC (its purpose not read).
- **What comes back:** after all the hides (in town order), **one `reveal_owned` for every
  player** and its team around its heroes (their scouting radius), towns (5, or 20 with the
  Lookout), mines and Lighthouses, dwellings and garrisons (3) and Shipyards (3). Not re-revealed:
  past exploration, the Redwood Observatory, the Pillar of Fire, the Hut of Magi, the Cartographer,
  the View spells. `reveal_owned` is map-wide, so on any day a Cover stands anywhere every player's
  objects re-reveal around themselves everywhere.
- The map's Cover of Darkness object (class 15, `visit_hide_area` 0x4A14B0, inferred) hides with the
  same function at radius 20 for the visitor: E08's, pointer only.

## 7. The Necropolis's Necromancy Amplifier (21) and Soul Prison (26)

`hero_necromancy_power` 0x4E3CD0 (read whole; `this` the hero, the argument the cap; returns f32):
1. The skill's base by level (+0xD5; f32 table 0x63E9B8: 0, 0.10, 0.20, 0.30); **with no skill**,
   step 5.
2. A Necromancy specialist: × (f32(level) × 0.05 + 1), one rounding to f32.
3. The Amulet of the Undertaker (54) +0.05, the Vampire's Cowl (55) +0.10, the Dead Man's Boots (56)
   +0.15, each once, worn or through its combination (the Cloak of the Undead King, 130, gives all
   three).
4. **The towns:** for each town of the **hero's owner** (the player record's town list, in order)
   that is a Necropolis: 21 in its every-built set +0.10, 26 (the Soul Prison) +0.20 (0x4E3E41 to
   0x4E3EBC). **Per town, summed, no limit on the count**; an ally's towns do not count; the town
   need not be near or visited. Then step 6.
5. Without the skill: the Cloak (130) worn gives +0.30, **nothing else** (no Amplifier, no Soul
   Prison).
6. With the cap argument: above 1.0 → 1.0 (no lower clamp).

Every step stored as f32; the sums of 0.10 steps land on or a hair above the decimal (0.70000005),
and those meant as 1.0 at 1.0 or 1.0000001, capped: no truncation loss found. Callers: the battle's
end `battle_end` 0x477470 at 0x4775A1 (cap 1; no raising at 0 or below) and the simulated battle's
`sim_necromancy` 0x426DF0 at 0x426DFE (cap 1, then +0.02, the simulation's alone); the computer's
artifact values (cap 0). The engine's Necromancy (E08 T19a2b, the adventure lane's) waits for this
factor (the queue archive's note).

## 8. The town's creature upgrade (`creature_dialog` 0x4C6C50, read whole)

### 8.1 Where it is offered

The creature dialog offers the upgrade only when its caller passes a town and it is not a
right-click popup (`creature_dialog_create` 0x5F3B50 clears the upgrade and the dismissal for a
popup; the button `creature_dialog_upgrade_button` 0x5F6AE0). Of its twelve call sites, two windows
pass a town:

| Site | Window | Hero passed | Upgrade |
|---|---|---|---|
| 0x5D4D6C (`town_garrison_click`) | the town screen, a row's stack clicked twice | the row's (the garrison hero, the visitor, none for the town's own garrison) | **yes** |
| 0x51F629, 0x51F683 (`kingdom_overview_click`) | **the Kingdom Overview's towns page**, a town's garrison or its visitor's stack, a left click | none | **yes, with no visit** |
| 0x4DDA3F (`hero_screen_proc`), 0x5AF459 (`swap_army_click`), 0x51F02A, 0x5D4D21 | the hero screen (also opened from a town), the heroes' meeting, the overview's heroes page, the Garrison object | the hero | a specialty's only (below) |
| 0x5D41F6, 0x5D09F6, 0x5C9AF2, 0x5EE915 | popups, the Thieves' Guild, the market's sale | — | no |

The town screen views a row only when its owner is the current player (`town_screen_hover`
0x5C77A0 → `town_garrison_hover` 0x5C7400, else `town_garrison_hover_other` 0x5C8080, never the
view's mode). The overview's towns page takes the town from the viewer's town list.

### 8.2 The test (0x4C6C89 to 0x4C6D58)

1. The creature's faction (record +0x0, i32) equals the town's (+0x4), else none; in game version 0
   (`[game]+0x1F698`, RoE) the four elementals 112 to 115 have none.
2. The creature is the town's **base** creature of some level L (the town creature table
   `town_creatures` at faction × 14 + L), and the **upgraded dwelling 37 + L stands in the
   every-built set** (+0x158/+0x15C); the base dwelling and the hordes are not tested. A dwelling
   built today counts at once (no day mark).
3. The upgrade is `creature_upgrade` 0x47B1A0's (read whole): the table's entry L + 7.
4. **A hero's specialty of type 6** (Gelu's, Dracon's; the specialty table 0x679C80) **replaces** it
   when the creature or its town upgrade is one of the specialty's (0x4C6DE8): in the town screen
   Gelu's Archers become Sharpshooters; the overview passes no hero, so there they become Marksmen.

### 8.3 Who pays, the price, the effect

- **The current player pays** (`current_player_record` 0x69CCB0) in the test and the payment; the
  town's owner is never read. The dialog's buttons are disabled unless the current player is a human
  at this computer (`creature_dialog_run` 0x5F47F0, `player_is_human_both`); the computer never opens
  the dialog (§11).
- **An ally's visitor** in a town of its team upgrades **its own** stacks by the host town's faction
  and upgraded dwellings, paying from its own treasury; the host's garrison row it cannot view.
- **The price** (`upgrade_cost` 0x54E750, read whole): per resource **max(0, upgrade's cost −
  creature's cost) × count** (record +0x20, i32; `imul`, wraps), **the whole stack** (no part, no
  slider), one stack a dialog; the button disabled (state 8) when any resource is short.
  Computed three times with the stack's count at the opening: the button's test (0x5F41B3), the
  question's pictures (0x5F4D95), the payment (0x4C6EEE).
- **The question:** GENRLTXT 208, yes or no (`message_box` style 2), pictures gold and the highest
  rare resource with a price (0x5F4D9A). **After yes** (0x4C6EDF to 0x4C6F19): the prices subtracted
  from the current player's treasury (no second test), the slot's creature replaced, **the count
  kept**; no merge with another stack of the upgrade, nothing else written; the resource bar redrawn.

| | The town (creature dialog) | E08's Hill Fort (`E08-trades.md` §13) |
|---|---|---|
| Which stacks | the town faction's base creature of a level whose upgraded dwelling stands | any town's base creature (`creature_is_unupgraded` 0x47B120), any faction |
| Per resource | max(0, Δ) × count | max(0, Δ) × count |
| Gold factor | none (100 %) | by level 0, 0.25, 0.5, 0.75, 1, 1, 1 (`hill_fort_gold_factors` 0x63EB4C) |
| Part of a stack; several at once | no; no | no; all (item 204) |
| Unaffordable | button disabled | the row's state 2 |
| Confirmation | GENRLTXT 208 | none |

Example: 10 Pikemen to Halberdiers (60 → 75 gold) cost 150 gold in a town, nothing at the Hill Fort
(level 1 free); 2 Angels to Archangels (3 000 and 1 gem → 5 000 and 3 gems) cost 4 000 gold and 4
gems. **The price wraps above 2³¹** (0x54E797; the test 0x5F41CD signed; the payment 0x4C6F06): at
about 1.07 million Angels the button enables and the "payment" adds resources, also at the Hill Fort
and in the computer's inline price.

### 8.4 Prior readings

`E08-trades.md` §13's arithmetic of `upgrade_cost` is confirmed; its phrase that the computer's town
visit calls it is corrected (the computer computes the price inline, §11). `E08-army.md` §3.4's
`creature_dialog` path is now read: the upgrade applied and paid in the caller.

### 8.5 A specialty away from a town (E12 T46, a second look)

The four callers without a town read at their sites; all pass the hero whose army the stack is in:

- **The hero screen** (0x4DDA3F): the screen's own hero, a garrison hero's too when the town opens it
  (0x5D4F23). `hero_screen_view_only` 0x6AA9D8 takes the dismissal, never the upgrade.
- **The meeting** (0x5AF459): the hero of the side of the selected stack (+0x40 by +0x48), so each
  hero's specialty meets its own stacks alone. A stack is selected only of a hero of `viewing_player`
  (0x5AF386 to 0x5AF3A0); in a **hot seat** (game type 3) of a hero of its **team** (0x5AF31F to
  0x5AF364): there the acting player may dismiss a team-mate's stack, or upgrade its specialist's, at
  its own price (the payment reads the current player). Quirk candidate **A-87**: the engine refuses
  both (`AllyHero`, GAM-TEM-003), one rule for every ally as E12 decision 90, VCMI's too.
- **The Kingdom Overview's heroes page** (0x51F02A): the row's hero, of the screen player's heroes
  on the map (the list +0x8 by its count +0x1, 0x51EA30 to 0x51EA6A; no garrison hero).
- **The garrison dialogs** (0x5D4D21, `garrison_dialog_proc`'s flag 1: the Garrison object's and the
  army dialog's): the row's hero +0x74, none for the upper row, so a garrison's or a joining group's
  stack is offered nothing.

Nothing on the path reads a tile, a boat, the movement points or a day. The button is the acting
human's alone (0x5F47F0). The computer has no such upgrade: none of the 30 functions that read the
specialty table 0x679C80 is the computer's; its upgrades are `ai_town_upgrades` 0x52555C (the town's
alone) and `ai_hill_fort_visit` 0x527BB0. In the engine: GAM-MAN-004.

## 9. The Thieves' Guild's best hero: the tie (decision 236 (1); re-read)

`thieves_guild_fill` 0x5DDA10, 0x5DE05D to 0x5DE0DA (re-read for the build task): for each player
the loop runs over the player record's hero list (game +0x20AD0 + 0x168 × p: the count, a signed
byte at +0x1, 0x5DE07A; the ids, i32 at +0x8 onwards, 0x5DE089) **in the list's order**, calls
`hero_army_power` 0x427650 for each and keeps it only when **strictly greater** (`jle` 0x5DE0BC) than
the best so far, which starts at 0: the first of equals in the list's order wins, and a power of 0
is never chosen. This confirms `E09-tavern.md` §3 and the reading behind TWN-TAV-009; the engine's row breaks
the tie by id today, and `AdventureState::hero_list` gives the original's order since E08 T141a
(the adventure lane's note (2), `QUEUE-ARCHIVE.md`). VCMI's best hero is by experience (TD-23,
refuted by batch TWN-4's row 7), so it says nothing on this tie.

## 10. Quirk candidate T-29: another team's hero on the entrance of a player's own town

E10 T3c1's reading (decision 236 (2)), followed whole. Reachable only from a map's placement
(TWN-SET-010); no shipped map has it (§1.7).

- **The setup** (`placed_heroes_setup` 0x4CAE10, `hero_show` 0x4D75D0, both read whole): a placed
  hero (not a prisoner) on a town's entrance, or one column right of it (moved onto it, 0x4CAE95),
  joins its own owner's list and becomes **that town's visitor (+0x10) whatever the town's owner**
  (0x4D769A to 0x4D76D1), a neutral town's included; a second hero on the tile leaves the first the
  visitor.
- **The owner's step onto it** (`visit_hero` 0x4A2800, whole; `town_visit` 0x4AAFD0): the hero is
  stopped, and since the enemy stands on a town's gate (`town_at_entrance` 0x4A28F0) the step goes
  to `town_visit`, which, the town being the current player's team's, opens **the town screen**
  (or `ai_town_visit`): **no battle**, the moving hero stays on its tile. The owner can never attack
  that hero in its own turn. (At a neutral town the same step is the ordinary battle against the
  visitor with the garrison merged, TWN-VIS-002.)
- **The owner's town screen with the enemy visitor** (the owner's turn): the enemy's army shows in
  the lower bar (`town_screen_bars` 0x5C6E10); the owner cannot view, upgrade or take its stacks or
  open its hero screen (the bars' owner tests, `town_screen_hover` 0x5C7B44, `town_hero_hover`
  0x5C7250), and the garrison hero can neither leave nor swap (0x5C7309, 0x5C7338); the Tavern's hire
  is disabled (0x5D821E). But **the services read the visitor with no owner test**: the Skeleton
  Transformer converts the enemy's army (`town_skeleton_transformer_open` 0x5D2F90), the Freelancer's
  Guild sells its creatures and the Artifact Merchants its artifacts **paying the owner**
  (0x5E9FB5, 0x5E9E38), the Castle Gate relocates it to another of the owner's Infernos (0x5D3B6D,
  `town_castle_gate` 0x5D8626), the Blacksmith, the guild's book and the University sell to it at
  the owner's cost, and the owner may move or split its own stacks into the enemy's empty slots
  (0x5C7609; a morale weapon). Each opening also gives the enemy the buildings visited once (§2.3)
  and the guild's spells (0x5C7007). The Kingdom Overview's visitor row tests no owner either
  (`kingdom_overview_click` 0x51F683, Dismiss always offered): whether it lists and dismisses the
  enemy's stacks, the last one included, depends on a part of its drawing not read.
- **The enemy's turn:** selecting its hero lifts it off the town (`hero_hide` 0x4D76E0 sets +0x10 to
  -1); stepping back on is an ordinary siege. A computer enemy's turn start on the gate runs
  `ai_town_visit` with no owner test (0x526262): it builds its Grail there, learns the guild's
  spells, uses the University and the buildings visited once (E31's detail).
- **Impact:** the owner cannot fight the enemy hero on its gate but can strip it from the town
  screen (its creatures and artifacts sold for the owner's gold, its army turned into Skeletons,
  the hero sent away), and feeds it skills and spells meanwhile: an **exploit class**, outside any
  shipped map. The engine's TWN-VIS-002 makes the step a siege against the visitor with the
  garrison merged, as at a neutral or an enemy's town, so none of this arises.

## 11. The computer at these buildings (pointers; E31's readings, `E31-computer-player.md`)

- **The gains** come through the human's code: `ai_town_visit` 0x5253D0 ends by
  `town_visit_buildings` for the garrison hero, then the visitor (§2.3; the buildings visited once
  and the Stables), and the computer's builds run `town_build_effects` with the visit; the Treasury,
  the Mystic Pond, the Lighthouse, the Cover and the Necromancy factor are the same functions for
  every player (§4 to §7; the simulated battle adds 0.02 to the factor, §7).
- **The values:** `ai_town_building_value` 0x52B1E0 values a building visited once behind the same
  mark (AI-STUB-19; the Academy at 1 000 experience **without Learning**, while the gain uses it);
  it has no Castle case (no planned visit for the Stables). `ai_town_build_choice` 0x42AE00 values
  the Treasury on day 7 at the gold × the gold weight / 10, the Pond at twice the mean weight, the
  Castle's 17 and 21 at 0 (built only as requirements).
- **The upgrade** (E31 §3.3, "the upgrades"): at its own town with movement left, for each level
  whose upgraded dwelling stands, each of the **visitor's** stacks of the town's base creature is
  upgraded whole when the treasury covers Δ × count per resource, paid and written in place
  (0x52555C to 0x52566B). It computes the price **inline** (not `upgrade_cost`), **without the
  max(0)** on Δ (no effect with the original costs), without the specialty, never the garrison's or
  the garrison hero's stacks, never through the overview. The town's rule (max(0, Δ) × count, the
  upgraded dwelling, the whole stack) serves it: the answer to the AI lane's E31 question (decision
  234).

## 12. VCMI 1.7.5 and the wiki compared

VCMI read from `config/factions/*.json` (whose ids confirm §2's: the four 23s, the Cage at 17, the
Lighthouse, the Pond and the Cover at 17, the Stables, the Lookout, the Amplifier and the Fountain at
21, the Treasury at 22), `lib/mapObjects/TownBuildingInstance.cpp` (`wasVisitedBefore`,
`assignBonuses`), `lib/mapObjects/CGTownInstance.cpp` (`recreateBuildingsBonuses`,
`fillUpgradeInfo`), `lib/mapObjects/CGHeroInstance.cpp` (`calculateNecromancy`, `fillUpgradeInfo`,
`onHeroVisit`), `lib/CGameInfoCallback.cpp` (`fillUpgradeInfo`), `lib/gameState/GameStatistics.cpp`
(`findBestHero`), `server/CGameHandler.cpp` (`heroVisitCastle`, `visitCastleObjects`,
`buildStructure`, `moveHero`, `upgradeCreature`, `changeFogOfWar`, `onNewTurn`),
`server/processors/NewTurnProcessor.cpp` (`generatePlayerIncome`, `handleTownEvents`),
`server/processors/HeroPoolProcessor.cpp` (`hireHero`). The wiki pages (retrieved 2026-12-01,
`https://heroes.thelazy.net/index.php/<page>`): `Wall_of_knowledge`, `Order_of_fire`,
`Battle_Scholar_Academy`, `Dungeon_town`, `Hall_of_Valhalla`, `Cage_of_Warlords`, `Stables`,
`Treasury`, `Mystic_Pond`, `Lighthouse`, `Lookout_Tower`, `Cover_of_Darkness`, `Necromancy`,
`Necromancy_Amplifier`, `Grail`, `Learning`, `Gelu`, `Tutorial_Manual_Page_7` (no page on the
upgrade's price; the brief's spellings of two pages were refused, the lower-case ones loaded).

| Point | The reading | VCMI 1.7.5 | The wiki |
|---|---|---|---|
| The five gains, once per hero and town, never cleared, none before the building stands | §2 | agrees (per building, the same in SoD) | the amounts; silent on the rest |
| The Academy with Learning (1 050 to 1 150) | §2.1 | agrees | 1 000, "one time"; silent on Learning |
| **Who and when** (§2.3) | every town screen's opening (the garrison hero, then the visitor), a build (a town event's too), a hire, the Castle Gate; not at a capture or a Town Portal's arrival (deferred to the next opening) | the entering hero at its entry, a build (not a town event's), a hire, the Castle Gate **and Town Portal**, walking into an empty enemy town; **never at a screen's opening** | "any visiting hero"; the Dungeon's page: allied heroes too |
| The Stables | §3 | agrees (shared with the map's, +400 now and on land to the week's end, no Cavalier upgrade) | agrees |
| The Treasury | §4.1: trunc(G / 10) before the income, per Treasury, **outside the handicap and the computer's bonus** | the amount agrees; **scaled by the handicap (rounded up) and the computer's weekly bonus** | agrees; silent on rounding and factors |
| The Mystic Pond | §4.2: every town draws (neutral too), paid automatically, goes on after the Fountain, the first week empty | agrees on the reward, the payment and the Fountain; **only owned towns draw**, inside the income, before the week's creature draw | the amounts; silent on the collection |
| **The Lighthouse** | §5: every Castle Lighthouse, every hero | **the owner's heroes only** (`PLAYER` propagator), one +500 per owned Lighthouse | +500 each, cumulative; **every player's heroes, a bug of the original that HotA fixed** |
| The Lookout Tower | §6.1: 20, at the build, a capture, the new game, and with the Cover's re-reveal | agrees (5 + 15; the same disc) | 20; "at each of the owner's turns" (the same visible result: tiles once revealed stay but under a Cover, whose day re-reveals it) |
| **The Cover's time** | §6.2: the new day, before the first player's turn, **never day 1** | **day 1 too** (`onNewTurn` at the start) | **at the start of the owner's turn** |
| **The Cover's spared tiles** | the re-reveal with team vision around every player's heroes, towns, mines, dwellings, garrisons, Shipyards | **the hidden player's own objects only**, every object with a sight radius | the Lookout partly cancels it, the Skyship does not |
| A neutral town's Cover | hides from every player | agrees | silent |
| The Amplifier and the Soul Prison | §7: +0.10, +0.20 per Necropolis of the owner, unbounded, the cap 1.0 | agrees (whole percents, 0 to 100) | agrees; the Soul Prison the owner's heroes only (the manual's "allies" wrong) |
| **Necromancy without the skill** | the Cloak's 0.30 alone | **the Cloak with the Amplifier: 0.40** | silent |
| The upgrade's test, price, payer, an ally's town | §8 | agrees (the army's owner pays) | the upgraded dwelling, the whole stack, the price shown first; Gelu's prices are the differences |
| The upgrade from anywhere | the Kingdom Overview (a town's garrison and visitor) | agrees (a garrison from anywhere, a hero's stacks from any window while it stands in a town) | silent |
| A specialty's upgrade (Gelu, Dracon) in a town | the town screen the specialty's only, the overview the town's only | **both offered**, the player picks; the specialty anywhere | Gelu's page: the specialty's prices |
| T-29: another team's hero on an own town's entrance | §10: no battle, the town screen with it as the visitor | **never that town's visitor: a plain field battle** | silent |
| The Thieves' Guild's tie | §9: the first in the hero list | the first acquired (by experience, TD-23) | silent |

VCMI's own gaps, for the engine's validation: `CGameHandler::upgradeCreature` does not check that the
target is one of the offered upgrades (an `assert` only), and `disbandCreature` lets a hero's last
stack go; the engine refuses both (ADR-0004).

## 13. Disputes, quirk candidates and open points

Ids continue from increment 6: disputes from **TD-32**, quirk candidates from **T-30** (T-29 named
by decision 236).

### 13.1 Disputes (the reading against VCMI or the wiki)

- **TD-32 — who gets the buildings visited once and the Stables, and when** (§2.3, §12). The
  reading: the garrison hero, then the visitor, at every opening of the town screen (an ally's
  garrison hero included), at a build (a town event's too), the hired hero, the Castle Gate's; a
  siege's capture and a Town Portal's arrival give nothing until the screen next opens (the
  computer: its next turn's start on the entrance). VCMI: the entering hero at its entry (and at
  Town Portal's arrival, a walk into an empty enemy town), a build but a town event's, a hire, the
  Castle Gate; never at a screen's opening. Impact: small (a garrison hero has almost always been a
  visitor; the timing of a gain after a capture or a portal), but the state differs (the Academy's
  levels). **Recommended: the reading**, with the engine's triggers the Mana Vortex already has
  (the visit, `TownCommand::Open`, a build, a hire; E09 T49a1, T49a2) and the Castle Gate's in
  increment 8; row TWN-7-1.
- **TD-33 — the Treasury and the Pond against the handicap and the computer's bonus** (§4, §12). The
  reading: the Treasury's gold outside both, the Pond's resource inside both (truncated); VCMI: both
  scaled (rounded up). Impact: none today (neither the handicap nor the difficulty's bonus is
  modelled; E10, E13). **Recommended: the reading**, recorded for when they are.
- **TD-34 — the Cover of Darkness's first day and its time** (§6.2). The reading: the new day,
  before the first player's turn, never on day 1; VCMI: day 1 too; the wiki: at the start of the
  owner's turn. Impact: what the other players see on day 1 near a Cover standing at the start
  (Knee Deep in the Dead, §1.6) and which same-day scouting survives. **Recommended: the reading**;
  row TWN-7-7.
- **TD-35 — the tiles a Cover spares** (§6.2). The reading: everything any player's team's heroes,
  towns, mines, dwellings, garrisons and Shipyards see (one re-reveal for every player with team
  vision); VCMI: the hidden player's own objects only. Impact: a team keeps tiles only an ally's
  objects see. **Recommended: the reading**; row TWN-7-7.
- **TD-36 — Necromancy without the skill** (§7). The reading: the Cloak of the Undead King alone,
  0.30, no Amplifier or Soul Prison; VCMI: 0.40 with an Amplifier. Impact: a Cloak wearer without
  the skill, rare. **Recommended: the reading**; row TWN-7-8.

### 13.2 Quirk candidates

- **T-29 — another team's hero on the entrance of a player's own town** (§10; decision 236 (2)).
  The original: no battle, the town screen with that hero as the visitor, whose services the owner
  can turn against it (its creatures and artifacts sold for the owner, its army transformed, the
  hero sent away by the Castle Gate) while it gains the buildings visited once and the guild's
  spells: an **exploit**, reachable only from a map's placement (TWN-SET-010; no shipped map, §1.7).
  The engine today (TWN-VIS-002, TWN-SIE-002): a siege against that hero **with the owner's
  garrison merged into its army**, itself odd. VCMI: that hero is never the town's visitor; the step
  is a plain field battle. Options: (a) **fixed as VCMI's**: another team's hero on an own town's
  entrance is not the town's visitor (no service, no gain, no guild), and a step onto it is a field
  battle against it alone (GAM-BAT-004), TWN-VIS-002 amended, a small build task (recommended);
  (b) fixed as the engine's siege today; (c) the original's screen with an owner test added to every
  service; (d) `fix-optional` (the original in `faithful`).
- **T-30 — the Castle's Lighthouse serves every hero** (§5; E08's A-30, ADR-0013 point 13.6): every
  Castle Lighthouse on the map, neutral or an enemy's, adds 500 to every hero's sea points. The wiki
  calls it a bug of the original (fixed in HotA); VCMI gives it to the owner's heroes only.
  Gameplay-altering (a Lighthouse speeds the enemy's boats as much as one's own). Options:
  **`fix-optional`** (`faithful` the original, `strict-fixed` the owner's heroes, VCMI's;
  recommended, as T-28 and T-18); accepted with no flag; fixed in every profile. The flag would wait
  for row TWN-7-6 ("Confirm before flagging").
- **T-31 — the upgrade's price wraps** (§8.3): Δ × count in 32 bits turns negative near a million
  Angels and the "payment" adds resources, also at the Hill Fort and in the computer's price: an
  exploit. **Recommended: fixed by construction** (the price in 64 bits as the engine's Hill Fort,
  `h3-adventure`'s `hill_fort.rs`; a price above the treasury refused).
- **T-32 — the Treasury's growth is unbounded** (§4.1): n Treasuries add n × trunc(G / 10) a week in
  unsaturated i32, which overflows in a long game. **Recommended: fixed by construction** (the
  treasury saturates, GAM-RES-001).

Not new: the four skill buildings' +1 past 99 is ADV-QUIRK-13's class (A-9, always fixed: the gain
bounded at the ruleset's `primary_max` on the base), which their gains share.

### 13.3 The agent's calls proposed (each for the checkpoint)

1. **The mark** a set of towns per hero in the hero's state (any number of towns, not the
   original's 48 bits), cleared at the new game only, kept by a dismissed or defeated hero's record
   (E09 increment 4's records kept by type), saved with the game; a carried campaign hero without
   it (E12).
2. **The gains** through the heroes' own functions: the primary skill's bounded gain (ADV-QUIRK-13),
   the Academy's experience through `hero_learning` and the level-ups as any experience
   (HER-EXP-001's truncation; the message's amount before the levels); at the scenario's level limit
   the mark set and the excess lost, as the original.
3. **The Stables** the map's flag and amount (E08's), the town's adding no Cavalier upgrade.
4. **The Treasury** in the day's income on the week's first day, trunc(G / 10) of the treasury
   before the income for each Treasury town, in town order, saturating (T-32).
5. **The Pond** drawn on the week's first day from the towns' stream for every town with it in its
   every-built set, neutral included (its line shown at a capture), paid to an owner the same day;
   the draw's two numbers as the original's (the resource, then the amount).
6. **The Lighthouse** read when a hero's sea points are set (a turn's start in a boat, boarding,
   landing), as the map's Lighthouses (E08), by T-30's profile.
7. **The Lookout Tower** a town's sight radius 20 in the reveal at the build, the capture, the new
   game and the Cover's day; **the Cover** on each new day from day 2, every Necropolis with it
   whatever its owner (a neutral one hides from every player), then one re-reveal for every player,
   as the reading (TD-34, TD-35).
8. **The Necromancy factor** (§7) a function of the hero and its owner's towns in the town context,
   read by the adventure lane's Necromancy at a battle's end (E08's T19a2b note; `cross-lane`).
9. **The upgrade** a town command naming the stack (an own town's garrison, its garrison hero's or
   its visitor's, or an ally's visitor's own in a host's town) and the target, the whole stack, at
   any time of the actor's turn with no visit (the overview's reach), the actor paying; the target
   either the town's upgrade or, for a hero's stack whose hero has a type-6 specialty, the
   specialty's (the original reaches both through its two windows; VCMI offers both); the price
   max(0, Δ) × count in 64 bits (T-31), refused when the treasury falls short.
10. **The Thieves' Guild's tie** in `AdventureState::hero_list`'s order (decision 236 (1)), a small
    build task with its test.
11. **Batch TWN-7's rows** (§14) for T63's cut.

### 13.4 Open points for T63

- The triggers' list in the engine (TD-32's answer) against the Mana Vortex's (`E09-design.md`
  Part G) and increment 8's Castle Gate and Town Portal.
- Where the marks, the Stables' flag and the Pond's two fields live (the hero state is the
  adventure lane's; the town's in `h3-towns`) and the hashes they move.
- The env's entries for the upgrade command (`cross-lane`, the AI lane's), the wire, the events.
- The Kingdom Overview's Dismiss of a visitor's last stack (§8.1; not read in its drawing): the
  keeping a hero's last stack is the adventure lane's army rule, not the town's; row TWN-7-9 looks.

## 14. Batch TWN-7's rows (run on the capture harness; `docs/experiments/README.md`)

For the readings most at risk (`docs/exe/README.md`, "Confidence and reliability": a reading against
VCMI or the wiki, one standing alone, a value loaded from a `.TXT` table at run time). T63 cuts them
into specs; each names what to set up and what to read.

| Row | Point | Set-up | Read |
|---|---|---|---|
| TWN-7-1 | TD-32, §2.3 | a Tower with the Wall, a garrison hero and a visitor both unmarked; an enemy Stronghold with Valhalla taken by a siege; a Town Portal into an own Tower with the Wall | both heroes +1 Knowledge at the screen's opening, the garrison's message first; no +1 at the capture or the arrival, +1 when the screen opens |
| TWN-7-2 | §2.1, §2.2 | a hero with Expert Learning at a Dungeon with the Academy; the Wall built while a hero is the visitor; a hero who used the Wall dismissed and hired again | 1 150 experience, message 584 showing 1 150; +1 at the build; no second +1 after the rehire |
| TWN-7-3 | §3 (MOVEMENT.TXT) | a hero with 300 points left visits a Castle with the Stables; the next days on land and one in a boat; day 8 | 700 left at once, +400 on the land days, none in the boat, the base on day 8 |
| TWN-7-4 | §4.1 | one Treasury with 12 345 gold at day 7's end; then two Treasuries | day 8: +1 234 before the day's income; two: +2 468 (not compounded) |
| TWN-7-5 | §4.2 | a Pond built on day 3, the click on days 3 to 7; day 8; the Fountain built in week 2 | GENRLTXT 678 then 679; the resource paid on day 8 with no visit; paid again on day 15 |
| TWN-7-6 | T-30, §5 (MOVEMENT.TXT) | Blue's Castle with the Lighthouse; Red's hero starting a turn in a boat; then a neutral Castle with one | Red's sea points the base + 500, then + 1 000 |
| TWN-7-7 | TD-34, TD-35, §6 | Blue's Necropolis with the Cover at the start; Red's and Green's (allies) objects inside the disc; the tiles (20, 4) and (20, 5) from the town | day 1 nothing hidden; day 2 the disc hidden but around Red's and Green's objects (Green keeps the tiles round Red's mine); (20, 4) hidden, (20, 5) kept |
| TWN-7-8 | TD-36, §7 | a hero without Necromancy wearing the Cloak, with an own Amplifier; a Necromancer with Basic Necromancy and two Amplifiers | the raised counts after a fixed battle: 0.30 (not 0.40); 0.40 |
| TWN-7-9 | §8 | 2 Angels in a Castle with 43; the Kingdom Overview with no visit; Gelu visiting a Castle with 38; Blue's hero in Red's allied Castle; a visitor with one stack in the overview | 4 000 gold and 4 gems; the overview's upgrade; Sharpshooters in the screen, Marksmen in the overview; Blue pays; whether Dismiss empties the hero's army |
| TWN-7-10 | T-29, §10 (only if not classified fixed) | a map with Blue's hero on Red's Stronghold's entrance | Red's step opens the screen, no battle; the Freelancer's Guild sells Blue's creatures for Red |

### 14.1 The results (T64, 2026-12-01)

Run by an agent on the capture harness (the same Complete 4.0 `Heroes3.exe` under Wine, without
the HD mod; hot seat, Easy, the starting bonus gold), each part twice in new games: specs
`experiments/specs/E09-batch-7a.toml` (rows 1 and 2; the exact set-up of row 1 by a harness write
clearing the heroes' marks, hero +0x121), `-7b.toml` (rows 3 and 6, and row 1's order at a
Stables), `-7c.toml` (rows 4 and 5), `-7d.toml` (rows 7 and 8; Red and Tan allied, Tan the
computer, for the survey's Green), `-7e.toml` (row 9), recipes
`clients/capture/batches/E09-batch-7a.toml` to `-7e.toml`, the filled templates
`experiments/results/E09-batch-7a.md` to `-7e.md` and their `-run2.md`. Every row as the code
reading, in both runs:

| Row | Observed (both runs) | Verdict |
|---|---|---|
| TWN-7-1 | the Wall's build with a garrison hero and a visitor, both unmarked: two GENRLTXT 582, **the garrison hero's first**, each +1 Knowledge; the same at a screen's opening after the marks were cleared; the Stables at a visitor's entry on day 8: GENRLTXT 581 for the garrison hero first (+400 each); Valhalla's town taken by a siege: no message, no screen, the hero beside the town (not its visitor), +1 Attack (GENRLTXT 585) at its next visit; Town Portal into an own Tower: no gain at the arrival, +1 at the screen's opening | **TD-32 the original's** (decision 239: the garrison hero then the visitor; no gain at a capture or an arrival) |
| TWN-7-2 | Expert Learning at the Academy: **3 150 experience** from 2 000 (level 3 kept), GENRLTXT 584 showing 1 150 (then 1 000), no picture; the Wall's build +1 to the visitor; a dismissed and re-hired hero: no message, its Knowledge and its mark kept | §2.1, §2.2 the reading |
| TWN-7-3 | from 1 560 an 11-tile walk into a Castle with the Stables: **860 left** (+400 at once; a visitor's 160 → 560 in 7b's row 1 order), the day's maximum 1 960 (the base 1 560 + 400); day 2 1 960; day 3 in a boat 3 000 (the sea's 1 500 and the three Lighthouses' 1 500: no Stables points at sea, the mark kept); day 4 1 960; day 8 1 560, the mark cleared | §3 the reading (`MOVEMENT.TXT`'s 400) |
| TWN-7-4 | 12 345 gold written at day 7's end: day 8's income 1 734 gold (the hall's 500 + **1 234**); with the second Rampart taken, 12 345 at day 14's end: day 15's 3 468 (1 000 + **2 468**, not compounded) | §4.1 the reading |
| TWN-7-5 | the Pond built on day 1: GENRLTXT 678 on days 1 and 7, no draw in week 1; day 8: a draw (3 sulfur; 3 gems in run 2), **paid in the day's income with no visit**, 679 with the amount; after the Fountain (21): 679; day 15: a new draw paid (2 sulfur; 3 mercury) | §4.2 the reading |
| TWN-7-6 | Red's hero in a boat, Blue's Castle and two neutral Castles each with the Lighthouse: **3 000** sea points (1 500 + 3 × 500) on days 2 and 3 | **T-30 confirmed** (every town of the map counts, whatever its owner): `TWN-QUIRK-24`'s flag may be added (T65) |
| TWN-7-7 | Blue's Necropolis with the Cover: nothing hidden on day 1 (Red's and Blue's turns); day 2: the disc hidden for Red and Tan alike (96 → 74 tiles explored), kept round Red's lab and Tan's dune for both; its centre **the entrance** (30, 30), not the anchor (32, 30): (50, 31) hidden, (51, 31) kept; Blue's own view unchanged | **TD-34, TD-35 the original's** (decision 242: from day 2, the team's vision) |
| TWN-7-8 | a hero without Necromancy wearing the Cloak (from the map), its owner with an Amplifier: **30 Skeletons** from 100 Gnolls (0.30); a Necromancer with Basic Necromancy and two Amplifiers: 30 (0.10 + 2 × 0.10) | **TD-36 the original's** (decision 243: the Cloak alone 0.30); §7's formula (the row's "0.40" for the second hero was the row's slip: §7 gives 0.30) |
| TWN-7-9 | 2 Angels in a Castle with 43: **4 000 gold and 4 gems**; from the Kingdom Overview with no visit: 10 Pikemen to Halberdiers for 150; Gelu: **Sharpshooters** in the town screen (3 000 for 10), **Marksmen** in the overview (250 for 5); Blue's hero in Red's allied Castle: **Blue pays**; the town screen's creature dialog offers no Dismiss for a hero's single stack (Gelu's, with two, does); the overview's Dismiss of a visitor's last stack leaves the hero on the map with **no army** | §8 the reading (decision 248's actor and `TWN-QUIRK-26`'s price); the last stack: the original's overview, a hero with no army, is the adventure lane's ADV-ARM-004 (never dismissed): fixed by construction, no command reaches it (quirk candidate **T-33**, the adventure lane told) |

**Not predicted, nothing for the engine:** a town's visitor cannot be dismissed from the hero
screen on its entrance (TD-22's `InTown`, confirmed again; the 7a template dismisses on the
entrance, the recipe steps off first); walks onto tiles under the shroud go in legs; two early 7c
runs met an unplanned battle at the neutral Rampart's entrance that the two recorded runs did not
(their garrison read empty; the recipe plans an auto combat there). 7b's, 7d's and 7e's two runs
recorded identical files (no draw reaches their records); 7a's and 7c's differ in their draws.

## 15. Not read

- **The town screen:** `town_screen_open` 0x5BE210 (taken to build the manager whose
  `town_screen_init` is read; the ally's town rests on `town_visit` opening it), its network branch
  at 0x5C661F, the continuation after the creature dialog (0x5D4D80, 0x5D5016), `town_screen_proc`
  beyond its cases cited, `hall_dialog_fill` 0x461190 (the hall's Pond and Fountain).
- **Heroes:** `hero_gain_experience` and `hero_level_up` inside (their entries relied on); the
  whole-record copies of a hero and the save header's hero records (0x48A310, 0x48AE90, 0x4AD1F0,
  0x4AD340); `sub_487020` beyond its `hero_reset`; `hero_leave_game`, `town_tavern_hire` and
  `town_change_owner` checked by `grep` for +0x121 and +0x105 only; `bitset_range_error`'s catcher
  and whether a map can hold a 49th town; a boat's landing on a town's entrance (taken as an
  ordinary `town_visit`); other routes onto a town's entrance (Dimension Door, Fly, Town Portal).
- **Income and movement:** `player_gold_income` 0x4C7930 (E08's reading relied on), the boarding's
  and landing's recompute (E08's), `town_popup` 0x4167A0's display, the network paths
  (`next_player_turn_network` 0x4F4C00, the hero messages' +0x105), `new_day`'s ended-scenario
  branch (0x4C8004) and `new_month`; the Lighthouse's requirement and the Fountain's luck.
- **Vision:** `reveal_owned` outside its town loop and `reveal_disk` outside its test (their
  entries, E08 T80), the change record of `hide_disk` (0x54D330, game +0x4E7AC) and what a remote
  player receives; `visit_hide_area` 0x4A14B0's body; the map objects' reveal radii (pointers only).
- **The upgrade:** `creature_dialog_create` outside the upgrade, `kingdom_overview_draw` 0x51BD50
  (whether a visitor's last stack, or another team's visitor, is a clickable item), the overview's
  remote hire from the dwellings (for the growth's survey), the network path, which heroes have a
  type-6 specialty (Gelu and Dracon by `E04-heroes`).
- **T-29:** the services' functions not re-read for an owner test (their entries, read whole by E08
  T127a1 and E09 T52, relied on), who writes the adventure manager's +0x40 = 6, the refused step's
  movement points.
- **The computer:** `ai_town_visit`, `ai_town_building_value` and `ai_town_build_choice` beyond the
  lines cited (E31's).
- **VCMI:** `client/widgets/CGarrisonInt.cpp` (not in the sparse checkout: the overview's creature
  window), the tavern's re-hire path, the level limit's case at the Academy, VCMI's AI.
- No game-version branch (`[game]+0x1F698`) was met in the functions read, but the creature
  dialog's elementals (§8.2).

## 16. The checkpoint (`TWN-Q39`, the user, 2026-12-01)

Asked interactively (`AskUserQuestion`: a round of four, a round of three, then the agent's calls one
by one at the user's asking, in rounds of four, a recommendation each); the epic's decisions 239 to
245:

- **TD-32** (decision 239): **the original's**. The buildings visited once and the Stables serve the
  garrison hero, then the visitor, at the engine's triggers the Mana Vortex already has (the visit,
  `TownCommand::Open`, a build, a hire; the Castle Gate's in increment 8), an ally's garrison hero
  included; a siege's capture and a Town Portal's arrival give nothing until the next opening or
  visit; over VCMI's entering hero alone. Row TWN-7-1.
- **T-29** (decision 240, **the user's own option**): **such maps refused**, with **VCMI's fix as the
  fallback** wherever the state still arises (a manipulated save, any other route): the import
  refuses a map that places a hero on, or right of, the entrance of a town owned at the start by a
  player not of its team (TWN-SET-010 amended), and a hero of another team standing on a player's own
  town's entrance is not that town's visitor (no service, no gain, no guild) and a step onto it is a
  field battle against it alone (TWN-VIS-002 amended); over VCMI's fix alone (recommended), the
  engine's siege kept, the original's screen with owner tests, a `fix-optional` flag. Row TWN-7-10
  dropped.
- **T-30** (decision 241): **`fix-optional`**. `faithful` every Castle Lighthouse serves every hero,
  `strict-fixed` the owner's heroes only (VCMI's); the flag waits for row TWN-7-6 ("Confirm before
  flagging"); over the original with no flag and fixed in every profile.
- **TD-34, TD-35** (decision 242): **the original's**. The Cover hides on each new day from day 2,
  before the first player's turn, then every player's objects re-reveal with team vision; over VCMI's
  day 1 and own-objects rule. Row TWN-7-7.
- **TD-36** (decision 243): **the original's**. Without the skill the Cloak's 0.30 alone; over VCMI's
  Amplifier with the Cloak. Row TWN-7-8.
- **TD-33** (decision 244): **the original's**, recorded for when the handicap and the difficulty's
  bonus are modelled (E10, E13): the Treasury's gold outside both, the Pond's resource inside; over
  VCMI's scaling of both.
- **The agent's calls** (decision 245, each asked and accepted as proposed): (1) the marks a set of
  towns per hero, cleared only at a new game, kept through dismissal and re-hire, saved; (2) the +1
  through ADV-QUIRK-13's bounded gain, the Academy's experience with Learning through the existing
  path, the mark set at the level limit with the excess lost; (3) the Stables the map's flag and
  amount, no Cavalier upgrade; (4) the Treasury trunc(G / 10) per Treasury before the day's income,
  not compounded, saturating (T-32 fixed by construction); (5) the Pond drawn for every Pond town,
  neutral included, from the towns' stream on a week's first day, paid to owners the same day, on
  after the Fountain, the first week empty; (6) the Lighthouse read at the turn's start in a boat,
  boarding and landing, as the map's, by T-30's profile; (7) the Lookout's 20 at the build, a
  capture, the new game and the Cover's day, a neutral Cover hiding from every player; (8) the
  Necromancy's towns part in the town context, read by the adventure lane's Necromancy (`cross-lane`
  at the build, with the user's consent then); (9a) the upgrade a town command naming the stack (an
  own town's garrison, its garrison hero's or visitor's army, an ally's visitor's own in the host
  town), the whole stack, at any time of the actor's turn, the actor paying; (9b) its target the
  town's upgrade or, for a hero's stack whose hero has a type-6 specialty, the specialty's, the price
  max(0, Δ) × count in 64 bits, refused when short (T-31 fixed by construction); (10) the Thieves'
  Guild's tie in `AdventureState::hero_list`'s order, a small build task with its test; (11) batch
  TWN-7's nine rows (§14 without TWN-7-10) for T63's cut.

**Next:** T63, the ADR amendment drafts (`docs/lanes/town/adr-drafts/*-increment-7.md`), the design
note's Part I from §121, the cut and the exit criteria with their checkpoint, and §13.4's open points
(with one more: whether the refusal of decision 240 extends to a hero placed on a **neutral** town's
entrance, which the original also makes that town's visitor; no shipped map has either).
