# E35 WoG survey: In the Wake of Gods, its builds and its content

Date: 2026-11-30. Scope: E35 increment 1 (`docs/epics/E35-wog.md`). §1 the installed ERA build
(T1a); §2 WoG 3.58f (T1b); §3 the diff (T1c); §4 the features and the fixes (T1d); §5 WoG's
requirements for E18, the switches and the ERA profile (T1e), the content's records (§5.4 to §5.7; T2). Input, not
rules (`README.md`): a fact becomes binding when a task writes it into the catalog with its
sources and tests.

**Sources:** the user's `D:\Heroes3\HoMM 3 WoG`, read only, its WoG part copied into the
gitignored `original-data/wog/era-2.304/` (every copied file's hash and size:
[`E35-wog-era-2.304-files.tsv`](E35-wog-era-2.304-files.tsv)); the user's `D:\Heroes3\HoMM 3
Complete` and the engine's `original-data/extracted/` (SoD's tables) for the comparison;
H3API's addresses as ported in `docs/exe/h3api.toml`. The listings (every archive entry with
its hash, the tables extracted, the option and script maps) stay in `original-data/wog/listings/`.

**Terms.** *ERA* is the ERA Project's assembly (the launcher, `h3era.exe`, `era.dll`, its
plugins and mods); *WoG* is the WoG Team's content inside it (the mods `WoG` and `WoG Scripts`).
*SoD's table* is the copy in Complete's `H3bitmap.lod` (`installation.md` §3). An *option* is a
number of the WoGify dialog (`zsetup01.txt`'s ERM column), as the scripts read it with `UN:P`.

## 1 The installed ERA build (T1a)

### 1.1 Identity

| Evidence | Observed |
|---|---|
| `ERA_Project.ini` | `[Assembly] Version=2.304`; updates from GitHub `ERA-Projects/era-project-eng` |
| `CHANGELOG.md` | the assembly's history, newest "Version 2.304"; at 2.299 "a stable version of the era.dll kernel, 3.9.31, has been restored" (the kernel's version, inferred: `era.dll`'s VERSIONINFO says 1.1990.0.0) |
| `Mods/WoG/mod.json` | "In The Wake Of Gods (Core)", WoG Team, `mod_version` **3.9.20**, priority −4 |
| `Mods/WoG Scripts/mod.json` | "WoG Scripts", WoG Team, 3.9, priority −2, requires `Era Erm Framework` |
| `Mods/Era Erm Framework/mod.json` | Berserker, 3.9.20, priority −4 (ERM's constants and stdlib the scripts load) |
| `h3era.exe` | PE32, 3 801 088 bytes, VERSIONINFO OriginalFilename **`H3WOG.EXE`**, ProductName "…: In the Wake of Gods", FileVersion 3.5; link-time field 1996-02-26 (not a build date); seven sections (below) |
| `h3era HD.exe` | the same with 15 bytes changed (file offsets 0x160 to 0x25C6E0; the HD launcher's copy) |
| `era.dll` | Delphi, 781 824 bytes, linked 2026-10-17, 130 exports |

| File | Bytes | SHA-256 |
|---|---:|---|
| `h3era.exe` | 3 801 088 | `451e208cb2985bca75330f0e3c52f89f9219c0c3701bc6e1f354217890c36181` |
| `h3era HD.exe` | 3 801 088 | `ca47b6406fb064aecacfd4620c3a0de190a4a37d97a313d66e1f9aaf95a9d594` |
| `era.dll` | 781 824 | `ced15e83ddab9b4edf8039cf337341b5810609fbe1f84f3bc1d8ec7d118ea451` |
| `vfs.dll` (1.0.5.29) | 175 616 | `c54a548ceec45623d593af5bc905a6e9cf737bbbe811fb404bd88cb40ab50a25` |
| `patcher_x86.dll` (4.18.3.0) | 497 152 | `357a05216ceac4324b92a4d223ce0f0c9706e287b4bf63da5db22eb5cf288b20` |
| `Mods/WoG/angel.dll` | 44 544 | `6f674825016952915a1230f3d401d4dc197e2b670dffc45c8cf612fdc97102f6` |
| `Mods/WoG/Data/hmm35wog.pac` | 23 122 056 | `5f4f0b602a0841c729cead908f6b1fb756a38cdf68bd815d5164abe5590a8a93` |
| `Mods/WoG Scripts/Data/wog scripts.pac` | 12 335 | `4f12da929114b8483cdfa624a2cffca407e81fbdb9c21a36b2d623d0173e1881` |
| `Mods/list.txt` | 222 | `14f96ccac0a07deb66a160d42ac9ee42b1fbc28d94e699cce79432c3bd57e732` |
| `ERA_Project.ini` | 405 | `cc18266d75688dcfd2852942958dc46cc5354a5a3c9efd9870ea5b681026d9df` |

**The build is a public git tag.** The installation's own updater points to GitHub
`ERA-Projects/era-project-eng` (`ERA_Project.ini`'s `[GitHub]`), and that repository's tag
**`2.304`** (commit `233993be3eea4646b5c9f351e74f0bb51101adf6`, the head of `main` on
2026-11-30) holds `ERA_Project.ini`, `era.dll`, `h3era.exe` and `Mods/WoG/Data/hmm35wog.pac`
byte for byte as installed (checked at T1b): the oracle candidate can be fetched again from it.

**The SoD base is Complete's.** All 291 files of the GOG Complete installation are in the WoG
installation byte for byte (`Heroes3.exe` `aac39e8c…`, the four LODs, `VIDEO.VID`, the maps),
except `SMACKW32.DLL`, which ERA replaced by its own `smackw32.dll` (138 752 bytes). The
installation has 2 284 files; ERA added 1 993 of them (497 MB).

**`h3era.exe` is WoG's executable on SoD 3.2's code, not on Complete's 4.0.** Its first four
sections (`.text`, `.rdata`, `.data`, `.rsrc`) sit at the RVAs and raw sizes of `Heroes3.exe`'s,
but only 6.7 % of `.text`'s bytes are equal at the same offset. Of the 325 functions H3API
names in `docs/exe/h3api.toml`, 290 begin with the same six bytes in `h3era.exe` at **H3API's
(3.2) address** as in `Heroes3.exe` at our (4.0) address; 6 do at the 4.0 address. Three more
sections hold WoG's code and data: `.text` at RVA 0x301000 (0x835FB bytes), `.rdata` at
0x385000, `.data` at 0x387000 (0x21AE12C bytes virtual, 0x2E000 in the file). Consequences:
`docs/exe/map.toml`'s addresses do not apply to `h3era.exe`; H3API's do, and
`scripts/exe_h3api.py`'s region shifts translate them to ours. The 3.2 code in `h3era.exe` is
not encrypted, with WoG's hooks patched into it (a lead for E11's SafeDisc finding, `docs/lanes/
battle/e11-sod32-findings.md`; told to the battle lane's inbox).

### 1.2 What ERA added, and what was copied

| Area | Files | Bytes | Copied | What it is |
|---|---:|---:|:---:|---|
| `Mods/WoG` | 270 | 64 157 971 | yes | WoG's core: archives, plugins, patches, texts, campaigns, templates |
| `Mods/WoG Scripts` | 171 | 14 913 403 | yes | the 92 WoGify scripts, their texts and the dialog's table |
| `Mods/Era Erm Framework` | 9 | 206 020 | yes | ERM's constants and stdlib, required by WoG Scripts |
| `Mods/WoG Fix Lite` | 23 | 38 974 256 | yes | graphics fixes (no table; §1.8), for decision 3 |
| `Mods/list.txt` | 1 | 222 | yes | the active mods in load order (§1.3) |
| ERA's top-level files | 15 | 11 184 059 | yes | `h3era.exe`, `h3era HD.exe`, `era.dll`, `era_camp.dll`, `eramap.dll`, `vfs.dll`, `patcher_x86.dll`, `lua51.dll`, `luajit.exe`, `kubazip.dll`, `libspng.dll`, `ERA_Project.ini`, `CHANGELOG.md`, `README.md`, `LICENSE` |
| `DebugMaps/` | 10 | 1 684 129 | yes | symbol maps of `h3era`, `era`, `eramap`, `vfs`, `angel`, `buttons`, `erm_hooker`, `quest dialog`, `h3wmapedpatch`, `fast upgrade stacks in town` |
| `Help/` | 41 | 26 222 472 | yes | `wog features.html`, `ERM-Help.chm`, ERA's manual and changelogs, `DEP_tutorial`, FizMiG 2.6s (a SoD mechanics guide) |
| the 16 other mods | 457 | 119 593 927 | no | community mods (§1.3), out (WOG-Q1); 11 listed, 5 installed but not listed (Advanced Classes Mod, Difficulty Mod, Mixed Neutrals, Quick Savings, Secondary Skills Scrolling) |
| `Tools/` | 579 | 145 774 566 | no | ERA's modding tools (ERM editor, def tools, ExeBuilder, …) |
| `_HD3_Data/`, `HD_*.dll`, `HW_*.dll`, `_HD3_.dll`, `HD_Launcher*` | 394 | 60 091 081 | no | HD Mod (E29's) |
| `HotA_RMGTemplates/`, `HotA_settings.ini` | 6 | 5 318 243 | no | HotA's (E34's) |
| `h3wmaped*.exe`, `h3wcmped.exe`, `zdraw.dll`, the C runtimes, `DPWSOCKX.DLL`, `w95inf*.dll`, `default heroes3.ini`, `_MM_Data/`, `Data/hd_*.p32` | 17 | 9 394 146 | no | the map and campaign editors, runtimes, the launcher's files |

In all 560 files (159 MB: those 540 and Complete's `EULA/`, 20 files) under `original-data/wog/era-2.304/`, re-stageable as
`original-data/wog/era-2.304.tar` (the WoG mods and ERA's files) and `era-2.304-extra.tar`
(Era Erm Framework, WoG Fix Lite). The hashes of the whole installation and of Complete's are
kept beside them (`install-era-2.304.sha256`, `install-complete.sha256`).

### 1.3 The mods and their order

ERA loads the mods named in `Mods/list.txt`; **the lower a mod is in the list, the higher its
priority** (ERA's changelog: "The lower the mod is in the list, the higher its priority is"):
a file in a lower mod hides the same name in a higher one; within a mod, files in folders beat
those in zip archives (ERA's manual). The user's list, top (lowest) to bottom:

| # | Mod | Tables it adds | ERM scripts | Plugins | In E35 |
|---:|---|---|---:|---:|---|
| 1 | WoG | §1.5 | 58 (campaigns only) | 27 + 33 patches | yes |
| 2 | Era Erm Framework | — | 4 | 0 | as WoG Scripts' dependency |
| 3 | Easy Cheats | — | 1 | 0 | no |
| 4 | BattleQueue | — | 0 | 1 | no |
| 5 | Spells Description | `spdescr.txt` | 0 | 1 | no |
| 6 | Unleashed Editor | — | 0 | 0 | no (editor) |
| 7 | Game Enhancement Mod | 4 of its own | 13 | 14 | no |
| 8 | WoG Scripts | `zsetup01.txt` (hides WoG's), `znpc00a.txt` | 92 | 0 | yes |
| 9 | WoG Fix Lite | two object lists (loose) | 0 | 0 | decision 3 |
| 10 | TrainerX | 2 of its own | 5 | 1 | no |
| 11 | ERA Scripts | 11 of its own | 87 | 0 | no (Algor and Archer30's options 281 to 795) |
| 12 | 10SSkills | — | 0 | 1 | no |
| 13 | AMER_HumanAI | — | 8 | 1 | no |
| 14 | Enhanced Henchmen | — | 2 | 0 | no |
| 15 | Random wallpaper | 1 (loose) | 0 | 1 | no |

No other mod hides a WoG or SoD table, but ten add scripts or plugins that run in every game:
**the installed game as it starts is not WoG alone.** An observation in it (T1b's question
whether experiments can be played) needs a mod list of WoG, Era Erm Framework and WoG Scripts
(and what decision 3 keeps), in a copy of the installation (decision 6).

### 1.4 The archives

| Archive | Format | Entries | By type |
|---|---|---:|---|
| `Mods/WoG/Data/hmm35wog.pac` | LOD 200 | 925 | 474 DEF, 336 MSK, **78 TXT**, 25 PCX, 12 FNT |
| `Mods/WoG/Data/era_InterfaceAssets.pac` | LOD 200 | 79 | 65 DEF, 8 BMP, 6 PCX |
| `Mods/WoG/Data/campaigns_data.pac` | LOD 200 | 25 | 18 PCX, 7 H3C |
| `Mods/WoG/Data/wog_HotaObjects.pac` | LOD 200 | 20 | 10 DEF, 10 MSK (HotA's) |
| `Mods/WoG/Data/wog_HotaCreatureBanks.pac` | LOD 200 | 34 | 17 DEF, 17 MSK (HotA's) |
| `Mods/WoG Scripts/Data/wog scripts.pac` | LOD 200 | 2 | **2 TXT** |
| `Mods/WoG Fix Lite/Data/*.pac` (9) | LOD 200 | 3 164 | DEF, MSK, PCX, 1 PAL |
| `Mods/WoG/Data/wog.snd`, `wog_objects.snd` | SND | 25, 24 | WAV |
| `Mods/WoG/Data/wog.vid` | VID | 8 | 6 BIK, 2 SMK |
| `Mods/WoG/Data/noMenuSmk.vid` | VID | 1 | SMK (48 bytes) |
| `Mods/WoG/Data/wog_lang.zip` | ZIP | 51 | 44 JSON (texts) |
| `Mods/WoG/Data/wog_png_data.zip`, `wog_main_menu_localization.zip`, `Mods/WoG Scripts/Data/wog scripts.zip`, WoG Fix Lite's two | ZIP | 40, 100, 61, 1 596 + 26 | PNG |
| `Mods/WoG/Data/zvs/resres.zip` | ZIP | 542 | ZVS's dialog resources (BMP, GIF, AVI, …) |

`h3_formats::lod` reads all 15 `.pac` archives (every entry inflates to its size; names are
printable ASCII, kind 200) and `h3_formats::text` parses all 80 TXT entries (18 725 records):
nothing for the battle lane's inbox there. **Not read by the engine's crates: ZIP.** It matters
only if the harvest takes texts from `wog_lang.zip` (the loose `Mods/WoG/lang/*.json`, 52
files, hold the same kind of texts as plain files); T1d decides.

Loose data files the game reads beside the archives: `Data/objects/wog_objs.txt`,
`wog_HotaObjects.txt`, `wog_HotaCreatureBanks.txt` (ERA's object lists: a count, then one
template per line in `Objects.txt`'s format; 13, 10 and 15), `Data/MapEdPatch/*.txt` (the
editor's lists, among them `newobj.txt`: the objects of class 63), `Data/zvs/Lib1.res/` (ZVS's
dialog library), `Data/Scripts/*.lua` (ERA's Lua core), and the 19 HD-format random map
templates in `_HD3_Data/Templates/` (E14's or E30's to look at).

### 1.5 The text tables

`hmm35wog.pac`'s 78 tables: **39 equal SoD's byte for byte, 14 change SoD's, 25 are new**; the
18 SoD tables it lacks are read from `H3bitmap.lod` unchanged (*corrected at T2a2*: SoD's 71 less the 53 WoG carries; 32 was 71 − 39; AB's `H3ab_bmp.lod` holds no table name SoD's lacks). `wog scripts.pac` adds two: its
`zsetup01.txt` hides WoG's (§1.3) and `znpc00a.txt` is new. Compared field by field with
`h3_formats::text`'s rules, whitespace-only differences left out.

**The 14 changed tables:**

| Table | Rows SoD → WoG | What changes |
|---|---|---|
| `crtraits.txt` | 185 → 232 | **47 creatures added**: nine 8th-level creatures (Supreme Archangel to Sacred Phoenix), the Ghost, four Emissaries, four Messengers, Gorynych, War Zealot, Arctic and Lava Sharpshooters, Nightmare, Santa Gremlin, the nine Commanders twice (Paladin to Astral Spirit), Sylvan Centaur, Sorceress, Werewolf, Hell Steed, Dracolich. **Centaur and Centaur Captain: Shots 0 → 12.** 104 Ability Texts rewritten. No other number of an existing creature changes |
| `cranim.txt` | 185 → 232 | the 47 creatures; Air Elemental's, Storm Elemental's and Crystal Dragon's walk or flight times; the Arrow Tower's row filled |
| `artraits.txt` | 144 → 171 artifacts | **141 to 143** (SoD's unused Diplomat's Suit, Mired in Neutrality, Ironfist of the Ogre) become Magic Wand, Gold Tower Arrow, Monster's Power (slots changed); 144, 145 placeholders `-1`, `-2`; **146 to 160** new (Axe of Smashing, Mithril Mail, … Dragonheart, Gate Key); **161 to 170** placeholders (`Helmet #161` …). Badge of Courage's description. *Reader note:* artifact 152's description (Bow of Seeking) spills into three one-field records under the engine's reader; T1c checks WoG's own reader on it |
| `artevent.txt` | 144 → 171 | the new artifacts' texts; 140 to 143 changed; an empty second field on every row |
| `sptraits.txt` | 92 → 215 | 123 rows added (a "WoG Spells" section of placeholders); Protection from Water and from Earth named in full; **Resurrection's Necropolis guild chance 10 → 0**; Anti-Magic's and Slayer's descriptions |
| `sstraits.txt` | 30 → 30 | Estates' and Artillery's descriptions (Artillery: a defending hero aims the arrow towers) |
| `restypes.txt` | 8 → 8 | resource 7 "Abandoned" → **"Mithril"** |
| `objnames.txt` | 232 → 232 | class 40 named "Decorative Object"; class 63 (Pyramid) renamed "Object": WoG's objects are class 63's subtypes |
| `Rmg.txt` | 883 → 1 193 | 310 rows added to the generator's object table, none changed |
| `Rand_trn.txt` | 185 → 185 | the generator's obstacle table (`E14-generator.md` §2): 108 rows widened from 234 or 235 fields to 255, scores changed in 246 columns |
| `genrltxt.txt` | 765 → 766 | eight texts (the attack and shot hints, the hate, regeneration and fear messages: rows 37, 38, 297, 369 to 372, 729), one row added; an empty third field on every row |
| `arraytxt.txt` | 270 → 270 | the army size words 174 to 200 carry their ranges ("Few" → "1-4") |
| `randtvrn.txt` | 354 → 354 | 256 tavern rumours replaced |
| `credits.txt` | 3 → 3 | texts |

**The 26 new tables** (25 in `hmm35wog.pac`, `znpc00a.txt` in `wog scripts.pac`; the column names
are the tables' own header rows):

| Table | Records × fields | Columns, content |
|---|---|---|
| `crexpbon.txt` | 919 × 15 | stack experience's bonuses: `Mon` (creature, −1 to −7 for a level, −8 for every creature: §5.7), `B` (bonus code letter; 36 codes), `Mod` (`+`, `%`, `=`, …), `R0` to `R10` (the value at each rank), `Comments`; 198 distinct `Mon` |
| `crexpmod.txt` | 29 × 7 | `Creature Type`, `Exp Mult.`, `Upg. Mult.`, `Full R10 Exp`, `Max % per Battle`, `R11 Exp`, `Comment` (per level and per creature) |
| `zcrexp.txt` | 654 × 1–2 | `Comment`, `Message Text`: the ranks' names (Basic, Novice, …) and the experience screen's texts |
| `znpc00.txt` | 1 091 × 1–3 | the Commanders' texts in sections (spell names, ability hints and popups with their formulas, the extra skills AT+ DF+ HP+ DM+ MP+ SP+, the master skills) |
| `znpc00a.txt` (WoG Scripts) | 1 088 × 1–3 | the same for Enhanced Commanders (option 51) |
| `znpc01.txt` | 156 × 2 | a Commander's name and biography per hero |
| `zcrtrait.txt` | 232 × 25 | `crtraits.txt`'s layout; equal to WoG's `crtraits.txt` but in 2 rows; **the creature table WoG plays** (§3.1) |
| `zcrbank.txt` | 86 × 29 | creature banks: `Adventure Object`, `Level`, `Chance`; Fight (four count–creature pairs, `Upgrade`), `Combat Value`; Reward (the seven resources, `Creatures`, the artifacts `Treasure` `Minor` `Major` `Relic`); Analysis (`Overall Value`, `Reward / Difficulty`, `Difficult / Easiest`) |
| `zdwell8.txt` | 19 × 8 | the 8th-level dwellings: per town a `Type` and a `Num` row over `Pos 1` to `Pos 7` |
| `ztbuild.txt` | 406 × 13 | town demolition per building: `Building Type`, the six resource bonuses, `Fight Value to Break`, `AI Value to Break`, `Cost to Break (in Gold)`, `Dependance on other building`, `Hero Experience to break`, `Army Hit Points to break` |
| `ztcommn.txt` | 5 × 5 | demolition's common parameters: demolitions per day, the cost of the next, lost hero movement, the Grail's dismantling |
| `ztbatle.txt` | 20 × 6 | `Type`, `x`, `y`, `level`, `ABS/rel`, a gold cost: battle positions with a dwelling's cost (to read at T1c) |
| `zghost.txt` | 12 × 3 | per creature (−1 all others) `K`, a percentage of damage, and a comment: the Ghost's |
| `zsetup00.txt` | 311 × 1–2 | the WoGify dialog's numbered texts (ERA's dialog takes its texts from `Lang/wog scripts.json`'s keys instead) |
| `zsetup01.txt` | 19 (WoG) / 233 (WoG Scripts) × 12 | **the WoGify dialog's rows** (§1.6) |
| `zobjcts.txt`, `zaobjts.txt`, `zeobjts.txt` | 1 593, 1 470, 1 579 × 1 | object templates in `Objects.txt`'s format (a count, then nine fields a line): 1 592, 1 469, 1 578 templates against SoD's 1 326 |
| `zcrgn0.txt`, `zcrgn1.txt` | 105, 109 × 1 | creature dwellings' numbers and names |
| `zsphinx0.txt` | 419 × 1–3 | the Sphinx's riddles and answers |
| `zmess00.txt` | 345 × 1 | WoG's messages |
| `zeditr.txt`, `zcmpedtr.txt` | 885, 163 × 1–2 | the map and campaign editors' texts |
| `zcmpmus.txt` | 49 × 1 | campaign music names |
| `zredits.txt` | 255 × 1 | WoG's credits |

### 1.6 The WoGify options and the scripts

**The dialog** (`zsetup01.txt`, WoG Scripts' copy): 231 rows over six pages (29, 44, 44, 44,
28, 42), **216 option numbers** (a choice of several items shares one: 5, 101, 229).
Columns: `Comment`, `Script`, `Page`, `Group`, `Item`, `State` (on by default: 93 rows), `MP`
(93), `ERM` (the option number), `Text`, `Hint`, `PopUp` (keys into `Lang/wog scripts.json`).
`Script` is, by the scripts' headers ("ERM script 48", "script65"), **classic WoG 3.58's
script number** (`scriptNN.erm`): 73 numbers; 44 rows have 0 (no classic script). ERA renumbered the files: classic 25 (map options) is ERA's
`53 wog - map options`, classic 48 (enhanced secondary skills) ERA's `30 …`; some options were
split out of classic 25 into scripts of their own (131, 145, 174, 186). T1c matches the two
numberings.

**What reads an option:** 182 of the 216 are read by a script's `UN:P` (the number, or a
`!#DC` constant from the script, `9000 wog - consts.erm` or Era Erm Framework's `9999 era -
consts.erm`). Of the 34 no script names: 111 to 130 (20, the map rules) are read in a loop by
`77 wog - map rules`; **2, 5 to 10, 136, 149, 170, 171, 239, 253, 742 and 902 are read by no
script**: WoG's or ERA's code (T1c). The scripts also read 17 numbers the dialog does not show
(24, 25, 63, 77, 169, 179, 180, 182, 185, 187, 240, 244, 783, 879, 901, 904, 905; 904 and 905
are ERM's error switches).

**The 92 scripts** (`Mods/WoG Scripts/Data/s`; 44 with an `.ert` text file; `pic/` 26
pictures): the number a script's header names for itself (`Option NNN` or `scriptNN`; a
header may name its classic number, its option or both) and the options it reads.

| Script | `.ert` | Header names | Options read |
|---|:---:|---|---|
| `1 wog - cheat menu` | yes | 77 | 77, 903–905 |
| `2 wog - commander sanctuary` | yes | 76 | 3, 76 |
| `3 wog - secondary skill text` | yes | 2, 71 | 23, 35, 58, 71, 75, 102–103, 190–191, 201–218 |
| `4 wog - summon elementals` |  | — | 74 |
| `5 wog - enhanced war machines 3` |  | 73 | 73 |
| `6 wog - random hero` |  | — | 72 |
| `7 wog - enhanced artifacts` |  | 71, 75 | 71, 193, 219 |
| `8 wog - death chamber` |  | — | 36, 68, 70, 235 |
| `9 wog - custom alliances` | yes | 69 | 69 |
| `10 wog - new battlefields` |  | 68 | 68 |
| `11 wog - neutral town` | yes | — | 67, 133 |
| `12 wog - commander witch huts` |  | — | 51, 66, 904–905 |
| `13 wog - monolith costs` |  | 65 | 65 |
| `14 wog - tobyn's scripts` | yes | — | 36, 54–55, 67, 73, 75, 188–191, 193–194, 201, 203–204, 904 |
| `17 wog - protection from the elements` |  | 61 | 61 |
| `18 wog - forgotten shrine` | yes | — | 60 |
| `19 wog - piercing shot` |  | — | 59 |
| `20 wog - espionage` | yes | — | 58 |
| `21 wog - neutral units` | yes | 53 | 3, 53, 57, 70, 231–232, 235, 900 |
| `22 wog - metamorphs` |  | 56 | 56 |
| `23 wog - enhanced war machines 2` | yes | 55 | 50, 55, 900 |
| `24 wog - enhanced war machines 1` | yes | 0 | 3, 54, 900 |
| `25 wog - dungeon of the dragonmaster` |  | 53 | 53 |
| `26 wog - mirror of the home-way` |  | 52 | 52 |
| `27 wog - enhanced commanders` |  | 51 | 3, 51, 186 |
| `28 wog - enhanced monsters` | yes | 50 | 50, 900 |
| `29 wog - henchmen` | yes | — | 49, 218 |
| `30 wog - enhanced secondary skills` | yes | 48 | 201–214 |
| `31 wog - creature relationships` | yes | — | 47 |
| `32 wog - berserker flies` |  | 46 | 46 |
| `33 wog - castle upgrading` |  | 45 | 36, 45, 113 |
| `34 wog - emerald tower` | yes | 44 | 36, 44, 900 |
| `35 wog - obelisk runes` |  | 43 | 43 |
| `36 wog - garrisons` |  | 42 | 42 |
| `37 wog - battle extender` |  | 41 | 41 |
| `38 wog - first money` |  | 40 | 40 |
| `39 wog - hero specialization boost` |  | 37, 67 | 3, 39 |
| `40 wog - karmic battles` |  | 54 | 38 |
| `41 wog - rebalanced factions` | yes | 37 | 37, 39, 50, 67, 103, 188–189, 191, 198–199, 202–203, 205, 210, 216 |
| `42 wog - mithril enhancements` | yes | — | 36 |
| `43 wog - mysticism skill enhancement` |  | — | 4, 35 |
| `44 wog - cards of prophecy` | yes | — | 34, 207 |
| `45 wog - living scrolls` |  | — | 33 |
| `46 wog - summoning stones` | yes | 32 | 32 |
| `47 wog - treasure chest 2` | yes | 31 | 31, 33, 193 |
| `48 wog - adventure cave` | yes | — | 30 |
| `49 wog - chest` | yes | 29 | 29 |
| `50 wog - school of wizardry` | yes | 1 | 28 |
| `51 wog - spell book` | yes | — | 27 |
| `52 wog - artificer` | yes | — | 26, 36, 71, 102 |
| `53 wog - map options` | yes | 1, 25 | 3, 23, 25, 34, 37, 100, 105–106, 146–148, 150–164, 166–168, 172–173, 175–178, 180, 182–183, 193, 197, 220–224, 226–228, 234, 236–238, 241, 243, 246–247, 249, 900 |
| `54 wog - enhanced dwelling hint text` |  | 24 | 24 |
| `55 wog - sorcery skill enhancement` | yes | 23 | 23, 783 and a loop variable |
| `57 wog - freelancers guild` | yes | 21 | 21 |
| `58 wog - week of monsters` |  | — | 20, 35, 134–135, 200, 234 |
| `59 wog - masters of life` |  | — | 19, 67 |
| `60 wog - alms house` | yes | — | 18 |
| `61 wog - potion fountains` | yes | 17 | 17 |
| `62 wog - battle academy` | yes | 1 | 16 |
| `63 wog - mysterious creature dwelling` | yes | 15 | 15 |
| `64 wog - altar of transformation` | yes | 14 | 14 |
| `65 wog - tavern gambling game` | yes | — | 13 |
| `66 wog - living skull` | yes | — | 12 |
| `67 wog - palace of dreams` | yes | 11 | 11, 36 |
| `68 wog - magic mushrooms` | yes | 10 | 110, 904 |
| `69 wog - market of time` |  | 109 | 109, 195 |
| `70 wog - junk merchant` | yes | — | 108 |
| `71 wog - fishing well` | yes | 7 | 3, 107 |
| `72 wog - hourglass of asmodeus` | yes | 6 | 106 |
| `73 wog - bank` |  | — | 36, 105 |
| `74 wog - arcane tower` | yes | — | 104 |
| `75 wog - secondary skills boost` | yes | 3 | 103, 215–218, 900 |
| `76 wog - artifact boost` | yes | 2 | 102 |
| `77 wog - map rules` |  | 1 | 67, 101, 230, 900, 904 and a loop variable |
| `78 wog - wogify` |  | 0–3 | 1, 3, 11–18, 21, 26–32, 44, 52, 60, 63, 70, 76, 104, 107–110, 137–143, 165, 176–177, 195–196, 219, 226–227, 229, 234, 236–238, 241–243, 248, 252, 900–901, 904–905 |
| `131 wog - towns start without forts` |  | 131 | 131, 144 |
| `132 wog - treasure chests more gold` |  | 132 | 132 |
| `133 wog - dwellings have upgraded creatures` |  | 133 | 133 |
| `145 wog - no cartographers` |  | 145 | 145 |
| `169 wog - towns may be renamed` |  | 169 | 169 |
| `174 wog - universal creature upgrades` |  | 174 | 174 |
| `186 wog - choose commander class` |  | 186 | 186 |
| `187 wog - heroes may be renamed` |  | 187 | 187 |
| `192 wog - transfer owner` |  | 192 | 0, 192, 879 |
| `240 wog - warlord banner quick options` |  | 240 | 240, 900 |
| `244 wog - hero list reordering` |  | 40 | 244 |
| `245 wog - creatures level 7th only gain half experience` |  | 245 | 245, 900 |
| `250 wog - life without towns` |  | — | 250 |
| `251 wog - no free neutral joining` |  | — | 251 |
| `742 wog - creatures without wog abilities` |  | 742 | 900 |
| `9000 wog - consts` |  | — | — |
| `9000 wog - stdlib` |  | — | 24–25, 36, 106, 169, 179–180, 182, 185, 187, 240, 244, 904–905 and a loop variable |

### 1.7 The code: plugins and binary patches

WoG's code outside `h3era.exe`'s own sections: ERA's DLLs at the top (§1.1), `Mods/WoG/angel.dll`
(Delphi, 2019), the plugins in `Mods/WoG/EraPlugins` and the binary patches in its `AfterWoG`
folder. A name ending in `.off` is switched off. The kind is read from the name only; T1c reads
what each does. *Debug map*: a `.dbgmap` of the same name in `Mods/WoG/DebugMaps` (17) or
`DebugMaps/` (10): symbol names, a reading aid.

| Plugin | On | Bytes | Linked | Language | Debug map | Kind (by name) |
|---|:---:|---:|---|---|:---:|---|
| `Assembly_MainPlugin.era` | yes | 394 752 | 2026-11-08 | C/C++ | yes | the assembly's own |
| `Combat_BattleReplay.era` | yes | 93 184 | 2026-10-15 | C/C++ | yes | battle replay |
| `ERA_DwellingsExtender.era` | yes | 142 336 | 2026-11-06 | C/C++ | yes | dwellings (the 8th level) |
| `ERA_JsonOverrides.era` | yes | 177 664 | 2026-11-06 | C/C++ | yes | JSON overrides of the tables |
| `ERA_LocaleManager.era` | yes | 182 784 | 2026-11-06 | C/C++ | yes | languages |
| `ERA_RuntimeServices.era` | yes | 354 304 | 2026-11-06 | C/C++ | yes | ERA's services for scripts |
| `ERA_SystemOptionsExtension.era` | yes | 244 224 | 2026-11-08 | C/C++ | yes | ERA's options dialog |
| `Extended Object Limits.era` | yes | 94 720 | 2026-08-30 | C/C++ | | object limits |
| `Interface_EnhancedCreatureInformation.era` | yes | 163 840 | 2026-11-07 | C/C++ | yes | interface |
| `Interface_MainMenuAPI.era` | yes | 303 104 | 2026-11-08 | C/C++ | yes | interface |
| `Objects_CommonHotaObjectsPack.era` | yes | 118 272 | 2026-10-22 | C/C++ | yes | HotA's objects (out) |
| `Objects_CreatureBanksExtender.era` | yes | 165 376 | 2026-10-23 | C/C++ | yes | creature banks |
| `Objects_WoGObjectsExtender.era` | yes | 111 104 | 2026-10-04 | C/C++ | yes | WoG's objects |
| `RMG_CustomizeObjectProperties.era` | yes | 455 680 | 2026-11-09 | C/C++ | yes | the random map generator's objects |
| `XXL.era` | yes | 100 352 | 2026-11-06 | C/C++ | yes | XXL maps |
| `game bug fixes extended.dll` | yes | 155 648 | 2026-11-08 | C/C++ | yes | **bug fixes** (decision 3) |
| `artefact merchant fix.dll` | yes | 43 008 | 2010-09-28 | C/C++ | | **a bug fix** (decision 3) |
| `wog native dialogs.era` | yes | 280 064 | 2026-11-06 | C/C++ | yes | WoG's dialogs |
| `wog patcherizer.era` | yes | 56 832 | 2012-07-27 | C/C++ | | WoG's patching |
| `erm_hooker.era` | yes | 123 392 | 2025-01-13 | Delphi | top | ERM's hooks |
| `buttons.era` | yes | 24 064 | 2025-01-13 | Delphi | top | interface |
| `pandora's api.era` | yes | 88 064 | 2018-01-13 | C/C++ | | Pandora's Box for scripts |
| `quest dialog.era` | yes | 69 632 | 2020-10-21 | C/C++ | top | interface |
| `receiver pa.era`, `receiver qu.era` | yes | 47 616 each | 2018-01-13 | C/C++ | | script receivers |
| `credits_unlink.dll` | yes | 41 984 | 2022-08-01 | C/C++ | | interface |
| `all war machines in blacksmith.dll.off` | **off** | 52 224 | 2011-11-21 | C/C++ | | a rule change |

**`AfterWoG`'s binary patches** (33; 13 to 472 bytes): **on (21):** `ai sod radius`, `dl buttons
fix`, `enable next hero button`, `enable town info`, `fix erm ca b2 command`, `fix erm check
syntax`, `fix erm ss a command`, `fix erm tr r roads`, **`fix towers damage`**, `mp3 44khz
patch`, `no erm he f redraw`, `no erm ow r redraw`, `no erm scripts turning off`, `no hota maps`,
`no memory and hdd checks`, `no multiplayer notes`, `remove black screens`, `restore advmap quick
stats panel switching`, **`skeleton transformer fix`**, `view mage guild without spellbook`,
`zvslib` (324 bytes). **Off (12):** `always summon ship`, `disable dracolich block`, `dismiss last
stack`, `display primary skills over 99`, `inferno gates teleports to any town`, `no gifts from
allies`, `no load game confirmation`, `no real time trigger`, `no secondary skills limit`, `one
slot combo arts`, `quick battle no retreat question` (no `.bin`), `transfer last stack`. The
names in bold, `ai sod radius` and the off rule changes are decision 3's candidates; the rest are
interface, ERM or platform patches by their names.

`Mods/WoG/EraEditor/` (2 DLLs) patches the map editor: out. `Mods/WoG/Maps/` holds the eight HC
campaigns (`.h3c`) with 58 ERM scripts in their resources and `zutorial.tut`: campaigns are a
non-goal.

### 1.8 In the installation, not WoG

- **HotA's** inside the WoG mod: `wog_HotaObjects.pac`, `wog_HotaCreatureBanks.pac`, their two
  object lists, `Objects_CommonHotaObjectsPack.era`, the patch `no hota maps` (out: E34's).
- **WoG Fix Lite** (Grossmaster, 2.30.0): nine graphics archives (3 164 DEF, MSK, PCX, PAL
  entries), two PNG zips, two object lists; no text table. Copied for decision 3: its object
  lists change templates, nothing else here is a rule.
- **The community mods** (§1.3) and the five installed but unlisted ones; **HD Mod** (E29);
  `Tools/`; the editors.
- **Documentation, the survey's sources** (`Help/`): `wog features.html` (WoG's features as its
  team described them), `ERM-Help.chm` (ERM's reference), ERA's manual and its ERA II and ERA III
  changelogs, `DEP_tutorial`, FizMiG 2.6s (a SoD mechanics guide, also a source for the base
  game's lanes).

### 1.9 Leads for T1b to T1d

- **`h3era.exe` descends from classic WoG's `H3WOG.EXE`** (its VERSIONINFO, §1.1): T1c can diff
  3.58f's executable against it section by section, both on SoD 3.2's code, and read WoG's
  hooks through H3API's addresses. Whether 3.58f's executable is SafeDisc-protected (the epic's
  risk) is T1b's question; ERA's is not.
- **The dialog's `Script` column** gives each option its classic script; T1c matches the 3.58f
  scripts (`scriptNN.erm`) to ERA's renumbered files through it and the headers (§1.6).
- **The 14 options no script reads** (§1.6) and the plugins' rule changes are the code's part of
  the feature list; `game bug fixes extended.dll`, `artefact merchant fix.dll` and the AfterWoG
  fixes are decision 3's.
- **The data a later `wog` pack harvests** is in `hmm35wog.pac` (§1.5) and `wog scripts.pac`;
  ERA's JSON overrides (`ERA_JsonOverrides.era`, `Mods/WoG/lang/`) may change values at run time:
  T1c checks whether any JSON in the WoG mods sets a gameplay value.
- **Observation** needs a copy of the installation with the mod list cut to WoG (§1.3).
- **For the rmg lane, later** (no action now): WoG's `Rmg.txt` (+310 objects), `Rand_trn.txt`
  (rescored) and the 19 HD templates in `Mods/WoG/_HD3_Data/Templates`.

## 2 Sourcing (T1b)

### 2.1 The sources and their licences (2026-11-30)

The rule for all of them (decision 7, WOG-Q2): **read for facts only**, as `Heroes3.exe` under
ADR-0009 amendment 3; findings in our own words and numbers, with file, function and address
names as pointers; no code copied, translated or ported.

| Source | What it is | Licence as found | Use |
|---|---|---|---|
| [`ERA-Projects/era-project-eng`](https://github.com/ERA-Projects/era-project-eng) | ERA's packaged build, 306 commits, tags per release; tag `2.304` = the user's installation (§1.1). Compiled `h3era.exe`, DLLs, the mods, data, tools; **no source code**. Author and coordinator daemon_n | MIT, "Copyright (c) 2023 ERA-Projects": not taken to cover the bundled work of the WoG team, Berserker, Baratorch (HD Mod) or 3DO | the oracle candidate; data and scripts read; gameplay data harvested later under Q13's rule (decision 6) |
| [`ethernidee/era`](https://github.com/ethernidee/era) (with `ethernidee/vfs`, `ethernidee/b2`; ported to modern Delphi in `ethernidee/era-modern`) | ERA's engine, `era.dll`, in Delphi: ERM, the mod loader, the LOD manager ("based on … WoG Sources by ZVS" in `Lodman.pas`'s header), the game's records (`Heroes.pas`); by Alexander Shostak (Berserker, EtherniDee); about 950 commits | **none** (no licence file, no statement) | read for facts (T1c, T1d): where ERA changes WoG |
| [`GrayFace/wog`](https://github.com/GrayFace/wog) | WoG **3.59 alpha** in C++ (`T1`, `Lua`, `Data`, `Mods`, `Build`; 138 commits, last pushed 2018-05-18): the WoG source as released and continued by GrayFace (sergroj); needs a clean 3.58 install to run; its executable `WogT1.exe` | **none** | read for facts: WoG's own code (the receivers in `erm.cpp`, the hooks), as a guide to 3.58f's and `h3era.exe`'s WoG sections |
| WoG 3.58f (October 2004) | the last classic release: an installer onto an existing SoD or Complete installation ("a full WoG package (3.58f)", all patches from 3.51 included, per [maps4heroes](https://maps4heroes.com/heroes3/in_the_wake_of_gods.php); also listed on ModDB) | WoG's own terms, unknown here | catalogued at T1b as ERA was at T1a, once the user installs it |
| `Help/wog features.html`, `ERM-Help.chm`, ERA's manual (§1.8) | documentation | as the package | read as sources (labelled) |

**Status:** catalogued from its package (§2.2 to §2.7); not installed (§2.7).

### 2.2 The package and its identity

The user downloaded the full package `allinone_358f.exe` (39 772 669 bytes, SHA-256
`4b65bcde8fc087d2e682a7abdde3e7a4bfd68162e2d4608779e91ce6f234bee4`), a self-extractor, and
unpacked it beside a fresh copy of Complete in `D:\Heroes3\HoMM 3 WoG 358f` (its 291 Complete
files equal Complete's: the installer wrote nothing). Copied to the PC's
`original-data/wog/3.58f/package/`; every file's hash in
[`E35-wog-3.58f-files.tsv`](E35-wog-3.58f-files.tsv) (the package's 14, then the 283 non-asset
files inside the parts).

| Part | `INFORM.TXT`'s name | Archive bytes | Files | Bytes unpacked |
|---|---|---:|---:|---:|
| `main1.wog` | Common Graphics (obligatory) | 9 597 423 | 2 396 | 26 732 545 |
| `main2.wog` | Main Part (obligatory) | 5 835 575 | 511 | 17 303 445 |
| `main3.wog` | Creatures in Battle (obligatory) | 7 075 256 | 43 | 20 536 574 |
| `main4.wog` | Localized Part (obligatory) | 5 178 224 | 618 | 10 480 607 |
| `main5.wog` | Background Music (optional) | 2 773 071 | 7 | 2 801 039 |
| `main6_optional.wog` | Animated H3 Objects (optional) | 1 038 225 | 135 | 9 334 891 |
| `main7_optional.wog` | Animated Trees (optional) | 818 929 | 135 | 1 255 026 |
| `main8_optional.wog` | Battle Decorations (optional) | 266 123 | 16 | 719 245 |
| `Video_short.wog` | Video [Short] (obligatory) | 6 845 809 | 16 | 7 293 097 |

The parts are RAR archives. **`unrar` tests all nine as intact; `unar` (The Unarchiver) fails on
entries of `main2` and `main4`** (an old RAR method it lacks), which looks like corruption but
is not. `Install.exe` is "WoG InstallShield v 2.65" (Delphi; the same file as the package's
updater `H3wUpd.exe`, SHA-256 `f740d573…`), driven by `lang.txt` and each part's scripts.

### 2.3 What an installation does

Each part carries `ACTION.TXT` (the steps), `H3BITMAP.TXT` and `H3SPRITE.TXT` (files to insert),
`INFORM.TXT` and `INSTMULT.TXT`. The installer works on the game's own folder:

- **It inserts files into the game's `Data/H3bitmap.lod` and `Data/H3sprite.lod`**, in part
  order (a later part's file replaces an earlier one's): 87 into the bitmap LOD (43 BMP, **38
  TXT**, 4 H3C, 2 FNT), 2 591 into the sprite LOD (DEF, MSK and 1 739 `.msg`, a WoG mask kind).
  ERA's `hmm35wog.pac` repackages these as an archive of its own.
- **It unpacks loose files** (`UNRA`): `data/` (739 files: `data/s` 178 with the scripts,
  `data/zvs/lib1.res` 468 and `cmp.res` 72, ZVS's dialog library; `data/p`; `data/Text
  Resources Copy`, copies of the stack experience and dialog tables with two how-to texts), the
  executables (`h3wog.exe`, `zvslib1.dll`, `h3wmaped.exe`, `h3wcmped.exe`, `h3wupd.exe`,
  `IFC20.dll`, `unrar.dll`), `maps/` (the tutorial and *Cave of Gerfrex*; the four campaigns go into the bitmap LOD),
  `Documentation/` (ERM 3.56 to 3.58 references, **`patch358f_hard_coded_changes.txt` and
  `patch358f_script_changes.txt`**, network and map-maker notes), `WoG Features.htm`, `mp3/`.
- **It backs up and deletes** the old WoG files (`CMPC`, `DELL`: `*.erm`, `*.txt`, … into
  `backup/`) and **writes the registry** (`Software\New Life of Heroes\Heroes of Might and Magic
  III\3.5`: the game's options and `AppPath`), Start-menu icons.
- `UNR2` writes `H3blade.exe` and the four AB files (`h3ab_bmp.lod`, …) only if missing: in
  the package they are **1-byte placeholders**; no original game file is bundled.

### 2.4 The executable

| File | Bytes | SHA-256 | Identity |
|---|---:|---|---|
| `h3wog.exe` | 3 440 640 | `ccb44ccf40806bde24fd119c7b4cc8caeaaac2b2f2c8839276ce6c446a882450` | VERSIONINFO as `h3era.exe`'s: OriginalFilename `H3WOG.EXE`, FileVersion 3.5, link-time field 1996-02-26 |
| `zvslib1.dll` | 2 932 224 | `d373b51037873555972268af091939983819df243ce862b88ec0fa7ab2a6138d` | "zvs library #1", WoG Team, 2004.9.23.810, linked 2004-09-23 |

**`h3wog.exe` and ERA's `h3era.exe` share the base byte for byte:** the first `.text` and
`.rdata` are equal in every byte, `.data` in 99.7 % (SoD 3.2's code with WoG's hooks, §1.1:
290 of H3API's 325 functions match there as in `h3era.exe`, and all 325 are equal between the
two at their 3.2 addresses). **WoG's own code differs:** its `.text` at RVA 0x301000 is 0x7E366
bytes in 3.58f and 0x835FB in ERA (4.6 % equal at the same offset: rebuilt, functions moved);
`.data` 0x2191CD4 against 0x21AE12C bytes virtual; `.rsrc` 40 960 against 327 680 bytes in the
file. T1c matches the two WoG sections function by function (§3.3).

### 2.5 The tables

The 38 tables 3.58f inserts into `H3bitmap.lod` (no table is loose in `data/`), compared with
SoD's and with ERA's (§1.5), byte for byte and then ignoring whitespace-only fields:

| Against | Equal | Differ | Absent there |
|---|---:|---:|---:|
| SoD's | 0 | 10 (`artevent`, `artraits`, `cranim`, `crtraits`, `genrltxt`, `objnames`, `randtvrn`, `restypes`, `sptraits`, `sstraits`) | 28 (WoG's own) |
| ERA's | 21 | 14 (`artevent`, `crexpbon`, `crtraits`, `genrltxt`, `objnames`, `sptraits`, `zaobjts`, `zcrexp`, `zcrtrait`, `zeobjts`, `zmess00`, `znpc00`, `zobjcts`, `zsetup01`) | 3 (`crtrait0`, `zamptext`, `zelp`) |

So **ERA alone changed** `arraytxt`, `credits`, `Rmg.txt`, `Rand_trn.txt` (3.58f leaves them
SoD's) and added `sptraits.txt`'s 123 placeholder rows (3.58f has SoD's 92 rows, changed);
`artraits`, `cranim`, `randtvrn`, `restypes` and `sstraits` are 3.58f's as ERA ships them.
3.58f's `zsetup01.txt` (the WoGify dialog, the same eleven columns with the texts inline: 239
rows) **does not parse under the engine's reader**: a quoted field is never closed (66 quotes).
T1c compares the 14 field by field (§3.1).

### 2.6 The scripts

`data/s`: **`script00.erm` to `script77.erm`** (78; 71 with an `.ert`), `Usage358.txt`, 28
pictures. ERA's dialog names 73 classic numbers in its `Script` column (§1.6); of 3.58f's 78,
**0, 22, 24, 62, 63 and 77** are not among them, and ERA's dialog names one, **253**, that
3.58f does not have. T1c pairs each classic script with ERA's renumbered file (§3.2: ERA keeps 0,
24 and 77 as files its dialog does not name).

### 2.7 Does it run

**Not installed.** The installer failed on the user's Windows 10 (a Complete 4.0 copy) and
Windows 7 (SoD 3.2) after its notice to set the system language and location to English and
the USA, with both systems so set (the user, 2026-11-30). The parts are intact (§2.2). The
installer looks for the game in the registry (`Software\New World Computing\Heroes of Might and
Magic…`; its message "cannot find a WoG or SoD record in your Registry") and logs to a
`WOGLOGS` folder in the game's folder: a GOG installation or a copied folder may lack that
record (a guess, not checked). **A manual installation** is possible from §2.3: unpack the parts,
insert the listed files into copies of the two LODs (`h3_formats::lod::build` writes LODs),
copy the loose files. Whether 3.58f must run (observation in it) follows from the oracle's
choice at T1d.

## 3 The diff (T1c)

WoG 3.58f (§2) against ERA 2.304 (§1), each against SoD where it changes SoD's tables. The
listings (every changed field, the script pairs, the function match, the hook tables, the
patches decoded) and the scratch tools that made them are in the PC's
`original-data/wog/listings/` (`t1c-listings.tar`), out of git. Sources read for facts only
(decision 7): the released WoG source `GrayFace/wog` (its `T1` folder: the source files' numbers,
the hook tables' layout, the creature table's loader) and the header of ERA's
`Tools/ScriptsToEra260` (in the installation, not copied). **Addresses:** both executables
carry SoD 3.2's layout below WoG's sections (H3API's addresses, §1.1), written `S:` + six digits
(no `0x`: `check-exe-map` reads every `0x` + six digits as a GOG `Heroes3.exe` address); WoG's
own sections (from 0x701000) are each build's, written `0x`.

### 3.1 The tables

**WoG's records end at CRLF only.** A bare LF is part of a field: the multi-line texts of
`zcrexp`, `znpc00`, `zmess00`, two Ability Texts in 3.58f's `crtraits` and `zcrtrait` (Sylvan
Centaur, Hell Steed) and 3.58f's `zsetup01` PopUps. The engine's reader also ends a record at a
bare LF and splits them: §1.5's counts for `zcrexp` (654), `znpc00` (1 091) and `zmess00` (345)
are such splits; by CRLF ERA has 457, 258 and 242 records. 3.58f's `zsetup01` reads only without
quoting (fields at TAB, records at CRLF: 242 records, 239 rows with an option number). The diff
below reads every table by CRLF.

**Which table the game reads** (the two executables share the base, so both do the same):

- **Creatures: `ZCrTrait.txt`, never `crtraits.txt`.** WoG's loader (3.58f 0x710D80, ERA
  0x7117CA; the source's `LoadCrTraits`) copies `ZCrTrait.txt` over SoD's name `crtraits.txt`
  (S:675514) and then calls SoD's loader (S:47ABC0), for a WoG map and an SoD map alike (both
  branches name `ZCrTrait.txt`). `crtraits.txt` in WoG's archive is not what WoG plays.
- **Objects:** the game reads `ZObjcts.txt` (a data patch writes `ZObj` over SoD's
  `objects.txt`), the random map generator `ZAObjts.txt` (its push at S:5366FB is patched);
  `ZEObjts.txt` is named only by WoG's map editor (`h3wmaped.exe`).
- **3.58f's three tables ERA lacks:** `crtrait0.txt` (an older creature table, 199 rows) is named
  by neither executable; `zamptext.txt` (campaign map names) and `zelp.txt` (help and rollover
  texts) are interface tables both executables name.

**The 14 tables, 3.58f → ERA, field by field:**

| Table | Records | What ERA changes |
|---|---|---|
| `zcrtrait.txt` (played) | 232 / 232 | the 133 Ability Texts below, and **numbers**: Sorceress Fight Value 200 → 800; Santa Gremlin Fight Value 500 → 300, AI Value 200 → 300, Growth 1 → 16; Lord of Thunder Spells 24 → 0 |
| `crtraits.txt` (not played) | 232 / 232 | 133 Ability Texts rewritten ("Immune to Champion charge bonus." → "Immune to jousting bonus.", "Flies." added, …); no number. Its numbers are the same in both builds; 3.58f's `zcrtrait.txt` differs from it only in the Sorceress' Fight Value (200), ERA's only in the Santa Gremlin's and the Lord of Thunder's values |
| `crexpbon.txt` | 921 / 919 | **two bonuses removed:** Fearless at rank 5 for the Sacred Phoenix (158) and the Gorynych (168); 8 comments (Antichrist renamed Hell Baron) |
| `znpc00.txt` | 261 / 258 | the Commander's regeneration text: 50 HP a turn → "20 % of HP or 100 HP, whichever is higher"; artifact titles in braces; 3 trailing placeholder rows dropped |
| `sptraits.txt` | 92 / 215 | 123 placeholder rows; texts only: Anti-Magic ("protects and dispels negative spells", levels 1 to 4, "can be dispelled", duration the hero's power), Slayer (Fire Birds added to its list), Protection from Fire (two texts reworded). No number |
| `zobjcts.txt` (game) | 1 563 / 1 592 templates | +29: 22 monsters (class 54, subtypes 160 to 191), Two-Way Monoliths subtypes 9 to 15; WoG's Two-Way Teleport moves from subtype 7 to 8, all terrains |
| `zaobjts.txt` (generator) | 1 416 / 1 469 | +53: class 63 subtypes 29 to 74 (46), the 7 monoliths; 8 changed (allowed terrains; Seer's Huts' subtypes 0 → 3, 1 → 4; the teleport) |
| `zeobjts.txt` (editor) | 1 557 / 1 578 | names lowercased; 30 decorations moved from classes 207/208 to 40, 126, 158, 161; a new one in class 130; 58 templates' allowed terrains changed; +13 monsters, +7 monoliths |
| `objnames.txt` | 232 / 232 | class 40 named "Decorative Object"; 207 and 208 (Dirt Hills, Grass Hills) named again (3.58f blanks them: its editor's decorations are class 208) |
| `genrltxt.txt` | 765 / 766 | the attack and shot hints' damage format (rows 37, 38, 297); "kills:" added |
| `zcrexp.txt` | 460 / 456 | 4 trailing placeholder rows (a number, no text) dropped |
| `artevent.txt` | 171 / 171 | "Town of Plenty" → "Cornucopia" |
| `zmess00.txt` | 242 / 242 | one line break |
| `zsetup01.txt` | 239 / 231 rows | below |

**The WoGify dialog.** ERA moved the texts into JSON keys and redid the layout (Page, Group, Item:
3.58f lists most items in order with Item `-1`, ERA numbers each position; 174 rows). 3.58f has
224 options, ERA 216:

- **3.58f only (17):** the scripts ERA dropped, 22 (Monster Mutterings), 62 (Split Decision), 63
  (Passable Terrain); the interface options of classic 24, 25 and 05: 24, 25, 169, 179 to 182,
  184, 185, 187, 225, 233, 240, 244 (ERA keeps 24, 169, 187, 240 and 244 as scripts outside the
  dialog, §3.2).
- **ERA only (9):** 172, 197, 224, 249 (bans of an artifact or spell), 250 (Life Without Towns),
  251 (No Free Neutral Joining), 252 (level 1 and 2 scrolls replaced), 253 (Maximum Commander
  Skills), 742 (Experience Without Abilities).
- **A default changed:** 124 (heroes get the 9th and 10th skills) on → off, in both single and
  multiplayer.
- **3.58f's PopUp names each option's author and script, or "(hard coded)"**: 0 to 10, 900, 902
  and 903 are hard coded (§3.3), every other option names its classic script (170 names two).

**Against SoD.** 3.58f changes the ten SoD tables of §2.5 as ERA does (§1.5) except: `crtraits`
(Pikeman and Halberdier get a text; the Centaurs' Shots 0 → 12, as in ERA: the one number of an
existing creature either build changes), `genrltxt` (five rows: the anger, regeneration and fear
messages, not the hints), `sptraits` (Protection from Water and Earth named in full,
Resurrection's Necropolis chance 10 → 0; no placeholders), `objnames` (Pyramid → "Object", Dirt and
Grass Hills blanked). ERA alone changes `arraytxt`, `credits`, `Rmg` and `Rand_trn` (§2.5).
`ztbatle.txt` (equal in both, §1.5's "to read at T1c"): fourteen rows, one per creature level 1 to
7 and upgraded, with a battle position (all zero: relative to the castle's entrance) and the gold
to leave the dwelling, per creature (40 to 800, upgraded 50 to 1 000).

### 3.2 The scripts

**ERA's number is 78 − the classic number** for every classic script it keeps (75 of 78; the
header's title and the options agree for each pair). **Removed:** 22 (Monster Mutterings), 62
(Split Decision), 63 (Passable Terrain). **ERA's own (17):** 131, 145, 169, 174, 186, 187, 240,
244 split out of classic 25 (map options); 132, 133, 245 out of classic 00 (WoGify); 192 out
of 64 (Transfer Owner); 250, 251, 742 new; `9000 wog - consts` and `9000 wog - stdlib`
(libraries). §2.6's "0, 24, 77 missing" are ERA's 78, 54 and 1, which its dialog does not name.

**How much changed.** The commands (`!!`, `!?`, `!#`, `!$` up to `;`) of each pair, two coarse
measures: the similarity of the command sequences and the overlap of the numbers in them.

| Class | Classic scripts |
|---|---|
| kept (both ≥ 0.85; 5) | 08 Junk Merchant, 13 Tavern Card Game, 15 Mysterious Creature Dwelling, 60 Forgotten Shrine, 77 cheat menu |
| edited (21) | 00, 07, 10, 12, 17, 18, 25, 26, 27, 28, 29, 30, 32, 37, 42, 47, 58, 59, 67, 69, 76 |
| rewritten (49) | the other 49; 23 of their ERA headers say "rewritten" (daemon_n, Archer30, igrik and others, 2022 to 2024) |

The measures are syntax-sensitive: ERA's dialect (`ZVSE2`, named variables and constants) and
`ScriptsToEra260` (a PHP converter: numbered `SN:G` labels and non-3.58 function numbers to
named labels and functions, such as 77001 to 77016 to ERA's event names) lower them without a
rule changing. "Rewritten" says the commands differ, not that the rules do: T1d reads each pair
for its rules. Sizes: 3.58f 78 scripts, 26 945 commands; ERA 92, 27 950. 3.58f's own change
notes against 3.58e are `Documentation/patch358f_script_changes.txt` and
`patch358f_hard_coded_changes.txt` (T1d's sources).

### 3.3 The code

**Where WoG's code lives:**

| | 3.58f | ERA 2.304 |
|---|---|---|
| WoG's sections in the executable | `h3wog.exe`: `.text` 0x7E366 bytes, 1 395 functions | `h3era.exe`: `.text` 0x835FB, 1 501 functions |
| Calls hooked in SoD's base (the source's `Callers`: site, original target, WoG function) | 328 entries, 326 sites | 341: the same 326 sites and 13 more |
| Data patches in the base (`Accessers`: site, value, length) | 351 | at the same 351 sites, and a second table of 164 |
| WoG's DLL | `zvslib1.dll` (dialogs) | the same code: 90 bytes differ, nine archive names (`h3sprite.lod` → `hmm35wog.pac`) |
| ERA's code | — | `era.dll`, `vfs.dll`, `patcher_x86.dll`, `angel.dll`, 25 plugins, 21 binary patches (§1.7) |
| Scripts | 78 | 92 |

ERA's 13 new call sites: S:419EA8, S:4472F8 (near H3API's
`H3CombatCreature::CanCastSpellAtEmptyHex`), S:44C15C, S:4CE132, S:4EDCC5, S:4EDEAF, S:55543B,
S:556FAF, S:557493, S:589190, S:589259, S:58C6E9, S:5A223D; 67 of the 341 sites lie within
0x600 bytes of an H3API-named function (the map's reach for this build).

**The function match.** Each function normalised: nops and WoG's call tracing dropped (3.58f's
`STARTNA`/`RETURN` calls, nop'd in ERA), WoG's own addresses and the stack frame's offsets made
tokens, SoD's addresses kept (the base is shared); paired by equal bodies, then by the most
similar body among functions sharing SoD references. 3.58f's tracing passes `file × 10⁶ + line`,
so its 856 traced functions carry their source file (the released source's numbering); an
untraced function counts with the file before it.

| Source file (3.58f) | Functions | Identical | Close (≥ 0.9) | Changed | Gone | ERA added nearby |
|---|---:|---:|---:|---:|---:|---:|
| `erm.cpp` (ERM) | 224 | 86 | 82 | 37 | 19 | 11 |
| `monsters.cpp` (creature abilities) | 249 | 143 | 44 | 42 | 20 | 7 |
| `common.cpp` | 208 | 159 | 26 | 10 | 13 | 35 |
| `crexpo.cpp` (stack experience) | 145 | 69 | 53 | 10 | 13 | 53 |
| `npc.cpp` (Commanders) | 80 | 53 | 23 | 3 | 1 | 2 |
| `_B1.cpp` (hooks, saving) | 59 | 36 | 14 | 5 | 4 | 3 |
| `service.cpp` | 51 | 33 | 10 | 2 | 6 | 15 |
| `herospec.cpp` (hero specialties) | 41 | 26 | 15 | 0 | 0 | 9 |
| `casdem.cpp` (town demolition) | 34 | 11 | 14 | 8 | 1 | 6 |
| `womo.cpp` (WoG's objects) | 30 | 12 | 12 | 5 | 1 | 1 |
| `ai.cpp` | 26 | 18 | 8 | 0 | 0 | 2 |
| `sound.cpp`, `wogsetup.cpp`, `anim.cpp`, `artifact.cpp`, `string.cpp`, `txtfile.cpp`, untraced | 68 | 39 | 18 | 6 | 5 | 25 |
| the runtime library after WoG's objects | 180 | 23 | 11 | 32 | 114 | 134 |

**WoG's own objects (1 215 functions, 478 KB): 685 identical (106 KB), 319 close (222 KB), 128
changed (126 KB), 83 gone (24 KB); ERA adds about 170 functions there.** The runtime library
at the section's end is mostly a different build (114 of its 180 functions unmatched). A "close" pair differs, in the samples read, by saved
registers, the tracing's leftovers, an added argument or the line number passed to the error
reporter; "changed" pairs are where T1d looks for rule changes. The ratio measures code shape,
not behaviour.

**The options the code reads.** The options live in one array in WoG's data (3.58f 0x830818,
ERA 0x2771920). Read directly at a fixed address: in 3.58f slots 0 to 10 and 901 to 905 (and a few slots
past 776 that may be other variables), in ERA 0 to 6, 9, 10 and 900 to 906 (the source names them: 0 the 8th-level dwellings, 1 the towers'
experience, 2 and 10 leaving troops, 3 Commanders off, 4 town demolition off, 5 WoGification, 6
Commanders hired, 7 and 8 dwellings accumulating creatures and guards, 9 Sylvan Centaurs, 900 and
901 stack experience, 902 leaving artifacts, 903 cheats off, 904 and 905 ERM's errors, 906
experience gain off). **No direct read of 7 and 8 in ERA's section**: where ERA reads them is
T1d's (a plugin, or a read the scan misses). ERA's options 136, 149, 170, 171, 239 (scripts 20,
36, 01 in 3.58f), 253 and 742, which no ERA script names (§1.6), go to T1d too: the scripts'
loops over `UN:P(optionId)` or ERA's code.

**ERA's binary patches** (`AfterWoG/*.bin`: a count, then address, length, bytes) decoded in the
listings. Among those on: `fix towers damage` writes three bytes in SoD's battle code,
`skeleton transformer fix` six bytes of WoG's data, `ai sod radius` nine nops in a WoG function
(from `erm.cpp`), `view mage guild without spellbook` two in SoD's town code. **`game bug fixes
extended.dll` names 120 hook handlers in its debug map** (double damage of the Ballista and the
Dread Knight, the Phoenix's resurrection, the Succubus' charm, the Inferno Commander, the
Shackles of War, the AI's quick battle, the Dracolich's block, …): decision 3's list for T1d.
The other plugins' debug maps name few hooks (`wog native dialogs` 76, the generator's plugin 26).

**ERA's JSON** (§1.9): only `wog_RMG_CustomizeObjectProperties.json` (118 numbers: the random
map generator's objects' values, densities, zones) and `wog_CreatureBanks.json` (41: the banks'
values and densities) set numbers, for the rmg lane later. The creature, artifact and object
JSON (`Mods/WoG/lang/en/WoG_*_Original.json`) hold names and descriptions that override the
tables' texts at run time.

### 3.4 What it means for T1d

- **The two builds share** SoD's base with WoG's hooks (every 3.58f site), the dialog library,
  most of WoG's own code (69 % of its bytes identical or close) and the tables' numbers except
  `zcrtrait` (four creatures' values), `crexpbon` (two bonuses) and the object lists.
- **The gameplay differences sit** in the scripts (49 rewritten, 3 removed, 17 added), ERA's
  additions (13 hooks, about 170 functions, the plugins, the patches, the 120 fixes) and the
  changed functions of `erm.cpp`, `monsters.cpp` and `casdem.cpp`.
- **Texts that announce a rule change in ERA:** Anti-Magic, Slayer against Fire Birds, the
  Commander's regeneration.
- **For a later harvest:** WoG's tables by CRLF; the creatures from `zcrtrait.txt`; 3.58f's
  `zsetup01.txt` without quoting.

## 4 The features and the fixes (T1d)

Every WoG feature (the core and each WoGify option) and every ERA fix, with the facts the
checkpoint needs: what it does, the lanes it touches, its sources, its difference between the
builds, its random draws, a size and a proposed class. Read for facts only (decision 7): the
features in our own words, no text of theirs.

**Sources.** `Help/wog features.html` (the WoG team's feature guide, 2004; **byte-identical** to
3.58f's `WoG Features.htm`, so it describes 3.58f, not ERA's changes); the dialog's texts (3.58f's
`zsetup01.txt`, ERA's `Lang/wog scripts.json`) compared option by option; each script's header
(ERA's carry their own change notes since 2004); **ERA's `CHANGELOG.md`** (4 924 lines; its WoG
and `game bug fixes extended.dll` entries, about 150 bullets for the plugin alone) — read now,
as T1c left it; T1c's listings (the script pairs, the function match, the hooks, the patches).
`ERM-Help.chm` (ERM's reference) and the wiki are not needed at this level: they come in with
each feature's build.

**Columns.** *Lanes*: BAT battle, ADV adventure, TWN town, AI, CLI the clients (interface).
*Draws*: the script's random-draw sites (`VR…:R`, ERA's random functions), 3.58f/ERA; `code`
for the core (its draws are WoG's code's, to read at the build). *3.58f → ERA*: T1c's class of
the script pair (kept, edited, rewritten; §3.2) with what the headers, the changelog and the
dialog say changed; "text changed (r)" where the dialog's description of the option differs
(word similarity r below 0.9). *Size*: S one task, M a few tasks, L an increment, XL more;
a script's size is shared by its options. *Class* (decision 3's terms): **WoG rule** (the WoG
team's content), **ERA rule** (a rule ERA added or changed), **ERA fix** (ERA fixes a bug of SoD's
or of WoG's), **slip** (a bug `faithful` would keep), **interface** (no rule: the clients), **out**
(cheats, ERM, ERA's platform, crashes).

### 4.1 The core

The hard-coded part: WoG's code in the executable (its source files, §3.3) with the core
switches of the dialog's page 0. Every entry is in both builds unless said.

| Feature | What it is | Options | Data | Code (3.58f file: changed in ERA) | Lanes | 3.58f → ERA | Draws | Size | Class |
|---|---|---|---|---|---|---|---|:---:|---|
| **Stack experience** | Stacks earn the hero's battle experience, ranks 0 to 10; each rank adds statistics and the creature's own abilities from a table; merged stacks average; the computer's stacks by a formula and a difficulty; neutral stacks optional (231) | 900 (on), 229, 245, 742 (ERA), 906 (gain off), 231 | `crexpbon.txt` (919 rows), `crexpmod.txt`, `zcrexp.txt` | `crexpo.cpp`: 145 functions, 10 changed, 13 gone, 53 added nearby: the most rewritten core file | BAT ADV TWN AI | Fearless at rank 5 removed for two creatures (§3.1); ERA's fixes of the rank, overflow, merging and the computer's losses on upgrades and exchanges (§4.3); the 50 % rule for level 7+ an option of its own (245) | yes (the abilities' chances) | XL | WoG rule |
| **Commanders** | A hero's personal creature-hero: one per hero, hired in a town (1000 gold, option 6), nine classes by town (each a passive ability and a spell), six primary skills of five levels (four chosen), 15 secondary skills from pairs of mastered primaries (six), levels with the hero, ten artifacts of their own, revived in towns; fights as a stack | 3 (on), 6, 76, 186, 196, 253 (ERA), 51, 66, 219, 238 | `znpc00.txt` (258 records), `znpc01.txt`; creatures 174 to 191 | `npc.cpp`: 80 functions, 3 changed | BAT ADV TWN | the regeneration skill 50 HP → 20 % of health or 100 (§3.1); ERA's fixes (the Inferno class, the double attack, war machines in banks, Slava's Ring); Enhanced Commanders (51) rewritten 2023 | yes | XL | WoG rule |
| **The 8th-level creatures** | Nine creatures above each town's 7th level (Supreme Archangel, Diamond Dragon, Lord of Thunder, Hell Baron, Blood Dragon, Darkness Dragon, Ghost Behemoth, Hell Hydra, Sacred Phoenix), each with its own dwelling on the map, upgraded from the 7th level | 0, 125, 137, 64's altar | `zcrtrait.txt` 150 to 158, `zdwell8.txt` | `monsters.cpp` (below) | BAT TWN ADV | Lord of Thunder's spells 24 → 0; the Sacred Phoenix loses rank-5 Fearless | yes | L | WoG rule |
| **The other new creatures** | Ghost (its kills rise as Ghosts); four Emissaries (Gods' representatives, below); four elemental Messengers; Gorynych; War Zealot; Arctic and Lava Sharpshooters; Nightmare; Santa Gremlin (a gift, summoned guards); Sylvan Centaur (option 9); Sorceress; Werewolf (full moon); Hell Steed; Dracolich. Each has its dwelling | 9, 139, 140, 242, 56, 67 | `zcrtrait.txt` 159 to 173, 192 to 196 | `monsters.cpp`: 249 functions, 42 changed, 20 gone | BAT ADV TWN | Sorceress' and Santa Gremlin's values (§3.1); ERA: Gorynych a "king" for Slayer, the Dracolich's splash flag, Ghosts' and Messengers' fire immunity removed, the Zealot's double shot back, the Werewolf's, Hell Steed's and Sorceress' attacks fixed | yes | XL | WoG rule |
| **The new artifacts** | Seven (Magic Wand, Gold Tower Arrow, Monster's Power, Crimson Shield of Retribution, Dragonheart, Gate Key, Warlord's Banner), ten Commander artifacts, Slava's Ring of Power | 143, the bans 176, 177, 226, 227, 234, 236 to 238, 241, 243; 219 | `artraits.txt` (WoG's rows), Commander artifacts in `znpc00.txt` | `artifact.cpp` (6, 1 changed) and the users' files | BAT ADV | ERA: Dragonheart's summoning formula replaced; Shackles of War (SoD's) only between two heroes | yes (Dragonheart's dragon, Monster's Power's pick) | L | WoG rule |
| **The new creature banks** | Six banks with chance-weighted guard and reward rows (Transylvanian Tavern, Home of the Bat, the Grottos, Lost Bottle, Haunting Lodge, …); ERA's plugin extends and manages banks | 138, 235 | `zcrbank.txt`; ERA's `wog_CreatureBanks.json` (41 numbers) | `womo.cpp` (30, 5 changed); `Objects_CreatureBanksExtender.era` | ADV BAT | ERA: the banks' values and densities in JSON, the plugin's fixes | yes | M | WoG rule |
| **WoG's map objects** | The dwellings of the new creatures, the Sphinx, the Gods' representatives' sites, the scripted objects of page 3, decorative objects without a function (§4.2's page 3 holds their rules) | 137 to 143, 195 | `zobjcts.txt` (1 592 templates), `objnames.txt` | `womo.cpp`; `Objects_WoGObjectsExtender.era` | ADV | +29 templates in ERA (22 monsters, the monoliths), ERA's object lists (§3.1) | – | M | WoG rule |
| **WoGification** | At the game's start, map objects are replaced by WoG objects and scripted objects, by chance and by the options of page 3; which maps are WoGified (option 5: random WoG maps, all WoG maps, all, ask) | 5, 248, 137 to 143, 165, 195, 196, 242, 252 (ERA) | the objects' templates | script `78 wog - wogify` (classic 00) and the code | ADV (map setup) | edited; ERA's level 1–2 scrolls option (252) | 30/35 | L | WoG rule |
| **Town demolition** | A visiting hero demolishes buildings in dependency order, with an experience and an army-strength threshold (1000, 2000 hit points), a dwelling emptied first; a destroyed town is rebuilt from its ashes | 4 (on) | the order table (the guide's appendix) | `casdem.cpp`: 34 functions, 8 changed | TWN ADV | ERA: the Village Hall drawn after demolishing a fortless town; two hooks before rebuilding | – | L | WoG rule |
| **Arrow towers' experience** | A town held a week raises its towers' damage by 100 % each week (a won siege counts as a week; lost on capture) | 1 (on) | – | WoG's code | BAT TWN | ERA disables it in network games (its message) | – | S | WoG rule |
| **Attack modes** | A stack with several attacks (shoot or melee, cast or melee, strike and return or not) chooses its mode for the battle | – | – | `monsters.cpp` | BAT (CLI) | – | – | S | WoG rule |
| **New hero specialties** | Nagash's mobile Veil of Darkness (radius from his spell points), Jeddite's Builder (any town type when rebuilding) | – | `herospec.txt` | `herospec.cpp`: 41 functions, none changed | ADV TWN | none | – | M | WoG rule |
| **Blessings and curses** | The Sphinx asks a riddle (a typed answer); the answer blesses or curses the hero for days (a power and a duration) | 141 | `zsphinx0.txt` | WoG's code | ADV (CLI: the typed answer) | – | yes | M | WoG rule |
| **Gods' representatives** | Four Emissaries (War, Peace, Mana, Lore), one per hero, each +1 to 3 to a primary skill every week (+1 at once), lost with the creature; spell-immune stacks of 2 000 health | – | `zcrtrait.txt` 160 to 163 | `monsters.cpp`, WoG's code | ADV BAT | – | yes (1 to 3 weekly) | M | WoG rule |
| **Leaving troops and artifacts** | A hero leaves one creature type or one artifact on an empty adjacent tile; the stack is hostile to everyone and flees its owner (or rejoins it, 10) | 2, 10, 902 | – | WoG's code | ADV | – | – | M | WoG rule |
| **Map dwellings accumulate** | Creatures (7) and guards (8) of the map's dwellings accumulate week by week instead of resetting | 7, 8 | – | ERA reads neither directly (§3.3): `ERA_DwellingsExtender.era` (dwellings of types 17 and 20) is the lead | ADV | where ERA reads them: open | – | S | WoG rule |
| **WoG maps and ERM** | WoG's map format and the maps' own ERM scripts; a map's ERM is dropped at import (decision 2) | – | the map's ERM | `erm.cpp` (224 functions, 37 changed) | ADV (import) | – | – | M | WoG rule (import only) |

**What stays out of the core:** ERM itself (decision 2); the cheat menu (903); the combat replay
(`Combat_BattleReplay.era`), the creature-information and option dialogs, the main menu, sounds,
the languages (ERA's platform).

### 4.2 The WoGify options

One row per option number, by the dialog's page (ERA's layout; 3.58f-only options in their
3.58f page), the bans in one paragraph. 233 numbers: 207 in both builds, 17 only in 3.58f, 9
only in ERA. **Totals:** 208 WoG rules (122 S, 49 M, 35 L, 2 XL by their script's size), 5 ERA
rules, 18 interface, 2 out; on by default in single player: 88 rules, 16 interface, 1 ERA rule.
Lanes touched (an option may touch several): adventure 177, battle 70, town 32, the clients 20,
AI 3. **Dependencies:** the Commander options (51, 66, 76, 186, 196, 219, 238, 253) need 3;
231, 245, 742 need 900; 134 to 136 and 200 need 20; 144 needs 131; 137 to 143, 165, 196, 242, 252
act through WoGification (5, 195); 149, 170, 171 extend 36 (Mithril); 188, 189, 198, 199 are
37's family (`41 wog - rebalanced factions`); 201 to 214 and 215 to 218 refine the secondary
skills with 23, 35, 58, 103 (ERA's `3 wog - secondary skill text` shows them); 67 uses the
Messengers (56 turns the Earth one into Metamorphs).

**Page 0 — the game setup and the core switches**

| Opt | What it does (own words) | Script ERA (classic) | On | Lanes | Draws | 3.58f → ERA | Size | Class |
|---:|---|---|:---:|---|---:|---|:---:|---|
| 0 | 8th-level dwellings work (else they are decoration) | code | – | TWN ADV | code |  | M | WoG rule |
| 1 | arrow towers gain damage for each week a town is held | code | SP+MP | BAT TWN | code |  | S | WoG rule |
| 2 | a hero can leave one stack on an empty tile | code | SP+MP | ADV | code |  | M | WoG rule |
| 3 | Commanders on (core) | code | SP+MP | BAT ADV TWN | code |  | XL | WoG rule |
| 4 | town buildings can be demolished (core) | code | SP+MP | TWN | code |  | L | WoG rule |
| 5 | which maps are WoGified (4 choices) | code | – | ADV | code |  | S | WoG rule |
| 6 | Commanders must be hired (1000 gold) | code | – | TWN | code |  | S | WoG rule |
| 7 | map dwellings accumulate creatures week by week | code | – | ADV | code |  | S | WoG rule |
| 8 | map dwellings accumulate guards | code | – | ADV | code |  | S | WoG rule |
| 9 | Sylvan Centaurs can be created | code | SP+MP | BAT ADV | code |  | S | WoG rule |
| 10 | a left stack rejoins its owner for free | code | SP+MP | ADV | code |  | S | WoG rule |
| 24 | dwelling hint shows the recruitable count | — (24) | SP+MP | CLI | – | 3.58f only | - | interface |
| 25 | remaining movement points shown | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 69 | Custom alliances before the first turn | 9 (69) | – | ADV | 0/0 | edited | S | WoG rule |
| 75 | abbreviated skill descriptions | 3 (75) | SP+MP | CLI | – | rewritten: texts | - | interface |
| 169 | towns may be renamed (ERA: a script outside the dialog) | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 179 | spell points shown | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 180 | buy all creatures button | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 181 | transfer all resources to a player | — (5) | SP+MP | ADV | 0/– | 3.58f only | S | WoG rule |
| 182 | hidden skills shown | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 184 | autosave off | — (25) | – | CLI | – | 3.58f only | - | out |
| 185 | script messages disabled | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 187 | heroes may be renamed (ERA: a script outside the dialog) | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 225 | resource trading post between players | — (5) | SP+MP | ADV | 0/– | 3.58f only | S | WoG rule |
| 229 | the computer's stack experience (8 choices: off to Impossible, custom multipliers) | 78 (00) | SP+MP | AI BAT | 30/35 | edited | S | WoG rule |
| 233 | quick combat per battle | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 240 | Warlord's Banner quick options | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 244 | hero and town list reordering | — (25) | SP+MP | CLI | – | 3.58f only | - | interface |
| 248 | messages before and after WoGification | 78 (00) | SP+MP | CLI | – | edited; text changed (0.77) | - | interface |
| 250 | no defeat after 7 days without a town | 250 | – | ADV | –/0 | ERA only | S | ERA rule |
| 900 | stack experience on (core) | code | SP+MP | BAT ADV | code |  | XL | WoG rule |
| 902 | a hero can leave an artifact on an empty tile | code | SP+MP | ADV | code |  | S | WoG rule |
| 903 | cheat codes and menu off | 1 (77) | – | CLI | – | kept | - | out |

**Page 1 — adventure and town rules**

| Opt | What it does (own words) | Script ERA (classic) | On | Lanes | Draws | 3.58f → ERA | Size | Class |
|---:|---|---|:---:|---|---:|---|:---:|---|
| 19 | Masters of Life: peasants and own-town level 1 upgrade daily | 59 (19) | – | ADV | 0/0 | rewritten (2022) | S | WoG rule |
| 20 | Week of Monsters: each week a monster or resource week | 58 (20) | SP+MP | ADV TWN | 12/3 | rewritten (2023): at the new week, 12 draw sites become 3 | M | WoG rule |
| 22 | Monster Mutterings: monsters say nonsense (3.58f) | — (22) | – | CLI | – | 3.58f only | - | interface |
| 33 | Living Scrolls: combat scrolls cast by themselves | 45 (33) | SP+MP | BAT | 19/4 | rewritten (2022): without a spell book | S | WoG rule |
| 34 | Cards of Prophecy: random battle effects | 44 (34) | SP+MP | BAT | 0/1 | rewritten: the extreme events off | M | WoG rule |
| 36 | Mithril enhances map sites | 42 (36) | SP+MP | ADV TWN | 5/3 | edited | M | WoG rule |
| 38 | Karmic Battles: extra stacks join attacked monsters | 40 (38) | – | ADV BAT | 8/52 | rewritten: 8 draw sites become 52 | M | WoG rule |
| 40 | First Money: gold and resources at the start | 38 (40) | – | ADV | 0/0 | rewritten | S | WoG rule |
| 41 | Battle Extender: monsters get more Defense and health | 37 (41) | – | BAT | 0/0 | edited | S | WoG rule |
| 45 | Castle Upgrading: halls and dwellings upgraded further | 33 (45) | – | TWN | 1/0 | rewritten: costs rebalanced; text changed (0.71) | M | WoG rule |
| 47 | Creature Relationships: hatreds cost, affinities upgrade | 31 (47) | – | ADV | 1/3 | edited | M | WoG rule |
| 57 | neutral units gain Attack, Defense, health, spells weekly | 21 (57) | – | ADV BAT | 6/4 | rewritten (2024) | M | WoG rule |
| 62 | Split Decision: split a stack in battle (3.58f) | — (62) | – | BAT | 2/– | 3.58f only | S | WoG rule |
| 63 | Passable Terrain: slow moves through obstacles (3.58f) | — (63) | – | ADV | 16/– | 3.58f only | M | WoG rule |
| 65 | Monolith Toll for two-way monoliths | 13 (65) | SP+MP | ADV | 0/0 | rewritten | S | WoG rule |
| 67 | Neutral Town: Conflux's creatures replaced by neutral ones | 11 (67) | – | TWN | 1/2 | edited: the Fire and Air Messengers level 3, neutral dwellings | M | WoG rule |
| 68 | New battlefield pictures | 10 (68) | – | CLI | – | rewritten: pictures only; text changed (0.65) | - | interface |
| 71 | Enhanced Artifacts II | 7 (71) | – | BAT ADV | 0/4 | rewritten: some artifacts change class; text changed (0.87) | L | WoG rule |
| 72 | a random hero may defend a neutral stack | 6 (72) | – | ADV BAT | 1/2 | rewritten; text changed (0.85) | M | WoG rule |
| 100 | extension heroes in taverns and prisons | 53 (25) | – | ADV | 17/15 | rewritten: parts moved to own scripts | S | WoG rule |
| 102 | Enhanced Artifacts I: weak artifacts get abilities | 76 (02) | SP+MP | BAT ADV | 4/4 | edited | L | WoG rule |
| 105 | Loan Bank in towns | 73 (05) | SP+MP | TWN | 0/0 | rewritten; text changed (0.82) | M | WoG rule |
| 106 | Hourglass of Asmodeus: summons Asmodeus to battle | 72 (06) | – | ADV BAT | 3/0 | rewritten (2022) | M | WoG rule |
| 131 | towns start without forts | 131 | – | TWN | –/0 | ERA file | S | WoG rule |
| 132 | some Treasure Chests hold more gold | 132 | SP+MP | ADV | –/2 | ERA file | S | WoG rule |
| 133 | a quarter of dwellings sell upgraded creatures | 133 | SP+MP | ADV TWN | –/1 | ERA file: growth fix | S | WoG rule |
| 134 | resource weeks drop resource piles | 58 (20) | SP+MP | ADV TWN | 12/3 | rewritten (2023): at the new week, 12 draw sites become 3 | M | WoG rule |
| 135 | monster weeks spawn wandering monsters | 58 (20) | – | ADV TWN | 12/3 | rewritten (2023): at the new week, 12 draw sites become 3 | M | WoG rule |
| 136 | monster weeks spawn stationary monsters | 58 (20) | SP+MP | ADV TWN | 12/3 | rewritten (2023): at the new week, 12 draw sites become 3 | M | WoG rule |
| 144 | only human and neutral towns start without forts | 131 | – | TWN | –/0 | ERA file | S | WoG rule |
| 149 | Mithril shown on pick-up and in the overview | 42 (36) | SP+MP | CLI | – | edited | - | interface |
| 170 | some resource piles become Mithril | 42 (36) | SP+MP | ADV TWN | 5/3 | edited | M | WoG rule |
| 171 | Windmills and Mystical Gardens may give Mithril | 42 (36) | SP+MP | ADV TWN | 5/3 | edited | M | WoG rule |
| 173 | Extended creature upgrades (new upgrade lines) | 53 (25) | – | TWN | 17/15 | rewritten: parts moved to own scripts | M | WoG rule |
| 174 | upgrade at any town type | 174 | – | TWN | –/0 | ERA file | S | WoG rule |
| 183 | rewritable signs | 53 (25) | SP+MP | CLI | – | rewritten: parts moved to own scripts | S | interface |
| 192 | transfer a flagged object to another colour | 192 | SP+MP | ADV | –/0 | ERA file: once a week per object; text changed (0.74) | S | WoG rule |
| 200 | Refugee Camps follow the monster week | 58 (20) | SP+MP | ADV TWN | 12/3 | rewritten (2023): at the new week, 12 draw sites become 3 | M | WoG rule |
| 219 | Commander artifacts worn by heroes, two random abilities | 7 (71) | – | BAT ADV | 0/4 | rewritten: some artifacts change class | L | WoG rule |
| 220 | neutral town types chosen | 53 (25) | – | ADV | 17/15 | rewritten: parts moved to own scripts | S | WoG rule |
| 228 | build twice a day (the computer: free builds) | 53 (25) | – | TWN AI | 17/15 | rewritten: parts moved to own scripts; text changed (0.19) | S | WoG rule |
| 231 | neutral stacks have stack experience | 21 (57) | SP+MP | ADV BAT | 6/4 | rewritten (2024) | M | WoG rule |
| 232 | larger neutral stacks | 21 (57) | – | ADV BAT | 6/4 | rewritten (2024); text changed (0.82) | M | WoG rule |
| 235 | neutral towns' and banks' guards grow 10 % weekly | 21 (57) | – | ADV BAT | 6/4 | rewritten (2024) | M | WoG rule |
| 245 | level 7+ stacks gain half experience | 245 | – | BAT | –/0 | ERA file | S | WoG rule |
| 251 | neutrals never join for free | 251 | – | ADV | –/0 | ERA only | S | ERA rule |
| 742 | stack experience without its abilities | 742 | – | BAT | –/0 | ERA only | S | ERA rule |

**Page 2 — skills, creatures and battle**

| Opt | What it does (own words) | Script ERA (classic) | On | Lanes | Draws | 3.58f → ERA | Size | Class |
|---:|---|---|:---:|---|---:|---|:---:|---|
| 23 | Sorcery I: extra abilities (remote visits, information) | 55 (23) | – | ADV | 0/0 | rewritten: objects visited natively | M | WoG rule |
| 35 | Mysticism I: more spell points, hidden information | 43 (35) | SP+MP | ADV BAT | 2/0 | rewritten | S | WoG rule |
| 37 | Rebalanced creatures | 41 (37) | – | BAT TWN ADV | 0/0 | edited | L | WoG rule |
| 39 | Hero Specialization Boost: a battle bonus per specialty | 39 (39) | – | BAT ADV | 1/0 | rewritten (2022): the whole logic | M | WoG rule |
| 46 | Dragon Flies: no retaliation, Berserk, return | 32 (46) | – | BAT | 0/1 | edited; text changed (0.87) | S | WoG rule |
| 49 | Henchmen fight in the army | 29 (49) | – | BAT ADV | 0/0 | rewritten | M | WoG rule |
| 50 | Enhanced Monsters: abilities and statistics | 28 (50) | – | BAT | 3/5 | rewritten | L | WoG rule |
| 51 | Enhanced Commanders | 27 (51) | – | BAT ADV | 4/3 | rewritten (2023): new statistics, other spells, living Commanders; text changed (0.54) | L | WoG rule |
| 54 | Enhanced War Machines I | 24 (54) | – | BAT | 0/0 | rewritten | M | WoG rule |
| 55 | Enhanced War Machines II | 23 (55) | – | BAT | 0/1 | rewritten (2021): the tent resurrects, Ballistics in field battles, the catapult targets creatures; text changed (0.84) | M | WoG rule |
| 56 | Metamorphs: Earth Messengers change form in battle | 22 (56) | – | BAT | 1/1 | rewritten | S | WoG rule |
| 58 | Scouting III: spies (espionage) | 20 (58) | SP+MP | ADV TWN | 6/6 | edited: its own draws changed, a daily limit, spell theft | L | WoG rule |
| 59 | Piercing Shot: Marksmen's ability changed, Archers' bonus | 19 (59) | – | BAT | 0/0 | edited | S | WoG rule |
| 61 | Protection from the elements also from non-damage spells | 17 (61) | – | BAT | 0/0 | rewritten (2020) | S | WoG rule |
| 73 | Enhanced War Machines III: several machines per hero | 5 (73) | – | BAT ADV TWN | 7/1 | rewritten (half the commands) | M | WoG rule |
| 74 | summon elementals permanently outside battle | 4 (74) | – | ADV BAT | 0/0 | rewritten: the summoning spells count as adventure spells | S | WoG rule |
| 103 | Eagle Eye I: learn spells on level-up | 75 (03) | SP+MP | ADV BAT | 7/2 | rewritten | M | WoG rule |
| 186 | any Commander class on hiring | 186 | – | ADV | –/0 | ERA file | S | WoG rule |
| 188 | Rampart: Faerie and Diamond Dragons as level 7 | 14 (64) | – | TWN | 3/4 | rewritten | S | WoG rule |
| 189 | Conflux: less Firebird growth | 14 (64) | – | TWN | 3/4 | rewritten | S | WoG rule |
| 190 | First Aid II: more tents, Cure | 14 (64) | – | BAT | 3/4 | rewritten; text changed (0.87) | S | WoG rule |
| 191 | Estates II: income by level, resources | 14 (64) | – | ADV | 3/4 | rewritten | S | WoG rule |
| 193 | Warfare: Artillery, Ballistics, First Aid as one skill | 14 (64) | – | BAT ADV | 3/4 | rewritten | M | WoG rule |
| 198 | Rebalanced hero abilities | 41 (37) | – | ADV | 0/0 | edited | M | WoG rule |
| 199 | Rebalanced starting armies | 41 (37) | – | ADV | 0/0 | edited | S | WoG rule |
| 201 | Artillery enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 202 | Eagle Eye II | 30 (48) | SP+MP | BAT ADV | 19/21 | edited; text changed (0.89) | L | WoG rule |
| 203 | Estates I | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 204 | First Aid I | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 205 | Learning II | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 206 | Luck enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 207 | Mysticism II | 30 (48) | – | BAT ADV | 19/21 | edited | L | WoG rule |
| 208 | Navigation enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 209 | Pathfinding enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 210 | Resistance II | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 211 | Scholar enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 212 | Scouting II | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 213 | Sorcery II | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 214 | Armorer enhanced | 30 (48) | SP+MP | BAT ADV | 19/21 | edited | L | WoG rule |
| 215 | Scouting I: free rogues daily | 75 (03) | – | ADV BAT | 7/2 | rewritten | M | WoG rule |
| 216 | Resistance I: 1 to 3 enemy stacks downgraded | 75 (03) | – | ADV BAT | 7/2 | rewritten; text changed (0.88) | M | WoG rule |
| 217 | Learning I: chance of an extra primary point per level | 75 (03) | SP+MP | ADV BAT | 7/2 | rewritten | M | WoG rule |
| 218 | Tactics: speed bonuses instead of placement | 75 (03) | – | ADV BAT | 7/2 | rewritten | M | WoG rule |
| 253 | Commanders can learn every skill (ERA) | code | – | BAT ADV | code | ERA only | S | ERA rule |

**Page 3 — the map objects and WoGification**

| Opt | What it does (own words) | Script ERA (classic) | On | Lanes | Draws | 3.58f → ERA | Size | Class |
|---:|---|---|:---:|---|---:|---|:---:|---|
| 11 | Palace of Dreams: a slot-machine object, three alike win | 67 (11) | SP+MP | ADV | 16/14 | rewritten | M | WoG rule |
| 12 | Living Skull: tells where an artifact lies, for a price | 66 (12) | SP+MP | ADV | 2/2 | edited | M | WoG rule |
| 13 | Tavern card game for gold | 65 (13) | SP+MP | ADV | 3/3 | kept | M | WoG rule |
| 14 | Altar of Transformation: a stack into another of its level and town | 64 (14) | SP+MP | ADV | 6/14 | rewritten: the strongest creatures to the 8th level; text changed (0.66) | M | WoG rule |
| 15 | Mysterious Creature Dwelling: seven stacks once per game | 63 (15) | SP+MP | ADV | 15/15 | kept | S | WoG rule |
| 16 | Battle Academy: sells Attack/Defense, combat skills, artifacts | 62 (16) | SP+MP | ADV | 0/10 | rewritten | M | WoG rule |
| 17 | Potion Fountains: three fountains, a bonus for the next battle | 61 (17) | SP+MP | ADV BAT | 0/2 | rewritten | S | WoG rule |
| 18 | Alms House: small gifts, sometimes skill points or experience | 60 (18) | SP+MP | ADV | 0/0 | edited | S | WoG rule |
| 21 | Freelancer's Guild hires a wandering stack that hunts enemy heroes | 57 (21) | SP+MP | ADV AI | 1/0 | rewritten | M | WoG rule |
| 26 | Artificer: upgrades or changes artifacts | 52 (26) | SP+MP | ADV | 0/0 | edited | L | WoG rule |
| 27 | Spell Books on the map hold several spells | 51 (27) | – | ADV | 1/0 | edited | S | WoG rule |
| 28 | School of Wizardry: sells skills or spells, copy scrolls | 50 (28) | SP+MP | ADV | 0/3 | edited | M | WoG rule |
| 29 | a new Treasure Chest type | 49 (29) | SP+MP | ADV | 6/6 | edited | S | WoG rule |
| 30 | Adventure Cave: several encounters | 48 (30) | SP+MP | ADV BAT | 16/16 | rewritten | L | WoG rule |
| 31 | a second new Treasure Chest type | 47 (31) | SP+MP | ADV | 9/8 | edited | M | WoG rule |
| 32 | Summoning Stones: summon a stack from own towns daily | 46 (32) | SP+MP | ADV | 1/1 | rewritten | S | WoG rule |
| 42 | neutral Garrisons at choke points | 36 (42) | – | ADV BAT | 22/21 | edited | M | WoG rule |
| 43 | Obelisk Runes: an adventure spell to cast | 35 (43) | SP+MP | ADV | 0/1 | rewritten | S | WoG rule |
| 44 | Emerald Tower: enchant a whole creature type | 34 (44) | SP+MP | ADV | 3/5 | rewritten: no duplicated abilities | M | WoG rule |
| 52 | Mirror of the Home-Way: a free Town Portal | 26 (52) | SP+MP | ADV | 2/2 | rewritten: no gold cost (2024) | S | WoG rule |
| 53 | Enhanced Dragon Utopias | 25 (53) | – | ADV BAT | 1/0 | rewritten: other guards, rewards +25 to 100 %; text changed (0.09) | S | WoG rule |
| 60 | Forgotten Shrine: a spell on the army for the next battle | 18 (60) | SP+MP | ADV BAT | 1/1 | kept | S | WoG rule |
| 66 | Witch Huts teach Commanders too | 12 (66) | – | ADV | 0/0 | rewritten (2023) | S | WoG rule |
| 70 | Death Chamber: a bank with the Undead King | 8 (70) | SP+MP | ADV BAT | 0/2 | rewritten (2022) | M | WoG rule |
| 76 | Commander Sanctuary: revive a Commander for resources | 2 (76) | – | ADV TWN | 1/1 | edited | S | WoG rule |
| 104 | Arcane Tower: redistribute primary skills | 74 (04) | SP+MP | ADV | 0/0 | rewritten | S | WoG rule |
| 107 | Fishing Well: fish for treasure at Magic Wells | 71 (07) | SP+MP | ADV BAT | 14/15 | edited: one fish per well | M | WoG rule |
| 108 | Junk Merchant buys weak artifacts | 70 (08) | SP+MP | ADV | 1/1 | kept | S | WoG rule |
| 109 | Market of Time: forget a skill for 2000 gold | 69 (09) | SP+MP | ADV | 1/1 | rewritten | S | WoG rule |
| 110 | Magic Mushrooms: temporary expert magic school | 68 (10) | SP+MP | ADV | 0/0 | edited | S | WoG rule |
| 137 | WoGification: 8th-level dwellings placed | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 138 | WoGification: new creature banks placed | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 139 | WoGification: some monsters become WoG monsters | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 140 | WoGification: new creature dwellings placed | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 141 | WoGification: Sphinxes placed | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 142 | WoGification: special terrain patches | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 143 | WoGification: new artifacts placed | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 145 | Cartographers become Covers of Darkness | 145 | SP+MP | ADV | –/0 | ERA file | S | WoG rule |
| 165 | most Dragon Fly Hives replaced | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 194 | Advanced Witch Huts: refuse, advance or remove | 14 (64) | – | ADV | 3/4 | rewritten | S | WoG rule |
| 195 | WoGification replaces map objects (the page's switch) | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 196 | Power Stones for Commanders' primary skills | 78 (00) | SP+MP | ADV | 30/35 | edited | L | WoG rule |
| 242 | WoGification: some level 3 monsters become Ghosts | 78 (00) | – | ADV | 30/35 | edited | L | WoG rule |
| 252 | level 1 and 2 scrolls replaced by gold or chests | 78 (00) | SP+MP | ADV | 30/35 | ERA only | S | ERA rule |

**Page 4 — the map rules (`77 wog - map rules`, classic script 01)**

| Opt | What it does (own words) | Script ERA (classic) | On | Lanes | Draws | 3.58f → ERA | Size | Class |
|---:|---|---|:---:|---|---:|---|:---:|---|
| 101 | Map Rules on (the page) | 77 (01) | SP+MP | ADV | 14/5 | rewritten | S | WoG rule |
| 111 | rule: no flyers, flyers are not retaliated | 77 (01) | – | BAT | 14/5 | rewritten | S | WoG rule |
| 112 | rule: creature speeds inverted | 77 (01) | – | BAT | 14/5 | rewritten | S | WoG rule |
| 113 | rule: creatures half price on day 7 | 77 (01) | – | TWN | 14/5 | rewritten | S | WoG rule |
| 114 | rule: heroes make magic plains daily | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 115 | rule: every creature strikes twice | 77 (01) | – | BAT | 14/5 | rewritten | S | WoG rule |
| 116 | rule: army stacks grow 4 % a day | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 117 | rule: most dwellings also offer Boars | 77 (01) | – | ADV TWN | 14/5 | rewritten | S | WoG rule |
| 118 | rule: heroes start at level 5 | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 119 | rule: visible artifacts picked up double | 77 (01) | – | ADV | 14/5 | rewritten; text changed (0.6) | S | WoG rule |
| 120 | rule: perpetual darkness | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 121 | rule: double movement | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 122 | rule: mines change resource weekly | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 123 | rule: single-visit sites reset monthly | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 124 | rule: several Capitols | 77 (01) | – | TWN | 14/5 | rewritten; text changed (0.08) | S | WoG rule |
| 125 | rule: upgraded level 7 in armies become 8th level | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 126 | rule: an artifact per level-up | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |
| 127 | rule: rogues ambush heroes | 77 (01) | – | ADV BAT | 14/5 | rewritten | S | WoG rule |
| 128 | rule: every creature breathes | 77 (01) | – | BAT | 14/5 | rewritten | S | WoG rule |
| 129 | rule: no shooters, former shooters +50 % health | 77 (01) | – | BAT | 14/5 | rewritten | S | WoG rule |
| 130 | rule: grail structure in every town | 77 (01) | – | TWN | 14/5 | rewritten | S | WoG rule |
| 230 | map rules shown at start | 77 (01) | SP+MP | CLI | – | rewritten | - | interface |
| 239 | rule: Warlord's Banners before towns, guarded at neutral ones | 77 (01) | – | ADV | 14/5 | rewritten | S | WoG rule |

**Page 5 — the bans** (`53 wog - map options`, classic 25; off by default but 146 to 148, 150, 151, 197, 224; adventure and town setup, S together, WoG rule; ERA adds 172, 197, 224, 249): spells out of a source or of the game: 146 Mage Guilds and Pyramids, 147 Spell Shrines, 148 Scholars, 150 scrolls and Pandora, 151 heroes' starting spells, 152 Summon Boat, 153 Water Walk, 154 Town Portal, 155 Dimension Door, 156 Fly, 221 Scuttle Boat, 222 Visions, 223 Armageddon, 246 View Air, 247 View Earth, 249 Disguise; artifacts out of the game: 157 Boots of Levitation, 158 Angel Wings, 159 Tome of Air, 160 Tome of Earth, 161 Tome of Fire, 162 Tome of Water, 163 Spellbinder's Hat, 164 Sea Captain's Hat, 166 Recanter's Cloak, 167 Orb of Inhibition, 168 Orb of Vulnerability, 172 Necklace of Ocean Guidance, 175 Shackles of War, 176 Magic Wand, 177 Slava's Ring of Power, 178 combination artifacts not assembled, 197 Vial of Dragon Blood, 224 Armageddon's Blade, 226 Gold Tower Arrow, 227 Monster's Power, 234 Warlord's Banner, 236 Crimson Shield of Retribution, 237 Barbarian Lord's Axe of Ferocity, 238 the ten Commander artifacts, 241 Dragonheart, 243 Gate Key.

### 4.3 ERA's fixes

ERA's fixes are of three kinds: the plugin `game bug fixes extended.dll`, the binary patches in
`AfterWoG/`, and the fixes inside the other plugins and the rewritten scripts (§4.2's column).
The plugin's debug map names 120 hook handlers (§3.3); **ERA's changelog describes the plugin's
changes release by release, about 150 bullets**, which this section groups. Where a fix meets
a bug the engine's ledgers already hold, the entry is named: those ledgers already decide the
bug for a game without `wog` (`faithful` keeps it, `strict-fixed` fixes it).

**`game bug fixes extended.dll`, grouped** (examples in our words; the full list is the
changelog's, read at each feature's build):

| Group | What ERA fixes or changes (examples) | Already in our ledgers | Proposed class |
|---|---|---|---|
| **SoD's battle bugs** | the Ballista's and the Dread Knight's double damage; Earthquake's first defending stack; a bound Harpy's return; a sacrificed Phoenix coming back; Sacrifice refused by Resurrection's immunity; the Enchanters' test on the first stack only; Fire Shield on a corpse; clones (two-hex, the battle's results, Vampirism on a clone); damage against a low Defense; a counter-strike's active side; a two-hex creature's step back; Berserk's extra round saved | BAT-QUIRK-22, -20, -17, -5, -13, -29 (related), -7 and -8 (clones, to compare); the double damage and the low-Defense damage to look up (Q-0005's staging) | **ERA fix** of a SoD slip: the base game's flags decide; under `wog` see question 2 (§4.5) |
| **SoD's adventure bugs** | the Sirens visited again after a battle; a grown scouting radius shown late; a second Fly or Water Walk the same day refused; Dimension Door into unreachable or the same tile; stale maximum movement points and route lengths, the Stables' reset in the days' count; a University's visit registered; Refugee Camps' Pikemen; Uland's Advanced Wisdom (data); the Subterranean Gate's generation between terrains | ADV-QUIRK-46, -18, -54, -51/-55/-56 (related); the rest to look up | **ERA fix** of a SoD slip, as above |
| **SoD's computer bugs** | Death Cloud's estimate (the undead only); Necromancy in the computer's virtual battles; divisions by zero in the battle and the split; Water Walk and Fly; a cursed Town Portal; Angelic Alliance's morale crash | BAT-QUIRK-25 (the original computer's slips), AI-QUIRK-2 and -4 | **ERA fix** of a slip: the ai lane's flags |
| **WoG's own bugs** | Commanders summoning war machines in banks and at walled towns; the Inferno Commander; the Commander's double melee attack; Slava's Ring on a Commander; the Brute's gold; stack experience's rank, overflow, merging, out-of-battle gains and the computer's losses on upgrades, purchases and exchanges; ERM's creature cap at 196; the 8th level and specialists' upgrades; the Werewolf's, Hell Steed's, Sorceress' and Dracolich's attacks and flags; Ghosts' and Messengers' fire immunity removed; the War Zealot's double shot restored | – (WoG's) | **ERA fix** of WoG: the oracle's behaviour if ERA is the oracle; 3.58f's behaviour is a WoG slip |
| **ERA's rule changes, shipped as fixes** | luck rewritten (negative luck halves the damage, positive luck doubles the whole damage on every target, the Hourglass of the Evil Hour stops positive luck only); every hero starts with three stacks; a town with a fort always has two dwelling levels; the computer always takes the defeated side's artifacts and experience; the Hill Fort prices by the upgraded level; poison blocks Dispel; Shackles of War only between two heroes; a monster's targeted spell takes its hero's magic modifiers; creature traits' resistances innate (the Orb of Vulnerability ignores them); creature specialists reach every further upgrade; heroes learn a town's spells at once after Town Portal and swap spells as with Scholar; at most five Crypts per random-map zone | – | **ERA rule**: part of the oracle if ERA; never in a game without `wog` |
| *(overlap with HotA)* | E34's survey (`E34-hota.md` §3) changes several of the same SoD rules: negative luck halving the damage, a lucky strike doubling every target's, Shackles of War only between two heroes, starting towns with two dwellings, accumulating external dwellings (WoG's options 7 and 8) | – | one switch per rule with a value per variant (decision 10) |
| **The battle's random stream** | quick and automatic battles identical; music, the Wait animation and dialogs no longer move the battle's random stream | – | **out** for the engine (it draws nothing for presentation), but the observation harness must account for it: ERA's battle stream is not SoD's |
| **Interface, crashes, compatibility** | music and sound, cursors and shadows, counts over 99 999, hints, dialogs, plugin and memory crashes, HD Mod's and other mods' compatibility | – | **out** |

**`AfterWoG/` binary patches** (§1.7, decoded in T1c's listings):

| Patch | On | What it changes | Proposed class |
|---|:---:|---|---|
| `fix towers damage` | yes | three bytes in SoD's battle code (S:41E3A4, S:41E4E0, S:465944): a reversed division becomes a multiplication after a damage call, in the automatic arrow tower's target choice (GOG `ai_turret_target`) and the battle's end test | ERA fix of a computer slip (BAT-QUIRK-25's kind; the turrets' estimate) |
| `skeleton transformer fix` | yes | six bytes of WoG's data; by its name, the Skeleton Transformer's results | ERA fix of WoG |
| `ai sod radius` | yes | nine nops in a WoG function of `erm.cpp`; by its name, the computer's radius back to SoD's | ERA fix of WoG (the computer) |
| `view mage guild without spellbook` | yes | two bytes in SoD's town code: the guild's screen opens without a spell book | interface (what the screen shows) |
| `enable next hero button`, `enable town info`, `restore advmap quick stats panel switching`, `dl buttons fix`, `remove black screens`, `mp3 44khz patch`, `no memory and hdd checks`, `no multiplayer notes`, `zvslib` | yes | interface and platform | interface / out |
| `fix erm ca b2 command`, `fix erm check syntax`, `fix erm ss a command`, `fix erm tr r roads`, `no erm he f redraw`, `no erm ow r redraw`, `no erm scripts turning off` | yes | ERM | out |
| `no hota maps` | yes | HotA's maps refused | out (E34's) |
| `always summon ship`, `disable dracolich block`, `dismiss last stack`, `display primary skills over 99`, `inferno gates teleports to any town`, `no gifts from allies`, `no load game confirmation`, `no real time trigger`, `no secondary skills limit`, `one slot combo arts`, `quick battle no retreat question`, `transfer last stack` | **off** | rule changes (eight), interface (three), ERM (one) | not in the oracle (off); candidates for options only if the user asks |

**The other plugins:**

| Plugin | What it does for the rules | Proposed class |
|---|---|---|
| `artefact merchant fix.dll` (2010) | an Artifact Merchants' price bug | an exploit: always fixed; TWN-QUIRK-18 already fixes the backpack price |
| `ERA_DwellingsExtender.era` | dwellings of types 17 (one creature) and 20 (four), their data and the generator's | WoG rule (the core's accumulating dwellings, §4.1) |
| `Objects_WoGObjectsExtender.era`, `Objects_CreatureBanksExtender.era` | WoG's objects and the banks: their generation, guards and rewards (`wog_CreatureBanks.json`) | WoG rule (ADV; the rmg lane for the generator's part) |
| `RMG_CustomizeObjectProperties.era`, `XXL.era`, `Extended Object Limits.era` | the generator's object values, densities and limits (118 numbers in JSON); map sizes past XL; more objects per map | rmg lane, later (E14's successors); not WoG's rules |
| `ERA_JsonOverrides.era` | texts at run time; heroes' starting data from JSON (none set in the WoG mods, §3.3) | interface (data, none set) |
| `wog native dialogs.era`, `Interface_*`, `buttons.era`, `quest dialog.era`, `Combat_BattleReplay.era`, `ERA_*` platform plugins, `erm_hooker.era`, `pandora's api.era`, the receivers, `wog patcherizer.era`, `credits_unlink.dll` | dialogs, menus, the battle replay, ERM's hooks and API | out |
| `all war machines in blacksmith.dll` | every war machine in every Blacksmith | off: not in the oracle |
| `Objects_CommonHotaObjectsPack.era` | HotA's objects | out (E34's) |

### 4.4 What separates the builds

- **Data:** almost nothing. Four creatures' values in `zcrtrait.txt`, two Fearless bonuses in
  `crexpbon.txt`, the object lists (§3.1). The WoG team's tables are the same game in both.
- **The core's code:** the same hooks (326 SoD sites; ERA 13 more), 69 % of WoG's bytes the
  same or close; the changed functions cluster in stack experience (`crexpo.cpp`), the creature
  abilities (`monsters.cpp`), ERM (`erm.cpp`) and demolition (`casdem.cpp`) (§3.3); on top, the
  plugin's ~150 fixes and rule changes (§4.3).
- **The scripts:** 49 of 75 kept scripts rewritten since 2004, several with new rules: Enhanced
  Commanders (2023: other statistics and spells, living Commanders), Enhanced War Machines II
  (2021), Hero Specialization Boost (2022), Week of Monsters (2023), Karmic Battles (more draws),
  Dragon Utopias (new guards, richer rewards), Mirror of the Home-Way (free), Espionage (new
  missions, a daily limit). 3 scripts gone, 17 files added (most of them classic 25's options
  split out), 5 ERA-only options.
- **ERA's own rules** (§4.3): luck, the starting armies, the towns' first dwellings, the
  computer's spoils, Dispel and poison, Shackles of War.

A game under ERA 2.304 and one under 3.58f with the same options differ most in Commanders,
war machines, luck and the starting position; a game with every option off differs in the core's
fixes and ERA's rules alone.

### 4.5 For the checkpoint (decisions 1 and 3, the order)

**The oracle (decision 1).**

| | ERA 2.304 + WoG 3.9.20 (installed) | WoG 3.58f (classic) | ERA 2.304 with a 3.58f profile |
|---|---|---|---|
| Observation | yes: the user's installation, a copy with the mod list cut (§1.3) | only after a manual installation, untried (§2.7) | ERA only |
| Rules | the WoG team's content with 20 years of community fixes and rebalancing (§4.4) | the WoG team's own last release | both |
| Bugs | about 150 fixed (§4.3) | WoG's 2004 bugs | both, flagged |
| Cost | one rule set | one rule set, no reference to observe | a second rule set for 49 scripts and the core's changed functions |
| Risk | a moving project: pinned by hashes (decision 1), ERA 3 not followed | none moving | the largest |

**Proposal: ERA 2.304 + WoG 3.9.20 as installed, pinned by the catalogue's hashes;** 3.58f's
differences stay recorded in this survey, not built.

**The mod set and the fixes (decision 3).** WoG core + WoG Scripts + ERA's fixes, as decision 3
leans; out: the bundled HotA objects, WoG Fix Lite (graphics, two object lists), Era Erm
Framework (read only for its constants), the community mods, the generator's plugins (the rmg
lane's, later). With ERA as the oracle the classes become:

1. **ERA's fixes of SoD's own bugs** (the first three groups of §4.3): proposal — under `wog`
   the oracle wins: the `wog` rule set fixes them as ERA does, whatever the base profile, so a
   game with `wog` reproduces ERA and a game without it SoD (the existing flags take their ERA
   value when `wog` is on). The alternative keeps SoD's bugs inside WoG games (`faithful` stays
   SoD's), truthful to SoD but not to the oracle.
2. **ERA's fixes of WoG's bugs:** ERA's behaviour, no flag (3.58f's bugs are not built).
3. **ERA's rule changes:** rules of the `wog` set, each with its id; never in a game without
   `wog`.
4. **The computer's fixes:** the ai lane's slips flags, set as in 1.
5. **Interface, crashes, the presentation's random draws, ERM, the platform:** out.
6. **Exploits:** always fixed (AGENTS.md), whatever ERA does.

**Decided** (the user, 2026-11-30, WOG-Q3; the epic's decisions 8 to 11): the oracle is ERA 2.304
as proposed; ERA's fixes of SoD's bugs are **an ERA profile** that sets those bugs' flags to fixed
when chosen (not tied to `wog`); ERA's rule changes are **optional switches** that can take
ERA's or HotA's variant of the same SoD rule (E18's shape); the core, then every option, as
proposed below.

**What is built, and the order** (for T1f): the pack and the options registry first; then
stack experience; Commanders; the new creatures with the 8th level and their dwellings; the
artifacts, banks and objects (after E12); then the options in batches by lane — the 88 rules on
by default first, the rest after; the 18 interface options go to the clients' queues; the 17
3.58f-only options are not built. Sizes: the core's 17 entries are three XL (stack experience,
Commanders, the new creatures), four L, seven M and three S; the options' 82 rule scripts are 10 L,
32 M and 40 S (§4.2) — the options weigh about as much as the core.

## 5 For E18: WoG's requirements, the switches, the ERA profile (T1e)

What E18 must allow for WoG, handed over at T1e beside HotA's (`E34-hota.md` §6, "For E18",
items (1) to (8)). Since E34's checkpoint (HTA-Q2) E18 also makes HotA and WoG **playable together
in one game** (WoG's features on HotA's content; each alone truthful to its own original): W16,
W18 and W19 are the combination's. The decisions are the ADR draft's
(`docs/lanes/wog/adr-drafts/wog-extension.md`); this section is its working detail.

### 5.1 The requirements

| # | WoG needs | WoG's evidence (§4) | HotA |
|---|---|---|---|
| W1 | Counts as parameters: creature ids to 197 (0 to 196; ERA caps ERM's at 196), creature levels 1 to 7 (*corrected at T2b*, §5.4: no creature is of level 8), artifacts (+7, 10 Commander artifacts, Slava's Ring), banks, object classes, hero specialty kinds (+2) | §4.1 | (1) |
| W2 | New tier-3 primitives without a fork: the new creatures' abilities (a Ghost's kills rise, the full moon, gifts, summoned guards), the ranks' abilities, the Commanders' abilities, the new artifacts' effects | §4.1 | (2) |
| W3 | **Game options:** a closed, typed registry (on/off, one of n, a bounded integer: 5 has 4 choices, 229 has 8) with defaults by the declaring pack and dependencies; one set per game, chosen at setup, in the ruleset hash, the replay header and the manifest; about 210 options, so the wog lane adds one without a shared pull request each | §4.2, §1.6 | – |
| W4 | **Rule switches** with a value per variant (`sod`, `hota`, `era`, `wog`), not a boolean per extension, **resolved by the packs' precedence** (decision 14, the user's model): of two enabled packs that change the same aspect the one applied last wins; a variant behind a toggle that is off in the game's profile yields to the next lower pack's, then to SoD's; code or data (a gated override) | §4.3, decisions 10, 14 | (8) |
| W5 | **Two more profiles** (`era-base`, `era-fixed`, decisions 12, 13): each ledger entry two more defaults; an extension's own ledger (`WOG-QUIRK-<n>`) read by every profile; a switch's variant may subsume a quirk flag (read under `sod` only); profiles that may also set toggles (W4) | §4.3, decisions 9, 12, 13 | – |
| W6 | New per-stack state through the seam: experience per army stack, kept by every army operation (merge, split, exchange, recruit, upgrade, battle losses) | §4.1 stack experience | – |
| W7 | A second battle participant per side beside the hero: the Commander, a stack of its own origin with derived facts, its fate in the outcome | §4.1 Commanders | – |
| W8 | A stage between a map's import and the game's build that replaces map objects by draws (WoGification), with the map's own choices (option 5) | §4.1 WoGification | – |
| W9 | Map objects made and removed during play (left stacks and artifacts, hostile to all) and town buildings removed (demolition, a town rebuilt from its ashes): the town's built set is not only growing | §4.1 | – |
| W10 | A town's dwellings past SoD's layout: the 8th level above each 7th (its upgrade path, map dwellings); TWN-GRO-001 indexes 7 levels and their upgrades. *Corrected at T2c5 (§5.8): the town builds nothing for it; its upgraded dwelling of level 7 offers a third creature from an account that the player's dwellings on the map fill* | §4.1 8th level | (4) |
| W11 | Weekly and daily hooks: the Emissaries' gains, the towers' weeks, Week of Monsters, the full moon, the blessings' days | §4.1, §4.2 | (3) |
| W12 | A command carrying a typed answer (the Sphinx's riddle), validated by the server, its length bounded | §4.1 | – |
| W13 | The map format 0x33 read with its scripts dropped; no scripting needed (ERM out, decision 2) | §4.1 | (6), (7) |
| W14 | Rule hooks for changed SoD formulas (the options of §4.2 that change SoD's rules, ERA's rules) | §4.2, §4.3 | (3) |
| W15 | Off costs nothing: no hot-path field or branch that slows a game without `wog`, and its state and ruleset hashes unchanged; on, the bench gate | exit criterion 4 | – |
| W16 | **`wog` and `hota` in one game, ranked by the user** (decision 14): the load order of packs that do not depend on each other is the setup's choice, recorded with the game, not the pack id's tie-break (ADR-0006, E02 amendment); WoG needs only `sod` beneath it (ERA itself refuses HotA's maps) | §4.3 | – |
| W17 | The clients read an extension's archives at run time from the user's installation (`hmm35wog.pac`, `wog.snd`, `wog.vid`); interface options are their settings | §1.4 | (HT-67) |
| W18 | **The original numbers both claim** stay per edition: creatures from 150 (WoG 150 to 196, HotA 150 to 199), artifacts from 141 (WoG reuses SoD's unused 141 to 143 and adds 146 to 170; HotA's run to 165), object classes and subclasses, the map formats (0x33, 0x20). Content is keyed `pack:name` with dense handles in load order, so the clash is only the import's and the harvest's: one number-to-key table per edition and format; ERA's own copies of HotA's objects (`wog_HotaObjects`, `wog_HotaCreatureBanks`, §1.4, §1.8) are a lead for how ERA numbered them | §1.5, §1.8 | combination |
| W19 | **WoG's per-town and per-creature tables do not cover HotA's content**: nine Commander classes and nine 8th levels for SoD's towns, none for Cove, Factory or Bulwark; experience rows (`crexpbon.txt`) for SoD's and WoG's creatures, none for HotA's 50; WoGification's replacement lists of SoD's objects. E18 decides what WoG's features do there (absent, a fallback, or authored data marked as not the original's) | §4.1 | combination |

### 5.2 The switches (decision 10)

ERA's rule changes (§4.3, the fifth group) and the WoG options that change the same SoD rule, with
HotA's variant where E34's survey names one (`E34-hota.md` §2, §3; HotA's column
confirmed by its lane 2026-12-29, in §3 there, "Read at M2 T2e"). A variant that matches another's may share its implementation. A switch may split where
ERA and HotA differ in part (luck's four parts).

| Switch (proposed) | SoD (`sod`) | ERA 2.304 (`era`) | HotA 1.8.1 (`hota`) | Lane |
|---|---|---|---|---|
| `switch.battle.luck` | no bad luck (negative luck counts 0); a lucky strike adds +100 % to the bonus sum, on the attacked stack only; no luck without a hero (Q-0003, `faithful`) (BAT-LCK-001, -002) | negative luck halves the damage; positive luck doubles the whole damage on every target; the Hourglass of the Evil Hour stops positive luck only | ERA's halving and doubling, on every target; the chances 1/12, 1/6, 1/4 for bad luck, SoD's for good, doubled beside a Leprechaun; luck without a hero (HT-52, read) | battle |
| `switch.battle.double_damage` | a death blow and the Ballista's double damage add +100 % to the bonus sum: the base damage doubled (BAT-DMG-007, BAT-WAR-006) | the whole damage doubled (ERA 2.204, beside its luck of 2.205; an ERA rule, not a SoD bug: the user at WOG-Q5's battle items, the battle lane's note of 2026-12-01) | SoD's (read); a lucky strike doubles the sum with it | battle |
| `switch.battle.shackles` | Shackles of War forbid retreat to both sides, also against a side without a hero (BAT-FLE-001, HER-BAT-006) | only between two heroes | ERA's: only between two heroes (HT-54, read) | battle |
| `switch.game.starting_army` | the second and third stacks by chance (88 %, 25 %; GAM-SET-001) | every hero starts with three stacks | ERA's: always every entry, a war machine among them (HT-42, read) | adventure |
| `switch.town.starting_dwellings` | a standard town with the map's Fort: the level-1 dwelling and, by a draw, the level-2 (TWN-SET-003) | a town with a fort always has two dwelling levels | ERA's: the draw is left out (HT-61, read) | town |
| `switch.adventure.dwelling_growth` | a map dwelling's recruits refill each week without accumulating (its guards to look up) | – (WoG's options 7 and 8: `wog`, creatures and guards accumulate) | an owned one's grow by the creature's growth a week without a limit, an unowned one's are set to it; the guards as SoD's (HT-60, read) | adventure |
| `switch.adventure.hill_fort` | the Hill Fort's price (ADV-HFT-001) | priced by the upgraded level | SoD's (read); its second Hill Fort is an object of its own (HT-47) | adventure |
| `switch.battle.poison_dispel` | Poison and Dispel as SoD's (BAT-MAG-044; Dispel's rule to look up) | poison blocks Dispel | – | battle |
| `switch.battle.regeneration` (*found at T2c3*, §5.6) | a creature that regenerates gets back at most 50 hit points at its turn (`Heroes3.exe` 0x446F0B; BAT-TRN-005, BAT-HER-006) | 20 % of its full health or 40 % of the average health of the towns' nine upgraded creatures of level 7 (100 with SoD's), whichever is more | not compared | battle |
| `switch.battle.monster_spell_power` | a creature's targeted spell without its hero's modifiers | takes its hero's magic modifiers | – | battle |
| `switch.battle.innate_resistance` | the Orb of Vulnerability removes creatures' resistances | creature traits' resistances are innate | – | battle |
| `switch.adventure.specialist_upgrades` | a creature specialist's bonus to its creature and first upgrade | to every further upgrade | not found yet (a second upgrade, HT-2; `creature_upgrade` is replaced, 0x10114060) | adventure |
| `switch.adventure.portal_spells` | – | a hero learns a town's spells at once after Town Portal; swaps spells as with a Scholar | – | adventure |
| `switch.game.computer_spoils` | what a winning computer takes, as SoD's (to look up) | the computer always takes the defeated side's artifacts and experience | – | ai |
| `switch.rmg.crypt_limit` | the generator's Crypts | at most five Crypts per zone | HotA's generator (HT-62) | rmg |

The SoD column's rule ids that are not yet named are looked up when the switch is built.

### 5.3 The ERA profiles (decisions 9, 12, 13)

`base:era-base` = `faithful` with each flag below off and the WoG ledger's flags for 3.58f's bugs
that ERA fixed off; `base:era-fixed` = `era-base` with the WoG ledger's flags for the bugs ERA
2.304 still has off too. From §4.3's first three groups against the ledgers; each confirmed (ERA's
fix read against the entry) when its lane builds the profiles.

| Ledger entry | Flag | ERA | In both ERA profiles |
|---|---|---|---|
| BAT-QUIRK-5 | `quirk.battle.sacrifice_tests_as_resurrection` | Sacrifice no longer refused by Resurrection's test | off |
| BAT-QUIRK-13 | `quirk.battle.periodic_first_stack` | the Enchanters test every stack | off |
| BAT-QUIRK-29 | `quirk.battle.retaliation_at_a_dead_striker` | Fire Shield on a corpse (related) | to compare |
| BAT-QUIRK-7 | `quirk.battle.clone_on_its_original` | clones (to compare) | to compare |
| BAT-QUIRK-25 | `quirk.battle.original_ai_slips` | Death Cloud's estimate, the towers' target (`fix towers damage`) only | split: ERA's slips get flags of their own, off; the rest on |
| ADV-QUIRK-46 | `quirk.adventure.sirens_again_after_battle` | the Sirens not visited again | off |
| ADV-QUIRK-18 | `quirk.adventure.radius_waits_for_a_step` | the grown radius shown at once | off |
| ADV-QUIRK-54 | `quirk.adventure.spell_recast_refused` | a second Fly or Water Walk accepted | off |
| ADV-QUIRK-51, -55 | `quirk.adventure.door_reads_hidden`, `door_failure_charged` | Dimension Door into unreachable or the same tile (related) | to compare |
| BAT-QUIRK-8, -17, -20, -22; AI-QUIRK-2, -4; ADV-QUIRK-56 | none (fixed in every profile) | fixed too | – |

**New flags** (ERA fixes a SoD bug no ledger holds; the owning lane checks whether the engine
reproduces it, adds a `faithful`-on flag if it should, off in both ERA profiles; sent to the
lanes' inboxes at T1f, E35 decision 17): the damage against a low Defense (Q-0005's staging), a
counter-strike's
active side, a two-hex creature's step back, Berserk's saved extra round, clones in the battle's
results and Vampirism on a clone (battle); stale maximum movement points and route lengths, the
Stables in the days' count, a University's visit, the Refugee Camp's Pikemen, Uland's Advanced
Wisdom (a `content` flag) (adventure); the Subterranean Gate between terrains (rmg); Necromancy in
the computer's virtual battles, the computer's Water Walk, Fly and a cursed Town Portal (ai).

**WoG's flags** (decision 13; the WoG ledger, opened when its first entry is built): §4.3's fourth
group, each a 3.58f bug ERA fixed (on in `faithful` only): the Commanders' war machines in banks
and at walled towns, the Inferno Commander, the Commander's double melee attack, Slava's Ring on a
Commander, the Brute's gold, stack experience's rank, overflow, merging, out-of-battle gains and the
computer's losses on upgrades, purchases and exchanges, the 8th level's and specialists' upgrades,
the Werewolf's, Hell Steed's, Sorceress' and Dracolich's attacks and flags, the Ghosts' and
Messengers' fire immunity, the War Zealot's double shot; plus the AfterWoG patches `skeleton
transformer fix` and `ai sod radius`. Each is classified at its build (an exploit is fixed in every
profile, no flag) and read from 3.58f's code (§3.3's function match) with ERA's changelog. ERA's own
bugs join as they are found (on in `faithful` and `era-base`).

### 5.4 The creatures' records (T2b, 2026-12-28)

Read from `h3era.exe` and ERA's plugins; the harvest is `h3_harvest::wog::creatures`.

**Where they are.** SoD's 150 records (0x74 bytes: town, level, sound, sprite, flags, then the
table's numbers) are at `S:6703B8`, equal to Complete's in town, level and flags; WoG's 47 (150 to
196) at 0x787620. WoG's copy table (its entries at 0x78BFA8 and 0x78C29C: source, target, length) puts both into one
table of 197 at 0x7D0C90 at the start, which SoD's pointer at `S:6747B0` then names. WoG raises 179
bounds in SoD's code to 197 (176 of them 150, three 145).

**An 8th-level creature is of level 7.** The records of 150 to 158, of the Emissaries, the Gorynych,
the Commanders and the Dracolich have the level index 6 (level 7). The per-level tables end there
too: `crexpmod.txt` has the levels −1 to −7 and names those creatures (and SoD's four dragons) one by
one; `crexpbon.txt`'s single row for −8 is for every creature, not for an 8th level (§5.7). Only ERM's `MA:L` writes a level, and it
holds the value to −1 to 6 (0x7564E6 to 0x756514; the copy at 0x7508F6 puts its values back): WoG has
no higher one. The scripts that use it are options (Neutral Town, Rebalanced Factions). So the 8th level is no creature level
(nor a dwelling of the town: *corrected at T2c5*, §5.8): §5.1's W1 is corrected, and no rule by
creature level needs an eighth (CT-33, CT-34, CT-57 of `E18-extensions.md` §2 are not WoG's).

**ERA's fixes plugin changes eight records' flags** when it loads (`game bug fixes extended.dll`
0x10004260 to 0x100042C8, 0x1000BAF9; its `CHANGELOG.md` names each). The table is 3.58f's behaviour, the
changed flag ERA's, so each is a flag of the WoG ledger at increment 6 (§5.3):

| Creature | Bit | Change |
|---|---|---|
| War Zealot 169 | 0x8000 | set: shoots twice |
| Gorynych 168 | 0x80 | set: a king for Slayer |
| Ghost 159, Messengers 164 to 167 | 0x4000 | cleared: not immune to fire |
| Dracolich 196 | 0x100000 | set: its shot has an area |

**The table's Attributes column differs from the records** for 18 of the 25 creatures; the game calls
it reference only, and for SoD's the records win as well (`installation.md` §5). To read at increment 6:
the **Ghost's** record has no undead bit (it has the mind immunity and no morale) though the column and
its Ability Text call it undead; the Sorceress' record flies.

**ERA's random draws stay SoD's.** `random_creature_by_level` (SoD's 0x4C92C0, `S:4C8F80`) keeps its
bound of 145 records: no hook, data patch, plugin or binary patch touches it, so ERA makes no random monster and
no Refugee Camp's creature one of WoG's; nor does its generator a guard (SoD's 0x540B20, untouched too). WoGify swaps
some monsters of the map afterwards (options 139 and 242): 3 to 8 in a hundred of a level from 3 to 6 for
each creature (twice that on maps below 80 tiles), and half of the nine towns' upgraded creatures of level 7 for their 8th level, half as many of them. **The
engine draws them from the regular pool** (E35 decision 27, the user, as the artifacts: §5.5), by the counts for
the map that WoG's own table gives each. Three other places go from
0x91 to 197: `S:4288A6`, `S:4288E4`, `S:4863FE` (not read).

**Not in the pack yet** (`WOG-STUB-1`; increment 5 for the Commanders): the Commanders 174 to 182 and
the defender's copies 183 to 191 (equal records and names; their rows are placeholders); the
Emissaries 160 to 163 (damage 0 to 0, which the battle part refuses); the Santa Gremlin's 1000 casts (the
pack holds 255); the kind of the area shots (the two Sharpshooters, the Dracolich).

### 5.5 The artifacts' records and the random draws (T2c2, 2026-12-29)

Read from `h3era.exe`, ERA's plugins and the scripts; the harvest is `h3_harvest::wog::artifacts`.

**Where they are.** `artraits.txt` fills a table of 171 records (0x20 bytes) at 0x7B6DA0, which SoD's
pointer at `S:660B68` then names; the loader's row bound goes from 144 to 171 (`S:44CCA8`). The rows 0 to
140 are SoD's in every number and position; 141 to 143 are SoD's three unused ones with other names and the
misc slot; 146 to 156 have no position and no cost. ERA's JSON files give the 171 names and texts again
and no number.

**Primary skills.** WoG's table (0x7B8358) is SoD's 145 rows and 26 empty ones; one write after it
(0x706C2B) gives the Crimson Shield 157 its +2 Defense. No other artifact of WoG's has any.

**The Barbarian Lord's Axe 158 is a thirteenth combination** (0x788BF8, 32 records; made at 0x706C23): the
Ogre's Club 10, the Targ 16, the Crown of the Supreme Magi 22 and the Tunic of the Cyclops King 28. The
bounds of the assembling code go from 12 to 32 (`S:4DC3C6`, `S:4DC41A`, `S:4DC4A0`, `S:4E33DE`, `S:4E34B3`,
`S:4E353F`), so it is assembled as SoD's are; its cost stays the table's 50 000 (the loader sums the parts
of the first twelve alone). HotA's Ironfist of the Ogre has the same four parts.

**No random draw of ERA's gives an artifact of WoG's.** `random_artifact_of_level` (SoD's 0x4C94D0,
`S:4C9190`) keeps its bound of 144 records, and 141 to 143 keep SoD's disabled mark (+0x1C; the write at
`S:44CCDD` goes to WoG's table). All 38 callers are SoD's (the map's random artifacts, chests, finds, banks,
Black Markets, the Artifact Merchants, the start bonus), and the scripts' own random artifact (`UN:J6`) calls
it too. The eleven bounds that go from 144 to 160 are bit-set tests and loops over the map's bans, not the
draw.

**WoG hands them out by WoGify** (option 143, on by default; `78 wog - wogify.erm`, function 677). After
the draws it walks the artifacts lying on the map, skipping a quest's, a customised one and Armageddon's
Blade, with counters that start at a random place:

| Artifact on the map | Swapped | For |
|---|---|---|
| a relic | every 5th | one of 141, 142, 143, 159, 160 |
| a combination | every 5th, at most two | 158 |
| a major one | every 8th, at most two of each | 157 or Slava's Ring 155 |
| a minor one | every 10th | the Warlord's Banner 156 |
| a treasure, minor or major one left | every 5th | one of the Commanders' 146 to 154 |

It makes the Commanders' artifacts minor ones (class 4) as it places them and Slava's Ring a major one
(class 8); the table has all ten as relics. The Banner also comes with some banks, the week of monsters and
the map rules; the Battle Academy sells a Commander's artifact for 15 000, where it asks three times the cost
of any other. Options 176, 177, 226, 227, 234, 236 to 238, 241 and 243 take single ones out.

**The engine does it otherwise** (E35 decision 24, the user): the pack's artifacts are in the regular pool by
their class, the Commanders' with WoGify's classes and a cost of 5 000 (the Academy's third); the four that
WoG prices nowhere cost the middle of SoD's class (141 to 143: 16 000, 156: 1 500). Over 400 new games 9 of
the 30 minor artifacts being the Commanders' made 30 % of the merchants' minor ones theirs.

**Placeholders, in no pack:** 144 and 145 (named -1 and -2), 161 to 170 (blank, for a map's own scripts).

### 5.6 The Commanders' numbers and what they do (T2c3, 2026-12-29)

Read from `h3era.exe`, ERA's `era.dll` and its fixes plugin (the released source, 3.59 alpha, as the guide,
decision 7); the harvest is `h3_harvest::wog::commanders`, its file `packs/wog/wog.toml`. The numbers are in
the code, not in the tables: `znpc00.txt` has names and popup texts (which state most of them again),
`znpc01.txt` a name and a biography for each of SoD's 156 heroes.

**The tables:** what a skill gives by grade 0x7A1B88 (the row after the six is the magic resistance's, which
rises with the magic power's grade), the experience of the 75 levels 0x7A1CA8, the computer's choice of a
skill by hero class 0x7A1E38, a second table of skill numbers the code never reaches (0x7A1C18). The rows of the
creatures 174 to 191 are one placeholder: a battle's start writes the Commander's numbers into them
(0x76C10D), so what is left of the row is its fight value 130, AI value 156 and 24 shots. Their records have
no *alive* bit; the Soul Eater is undead, it and the Astral Spirit are immune to mind spells and morale.

**Levels and skills** (0x769651, 0x769317, 0x769008). A Commander gains what its hero gains, a Paladin half as
much again. It learns four of the six skills. Beyond Basic a skill needs two skills learned, beyond Advanced
three, beyond Expert four, and Grandmaster four of them at Advanced. Two skills at Master give their
combined one, taken in place of a skill at a level. The computer (and any level not asked for) takes the first
combined skill it can have, else draws among the skills that may rise by its table's weights.

**In a battle** (0x76B7FE, 0x76C10D, 0x76C33B, 0x76BFB3). It stands on hex 88 or 98. Lowest damage is half the
highest; its casts are its magic power's grade and one; damage of spells is cut by its magic resistance in
percent. The class's part:

| Class | Spell | What it does |
|---|---|---|
| Paladin | Cure | 150 % of the hero's experience |
| Hierophant | Shield | as many First Aid Tents as its level, joined to the hero's own or on hex 153 or 169 |
| Temple Guardian | Precision | at its turn 20 % + 5 % a level (at most 90 %, at least 1) of the spell points its hero spent since its last one |
| Succubus | Fire Shield | before a battle with creatures that have no hero, 5 % of each stack joins, 1 % more from level 3 on every second level, at most 20 % |
| Soul Eater | Animate Dead | its magic power counts a quarter, at least 1 |
| Brute | Bloodlust | half the experience it gains by a battle it survives, in gold |
| Ogre Leader | Stone Skin | one Ballista and one more every fourth level, controlled; joined to the hero's own or on hex 51 or 67 |
| Shaman | Haste | half as much again of the hero's attack and defense |
| Astral Spirit | Counterstrike | the Succubus' share of a hostile hero's army stays away from the battle, and returns to a hero who wins it |

The tents and Ballistas are not set up in a creature bank, nor for the defender of a walled town (ERA's plugin,
0x100031F0: a bug of 3.58f). The combined skills' Death Stare kills the Commander's level divided by the
creature's, but not in a blow that paralysed; the charge is a Champion's, for one who does not shoot.

**After a battle** (0x76C616). Alive, each of its artifacts counts one more battle; dead, it stays dead and the
counts go to 0, unless it wears the Helm of Immortality. **Hiring** costs 1 000 gold; **revival** is
50 × (n² + n mod 2) gold for n = its level − 1, and asks for a Mage Guild of level 1, 2 and 3 from its levels
11, 21 and 31 (0x76DD8C). The Power Stones (option 196) give 1 magic power, 2 attack, 2 defense or 1 speed.

**Slava's Ring** makes a skill below Advanced count as Advanced: 3.58f adds Advanced to the skill's own, ERA's
plugin drops the own (0x100031B0, a bug of 3.58f; decision 13), and gives the wearer two casts at least
(0x10003170), where Advanced magic power would give three.

**Regeneration is ERA's own** (`era.dll` +0x7D948, +0x7D9C8): a stack gets back 20 % of its full health or 40 % of
the average health of the nine towns' upgraded creatures of level 7, whichever is more. With SoD's creatures that
average is 250, so the popup's "100 HP". It holds for a Commander, for SoD's Trolls and Wights, WoG's Hell Hydra
and a living stack under the Elixir of Life (a rank's regeneration adds its own number), where SoD's code gives
at most 50 to each: a rule change of ERA's §4.3 had missed (§5.2).

**Leads for increment 5:** the plugin's `NPC_DisableInfernoCommander` and option 253 (every skill) are not read;
VCMI has Commanders of its own to compare with.

### 5.7 The stack experience's tables (T2c4, 2026-12-29)

Read as §5.6; the harvest is `h3_harvest::wog::experience`, in the same file. The letters are `zcrexp.txt`'s,
what each does read in ERA's `crexpo.cpp` functions (0x71B748 to 0x71EE1D).

**The loader** (0x71AD24). A creature gets the rows of its level (−1 to −7) and then the row −8, which is **for
every creature**: 5 % more hit points a rank. Its own rows follow: one of the attack, defense, hit points,
damage or speed takes the place of the default's, any other is one more. At most 14 count; no creature has more
than 12. The modifier is one character, or `#` and a number up to 255.

**Values.** `+` adds, `%` is a share of the creature's own number (rounded: half a point is added first), `=`
replaces it. In a flag's row 1 gives the flag, 2 leaves it and 0 takes it away; only the Centaur's shooting and
the Darkness Dragon's blow without retaliation have a 0, and neither had the flag. Three letters read
otherwise than they look:

- `L` (a blow deflected): a number below 100 is the share less one with the chance by rank (`#64`: 65 %), from 100
  on the chance and 100 with the share by rank (`#125`: 25 %).
- `h` (hatred): ten times the value in percent. `r`: the number is the chance, the value the hit points.
- `s` (enchanted, for the whole battle): 1 to 3 the spell's mastery on the stack itself; 4 at expert on every
  stack of its side; 5 the same, resisted; 6 as 5 and on itself in any case.

**An immunity** (`w`) of a rank lets beneficial spells through: the modifiers that stop them too (`6` to `:`,
`a`, `e`, `f`, `w`) are in no row. `p` stops Dispel only from an enemy.

**Two slips in the table,** in rows no pack has (a Commander standing on the map as a monster): `140` and `100`
without their `#` read as the number 49, the code of `1`, so the Paladin deflects half a blow by a chance of 20 to
50 % where its comment has 40 % and 20 to 50 % of the blow. Increment 6 or 8, if such a monster is ever built.

**The experience** (0x71A69E, 0x791E94). `crexpmod.txt` gives a level or creature the experience of rank 10; each
rank takes its share of 17 500 of it (1 000, 1 000, 1 200, … 2 800). A stack takes at most a share of it from one
battle, keeps 75 % through an upgrade, and can gather some more beyond rank 10.

**Leads for increment 4:** with the option on the loader makes the Centaur a shooter with no shots, for its
rank 6; a creature without a level (the war machines) reads the defaults before their first; how a battle's
experience is shared among the stacks (0x718DA9) and the merging are ERA's most changed functions and not read.

### 5.8 The map: dwellings, banks, objects, specialties (T2c5, 2026-12-29)

Read in `h3era.exe` with the released source as the guide, the tables and the scripts beside it; the harvest is
`h3_harvest::wog::objects`: the objects in `packs/wog/adventure.toml`, what the adventure part has no term for in
`wog.toml`. No plugin of ERA's hooks the functions named here.

**The dwellings** are the subclasses 80 to 100 of class 17. The creature of each is written into WoG's table
(0x803088) by data patches at 0x78B0FC; the names are `zcrgn1.txt`'s rows (its rows from 101 on name no dwelling).
Ten are SoD's dwellings with another creature. The others:

- **The 8th level's nine** (80 to 88; option 0 off: decoration). *A town has no eighth dwelling.* Whoever enters and does not own
  it (0x70D811) meets `zdwell8.txt`'s guards, three of its own creature at the places 2, 4 and 6, set anew each time,
  and then finds one creature to recruit. The owner may recruit it on the day of the capture only; a computer
  always. On the first day of each week (0x70CDC0) the dwelling puts one creature on its owner's account, set to 1,
  not added: one not taken is lost. A town with the **upgraded** dwelling of level 7 (0x70DB80, the pairs at
  0x790F58) offers a creature of the account as a third choice in that dwelling's own window, one dwelling's at
  a time, in any town of the player. An owned dwelling's account is full in the first week. The guide tells the
  same but for "a dwelling of level 7" (the code asks for the upgrade). The week's growth never accumulates
  (0x760C7B), whatever option 7 says.
- **The Natural Calamity** (93): at each visit (0x705949) its creature becomes 164 + the game's day modulo 4 (Fire,
  Earth, Air, Water; day 1 Earth), and ten of it stand in the guards' first place.
- **The Snowman** (95) is left out of the week's growth (0x760C51); an owned one grows by the creature's growth
  every day, up to 10 000 (0x760D65).

Options 7 and 8 (§4.1's open lead: where ERA reads them) are read by the week's growth, 0x760C6B and
0x760CB9: the creatures and the guards of the last week are added to the new.

**The banks** are the subclasses 11 to 20 of class 16. Their guards' and rewards' creatures are written by the
code at 0x7013E7 into copies of SoD's two tables (0x802ED0, 0x7B8300); the numbers are `zcrbank.txt`'s, whose
creature names are placeholders. SoD's loader, draw, visit and reward are WoG's but for the upgrade's lookup. The guide
has the same numbers for six of them, the rows it lists. Two things to know:

- **WoG changes a bank of SoD's:** the Naga Bank gives 8 to 24 gems where SoD's table has sulfur. HotA does too.
- **The four of the Emissaries** (13 to 16): a hero that has an Emissary is turned away, a looted one stays so.
  Neither WoGify nor ERA's generator places them, only a map.

A Lost Bottle (19) lies at sea; on which field its battle is fought is increment 8's to read.

**SoD's objects with a further subclass.** WoG's templates give known classes new pictures. The import (increment
8) reads them as the object of SoD's unless said:

| Class | Subclasses | What it is |
|---|---|---|
| 5 | 141 to 143, 146 to 170 | artifacts (0 and 2 to 6: the Spell Book, the Grail, the war machines) |
| 33 | 2, 3, 4 | garrisons across the road, class 219's footprint (3 the anti-magic one's picture; whether its magic is: not read) |
| 38, 41, 95, 100, 103, 113 | 1 | an Idol, a Library, a Tavern, a Learning Stone, a Gate, a Witch Hut for snow |
| 45 | 8 to 15 | two-way monoliths, a channel each; 3.58f numbers its first 7 (§3.1) |
| 49, 90 | 1 | a Magic Well, a level 3 Shrine |
| 54 | 150 to 177, 179 to 196 | monsters |
| 79 | 7 | Mithril: without it switched on (0x705F32) a visit makes it one of SoD's, 1 to 5 drawn: mercury, sulfur (twice as likely), crystal or gems |
| 101 | 1 to 10 | treasure chests: SoD's, until an option switches a number on (0x705BB6) |
| 40, 158, 207, 208 | | decorations |

**WoG's own objects** are 24 of class 63 (the Sphinx four subclasses, one for each kind of ground) and six chests, each
with the option it comes with; `packs/wog/wog.toml` lists them with their footprints. They are the ones a script's
`!?OB` trigger or WoG's code plays, and exactly the subclasses ERA's generator file names. The rest of class 63
(1, 4 to 7, 16, 17, 19, 25 to 28, 30, 31, 34 to 47, 49, 53 to 56, 58 to 61, 63, 64, 67 to 74) has no function in the
oracle: a hero enters, nothing happens (0x7058A7).

**The specialties** (0x79C3D8). Nagash loses his 350 gold a day for the darkness, Jeddite his Resurrection for the
town of any faction; SoD's 156 records are otherwise unchanged.

- **The darkness** falls when the hero moves and at the day's start, on the tiles around it, for every player but its team.
  An army with a Darkness Dragon does the same. The radius (0x7544BF) is not the popup's: the lesser of Knowledge
  (at least 2) and a tenth of the spell points, halved (rounded down) as often as it is above 1; that count, at least 1.
  So 1 up to 3, 2 from 4, 3 from 8, 4 from 16. At the day's start it costs that many spell points if the hero holds more
  than ten times the Knowledge.
- **Any town:** increment 7's, with the rebuilding.
