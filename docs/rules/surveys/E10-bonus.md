# E10 starting bonus and handicap survey (E10 T13a)

Increment 3's survey (E10 decisions 4, 5; the epic's increment 3 sketch): the setup's starting
bonus and the handicap, read from `Heroes3.exe` (the Complete edition, SHA-256 `aac39e8c…`),
compared with the wiki and VCMI 1.7.5, with a census of the 159 shipped maps (the 160th file of
`maps.tar` is `Tutorial.tut`). Also read, because the same functions hold them and two earlier
surveys named them E10's (`E08-economy.md` §8.1 point 7, §8.2; `E31-computer-player.md` §5.3):
the computer player's difficulty factors on its starting resources and its income. **The cut**
(E10 decision 53, the user at T13a's start, after the reading was measured: the deciding code
about 140 instructions, most of the rest read before): **whole**; not chosen: T13a and T13b's
questions in one session; two parts, the bonus first.

What was read before and is only cited here: the scenario screen's records, rows, arrows,
popups and begin (`docs/epics/E27-design.md` §3.12 to §3.17, §29.2), the day's income and its
gold (`E08-economy.md` §8.1, §8.2), the Treasury and the Mystic Pond against the handicap
(`E09-hero-buildings.md` §4, TD-33, E09 decision 244), the random artifacts' picker
(`random_artifact_of_level` 0x4C94D0), the give (`hero_give_artifact` 0x4E3070). Read here: the
new game's per-colour loop of `new_game_heroes` (0x4C018E to 0x4C042E, whole), the computer's
bonus and the handicap in `player_daily_income` (0x4B8E26 to 0x4B905A, whole), the factors of
`player_gold_income` (0x4C7AE0 to 0x4C7B93, whole), the other readers of the bonus and the
handicap (in part). Addresses and names: `docs/exe/map.toml`; the game record's fields:
`docs/exe/structs.toml`.

## 0. Findings in short

- **The bonus is applied once, at the new game, per playing colour in colour order**, right after
  the colour's starting resources and before the handicap (§1.2). A campaign skips it (its own
  bonuses are E20's); the tutorial sets every colour's to Random (out of E10, decision 1).
- **Random** draws artifact, gold or resource with equal chances, but **gold or resource only for a
  colour with no hero in its list** (§1.3; VCMI draws all three: D-91). The drawn bonus is kept
  per colour (game +0x1F864) for the in-play scenario information.
- **Gold:** 100 × (5 to 10), 500 to 1 000. **Resource:** by the colour's faction (the one chosen
  or drawn at the begin, a town or not): Castle, Necropolis, Stronghold, Fortress 5 to 10 of wood
  and of ore (one draw for both), Rampart 3 to 6 crystal, Tower gems, Inferno and Conflux
  mercury, Dungeon sulfur. **Artifact:** one random **treasure** artifact from the game's random
  artifacts' pool (its "given" marks; the victory's artifact never, as for every draw),
  equipped at the first worn position that takes it, else the backpack, to the colour's **first
  hero** (its picked hero, else its first placed hero in the map's object order, else its main
  town's hero), and **nothing** for a colour without a hero (A-66; which hero: D-92).
- **The handicap** (none, mild, severe; settable in the hot seat and network play only, a single
  player's always none) takes 15 % or 30 % off **all seven starting resources** (the bonus
  included) and off **every day's income** (§1.4): the six resources but gold through the
  computer's bonus first, gold through `player_gold_income`'s factors; truncated each time; the
  Treasury's interest outside it, the Mystic Pond's resource inside (TD-33, decided). Nothing else
  reads it (no growth, no score). The wiki agrees; VCMI 1.7.5 has a free-form handicap instead
  (D-93).
- **Its arithmetic** is the x87's at 53 bits (Q-0005): the start and the day's gold multiply by
  the double 0.85 or 0.7, the day's six resources subtract the double 0.15 or 0.3 times the
  amount. Only **× 0.7** truncates **one below 70 %** for some amounts (20 500 → 14 349; 1 350 →
  944; about one multiple of 50 in seven up to 40 000): A-65. 0.85 and the subtractions never do.
- **The computer's factors** (§1.4; E10's per the E08 and E31 surveys): its starting row by
  difficulty (already GAM-RES-002's data, unused: every player gets the human row, E08 decision
  16); its gold income × 0.75 on Easy, × 1.25 on Expert, × 1.5 on Impossible; on Expert and
  Impossible its six resources' income raised (wood and ore a quarter, then every one (d − 2)
  sevenths), each spread over the week by the day (with an unchanged income the week's sum is
  exact). The wiki's and VCMI's numbers add the two raises; the reading compounds them (D-94).
- **The census** (§3): 742 playable colours on 159 maps (609 a human may play). **28 colours start
  without a hero** (8 a human may play: Kingdom for Sale's and its allied twin's Green and Orange,
  Rebellion's Red, Search for the Grail's Blue, South of Hell's and its twin's Tan): Artifact gives
  them nothing and Random never draws it. The screen's own test (skip Artifact) agrees with the
  start on every colour. 3 colours start without a town (Pirates' Red a Random choice of 8). No
  colour starts with neither. On 46 colours with two or more placed heroes the first hero in
  object order is not the first of the list's type order (18 with fixed types), so the
  artifact's hero is not the engine's list's first (GAM-SET-004).
- **Disputes** D-91 to D-94, **quirk candidates** A-65 and A-66 (§4); **the engine today** has no
  bonus, no handicap and no computer factor (§5); batch GAM-3's plan (§6), the interfaces' sketch
  (§7), rule ids (§8), T13b's questions (§9).

## 1. The original (the code reading)

### 1.1 The choice and its records (cited)

The scenario screen keeps a record per colour (E27 §3.12; `structs.toml` `scenario_player`):
+0x6C the bonus (0 artifact, 1 gold, 2 resource, 3 Random), +0x78 the handicap (0 none, 1 mild,
2 severe); `scenario_player_init` 0x57C790 starts each at Random and none. The bonus's arrows
(E27 §3.14) step it modulo 4, skipping Artifact for a colour without a hero (its hero Random and
none of the random-hero flag, the generate flag and a main hero) and Resource under a Random town;
a Random town sets the bonus to Random when the row is drawn. They are enabled for the local
player's colour, single or a host also a computer's record whose town is choosable or fixed, the
hot seat every colour. The handicap's button is enabled in the hot seat and network play only
(`scenario_handicap_click` 0x58706A; E27 §29.2): a single player's handicap is always none. A
bonus chosen on one map is kept across a map change (CLT-Q153 (a)): a colour can begin on
Artifact without a hero (Arrogance's single player on Artifact, then Rebellion). At the begin
(`scenario_dialog_begin` 0x588330, E27 §3.17) each colour's bonus goes to `scenario_bonus_choices`
0x69FBF8 and, a new game, game +0x1F864 (with +0x1F844 the colour's first hero −1), the handicap
to game +0x1F6A8, the town to the chosen factions +0x1F6B0 (a human's Random drawn when the list
read the header, a computer's at the begin).

### 1.2 The new game's per-colour loop (`new_game_heroes` 0x4C018E to 0x4C042E, read whole)

After the map's read, the heroes and towns set up, the players with neither a hero nor a town out
(0x4C007A), the taverns' heroes (0x4C012A) and the conditions settled (`victory_standard_set` with
1, 0x4C0139), for each colour 0 to 7 (player record P = game +0x20AD0 + 0x168 × c), **skipped
whole when out** (game +0x1F636 + c, set at 0x4C007A for every colour with neither a hero nor a
town, so for every colour nobody plays):

1. **The starting resources** (P +0x9C, seven i32): a human (P +0xE2) the row of the difficulty
   (+0x1F6D8) from `starting_resources_human` 0x678170 (the tutorial's flag +0x1F69D:
   `starting_resources_flagged` 0x6779C8), its kind P +0x34 = 3; a computer its kind
   `random_between(0, 2)` and the row from `starting_resources_computer` 0x6781FC.
2. **A campaign** (`campaign_game` 0x69774C) skips to step 4.
3. **The bonus** (choice B = `scenario_bonus_choices`[c]): the colour has a hero when its list's
   first entry (P +0x8) is not −1. B = 3 draws `random_between(0, 2)` with a hero, else
   `random_between(1, 2)` (0x4C029E). The result goes to game +0x1F864 + c (a byte), then:
   - **0, artifact** (0x4C035F): the hero H = the colour's first hero (game +0x1F844 + 4c), else
     its list's first; none: nothing. Else `random_artifact_of_level(2)` (class bit 2,
     **treasure**) given by `hero_give_artifact(H, {a, −1}, 1, 1)`: the first worn position that
     takes it, else the backpack; with the second flag an SoD combination it completes asks the
     local human (a computer's is built at once); with the third flag goal 0's test runs after
     the give (harmless: the victory's artifact is banned from every draw, survey
     `E10-conditions.md` §1.2).
   - **1, gold** (0x4C033C): gold (P +0xB4) += 100 × `random_between(5, 10)`.
   - **2, resource** (0x4C02C6): `random_between(3, 6)` drawn first, then by the colour's chosen
     faction (+0x1F6B0 + 4c; switch 0x4C02E8, table 0x4C04F4, nine cases): 0 Castle, 4
     Necropolis, 6 Stronghold, 7 Fortress draw again `random_between(5, 10)` and add it to wood
     and to ore (the first draw unused); 1 Rampart crystal, 2 Tower gems, 3 Inferno and 8 Conflux
     mercury, 5 Dungeon sulfur add the first draw; a faction outside 0 to 8 adds nothing.
4. **The handicap** (game +0x1F6A8 + c, not 0; 0x4C03B1): factor 0.85 (the double
   0x3FEB333333333333) for 1, 0.7 (0x3FE6666666666666) for any other; each of the seven resources
   r ← `crt_ftol`(f64(r) × factor). A campaign's colours too.

Then `refresh_guard_flags`, the rumour's draw and the Artifact Merchants' seven
(`merchant_stock_draw` 0x4C0477): the bonus's artifact is marked given before the merchants draw.

**The colour's first hero** (game +0x1F844, H3API's `playersInfo.heroMaybe`): a human whose main
town generates its hero gets its picked hero there before the map's read (0x4BFF96; −1 for a
Random pick); the map's read sets it, while −1, to the colour's first placed or random hero in
object order (`load_hero_body` 0x502372); `main_town_heroes` to the main town's hero while −1
(0x4CA188). The list P +0x8 is filled in hero **type** order instead (`placed_heroes_setup`
0x4CAE10, GAM-SET-004), then the main towns' heroes.

### 1.3 The bonus's effects

| Choice | Draws (in order) | Effect | Without a hero | Without a town |
|---|---|---|---|---|
| Random | 0..2, or 1..2 without a hero | as drawn | gold or resource | as drawn |
| Gold | 5..10 | +100 × it gold | the same | the same |
| Resource | 3..6, then 5..10 for the wood-and-ore factions | the faction's resource | the same | the chosen faction's (Pirates) |
| Artifact | the picker's | a treasure on the first hero | **nothing** (A-66) | the same |

The engine draws from its own streams (ADR-0003), so the original's order of draws matters only
for which marks the artifact's picker sees: after the map's random artifacts, chests and banks,
before the merchants.

### 1.4 The handicap and the computer's factors in the income

`player_daily_income` 0x4B8AF0 (E08 §8.1) computes every player's income P +0x108 from day 2's
start; after the mines, towns (Silo, the Rampart's Treasury on a week's first day: the gold
before the income, and its Mystic Pond), resource artifacts, `player_gold_income` (added to the
gold), resource specialists and the Crystal Dragons' 3 crystal:

- **The computer's resource bonus** (0x4B8E4F, read whole): only with difficulty above 2 (Expert
  3, Impossible 4), for each colour neither human (P +0xE2) nor defeated. Let w be a day's
  income of a resource and k = (day of the week + offset) mod 7 (the date's word +0x1F63E, 1 to
  7). **Wood** (offset 6) and **ore** (offset 4) first gain t div 7, plus 1 when k < t mod 7, t =
  trunc(7w / 4): a quarter of the week's income spread over its days. Then **each of the six
  resources but gold** i (0 wood to 5 gems, offset 6 − i) gains s div 7, plus 1 when k < s mod 7,
  s = (difficulty − 2) × its income **after** the quarter. With an unchanged income a week gives
  each exactly its quarter and its sevenths; wood and ore compound (§4, D-94).
- **The handicap's resources** (0x4B8FE5, read whole): for each colour with a handicap, not
  defeated, resources 0 to 5: r ← `crt_ftol`(r − r × `handicap_factors`[h]) (0x677998: 0, 0.15,
  0.3). After the computer's bonus, so a handicapped computer loses its share of the bonus too.
- **Gold** (`player_gold_income` 0x4C7930, factors at 0x4C7AE0 to 0x4C7B93): the gold mines, the
  towns' and garrison heroes' gold, the gold artifacts and each listed hero's Estates and gold
  specialty summed, then for a computer × 0.75 on Easy, × 1.25 on Expert, × 1.5 on Impossible
  (doubles 0x63BA08, 0x63E698, 0x63B8D8), then the handicap × 0.85 or × 0.7 (0x63E690,
  0x63E688), each `crt_ftol`. The Treasury's interest is added to the gold beside it, so neither
  factor scales it (TD-33).

The same function projects the income for the town's popup (`town_popup` 0x416CE4) and the
computer's turn (`ai_turn_start` 0x42988D, `ai_turn_middle` 0x428E0C): each sees the handicapped
income.

### 1.5 The other readers

- **The scenario screen** (E27): the rows, the bonus popups (§2), a load's rows showing game
  +0x1F864 and the handicap (`scenario_select` 0x585AE4) with no arrows.
- **The in-play scenario information** (`sub_567290`, a dialog built from
  `adventure_options_run` 0x41ABAC and `adventure_key_down` 0x4094CB through 0x513740; read in
  part): per colour its kind's text, its handicap's name (`handicap_names` 0x6A7800), the drawn
  bonus (game +0x1F864 + c) and a portrait (its first hero's; `hpsrand6.pcx` none). So the drawn
  bonus and the handicap are public facts of every colour.
- **The saves** copy the players' block (+0x1F6A0, H3API `playersInfo`) whole
  (`saved_game_load` 0x4BCEAF), as do network functions not followed.
- **The tutorial** (`game_main` 0x4EEE28) sets every choice and game +0x1F864 to 3 and the turn's
  duration unlimited (out of E10, decision 1). Another start with the loading screen's steps
  (`sub_45B1E0`, E24's "a game's load"; this site only, 0x45B8DC) fills the eight choices with
  the dword 0x03030303, which matches none of step 3's cases: no bonus at a new game begun that
  way (not followed further).
- No other function reads +0x1F6A8 or +0x1F864: the score (E27 §5.5) and the growth do not.

### 1.6 The arithmetic (A-65)

The x87 runs at 53 bits (Q-0005, batch 2b R1; `h3_kernel::arith::X87`). In exact integers:

| Where | Formula | Equals |
|---|---|---|
| start, mild | trunc(fl(r × 0.85)) | floor(85 r / 100) for every r below 2 000 000 |
| start, severe | trunc(fl(r × 0.7)) | floor(7 r / 10), **less one** for r = 90, 170, 180, 330 … (37 443 of the first 2 000 000) |
| day, resources | trunc(fl(r − fl(r × 0.15))), with 0.3 | floor(85 r / 100), floor(7 r / 10) for every r below 2 000 000 |
| day, gold | as the start | as the start |
| computer's gold | × 0.75, × 1.25, × 1.5 | floor(3r/4), floor(5r/4), floor(3r/2) for every r below 2 000 000 |

Starting amounts that severe shorts: gold 20 500 to 21 000 (Normal with the Gold bonus → 14 349
… 14 699), 10 500 to 11 000 (Expert), 700 (Impossible), a computer's 5 500 to 5 800 and 10 500
to 11 000; never wood, ore or a rare resource. A day's gold it shorts: 350, 650, 700, 1 300 to
1 450, 2 600 to 2 900, 5 150 to 5 850 … (a town's 500, 1 000, 2 000, 3 000, 4 000 and a mine's
1 000 multiples are exact; 1 350, a mine and a gold specialist, gives 944). At 64 bits the mild
start would also fall (20 wood → 16): row GAM-3-4 sees it.

## 2. The popups' amounts (the original data, numbers only)

The bonus popups (`scenario_bonus_popup` 0x5754F0, E27 §3.15) state: gold 500–1000 (GENRLTXT 88,
93), wood and ore 5–10 each (90, 94), crystal, gems, mercury and sulfur 3–6 (689 to 696), an
artifact "randomly chosen and equipped to your starting hero" (91), Random gold, wood and ore, or
an artifact (95, whatever the town). The names: ARRAYTXT 214 to 216 (artifact, gold, resource),
GENRLTXT 523 (Random); the handicaps ARRAYTXT 210 to 212. All agree with §1.2 but Random's text,
which names wood and ore for every faction and an artifact for a colour without a hero.

## 3. The census (the 159 shipped maps, `h3_map::read`)

A throwaway example over `h3_map::read` (not committed), per colour a human or the computer may
play: its placed and random heroes, its towns and random towns, its header (main town and its
generate flag, the random-hero flag, the main hero, the allowed factions, the random town).

| | Colours |
|---|---|
| maps (RoE 48, AB 55, SoD 56) / playable colours / a human may play | 159 / 742 / 609 |
| no hero at the start (no placed or random hero, no generating main town) | 28 (8 a human may play) |
| the screen skips Artifact (E27 §3.14's test) | the same 28 |
| no town at the start | 3 (Jared Haret's and Knee Deep in the Dead's Red, one faction; Pirates' Red, Random of 8) |
| neither a hero nor a town | 0 |
| a town choice (the random-town flag or several factions) | 511 |
| two or more placed heroes / their first in object order is not the type order's first | 65 / 46 (18 with fixed types, 28 random) |
| a human's generating main town and placed heroes | 9 (War of the Mighty and its twin's four, Fort Noxis' Red: one random hero each) |

The 28: Back for Revenge and its twin (Teal, Pink), Faeries (Pink), Kingdom for Sale and its twin
(Green, Orange), Meeting in Muzgob and its twin (Teal), Merchant Princes and its twin (Green),
Rebellion (Red), Rumble in the Bogs (Blue, Tan), Search for the Grail (Red, Blue, Purple), South
of Hell and its twin (Tan), The Five Rings (Red, Blue, Green, Purple, Teal), Wings of War (Red,
Pink). The fixed-type colours where the two orders differ: Adventures of Jared Haret (Blue),
Caught in the Middle (Tan), Good Witch, Bad Witch (Blue), Hoard and its twin (Blue, Green,
Orange), Myth and Legend (Red, Blue, Green), Pandora's Box (Blue, Green, Purple), South of Hell
and its twin (Red), The Gauntlet (Purple).

## 4. VCMI 1.7.5 and the wiki; disputes and quirk candidates

**VCMI 1.7.5** (`lib/gameState/CGameState.cpp` `initStartingBonus`, `initDifficulty`;
`lib/StartInfo.h`; `server/processors/NewTurnProcessor.cpp`; `config/difficulty.json`,
`config/gameConfig.json` `weeklyBonusesAI`, `config/factions/*.json` `primaryResource`): Random
`nextInt(2)` (0 to 2) whatever the heroes; gold 100 × (5 to 10); resource the faction's primary
resource, wood and ore one draw of 5 to 10 for both, else 3 to 6 (the same factions as §1.2);
artifact a treasure (`rollArtifact(ART_TREASURE)`) to the player's first hero, none: an error
logged and nothing. Not in a campaign. The human and computer starting rows equal
GAM-RES-002's. **The handicap** is VCMI's own: per player resources added at the start, an
income percentage applied per source and rounded up (towns, heroes, mines), a growth
percentage; no mild or severe. **The computer's weekly bonus** by difficulty in percent of a
day's income, spread over the week: Easy gold −175, Expert wood and ore 275, the rare four 100,
gold 175, Impossible 375, 200, 350; after the handicap.

**The wiki** (https://heroes.thelazy.net/index.php/Handicap, /Difficulty_level, retrieved
2026-12-04): the handicap takes 15 % or 30 % off the starting resources and every resource
income, rounded down; a human or a computer may get one. The computer's income at the start
375, 500, 500, 625, 750 gold by difficulty; its daily bonus Easy gold −25 %, Expert gold +25 %,
wood and ore +39 %, the rare four +14 %, Impossible +50 %, +53 %, +28 %, spread over the week, none
without income. Nothing on the starting bonus but the manual's "starting bonus options"; the
amounts are the popups' (§2).

**Disputes** (decided at T13b, ADV-Q67: D-91, D-92, D-94 the reading's, decision 55; D-93 the
original's, decision 56):

- **D-91 — Random for a colour without a hero.** The reading: gold or resource (1..2), never
  Artifact. VCMI: all three, Artifact then giving nothing. The popup (GENRLTXT 95) names all
  three. Impact: 28 colours on the shipped maps (§3) lose a third of their Random bonuses under
  VCMI's. **Recommended: the reading.** Row GAM-3-1.
- **D-92 — the artifact's hero.** The reading: the colour's first hero (its pick at a generating
  main town, else its first placed or random hero in the map's object order, else its main
  town's). VCMI: its player's first hero (its own order). The popup: "your starting hero". The
  engine's list (GAM-SET-004) starts in type order, the original's list too, but the bonus does
  not read the list unless the first hero is −1. Impact: 46 colours with two or more placed heroes
  (§3). **Recommended: the reading** (a first-hero fact at the build). Row GAM-3-2.
- **D-93 — the handicap's shape.** The reading and the wiki: 15 % or 30 % off all seven starting
  resources and every day's income, truncated, the Treasury outside (TD-33). VCMI 1.7.5: a
  free-form handicap (an added start bonus, an income percentage rounded up per source, a growth
  percentage). **Recommended: the reading** (the user may want VCMI's growth or free percentages
  as a non-original option: T13b). Rows GAM-3-4, -5.
- **D-94 — the computer's wood and ore bonus on Expert and Impossible.** The reading compounds
  the quarter and the sevenths (about 43 % and 61 % of the week's income); the wiki adds them (39 %,
  53 %), as does VCMI (275 % and 375 % of a day, 39 % and 54 %). The rare four (14 %, 29 %) and gold
  agree. Impact: the computer's economy on the two hardest levels, only when the computer's
  factors are built (§9 question 1). **Recommended: the reading.** Row GAM-3-6.

**Quirk candidates** (classed at T13b, decision 57: both accepted, no flag; `ADV-QUIRK-69`, `-70`):

- **A-65 — severe's × 0.7 truncates one below 70 %** for some amounts (§1.6): the start's seven
  resources and the day's gold; the day's six resources never (they subtract 0.3 times the
  amount). Harmless (one gold, never a resource), deterministic, like A-63's score (ADV-QUIRK-67,
  accepted). **Recommended: accepted, modelled** with `h3_kernel::arith::X87` from the doubles' bits
  (no float); `strict-fixed` exact 70 % or the same (T13b). Row GAM-3-4, -5.
- **A-66 — an Artifact bonus without a hero is lost.** The screen keeps a bonus across a map
  change, so a colour can begin on Artifact without a hero (CLT-Q153 (a)); the new game gives
  nothing and records the bonus as artifact. **Recommended: accepted** (the engine accepts the
  choice and gives nothing; the shell offers what the original offers); not chosen: refused by
  the setup's validation, or redrawn as gold or resource. Row GAM-3-3.

## 5. The engine today

- `GameSetup` (`h3-game` `setup.rs`) has no bonus and no handicap; `PlayerSetup` has `colour`,
  `human` (GAM-BAT-010), `team`, `start` (`PlayerStart`: factions, choice, pick, main town,
  random-hero flag). The client keeps both beside the setup (`h3_client::begin::Game::bonuses`,
  `handicaps`; `CLT-STUB-9`, `-10`) and writes them into its save's `[save]` table (E27 §46.3).
- **The starting resources** (GAM-RES-002, `GameState::new`): the difficulty's human row for every
  player (E08 decision 16); the computer rows are in the pack, unused.
- **The day's income** (`state/day.rs` `day_income`, public since E31 T2d: the Thieves' Guild's
  row and the computer's weights read it): mines and armies (the adventure), the heroes'
  (`h3_heroes::daily_income`), the towns' with the Treasury inside (`town::add_income`,
  TWN-TRS-001). No computer factor, no handicap.
- **The artifacts' pool** (`h3-adventure` `state/pool.rs`, `ArtifactMarks`, ADV-OBJ-006): the
  build's draws, then the merchants' stock at the setup's end (`town::merchants::at_setup`, the
  setup stream); the marks kept in the adventure state. A bonus artifact draws between the two.
- **A player's faction** (E09 design note §61): `HeroPool` keeps each player's resolved choice; a
  Random choice no start reads is drawn at the player's first tavern fill from the taverns'
  stream, so the setup stream does not move. The resource bonus is a new reader of it at the
  build (§7).
- **The first hero**: the engine keeps no such fact; the list (GAM-SET-004) is in type order.

## 6. Batch GAM-3's plan (the capture harness; rows `GAM-3-<n>`)

The harness's `players` rows (the advanced options; E24 M4 T6) and `bonus = "gold"` exist; the
batch needs each row's bonus (artifact, gold, resource, Random) and, in the hot seat, its handicap
pressed, plus two records read from memory: a colour's drawn bonus (game +0x1F864 + c) and its
day's income (P +0x108, as computed at the day's start). The harness is a common path. Normal
unless said, two runs each:

| Row | What | Predicted (the reading) | Settles |
|---|---|---|---|
| GAM-3-1 | Rebellion, Red (no hero) on Random; twelve new games | the drawn bonus gold or resource every time; the treasury shows it | D-91 |
| GAM-3-2 | a writer's map: Red's two placed heroes, the first in object order of the higher type; Artifact | a treasure on the first in object order, in its first worn position that takes it | D-92 |
| GAM-3-3 | Arrogance on Artifact, then Rebellion, Begin | Red's treasury the difficulty's row; no artifact; drawn bonus artifact | A-66 |
| GAM-3-4 | hot seat, Red mild and Blue severe, both Gold | Red 17 wood and ore, 8 of each rare, trunc((20 000 + g) × 0.85); Blue 14, 7, 7 × (20 000 + g) / 10 − 1 (20 700 → 14 489) | D-93, A-65, 53 bits |
| GAM-3-5 | the same, day 2: each with a sawmill, a crystal cavern; Blue's gold 2 850 (a town, two gold mines, a gold specialist) | wood 1, crystal 0 for both; Blue's gold 1 994 (70 %: 1 995) | D-93, A-65 |
| GAM-3-6 | Impossible, a computer with three sawmills and three ore pits, days 2 to 8 | its wood income by the day of the week 11, 11, 10, 9, 9, 9, 9 and ore 9, 9, 11, 11, 10, 9, 9 (68 each a week; added: 64) | D-94 |
| GAM-3-7 | Easy and Expert, a computer's town with a Village Hall | its gold income 375 and 625 | §1.4 (the wiki agrees) |

### 6.1 The outcome (E10 T16, 2026-12-05)

Run on the capture harness (Complete 4.0 `Heroes3.exe` under Wine, without HD), five parts, two
runs each (E10 decision 62: two worker sub-agents): **a** Rebellion (shipped), Red on Random, twelve
new games (row 1); **b** a writer's map, Red's two heroes, Artifact (row 2); **c** Arrogance
(shipped) on Artifact, then Rebellion, Begin (row 3); **d** a writer's map in a hot seat, Red Mild and
Blue Severe, both Gold, days 1 and 2 (rows 4, 5); **e** a writer's map, a single scenario, Blue the
computer's (an Inferno town with its Village Hall alone, its eight heroes walled in, three sawmills
and three ore pits flagged), Impossible days 2 to 8, then Easy and Expert day 2 (rows 6, 7). Specs
`experiments/specs/E10-batch-GAM-3{b,d,e}.toml` (a and c play shipped maps), recipes
`clients/capture/batches/E10-batch-GAM-3{a..e}.toml`, results `experiments/results/E10-batch-GAM-3{a..e}.md`
and `…-run2.md`. The runs differ only in their draws (the bonus's kind and amount, Rebellion's
Random town, the computer's drawn bonus). **Every row as read.**

| Row | Part | Verdict | What the original did | Rules |
|---|---|---|---|---|
| GAM-3-1 | a | as read (D-91) | 24 games without a hero on Random: 9 Gold, 15 Resource, no Artifact (VCMI's three-way draw would give none in 24 with about 6 × 10⁻⁵); each Resource its faction's (Rebellion's Red town Random, drawn anew each game: Dungeon +3 sulfur, Castle +8 wood and ore, Conflux +5 mercury …), each Gold 500 to 1 000; the treasury Normal's row plus it | GAM-BON-001, -002, -003 |
| GAM-3-2 | b | as read (D-92) | the first hero the first placed (GAM-3-2, of the higher type; the hero list in type order: GAM-3-2b first); its treasure (Speculum, Legs of Legion) in misc 1, its first worn position that takes it; nothing on the other | GAM-BON-004 |
| GAM-3-3 | c | as read (A-66) | Artifact kept on Rebellion before Begin; Red's drawn bonus Artifact (game +0x1F864 0), no hero, no artifact, the treasury Normal's row (20, 10, 20 000) | GAM-BON-004, GAM-RES-002 (`ADV-QUIRK-70`) |
| GAM-3-4 | d | as read (D-93, A-65, 53 bits) | Mild: 17 wood and ore, 8 of each rare, 20 700 → 17 595, 20 900 → 17 765; Severe: 14, 7, 20 900 → 14 629 and 20 800 → 14 559, one below 70 % | GAM-HCP-001, GAM-BON-002 (`ADV-QUIRK-69`) |
| GAM-3-5 | d | as read (D-93, A-65) | day 2's income: wood 2 → 1, crystal 1 → 0 for both; Red's town 500 → 425; Blue's 2 850 → 1 994; each treasury day 1's plus it | GAM-HCP-002 (`ADV-QUIRK-69`) |
| GAM-3-6 | e | as read (D-94) | Impossible: wood by weekday 1 to 7 (day 8, then days 2 to 7) 11, 11, 10, 9, 9, 9, 9, ore 9, 9, 11, 11, 10, 9, 9: 68 a week each (the added sum's 64 refuted); the town's 500 gold → 750 (× 1.5; 1 500 from day 3 after its Town Hall); Red, human, 500; the computer's start Impossible's computer row (15, 7, 10 000) | GAM-DIF-001, -002, GAM-RES-002 |
| GAM-3-7 | e | as read (§1.4) | day 2's gold 375 on Easy (× 0.75), 625 on Expert (× 1.25); wood and ore 6 and 6 on Easy (no raise), 9 and 8 on Expert | GAM-DIF-001, -002 |

**Not predicted** (nothing for the engine): the computer built a building a day (a Tavern on day 1,
its Town Hall on day 2 …), no Marketplace or Silo, hired no hero (eight held), and its first hero
left its list on its day-5 turn (no battle; not followed: no income read depends on it); its chosen
faction (+0x1F6B0) read 6 while its town is an Inferno, the record of a colour whose map gives no
main town (the scenario's drawn town; the Resource bonus reads it, as §1.3 says, and the engine's
GAM-BON-003 its resolved faction, TWN-SET-001).

## 7. The interfaces' sketch (for T13b)

- **The setup:** `PlayerSetup` gains `bonus` (Artifact, Gold, Resource, Random) and `handicap`
  (None, Mild, Severe); the default for the import, hand-built setups and older replays decides
  whether any golden replay moves (§9 question 8). Nothing to validate beyond the values (A-66:
  Artifact without a hero accepted).
- **The build** (`GameState::new`, after the adventure's draws, before the merchants' stock): per
  player in colour order, not out at the start: the starting row (the computer's by
  `PlayerSetup.human` if the computer's factors are in), the bonus (Random drawn with the
  first-hero test; gold; the faction's resource: a per-faction entry in the town part, tier 1 data,
  ADR-0006; a treasure from the pool's marks given to the first hero: an `h3-adventure` draw on
  `ArtifactMarks` as `draw_merchants` does, and the heroes' give), then the handicap on all seven.
  **The faction** of a Random choice that only the resource bonus reads: drawn at the build (the
  setup stream moves for such maps) or the bonus after the taverns' first fill (§61's order kept).
  **The first hero** (D-92): a fact the build derives (the pick, the first in object order, the
  main town's), kept only for the bonus.
- **The state:** the handicap per player (read every day; game state hash v46) and the drawn
  bonus per player (for the views).
- **The day's income** (`day_income`): the computer's resource bonus by the day of the week, then
  the handicap on the six; gold's computer factor and handicap on the gold but the Treasury's
  (TD-33); the X87 products (A-65). Its readers (the Thieves' Guild's row, the computer's weights)
  take the handicapped income as the original's do.
- **The views and the wire:** each player's handicap and drawn bonus public (the in-play scenario
  information); `h3-protocol`'s next version (the server lane's), the env's setup choices (the
  ai lane's).
- **Replays:** the setup's bonus and handicap per player (adventure replay format v35).
- **The clients:** `CLT-STUB-9`, `-10` lifted by the client lane once `GameSetup` has both
  (`h3_client::begin`, the save's `[save]` table), or `cross-lane` in the increment's last round;
  the map client's in-play scenario information.
- **`h3-experiment`'s spec:** per player bonus and handicap (`cross-lane`, as T5 allowed).

## 8. The proposed rule ids

`GAM-BON-001` the choice and Random's draw (D-91), `-002` gold, `-003` the faction's resource,
`-004` the artifact (the first hero, D-92; A-66); `GAM-HCP-001` the handicap's start, `-002` its
income (D-93, A-65, TD-33); `GAM-RES-002` amended (the computer's row) and `GAM-DIF-001` the
computer's resource bonus (D-94), `-002` its gold factor, if the computer's factors are in.

## 9. For T13b: the checkpoint's questions

*Answered at T13b (2026-12-04, ADV-Q67; E10 decisions 54 to 61):* 1 all three; 2, 3, 5 the
reading's; 4 the reading only; 6 and 7 accepted, no flag (`ADV-QUIRK-69`, `-70`); 8 no bonus; 9 at
the build (the agent's call); 10 `cross-lane` here; 11 beside the build. Design note
`E10-design.md` §40 to §54.

1. **Scope:** the bonus and the handicap, and the computer's factors (its starting row, its
   resource bonus, its gold factor; E10's per the E08 and E31 surveys, the same functions,
   gated by `PlayerSetup.human`)? Recommended: all three.
2. **D-91:** the reading (gold or resource without a hero)? Recommended.
3. **D-92:** the reading's first hero? Recommended.
4. **D-93:** the reading's handicap; VCMI's growth or free percentages as a later option?
   Recommended: the reading only.
5. **D-94:** the reading's compounding? Recommended, row GAM-3-6 to confirm.
6. **A-65:** accepted and modelled (as A-63); `strict-fixed` exact 70 % or the same?
7. **A-66:** accepted (nothing given)? Not chosen: refused at validation, redrawn.
8. **The default** for the import, hand-built setups and older replays: no bonus and no handicap
   (no golden moves; the shell, the env and the server choose) or the original's record (Random,
   none: every golden on a shipped map moves)? Recommended: no bonus.
9. **The faction's draw** for a Random choice the resource bonus alone reads: at the build (the
   setup stream moves on such maps) or the bonus after the first fill? Agent's call proposed.
10. **The stubs:** `CLT-STUB-9`, `-10` lifted by the client lane after the engine's round, or
    `cross-lane` here?
11. **Batch GAM-3:** the seven rows (§6) with the harness's additions, before the build or beside
    it?
