# E09 last-rules survey (E09 T86): the town's name, the RoE Conflux start, the original computer's town rules, the client's town facts, E18's town tree

Date: 2026-12-10. Scope: E09 increment 9, E09's last (the epic's decisions 314 to 319), input for
the design note's Part K (`docs/epics/E09-design.md` §161 to §176), its ADR amendment drafts and
the cut. **T86 whole, by sub-agents** (the user at its start; decision 317's one checkpoint): each
item read, compared with VCMI and the wiki, and drafted (its survey section and its Part K section)
by one sub-agent with a narrow brief, two at a time; the session merged them, numbered the ids and
wrote §0, §9 to §11. Input, not rules (`README.md`): a fact becomes binding when a task writes it
into the catalog with its sources and tests.

Terms: a town's **visitor** is its visiting hero (+0x10), its **garrison hero** the one in the
garrison (+0xC). A player's **team** is its alliance (a player alone is a team of one); a team
**has a human** when one of its players is human (`team_has_human` 0x42B9E0; the engine's
`PlayerSetup::human`). The **difficulty** is the game's level 0 (Easy) to 4 (Impossible), game
+0x1F6D8. **The computer** is the original's computer player (the `ai_*` code); its rules here are
asymmetries (E31 survey §3.6, §5.3): what the original gives or does to a computer player that a
human's command cannot. Building ids are **the executable's** unless the text says "the pack's
slot". GENRLTXT ids are the text tables' records counted from 0.

**Sources** (retrieved 2026-12-10):
- `original-data`: a code reading of the user's `Heroes3.exe` (SoD 4.0 Complete, SHA-256
  `aac39e8c…`); every address cited has an entry in `docs/exe/map.toml`. §1 to §3 and §7 follow the
  human player's path (the new game, the build, the town screen) and name the computer's where it
  differs; §3 to §6 are the computer's own paths (`ai_*`), each beside the human's. Each section
  names what it read whole and what it did not read.
- VCMI 1.7.5 (GPL-2+, tag `1.7.5`, commit `6901839ae976`), read from the tag's sources.
- The wiki (heroes.thelazy.net; each page's URL in its section).
- The engine's code at `master` 6d110dd (§7, §8).
- E31's survey (`E31-computer-player.md`) and its readings, each re-read here where a rule would
  rest on it (a second, independent look in the sense of `docs/04-rules-and-sources.md`, "Confirm
  before flagging").

## 0. Findings in short

- **The town's name (§1).** `townname.txt` holds 9 factions × 16 names, loaded once at the
  program's start (`town_names_load` 0x5B9600). At the new game (`setup_towns` 0x4CAA70) a town
  keeps the map's name; an unnamed one is drawn after its faction is known, the towns in their
  entrances' order (level, row, column), from the game's main generator, uniform over its faction's
  names not given yet (no draw for the last); past a faction's sixteenth, another faction drawn
  until one has names left. Every player sees the one name, a save keeps the text, nothing renames.
  VCMI agrees; the wiki says only "random". T-42 (every list used: the original loops for ever;
  fix), T-43 (Strongglen in two lists; faithful, a note).
- **The RoE Conflux start (§2).** The original never reads a main town's type for a faction: a
  colour's faction is its dialog choice as given (0x58863E), and a Random choice over an empty set
  gives Castle without a draw (T-44, folded into `TWN-QUIRK-4`). The generator's Conflux town in an
  RoE map exists only with that colour's Conflux choice, which the original then plays; E14 T7e's
  oracle Castle comes from a harness state the dialog cannot make. `map_player_read` adds Conflux's
  bit for the map's random-town flag in every format (0x4C3FBC): **TD-49** against T1a1's "eight
  bits", no shipped or generated map playing differently. Change (b) of the rmg lane's note: narrow
  it to the empty set.
- **The computer's build day (§3).** A build by the computer marks its town for 2 days on Easy and
  Normal when the owner's team has no human (a defeated human still counts), 1 otherwise; every
  marked town counts down at each day's start; day 1 is free; a capture keeps the mark but where a
  team with a human takes the town from a team without one, **by teams** (the engine compares the
  players: a divergence fixed as read). The wiki agrees; VCMI has no such handicap. At the checkpoint
  the weaker player's own policy, not the engine's (decision 324); the capture's clear stays, a
  fairness quirk read by teams (T-53).
- **The computer's market (§4).** AI-Q47's lot confirmed whole (`market_trade_factor` 0x5ECD20,
  `ai_market_trades` 0x42AC20: f64 with the f32 rate widened, the human's count of Marketplaces but
  no trade at 0): worse than the human's in 98 of the base pack's 420 cells. Its treasury trades are
  whole lots as the human's, but its sales for gold at 75 and 150 gold a unit come one gold short in
  3 781 of g = 1 to 20 000 (T-47, new). The Artifact Merchants' price trunc(cost / rate), one unit
  under the human's half-up in 61 % of costs. Inside a dwelling's or a Refugee Camp's hire the same
  lot and count, per offer before its count, the Marketplaces bought first. No dispute; VCMI and the
  wiki silent on the computer. T-45 to T-48.
- **The Castle Gate's jump (§5).** The computer's search and walk are one call, so between its own
  Infernos a gate's purchase never fails: the jump is the human's two builds and the gate at the
  same price, test and day's build, but costs 100 points and makes no learning or visit at the
  arrival (T-50). At an ally's Inferno without the gate the ally pays (its day's build spent, a
  human ally not asked) and, the ally short, the hero still jumps from the gateless town (T-49,
  exploit-fix; E31 §5.5 #59 answered). A jump into a town without the gate never happens.
- **The artifact exchange (§6).** In its own town only, above Easy, with the visitor's points left
  and a garrison hero (read at the visit's start): after the Artifact Merchants, before the war
  machines, the visitor's artifacts offered to the garrison hero, then back; worn positions 0 to 16
  and the backpack into worn positions; never the book, position 18, the Grail or (in effect) the
  Catapult. The human's screen swaps the heroes only. T-51.
- **The client's town facts (§7).** The original computes the ship (MCL-Q300) and the growth's
  parts (MCL-Q303) at each load of the town screen: one query then serves both with nothing on the
  move's path. A switch's three sites (MCL-Q304) teach without visiting. A town's hire closes after
  any purchase (MCL-Q308: the original and VCMI; E09-growth §8 corrected). AI-STUB-40's read is the
  merge on copies. GAM-1-4 verifies TWN-VEW-004. T-52 (the siege merge's 32-bit value wraps; fixed).
- **E18's town tree (§8).** Every CT-1 and CT-66 to CT-85 site found again at `master` 6d110dd, with
  12 the E18 survey did not list (`WeekKind::Of` and the wire's `Week::Of` hold two creatures,
  `TownUpgrades.levels`, the upgrade listing's nibble, the computer's loops, the env's turn bound,
  the harvester's writer). Laid as lines and steps by ADR-0031 point 7, **SoD's bytes stay equal**:
  the flat index `line − 1 + lines × step` keeps the 14 slots in their order, a dwelling or horde as
  `u8 line, u8 step` the bytes of `level, bool`; no hash, replay, encoding or import version moves.

The checkpoint's answers are §12; the design note's Part K (`E09-design.md` §161 to §176) holds the
design as decided.

## 1. The town's name at the new game (MCL-Q67)

The ground: MCL-Q67 (E24 M5 T4c's facts audit; the town lane's inbox of 2026-11-27) and MCL-Q302
(E24 M7 T2b). ADR-0028 point 2 left an unnamed town's name to the client ("the original's lists
are text"); survey `E09-towns.md` §2.4 called the names presentation only and did not follow them.

### 1.1 The reading

The path: the human's new game (`new_game_heroes` 0x4BFE70 calls `setup_towns` 0x4CAA70 at
0x4C0013, after the map's read and the random objects). **Read whole:** `setup_towns` 0x4CAA70,
the loader 0x5B9600 (named here `town_names_load`), `sampler_draw` 0x50C740, the samplers'
static constructor 0x4CA9E0, its element 0x4CAA10 and its exit hook 0x4CAA20. **Read in part:**
`town_read` 0x5BCD60 at the name (0x5BCF51 to 0x5BD051).

- **The list:** `town_names_load` 0x5B9600 (called once, by `game_init` 0x4ED650 at 0x4ED8EF, at
  the program's start, not per game) loads `townname.txt` (`H3bitmap.lod`; `H3ab_bmp.lod`'s copy is
  byte-identical) and fills `town_names` 0x6A6048, 144 text pointers: **row = faction × 16 + i**
  (nine factions in `TOWNTYPE.TXT`'s order, Castle 0 to Conflux 8, sixteen names each), the row's
  first column, `empty_text` 0x691210 for an empty row (the shipped file has none). The 144 rows:
  1 to 13 letters, ASCII, no `%`; **one text twice**, "Strongglen", Rampart's row 10 and
  Stronghold's row 13 (T-43).
- **The samplers:** `town_name_samplers` 0x6971A0, nine of 0x18 bytes (the low value, the count
  left, the used bytes at +0xC), each over 0..15 (`sampler_init(0, 15)` by 0x4CAA10). Globals, built
  at the program's start; **`setup_towns` refills all nine at its start** (0x4CAA96 to 0x4CAACF),
  so the names are not repeated within one map's setup and nothing carries between games. Not saved.
- **The walk** (0x4CABAD to 0x4CADF5): per level (one, or two with the underground, game +0x1F888),
  per row, per column, each tile of class 98 or 77 with the entrance bit (+0xD & 0x10): the town
  record's tile; a class 77 tile becomes class 98 of its setup record's faction (+0x68, already
  resolved by `load_town_body` 0x5019F0 at the map's read, survey `E09-towns.md` §2.3) and is
  redrawn (0x4CAC86). **So the name is drawn after the random town's faction**, per town in the
  **entrance tiles' order (level, row, column)**, not the file's.
- **The name** (0x4CACA0 to 0x4CADA0): the setup record's flag +0x54 set (the map names it): its
  text +0x58 copied into the town's name (+0xC4, a 16-byte string), no draw (an empty name the map
  flags stays empty). Else `sampler_draw` on the faction's sampler (0x4CACD4): **uniform over the
  faction's names not drawn yet** (`crt_rand` mod the count left, **no draw when one is left**, then
  the k-th unused index); **once the faction's sixteen are used** (−1): `random_between(0, 8)`
  (0x4CACE5) for a faction, then its sampler, again until one gives a name (0x4CACFE): in effect
  uniform over the factions with names left, **Conflux's list included on an RoE map**. Every list
  used up (more than 144 unnamed towns) **loops for ever** (T-42; the original's 48 towns per
  map never reach it). The text `town_names[faction × 16 + k]` is copied into the town (+0xC4).
  Then the town's setup (`town_setup` 0x5C0670, its garrison, buildings and guild draws) and its
  redraw: **the name draws interleave with each town's own setup draws**.
- **The generator:** the game's main one (`crt_rand` 0x617E5C, through `sampler_draw` and
  `random_between` 0x50B230), seeded as every other new-game draw.
- **One state:** the name lives in the game's town record, which every player's screens read
  (`town_popup` 0x41691F, `town_screen_load` 0x5C68D7, `town_screen_hover` 0x5C7C9C,
  `town_gate_dialog_row` 0x5C2633: named, not read): **every player sees the same name**.
- **The save keeps the text:** `town_read` 0x5BCD60 reads it into +0xC4 (a stream version of at
  least 0x19: a 2-byte length then the bytes, 0x5BCF54 to 0x5BD031; older: 13 bytes, 0x5BD039).
  The samplers are not saved (nothing draws a name after the start).
- **No later change:** the writers of +0xC4 a grep finds are `setup_towns`, `town_read`, `town_init`
  0x5BDE80 (clears it) and whole-record copies that copy the name with the record's next fields
  (+0xD4, +0xE0): 0x4AD8D0 (`adventure_battle`) and five sites in the battle's and the network's code
  (found by the grep, not read, so not named here). No rename.
- **MCL-Q302** (`town_screen_load` uses the name as `c_sprintf`'s format, E24 M7 §7.6): a drawn
  name holds no `%` (the 144 rows checked), so only a map's own name can reach the slip.

### 1.2 The engine today

- **The import:** `h3_map::import` (`import/town.rs` line 226) decodes the map's name
  (Windows-1252) into `h3_towns::TownSetup::name: Option<String>` (`setup.rs` line 169); the
  writer (`writer/town.rs`) writes it (the fixtures' "Haven", "Harbour" and the like).
- **The state:** `town_setup` (`h3-towns/src/setup.rs` line 506) copies it into
  `TownStatic::name: Option<String>` (`record.rs` lines 219-226, "the client's: the original's lists
  are text; ADR-0028 point 2"); the town state hash v5 covers it (`store.rs` lines 319, 360-365: 0
  for none, else 1 and the text). No draw, no rule reads it.
- **The view and the wire:** `h3_game::TownView::name` (`town/view.rs` lines 54-56, 269) and
  `h3_protocol::wire::game::Town::name: Option<String>` (lines 2221-2223), none for an unnamed town.
  `GameEvent::TownChanged` carries no name (a fold keeps the observation's, `view.rs` line 581).
  The env's encodings hold no name.
- **The client's stand-in:** `h3_map_view::picks::town_name` (`clients/crates/h3-map-view/src/
  picks.rs` lines 45-66; E24 design §5.27): the faction's sixteen in an order drawn from the game's
  seed, the town's by its id (two towns sixteen ids apart repeat; no fallback list); readers
  `town/played.rs` `name` (lines 411-417), `engine/hover.rs` (lines 118-121), the status window
  (E24 design line 4002: the faction's first without a seed). The client names a record by the
  catalogue's `town-name` family over `TownName.txt` (row faction × 16 + i).
- **The packs:** no town name (grep "Castellatus": none). `h3-harvest` reads `BldgNeut.txt`,
  `BldgSpec.txt`, `Dwelling.txt` and `Building.txt` for the town records (`lib.rs` lines 207-212),
  not `TownName.txt`. The packs do hold names of the same kind: the buildings' (`towns.toml`, hashed
  in the town part, `ruleset.rs` line 1489) and the heroes' (`core.toml`, "Orrin").
- **The setup stream's order** (`GameState::new`, `h3-game/src/state.rs` lines 488-574): the
  players' random factions, the random heroes, the random towns' factions (`TownId` order), the
  main towns' heroes, each town's garrison and buildings (`TownId` order), the starting armies, the
  experience, the objects' contents, the level seeds, the levels at load, the Portals, the starts'
  bonuses, the Artifact Merchants' stock and **the Grail's place, the last** (design §148 point 6).
  The guilds draw from the towns' stream first (`town::draw_guilds`), in `TownId` order where the
  original draws them in `setup_towns`' tile order. `h3_towns::MAX_TOWNS` is 65 536 (the original's
  48), so a map past 144 unnamed towns is loadable here.

### 1.3 VCMI 1.7.5

`lib/gameState/CGameState.cpp` `initTownNames` (lines 766-808), called after `initTowns` (line 230;
the random towns' factions resolved earlier by `randomizeMapObjects`): in the map's town list's
order (`CMap::getAllTowns`, the objects' order), a town with a name skipped; per faction of the
default allowed the indexes of its names (`TOWNNAME.TXT`, sixteen rows per `TOWNTYPE.TXT` row:
`lib/entities/faction/CTownHandler.cpp` lines 204-221), drawn uniform without repeats from the
game's generator (`RandomGeneratorUtil::nextItem`); a faction used up draws another among those
with names left (uniform); none left: "core.genrltxt.508". The name is kept as a text id in the
town (saved). VCMI adds a rename of its own (the town screen's editable title,
`client/windows/CCastleInterface.cpp` line 1508; `ChangeTownName`, `server/CGameHandler.cpp` line
3385): not the original's.

### 1.4 The wiki

"Map Editor - Objects" (https://heroes.thelazy.net/index.php/Map_Editor_-_Objects), Town
properties: "Name: The name of the town. By default, a random name is chosen." Silent on the lists,
the repeats, the moment and the generator.

### 1.5 Agreement, disputes, quirk candidates

- **Agree** (the reading, VCMI): a map's name kept; else drawn once at the new game after the
  random town's faction, uniform over its faction's unused names, another faction's (uniform over
  those with names left) once used up, from the game's generator; one name for every player; the
  save keeps it. The wiki agrees as far as it goes.
- **Differ, no dispute** (no rule's outcome): the towns' order (the original's entrance tiles,
  VCMI's object list) decides which town of a seventeenth of one faction gets a foreign name; the
  original interleaves each name with its town's setup draws, VCMI draws them in a pass of their
  own; every list used up: the original hangs, VCMI names "core.genrltxt.508".
- **T-42** (quirk candidate, suggested **fix, no flag**: a hang, unreachable in the original's 48
  towns, reachable here, a crafted map past 144 unnamed towns): the name draw never ends once every
  list is used up.
- **T-43** (quirk candidate, suggested **faithful, no flag**, a note in the rule rather than an
  entry: harmless data): "Strongglen" is both Rampart's and Stronghold's, so two towns of a map may
  share a name (the lists are kept apart by place, not by text).
- **MCL-Q302** stays the client's (a display slip of the town screen; no drawn name reaches it).
- **Batch TWN-9:** no row (no float, no table but `townname.txt`'s rows, read from the file; the
  path read whole).

### 1.6 Not read

Network play (the host's copy of the towns), a campaign scenario's start (whether its carried towns
pass `setup_towns` alike), the random map generator's path (its maps' towns are unnamed and meet the
same walk at the new game), `town_write` (`town_read`'s twin, the save's writer), the record copies
listed above, the screens that read the name, HotA's lists (`HotA.dll`, the Cove's names).

## 2. An RoE map's Conflux start (TWN-SET-001; RMG-QUIRK-32)

The ground: the rmg lane's inbox note of 2026-12-03 (E14 T7e, `shared/e14-t7e`, E14 decision 36):
(a) `h3_map`'s writer holds a Conflux town (class 98, subclass 8) in an RoE map for the
generator's own layout (`Layout::roe_conflux`); (b) the import's `starts` gives an RoE map's player
whose main town is a Conflux town Conflux too, "alone when no bit is set" (an agent's call, not a
reading). The evidence it had: E14's oracle case `m1-2p-roe-conflux` (E14 log, T7e): the original
writes red's main town 98/8 with red's allowed-towns byte 0; the game starts on it; **with red's
dialog slot Random** (the harness sets only the generator's choice) red's chosen faction is Castle
and its hero a Knight at the Conflux town; a slot's own Conflux choice "taken as given"
(`scenario_dialog_begin` 0x58863E) was read, not observed.

### 2.1 The reading

The path: the human's new game, single and network (not the computer's own routines: a computer
colour's faction is set by the same dialog step). The scenario list's header read
(`map_file_open_header` 0x513320 → `map_header_read` 0x4C4390 → the player record's reader
0x4C3EF0, named here `map_player_read`), the dialog's version and rows (E27's readings), Begin with
a random map (`scenario_begin` 0x58BCE0), the choices into the game (`scenario_dialog_begin`
0x588330, from `new_game_start` 0x58C570), the start (`main_town_heroes` 0x4CA040, `load_town_body`
0x5019F0, `load_hero_body`, `tavern_hero_draw` 0x4BB5E0). **Read whole:** `map_player_read`
0x4C3EF0 to 0x4C41A0 (everything but AB's hero list after it), `random_allowed_faction` 0x5132D0,
`bitset4_test` 0x4CF960, the edition table's initialiser 0x4ECD00 and `bitset4_set` 0x4ECDE0's set
branch. **Read in part:** `map_file_open_header` 0x5135A0 to 0x513673 (the players' loop),
`scenario_dialog_begin` 0x5885C0 to 0x5886E8, `scenario_begin` 0x58BCE0 to 0x58BE7F (the random
map's branch), `scenario_version_from_slots` 0x58E840 to 0x58E990, `map_header_read` 0x4C4640 to
0x4C46A9 (the players' loop). The rest from the map's entries (E09 T1a1/T1a2, E27 M1 T1b2, E14).

**The player's allowed set** (`map_player_read` 0x4C3EF0; `this` the colour's
`player_attributes` record, game +0x1F90C + 0x44 × colour, filled at every header read):

- The allowed towns into the u16 +0x8: **one byte in RoE** (format 0x0E, 0x4C3F5C: zero-extended,
  Conflux's bit 8 clear), a u16 from AB on (SoD first skips one byte, the town-choice byte,
  0x4C3F79). The map's format is the function's argument (the header's u32), not
  `[game]+0x1F698`.
- **The random-town flag** (+0xA, the byte after the set): when set, **Conflux's bit is added**
  (0x4C3FBC: bit 8 of +0x8) **in every format**, RoE included.
- **The edition's test** (0x4C3FC0 to 0x4C3FDA): `bitset4_test` 0x4CF960 of bit 1 (AB) in
  `edition_formats` 0x699240 of the `edition` 0x67F554; when the edition plays no AB map, Conflux's
  bit is cleared, flag or not, in every format. The table is built by 0x4ECD00 (a static
  initialiser, no caller): editions 0 to 3 play the formats 1, 3, 5, 0xF (bit 0 RoE, 1 AB, 2 SoD);
  this build's edition is 3, so **the bit stays**. The original's own rule for a player is thus
  "the edition decides, not the map's format" (E09 decision 14's words).
- The main town (+0xC): the type field +0x10 set to −1 (0x4C3FFD); RoE generates the hero (+0xB 1)
  and has no type byte (0x4C4010); from AB the generate byte and the type byte (signed, into +0x10,
  0x4C403F). **No reader of +0x10 found** (`grep 0x1f91c]`: none; other bases not searched), as
  VCMI's "starting town type, unused": the main town's type never sets a faction. H3API calls
  +0x10 `generateHero` (BOOL32); the reading says the main town's type byte.
- Then the position (+0x14 to +0x17), the random-hero flag (+0x18), the main hero's type (+0x1C) and
  portrait (+0x20) with an RoE remap of 0x80 and 0x81 (not followed) and its name (+0x24).

**The shipped maps** (a one-off count of the 159 maps' player blocks, the script not kept): the
flag is set on exactly the colours that allow every faction (446 of 742 playing colours: 107 RoE
all eight, 193 AB and 146 SoD all nine; the census §1.2 counted 447) and on no other; no RoE colour
allows all eight without it. So on every shipped map the reader's rule (the flag adds Conflux) and
decision 14's (all eight bits add Conflux) give the same set.

**The header's pre-draw and the empty set** (`map_file_open_header`, `map_header_town_draw`
0x51362A): per playing colour the count of bits 0 to 8; **a count of 0 skips the draw**
(0x513623, k = 1) and no bit is found, so the town is **0, Castle** (0x513649); the same in
`random_allowed_faction` 0x5132D0 (an empty mask: k = 1, no draw, 0 at 0x513317). The dialog shows
that faction for a colour with one or none (the flag clear, `faction_choice_offered` 0x58CE70
false), its town arrows disabled (`scenario_town_choosable` 0x58CEB0): an empty set plays Castle,
never refused.

**The choice at Begin** (`scenario_dialog_begin`, 0x588630 to 0x5886DB): the colour's record's town
(+0x24) when not −1 into the chosen factions (game +0x1F6B0) **as given, with no test against the
set** (0x58863E); −1: a human's the pre-draw (0x58869D), a computer's `random_allowed_faction` over
+0x8 (0x5886CD), a colour that does not play kept.

**Where an RoE Conflux start comes from** (Begin with a random map, `scenario_begin` 0x58BD62 to
0x58BDE0): `random_map_generate` 0x5860E0 hands the generator each colour's human flag and the
record's town (the generator's draws keep RoE's eight, RMG-QUIRK-32), so **a Conflux town in an RoE
map always comes with that colour's record holding Conflux**; then `scenario_header_read` 0x583170
reads the generated file (the reader above: the colour's set empty, the flag 0 as the generator
writes it, `rmg_write_header` 0x549CB0, E14 survey §2.5; the pre-draw Castle) and 0x58BDB0 copies
the own record's players block (0x1CC bytes) and hero owners into the game; the dialog's records are
not touched there, so `scenario_dialog_begin` then writes **Conflux** over the pre-draw. Every
template gives a colour one start zone at most (the packs' `rmg.toml`, the AB and SoD templates; two
AB templates repeat ownership 0 only), so the colour's RoE byte is always 0 there. The format comes
from the dialog's version (+0x1898, `random_map_generate`): a single player's on the Complete
edition is SoD (E27 design §3.12; a map's format never lowers it), so **the original makes an RoE
random map only in network play with an RoE-edition slot**; the version's fall with the advanced
panel shown (+0x37C, 0x58E876) turns the Conflux choices Random (0x58E962 to 0x58E96F), and the
arrows then skip Conflux (E27 §23.3): a Conflux choice survives only when the panel was hidden at
the fall. The oracle's state (the record Random, the generator's choice Conflux) is not one the
original's dialog makes.

**What the chosen faction feeds** (the readers of game +0x1F6B0): the main town's hero
(`main_town_heroes`, `hero_draw_of_faction` 0x4BB400 over it, the colour's, not the town's; the
RoE map's pool holds the Conflux heroes 128 to 143 outside a campaign, `map_header_read`
0x4C48EF), a random hero of the colour (`load_hero_body` 0x50234A), a random town aligned to or
owned by it (`load_town_body` 0x5020AB, 0x50215B), the tavern's slot (`tavern_hero_draw`
0x4BB5FD; its `map_kind` test needs edition 2, never here), the puzzle map (0x41A850, 0x52CA13),
`hero_displayed_army` 0x52F061. So the original's real RoE Conflux start (the record Conflux) plays
Conflux throughout (a Conflux hero at the Conflux town); the oracle's (the record Random) Castle
throughout (a Knight there).

**Refusals, crashes, clamps:** none in the paths read: no test of the main town's type or of the
format against a town's faction; the two clamps are the edition's (Conflux's bit cleared on an
edition without AB) and the empty set's fallback to Castle. The oracle's game started (E14 T7e).

### 2.2 The engine today

`h3_map::import` (`crates/h3-map/src/import/town.rs`, `starts`, lines 105-115): the RoE set gains
Conflux when its eight bits are all set (decision 14) **or its main town is a Conflux town** (T7e,
`conflux_main`), so with no bit `{Conflux}` and `FactionChoice::Fixed`, with bits their factions and
Conflux, `Random`. The reader keeps the random-town flag (`parse/mod.rs` 177, `random_town`); the
import never reads it. TWN-SET-001 (`docs/rules/catalog/town.toml` ~490); `GameSetup::validate`
refuses Random over an empty set and a fixed faction outside the set (`GameSetupError::Choice`,
TWN-QUIRK-4). Tests: `crates/h3-map/src/tests/towns.rs` `an_roe_maps_conflux_main_town_adds_conflux`
(RoE 98/8 with 0: `{Conflux}` Fixed; with 0x01: `{Castle, Conflux}` Random; RoE 98/0, 77/0 and SoD
98/8 with 0x01: `{Castle}`); `h3-pack-rmg`'s `an_roe_maps_conflux_choice_is_taken_as_given_by_the_flag`
(byte 0, a game set up). The starting hero's faction is the colour's resolved one (TWN-SET-009), as
the original's. The doc comment's v37 line of `MAP_IMPORT_VERSION` names E12 T9 alone (T7e moved
no version).

### 2.3 VCMI 1.7.5

`lib/mapping/MapFormatH3M.cpp` `readPlayerInfo` (lines 229-309): RoE's set is eight bits; the flag
read as `isFactionRandom`; a set kept unless the flag is set with every faction of the format (then
the default, every faction: nine); **an empty set warned and ignored** (lines 264-267: the default,
nine); the AB main town's type byte skipped ("starting town type, unused", line 276); RoE generates
the hero. `lib/mapping/CMapHeader.cpp` `defaultCastle` (lines 36-47): Random with the flag, else the
set's first faction; `server/CVCMIServer.cpp` 648 seats it. `lib/gameState/CGameState.cpp`
`initRandomFactionsForPlayers` (494-507): Random uniform over the set; `placeStartingHeroes`
(590-608): the hero by the player's faction, never the town's. So VCMI on the generator's RoE
Conflux map: Castle by default, any of nine selectable; a Knight at the Conflux town.

### 2.4 The wiki

[Map Editor](https://heroes.thelazy.net/index.php/Map_Editor) (retrieved 2026-12-10): Allowed
Alignments default to "Random" and set which towns a player can use; "The Random town pool will only
roll from the available towns"; the main town "seems to only have an effect on the AI behaviour and
for generation of starting heroes". Silent on Conflux in RoE maps, the random-town flag's Conflux
and the generator's RoE Conflux.

### 2.5 Agreement

- The main town's type sets no faction: the reading, VCMI and the engine (TWN-SET-009) agree.
- The chosen faction feeds the hero, random heroes and towns, the tavern: all three agree.
- The generator's RoE Conflux start in the original's own flow: Conflux (the record as given);
  change (b) gives it by default (`{Conflux}`, Fixed). VCMI: Castle by default (its empty-set rule).
- The oracle's harness state (the record Random): the original Castle, VCMI Castle, the engine
  Conflux; not a state the original's dialog makes (above).
- A crafted RoE map's colour with bits and a Conflux main town (no editor or generator writes one):
  the original its bits alone (the flag clear), the engine its bits and Conflux; VCMI its bits.
- An RoE colour's Conflux: the original by the flag on an AB-playing edition; decision 14 and VCMI
  by the flag (VCMI) or all eight bits (the engine); equal on every shipped and generated map.

### 2.6 Disputes

- **TD-49 — what gives an RoE map's player Conflux.** Reading (this re-read, 0x4C3FBC,
  0x4C3FDA): the random-town flag, in every format, on an edition that plays AB maps. T1a1's
  reading (survey `E09-towns.md` §2.2 and §3's TD-2 row, TWN-SET-001's code-reading source: "eight
  bits in RoE, nine from AB on", "a player's set has eight bits") missed the flag's bit. VCMI: the
  flag with all of the format's factions. The engine (decision 14): all eight bits. Equal on every
  shipped map (the flag set exactly with a full set) and every generated one (the flag 0, never all
  eight). Differ only on a crafted map (the flag with fewer bits; all eight without it; an AB/SoD
  set without Conflux and the flag). Decision 14's "the original's map-format test" stays true for
  a neutral random town (`load_town_body` 0x5020C5), not for a player. Confirmation: row TWN-9-2.

### 2.7 Quirk candidates

- **T-44 — an empty allowed set plays Castle.** A colour with no allowed faction gets faction 0 at
  the pre-draw and at Begin without a draw (0x513623, 0x5132F7), its arrows disabled; the generated
  RoE Conflux map is the one source (byte 0). The engine refuses Random over an empty set
  (`GameSetupError::Choice`). Suggested class: **fix, no flag**, folded into `TWN-QUIRK-4` ("the
  start's draws' empty cases", the user's class of 2026-11-02) as one more case of its original
  behaviour.

### 2.8 Batch TWN-9 rows

| Row | Set up in the original | Observe | Confirms |
|---|---|---|---|
| TWN-9-1 | The oracle's `m1-2p-roe-conflux` with red's dialog record's town set to 8 (Conflux) as well as the generator's choice | game +0x1F6B0 for red = 8; red's hero at the Conflux town of a Conflux class (16 or 17); the tavern's slot 0 of Conflux | 0x58863E "as given" (read, not observed) |
| TWN-9-2 | A shipped RoE map with a flagged colour (`All for One`, `Ascension`), single player, the advanced options | the colour's town arrows reach Conflux; `player_attributes` +0x8 = 0x1FF after the header read | TD-49 (the flag's bit, 0x4C3FBC) |

### 2.9 Not read

AB's hero list in `map_player_read` (after 0x4C41A0); readers of +0x10 through other bases than
game +0x1F90C; `scenario_begin_tail` 0x58BFC0 and `new_game_start` past the choices; `sub_457CB0`
(the header's copy at 0x58BE00); the network host's and guest's exchange of a generated map and an
RoE-edition guest's own game with a Conflux town (its edition clears Conflux's bit); the RoE remap
of the main hero's bytes 0x80 and 0x81; the town's own setup on an RoE map (`town_setup` 0x5C0670,
`town_buildings_setup` 0x5C08C0, read whole at T1a2 without a format branch noted); campaign maps.

*For the map:* `edition_formats` 0x699240's summary can lose "not read" (the values above);
`structs.toml`'s `player_attributes` can add +0xC (has a main town) and +0x10 (the main town's type,
−1 none; against H3API's `generateHero`) and the flag's Conflux bit at +0xA.

## 3. The computer's build day (TWN-BLD-004; the second day below Hard)

The ground: the ai lane's inbox note of 2026-12-02 (E31 T3c), survey `E31-computer-player.md`
§3.1 and its §5.4 row, survey `E09-construction.md` §3 (T12a's reading), E09 decision 43 (one a
town a day for every player; the computer's second day left to the computer player). This
section reads the mark again on both paths (the human's and the computer's own) and settles which
towns, days, players and difficulties.

### 3.1 The reading

The path: every caller of `town_build_effects` 0x5BEDE0 and the mark it passes (the human's hall
and Grail, the computer's purchases, its direct dwelling build and its Grail, the events, the
start's builds), then the day's count-down, the tests that read the mark, the capture and the
start. **Read whole:** `team_has_human` 0x42B9E0, `player_id_is_human` 0x4CE940, `town_buy`
0x5BF3C0. **Read in part:** `town_build_effects` 0x5BEE57 to 0x5BEEA4 (the mark); `new_day`
0x4C7FE0 to 0x4C80CF (the date, the week, the month, the towns' loop); `next_player_turn` at its
call 0x4C71CC; `town_change_owner` 0x4C633B to 0x4C63E2; `town_can_buy` 0x5C0D20 to 0x5C0D44;
`hall_dialog_fill` at 0x461710; `ai_town_build_choice` at 0x42AE8D and 0x42B436;
`ai_town_visit_recruit` at 0x42BC01 to 0x42BC3F; `ai_town_visit` at 0x52541B to 0x52542C and
0x5256CB; `town_init` at 0x5BDF3D; `town_read` at 0x5BCDDC; `town_list_frame` 0x5BD700 to
0x5BD739; every write of a player record's human flag +0xE2 (by grep).

- **The set** (0x5BEE65 to 0x5BEEA0): with the mark argument and a building other than the ship
  (20): the game's difficulty byte (game +0x1F6D8, a signed compare, 0x5BEE77) below 2 and
  `team_has_human` false for the team of the town's owner (+0x1; the team byte game +0x1F879 +
  colour; a neutral owner passes -1, which has no human) → **2**; otherwise **1**. A plain write
  (not a max).
- **Who counts as human** (`team_has_human`): any of the eight colours whose team byte is the
  team, by the player record's human flag +0xE2 (`player_id_is_human`); no test of being in the
  game or defeated. `player_defeated` 0x4F11A0 does not write +0xE2: the grep's writes are the
  setup's and the network's (a remote turn played by the computer clears and restores the flag
  around `ai_player_turn` in `adventure_manager_procedure` 0x4087B0 at 0x408BB8 and 0x408BFB,
  `remote_turn` 0x691209; `scenario_condition_met` 0x4F2CE0 the reverse around its tests,
  0x4F30AE and 0x4F3285; `next_player_turn`'s network branch 0x4C72F1). So **a defeated human
  still counts**: its computer allies build every day. A computer on a team with a human: 1. An
  ally of another team does not count (the team byte; no diplomacy, `E10-teams.md` §6).
- **The callers and their mark** (argument order building, mark, visit):

  | Caller | Site | Mark | What |
  |---|---|---|---|
  | `town_screen_show_build` 0x5D6A80 | 0x5D6B13 | 1 | the human's hall build (`E09-construction.md` §1.4); the human's Grail (`town_grail_build` 0x5D30D0, through it); the cheat's build-all; the Shipyard's ship (20: no mark) |
  | `town_buy` 0x5BF3C0 | 0x5BF4CE | 1 | every computer purchase (`ai_town_build_choice` 0x42AE00, `ai_town_visit`'s visiting building, the Marketplace, the Tavern, a guild, the Shipyard) |
  | `ai_town_visit_recruit` 0x42BA60 | 0x42BDE0 | 1 | the computer's direct dwelling build at a visit (no `town_buy`) |
  | `ai_town_visit` 0x5253D0 | 0x52542C | 1 | the computer's Grail building (26) |
  | `town_events_apply` 0x5BFEB0 | 0x5C0053 | 0 | a town event's buildings (`E09-construction.md` §8.3) |
  | `town_screen_pieces` 0x5C33F0 | 0x5C3454 | 0 | the cheat flag's build-all, the display pieces |
  | `campaign_town_buildings` 0x484650 | 0x4846D7, 0x48477B, 0x48478A | 0 | a campaign's carried buildings |

  The human's paths set 1 only: the owner alone builds in its hall (TD-11, 0x5D5AE2) and the
  Grail's town is of the human's team. **The 2 comes from the computer's three paths alone.**
- **The count-down** (`new_day`, called once a day by `next_player_turn` at 0x4C71CC when the
  colours' loop wraps, before the first player's turn): after the date, the week's and the
  month's events (they write no mark), **every town at once**: difficulty below 2 (0x4C806D) and
  the current owner's team without a human (0x4C8090) → a mark above 0 lowered by one (0x4C80AB);
  otherwise 0 (0x4C80BF). Not at the owner's turn; no reset at a new week beyond the day's. A 2
  exists only for a team without a human below Hard and teams never change, so in single-machine
  play the loop is a decrement of every town; its team test decides only when a colour's human
  flag changed since the build (the network's remote turn; in the engine the host's hand-over
  and take-over, GAM-END-008, -009).
- **The tests that refuse** (all test non-zero: 2 and 1 alike): the human's hall
  (`hall_dialog_fill` 0x461710: the buildable-now set empty); `town_can_buy` (0x5C0D3E, every
  computer purchase); `town_buy` again after `ai_town_buy_hook` 0x526D20 (0x5BF47B);
  `ai_town_build_choice` (0x42AE8D: a marked town scores nothing; 0x42B436 before the purchase);
  `ai_town_visit_recruit` (0x42BC01: no dwelling; then on Easy, 0x42BC0D, no dwelling for a team
  without a human at all: CPU-TWN-017, the policy's); `ai_town_visit` (0x5256CB: the
  visiting building). The Grail's building reads no mark on either path and sets it.
- **The capture** (`town_change_owner` 0x4C633B to 0x4C63B8): an old owner (not 0xFF) whose team
  has no human (`team_has_human`, 0x4C635C) and a new owner whose team has one (its own loop over
  the colours' +0xE2, 0x4C637F to 0x4C63AE) → 0 (0x4C63B8); otherwise **kept**, at any
  difficulty. A 2 taken by another team without a human stays 2 (the new owner waits through the
  next day too); taken by a team with a human, cleared at once.
- **The first day:** `town_init` 0x5BDE80 writes 0 (0x5BDF3D); the start's builds (the campaign's,
  the display pieces) mark nothing; `new_day` does not run before day 1. Every player may build
  on day 1. A saved game keeps the mark (`town_read` 0x5BCDDC).
- **What every viewer sees:** `town_list_frame` 0x5BD700 gives a town's portrait one frame up
  when +0x2 is non-zero (0x5BD731), in the owner's list and every viewer's popup (TWN-VEW-004): a
  waiting town shows as built in today.

**The rule as read.** A town is built in at most once a day. A build in a town whose owner's team
has no human, on Easy or Normal (difficulty 0 or 1), also bars the next day: such a team builds in
a given town on day D, D + 2, … and never on two days running. **Each town on its own**: the
computer builds in several towns a day (`ai_town_build_choice` over all towns), so a two-town team
builds in both on day 1 and in neither on day 2. Hard, Expert and Impossible: every day. A computer
with a human on its team (a defeated one included): every day at every difficulty. A capture keeps
the wait unless a team with a human takes the town from a team without one. `structs.toml`'s town
`built_today` (+0x2) already states this; nothing there changes.

### 3.2 The engine today

- **TWN-BLD-004** (E09 T17a, T17b, T18b1): `h3_towns::Town::built_today` (a bool, design §26);
  `Towns::build(…, mark: bool)` sets it or keeps it (`built_today || mark`), `Towns::start_day`
  clears every mark, `Towns::captured(town, clear)` (`crates/h3-towns/src/store.rs`); the game's
  `town::command::build_told` passes `event.is_none()` (the hall's and the Grail's builds mark, an
  event's does not), `town::start_day` at the income's step (GAM-CAL-002), `town::capture` with
  `clear` (`crates/h3-game/src/town/capture.rs`). The refusal `TownCommandError::BuiltToday` (the
  last of `h3_towns::check_build`'s), the hall's offer `h3_towns::buildable` and `town::offer`
  empty while marked (but the Grail's), the view `TownView::built_today` (TWN-VEW-004), the hash
  (town state hash v5: `write_bool` after the forbidden set).
- **A divergence at the capture (not a dispute; fix as read):** `town::capture` clears when the
  old owner is not human (or the town was neutral) and the new owner is: **per player**
  (`GameState::human` of the two), where the original tests **their teams**. For mixed teams they
  differ: a computer allied with a human, its town built in today and taken by a human enemy: the
  original keeps the mark (the old team has a human), the engine clears it; a town of a team
  without a human taken by a computer allied with a human: the original clears, the engine keeps.
  TWN-BLD-004's summary says "a team by the setup's teams since E10 T3a", which `capture.rs` does
  only for what is a capture. A neutral old owner: the original keeps (it skips the test), the
  engine clears for a human captor; inert (no build marks a neutral town). Hidden while the mark
  lasts one day; with the count it bars a day.
- **The inputs:** the difficulty `GameSetup::difficulty` → `AdventureState::difficulty()` (0 Easy
  to 4 Impossible); the human flags `GameState::human` (`PlayerState::human`, changed by the
  hand-over GAM-END-008 and the take-over GAM-END-009; a defeated player keeps it); the teams
  `GameState::team` (fixed, GAM-TEM-001).
- **The stand-in** (the ai lane's, CPU-TWN-011): `h3_game::computer::build::marks`, at the
  computer's `EndTurn`, below Hard and with no human on its team, keeps its towns built in today
  in its memory (`turn.marks`); `marked` reads them as built in today in the build choice, its
  purchase and the trades' Marketplaces, and `computer/hire.rs` reads them too; its own
  `team_has_human` in `computer/build.rs`.

### 3.3 VCMI 1.7.5

`lib/callback/CGameInfoCallback.cpp` (`CANT_BUILD_TODAY` once the town's `built` reaches
`TOWNS_BUILDINGS_PER_TURN_CAP`), `config/gameConfig.json` (`buildingsPerTurnCap` 1),
`server/CGameHandler.cpp` (`buildStructure`: `built + 1` unless forced; forced by the town events,
`server/processors/NewTurnProcessor.cpp`, and the cheat, `server/processors/PlayerMessageProcessor.cpp`),
`lib/gameState/GameStatePackVisitor.cpp` (every town's `built` 0 at the new day). No difficulty or
team term. Its AIs read the same cap (`AI/Nullkiller/Analyzers/BuildAnalyzer.cpp`,
`AI/Nullkiller2/Analyzers/BuildAnalyzer.cpp`); their difficulty settings
(`AI/Nullkiller/Engine/Settings.cpp`) hold no build limit.

### 3.4 The wiki

- Difficulty level (https://heroes.thelazy.net/index.php/Difficulty_level): Easy and Normal, the
  computer "builds buildings in towns once every two days"; Hard "every day"; Expert and
  Impossible silent on building; silent on teams; "in towns once every two days" does not say per
  town or per player.
- AI Behavior (https://heroes.thelazy.net/index.php/AI_Behavior): silent (only that the difficulty
  affects the behaviour).
- The Heroes 3 shoutwiki's Difficulty page that TWN-BLD-004 cites did not load (a bot wall).

### 3.5 The agreement

The reading and the wiki agree: Easy and Normal every second day, Hard every day. The reading adds
what the wiki leaves out: Expert and Impossible every day (the test is below 2), per town, only for
a team without a human (a defeated human counts), the next day only, and the capture's carry. VCMI
has no handicap (one a town a day for every player): it differs by omission, as T12a found; the
code and the wiki agree, so **no dispute**.

### 3.6 Quirk candidates

None. The handicap is a difficulty rule, not a bug: the wiki's difficulty page lists it among each
level's handicaps of the computer, and the code tests the difficulty and the team on purpose. As
read and harmless, not entered: a defeated human's allies keep building every day; a waiting town
taken by another team without a human waits on; the waiting day shows as "built today" to every
viewer.

### 3.7 Batch TWN-9

The reading is not at risk (integer paths, no float, nothing loaded at run time). Optional row, as
the team branch rests on the reading alone (the wiki silent): **TWN-9-3** (Normal; Red human and
Blue computer on one team, Tan computer alone; resources plenty): watch the towns' buildings and
the town list's frames on days 1 to 4: Blue builds in a town every day, Tan in each town every
second day; Red captures a town Tan built in that day and may build there at once. Recommendation:
not needed.

### 3.8 Not read

The network game's paths (what a build marks during a remote turn played by the computer,
`network_game_send`); the human flags of colours not in the game (the setup's writes in
`player_record_reset` 0x4B9E20 and `game_main` 0x4EE3E0: presumably 0); `ai_town_buy_hook`
0x526D20 (the mark is tested after it); VCMI's capture of `built`; whether HotA or the HD mod
change the handicap.

## 4. The computer's market (AI-Q47; E31 rows 7 and the trades inside a hire)

The ground: the ai lane's notes in the town lane's inbox of 2026-11-24 (E31 T1b: §3.6 row 7, the
merchants' price, and two checks for the port), 2026-12-01 (E31 T3a: AI-Q47, the user's answer **a
faithful quirk**: a `Trade` of a player whose `PlayerSetup::human` is false at the computer's lot in
`faithful`, the human's in `strict-fixed`) and 2026-12-03 (E31 T4b: the trades inside a dwelling's
and a Refugee Camp's hire, `AI-STUB-38`); E31 survey §2.3 ("Paying with trades"), §3.5 ("The
markets"), §3.6 row 7 and §5.3's tenth rule. E09 T61 had left row 7 to E10 (design §116); decision
315 brings it here.

### 4.1 The reading

The paths: the computer's own, `ai_pay_with_trades` 0x42A470 from `ai_army_purchase_step` 0x42D420
(0x42D4CF) under `ai_army_plan_run` 0x42D690 from `ai_dwelling_visit` 0x527B00 and
`ai_refugee_camp_hire` 0x527E10, and `ai_artifact_market_price` 0x524550; beside them the human's
screens `market_resources_proc` 0x5ECFE0 and `market_buy_artifact_proc` 0x5ED9E0. **Read whole:**
`market_trade_factor` 0x5ECD20, `ai_market_trades` 0x42AC20, `ai_artifact_market_price` 0x524550,
`ai_dwelling_visit` 0x527B00. **Read in part:** `ai_refugee_camp_hire` (0x527E64 to 0x527E99),
`ai_army_plan_run` (its stores, 0x42D690 to 0x42D6BD), `ai_army_purchase_step` (the offers' scan,
0x42D420 to 0x42D557), `ai_pay_with_trades` (0x42A470 to 0x42A53D), `market_resources_proc` (Trade,
0x5ED048 to 0x5ED0D9; the rate, 0x5ED161 to 0x5ED2DC), `market_buy_artifact_proc` (0x5EDC90 to
0x5EDCFF). Tables dumped: `market_resource_rates` 0x678344, `market_artifact_rates` 0x678370,
`resource_values` 0x68C482, `resource_values_artifacts` 0x68C492; the constants 0.999 f64 (0x63B938,
no map entry until now) and 0.99999 f64 (0x63B688). Every count below was computed in binary64 and
binary32 as the code does them, at the x87's 53 bits (`installation.md` §7.10's inference, which
batch 2b's damage stages observed: `docs/experiments/README.md`, batch 2b, 2026-10-07).

**The lot** (`market_trade_factor`, E31 T3a's reading confirmed, a second look): for s given and t
wanted, **f = v(t) / (v(s) × R) in f64** (both values `fild` to f64, R the f32 rate widened by its
caller); f ≥ 1 (the f64 1.0): **k = trunc(f + 0.999)** of s for one t; else **n = trunc(1 / f)**, the
factor returned being **fl64(1 / n)**. The human's (`market_resources_proc`, 0x5ED18E to 0x5ED2B6):
a = f32(f32(v(s)) × R), q = f32(v(t) / a), half up (trunc(+0.5 f64)) of q given, or one given for
half up of 1 / q. The computer's is never better, and worse in **98 of the base pack's 420**
(count, pair) cells, by count: 0 at 1, 3, 4, 9 and 10; 20 at 2 (14 wood for a mercury, the human 13); 16 at
5 (4 crystal for a gem, 3); 16 at 6 (174 gold for a gem, 175; 87 for a wood, 88); 8 at 7; 38 at 8. f
< 1 only when the gold is wanted (v = 1; every other pair has v(s) × R ≤ 250 ≤ v(t)). k stands at
least 2 × 10^-7 relative off its boundary (0.999's margin); n sits exactly on it where v(s) × R is
an integer (a rare at 4, 9 and 10 Marketplaces, wood or ore at 9 and 10: N = 125 or 250), where 1 /
fl64(1/N) is N at 53 bits (N − 1 at 64): the lot is the reading's at the confirmed precision.

**The count** (0x42AC42 to 0x42ACBA): the record's own player's town list (+0x3E, +0x40), each
town's every-built set +0x158 against building 14's bits (`building_bits` +0x70), at most 10, **0:
no trade**; the rate `market_resource_rates[m]` f32, widened (0x42ACC0, 0x42ACD1). The human's
count (`town_marketplace_trade` 0x5E9FE0) is the same set; the engine's floors it at 1
(TWN-MKT-001, `TWN-QUIRK-17`).

**The trades and the treasury** (§2.3's check): for s from wood to gold with a balance above 0, for
each t below 0 while s lasts: g1 = trunc(0.99999 + shortage × f), g2 = trunc(trunc(surplus / f) ×
f) (0x42AD47 to 0x42AD5E), **g = the less**; the treasury's s less g (0x42AD82), t plus **trunc(g /
f)** (0x42AD7A, 0x42AD96), t's balance held at most 0; then `ai_resource_weights` (0x42ADF0). The
human's Trade (0x5ED048 to 0x5ED0D9) moves the treasury by whole lots: `market_rate` × amount on one
side, the amount on the other, no rounding after the rate. The two agree in form when f ≥ 1 (k an
exact integer, g1 and g2 multiples of k, the gain exact). When f < 1 (a sale for gold) the gain
trunc(g / fl64(1/n)) is g × n except where fl64(1/n) lies above 1/n and the quotient falls under
the integer: in the base pack **n = 75** (a rare at 2 Marketplaces, wood or ore at 5) and **n =
150** (a rare at 5), one gold short for **3 781 of g = 1 .. 20 000** (3 gems at 2 Marketplaces:
224, not 225; 6: 449), and g2 one short at the same surpluses (a surplus of 3 sells 2); the other
n (25, 37, 50, 62, 87, 100, 112, 125, 174, 200, 224, 250) lose nothing up to 20 000. At 64 bits
every g at n = 75 or 150 would lose one (1 gem: 74). So the treasury's rounding is whole lots of
the computer's lot for every trade but these sales for gold (T-47), which the reading's
arithmetic gives and no earlier look named.

**The trades inside a hire.** `ai_dwelling_visit` (its own or an unflagged dwelling) and
`ai_refugee_camp_hire` run `ai_army_plan_run` with **the trades flag 1** (0x527B67, 0x527E7C) on
the current player's treasury (+0x9C, 0x527B60). Each purchase step scans the offers; for each with
a count and not free, **before** its affordable count, `ai_pay_with_trades` for its whole count
(0x42D4CF): the balance (each resource short of cost × count; a surplus above the larger of the
recruit reserve and 20, at most the means less the demand), the affordable count, the
Marketplaces bought first (`ai_buy_marketplaces` 0x42AB40, `town_buy` in a far town, after its
wood test: CPU-TRD-003), then **`ai_market_trades` at the same lot and count as anywhere**, the
weights recomputed. So: the same lot; the resources the offer's cost leaves short (the gold, a rare
for the dear creatures) from every surplus, in the core's order; as many as the shortage of the
affordable count needs, at most the surplus' whole lots; at every step, for every offer, so an
offer not chosen leaves its trades made (row 81, an exploit-fix in every profile). No window, no
question: the dialog the human gets is never opened.

**The Artifact Merchants' price** (`ai_artifact_market_price`, read whole): **p = trunc(f32(cost) /
A)** at 53 bits (0x524581; A the f32 `market_artifact_rates` entry, its index the caller's: the own
Marketplaces up to 10 from `ai_artifact_merchants_visit` 0x5259E0 through `ai_buy_stock_artifacts`
0x524400, 5 from `ai_black_market_visit` 0x5243F0); for resources 0 to 5, **trunc(2p / v(r))** with
the trades' values (`resource_value` 0x5ECD10, 0x5245CC), i.e. floor(p / w(r)) with the artifacts'
values; the gold p the first best, untested (the callers test it); a resource chosen when held and
its weighted cost is at most the best (the later on ties). The human's (0x5EDCCF): half up of
f32(f32(cost) / f32(w(r) × A)). The computer pays the same or **one unit less, never more**: 61.0 %
of the grid (costs 50 to 20 000 by 50, counts 1 to 10, seven resources), 52.9 % of the base pack's
97 stock-class costs (3 590 of 6 790 cells; gold 498 of 970). At one Marketplace every gold price
is 5 × cost − 1 (the f32 0.2 lies above 0.2). The quotient lies at least 1.5 × 10^-8 relative off
an integer, or exactly on one (the rates 0.25 and 0.5): not precision-bound. A price of 0 needs p < 125 (cost under 75): none in the base packs
(the least stock-class cost 500; T-48). `ai_artifact_merchants_visit` buys only in a Tower or
Dungeon town (the policy's, CPU-TWN-022). **The Black Market's half** (the same routine, row 5: cost
1 000 costs the computer 2 499 gold, 19 wood or ore, 9 of a rare; the human 2 500, 20, 10) is the
adventure lane's (ADV-MKT-007; E12 decision 27 had listed row 7 the town lane's whole).

### 4.2 The engine today

Every player trades and buys at the human's: `h3_adventure::MarketParams::resource_lot` and
`artifact_price` (ADV-MKT-002, `market.rs`; the lots derived at the build, T58a2), read through
`AdventureState::trade_lot`, `market_offers` and `check_buy` (`state/markets.rs`) at the window's
count; `h3_game`'s `answer_market`, `offers_an_answer` and `pays_a_lot` (`state/market.rs`); the
town's window, count and listing (`town/market.rs`; TWN-MKT-001 to -004). The policy: CPU-TRD-004
(`computer::trades::trades`) at `resource_lot`, CPU-TRD-005's errand (`Build`, `Market`, `Trade`,
`Leave`), CPU-TWN-023 (`computer::visit::price`) at the human's price, the hires
(`computer::shop`, CPU-ANS-006) without trades (`AI-STUB-38`). GAM-DEC-001: a decision's owner
answers it alone, typed by its kind (the hire GAM-DEC-008: `HireAnswer::Buy`, `Close`). Seats:
the server's every human (`h3-server` `whole.rs`); the env's hosted seats `human` false
(`AdventureEnv::with_computers`), its outside seats as their setup says.

### 4.3 VCMI 1.7.5

One offer for every player (`lib/mapObjects/IMarket.cpp`, `IMarket::getOffer`): resources at
min((m + 1) / 20, 0.5) in f64, the given per wanted half up, the wanted per given **ceil**; the
artifact min((m + 3) / 20, 0.6), half up, at least 1. Trades are whole lots
(`server/CGameHandler.cpp`, `tradeResources`). Its AI trades through the same command
(`AI/Nullkiller/Engine/Nullkiller.cpp`, `cb->trade`) and, in a recruitment dialog, merges and buys
what the treasury pays with no trade (`AI/Nullkiller/AIGateway.cpp`, `recruitCreatures`). Silent on
the original computer's lot and price (it models none).

### 4.4 The wiki

Marketplace (https://heroes.thelazy.net/index.php/Marketplace): the table is the human's (a gem
for 175 gold and a wood for 88 at six); nothing on the computer. Artifact Merchants
(https://heroes.thelazy.net/index.php/Artifact_merchants): 5 × B / (1 + (M − 1) × 0.25), its example
(14 286) rounded to nearest; the zero-Marketplace exploit (TWN-QUIRK-17); nothing on the computer.

### 4.5 Agreement, disputes

The lot, the count and the price: E31's readings and this re-read agree; the human's sides agree
with the engine, the wiki and VCMI's half up. VCMI and the wiki are silent on the computer: the
reading stands alone (a batch row). **No dispute.** Trace T-C (E31 T3g, "a payment with trades",
equal) ran at one Marketplace, where both lots agree: it confirms the form, not the lot.

### 4.6 Quirk candidates

- **T-45** the computer's lot (AI-Q47 decided): `fix-optional` (on in `faithful`).
- **T-46** the merchants' price trunc(cost / rate), one unit under the human's in 61 % of costs:
  `fix-optional`, suggested under T-45's flag (design §165).
- **T-47** the f64 loss at n = 75 and 150 (the gain and the surplus' units one short):
  `fix-optional` under the same flag **once batch TWN-9 confirms it** (a float boundary, computed
  from the reading, not yet seen by a second look).
- **T-48** a computer's price of 0 (p under half a resource's value) would give the artifact for
  nothing: `exploit-fix`, by construction (unreachable with the base costs).
- The trades inside a hire are a rule of timing (the human trades only outside a dialog): the
  design's options (§165).

### 4.7 Batch TWN-9

- **TWN-9-4** (T-45, T-47): a computer player (Hard) owning five towns each with a
  Marketplace and no Artifact Merchants, a surplus of wood, ore and gems, gold short for a Refugee
  Camp's creature beside its hero; a human player; the capture harness
  (`clients/capture/README.md`) reads the computer's treasury (player +0x9C) and the camp's count at
  its turn's start and end. Expect wood sold first at 75 gold each: the gain 75 × g, one less for g
  in T-47's set (3 wood: 224); a resource for a resource at 4 for 1 where the human gets 3.
- **TWN-9-5** (T-46): a computer with one Tower town holding the Artifact Merchants and its only
  Marketplace, gold plenty; the stock read at the new game (game +0x1F664); after its visit an
  artifact of cost C bought for 5 × C − 1 gold (the human's 5 × C).

### 4.8 Not read

`ai_trade_balance` 0x42A2B0, `ai_trade_affordable_count` 0x42A580, `ai_buy_marketplaces` 0x42AB40
(E31's readings taken), `ai_army_plan_init_creature` 0x42CF50, the purchase step past 0x42D557, the
Refugee Camp's run before 0x527E64; the x87 control word at run time (batch 2b's observation
stands for it); a map market's computer path (the computer visits none but the Black Market,
E31 §3.5).

## 5. The Castle Gate's jump (E31 row 5)

### 5.1 The reading

The path: the computer's own routine (a computer rule, E31 survey §3.6 row 5), `ai_hero_turn`
0x5261F0 → `ai_hero_search_and_walk` 0x5267B0 → `ai_hero_walk` 0x42FEE0; the plan's side from the
search's run, `pathfinder_castle_gate` 0x56A850. Read whole: `pathfinder_castle_gate` (0x27E
bytes), `town_buy` 0x5BF3C0; read in the parts that decide: `ai_hero_walk` 0x4301A5 to 0x4301C0
(the node's test), 0x4303C3 to 0x4304DB (the gate's branch), 0x430530 to 0x430573 (the end);
`hero_relocate` 0x41D930's calls (with E24 M3 T3b's and E08 T98a's readings of `hero_hide`
0x4D76E0, `hero_show` 0x4D75D0, `hero_relocate_inner` 0x49CF50). The human's gate (`town_castle_gate`
0x5D8480) is `E09-travel-grail.md` §3's, not re-read.

**The plan** (`pathfinder_castle_gate`, from the start on a town's entrance or a town on the path,
modes 3 to 5): the start town owned (its +1 not below 0), **of the hero's team** (0x56A8A2: the
game's team bytes +0x1F879 of the town's owner and of the hero's, equal; an ally's town passes), of
faction 3. The cost is `building_cost` 22 (the pack's 10 000 gold, 5 wood, 5 ore; the gate requires
the Citadel), read against **the hero's owner's** treasury (`hero_owner_record` 0x4E56B0, +0x9C).
In mode 4 a count n = the least, over each resource of a positive cost, of treasury / cost
(integer), at most 2 (0x56A8ED to 0x56A93C); in modes 3 and 5, n = 0. A start town without 22 ever
built (+0x158 against `building_bits`) needs `town_can_buy` 22 (its day mark, the buildable mask,
the Citadel) and n > 0, else no gate is offered from it; n then less 1 and the key lowered by the
cost's value (`ai_resources_value` 0x526C70). Destinations: the **hero's owner's** towns (its list
+0x40, count +0x3E) but the start, of faction 3, without a visitor (+0x10 below 0); one without 22
ever built needs `town_can_buy` 22 and n > 0 (tested, not spent) and lowers its key too; each a
copy of the node marked 0x100 (`pathfinder_castle_gate_mark` 0x56AA7E), relaxed at 0 points
(0x56AA94). So in modes 3 and 5 only towns with the gate at both ends; in mode 4 a missing gate
only when the hero's owner can pay it (twice for two).

**The walk** (a node with flags bit 8, 0x4301B1 → 0x4303C3): the town whose entrance is the hero's
own tile (`town_at_entrance` 0x4BB870 on the hero's +0, +2, +4), when `town_has_building` 0x4305A0
says 22 was never built (flag 1, +0x158), gets `town_buy` 22 (0x430433), **its result dropped**;
the same for the town at the node's tile (0x43049E). Then the hero's points less 100, at least 0
(0x4304A3 to 0x4304C2); `hero_relocate` (the hero, the node's tile, 0, 0, 1, 0) at 0x4304D6:
`hero_hide` clears the old town's visitor, `hero_show` makes the hero the new town's visitor, the
turn record kept for the replay; and the walk returns (0x4304DB → 0x430540). **No learning, no
`town_visit_buildings`, no victory test** at the arrival. The hero's next pick that day (with points
left, `ai_next_hero` §1.2) starts on the entrance and so visits the town first (§1.3 step 1:
`ai_town_visit`, its learning and its step 6's buildings); a hero left at 0 points visits next day.

**The purchase** (`town_buy`, whole): a town without an owner buys nothing; `town_can_buy`; the
cost by id; **the town's owner's** record pays (0x5BF44C: the player at the town's +1, game
+0x20AD0 + 0x168 × owner): a computer owner first `ai_town_buy_hook` 0x526D20
(`ai_pay_with_trades` on that owner's record: Marketplaces bought, its resources traded) and the
day's mark +0x2 tested again; each resource at least the cost's, else nothing; taken;
`town_build_effects` with the mark and the visit (that town's build of the day spent). A human
owner is not asked.

### 5.2 When a purchase can fail

- **One moment.** The search's runs and the walk are one `ai_hero_search_and_walk` call; between a
  run and a gate node nothing spends the treasury or builds: a step ending on an object visits it
  and ends the walk (`ai_hero_step` 0x42FC50), a boat bought mid-walk leaves the path at sea (a
  landing is a leaf of the pathfinder, `pathfinder_run`), the casts spend mana, a Door ends the
  walk, and the walk's replan at a waypoint runs mode 5 (n = 0: no purchase). A gate after a town
  on the path (`pathfinder_pass_through`'s case 98, 0x56AF17) is never reached in that walk: the
  step onto the town visits it and ends the walk (`ai_town_visit` may spend and set the day mark),
  and the next run starts on its entrance with the treasury as it is then.
- **Between own towns: never.** The walk's test (ever built) is the plan's; `town_buy`'s tests are
  `town_can_buy`'s (made by the plan) and the owner's treasury, the plan's record, which n covers
  (2 for two missing gates); a computer owner's trades have nothing to do (CPU-TWN-010's reading).
  The jump with its purchases is the human's two builds and the gate, at the same price, test and
  day's build (TWN-BLD-004).
- **At an ally's Inferno: yes** (§5.5 #59 answered). The plan reads the hero's owner's treasury and
  the ally town's `town_can_buy`; the walk's `town_buy` charges the town's owner. So the ally pays
  and builds (its day's build spent; a computer ally trades its own resources first, the day's
  mark tested again after the trades, which may buy Marketplaces (the hook's map summary; where
  they are built not read); a human ally's treasury is taken with no question); an ally short of the cost builds nothing and the hero
  **still jumps, from a town without the gate**, for 100 points, to its owner's own Inferno, whose
  missing gate its owner pays (n covered it). A jump **to** a town without the gate never happens
  (the destination is the hero's owner's own).
- **What it needs:** teams (E10), an ally's Inferno with the Citadel and no gate, not built in
  today, a computer hero standing on its entrance (a visit of an ally's town, E31 §3.3) planning in
  mode 4, its owner holding the cost once (twice when its own destination lacks the gate), and
  another own Inferno without a visitor. Rare; not met on the shipped maps' census (no count made).

### 5.3 The engine today

- **The human's gate for every player:** TWN-CGT-001 (`h3-game/src/town/gate.rs` `gate`, `sends`,
  `leads_to`; `town/travel.rs` `gate_arrival`; `h3-adventure/src/town/gate.rs`
  `AdventureState::castle_gate`): a standing `castle_gate` at the source (`NoGate`), the target the
  actor's own with the role ever built and no hero on its entrance (`Target`), free, then the
  guild's learning, the buildings' visit for the visitor alone and the learning again (design
  §145); `TWN-QUIRK-29` (`quirk.town.castle_gate_any_visitor`). `TownCommand::Build` refuses an
  ally's town (`NotOwner`; one build a day, TWN-BLD-004).
- **The computer:** the search marks no gate node (`h3_adventure::search` `Search::begin`,
  `search/through.rs` `pass_through`) and the walk never meets one (`h3-game/src/computer/walk.rs`
  `Walk::node`): `AI-STUB-22` (epic E09; the gate exists since T79, the stub is still open). §5.5
  #58 (the plan's 0 points, the walk's 100): nothing built (AI-Q57).

### 5.4 VCMI 1.7.5

`server/CGameHandler.cpp` `teleportHero` (lines 1120-1144): the hero's visited town and the target
both with the gate, of one owner and one faction, a `TELEPORTATION` move (no points;
`moveHero` 1066-1084) and the target's town visited at once. `lib/pathfinder/CPathfinder.cpp`
`getCastleGates`, `getTeleportExits` (255-308): the owner's towns with the gate and no visitor,
from a town not an enemy's, only with `PathfinderOptions::useCastleGate`, false by default
(`PathfinderOptions.cpp:33`) and set by no AI (no reference under `AI/`). VCMI: no purchase, no
points, no computer use: silent on row 5.

### 5.5 The wiki

[Inferno](https://heroes.thelazy.net/index.php/Inferno) (retrieved 2026-12-10, a stored copy of
2026-12-06): the gate teleports a visiting hero "to any allied Inferno town where another Castle
Gate is built" (the cost 10 000 gold, 5 wood, 5 ore by its table's order). The Castle Gate page
(compared at E09 T73, `E09-travel-grail.md` §11.2: free; from an allied Inferno to the player's
own) and the Difficulty level and AI Behavior pages (E31 §5.3) say nothing of the computer's jump.

### 5.6 The agreement

The human's gate: the reading, VCMI and the wiki agree (both gates, free). The computer's jump (its
purchases, 100 points, no visit at the arrival, the ally's case): the reading alone, VCMI and the
wiki silent; an experiment row (§5.9) before a flag rests on it.

### 5.7 Disputes

None.

### 5.8 Quirk candidates

- **T-49** (0x430433, 0x43049E with 0x56A8A2 and 0x5BF44C): at an ally's Inferno without the gate
  the computer's walk builds it from the ally's treasury (the ally's day's build spent, a computer
  ally trading for it, a human ally not asked) and, the ally short, jumps from the gateless town.
  Suggested **exploit-fix** (another player's treasury and town changed by the computer's walk; the
  gate's service without the gate). Needs no confirmation (never built).
- **T-50** (0x4304A3 to 0x4304C2, 0x4304D6): the computer's jump costs 100 points (at least 0)
  and makes no learning and no buildings' visit at the arrival (the hero's next pick on the
  entrance does them), where the human's gate is free and visits at once. An asymmetry, not a bug;
  suggested **fix-optional** with a flag if copied (design §166).
- Not candidates: a failure between own towns, and a jump to a town without the gate (unreachable,
  §5.2).

### 5.9 Batch TWN-9

**TWN-9-6** (for T-50, if design §166 (b) is chosen): a map with two Inferno towns of a
computer player (A with the Citadel and the gate, B with the Citadel only), its treasury 20 000
gold, 10 wood, 10 ore; its one hero on A's entrance with full points, Normal, no other target worth
more in reach. After its turn (a save, or the kingdom overview): the hero on B's entrance; B's gate
built, 10 000 gold, 5 wood, 5 ore spent; the hero's points 100 below its maximum less any walk;
B's Stables or Order of Fire not visited until its next turn.

### 5.10 Not read

`pathfinder_build_path` 0x56A0D0 (§5.2's conclusion does not rest on it: every run that feeds the
walk is made in the same call, before any purchase); `ai_pay_with_trades` 0x42A470 beyond its
map summary and CPU-TWN-010; `pathfinder_pass_through`'s case 98 beyond 0x56AF17;
`ai_hero_search_and_walk`'s code beyond §1.4; `hero_relocate`'s drawing.

## 6. The artifact exchange in an own town (AI-Q50)

### 6.1 The reading

The path: the computer's own routine, `ai_town_visit` 0x5253D0 (from `town_visit` at a step's
visit, 0x4AB0CE and 0x4AB250, and from `ai_hero_turn` 0x526262 at each pick of a hero standing on
a town's entrance, §1.3 step 1). Read: 0x525440 to 0x525495 (the garrison hero, the owner test),
0x525540 to 0x52555C and 0x5256A0 to 0x5256C0 (step 4's tests), 0x5258A0 to 0x525990 (the
merchants, the exchange, the machines, step 6); `ai_heroes_artifact_exchange` 0x433FE0 whole
(0xF5 bytes). From their map entries (read whole at E31 T1a3c, T3f, T4b; not re-read):
`ai_artifact_offer` 0x433E20, `ai_hero_shed_artifacts` 0x433BB0, `hero_remove_artifact` 0x4E2BD0,
`hero_equip_artifact` 0x4E2A00, `hero_can_replace_artifact` 0x4E2840.

**The conditions**, in the visit's order:
1. **The garrison hero G** is read once, at the visit's start, before any step: the town's +0xC
   (−1 none), the hero record at game +0x21620 (0x52544C to 0x525477).
2. **An own town:** the visitor H's owner (+0x22) the town's (+1) (0x52554E; again 0x5256A8): an
   ally's town never. G is then the same player's (a town's garrison hero is its owner's).
3. **Points left:** H's +0x4D above 0 (0x525543), tested once before the upgrades; step 2's
   victory hold (`ai_victory_town_hold` 0x525200) may set them to 0 first, and then no step 4.
4. **Above Easy:** the game's difficulty byte +0x1F6D8 not 0 (0x5258D1 to 0x5258DF); the same test
   gates the war machines.
5. **G present** (0x5258E4).

**The moment:** step 4, after the upgrades, the visiting building and the Artifact Merchants
(0x5258CC), before the war machines (0x52590C), the University (step 5) and step 6 (the hero's
stop, `town_visit_buildings` for G then H). The recruits, the guild (step 2) and the book (step 3)
come before. It runs at every visit that meets the tests: each step onto the town and each pick of
a hero standing there with points.

**Both directions:** H gives to G (0x5258EC: ecx H, edx G), then G gives to H (0x5258F5). Each
call: both heroes shed first (the giver, then the receiver: a worn artifact of positions 0 to 16
into the backpack when the hero's value is higher without it); then each of the giver's worn
positions 0 to 16 in order: taken off (`hero_remove_artifact`, a combination whole with its locks),
offered to the receiver with the giver's loss as the bar; refused, it goes back to the giver's
first position that places it (`hero_equip_artifact` with −1, 0x434068); then the giver's backpack
from its last place down (`hero_backpack_last` 0x4DBD90), each offered with no giver and a bar of
0, out of the backpack when taken (`hero_remove_backpack_artifact` 0x4E2D50).

**What moves:** the receiver takes an offer only into a position 0 to 16 that
`hero_can_replace_artifact` admits (its slot, the locks), the largest gain above the bar, the
displaced artifact to the giver's emptied position when the giver gains wearing it, else into the
receiver's backpack; no offer with the receiver's backpack full (64). So:
- worn to worn, and backpack to worn; never backpack to backpack;
- the book (position 17) never; SoD's fifth misc (18) never as read (§5.5 #30, built behind
  `AI-QUIRK-1`: its fixed side walks 18 too);
- the Grail never (no position takes it: offered from the backpack, refused);
- the war machines (13 to 15) between machine positions; the Catapult (16) taken off and offered,
  but the receiver's own Catapult makes the gain nothing, so it goes back: in effect never;
- a combination whole where the receiver's locks fit; a part as any artifact.

**How often:** a computer hero ending its turn on its own town goes into an empty garrison or
swaps with a weaker garrison hero (§1.3 step 7), so a computer town often holds a garrison hero,
and the next visitor above Easy exchanges with it.

**The human's screen instead:** `town_garrison_click` 0x5D4C10 modes 7 (the visitor in), 8 (the
garrison hero out) and 9 (the two swapped), each for a human current player (TWN-ROW-002 to -004):
nothing moves an artifact between the two (the RoE manual, p. 54, E31 §5.3). A human moves one by
a meeting on the map (GAM-DEC-003) after taking a hero out, with steps.

### 6.2 The engine today

`Manage::Artifact` (`h3-game/src/state/manage.rs` `manage_checked`): between two heroes only in a
meeting (`ManageError::NotTogether` outside); `GameState::admits_army` and `town_bars` admit a
town's two bars for the armies alone (TWN-ROW-001); `legal.rs` `legal_management` lists another
hero's places only for a meeting's (its `town_partner` gives the town's other bar for the army
moves). The moves are HER-ART-005's (the book and the Catapult never, the war machines between
machine positions, the Grail between backpacks). The policy: `h3-game/src/computer/visit.rs`
`machines` (`AI-STUB-36`); the meeting's exchange ported both ways (`computer/equip.rs`
`exchanged`, CPU-ART-014), its steps checked against `legal_management` (`computer/errand.rs`
`accepted`). The env: no entry moves an artifact between heroes, a meeting's included (`h3-sim`
`adventure/action.rs`'s table).

### 6.3 VCMI 1.7.5

`server/CGameHandler.cpp` `isAllowedExchange` (3477-3543): a town with its visiting or garrison
hero, and two heroes whose visited town is the same, exchange stacks and artifacts (its callers at
1804, 1981, 2649, 2717) for every player; `client/windows/CCastleInterface.cpp` (502-506, 583,
1703) opens the hero exchange window between a town's two heroes. Its AI:
`AI/Nullkiller/AIGateway.cpp` `performObjectInteraction` (903-925) at an own town moves creatures
and buys a book; `pickBestArtifacts` runs at a meeting (`heroExchangeStarted`, 294) and for one
hero (`Engine/Nullkiller.cpp:566`), never between a town's two heroes. VCMI: the exchange for
everyone (its engine's choice, not the original's screen); silent on the original computer's.

### 6.4 The wiki

[Keybinds](https://heroes.thelazy.net/index.php/Keybinds) (a stored copy of 2026-12-09): the town
screen's keys switch the heroes and the garrisons; the artifact keys are the hero trade screen's
(the meeting). The HD Mod's pages
([extended functionality](https://www.sites.google.com/site/heroes3hd/eng/ui-and-game-settings-extended-functionality),
[QoL](https://heroes3wog.net/homm-3-hd-extended-ui-and-quality-of-life-improvements-qol)) give the
town screen army keys (F10, Ctrl + Alt + click a stack) and artifact keys only in the meeting
screen: an HD artifact exchange in the town screen (the ai lane's note) is not confirmed there;
VCMI's is. The Difficulty level and AI Behavior pages (E31 §5.3) are silent on the computer's.

### 6.5 The agreement

The human's screen moves no artifact between its two heroes: the reading, the manual and the
wiki's keys agree; VCMI differs by its own design. The computer's exchange: the reading alone (the
meeting's same function ported at E31 T4b); an experiment row (§6.8).

### 6.6 Disputes

None (VCMI's exchange for everyone describes its engine, not the original).

### 6.7 Quirk candidates

**T-51** (0x5258D1 to 0x5258F5): the computer's two heroes in its own town exchange artifacts
above Easy with no meeting and no points spent, which the human's screen cannot. An asymmetry;
suggested **fix-optional** with a flag if copied (design §167, AI-Q50's three choices).

### 6.8 Batch TWN-9

**TWN-9-7** (for T-51): a computer player at Normal, an own town with a garrison hero carrying
a Centaur's Axe in its backpack, its visitor (with points, an empty right hand) arriving or
starting its turn on the entrance; after the computer's turn (a save): the Axe worn by the visitor.
The same at Easy: still in the garrison hero's backpack.

### 6.9 Not read

`ai_artifact_offer`, `ai_hero_shed_artifacts` and the value (`ai_hero_equipped_value` 0x433C60)
again (their E31 readings used); `town_visit`'s calls 0x4AB0CE, 0x4AB250 beyond the map's summary;
`ai_town_visit_recruit` 0x42BA60 beyond its summary (armies only, no hero moved: G stays G);
the HD Mod's code.

## 7. The client's town facts and the small reads (MCL-Q300, -Q303, -Q304, -Q308; AI-STUB-40; GAM-1-4)

Mostly our own code's ground (the map client's readings recorded in `E24-design-m7.md` and
`docs/exe/map.toml`, not repeated). Read now in the executable: the callers of `town_screen_load`
0x5C6870 and `town_visit_buildings` 0x5BD8E0, the three switch sites of `town_screen_proc`
(0x5D4319, 0x5D4996, 0x5D4A45, each ±20 instructions) and the value products of `garrison_merge`
0x44B820 (0x44B861, 0x44B8A5). The rest is cited from its entries. The human's paths only; no
computer rule here but §7.5's read.

**Across §7** (disputes, quirk candidates, batch TWN-9, not read):

- **Disputes:** none.
- **T-52 (suggested `fixed`, no flag): the siege merge's values wrap.** `garrison_merge` values a
  stack in 32 bits (0x44B861, 0x44B8A5); a stack valued 2³¹ or more wraps negative and is merged as
  the least valuable (kept out, or swapped out). The engine's TWN-SIE-002 merge (i128) never wraps.
  Unreachable on the shipped maps; a crafted garrison or a very long game only. As TWN-QUIRK-8 and
  -26's calls (the wraps fixed). The computer's own port wraps (CPU-TWN-024, its plan's value), which
  is the ai lane's.
- **Batch TWN-9:** none (no reading at risk; the merge's wrap is read code, the hire's close
  recorded).
- **Not read:** the readers of 20 in the every-built set (§7.1); `town_heroes_learn_spells`'s
  argument 0 beyond the bars' entry (which heroes it teaches: the map's "any visitor's owner" taken
  as the town's two heroes, as TWN-GLD-005); the Portal's close (one creature: the same either way).

### 7.1 The ship on the boat spot (MCL-Q300)

- **The reading** (`town_ship_update` 0x5BF210, read whole at E09 T12a and T52, not re-read): with
  the Shipyard (6) standing and a boat or a hero (class 8 or 34) on the spot (+0x8, +0x9) it builds
  20, else takes 20 out. Its only caller is `town_screen_load` (0x5C68BB, first thing), whose
  callers (listed now) are `town_screen_init` 0x5C657C (the opening), `town_screen_proc` 0x5D4319,
  0x5D4996, 0x5D4A45 (the switch, §7.3) and `town_castle_gate` 0x5D8643 (the gate's arrival); the
  boat's purchase writes 20 too (`town_screen_proc` 0x5D37AE). So the original computes the ship at
  each load of the screen and leaves it stale between (T-27, harmless, UI).
- **The engine today:** the view tells the spot (`TownBuildingsView::water`, protocol v122,
  MCL-Q305), not what stands there; 20 is never stored (T-27, decision 207). The predicate exists:
  `AdventureState::free_town_boat_spot` (`h3-adventure/src/town/boat.rs`, TWN-SHY-001) is none
  while an empty boat lies on the spot (`is_empty_boat`, the boats' bit grid) or any hero stands
  on it (a scan of `heroes()`), the same test as the original's class 8 or 34 (a hero aboard, by
  Water Walk or flying alike).
- **What a told flag costs.** The occupancy changes at a step onto or off the spot (the walk), a
  boarding and a landing (`state/boats.rs` `board`, `land`), a boat launched (`launch`: a map or
  town Shipyard, Summon Boat), a boat gone (`remove_boat`: ADV-SEA-006, Scuttle Boat ADV-SPL-004),
  an arrival by Town Portal, Dimension Door or a teleporter, a hero lost at sea. A `TownChanged`
  told at each of those sites is the adventure lane's code at a dozen places, on the move's path
  (MCL-Q305's reason to stop). Two cheaper derivations: (i) a snapshot before and after each
  command in `h3_game::command::told`, as `Visits` (E10 T3c2) does: the towns whose spot is taken,
  compared, the changed ones' views told; gated by `S::RECORDS`, so the env, the benches and every
  `NoopSink` pay nothing and the move code is untouched; per recorded command a scan of the
  spotted towns (a bit read and a heroes scan each); (ii) no event at all: computed when the
  client asks, at the screen's load (the original's own timing).
- **VCMI 1.7.5:** `client/windows/CCastleInterface.cpp` `CCastleBuildings::recreate` adds the SHIP
  building to the drawn set when the Shipyard is built and the first visitable object at
  `bestLocation()` is a boat or a hero, at the screen's construction and its rebuilds (after a build,
  after a boat's purchase); the server's `IBoatGenerator::shipyardStatus`
  (`lib/mapObjects/IObjectInterface.cpp`, `BOAT_ALREADY_BUILT` for a boat or a hero) is the same
  test. A client-side derivation at the screen's (re)build: the original's timing.
- **The wiki:** the Shipyard page (https://heroes.thelazy.net/index.php/Shipyard): a shipyard
  cannot produce a boat while its tile holds one; silent on the screen's ship.
- **Agreement:** the original, VCMI and the engine's predicate agree (a boat or any hero on the
  spot, with the Shipyard standing); the original and VCMI compute it at the screen's load. No
  dispute, no new quirk (T-27 stands; at a load the stale and the live ship are the same).
- **Not read:** whether anything but the screen reads 20 once `town_build_effects` copies it into
  the every-built set (+0x158; T-27's note).

### 7.2 The growth's map parts (MCL-Q303)

- **The reading** (recorded, not re-read): the cells show `town_dwelling_growth` 0x5BFB60; the
  growth box (`town_creature_panel` 0x5C5B40, 0x5C5C45 to 0x5C6041, `E24-design-m7.md` §7.17) lists
  GENRLTXT 590, then 591 and each part: the castle's, **for an owned town** the Statue's
  (`town_statue_growth` 0x5BF810: (g + castle's) ÷ 2) and the level's Legion piece
  (`town_legion_growth` 0x5BF900), the horde's, the owner's dwellings (+0x118, GENRLTXT 592), the
  Grail's rest; computed at each `RefreshScreen` (0x5D5410). The Statue is the owner's heroes'
  (`player_hero_wears_artifact` 0x4BACB0), the Legion the town's two heroes', +0x118 the owner's
  flagged dwellings (`town_dwelling_count_add` 0x5BFE50).
- **The engine today:** `h3_towns::GrowthInputs` (`owned`, `share_bp`, `legion` by level,
  `dwellings` by index; `h3-towns/src/growth.rs`) computed by `h3_game`'s `town::growth::inputs`
  (each owner once, `Owner::of`), public as `GameState::growth_inputs` since E31 T2d; read by the
  week (`grow_week`) and the computer; in no view. The client passes `NEUTRAL` with `owned`
  (`clients/crates/h3-map-view/src/town/played.rs`, `fort.rs` `growths`: `stub: MCL-Q303`), so a
  town's growth is short by any of the three.
- **What moves the parts:** the share, any of the owner's heroes on the map or in a garrison
  gaining or losing a Statue of Legion (an equip, a meeting's exchange, a pick-up, a reward, a
  purchase, a combination assembled or split, a battle's spoils, a hero lost, dismissed or hired);
  the Legion, the town's visitor or garrison hero changing (a step onto or off the entrance, the
  rows, Town Portal, the Castle Gate, a tavern hire, a loss) or their artifacts (the town's own
  Artifact Merchants among them); the dwellings, a dwelling flagged or lost by the owner. A tell
  per site is the adventure lane's code at more places than §7.1's.
- **What a view field costs:** `TownBuildingsView` travels by value in `GameEvent::TownChanged`
  (the event is `Copy`); `GrowthInputs` adds about 46 bytes to it, and to every `GameEvent` of a
  recording sink if `TownChanged` is the largest variant (likely; not measured); `Seer::view` would
  compute the inputs per viewer and town (`Owner::of` cached per player), and the told snapshot
  would compute `inputs` twice a recorded command.
- **VCMI 1.7.5:** `CGTownInstance::getGrowthInfo` (`lib/mapObjects/CGTownInstance.cpp`), computed
  by the client from the state it holds; the parts as the original's (`E09-growth.md` §11).
- **The wiki:** the dwelling page (https://heroes.thelazy.net/index.php/Dwelling): a flagged
  dwelling gives +1 growth to the associated dwellings of each of the player's towns; the Statue and
  the pieces as `E09-growth.md` §11 (`artraits.txt`).
- **Agreement:** the parts are `E09-growth.md` §1's; nothing new. No dispute.

### 7.3 A switch learns without a visit (MCL-Q304)

- **The reading** (E24 M7 T3a's, its sites read again now): the three `town_screen_load` calls of
  `town_screen_proc` each set the screen's town (+0x38) from the game's towns (+0x21614) by index ×
  0x168, then `town_screen_pieces` 0x5C33F0, `town_screen_load` with 1, `town_screen_hover`: at
  0x5D4319 the list slot's press (E24 M7 T1a2's case), at 0x5D4996 the next town
  (`town_screen_list_place` + 1, the list scrolled), at 0x5D4A45 the previous (− 1). No
  `town_visit_buildings`: its callers (listed now) are `ai_town_visit`, `town_build_effects`,
  `town_screen_init` (0x5C65ED, 0x5C661A), `town_tavern_click` and `town_castle_gate`. The load
  builds the bars (`town_screen_bars` 0x5C6E10 from 0x5C6D01), which with a visitor and building 0
  ever built call `town_heroes_learn_spells` (0x5C7007), any visitor's owner; and it runs §7.1's
  ship first. So a switch teaches (with a visitor) and shows the ship; no Vortex, no Stables, no
  building visited once.
- **The engine today:** `TownCommand::Open { town }` (design §90; `town::guild::open` →
  `town::buildings::visit`: `by_both`, the Vortex, the Stables, the building visited once, then
  `guild::learn`), listed only where it changes something (`town::offer::legal_builds` through
  `guild::offers`, `h3_towns::opening_gives`). The bars' learning alone already exists: a rows'
  move teaches while a visitor stands (`town::rows::heroes`, TWN-GLD-005). The client sends
  nothing at a switch (MCL-Q304 (a), built).
- **When it matters:** a switch's learning finds a pupil only after a gain in the town with no
  trigger since (a Wisdom from a siege's level-up: the siege's end teaches before the levels,
  TWN-GLD-005); the next opening teaches it anyway, with the Vortex and the Stables the switch does
  not give.
- **VCMI 1.7.5:** no switch command; it teaches at the gain itself (`CGameHandler::changeSecSkill`
  → `giveSpells` with the visited town, `server/CGameHandler.cpp`), at a visit and at a guild's
  build: TD-27's known difference (decision 170: the original's triggers). **The wiki:** silent.
- No dispute, no quirk (TD-27's rule with one more trigger).

### 7.4 A town's hire closes after a purchase (MCL-Q308)

- **The reading:** `recruit_dialog_init_town` 0x551560 (read whole, E09 T21) sets +0x48 98;
  `recruit_dialog_proc` 0x550940's purchase (read whole at E24 M6 T2b, 0x550AF2 to 0x550E1B) closes
  after a purchase **with one creature or a town's dialog** (+0x48 98), several stay open
  otherwise; `recruit_dialog_init` 0x551350 (a map dwelling, a camp, the Portal through
  `town_portal_hire` 0x5D2950) sets −1. So every hire of a town's building (the screen's clicks
  0x5D3539, 0x5D3E46, 0x5D3F02; the fort's list 0x5DCED1) closes after its first purchase; the
  Portal's, one creature, too. Recorded at E24 M7 T5b (`town-hire`, `fort-hire`).
- **A correction:** `E09-growth.md` §8's "the dialog stays open for more while it offers two
  creatures" (E09 T21, the purchase not read then) is superseded by the purchase's reading and the
  recordings; TWN-REC-001 and GAM-DEC-008 carry it.
- **The engine today:** `GameState::hire` (`h3-game/src/state/hire.rs`, the adventure lane's)
  closes when `hire_stock` holds one creature; a town's purchase is `town::recruit::buy`'s; the test
  `town/tests/recruit.rs` asserts the two-creature dialog stays open. Senders of a `Close` after a
  town's purchase: the computer (`computer/armies/run.rs`, `Step::Close` after `Step::Buy` when the
  source sells two), the map client's replay (`town_frames::windows`, *provisional*) and play
  (`recruit_play::Recruit`), and the one golden with a town recruitment,
  `fixtures/replays/adventure/builds-rows-s1.toml` (`town recruit 1 31`, two buys, `answer hire
  close`).
- **VCMI 1.7.5:** `client/windows/GUIClasses.cpp` `CRecruitmentWindow::buy` closes after a purchase
  when `level >= 0`, a town's window (`CCastleInterface.cpp`'s two calls with the level); a map
  dwelling's opened with −1 stays. Agrees. **The wiki:** silent (the dwelling page).
- **No gameplay effect:** a town's recruitment opens free in the turn (TWN-REC-001), so every
  sequence of purchases stays reachable; only the decision's shape. Not a quirk.

### 7.5 The siege's merged visitor army, read (AI-STUB-40)

- **The reading:** `garrison_merge` 0x44B820 (read whole, E09 T1b1; again at E31 T5b), called by
  `town_visit` (0x4AB2DB, before the siege's battle) and `ai_victory_town_hold` (0x5253B6). Its
  values are 32-bit signed products (`imul` at 0x44B861 and 0x44B8A5, seen now) and its room any
  slot of the creature or an empty one, no stack's most. The computer's split
  (`ai_battle_army_split` 0x42DB20, CPU-ANS-012) reads the defender as `adventure_battle` stores it:
  merged.
- **The engine today:** `h3_adventure::town::merge` (`pub(crate)`, `h3-adventure/src/town.rs`;
  TWN-SIE-002) with i128 values and ADV-ARM-007's room (a stack's most), written by the public
  `AdventureState::merge_garrison` (both armies, the changed slots), which `h3_game`'s
  `town::siege::merge` calls for a siege the visitor defends on the map (beside a garrison hero no
  siege, no merge). The computer's `computer/battle.rs::defending` reads the visitor's army as it
  stands (`stub: AI-STUB-40`); the ai lane's own port `computer::armies::Army::merge` (32-bit
  wrapping, CPU-TWN-024) serves the victory hold.
- **The two merges differ** only past bounds: the values (the engine's i128, the original's 32 bits:
  a stack of AI value × count ≥ 2³¹, e.g. 27 238 Azure Dragons at 78 845, wraps negative, so in the
  original it never joins and is lost with the town, or is swapped out as the weakest; T-52) and
  the room (the engine's stack's most, 1 000 000 in the base pack, TWN-QUIRK-26's note). The
  computer's split must read what the engine's battle will hold: the engine's merge, not the port.
- **VCMI 1.7.5:** `CGTownInstance::mergeGarrisonOnSiege` (`lib/mapObjects/CGTownInstance.cpp`), its
  own merge (refuted, `E09-towns.md` §15). **The wiki:** silent.

### 7.6 GAM-1-4 on TWN-VEW-004 (and the Town Portal row)

- **The rows** (`experiments/results/E10-batch-GAM-1c.md` and `-run2.md`, stamp ca748e9e, the capture
  harness, 2026-12-01; spec `experiments/specs/E10-batch-GAM-1c.toml`): Red's GAM-1-4 steps onto
  the entrance (12, 14) of BT, Blue's (an ally's) Castle with Mage Guild 1: *town screen: yes*;
  built 0, 10, 23 in both runs; the hall's Build *greyed (state 0x26)*; spells Town Portal before,
  five level-1 spells more after (run 1 Summon Boat, Magic Arrow, Dispel, Stone Skin, Haste; run 2
  Magic Arrow, Shield, Dispel, Cure, Haste: the guild's draw differs, its two required spells in
  both). Town Portal at Expert from (26, 17): the list with one entry (Red holds no town: BT),
  TOWNNAME 9 in run 1, 8 in run 2 (the unnamed town's name drawn per game: MCL-Q67's ground).
- **TWN-VEW-004 now** (`docs/rules/catalog/town.toml`, `implemented`): the day's mark to every
  viewer; the buildings, counts, Portal, guild, Pond and spot to the owner and, since E10 T3c2, to an
  ally's visitor's player while it visits (`Seer::view`, `Visits`); sources original-data (E24 M3
  T4a, E09 T1b2a) and two designs; **no observation**.
- **What the row matches:** an ally's visitor's player sees the town's screen at the step
  (TWN-VEW-004's ally part); Build greyed (TWN-BLD-001, verified by TWN-2-2: a second row); the
  guild's spells learned by an ally's visitor at the visit's end (TWN-GLD-005: "no owner tested",
  a step entering a town of the team; verified: a second row); Town Portal's list the team's town
  (TWN-TPT-002, verified by TWN-8-3: a second row). Not covered: the day's mark, the counts, the
  Portal, the guild's view, the spot, the view's end at the hero's leaving.
- **VCMI 1.7.5:** `CGTownInstance::onHeroVisit` (an ally's hero `heroVisitCastle`),
  `CPlayerInterface::heroVisitsTown` (the window for the hero's own player), `CGameHandler::giveSpells`:
  agrees. **The wiki:** nothing on teams (the spec's note).

## 8. E18's town tree: the ground (CT-1, CT-66 to CT-85)

**What was read.** Our own code at `master` 6d110dd (2026-12-10), not the executable: the E18
survey's rows (`E18-extensions.md` §2 "shared" and "town", §3, O2, O3, L2 to L4; its line numbers
date from 360fe56, 2026-12-01), ADR-0031 points 7 and 8, the town lane's inbox note of 2026-12-01
(E18 T6). Then `grep -rn` over `crates/`, `packs/`, `clients/` and `python/` for
`MAX_CREATURE_LEVELS`, `CREATURE_INDEXES`, `TOWN_GROWTH_LEVELS`, `upgraded`, `Dwelling {`,
`Horde {`, `index_creature`, `level_of`, `.creatures.get`, `; 7]`, `; 14]`, `0..7`, `0..14`,
`FACTIONS`, "seven", "fourteen", and the matched slices read. Whole: `h3-towns`' `growth.rs`,
`recruit.rs` (to the purchase), `upgrade.rs` (to the price), `week.rs`' week kinds and
`each_growing`, `garrison.rs`' `garrison_week`, the record's and the store's hash; the import's
`town.rs` faction, garrison and event readers. No VCMI or wiki comparison: the counts are E34's and
E35's surveys' (`E34-hota.md` §6, `E35-wog.md` §5.1), cited by E18's §1; nothing here is a rule
of the original.

### 8.1 The rows at today's `master`

| Id | Where now | What (unchanged unless said) | Class |
|---|---|---|---|
| CT-1 | `h3-content/src/effect.rs:760`, `:1258-1259`; users `h3-heroes/src/day.rs:136-150` (`[u16; TOWN_GROWTH_LEVELS]`), tests `h3-pack/src/tests.rs:583-585`, `h3-heroes/src/tests/day.rs:342-361` (`[0; 7]` literals) | `TOWN_GROWTH_LEVELS = 7`, a `town_growth` level `1..=7`, the message a literal | hard |
| CT-66 | `h3-towns/src/ruleset.rs:31`; `ruleset/compile.rs:662-663` | `MAX_CREATURE_LEVELS = 7`; "one to seven creature levels" | hard |
| CT-67 | `h3-towns/src/record.rs:18-21`, `:53`, `:72`, `:123-132`, `:167-177` | `CREATURE_INDEXES = 14`, `available: [u16; 14]`, index `level − 1 (+ 7)` | hard |
| CT-68 | `h3-towns/src/growth.rs:69-75` (`index_bit`), `:77-84` (`ever_dwellings`), `:86-121` (`TownGrowth`, `dwellings`/`hordes: u16`) | a level past 7 packs to bit 0's value 0: never grows | hard, silent |
| CT-69 | `ruleset/compile.rs:662-694` (a level its position, the base's core level equal to it), `:1069-1078` (a dwelling unique by `(level, upgraded)`, levels 1 and 2 required), `:1080-1085` (hordes) | as the survey | hard |
| CT-70 | `h3-towns/src/ruleset.rs:477-494` (`Dwelling`, `Horde`), roles `:325`, `:329` (`week_of: Option<u8>`, a level), `:332`; `h3-pack-towns/src/lib.rs:152-155` (format doc), `:453-457` (DTO `(u8, bool)`), `:626-631`; packs: `base/towns.toml` 112 dwellings, 20 hordes, 1 `week_of`; `ab` 14, 2, 0; `synthetic` 2, 1, 1 | `{ level, upgraded: bool }`; the TOML `[n, bool]`; **`base` and `ab` are written by `h3-harvest`** (`towns.rs:1176-1197`, booleans) | hard |
| CT-71 | `ruleset.rs:237-238`, `:258-265` (`CreatureLevelDef`), `:780-787` (`CreatureLevel`); `h3-pack-towns/src/lib.rs:227-243`, `:674-690` | `upgrade: Option`; the TOML's per-level list (`[["pikeman", "halberdier"], …]`, already a list) limited to two | hard |
| CT-72 | `growth.rs:128-131` (no base growth beside its upgraded dwelling), `:195-224` (`first_creatures`), `:226-256` (`event_creatures`); `recruit.rs:56-60` (`index_of`), `:132-139` (`moved`), `:163-172` (stock: the upgrade then the base); `garrison.rs:140-152`, `:174-179`; `h3-game/src/town/growth.rs:135-141` | binary base ↔ upgrade by `index ± 7` | hard |
| CT-73 | `h3-towns/src/store.rs:331`; `hash_event` `:394-396` (the event's 7 counts) | the 14 counts, no length | hard |
| CT-74 | `h3-map/src/import/town.rs:337` (`creatures: event.creatures`); the setup's `h3-towns/src/setup.rs:153-154`, the static's `record.rs:257-258` | the format's `[u16; 7]` into `[u16; MAX_CREATURE_LEVELS]` | hard (build) |
| CT-75 | `ruleset.rs:530-541` (`TownPatch`: moat, siege obstacles, silo, tavern); `ruleset/compile.rs:270` (`DuplicateTown`) | as the survey | hard |
| CT-76 | `h3-map/src/import/town.rs:22-34` (`FACTIONS`), `:116-122` (allowed bits past 8 dropped), `:196-200` (subclass past 8: `ImportError::Subclass`) | SoD's 9 codes | hard, silent (for a HotA format only) |
| CT-77 | `import/town.rs:110-115` (`1 << (FACTIONS.len() − 1)`) | Conflux by the table's length, not by `CONFLUX` (`:40`) | hard, silent (same) |
| CT-78 | `import/town.rs:42-48`, `:436-441` | `CONFLUX_HEROES = 128..144`, 156 codes | hard, silent (same) |
| CT-79 | `growth.rs:30`, `:33`, `:41-42` (`GrowthInputs`); `record.rs:258`; `setup.rs:154`; `h3-game/src/town/events.rs:101`, `growth.rs:123`, `:135`, `view.rs:94` | arrays by the two consts | soft |
| CT-80 | `import/town.rs:52`, `:246` | `TOWN_SPELLS = 70` | soft (format) |
| CT-81 | `ruleset/compile.rs:647-650` | the garrison week's weights `< 7` | soft |
| CT-82 | `ruleset.rs:35`; `setup.rs:28-60` (`SlotSet`, `MASK`) | `BUILDING_SLOTS = 41` | soft (format) |
| CT-83 | `h3-map/src/writer/town.rs:27-44` (`random_stack`, 7 levels), `:63-72` (event `creatures: [u16; 7]`), `:445` | the writer's own types, SoD's format | port |
| CT-84 | `ruleset.rs:309-408` (`BuildingRoles`) | closed struct | soft |
| CT-85 | `h3-towns/src/setup.rs:337-350` | `Dwelling { level: 1 / 2, upgraded: false }` | soft |

### 8.2 Places the survey did not list

| Where | What | Class |
|---|---|---|
| `h3-towns/src/week.rs:23-39`, hash `:62-81`; `building_week` `:95-118` | `WeekKind::Of { creatures: [Option<_>; 2] }`: the `week_of` level's base and upgrade, in the game state (`h3-game/src/state.rs:392`, hashed `:2233`) | hard (a third step not named) |
| `h3-protocol/src/wire/game.rs:721-726`; `map/game.rs:595-601` | the wire's `Week::Of.creatures: [Option<u16>; 2]` | hard (same) |
| `week.rs:222-233` (`doubles`, `TWN-QUIRK-10` off) | "either of the index's level's creatures" | hard (two steps) |
| `h3-towns/src/upgrade.rs:18-24`, `:64-80`, `:93-108`; `ruleset.rs:1075-1110` (`UpgradeRoles.by_level: [BuildingSet; 7]`) | `TownUpgrades.levels: u8`, a bit a level; the level's one upgrade | hard (past 8 lines; a step past 1) |
| `h3-game/src/town/upgrade.rs:98-126`; `services.rs:69-71` | the listing's nibble "the level's place + 1" | soft (holds to 15 lines) |
| `h3-towns/src/setup.rs:126-131`, `:419-430`, `:442` | the map's random garrison stack `{ level, upgraded }`; the neutral garrison's rows zipped with the levels | soft (level-keyed: L2) |
| `garrison.rs:140-141` | the garrison week's drawn level → `creatures[level − 1]` | soft (L2) |
| `h3-game/src/computer/build.rs:93-98`, `:226`, `:393`, `:424-445`, `:499-500`, `:553`; `defence.rs:169`; `artifacts.rs:981-997`, `:1061`; `start.rs:353`, `:466`; `towns.rs:449`, `:479` | the computer's `LEVELS = CREATURE_INDEXES / 2`, original ids 30 and 37 + level, loops over 14 (CT-104 lists three of the files) | port (SoD's tables) and soft (the loops) |
| `h3-sim/src/computer.rs:243`, `:298` | the computer turn's bound counts "fourteen purchases" | soft |
| `h3-game/src/lib.rs:150` | re-exports `CREATURE_INDEXES` (the wire's array size) | soft |
| `h3-adventure/src/command.rs:1031-1038`; `h3-game/src/observe.rs:365-372`; `state.rs:2482-2486` | `HireSource::Town { index: u8 }` (doc `level − 1, + 7`), hashed as one `u8` | soft (meaning only) |
| `h3-harvest/src/towns.rs:99-105`, `:1002-1035`, `:1121`, `:1176-1197` | writes `dwelling`/`horde = [level, bool]`, dwelling = 30 + level (CT-19) | port |
| `h3-map/examples/original_data.rs` (12 uses, `:4989-4995` the Legion by level), `h3-map/src/tests/play.rs` (7) | tools and tests by the consts | soft |
| clients (named only): `h3-map-view` `town/fort.rs:259`, `:293`; `town/played.rs:655`, `:795`; `town/dwelling.rs:169`; `town/growth.rs:105`; `h3-map-client` `town_window.rs:57` (`INDEXES = 14`), `:345` | readers of the indexes and of `CreatureLevel` | soft |

Not affected: the env's actions (recruit by the *building* head, entry 31; a purchase by the
dialog's place `HIRE_BASE + c`, `HIRE_SLOTS = 4`, `h3-sim/src/adventure/action.rs:307-313`; the
town upgrade by army slot, entries 195 + 7a + s); the env's observation (no town counts; the
`GameObservation` struct, no flat encoding); `python/` and `h3-ffi` (no reader); the commands and
replays (`TownCommand::Recruit { town, building }`); the encounter sampler's `LEVELS = 7`
(`h3-sim/src/encounter/table.rs:16`, CT-99: the core's creatures by faction and level, not the town
part; L8 the ai lane's); the adventure's random dwellings by level (CT-33 to CT-35, CT-57).

### 8.3 What the hashes hold

- **The town state hash** (v5) writes each town's 14 counts in index order, no length
  (`store.rs:331`), and each event's 7 counts (`:394-396`). With the index `line − 1 + lines ×
  step` and `lines` the part's, SoD's layout is the same 14 entries in the same order.
- **The town part's hash** (v12, `ruleset.rs:1481-1484`, `:1531-1538`) writes a level as base +
  `hash_option(upgrade)` (a byte 0/1, then the handle) and a dwelling or horde as `write_u8(level)`,
  `write_bool(upgraded)`; `write_bool` is `write_u8(0/1)` (`h3-kernel/src/hash.rs:75-77`). A line
  written as base, `write_u8(upgrades)`, each upgrade, and a dwelling as `write_u8(line)`,
  `write_u8(step)` (line from 1, step 0 the base) gives every SoD record's bytes unchanged; the
  pinned test (`ruleset/tests.rs:774-779`) checks it. 177 adventure replays name the part's hash in
  their header (`h3-sim/src/adventure/replay.rs:111`, checked at `:165`).
- **The game state hash** (v48) writes the hire dialog's `HireSource::Town` index as one `u8`
  (`state.rs:2482-2486`) and the week kind's two creature options (`week.rs:73-79`): unchanged
  bytes if the index stays flat and a week line's options are written to the last present step, at
  least two.

### 8.4 Agreement, disputes, quirks, batch

Nothing compared (our code). No dispute, no quirk candidate, no TWN-9 row. L2 (Factory's second
level-7 line against level-keyed data) and L3 (the Sea Dog: chain or branch) stay open for E34; L4
(WoG's 8th level a line of its own) for E35.

### 8.5 Not read

The executable and HotA's and WoG's formats (0x20's town events, random stacks and building slots;
0x33's): E34's and E35's readings. `h3-adventure`'s dwellings (CT-33 to CT-35). The clients beyond
the grep. `fixture.rs` and the tests beyond the literal counts.

## 9. Disputes, quirk candidates and calls

### 9.1 Disputes

| Id | Section | The reading | The other source | Settled |
|---|---|---|---|---|
| TD-49 | §2.6 | an RoE player gains Conflux's bit from the map's random-town flag in every format (`map_player_read` 0x4C3FBC) | T1a1's reading and decision 14: all eight bits; VCMI: the flag with all of the format's factions | decision 14's trigger kept (an agent's call accepted at `TWN-Q52`, decision 331): no shipped or generated map differs; row TWN-9-2 optional |

### 9.2 Quirk candidates (classes as settled at `TWN-Q52`)

| Id | Section | Behaviour | Class | Entry |
|---|---|---|---|---|
| T-42 | §1.5 | every name list used up: the original's draw never ends | fix, no flag (the lists start again) | `TWN-QUIRK-37` |
| T-43 | §1.5 | "Strongglen" in Rampart's and Stronghold's lists | faithful, harmless data | a note in TWN-NAM-001 |
| T-44 | §2.7 | a Random choice over an empty set plays Castle without a draw | fix, no flag | folded into `TWN-QUIRK-4` |
| T-45 | §4.6 | the computer's market lot (f64, against it; 98 of 420 cells) | slip (decision 323) | `TWN-QUIRK-38`, AI-QUIRK-1's flag |
| T-46 | §4.6 | the computer's merchants' price trunc(cost / rate) | slip | `TWN-QUIRK-38` |
| T-47 | §4.6 | its sales for gold at 75 and 150 one gold short | slip, after its blind re-read | `TWN-QUIRK-38` |
| T-48 | §4.6 | a computer price of 0 would give the artifact free | exploit-fix, by construction | under `TWN-QUIRK-38` |
| T-49 | §5.8 | at an ally's gateless Inferno the ally pays, and a short ally's town still sends the hero | exploit-fix, never built | `TWN-QUIRK-39` |
| T-50 | §5.8 | the computer's gate jump costs 100 points and makes no learning or visit at the arrival | slip | `TWN-QUIRK-38` |
| T-51 | §6.7 | the computer's two heroes exchange artifacts in its own town above Easy | fairness: fix-optional, its own flag | `TWN-QUIRK-40`, `QuirkFlag(88)` |
| T-52 | §7.5 | the siege merge's stack values in 32 bits wrap | fixed, no flag | `TWN-QUIRK-41` |
| T-53 | §3.2 | a capture by a team with a human clears the day's build mark of a town a team without one built in today (by teams; the engine's test per player) | fairness: fix-optional, its own flag | `TWN-QUIRK-42`, `QuirkFlag(89)` |

**Not a quirk, not the engine's** (decision 324): the computer's every-second-day build below Hard
(§3): the weaker player's policy (CPU-TWN-011, the ai lane's); TWN-BLD-004 stays one build a day
for every player.

### 9.3 Calls

The sections' calls and options went to the checkpoint (§12) and into the design note's Part K
(`E09-design.md` §161 to §176); none is repeated here.

## 10. Batch TWN-9 (numbered, not run)

Decision 329: no batch. The rows stay as optional confirmations, each in its section: TWN-9-1 and
-2 (§2.8: the dialog's Conflux taken as given; the random-town flag's bit), TWN-9-3 (§3.7: the
build day; not needed), TWN-9-4 and -5 (§4.7: the computer's lot with T-47; its merchants' price),
TWN-9-6 (§5.9: the gate's 100 points and no arrival), TWN-9-7 (§6.8: the town exchange). The slips
are confirmed instead by a blind re-read at their build (AI-QUIRK-1's rule, Q30), the exchange by
E31's and T86's two readings.

## 11. Not read

Each section's own list: §1.6, §2.9, §3.8, §4.8, §5.10, §6.9, §7 (its sub-sections), §8 (our code
only).

## 12. The checkpoint (`TWN-Q52`, the user, 2026-12-10)

Asked in the session in three rounds (`AskUserQuestion`; the explanation of the trades inside a
hire sent between them); recorded as E09 decisions 320 to 331 (`docs/epics/E09-towns.md`) and in
`docs/lanes/town/QUESTIONS-ANSWERED.md`. In short:

1. **The names in the packs** (321): harvested as the heroes' names (Q13), drawn at the game's
   start last on the setup stream; ADR-0028 point 2 amended.
2. **The computer's rules copied:** its merchants' price, its gate's 100 points and missing arrival,
   its town exchange (322), with AI-Q47's lot; **its trades inside a hire not** (325): the policy
   trades at a town window before the visit.
3. **Slips or fairness** (323, the user's rule): every rule for a computer player is a slip (one
   flag, AI-QUIRK-1's) or a matter of fairness (a quirk with its own flag, as battle's BAT-QUIRK-27):
   the lot, T-47, the price and the gate's points slips; the exchange fairness.
4. **The build day is the policy's** (324): "simply the policy of the weaker player, nothing the
   engine should even know about (any player may build once a day per town, whether they do that is
   their concern)".
5. **The RoE change narrowed to the empty set** (326); **the town screen's query** (327);
   **`TownCommand::Switch` and the town hire's close** (328, MCL-Q308 added to decision 315's list);
   **no batch TWN-9** (329); **the tree as planned** (330); **the cut, the agent's calls and the
   drafts** (331), the capture's same-day clear a fairness quirk read by teams among them.
