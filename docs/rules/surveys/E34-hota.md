# E34 — HotA 1.8.1 against SoD: the survey (M1 T1b)

Date: 2026-11-30. Scope: E34 M1 T1b (`docs/epics/E34-hota.md`): every difference of Horn of the
Abyss 1.8.1 from SoD, with its source, domain, owning lane and whether the engine has room for it.
Input, not rules (`README.md`): a fact becomes binding when a building task writes it into the
catalog with its sources and tests. The installation and the reading's map are T1a's
(`E34-installation.md`); this file starts from them.

## 0. Sources, labels and how to read this

| Label | What | Read how |
|---|---|---|
| `dat` | `HotA.dat` (`original-data`, rank 1): HotA's new content as records in the game's layouts and text tables | `docs/lanes/hota/tools/hota_dat.py unpack` into `original-data/hota/dat/` |
| `lng` | `HotA_lng.lod`'s tables against SoD's of the same name (`original-data/extracted/H3bitmap/`), field by field | `docs/lanes/hota/tools/hota_tables.py` into `original-data/hota/tables/` (`diff/<table>.tsv`) |
| `log` | the wiki's cumulative changelog, [Horn of the Abyss (Changelog)](https://heroes.thelazy.net/index.php/Horn_of_the_Abyss_(Changelog)), 1.0.0 to 1.8.1, retrieved 2026-11-30 | through WebFetch, summarised in three parts: **leads**, each re-read at its building (§3) |
| `wiki` | [Horn of the Abyss](https://heroes.thelazy.net/index.php/Horn_of_the_Abyss) (feature list) and topic pages (Slow, Luck, Pathfinding, Logistics, Monk and Zealot, Fly), retrieved 2026-11-30 | WebFetch and search snippets |
| `notes` | HotA's own release notes 1.7.3 to 1.8.1 as GOG ships them ([gogdb](https://www.gogdb.org/product/1718139055/releasenotes)), retrieved 2026-11-30 | WebFetch |
| `dll` | `HotA.dll`'s patch map (`docs/exe/hota-map.toml`, `E34-installation.md` §6): where HotA changes the game's code, by area | the hook reader; a rule the others leave open is read at its handler (M4) |
| `obs` | plain `h3hota.exe` under Wine (T1c; `clients/capture/README.md`, "HotA") | the harness's `hota` recipes |

**Room** (ADR-0006's tiers; per item, a first judgement for E18 and the building lanes, not a
design): **D** data: tier 1 or 2, the engine holds it once a count is a parameter (the
guardrails: town, creature, hero, skill and terrain counts are data); **P** a new primitive:
tier 3, a typed variant the closed set lacks (E18 decides how an extension adds one); **R** a
changed rule of SoD's: an edition's rule (decision 2; E11's shape) switched on by the `hota`
pack; **F** a format or reader; **C** the clients only. **Lane** is the owner at the building
(decision 4): battle, adventure (`h3-adventure`, `h3-heroes`, `h3_map`), town, rmg, ai, client
(the shell and battle screens), map-client.

**Not covered:** HotA's online lobby, ranked play, its editors (map, campaign, template) and its
online-only rules (the epic's decision 7, confirmed at T1d); bug fixes that only remove a crash or a display
fault (they are not rules; the quirks ledger meets them when a rule they touch is built);
interface conveniences that change no rule (§5 lists the screens).

## 1. Content added

All from `dat` (records and names) unless said; abilities from `dat`'s ability text (`monabil0`),
in our words.

### 1.1 Towns (town lane; battle for the sieges)

Three towns: **Cove**, **Factory** and **Bulwark** (added in 1.8.0, `notes`; `HotA.dat`'s town
tables 10 to 12, presumably town types 9 to 11 after SoD's 0 to 8). `HotA.dat` gives each, in the game's own layouts: building costs and dwelling costs
(`casdwcost`, `casspcost`), the build tree and its order (`casdep`, `casdrp`, `casrorder`,
`casbindex`), the town screen's coordinates and art (`cascoord`, `casbldefs`, `casbrdefs`), hordes
(`cashordes`), the Mage Guild's spell chances (`casspells`), the siege's walls and art
(`casbattle`, 648 bytes), the puzzle map's pieces (`caspuzzle`, `caspuzind`) and random names
(`casrndname`). Factory has two level-7 dwellings in one town (`wiki`); Cove's Pirate has two
upgrades (Corsair and Sea Dog, `wiki`). Conflux gains a building, the Vault of Ashes (+1 Firebird
growth; `dat` `firebrdhorde0`, `log`).

**Read at M2 T2b** (`dll`): one function (0x1015A980) fills the game's per-town tables for the new
towns, first a copy of Castle's row each, then each town's own values (Cove from 0x1015ACA1). Native terrain (table at 0x10646234): Cove swamp (0x1015AD94),
Factory Wasteland (0x1015B168), Bulwark snow (0x1015B567); Conflux's becomes Highlands (0x1016BA17,
HT-28). The starting bonus Resource (`new_game_heroes`' switch, rebuilt at 0x1015CA6E): Cove as
Dungeon (sulfur), Factory as Rampart (crystal), Bulwark as Castle (wood and ore). The Altar of
Sacrifice: HotA leaves `altar_dialog_create`'s faction tests alone, so the three have both screens.

**Harvested at M2 T2c2** (`dat`, `dll`, `site`): the three records whole, the Vault of Ashes, the
Taverns. The Sea Dog is the Corsair's upgrade (a chain, E18's L3). Bulwark's walls: `casbattle12` has
2 hit points a part as every town's, 0x1010C160 adds one to each that stands, so 3, 4 with a Castle.
The new towns' moats do Castle's 70. Eight buildings' own effects have no term yet (HTA-STUB-6).

| Item | Room | Note |
|---|---|---|
| 3 towns, their trees, costs, hordes, guilds | D | the town count 9 → 12 is a parameter (guardrail); two level-7 dwellings and a second upgrade are a **P** for the town model unless E09's tree already holds them |
| 3 sieges (walls, art) | D | the siege's geometry per town (E04c) |
| Vault of Ashes (Conflux) | D | a horde building |
| Tavern weights of the 6 new classes per town (`lng` HCTRAITS: 3 new town columns) | D | |

### 1.2 Creatures (battle lane; adventure for the map's monsters)

50 records, ids 150 to 199 (`dat`, the game's 116-byte creature record). SoD's are 0 to 149.

| Ids | Creatures | Abilities (in our words) |
|---|---|---|
| 150 | Cannon | war machine: shoots, hits walls for 0 to 2 |
| 151 | Sea Dog (Pirate's second upgrade) | shoots, no melee penalty, no retaliation, accurate shot |
| 152 | Electric Tower (a siege tower; by its name Factory's) | shoots without range or wall penalty, unlimited shots, ignores Defense |
| 153–154 | Nymph, Oceanid | teleport; immune to ice |
| 155–156 | Crew Mate, Seaman | none |
| 157–158 | Pirate, Corsair | shoots, no melee penalty; Corsair: no retaliation |
| 159–160 | Stormbird, Ayssid | fly; Ayssid: ferocity |
| 161–162 | Sea Witch, Sorceress | shoot, cast after a shot (basic, advanced) |
| 163–164 | Nix, Nix Warrior | ignore 30 % / 60 % of the attacker's Attack |
| 165–166 | Sea Serpent, Haspid | poison; Haspid: revenge |
| 167 | Satyr (neutral) | casts Mirth |
| 168 | Fangarm (neutral) | flies, mind immunity, unlimited retaliations, hypnotises |
| 169 | Leprechaun (neutral) | doubles allies' luck chance, casts Fortune |
| 170 | Steel Golem (neutral) | golem: spell damage −80 % |
| 171 | Halfling Grenadier (Factory; SoD's Halfling 138 becomes Factory's level 1, `wiki`) | shoots, positive luck, shots ignore 20 % of Defense |
| 172–173 | Mechanic, Engineer | breath attack, repair mechanical creatures (10 / 20 HP each) |
| 174–175 | Armadillo, Bellwether Armadillo | none in the text (read at M4) |
| 176–177 | Automaton, Sentinel Automaton | mechanical, explode at death; Sentinel: no retaliation |
| 178–179 | Sandworm, Olgoi-Khorkhoi | move underground, immune to Blind and Stone Gaze; Olgoi: devours corpses for extra strikes |
| 180–181 | Gunslinger, Bounty Hunter | shoot, a pre-emptive shot (once a round / unlimited) |
| 182–183 | Couatl, Crimson Couatl | fly, temporary invulnerability (skipping a turn / without) |
| 184–185 | Dreadnought, Juggernaut | mechanical, heat-stroke attack |
| 186–187 | Kobold, Kobold Foreman | 1 gold a day each |
| 188–189 | Mountain Ram, Argali | Argali: immune to ice, adjacent enemies take +20 % spell damage |
| 190–191 | Snow Elf, Steel Elf | shoot, no melee penalty; Steel Elf: shoots while adjacent |
| 192–193 | Yeti, Yeti Runemaster | recover from negative effects in a round; Runemaster: runes |
| 194–195 | Shaman, Great Shaman | shoot, cast Air Shield; Great Shaman: freezing shot |
| 196–197 | Mammoth, War Mammoth | War Mammoth: +100 % Defense when defending |
| 198–199 | Jotunn, Jotunn Warlord | teleport allies (once a combat / unlimited), slow enemy fliers by 1 / 2 |

New battle animations for them (`dat` `banim87`–`106`: accurate shot, small fireball,
thundercloud, implosion, ray explosion, lightning, death cloud, explosions, repair, eagle eye,
nine runes).

**Room:** the stats and the abilities SoD already has (shoot, fly, no retaliation, poison, golem,
breath, casting, hypnotise, unlimited retaliations, positive luck, immunities) are **D** once the
creature count is a parameter. New primitives (**P**, about 24): teleport, ice and the element
"ice", ignore a share of Attack, revenge, a luck aura, mechanical creatures and their repair,
explosion at death, moving underground, devouring corpses, pre-emptive shots, temporary
invulnerability, heat stroke, gold income from a creature, a spell-damage aura, shooting while
adjacent, recovery from effects, runes, freezing shot, a defensive-stance bonus, teleporting
allies, an aura on fliers' speed, cast after a shot, accurate shot, the Cannon (a fourth war
machine). Room for 50 more ids, and towers of other kinds (Electric Tower), are counts (**D**).

**Harvested at M2 T2c1:** every record; the abilities the game has (teleportation, spell immunities,
poison, a creature's cast, unlimited retaliations, a spell damage share, least luck) in
`h3_harvest::hota`'s gap-fill, the others there as `[[unbuilt]]` with their numbers (HTA-STUB-1 and
-2). **`site`**, HotA's own feature list (`https://h3hota.com/`, in characters 0 to 200 000 the
units, artifacts, banks, objects and skills; no version named), gives chances, durations and counts
the game's texts leave out: M4's first source beside the `dll`.

### 1.3 Heroes and classes (adventure lane, `h3-heroes`; town for the Tavern)

6 classes, ids 18 to 23 (`dat`, 64-byte class records): **Captain**, **Navigator** (Cove),
**Mercenary**, **Artificer** (Factory), **Chieftain**, **Elder** (Bulwark). 59 heroes, ids 156 to
214 (`dat`, 92-byte records): Captain 11, Navigator 8, Mercenary 10, Artificer 9, Chieftain 8,
Elder 9, and four in SoD's classes: Beatrice (Knight), Kinkeria (Witch), Ranloo (Death Knight) and
Giselle (Ranger), who replace Sylvia, Voy, Galthran and Thorgrim by default (Beatrice and
Kinkeria on maps without water; `wiki`). Specialties:
creature 21, skill 19, spell 13, resource 4, a creature upgrade 1 (Bidley, as Gelu's kind), and
**one of a kind SoD lacks (Frederick, kind 8)**. HOTRAITS gains Haart Lich (Lord Haart's undead
form renamed, `lng`); `HeroSpec` a row.

| Item | Room |
|---|---|
| 6 classes, 59 heroes, their specialties of SoD's kinds | D (class and hero counts) |
| Frederick's specialty (kind 8) | P |
| Default bans and replacements (Sir Mullich out for Lord Haart; the four above) | R |

**Read at M2 T2c1** (`dll`): `hero_secondary_offer` puts classes 17, 19, 21 and 23 (the
Elementalist, Navigator, Artificer and Elder) on the magic classes' intervals of 3 and 3 levels
(0x10129C90), which mends the game's Elementalist (ADV-QUIRK-10); Learning (skill 21) is left out of
its draws unless the byte 0x1025F7F4 is set (0x101E6DE0, 0x101E6E10; what sets it: M4, HT-40).

### 1.4 Artifacts (adventure lane; battle for their battle effects)

23 ids (`dat` `art141`–`143`, `art146`–`165`): Diplomat's Cloak, Pendant of Reflection, Ironfist
of the Ogre (renaming or reusing SoD's spare ids 141–143: `lng` artraits), the **Cannon** (146, a
war machine), Trident of Dominion, Shield of Naval Glory, Royal Armor of Nix, Crown of the Five
Seas, Wayfarer's Boots, Runes of Imminency, Demon's Horseshoe, Shaman's Puppet,
Hideous Mask, Ring of Suppression, Pendant of Downfall, Ring of Oblivion, Cape of Silence, Golden
Goose, Horn of the Abyss, Charm of Eclipse, Seal of Sunset, Plate of Dying Light and Sleepkeeper.
More artifact data are in `dat` `artsinfo0` (not yet read).

Room: **D** for the slots, costs and the bonuses SoD's artifacts already grant; **P** for the
effects SoD has no artifact for. **Harvested at M2 T2c1:** fifteen of the 23 whole in terms the
engine has (primary skills, the enemy's morale and luck, resistance, mind immunity, spells at the
battle's start, daily gold); eight not (HTA-STUB-4, named in the pack).

### 1.5 Spells and secondary skills

- **Spell 81, Freezing** (`dat` `spell081`): the Great Shaman's shot (battle; **P**).
- **Interference** (skill 28): the enemy hero's Spell Power −10/20/30 % in battle (`log`;
  battle + adventure; **P** a skill whose effect is on the other side). Banned by default with
  its artifacts and Thorgrim (`log`; **R**).
- **Runes** (skill 29): Bulwark's faction skill (`notes`; its runes, `banim98`–`106`; **P**).
- **Spell research** in the Mage Guild: a spell replaced for a price (`log`, `wiki`; town;
  **P**).
- The secondary skill count 28 → 30 and each class's chances for the two (`lng` HCTRAITS: 2 new
  columns): **D**.

### 1.6 Map objects (adventure lane; rmg for their generation)

From `dat` (names and kinds; effects from `log`, to read at M4):

- **12 creature banks** (bank ids 21–32): Beholders' Sanctuary, Temple of the Sea, Pirate Cavern,
  Mansion, Spit, Red Tower, Black Tower, Ivory Tower, Churchyard, Experimental Shop, Wolf Raider
  Picket, Ruins. **D** where they are SoD-shaped banks (guards, rewards); the Temple of the Sea's
  relic and some rewards may need **P**.
- **7 warehouses** (one per resource): **D**.
- **23 other objects** (`actobj`, `picobj`, `impobj`, `captobj`): Temple of Loyalty, Skeleton
  Transformer, Ancient Lamp, Sea Barrel, Jetsam, Vial of Mana, Seafaring Academy, Observatory,
  Altar of Mana, Colosseum of the Magi, Watering Place, Town Gate, Ancient Altar, Mineral Spring,
  Hermit's Shack, Gazebo, Junkman, Derrick, Warlock's Lab, Prospector, Trailblazer, Trapper Lodge,
  Airship Yard; and the Observation Tower and Cannon Yard. Most are a visit with a reward or a
  trade (**D** on E08's object model); Town Gate (teleport to an allied town), Skeleton
  Transformer, Trailblazer (halves the Wasteland penalty), Airship Yard (**P** each).
- **Boats:** 4 new ship kinds (`ship03`–`06`) and the **Airship** (`airship00`): a vehicle that
  crosses land and water (`wiki`, `log`; adventure; **P**).
- **Monoliths:** more colours of one- and two-way monoliths (`dat`, `lng` Monolith: 16 rows
  renamed); new dwellings (`newdwellings0`) for the new creatures; decorations (`decorobjs0`),
  puzzle pieces (`puzobjs0`), the Border Guard's objects (`borderguard0`). **D**.
- **Prison and Tavern on water** (water heroes start in a boat, `log`): **P**.

**Harvested at M2 T2c3a:** the 27 dwellings (class 17, subclasses 91 to 117), the 12 banks (class 16,
21 to 32) and the 7 warehouses (class 142). **Classes of the others** (`HotA.lod` `objects.txt`):
144 by subclass is `actobj000` to `-012` (Temple of Loyalty to Trapper Lodge), 145 `picobj000` to
`-003`, 146 `impobj000` to `-004`; boats 8 with the Airship 100; one-way monoliths 43 and 44 up to 11,
two-way 45 up to 24 (8, 21 to 24 at sea); border gates 212 with the Quest Gate 1000 and the Grave 1001;
a second Hill Fort (35, 1), Hero Camp (62, 1), Seer's Huts 83 to 7. All stand on HotA's own 69 maps.

**Harvested at M2 T2c3c:** these objects but the Quest Gate and the vehicles; ten are the game's kinds,
the rest `empty` (HTA-STUB-9). `mapeddescr0` (string 7) says in a line what each does. Where M4 reads
(`HotA.dll`; set-up, week's start, visit): Temple of Loyalty 0x1016F920; Skeleton Transformer
0x1016F890; Watering Place 0x1016C480, 0x1016C580, 0x1016FE90; Hermit's Shack 0x1016C0B0, –, 0x1016EE60;
Junkman 0x1016F240; Warlock's Lab 0x1016FE40; Prospector 0x1016C100, 0x1016C500, 0x1016F4C0;
Trailblazer –, 0x1016C540, 0x1016FA70; Trapper Lodge 0x1016C340, –, 0x1016FAF0; Ancient Lamp 0x1016C000,
–, 0x1016EA00; Vial of Mana 0x1016C440, –, 0x1016FD20; Seafaring Academy 0x1016C1D0, –, 0x1016F610;
Observatory –, 0x1016C4C0, 0x1016F390; Altar of Mana 0x1016E5D0; Town Gate 0x1016F9A0; Ancient Altar
0x1016BFE0, –, 0x1016E6C0; Airship Yard 0x1016E240; Hill Fort (35, 1) 0x101990B0, 0x101142D0; Grave
0x10195DEF (set-up; its digging not read); Quest Gate 0x101954DA.

### 1.7 Terrains and battlefields

- **Highlands** (terrain 10) and **Wasteland** (11), with their step costs (`dat` `terrain10`,
  `terrain11`: 100 and 125 a step, less with Pathfinding: 95, 90, 85 and 100, 90, 85). Conflux's
  native terrain becomes Highlands (`wiki`). Adventure; **D** (terrain count, step table) with the
  native-terrain rule a **R**.
- **Battlefields:** Cracked Ice, Dunes and Fields of Glory (`dat` `subterr0`–`2`), and the ship's
  boat and deck fields (`battlefields1`); 9 large and 51 small obstacles (`lobst034`–`042`,
  `sobst091`–`141`, with their hexes). Battle; **D** (E04c's tables), the ship battles **P**.
  **Harvested at M2 T2c3b**: the three fields and their grounds (class 141), 47 obstacles. The rest are
  never drawn: `sobst092` (rough, where HotA draws the game's own types alone), `sobst130` to `-141`
  (no terrain or field; likely left by a battle's own events, M4).
- **Rivers and roads:** HotA's editor offers SoD's kinds (`wiki` Map Editor): nothing new.

### 1.8 Map, campaigns and setup

- **Map sizes H, XH and G** (180, 216, 252; `dat` `mapsize0`, `log`, `dll` 0x1017FE20): the map
  dimensions are parameters (**D**; the pack's `largest_map` since M2 T2c3c); the generator's support
  is the rmg lane's.
- **The event system** (`dat` `event_system0`, `eventsys_extra0`): map-scripted events with
  counters and loops (`log`). Adventure; **P** (E18: the largest new primitive set after the
  creatures').
- **Five campaigns** (Under the Jolly Roger, Terror of the Seas, Horn of the Abyss, Forged in
  Fire, All In; `dat` `campaign20`–`24`, their videos and maps). E20's campaigns; **D** once
  campaigns are built.
- **Setup options:** creature weeks, months and the plague can be turned off (`log`); a town's
  allowed types (`notes` 1.8.0); turn durations as SoD. **R**/**D**.

## 2. SoD's content changed

From `lng` (the numbers in our tables' units) unless said. 35 of `HotA_lng.lod`'s 59 SoD tables
differ (`E34-installation.md` §3); the gameplay ones:

- **Creatures** (CRTRAITS, battle and adventure; **D**; harvested at M2 T2d1): growth, cost and
  map counts — Firebird gold 1500 → 2000, growth 2 → 1; Phoenix gold 2000 → 3000, growth 2 → 1;
  Psychic Elemental gold 750 → 950, Magic Elemental 800 → 1200; Ballista 2500 → 1500 gold. Map
  counts (low–high): Gorgon 12–25 → 8–16, Mighty Gorgon 12–20 → 8–12, Serpent Fly 10–20 → 12–25,
  Dragon Fly 10–16 → 12–20, Basilisk 8–16 → 10–20, Greater Basilisk 8–12 → 10–16, Fire Elemental
  16–25 → 10–20, Psychic 8–16 → 5–12, Magic 8–12 → 5–10, Energy 12–25 → 10–16, Phoenix 4–10 →
  3–8, Sharpshooter 5–12 → 10–16. Fight and AI values of Monk, Naga, Efreet Sultan, Ghost Dragon,
  Scorpicore, Red Dragon, Cyclops King, Lizardman, Lizard Warrior, Faerie Dragon, Firebird changed
  (the computer player's, ai lane). No number of the battle's changes. In code (`dll`): the levels of the Ice, Magma
  and Energy Elementals are their base creatures' (3, 5, 4; BAT-QUIRK-19's fix), the Firebird loses
  its immunity to fire and takes half of a fire spell's damage, the Arch Devil takes 2 luck.
  **101 creatures' ability lines are worded anew; only the Arch Devil's and the Firebird's say
  something else** *(T2d1: the first count, "86 creatures' abilities changed in code", was of the
  words)*. What `log` names beside them (Harpies may stay in place, Faerie Dragons may attack
  instead of casting, shooters may step into a melee) is in code alone, M4's to read. **R** for these.
  **Leads that HotA itself took back** (`log`, 1.3.0 and 1.3.3; the table agrees): the Psychic and
  Magic Elementals' −2 speed, the Imps' and Familiars' +1 hit point, the Orcs' missing melee penalty.
- **Spells** (SPTRAITS, battle; **D** for the numbers, harvested at M2 T2d2, **R** where the formula changes): Fire
  Wall's power 10 → 15; Armageddon 50 → 40 (40 × Spell Power + 30/30/60/120, `log`); the four
  Protections 70/70/50/50 → 50/50/25/25 (damage kept, in percent); Fire and Earth Elemental
  summons 3/4 → 2/3 at advanced and expert. In code (`dll`, T2d2): Forgetfulness
  is a mass spell at Expert, not from Advanced (HTA-STUB-11; Fire and Earth Elemental's 2.5 at
  Advanced too). In code (`log`, `wiki`): Slow at advanced and expert
  is half speed + 1; summoning different elementals in one battle allowed; Dimension Door and Fly
  cannot pass guards; Town Portal and Dimension Door come by the third research (**R**).
- **Secondary skills** (SSTRAITS: the texts of 16 changed: Pathfinding, Logistics, Scouting,
  Mysticism, Ballistics, Eagle Eye, Necromancy, Estates, Tactics, Artillery, Learning, Armorer,
  Intelligence, Sorcery, Resistance, First Aid). From `log`/`wiki`: Logistics 5/10/20 %,
  Pathfinding to 95/90/85 on rough terrain, Intelligence 20/35/50 %, Sorcery 10/20/30 %,
  Mysticism 10/20/30 % of the maximum (at least 5/10/15), Learning 20/40/60 %, Eagle Eye
  30/40/50 %, First Aid's tent raising every creature's HP, Artillery/Ballistics/First Aid
  protecting their machines, Necromancy from all enemies slain, Resistance banned by default.
  Adventure and battle; **R** (the formulas), **D** (the numbers).
- **Artifacts** (artraits: Ballista's cost, two renames; `log`: Boots of Speed +600 and
  Equestrian's Gloves +300 → +400 and +200; Necromancy artifacts 5/10/15/30 %; Cloak of the Undead
  King not assembled by default; Orb of Inhibition and Recanter's Cloak banned by default).
  **D**/**R**.
- **Heroes' starting armies** (HOTRAITS: 147 of SoD's 156 heroes have new low–high counts, harvested at M2 T2d2; `log`:
  every stack and war machine always given). **D**, the "always" a **R**.
- **Classes** (HCTRAITS: Rampart, Castle, Conflux, Inferno, Necropolis, Stronghold, Fortress …
  rows changed in their skill and Tavern weights). **D**. *(T2d2: the columns moved. Every old weight
  is SoD's; new are Interference's, in ten classes, and the Elementalist on the magic classes' offer
  intervals.)*
- **Hero specialties** (HeroSpec: 156 rows' texts; `notes`/`log`: Luna 100 % → 25 %, Dalton,
  Ergon, Astra's spell, Jeremy's and Miriam's skills). **D** where the kind stays, **R** for new
  formulas.
- **Banks** (CrBanks: the Naga Bank pays gems, not sulfur; the Dragon Fly Hive's guards no longer
  upgrade: both harvested at M2 T2d3; `log`: Imp Cache 5000 → 1500 value, the generator's, M7). **D**.
- **Buildings** (harvested at M2 T2d3: 14 costs of `building.txt`, the Behemoth Crag, the
  requirements of the Rampart's, Tower's, Inferno's, Dungeon's and Conflux's upper dwellings in code;
  BldgSpec: 22 special buildings' texts, BldgNeut 4, Dwelling 9; `log`: Elemental Conflux +1 growth to
  every elemental, starting towns with two dwelling levels: M4). Town; **D**/**R**.
- **Objects** (xtrainfo 11, advevent 42, artevent 133, SeerHut 99 → 119 rows; `log`: Mineral
  Spring, Grave, Gazebo, Temple of Loyalty, Cartographer's price 10000, a new Hill Fort beside
  SoD's (levels 1 to 5 only), external dwellings grow only while owned and accumulate, Grotto as an Altar of
  Sacrifice). Adventure; **D**/**R**.
- **Renames** (CrGen1: the four Altars, Crystal Cave, Halfling Hut; harvested at M2 T2d3. TERRNAME's
  Sand and ObjNames' Two Way Monolith are words the clients show from the user's files): **D**.
- **The general and help texts** (GENRLTXT 116, ARRAYTXT 42, Help 159 changed): the clients'
  wording (**C**), read for rules they hint at.

**Read at M2 T2d1** (`dll`): **one start-up routine, 0x10161160** (0x4F00 bytes of code, called once
at 0x100F51E8, after the game's own tables are loaded) reads `HotA.dat`'s records and writes every
change of the game's tables that is no patch. Each table is reached through HotA's own pointer, by a
constant offset, so a search from the game's pointers (`0x6747B0` for the creatures) finds nothing.
Its writes after the records' loader, by pointer:

| Pointer | Table (bytes a row) | What it writes to the game's rows |
|---|---|---|
| 0x10646740 | creatures (116) | T2d1's: 0x1016B6D9 to 0x1016B829; the horde growths at 0x1016291E |
| 0x1064673C | creatures drawn at random (1) | the game's exclusions (0x101616EF to 0x10161791) and the Cannon and the Electric Tower (0x1016B811, 0x1016B81D) |
| 0x106463E0 | heroes (92) | T2d2's: every Resistance but Thorgrim's becomes Interference (skill 26 → 28; 0x1016B78E to 0x1016B7C9); Uland's Wisdom and Deemer's Scouting basic (0x1016B77C, 0x1016B76D); Lord Haart, the knight, in the expansions' games (+0x39, 0x1016B73D); Thorgrim, Galthran and Sir Mullich campaign heroes only (+0x3A, 0x1016B749 to 0x1016B761) |
| 0x106463E4 | hero specialties (40) | T2d2's: Roland's creature the Swordsman (0x1016BC86; as `quirk.content.roland_crusader_specialty`'s fix) |
| H:687FA8, the game's | spells (136) | HTA-STUB-11: Forgetfulness' flags 0x1425 → 0x1445 (0x1016BC77) |
| 0x1064624C | the buildings' requirements (44 × 8 a town) | T2d3's: 0x1016BA3F to 0x1016BC6C (`E34-log.md`, `## M2 T2c2`) |
| 0x10646250 | the town screen's drawing order (44 a town; T2d3: not the map's slots, which are 41) | the clients': Castle's, Inferno's (0x1016B963 to 0x1016B9A1), Conflux's with the Vault (0x1016288D) |
| 0x106462EC | the map's ambient sound by dwelling (4; read by `tile_ambient_sound`'s hook, 0x101951F0) | the clients': 59 to 67 and 73 to 79 (0x1016BC95 to 0x1016BD7B) |
| 0x67DCE8, the game's | heroes (92) | +4, a number no rule reads: heroes 128 to 155 (0x1016BDA7 on) |
| 0x10646204 | the town screens' places (6) | the clients' |

## 3. Rules changed

Leads from `log` (summarised; each re-read against `wiki`, `obs` or `dll` when its lane builds it,
`docs/04-rules-and-sources.md` §2), grouped by lane. `dll` counts the code HotA patches per area
(`E34-installation.md` §6). All **R** unless marked.

**Battle** (`dll`: 305 functions, 1 818 patches):
- shooters choose melee or ranged attacks (a button or Alt); Monk/Zealot and the rest (`wiki`);
- negative luck (−1/−2/−3: 1/12, 1/6, 1/4 halved damage) and luck for creatures without a hero
  (`wiki` Luck); a lucky strike doubles damage on every target hit (read: below);
- the Arrow Tower ignores Defense; Accurate Shot has a distance penalty and no shots behind walls;
- a hit-and-run ban (no retreat in round one after casting, two heroes);
- Shackles of War only between two heroes; Cyclopes attack the gate with allies on it;
- war machines: the Cannon (4–7 damage, 4000 gold, 8 shots, Artillery only), Ballista 1500 gold,
  machines protected from losing over 40 % HP a hit with their skill (**P** the Cannon);
- a 100-round limit on online templates (**R**, online only: not built?);
- the computer's area spells aimed at centres (ai).

**Adventure and heroes** (`dll`: 551 functions, 2 600 patches):
- movement: Logistics and Pathfinding (§2), the two new terrains, Boots and Gloves;
- guarded objects cannot be reached by flying or Dimension Door without the fight;
- new-month creatures never two tiles from others; creature weeks and plague can be off;
- heroes who both die stay out of taverns while others remain; skills offered by Witch Huts and
  Scholars may be refused (**P**, a choice);
- external dwellings: fixed growth, only while owned, accumulating (**R**);
- the Airship and water Taverns and Prisons (**P**, §1.6).

**Towns** (`dll`: 193 functions, 1 005 patches): spell research (**P**); Conflux's Vault of Ashes
and Highlands; building requirements and costs (§2); starting towns with two dwellings.

**Generator** (rmg; `dll`: 129 functions, 478 patches): the 35 `.h3t` templates (`E34-installation.md`
§5) and HotA's generator: zones without towns may be neutral, Conflux zones, one Tavern, Hermit's
Shack, Den of Thieves per zone, guards of blocking treasures at most a third of the zone's value,
the Sanctuary and Ivory Tower never generated, the new objects' values and frequencies, the map
sizes up to G. **R** on E14's `h3-rmg` (M7).

**Computer player** (ai; `dll`: 144 functions, 574 patches): changed fight and AI values (§2),
the new content's valuation, fixes of its loops (M6, on E31's port).

**Setup and end** (`dll` "other" and screens): the default bans (§1.3–1.5), a town's allowed
types, the turn timer as SoD, the gosolo command as a cheat (online only).

**Read at M2 T2e** (`dll`; H: addresses are `h3hota.exe`'s): the rules E35's switch table (§5.2 there)
shares with HotA. The pack lists every rule change by the switch proposed for it (`packs/hota/core.toml`'s
end, HTA-STUB-12); what is not below is a lead still.

- **Luck** (HT-52, confirmed): HotA's own draw (0x10142AF0, called for `melee_strike`'s at H:44151D
  before the test for a hero, so a side without one has luck too). Luck l above 0, at most 3: lucky when
  random(1, 24) <= l, or <= 2 l when the side has a Leprechaun (169). Below 0, at least -3: unlucky when
  random(1, 12) <= -l. A lucky strike no longer adds the base damage (H:4430A3 is skipped) but doubles
  stage 1's whole sum, base and bonuses (0x10137150); an unlucky one halves stage 2's factor
  (0x101479C0, 0.5). The result stands for **every target**: the game's six resets after the first
  one (`stack_shot`, `melee_strike`, `strike_all_adjacent`) are skipped; it is cleared after the strike
  (0x10138210).
- **Double damage** (the Ballista's, the Dread Knight's): the game's, the base damage added; a lucky
  strike doubles that sum too. In an estimate a Ballista whose chance is 100 % counts double. The
  Cannon at Advanced always adds the base once, at Expert twice (0x1014B4E0).
- **Shackles of War** (HT-54, confirmed): with only one hero in the battle the tests for the artifact
  are skipped, for a retreat, a surrender and the computer's retreat (0x1014C910, 0x1014C940,
  0x1014C8E0). The hit-and-run ban was not found yet.
- **Starting armies** (HT-42, confirmed): both draws (88 %, 25 %) are left out (0x101613CC to
  0x101613FA): the second and third entries are always given, a war machine among them.
- **Starting dwellings** (HT-61, confirmed): the draw (30 %) of `town_buildings_setup` is left out
  (0x100F5184): a player's standard town has the second dwelling whenever it has the first, as an
  unowned one has in the game.
- **Map dwellings** (HT-60, confirmed): at a week's refill an owned dwelling's recruits grow by the
  creature's growth without a limit, an unowned one's are set to it (0x10124D80); its guards stay
  three times the growth.
- **Hill Fort** (HT-47): the game's (35, 0) keeps its prices. The second (35, 1) takes twice the
  upgrade's whole price and refuses levels 6 and 7 (0x101990B0, 0x101142D0; HTA-STUB-9).

## 4. The map format, the generator and the computer player

- **Format** (adventure lane, `h3_map`; M3): 0x20 with sub-version 10 (1.8.1's), about 28 bytes
  of HotA fields before SoD's header fields (`E34-installation.md` §5); objects of the new kinds;
  the event system's data. VCMI reads only up to sub-version 3: read from `HotA.dll`'s map loader
  (**F**). The 69 shipped maps are the census. Savegames (sub-version 11) are not E34's.
- **Generator** (rmg lane; M7): §3's list; the templates' text format (`.h3t`).
- **Computer player** (ai lane; M6): §3's list.

## 5. Screens and HD

The client lanes' (M5; **C** unless said):
- HotA's art from `HotA.lod` (`E34-installation.md` §4: 265 `P32F` pictures, 25 `D32F` DEFs, 30
  DEFs with a header-sized frame: new decoders in `h3-assets`);
- the three towns' screens, the new creatures' battle sprites, the new battlefields, the boats and
  airship, the new objects on the map, the larger maps' minimap;
- the shooters' melee/ranged button (`wiki`), the extended quest log (`notes`), new keys
  (`wiki`);
- the animated main menu (`obs`: it animates on HotA's own timer, not the game's clock: T1c's
  trap) and HotA's loading screen (`obs`: it advances with the game's clock);
- HD's features that depend on HotA's content (E29 decision 7): with the screens they draw.

## 6. The count

Every item of §1 to §5 once, a group of like things (the 50 creatures, the 12 banks) as one item
and its new primitives as another: the size M2's refinement cuts the building by. Class: A added,
B SoD's content changed, C rules and format, E screens. Room as in §0.

| Lane | Added (§1) | SoD's changed (§2) | Rules, format (§3, §4) | Screens (§5) | Total |
|---|---:|---:|---:|---:|---:|
| battle | 10 | 4 | 5 | – | 19 |
| adventure | 19 | 9 | 7 | – | 35 |
| town | 5 | 1 | 1 | – | 7 |
| rmg | – | – | 2 | – | 2 |
| ai | – | 1 | 1 | – | 2 |
| client | – | 1 | – | 5 | 6 |
| map-client | – | – | – | 1 | 1 |
| **Total** | **34** | **16** | **16** | **6** | **72** |

By room: D 26, R 24, P 14, F 1, C 7.

| Id | Class | Lane | Room | Item | § |
|---|---|---|---|---|---|
| HT-1 | A | town | D | Cove, Factory and Bulwark: trees, costs, hordes, guilds, names (town count 9 to 12) | 1.1 |
| HT-2 | A | town | P | Two level-7 dwellings (Factory) and a second upgrade (Pirate) in a town's tree | 1.1 |
| HT-3 | A | battle | D | The three towns' sieges (walls, art, Electric Tower) | 1.1 |
| HT-4 | A | town | D | Vault of Ashes (Conflux) | 1.1 |
| HT-5 | A | town | D | The new classes' Tavern weights per town | 1.1 |
| HT-6 | A | battle | D | 50 creature records 150 to 199 with SoD's kinds of ability (creature count to 200) | 1.2 |
| HT-7 | A | battle | P | The new creatures' new abilities (about 22 primitives) | 1.2 |
| HT-8 | A | battle | P | The Cannon, a fourth war machine | 1.2 |
| HT-9 | A | adventure | D | The new creatures on the map: monsters, counts, dwellings (newdwellings0) | 1.2 |
| HT-10 | A | adventure | D | 6 classes and 59 heroes with SoD's specialty kinds | 1.3 |
| HT-11 | A | adventure | P | Frederick's specialty (kind 8) | 1.3 |
| HT-12 | A | adventure | R | Default bans and replacements of heroes | 1.3 |
| HT-13 | A | adventure | D | 23 artifact ids: slots, costs, SoD-shaped bonuses, sets | 1.4 |
| HT-14 | A | battle | P | New artifacts' effects SoD has no artifact for | 1.4 |
| HT-15 | A | battle | P | Spell 81 Freezing (the Great Shaman's shot) | 1.5 |
| HT-16 | A | battle | P | Interference (skill 28), default ban | 1.5 |
| HT-17 | A | battle | P | Runes (skill 29) | 1.5 |
| HT-18 | A | town | P | Spell research in the Mage Guild | 1.5 |
| HT-19 | A | adventure | D | Secondary skill count 28 to 30 and the classes' chances | 1.5 |
| HT-20 | A | adventure | D | 12 creature banks | 1.6 |
| HT-21 | A | adventure | D | 7 warehouses | 1.6 |
| HT-22 | A | adventure | D | Visit-and-reward objects (21 of the 25 others) | 1.6 |
| HT-23 | A | adventure | P | Town Gate, Skeleton Transformer, Trailblazer, Airship Yard | 1.6 |
| HT-24 | A | adventure | P | The Airship and four ship kinds | 1.6 |
| HT-25 | A | adventure | D | Monolith colours, new dwellings, decorations, puzzle pieces, Border Guard objects | 1.6 |
| HT-26 | A | adventure | P | Water Taverns and Prisons (heroes start in a boat) | 1.6 |
| HT-27 | A | adventure | D | Highlands and Wasteland: terrain count, step costs | 1.7 |
| HT-28 | A | adventure | R | Conflux's native terrain Highlands | 1.7 |
| HT-29 | A | battle | D | Three battlefields and 60 obstacles | 1.7 |
| HT-30 | A | battle | P | Battles on ships (boat and deck fields) | 1.7 |
| HT-31 | A | adventure | D | Map sizes H, XH, G | 1.8 |
| HT-32 | A | adventure | P | The event system (map scripting) | 1.8 |
| HT-33 | A | adventure | D | Five campaigns (with E20) | 1.8 |
| HT-34 | A | adventure | R | Setup options: no creature weeks, months or plague; a town's allowed types | 1.8 |
| HT-35 | B | battle | D | Creatures' costs, growths, map counts, values | 2 |
| HT-36 | B | battle | R | Changed abilities: the Firebird's, the Arch Devil's (T2d1: their data; HTA-STUB-10), and what the code changes without a word in the texts | 2 |
| HT-37 | B | battle | D | Spells' numbers (Fire Wall, Armageddon, Protections, elemental summons) | 2 |
| HT-38 | B | battle | R | Spells' changed formulas (Slow, elementals, Armageddon) | 2 |
| HT-39 | B | adventure | R | Adventure spells: Dimension Door, Fly, Town Portal research | 2 |
| HT-40 | B | adventure | R | 16 secondary skills' changed effects | 2 |
| HT-41 | B | adventure | D | Artifacts' numbers, bans, assembly | 2 |
| HT-42 | B | adventure | D | 117 heroes' starting armies; always every stack | 2 |
| HT-43 | B | adventure | D | Classes' skill and Tavern weights | 2 |
| HT-44 | B | adventure | R | Hero specialties' changed formulas | 2 |
| HT-45 | B | adventure | D | Banks' rewards and guards | 2 |
| HT-46 | B | town | R | Buildings' changed effects, requirements, starting dwellings | 2 |
| HT-47 | B | adventure | R | Objects' changed effects (Mineral Spring, Grave, Hill Fort, external dwellings, Grotto ...) | 2 |
| HT-48 | B | adventure | D | Renames (Altars, Crystal Cave, Halfling Hut, ...) | 2 |
| HT-49 | B | client | C | General and help texts | 2 |
| HT-50 | B | ai | D | Fight and AI values | 2 |
| HT-51 | C | battle | R | Melee or ranged attack chosen by shooters | 3 |
| HT-52 | C | battle | R | Negative luck, luck without a hero, a lucky strike on every target | 3 |
| HT-53 | C | battle | R | Arrow Tower ignores Defense; Accurate Shot's limits | 3 |
| HT-54 | C | battle | R | Hit-and-run ban; Shackles of War between heroes; Cyclopes and the gate | 3 |
| HT-55 | C | battle | R | War machines protected by their skills | 3 |
| HT-56 | C | adventure | R | Movement: Logistics, Pathfinding, terrains, Boots and Gloves | 3 |
| HT-57 | C | adventure | R | Guarded objects: no flying or Dimension Door past a guard | 3 |
| HT-58 | C | adventure | R | New-month creatures' placement; weeks and plague switchable | 3 |
| HT-59 | C | adventure | R | Taverns after both heroes die; refusable skills at Witch Huts and Scholars | 3 |
| HT-60 | C | adventure | R | External dwellings: fixed growth while owned, accumulating | 3 |
| HT-61 | C | town | R | Starting towns with two dwellings; Conflux's changes | 3 |
| HT-62 | C | rmg | R | HotA's generator and its 35 templates | 3 |
| HT-63 | C | ai | R | The computer player's changes and the new content's valuation | 3 |
| HT-64 | C | adventure | R | Setup and end: default bans, allowed town types | 3 |
| HT-65 | C | adventure | F | The 0x20 map format, sub-version 10, the new objects' data | 4 |
| HT-66 | C | rmg | D | The generator's map sizes to G | 4 |
| HT-67 | E | client | C | HotA's archives' 32-bit art and DEFs (new decoders) | 5 |
| HT-68 | E | client | C | Three town screens, creature sprites, battlefields | 5 |
| HT-69 | E | map-client | C | Boats, airship, new objects, large maps' minimap | 5 |
| HT-70 | E | client | C | Battle bar's buttons, quest log, keys | 5 |
| HT-71 | E | client | C | Animated main menu, loading screen | 5 |
| HT-72 | E | client | C | HD's features on HotA's content (E29 decision 7) | 5 |

The P items hold about 40 primitives (about 24 the creatures', about 15 the rest's). Counts to make
parameters or confirm (D): towns 9 → 12, creatures 150 → 200, heroes 156 → 215, classes 18 → 24,
artifacts to 166 ids, secondary skills 28 → 30, terrains to 12, spells to 82, war machines 4 → 5,
map sizes to G.

**For E18** (T1d hands these over): (1) the counts above as parameters everywhere (ADR-0006's
guardrails, checked lane by lane); (2) a way for an extension to add tier-3 primitives (the P
items) without a fork; (3) rule hooks for an edition's changed formulas (the R items: luck,
skills, movement, spells, growth); (4) two level-7 dwellings and a second upgrade in a town's
tree; (5) vehicles beyond the boat; (6) map scripting (the event system); (7) the format's
versioning (0x20 sub-versions); (8) a SoD rule that HotA and WoG (ERA) both change is **one
switch with a value per variant** (SoD, HotA, ERA), not a boolean per extension (the wog lane's
inbox note, E35 decision 10; the overlap: negative luck, a lucky strike on every target, Shackles
of War between two heroes, starting towns with two dwellings, accumulating external dwellings).
Handed over at T1d (HTA-Q2) with the epic's decision 3 as corrected: E18 also makes HotA and WoG
playable **together** in one game, so where the two claim the same ids or change the same rule
(the switches of (8) among them) the combination is E18's to settle; ERA's WoG mod already carries
some of HotA's objects (`E35-wog.md` §1).

## 7. After T1d

Settled at M1's checkpoint (HTA-Q2; the epic's decisions 3 and 6 to 9, M2 refined). Still true
for the building:

- `log` was read through summaries (three parts of 227 000 characters): the list in §3 is
  complete enough to size the work, not to build it; each lane re-reads its items.
- Next sources for M4: the `dll` handlers by area (`hota-map.toml`), the wiki's creature and
  object pages, observation on the harness (`hota` recipes).
