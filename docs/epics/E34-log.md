# E34 — log

The full record of E34's done tasks, newest first. The epic file keeps one line per done task.

## M2 T2e — The rules listed, the inboxes filled (2026-12-29, `hota/e34-t2e`, on `hota/e34-t2d3`; cross-lane: seven inboxes, `docs/exe/hota-map.toml`)

- **The switches cannot be set yet:** a `[[switch]]` row of a switch the engine has not is an error, and no
  context has one that HotA changes. So the pack lists them: the gap-fill file's `[[rule_change]]` rows (21, by
  the switch proposed, with the survey's items and a source) become the last lines of
  `packs/hota/core.toml`; HTA-STUB-12. A lane that builds one adds the row there.
- **HotA's column of E35's switch table (§5.2) read in `HotA.dll`:** luck (all four parts), the Shackles
  of War, the starting armies and dwellings, the map dwellings confirmed; the double damage and the
  game's Hill Fort are SoD's; the creature specialist's test not found. Survey §3, "Read at M2 T2e".
- **The hook reader missed a kind of patch:** 42 stretches of the game's code left out by an installer that is
  called without the patcher object (0x10049850). The first reading of the luck went wrong by it (a lucky
  strike seemed to reach only the first target). `sweep.py` finds them now (`skip`), `hota-map.toml` is
  written anew with them and with `map.toml`'s names of today: 8 108 patches in 1 693 functions.
- **The inboxes:** M3 (adventure), M4 (battle, adventure, town), M5 (client, map-client), M6 (ai), M7 (rmg),
  each with its items, its stubs, where the data and the code are, and what it waits for. The town lane's
  item of 2026-12-15 in this lane's inbox went to the town's and the adventure's.
- **M2's exit** (the epic): a game with `hota` loads its content and overrides (`h3-files`'
  `tests/hota.rs`) and the pack names HotA's rules; SoD's games unchanged (no task of E34 changed a
  file of `base`, `ab` or `sod` or moved a replay); each harvested value has its source (the gap-fill
  file's, the installation's check); M3 to M7 in the inboxes.

## M2 T2d3 — SoD's towns and map objects (2026-12-29, `hota/e34-t2d3`, on `hota/e34-t2d2`; cross-lane: adventure, town)

- **The formats:** the adventure part's `[[object_type_override]]` (a new `name`, or a new kind, whole,
  as an `[[object_type]]` has one; how the object is visited stays, and the new kind is checked against
  it) and the town part's `[[town_override.building_change]]` (a building of the record: `name`, `cost`,
  `requires`; the record compiled and checked again). No compiled field is new, so SoD's part hashes
  stay.
- **`hota::parts`:** 14 costs (`HotA.lod`'s `building.txt`) and two names in seven towns; the requirements
  that code changes, the gap-fill file's `[[requirement]]` rows as the game's masks (every building
  behind one) and written as the direct ones: eight buildings name another list, the other five of the
  thirteen changed masks follow from them; six dwellings' names; the Naga Bank's gems and the Dragon Fly
  Hive's upgrade; the Stables' 300.
- **Corrected:** the start-up routine's array 0x10646250 is the town screen's drawing order (44 bytes a
  town), not the map's slots; 0x106462EC the map's sounds. Both are the clients'.
- **Not here:** `ballist.txt`'s Expert row (every wall shot hits) is the skill Ballistics', with the other
  skills' numbers at M4 (HT-40); names only the clients show.
- **Checks:** the changes counted in the committed pack, a game with `hota` has the Stables' 300 and the
  Halfling Hut (`h3-files`' `tests/hota.rs`), the pack against the installation; 100 % coverage of the
  two parts' changed compile code.

## M2 T2d2 — SoD's heroes, classes, spells and artifacts (2026-12-29, `hota/e34-t2d2`; the format in `shared/e34-t2d2`, #1871)

- **The format (pack format v57, a pull request of its own):** `[[hero_override]]` takes `name` and
  `army`, `[[hero_class_override]]` `skill_weights`; `[[spell_override]]` (`cost`, `power`, `effect`)
  and `[[artifact_override]]` (`name`, `cost`, `effects`) are new; `Ruleset::overlaps` names their
  fields. No compiled field is new, so SoD's hashes stay.
- **`hota::game`** reads what the packs below give, field by field with the pack a field comes from;
  **`hota::changes`** compares HotA's tables with it: 8 spells' numbers, the starting armies of 147 of
  the 156 heroes and one name (the second Lord Haart is the Haart Lich), Interference's weight in ten
  classes, the Ballista's cost and an artifact's name. A difference no override can express (a spell's
  level, a class's primary skills) is an error, so another table cannot slip through.
- **From code** (the gap-fill file; survey §2, "Read at M2 T2d1"): Interference for Resistance in every
  hero but Thorgrim, Uland's and Deemer's skill levels, Roland's Swordsman (Q-0006's fix), the
  Elementalist on the magic classes' offer intervals (ADV-QUIRK-10's fix). The Gloves' 200 and the
  Boots' 400 are `movement.txt`'s, whose other lines are T2d3's.
- **Both executables' hero and specialty tables are equal** (`h3hota.exe`, `Heroes3.exe`), so the packs'
  armies are what HotA's counts belong to.
- **Not in the pack (HTA-STUB-11):** Forgetfulness as a mass spell at Expert only, and 2.5 elementals a
  point of power at Advanced. The three abilities without an effect in the table (Disease, Paralyze,
  Acid Breath) keep the packs' value, which is the game's code.
- **For T2e:** the heroes a random map or a new game offers (Lord Haart the Knight joins, Thorgrim,
  Galthran and Sir Mullich leave: the generator's bans, `rmg.toml`), and what HotA bans by default
  (Resistance, the Orb of Inhibition, the Recanter's Cloak, the Cloak of the Undead King's assembly).
- **Checks:** the ruleset with `hota` counted against SoD's
  (`the_committed_pack_changes_the_game_s_heroes_spells_and_artifacts`), both profiles compile, the
  pack against the installation, `h3-files`' `tests/hota.rs`.

## M2 T2d1 — SoD's creatures as HotA changes them (2026-12-29, `hota/e34-t2d1`)

- **`h3_harvest::hota::creatures`** compares `HotA_lng.lod`'s `CRTRAITS.TXT` with what the packs below
  give (their `core.toml` and `battle.toml` with the overrides no profile gates) and writes the
  differences as `[[creature_override]]` rows: 24 creatures in cost, growth, map count, fight and AI
  value. The gap-fill file's new `[[creature_change]]` rows hold what code changes: three levels, the
  Firebird's flag and its school immunity, the Arch Devil's luck. 27 creatures in all; a change that
  changes nothing is an error.
- **Read in `HotA.dll`:** the start-up routine 0x10161160 writes the game's tables through HotA's own
  pointers (survey §2, "Read at M2 T2d1": the whole list, T2d2's and T2d3's among it). The first
  search had looked from the game's pointer. `h3hota.exe`'s creature table is `Heroes3.exe`'s, field for
  field.
- **The survey corrected:** the elementals' speed and the Imps' hit points are SoD's (HotA's changelog
  takes both back, 1.3.0 and 1.3.3; the tables and the wiki's creature pages agree); of 101 changed
  ability lines two say something new.
- **Two terms the battle lacks (HTA-STUB-10):** a share of one school's spell damage (the Firebird
  takes the whole until then), and that a Devil and an Arch Devil in one army do not add up
  (0x1014B0A0 hooks the head of the game's walk over the slots, H:44AFFF).
- **The random draw** (0x1064673C) needs nothing: the engine leaves out war machines and the packs'
  `not_random_monsters`, HotA's list the same.
- **Checks:** the ruleset with `hota` compared with SoD's creature by creature
  (`the_committed_pack_changes_the_game_s_creatures`); the pack against the installation; the game of
  `h3-files`' `tests/hota.rs`. No file of `base`, `ab` or `sod` and no engine code changed.

## M2 T2c3c — The other objects, the monoliths, the map sizes (2026-12-29, `hota/e34-t2c3c`, #1865; cross-lane: adventure)

- **`h3_harvest::hota::objects`** writes 54 more object types into `packs/hota/adventure.toml`: 29
  objects and 25 monoliths. What a visit does is code, so the gap-fill file has an `[[object]]` row for each by class and subclass;
  `HotA.dat` checks it: the object's own entry names it (every entry needs a row), and the numbers of
  the **map editor's line** on it (`mapeddescr0`, string 7: amounts, chances, conditions of every
  object, a second source for the readings) are the row's.
- **The dispatcher:** `visit_object`'s hook (0x10195420) hands classes 144 (`actobj`), 145
  (`picobj`), 146 (`impobj`) and 87 (`captobj`) to an object a subclass: its methods are the set-up in
  a new game (+0x18), the week's start (+0x1C), the visit (+0x20) and the computer's value (+0x24).
  The survey's §1.6 has each one's address, M4's start.
- **In the game's own terms (10):** the Colosseum (an Arena for Power or Knowledge), the Mineral
  Spring, the Gazebo, the Derrick (a Water Wheel), the Sea Barrel, the Jetsam (a Flotsam of ore), the
  Observation Tower, the Shrine of Magic Mystery (level 4), the Cannon Yard, the Hero Camp (a Prison).
- **Named, not built (19; HTA-STUB-9):** `empty` types; the Quest Gate has none, so that a map with one
  is refused rather than played with an open gate.
- **Monoliths:** one-way channels 8 to 11, two-way 8 to **24** (the epic had 20: `objects.txt` ends
  there, the texts and HotA's maps do not). 8 and 21 to 24 are Sea Portals, on water, where a game's
  build refuses a teleporter (ADV-QUIRK-44; HTA-STUB-9).
- **Access:** HotA adds 145 and 146 to the classes visited from a neighbour, 145 to those visited
  from above and to the removable ones (0x1019D09D to 0x1019D358).
- **Map sizes:** H, XH and G are 180, 216 and 252. `largest_map` (a new top-level key of any pack's
  `adventure.toml`) raises the parameters' `max_map_size`; the largest of the enabled packs' counts,
  so SoD's hash stays. What else assumes 144 is M3's (E18's CT-36, CT-114, CT-115; `h3-map`'s limits).
- **Engine (decision 12):** `largest_map`; an `empty` object may be visited from a neighbour
  (ADV-OBJ-008).
- **Nothing to harvest:** the decorations and puzzle pieces (classes 138 to 160 are scenery by the
  base pack's ranges), the Border Guard's table (colours' names), the Seer's Huts 83.3 to 7 (the
  game's type, other pictures).
- **Checks:** each row against HotA's 1.8.1 files; the classes against the templates of its 69 maps
  (read on the user's computer); the pack compiles and plays (`h3-files`' `tests/hota.rs`).

## M2 T2c3b — Battlefields and obstacles (2026-12-29, `hota/e34-t2c3b`, #1852)

- **`h3_harvest::hota::battlefields`:** Cracked Ice, Dunes and Fields of Glory (`subterr0` to `-2`,
  the game's fields 11 to 13) as `[[battlefield]]` rows with their own obstacles, and their grounds
  on the map (class 141, subclasses 0 to 2 in `edobjts.txt`) as the game's special terrains.
- **Obstacles:** `sobst091` to `-141` (usual) and `lobst034` to `-042` (absolute) in the game's
  layout: a terrain mask, a field mask, then height, width and the hexes' offsets, or fixed hexes.
  They continue the game's numbers. 091 to 129 are Highlands', Wasteland's and the fields', but for
  **092, whose ground is rough: left out**, since HotA takes every new type out of the draw on the
  game's own grounds (0x10186420, 0x101880E0). **130 to 141 have empty masks** and pictures
  named `ob_ex…` by ground: likely what a detonation leaves in the battle (M4), left out.
- **The draw** (after `master`'s #1846 made a tile's obstacles the original's, BAT-GEO-004): HotA
  draws among the game's 125 types on the game's grounds and among a new ground's own types alone;
  the engine draws among the whole list and passes over the others. Same types, same chances, another
  layout for the tile: HTA-STUB-8.
- **Not read:** whether the three battlefields have an effect beyond their obstacles (M4, with the
  other battle rules).

## M2 T2c3a — Dwellings, banks, warehouses (2026-12-29, `hota/e34-t2c3a`, on `hota/e34-t2c2`; cross-lane: adventure)

- **`h3_harvest::hota::adventure`** writes the harvested part of `packs/hota/adventure.toml`; the
  hand-written part moved to `crates/h3-harvest/src/hota/adventure.toml`, so the pack's file is
  generated like the others.
- **Dwellings** (class 17, subclasses 91 to 117): creature and name from `newdwellings0`, the
  footprint from the last template of the subclass in `HotA.lod`'s `objects.txt`. Two dwellings share
  a name twice (Maelstrom, Nix Fort); the key is the table's own comment (`maelstrom_wide`).
- **Random dwellings:** the game's rule (the last subclass that lists the creature), which HotA
  keeps; Factory's level 7 becomes a Gantry half of the time (0x1010D050; HTA-STUB-7).
- **Banks** (class 16, subclasses 21 to 32) from `crbank21` to `-32`: HotA fills the seven stacks of
  the game's level record, the game's `bank_draw` splits them as ever. The engine's bound went from
  four distinct guards to seven stacks that may repeat a creature (Spit, Churchyard, Pirate Cavern;
  ADV-BNK-001, decision 12; SoD's packs, draws and hashes unchanged). A stack's place is lost where
  HotA leaves gaps (Black Tower, Ruins; HTA-STUB-7).
- **Warehouses** (class 142 by resource) are the game's Water Wheel kind with another resource and
  the same amount every week: 10 wood or ore, 6 of the rare four, 2 000 gold.
- **`HotA.lod` holds more of the game's tables** than thought: `building.txt` (the changed costs),
  `heroes.txt`, `movement.txt` (Stables 300, the Gloves 200, the Ring 400), `ballist.txt` (Expert
  100 %), `rand_trn.txt`, `rmg.txt`, `objects.txt`: T2d's and the rmg lane's sources.
- **Checks:** the pack compiles whole and plays (`h3-files`' `tests/hota.rs`); the adventure, pack
  and game crates' tests pass.

## M2 T2c2 — The three towns (2026-12-29, `hota/e34-t2c2`, on `hota/e34-t2c1`)

- **`h3_harvest::hota::towns`** writes `packs/hota/towns.toml` and the pack's `[[siege]]` rows from
  `HotA.dat`'s tables `cas…10` to `-12` (towns 9 to 11), all in the game's layouts:
  `casrorder` the drawn buildings (less 20, 27 to 29; the Village Hall added), `casdep` and `casdrp`
  the masks of **every** building behind one, written as the direct ones (a building another needed
  one supersedes is not asked for again: the Fair's Village Hall), `casspcost` and `casdwcost` costs
  and names, `cashordes`, `casspells`, `caspuzzle` and `caspuzind` (places from the view's corner,
  unlike the game's), `casrndname`, `casbattle` (the ninth number of a part its hit points).
- **Neutral buildings** (0 to 16) are the `base` pack's records with the town's own requirements:
  Factory's and Bulwark's 6 needs a Fort. Factory's 6 is the Mana Generator (no Shipyard).
- **Creature lines** come from the creature records (town, level, upgrade): Factory's eight, its
  first the game's Halfling (a `[[creature_override]]`: faction and upgrade), Cove's Pirate line of
  three steps. That settles E18's L3: the Sea Dog is the chain's next step (`HotA.dat` gives it as
  the Corsair's upgrade; HotA's site has the Warehouse sell and upgrade to all three).
- **From code** (`gapfill.toml` `[towns]`): the map's slots, the Blacksmith's machine, the silo's
  resource, the moat's damage, **Bulwark's walls one hit point stronger** (0x1010C160: its file says
  2 like every town's, HotA's site 3 and 4), the Vault of Ashes (built in code, 0x101625ED on).
- **The Taverns:** the six new classes weigh 5 in each of the game's nine towns; the old classes'
  weights there are the game's.
- **Checks:** the pieces of each puzzle fill the view of 592 × 544 and cover every tile; Castle's row
  of slots is compared with the `base` pack's record, each horde's growth with its creature's; the
  committed towns compile under both profiles with the packs below; the game of `h3-files`'
  `tests/hota.rs` plays with them.
- **For T2d** (read on the way, 0x1016BA17 to 0x1016BC6C): HotA changes requirements in the game's
  towns: Tower's 34, 35, 36, 42 and 43 no longer need 33 and 0, 41 not 33, while 35 and 42 need 34;
  Inferno's 41 not 1; Rampart's 36 and 43 not 35 and 33; Dungeon's 36 and 43 not 35 and 34;
  Conflux's 37 also 18 and 0, 19 also 0. Changing a record's building needs a term
  `[[town_override]]` has not (it only appends).

## M2 T2c1 — The core and battle content (2026-12-29, `hota/e34-t2c1`, on `hota/e34-t2b`)

- **`h3_harvest::hota::content`** writes creatures, skills, spells, classes, heroes and artifacts
  from `HotA.dat`'s records (`sources::Dat`: texts, numbers with their `#` comments dropped, records
  as i32) and the classes' rows of `HotA_lng.lod`'s `HCTRAITS.TXT` (`sources::Lng`). References go by
  number through `numbers`, HotA's own registered first. `split` parts the text into `core.toml` and
  `battle.toml`.
- **Layouts:** a creature's four numbers end in its upgrade (−1 none), so the lines need no pairing
  rule (the Corsair's is the Sea Dog); a hero's record holds its army's counts at +0x44 and its eight
  numbers are the portrait's index, then the specialty's record; an artifact's text 8 is cost, slot,
  class, banned, gives spells, the four primary skills; `artsinfo0` text 8 the combinations.
- **What the files do not say** is in `gapfill.toml`: abilities and effects in the packs' terms, by
  name with sources; `[[unbuilt]]` what the engine has no term for, a comment in `core.toml` and a
  stub each (HTA-STUB-1 to -5). A gap-fill name no entry has is an error.
- **Choices (change freely):** the Cannon without the Catapult's flag bit (HTA-STUB-2), the level of
  the Electric Tower 1 (its record says −1; the Arrow Tower's is 1), the game's specialty formulas for
  HotA's heroes (HT-44's changes are M4's).
- **Sources:** HotA's own feature list (h3hota.com; the survey's `site`) agrees with `HotA.dat` on
  every artifact's class, place and price and on the creatures' numbers compared (Cove's level 1, the
  Cannon's price); the wiki's Dreadnought and Juggernaut (2 500 and 4 000 gold) are an older version's.
- **Checks:** the committed pack compiles with 196 creatures, 24 classes, 215 heroes, 30 skills, 82
  spells and 164 artifacts under both profiles, every number resolves; the game of `h3-files`'
  `tests/hota.rs` plays.

## M2 T2b — The pack's frame (2026-12-29, `hota/e34-t2b`, cross-lane: battle, server)

The user lifted decision 4's wait for M2 and allowed the cross-lane edits (HTA-Q4, decisions 11 and
12). In a cloud clone with the staging set of `E34-installation.md` §7; 1.8.1's files unchanged (the
hashes as §1 has them).

- **`h3_harvest::hota::edition`:** `HotA.dat`, `HotA_lng.lod` and `HotA.lod` pinned by size and
  SHA-256 (written out, no dependency); another version's file is refused before anything is read
  from it. The generated files' header names the three hashes.
- **`hota::pack`:** `harvest` writes `core.toml` (terrains 10 and 11, towns 9 to 11 by
  `HotA.dat`'s names) and `numbers.toml`; `check` compares the committed files with a fresh harvest
  and the hand-written `adventure.toml`'s step costs with `terrain10` and `terrain11`
  (`check_adventure`). Written by `cargo run -p h3-harvest --example hota_pack --
  original-data/hota/install packs`, checked by the `original_data` example (`--with-original-data`).
- **`hota::numbers`:** number to key per kind, read from the packs' own texts (`# original id <n>`, or
  the order where a table has none), so the table cannot drift from the packs. The import takes it at
  M3; its file form is ours to change until then.
- **`hota::gapfill`** (`gapfill.toml` beside the module): facts HotA's files do not hold, sourced as
  the game's gap-fill is.
- **Read in `HotA.dll`** (survey §1.1): the native terrains, the starting bonus and the Altar's two
  screens per new town. The adventure part refuses a faction without its Altar row, so these came
  with the factions.
- **Not in the frame:** options and switches (they come with their rules, M4), and the random
  dwellings' rows (with the dwellings, T2c).
- **Checks:** `h3-files`' `tests/hota.rs` (a game of 14 days on a SoD-format fixture map with
  `base`, `ab`, `sod` and `hota`, both profiles, twice the same hash), `the_committed_pack_compiles_
  and_its_numbers_resolve`. No file of `base`, `ab` or `sod` and no engine code changed, so SoD's
  hashes and replays are what they were.
- **Packaging:** `packs/hota/` stays out of the server's download until a HotA map loads (M3).

## M2 T2a2 — The names found in Rust (2026-12-05, `hota/e34-t2a2`)

In a cloud clone, with T1a's recipe staged: `HotA.dat`, `HotA.dll`, `hota_me.dll`,
`HD_HOTA.dll`, `h3hota_maped.exe`, `Data/HotA.lod` and `Data/HotA_lng.lod` into
`original-data/hota/install/`, `scan_install.py`'s `sod_names.txt` and `map_defs.txt` into
`original-data/hota/scan/`. The reference: `hota_lod.py list` with the recipe on the user's
computer, the same bytes under three `PYTHONHASHSEED`s (so no hash had two candidates in a
round there).

- **`h3_harvest::hota::names`:** the tool's patterns by hand (`names_in` is `NAME_RE.finditer`:
  the last 24 bytes of a longer run, the scan going on after the extension; `tokens_in` is
  `TOKEN_RE`'s pieces of 12; `names_listed` is `str.splitlines` and `strip` on Latin-1),
  `town_variants`, `Candidates` (lists and scanned files), `resolve` in the tool's four rounds
  (names, tokens, the archive's texts until nothing new, the expansion), `decode` (a plain LOD,
  sorted by name, ties by index, the streams kept) and `check_decoded` (`LodArchive` opens it;
  each entry's stored bytes and sizes are the hashed entry's, read whole once). Two candidates of
  one round for one hash: the smaller in byte order taken and the hash counted as ambiguous (the
  tool took its set's first); none on 1.8.1. Candidates are hashed as generated, not collected;
  a stem too long for any extension is skipped.
- **`hota::check_installation`** names with the recipe when its inputs are staged (the lists in
  `scan/` beside `install/`) and requires 4 180 named, no ambiguous hash and the decoded LOD to
  read the same; without them it says what is missing. About 27 s in a debug build (was 11 s).
- **Acceptance:** `hota_list lod` with the recipe equals `hota_lod.py list` byte for byte (5 232
  lines, header `4180 named`); `hota_list decode` writes the same 111 378 616 bytes as
  `hota_lod.py decode`, and the plain reader reads every entry as the hashed one.
- **Found:** without any outside candidate, the archive's own texts and the expansion name 2 173
  entries; the recipe's lists and scans bring the other 2 007.
- **Next:** T2b to T2e wait for the base game's epics (decision 4); the lane has no ready task.

## M2 T2a1 — The containers read in Rust (2026-12-04, `hota/e34-t2a1`, `shared/e34-t2a`)

The user released T2a ahead of decision 4's wait and took the seam (HTA-Q3, decision 10): T2a1
the paths and both containers, T2a2 the names. In a cloud clone, with `HotA.dat` and
`Data/HotA.lod` staged into `original-data/hota/install/` (their SHA-256 as `E34-installation.md`
§1 has them).

- **Paths** (`shared/e34-t2a`): `lanes.toml` gives the hota lane `packs/hota/`,
  `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*`; the global HANDOFF's row.
- **`h3_harvest::hota::dat`:** `read` returns 1.8.1's `HDAT` v2 entries borrowing the file (key,
  path, strings, record, numbers). Every count is checked against the bytes left before it
  allocates; a version other than 2, a record flag other than 0 or 1 (the tool took any non-zero)
  and bytes after the last entry are refused.
- **`h3_harvest::hota::lod`:** `HashedLod::parse` (the key at offset 12, a plain key refused, the
  directory un-xored, each data range checked against the file), `read` (through
  `h3_formats::lod::read_entry`, so the inflate limits are the plain reader's), `find` by a name's
  hash (the game's lookup), `fnv1a`, and `sniff` (the tool's content kinds, in its order).
- **`hota::check_installation`** (called by the crate's `original_data` example, so `cargo xtask
  verify --with-original-data` runs it; skipped with a note when `original-data/hota/install/` is
  not staged): `HotA.dat` reads whole with 433 entries; `HotA.lod` has kind 200, 5 232 entries and
  key 0xB5A4D744, the entries tile the file exactly, each flag byte is 3 exactly when the entry is
  compressed, all 3 869 compressed entries inflate to their size. About 11 s in a debug build.
- **Acceptance (T2a1's part):** `examples/hota_list.rs` against the tools on the user's files:
  `hota_list dat` equals `hota_dat.py list` byte for byte (433 lines); `hota_list lod` equals
  `hota_lod.py list`'s columns 1 to 5 (index, hash, size, compressed size, kind) on all 5 232
  lines and its header's kind, count and key.
- **Found:** the 5 232 hashes are all distinct (a lookup by name is never ambiguous); every flag
  byte agrees with its entry's compressed size; `HotA.dat`'s record flags are all 0 or 1.
- **Inbox settled:** E18's three notes and the battle lane's (L1's Cannon row into T2c, E18's
  shape into T2b, E35's switch column into T2e; CT-29 answered by this reader), archived.
- **Next, T2a2:** the names (`hota_lod.py`'s `candidates`, `bare_tokens`, `town_variants`,
  `expand`, `resolve`), with the tool's whole listing as acceptance.

## M1 T1d — The checkpoint with the user (2026-11-30, `hota/e34-t1d`)

M1 closed with the user (HTA-Q2; one `AskUserQuestion` round of four, a recommendation each),
after a summary of the survey's count (72 items: battle 19, adventure 35, town 7, rmg 2, ai 2,
client 6, map-client 1; D 26, R 24, P 14, F 1, C 7) and E18's requirements.

- **The decoder shown:** `hota_lod.py decode` run on the user's computer into
  `original-data/hota/plain/`; three backgrounds (Cove's and Factory's town screens, Bulwark's
  siege field) decoded and shown to the user, nothing committed. Two of them had been unnamed:
  `hota_lod.py` now also tries each name under every town's two-letter code (SoD's nine and
  HotA's `cv`, `fa`, `bu`, read off `sgcvback`, `sgfaback`, `sgbuback`), which names 84 more
  entries (4 180 of 5 232, 80 %): the three towns' backgrounds and their building pictures
  (`tz…`; Factory's `tzfadw_7` and `tzfaup_7` are its second level-7 dwelling, HT-2).
- **The answers:** (1) Decision 3: the user's choice **"HotA+WoG together"**, over "the shape
  only" (recommended) and "the shape now, the combination later": E18's own aim is HotA and WoG
  played together in one game (WoG's features on HotA's content). Written as decision 3
  corrected; the reading that HotA alone and WoG alone stay truthful to their own originals,
  and that the combination's conflicts are settled at E18's refinement, is the session's, to
  confirm there. (2) The reference (plain `h3hota.exe`) and the not-built list (lobby, ranked
  play, editors, the online-only 100-round limit and gosolo): **confirmed** (decisions 6, 7).
  (3) The building's cut: **by layer, as sketched** (recommended; decision 8). (4) The harvest:
  **the hota lane** (recommended; decision 9), owning `packs/hota/` and a `hota` module of
  `h3-harvest`, the `lanes.toml` change at M2's T2a.
- **E18 handed over:** the survey's §6 "For E18" with an eighth requirement from the wog lane's
  inbox (E35 decision 10: a rule both extensions change is one switch with a value per variant)
  and the combination; the BACKLOG's E18 row in `shared/e34-t1d`. The wog lane's inbox notes
  the corrected aim for its T1e.
- **M2 refined:** T2a to T2e (the readers and the lane's paths, the pack's frame, the new content,
  SoD's content changed, the edition switched on and the inboxes filled); it waits for E18 and
  the base game (decision 4). The survey's campaigns pointed at E19 (save import); corrected to E20.

## M1 T1c — The harness under HotA (2026-11-30, `hota/e34-t1b-t1c`)

Plain HotA 1.8.1 runs in the capture harness under Wine 9.0, in an instance of its own
(`clients/capture/hota-setup.sh`; the runbook's "HotA").

- **Why Wine stopped it:** at the start `HotA.dll` restores a patched page of `h3hota.exe` with
  `VirtualProtect(addr, 5, 0x80, NULL)`. Windows fails that call; Wine 9.0's kernelbase reads the
  NULL and HotA's handler writes a CRASH INFO file. Found with `WINEDEBUG=+relay,+seh`. Fixed in
  `xdd.c` section 11 (in `h3hota.exe` only: `VirtualProtect`'s hot-patch prologue jumps to a
  wrapper that fails a NULL as Windows does). `h3hota.exe` imports `DDRAW.dll`, not `xdd.dll`:
  `hota-setup.sh` renames the import in the run copy (one string, file offset 0x25c7d8).
  `binkw32new.dll` was missing from T1a's staging set (a message box at the start).
- **The driver:** `H3_EXE` (`h3drive.py`) and a recipe's `exe` and `maps_dir` (`h3shell.py`); the
  GOG groups and HotA's stay apart (a run of every group, `drawn`). The GOG side is unchanged:
  `menu-main`'s 26 shots are pixel-identical with `master`'s `xdd.dll` and this one (they differ
  from the kept digests in this sandbox with either: its VIDEO.VID lacked `shell-videos.vid`).
  The harness's unit tests pass (57).
- **The recipes** (`shell/hota.toml`, kept in `shell/kept/hota.txt`): `hota-map` (`[HotA] Face
  To Face` with Bulwark, Dhuin and an artifact chosen), `hota-town` (Bulwark's town screen),
  `hota-battle` (Dhuin's Bulwark creatures against Pikemen). Each recorded twice, identical, after
  three findings: HotA's load advances only with the game's clock (60 s of it in 500 ms steps);
  after it the animations' phase differs from run to run (the river, lake, campfire and an
  animated building: masked); HotA's main menu animates on its own timer (no recipe shoots it).
  The bank at (10, 33) and the monster were found from the map's object templates and a walk.
- **Not done:** reading HotA's memory (the map's phases, as the SoD stills do) and a probe for
  each HotA screen beyond the main menu (the recipes step by fixed times).

## M1 T1b — The survey (2026-11-30, `hota/e34-t1b-t1c`)

`docs/rules/surveys/E34-hota.md`: every difference of HotA 1.8.1 from SoD found in the data, the
wiki and HotA's notes, as 72 items (HT-1 to HT-72) by lane (battle 19, adventure 35, town 7,
rmg 2, ai 2, client 6, map-client 1) and class (34 added, 16 of SoD's changed, 16 rules and
format, 6 screens); by room 26 data, 24 changed rules, 14 new primitives (about 40 primitives
inside them), 1 format, 7 client-only. E18's requirements are its §6.

- **Tools:** `hota_dat.py` (the `HDAT` container unpacked: records, texts, a listing) and
  `hota_tables.py` (`HotA_lng.lod`'s tables against SoD's, field by field; rows end in CR LF, a
  quoted field may hold a bare LF).
- **Content (`HotA.dat`):** three towns, **Bulwark** too (1.8.0; the epic knew two); 50
  creatures 150–199 (Cove 14, Factory 15 and SoD's Halfling, Bulwark 14, 4 neutrals, the
  Cannon, Sea Dog, Electric Tower) with their abilities' text; 6 classes, 59 heroes (one
  specialty of a kind SoD lacks); 23 artifact ids; spell 81; skills 28 and 29; 12 banks, 7
  warehouses, 25 objects, 4 ships and the airship; 2 terrains, 3 battlefields, 60 obstacles; map
  sizes H, XH, G; the event system; 5 campaigns.
- **SoD's content changed (`HotA_lng.lod`):** 46 creature numbers, 86 ability texts, spell
  powers (Fire Wall, Armageddon, the Protections, elemental summons), 16 skills' texts, 117
  heroes' starting armies, the classes' weights, banks, 22 buildings' texts.
- **Rules (the wiki's changelog):** read through WebFetch summaries in three parts (the page is
  227 000 characters): leads for each lane, re-read at their building.
- **Wiki access:** `heroes.thelazy.net` is fetched after a WebSearch finds the page (the
  session's allowlist).

## M1 T1a — The installation and the reading's map (2026-11-30, `hota/e34-t1a`)

Read in a cloud sandbox from the user's HotA 1.8.1 installation (staged into
`original-data/hota/install/`) and, for the big archives' directories, by a script on the user's
computer (`docs/lanes/hota/tools/scan_install.py`). The findings are in
`docs/rules/surveys/E34-installation.md`; the patch map in `docs/exe/hota-map.toml` (its own
`shared/e34-hota-map` pull request, `docs/exe/` being shared).

- **Where the facts went:** the lane's survey file `E34-installation.md`, not a HotA section of
  `docs/formats/installation.md` as the epic said: that file is the battle lane's, and a
  cross-lane change needs the user's consent. A pointer there can come later.
- **The reference executable:** `HotA.dll` patches `h3hota.exe`, the game in SoD 3.2's (H3API's)
  layout with a stub that loads `hota.dll` and calls `MainProc`, not the GOG build. The epic's
  refinement had it patching the Complete's `Heroes3.exe`; corrected there. The builds' functions
  pair almost one to one (7 304 identical of 7 742, 395 paired by position), which the hook reader
  uses to name HotA's targets by `map.toml`'s names. Addresses of `h3hota.exe` are written `H:`
  + six digits in the docs (a trap in `TRAPS.md`).
- **`HotA.dat`:** `HDAT`, version 2, 433 entries of key, path, nine strings, an optional record in
  the game's layouts (50 creatures of 116 bytes, 59 heroes of 92, 6 classes of 64, 45 town
  tables) and a few integers; 271 entries are text tables only.
- **`HotA_lng.lod`:** 59 of SoD's 60 table names plus `NEWTUT.TXT`; 24 identical to SoD's, 35
  changed (8 with more rows: `HCTRAITS`, `HOTRAITS`, `HeroSpec`, `artraits`, `SeerHut`, `EDITRCMD`,
  `randtvrn`, `Help`). `CRTRAITS` keeps SoD's 186 rows: HotA's new creatures are in `HotA.dat`.
- **`HotA.lod`:** not encrypted. The header's u32 at offset 12 is a key; entries hold the FNV-1a
  32 hash of the lower-case name and offset, size and compressed size xored with the key; the
  data are plain zlib. `hota_lod.py` lists all 5 232 entries and rewrites a plain LOD; it names
  4 096 (78 %) by hashing candidate names. The repo's readers open the result: 1 783 DEFs, 1 946
  PCXs, 1 106 MSKs and 13 tables decode; 265 `P32F` pictures, 25 `D32F` DEFs (32-bit formats) and
  30 DEFs whose frame sizes count the header do not yet (the client lanes', at M5).
- **Maps and templates:** 69 maps of format 0x20 sub-version 10 in `Maps/`, 26 of sub-version 6
  in `random_maps/`; VCMI reads HotA maps only up to sub-version 3. The 35 `.h3t` templates are
  tab-separated text.
- **`HotA.dll`:** patches through `patcher_x86.dll`, each patch's target and handler encoded at
  its installer's call site (8 067 sites, 2 419 installers). The hook reader
  (`docs/lanes/hota/tools/hota_hooks.sh`: a static pass for the arguments, then the installer and
  its apply method emulated with unicorn against a stand-in patcher) decodes 8 066: 3 922 low
  hooks, 1 818 dwords, 949 high hooks, 818 data patches, 471 bytes, 57 jumps, 31 assembled
  patches. 7 963 land in 1 692 GOG functions (99 % at an identical instruction); by area
  (inferred): adventure 551 functions, battle 305, screens 260, towns 193, computer player 144,
  generator 129, resources 90. About 3 958 distinct handlers.
- **Checked:** the decoded archive with the repo's Rust readers (a throwaway check program, not
  committed); the hook decode against the code it lands in (all 348 `call`-type high hooks land on
  a `call` in `h3hota.exe`, 574 of the 577 function-replacing ones on a function start of
  `scripts/exe.py`'s bounds, the archive hooks on the archive functions); the tools rerun from
  scratch reproduce `hota-map.toml` byte for byte.
- **For T1d:** the decoder (`hota_lod.py`) needs no key from the DLL, only the archive's own
  header; the names are the open part. Show it with the hook reader.
